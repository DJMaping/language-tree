/**
 * The Rust engine (js/engine.wasm) standing in for js/engine/project.js in the app: a project with the JS one's
 * `stateOf`, `lineageAtYear`, `nodeOf`, `changeSetOf`, `foundingOf` and `childrenOf`, its states made by the Rust
 * world (engine/src/project/world.rs, `world.open` / `world.state` in wasm/src/lib.rs) exactly as scripts/world.js
 * makes them, and turned back into what the views expect (Maps, a romanisation's `spell`, an affix's `gloss`, the
 * chart's own node).
 *
 * The default since 21 Dec 2026, when all 181 living languages came out the same both ways in the app (words,
 * spellings, histories, inventories, grammar; Rust 273 s for all, the JS engine 428 s). The JS engine is the backup:
 * `?rust=0` in the address (kept in localStorage `andah-rust` until `?rust=1`), and whenever the module fails to load.
 *
 * The world reads the repository's files through `host.read` (a synchronous request to the server, as lang-project
 * fetches a language's stores), except the chart, which is the page's own: an edit is seen at once. It keeps the
 * stores Rust worked out (data/cache/rust/, PUT /api/rust/store) valid while the stamps it was opened with hold
 * (GET /api/rust/stamps: the engine's and every family's fingerprints, scripts/fingerprint.js).
 */
import { loadEngine } from './engine-wasm.js';
import { buildRomanisation } from './engine/phonology/romanise.js';
import { DERIVATIONS } from './engine/lexicon/derivation.js';
import { fromIpa, vowel } from './engine/features.js';

let ENGINE = null;
let opened = null;          // the chart the world was opened on (its JSON text)
let chartText = '';         // the chart host.read gives as data/languages.json
const sent = new Map();     // family -> a hash of the store last sent, so an unchanged one is not sent again (not the text: tens of MB)
const sentCs = new Map();   // family -> the sound-change and contact keys already sent to data/cache/changesets
let stampsNow = null;       // the stamps the open world was opened with (null: none, so nothing is kept)
let saveTimer = null;
/** Above this the instance is replaced (wasm memory never shrinks; 4 GB is the ceiling). */
const MEMORY_LIMIT = 2.0e9;
let lastSave = Date.now();

/**
 * Whether the app derives with Rust: yes (DJ, 21 Dec 2026: "make rust the default engine"), unless `?rust=0` (kept
 * until `?rust=1`), the backup while the old engine is kept. A worker or a page without the engine falls back to JS.
 */
let WANT = null;
/** A worker has no localStorage: the page tells it (js/lang-worker.js), or it keeps to JS (js/reroll-worker.js). */
export function setRustWanted(v) { WANT = v; }
export function rustWanted() {
    if (WANT != null) return WANT;
    try {
        const q = new URLSearchParams(globalThis.location?.search || '').get('rust');
        if (q === '0') localStorage.setItem('andah-rust', '0');
        if (q === '1') localStorage.removeItem('andah-rust');
        return localStorage.getItem('andah-rust') !== '0';
    } catch { return true; }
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
const counts = { stamped: false, opens: 0, resets: 0, states: 0, saves: 0, openMs: 0, stateMs: 0, saveMs: 0, kept: 0, keptNew: 0 };
/** For the console: the instance's memory, and how often the world was opened, reset, asked and saved (and how long). */
export const rustInfo = () => ({ memory: ENGINE?.memoryBytes() ?? 0, ...counts });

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
 * The stamps the stores are valid for, asked once per chart: `stamps` (every family's fingerprint and the engine's, as
 * the world takes them) only while this chart is the one on disk, and `store`, the stamp of the finished-state store
 * (server.js rustStateApi): those fingerprints, this build of js/engine.wasm and this browser's maths, hashed. Without
 * either, nothing kept is used and nothing is kept.
 */
const stampMemo = new WeakMap();
function stampsFor(model) {
    if (stampMemo.has(model)) return stampMemo.get(model);
    let out = { stamps: null, store: null };
    try {
        const x = new XMLHttpRequest();
        x.open('GET', '/api/rust/stamps', false);
        x.send();
        if (x.status === 200 && model.rev != null && String(model.rev) === x.getResponseHeader('x-chart-rev')) {
            const wasm = x.getResponseHeader('x-engine-wasm');
            out = { stamps: JSON.parse(x.responseText), store: wasm ? storeStamp(`${x.responseText}|${wasm}|${mathPrint()}`) : null };
        }
    } catch { /* no stamps: no stores */ }
    stampMemo.set(model, out);
    return out;
}

/** The finished-state store's stamp for this chart, or null when nothing is kept for it (js/rust-warm.js). */
export const storeStampFor = (model) => stampsFor(model).store;

/**
 * The browser's own maths, as a hash: the engine takes exp, log, sin and the rest from the host (engine-wasm.js), and
 * another browser or version may round one of them differently, which could change a word. A state kept under one
 * maths is never read under another.
 */
let mathMemo = null;
function mathPrint() {
    if (mathMemo) return mathMemo;
    let seed = 12345, text = '';
    const next = () => (seed = (Math.imul(seed, 1103515245) + 12345) >>> 0) / 4294967296;
    for (let i = 0; i < 64; i++) {
        const x = next() * 20 - 10, y = next() * 6 - 3, u = next() * 2 - 1;
        text += [Math.exp(x), Math.log(Math.abs(x) + 1e-3), Math.log2(Math.abs(x) + 1e-3), Math.sin(x * 37), Math.cos(x * 37), Math.atan2(y, x), Math.acos(u), Math.pow(Math.abs(x) + 0.5, y)].join(',');
    }
    return (mathMemo = hashOf(text) + hashOf(text + '\u0001'));
}
const storeStamp = (text) => hashOf(text) + hashOf('\u0002' + text) + hashOf(text + '\u0003');

/** A kept part of a finished state (its compact JSON text), or null. */
function readKept(store, id, at, part) {
    try {
        const x = new XMLHttpRequest();
        x.open('GET', `/api/rust/state?s=${store}&id=${encodeURIComponent(id)}&at=${at}&part=${part}`, false);
        x.send();
        if (x.status === 200) { counts.kept++; return x.responseText; }
    } catch { /* not kept */ }
    return null;
}
/** Keep a part of a finished state (its compact JSON text), off the thread's way. */
function keep(store, id, at, part, text) {
    counts.keptNew++;
    fetch(`/api/rust/state?s=${store}&id=${encodeURIComponent(id)}&at=${at}&part=${part}`, { method: 'PUT', headers: { 'content-type': 'application/json' }, body: text }).catch(() => {});
}

/**
 * The world for this chart, opened afresh when the chart changes, or when memory runs high and another family is
 * asked for (never within one family: the largest needs more than the ceiling by itself, and would start over on
 * every language).
 */
let lastFamily = null;
let openedIn = null;   // the engine instance `opened` is open in
function ensureWorld(model, presentYear, family) {
    const text = chartOf(model, presentYear);
    const high = ENGINE.memoryBytes() >= MEMORY_LIMIT && family !== lastFamily;
    lastFamily = family;
    // a trap (memory run out, most often) leaves a fresh instance with no world in it
    if (openedIn !== ENGINE.instance()) opened = null;
    if (opened === text && !high) return;
    if (opened != null) saveStores();
    if (high) { ENGINE.reset(); counts.resets++; }
    const t0 = performance.now();
    chartText = text;
    // the stores are valid for the stamps, and the stamps for the chart on disk: only when this chart is that one (its
    // revision), else none (a reroll preview, a chart not yet saved): everything worked out afresh
    const { stamps } = stampsFor(model);
    counts.stamped = !!stamps;
    stampsNow = stamps;
    sentCs.clear();
    ENGINE.call('world.open', stamps ? { stamps } : {});
    opened = text;
    openedIn = ENGINE.instance();
    counts.opens++;
    counts.openMs += performance.now() - t0;
}

/**
 * A state from the world, as the JSON text the engine wrote. Where the engine traps part-way (a large family can fill its memory), it is asked once more
 * in a fresh instance: the states already made are kept on this side, so only this one is worked out again.
 */
function askState(model, presentYear, family, ask) {
    ensureWorld(model, presentYear, family);
    const inst = ENGINE.instance();
    try {
        return ENGINE.callText('world.state', ask);
    } catch (err) {
        if (ENGINE.instance() === inst) throw err;   // refused, not a trap: asking again gives the same answer
        console.warn(`Rust engine: ${ask.id} asked again in a fresh instance after:`, err);
        ensureWorld(model, presentYear, family);
        counts.resets++;
        return ENGINE.callText('world.state', ask);
    }
}

const toMap = (a) => (Array.isArray(a) ? new Map(a) : a);

/**
 * A state's sounds as the JS engine's own phonemes. The module sends a word's sounds as one string (`compact`, as
 * engine/src/project/cache.rs and js/engine/project.js `compactPhonemes` store them): each sound's IPA, a vowel's
 * stress, an inferred mark. They are read back with `fromIpa`, the frozen phoneme the JS engine itself would hold,
 * shared by every word (a fifth the text, and far less memory, than a whole feature set on every sound).
 */
const PH = '\u0001', ST = '\u0002', SEP = '\u0003', INF = '\u0004';
const soundMemo = new Map();
function soundOf(tok) {
    let ph = soundMemo.get(tok);
    if (ph) return ph;
    const inferred = tok.endsWith(INF);
    const [ipa, stress] = (inferred ? tok.slice(0, -1) : tok).split(ST);
    ph = fromIpa(ipa);
    if (stress) ph = vowel({ ...ph.f, stress: Number(stress) });
    if (inferred) ph = Object.freeze({ ...ph, inferred: true });
    soundMemo.set(tok, ph);
    return ph;
}
export function sounds(x) {
    if (typeof x === 'string') return x[0] === PH ? x.slice(1).split(SEP).map(soundOf) : x;
    if (Array.isArray(x)) { for (let i = 0; i < x.length; i++) x[i] = sounds(x[i]); return x; }
    if (x && typeof x === 'object') for (const k in x) x[k] = sounds(x[k]);
    return x;
}
/**
 * The keys that cross only when first read: the histories, the founding state, the words, the loans and the
 * paradigm (all but a few kilobytes of a state). Many views read only a state's sounds or grammar (the panel's vowel
 * space walks every ancestor for its inventory), and then the words never cross.
 */
export const LAZY = ['histories', 'founding', 'entries', 'loansReceived', 'paradigm'];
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
export function revive(st, model) {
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

function hashOf(text) {
    let h = 0x811c9dc5;
    for (let i = 0; i < text.length; i++) h = Math.imul(h ^ text.charCodeAt(i), 16777619) >>> 0;
    return h.toString(36);
}

/** Rust's own stores, sent to the server to keep (only those that changed since last sent). */
function saveStores() {
    clearTimeout(saveTimer);
    lastSave = Date.now();
    const t0 = performance.now();
    counts.saves++;
    if (!ENGINE || opened == null) return;
    let updates = {};
    try { updates = ENGINE.call('world.ownUpdates', null) || {}; } catch { return; }
    for (const [family, file] of Object.entries(updates)) {
        const body = JSON.stringify({ family, file });
        const sig = `${body.length}.${hashOf(body)}`;
        if (sent.get(family) === sig) continue;
        sent.set(family, sig);
        fetch('/api/rust/store', { method: 'PUT', headers: { 'content-type': 'application/json' }, body }).catch(() => sent.delete(family));
    }
    // the sound changes, contact and species worked out afresh, into the store both engines read
    // (data/cache/changesets, server.js changesetsApi; the JS engine used to be the only one to write it), each key once
    const stamps = stampsNow;
    if (stamps) {
        let fresh = {};
        try { fresh = ENGINE.call('world.storeUpdates', null) || {}; } catch { fresh = {}; }
        for (const [family, { edges = {}, events = {} }] of Object.entries(fresh)) {
            const had = sentCs.get(family) || sentCs.set(family, new Set()).get(family);
            const pick = (o, kind) => Object.fromEntries(Object.entries(o).filter(([k]) => !had.has(`${kind}|${k}`)));
            const e = pick(edges, 'e'), v = pick(events, 'v');
            if (!Object.keys(e).length && !Object.keys(v).length) continue;
            for (const k of Object.keys(e)) had.add(`e|${k}`);
            for (const k of Object.keys(v)) had.add(`v|${k}`);
            const body = JSON.stringify({ engine: stamps.engine, fingerprint: stamps.families?.[family] ?? null, family, edges: e, events: v });
            fetch('/api/cache/changesets', { method: 'PUT', headers: { 'content-type': 'application/json' }, body }).catch(() => {});
        }
    }
    counts.saveMs += performance.now() - t0;
}

/** Rust's own stores kept 5 s after the last state worked out, or every 30 s while states keep coming (a tab lost loses nothing older). */
function scheduleSave() {
    clearTimeout(saveTimer);
    if (Date.now() - lastSave > 30000) saveStores();
    else saveTimer = setTimeout(saveStores, 5000);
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
        const at = year == null ? {} : { year };
        // a finished state kept under this stamp is read, not evolved again (server.js rustStateApi); one worked out
        // here is kept, as the exact JSON the engine gave, before it is turned into the JS shapes
        const { store } = stampsFor(model);
        const atKey = year == null ? 'end' : String(year);
        // (a year with a fraction is not kept: the store's address takes whole years)
        const keepable = store && (year == null || Number.isInteger(year));
        const t0 = performance.now();
        let raw = keepable ? readKept(store, id, atKey, 'base') : null;
        let worked = false;
        if (raw == null) {
            const ask = { id, omit: LAZY, compact: true, ...at };
            raw = askState(model, presentYear, rootId, ask);
            worked = true;
            if (keepable) keep(store, id, atKey, 'base', raw);
        }
        const st = revive(sounds(JSON.parse(raw)), model);
        counts.states++;
        counts.stateMs += performance.now() - t0;
        // the histories and the founding state (most of a state's size) cross only when first read
        if (st) for (const k of LAZY) {
            let v, had = false;
            Object.defineProperty(st, k, {
                configurable: true, enumerable: true,
                get() {
                    if (!had) {
                        let text = keepable ? readKept(store, id, atKey, k) : null;
                        if (text == null) {
                            text = askState(model, presentYear, rootId, { id, keys: [k], compact: true, ...at });
                            if (keepable) keep(store, id, atKey, k, text);
                            scheduleSave();
                        }
                        const got = sounds(JSON.parse(text) || {})[k];
                        v = k === 'histories' ? toMap(got || []) : k === 'founding' ? revive(got, model) : got;
                        had = true;
                    }
                    return v;
                },
                set(x) { v = x; had = x != null; },
            });
        }
        memo.set(key, st);
        if (worked) scheduleSave();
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
