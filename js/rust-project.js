/**
 * The Rust engine (js/engine.wasm) standing in for js/engine/project.js in the app: a project with the JS one's
 * `stateOf`, `lineageAtYear`, `nodeOf`, `changeSetOf`, `foundingOf` and `childrenOf`, its states made by the Rust
 * world (engine/src/project/world.rs, `world.open` / `world.state` in wasm/src/lib.rs) exactly as scripts/world.js
 * makes them, and turned back into what the views expect (Maps, a romanisation's `spell`, an affix's `gloss`, the
 * chart's own node).
 *
 * Off unless asked for: `?rust=1` in the address, or localStorage `andah-rust` = "1" (`?rust=0` clears it). The JS
 * engine stays the default until every living language has come out the same both ways in the app.
 *
 * The world reads the repository's files through `host.read` (a synchronous request to the server, as lang-project
 * fetches a language's stores), except the chart, which is the page's own: an edit is seen at once. It keeps the
 * stores Rust worked out (data/cache/rust/, PUT /api/rust/store) valid while the stamps it was opened with hold
 * (GET /api/rust/stamps: the engine's and every family's fingerprints, scripts/fingerprint.js).
 */
import { loadEngine } from './engine-wasm.js';
import { buildRomanisation } from './engine/phonology/romanise.js';
import { DERIVATIONS } from './engine/lexicon/derivation.js';

let ENGINE = null;
let opened = null;          // the chart the world was opened on (its JSON text)
let chartText = '';         // the chart host.read gives as data/languages.json
const sent = new Map();     // family -> the store text last sent, so an unchanged one is not sent again
let saveTimer = null;
/** Above this the instance is replaced (wasm memory never shrinks; 4 GB is the ceiling). */
const MEMORY_LIMIT = 2.0e9;
let lastSave = Date.now();

/** Whether the app should derive with Rust: `?rust=1` (kept), `?rust=0` (cleared), else as kept. */
export function rustWanted() {
    try {
        const q = new URLSearchParams(globalThis.location?.search || '').get('rust');
        if (q === '1') localStorage.setItem('andah-rust', '1');
        if (q === '0') localStorage.removeItem('andah-rust');
        return localStorage.getItem('andah-rust') === '1';
    } catch { return false; }
}

/** Load the engine (once); false if it cannot be had, and the JS engine carries on. */
export async function prepareRust() {
    if (ENGINE) return true;
    try {
        ENGINE = await loadEngine({ read: hostRead });
        return true;
    } catch (err) {
        console.warn('Rust engine unavailable, using the JS engine:', err);
        return false;
    }
}
export const rustReady = () => !!ENGINE;

function getText(url) {
    const x = new XMLHttpRequest();
    x.open('GET', url, false);
    x.send();
    return x.status === 200 ? x.responseText : null;
}

function hostRead(path) {
    if (path === 'data/languages.json') return chartText;
    if (path.includes('..')) return null;
    return getText('/' + path.split('/').map(encodeURIComponent).join('/'));
}

/** The chart as the world reads it: the page's model, in the file's shape. */
const charts = new WeakMap();
function chartOf(model, presentYear) {
    const kept = charts.get(model);
    if (kept?.presentYear === presentYear) return kept.text;
    const text = chartText_(model, presentYear);
    charts.set(model, { presentYear, text });
    return text;
}
function chartText_(model, presentYear) {
    return JSON.stringify({ config: { presentYear }, languages: model.languages, borrowings: model.borrowings || [], events: model.events || [], groups: model.groups || [] });
}

/**
 * The world for this chart, opened afresh when the chart changes, or when memory runs high and another family is
 * asked for (never within one family: the largest needs more than the ceiling by itself, and would start over on
 * every language).
 */
let lastFamily = null;
function ensureWorld(model, presentYear, family) {
    const text = chartOf(model, presentYear);
    const high = ENGINE.memoryBytes() >= MEMORY_LIMIT && family !== lastFamily;
    lastFamily = family;
    if (opened === text && !high) return;
    if (opened != null) saveStores();
    if (high) ENGINE.reset();
    chartText = text;
    let stamps = null;
    try { stamps = JSON.parse(getText('/api/rust/stamps') || 'null'); } catch { /* no stamps: Rust's own stores are not used */ }
    ENGINE.call('world.open', stamps ? { stamps } : {});
    opened = text;
}

const toMap = (a) => (Array.isArray(a) ? new Map(a) : a);
const GLOSS = new Map(DERIVATIONS.map((d) => [d.key, d.gloss]));

/** A romanisation's `spell` from its `map` and `toneMark`: buildRomanisation's own speller, over these tables. */
function withSpell(r) {
    if (!r || typeof r !== 'object') return r;
    r.map = toMap(r.map);
    r.toneMark = toMap(r.toneMark);
    const fresh = buildRomanisation({ consonants: [], vowels: [] });
    for (const [k, v] of r.map) fresh.map.set(k, v);
    for (const [k, v] of r.toneMark) fresh.toneMark.set(k, v);
    r.spell = fresh.spell;
    return r;
}

/** A state as JSON back into the JS engine's shapes. */
function revive(st, model) {
    if (!st || typeof st !== 'object') return st;
    if (st.inventory?.counts) st.inventory.counts = toMap(st.inventory.counts);
    withSpell(st.romanisation);
    withSpell(st.phonemicRomanisation);
    if ('spellings' in st) st.spellings = toMap(st.spellings);
    if (st.stats?.byRule) st.stats.byRule = toMap(st.stats.byRule);
    if ('histories' in st) st.histories = toMap(st.histories);
    for (const a of st.affixes || []) if (a.gloss === undefined && GLOSS.has(a.key)) a.gloss = GLOSS.get(a.key);
    if (st.founding) revive(st.founding, model);
    if (st.langId && model.byId.has(st.langId)) st.node = model.byId.get(st.langId);
    return st;
}

/** Rust's own stores, sent to the server to keep (only those that changed since last sent). */
function saveStores() {
    clearTimeout(saveTimer);
    lastSave = Date.now();
    if (!ENGINE || opened == null) return;
    let updates = {};
    try { updates = ENGINE.call('world.ownUpdates', null) || {}; } catch { return; }
    for (const [family, file] of Object.entries(updates)) {
        const body = JSON.stringify({ family, file });
        if (sent.get(family) === body) continue;
        sent.set(family, body);
        fetch('/api/rust/store', { method: 'PUT', headers: { 'content-type': 'application/json' }, body }).catch(() => sent.delete(family));
    }
}

/**
 * A project of the family `rootId` derived by Rust. Its states are made on first asking and kept; a state's
 * `histories` (most of its size) cross only when first read.
 */
export function rustProjectFor(model, rootId, presentYear, config, tree) {
    const memo = new Map();
    const kids = new Map();
    for (const l of tree) if (l.parentId) (kids.get(l.parentId) || kids.set(l.parentId, []).get(l.parentId)).push(l);

    function state(id, year) {
        const key = `${id}@${year ?? 'end'}`;
        if (memo.has(key)) return memo.get(key);
        ensureWorld(model, presentYear, rootId);
        const ask = { id, omit: ['histories'], ...(year == null ? {} : { year }) };
        const st = revive(ENGINE.call('world.state', ask), model);
        if (st) {
            let histories = null;
            Object.defineProperty(st, 'histories', {
                configurable: true, enumerable: true,
                get() {
                    if (!histories) {
                        ensureWorld(model, presentYear, rootId);
                        histories = toMap(ENGINE.call('world.state', { id, keys: ['histories'], ...(year == null ? {} : { year }) })?.histories || []);
                    }
                    return histories;
                },
                set(v) { histories = v; },
            });
        }
        memo.set(key, st);
        // kept 5 s after the last state, or every 30 s while states keep coming (a tab lost loses nothing older)
        clearTimeout(saveTimer);
        if (Date.now() - lastSave > 30000) saveStores();
        else saveTimer = setTimeout(saveStores, 5000);
        return st;
    }

    return {
        rust: true,
        config: { ...config, rootId, presentYear },
        stateOf: (id) => state(id, null),
        lineageAtYear: (id, year) => state(id, year),
        foundingOf: (id) => state(id, null)?.founding ?? null,
        changeSetOf: (id) => state(id, null)?.changeSet ?? null,
        childrenOf: (id) => kids.get(id) || [],
        nodeOf: (id) => model.byId.get(id),
        generatedEdges: () => ({}),
        generatedEvents: () => ({}),
        eventMisses: () => [],
    };
}
