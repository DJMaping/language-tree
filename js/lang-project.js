/**
 * Browser-side glue between the chart and the language engine.
 *
 * Owns one engine project per family root, built lazily and cached. The engine
 * itself (js/engine/) knows nothing about the DOM, fetch or the chart's data
 * format — this module is the only place the two meet.
 *
 * Derivation is lazy all the way down: opening the panel on one leaf computes
 * that leaf and its ancestors, and nothing else. A whole 112-node family takes
 * about a second and a half, but you only ever pay for the chain you look at.
 */

import { createProject, stateAtYear, cognateSet, diffStages } from './engine/project.js';
import { rustWanted, prepareRust, rustReady, rustProjectFor } from './rust-project.js';
import { parseWord } from './engine/features.js';
import { buildRomanisation } from './engine/phonology/romanise.js';

// data/ as the page sees it; from the panel's worker (js/lang-worker.js),
// whose own address is js/, found from this file instead
const IN_WORKER = typeof WorkerGlobalScope !== 'undefined' && typeof document === 'undefined';
const DATA = (p) => (IN_WORKER ? new URL(`../data/${p}`, import.meta.url).href : `data/${p}`);

let CONFIGS = {};
let SIDECARS = {};
let EVIDENCE = {};
let LASTNU = null;
let CONTACT = null;
let CONTACT_TYPOLOGY = null;
// Andah's tamed animals and crops, their hearths and spread (scripts/build-domestication.js)
let DOMESTICATION = null;
// where each language lives (scripts/build-environment.js) and its faith (scripts/build-script-history.js)
let ENVIRONMENT = null;
let FAITHS = null;
let DIALECTS = null;
let configsLoaded = false;

/**
 * Projects are keyed by WHAT THEIR FAMILY IS: the family's own languages, the
 * borrowings that touch it, and the families it borrows from (DJ, 16 Oct 2026:
 * the app froze for seconds on every edit, because keying by the model object
 * threw every family's derivation away whenever anything at all changed). An
 * edit to one family now rebuilds that family alone; every other family keeps
 * its derived languages. The most recent ones are kept, the oldest dropped.
 */
const projects = new Map(); // signature → project
const PROJECTS_KEPT = 48;
const signatures = new WeakMap(); // model → Map(rootId → signature)
const inFlight = new Set(); // cross-family contact being resolved, so two families cannot ask each other forever

function hash(text) {   // FNV-1a, 52 bits: a short key for a long signature
    let h1 = 0x811c9dc5, h2 = 0x01000193;
    for (let i = 0; i < text.length; i++) {
        const c = text.charCodeAt(i);
        h1 = Math.imul(h1 ^ c, 16777619);
        h2 = Math.imul(h2 ^ c, 2246822519);
    }
    return `${(h1 >>> 0).toString(36)}${(h2 >>> 0).toString(36)}:${text.length}`;
}

/** What a family's derivation depends on, as a short key. */
function signatureOf(model, rootId, presentYear, shallow) {
    let perModel = signatures.get(model);
    if (!perModel) { perModel = new Map(); signatures.set(model, perModel); }
    const key = `${rootId}|${presentYear}|${shallow ? 1 : 0}`;
    if (perModel.has(key)) return perModel.get(key);
    const own = model.languages.filter((l) => familyRootOf(model, l.id) === rootId);
    const ids = new Set(own.map((l) => l.id));
    // (the map's own contacts count as arrows here: scripts/contact-strength.js)
    const touching = [...(model.borrowings || []), ...(CONTACT?.map || []), ...(CONTACT?.borders || [])].filter((b) => ids.has(b.toId) || ids.has(b.fromId))
        .map((b) => (CONTACT?.arrows?.[b.id] ? { ...b, weight: CONTACT.arrows[b.id].strength } : b));
    // a family's contact reads its donors as they stood: their families count too
    const donors = shallow ? [] : [...new Set(touching.filter((b) => ids.has(b.toId) && !ids.has(b.fromId))
        .map((b) => familyRootOf(model, b.fromId)).filter(Boolean))].sort();
    const donorText = donors.map((d) => JSON.stringify(model.languages.filter((l) => familyRootOf(model, l.id) === d))).join('|');
    const sig = `${key}|${hash(JSON.stringify(own) + JSON.stringify(touching) + donorText + JSON.stringify(configFor(rootId, model)))}`;
    perModel.set(key, sig);
    return sig;
}

/**
 * Load the per-family configuration. Missing or unreadable is not an error —
 * it just means no family has languages yet, and the panel says so.
 */
export async function loadLangConfigs() {
    // each family's sound changes as generated before (server.js /api/cache/changesets): half the work of deriving a language
    try {
        const res = await fetch('/api/cache/changesets', { cache: 'no-store' });
        // (only which engine and chart revision the stores are of: each family's own are fetched the first time it is derived)
        if (res.ok) { const j = await res.json(); STORED = {}; STORED_ENGINE = j.engine || null; STORED_REV = j.rev ?? null; }
    } catch { /* no cache: every family generates its changes */ }
    try {
        const res = await fetch(DATA('lang-config.json'), { cache: 'no-store' });
        if (res.ok) {
            const json = await res.json();
            CONFIGS = Object.fromEntries(Object.entries(json).filter(([k]) => !k.startsWith('_')));
        }
    } catch { /* no config: languages are simply switched off */ }
    /**
     * A family's pin file, if it has been pinned (scripts/lang-pin.js): its
     * frozen evidence and pinned sound changes. None is the normal case.
     */
    // Each family's evidence corpus (scripts/build-evidence.js).
    try {
        const res = await fetch(DATA('evidence.json'), { cache: 'no-store' });
        if (res.ok) EVIDENCE = (await res.json()).families || {};
    } catch { /* no evidence corpus: families mine their names only */ }
    // Lastnu's words (scripts/build-lastnu.js), which every family may borrow.
    try {
        const res = await fetch(DATA('lastnu.json'), { cache: 'no-store' });
        if (res.ok) LASTNU = await res.json();
    } catch { /* no Lastnu yet: modern words are all coined at home */ }
    // How long and how widely each contact lasted, from the Through-time maps (scripts/contact-strength.js).
    try {
        const res = await fetch(DATA('history/contact.json'), { cache: 'no-store' });
        if (res.ok) CONTACT = await res.json();
    } catch { /* no weights: every arrow lends its typical amount */ }
    // What each language's grammar was like at the last views build (scripts/build-views.js), for its contacts.
    try {
        const res = await fetch(DATA('history/contact-typology.json'), { cache: 'no-store' });
        if (res.ok) CONTACT_TYPOLOGY = (await res.json()).languages || null;
    } catch { /* no donors' typology: contact passes no tone, counting words or wear */ }
    try {
        const res = await fetch(DATA('canon/domestication.json'), { cache: 'no-store' });
        if (res.ok) DOMESTICATION = await res.json();
    } catch { /* no domestication data: no tamed species beyond the word list */ }
    try {
        const res = await fetch(DATA('canon/environment.json'), { cache: 'no-store' });
        if (res.ok) ENVIRONMENT = await res.json();
    } catch { /* no climate data: no fine words of the land */ }
    // how much of each language's land is high ground (sim/, andah-sim export), for the ejectives' lean
    try {
        const res = await fetch(DATA('history/ground.json'), { cache: 'no-store' });
        if (res.ok && ENVIRONMENT) ENVIRONMENT = { ...ENVIRONMENT, ground: (await res.json()).languages || {} };
    } catch { /* no ground data: no lean from it */ }
    // where each language is centred (sim/), for how far a trade language's modern words reach
    try {
        const res = await fetch(DATA('history/positions.json'), { cache: 'no-store' });
        if (res.ok && ENVIRONMENT) ENVIRONMENT = { ...ENVIRONMENT, positions: (await res.json()).languages || {} };
    } catch { /* no positions: trade words go through contact only */ }
    try {
        const res = await fetch(DATA('history/script-history.json'), { cache: 'no-store' });
        if (res.ok) FAITHS = (await res.json()).faiths || null;
    } catch { /* no faiths: no faith words */ }
    try {
        const res = await fetch(DATA('history/dialects.json'), { cache: 'no-store' });
        if (res.ok) DIALECTS = await res.json();
    } catch { /* no old dialects: none leaves words in its standard (lexicon/relics.js) */ }
    let pinned = [];
    try {
        const res = await fetch(DATA('lang/index.json'), { cache: 'no-store' });
        if (res.ok) pinned = (await res.json()).pinned || [];
    } catch { /* nothing pinned */ }
    await Promise.all(pinned.filter((rootId) => CONFIGS[rootId]).map(async (rootId) => {
        try {
            const res = await fetch(DATA(`lang/${rootId}.lang.json`), { cache: 'no-store' });
            if (res.ok) SIDECARS[rootId] = await res.json();
        } catch { /* unreadable pin: the family regenerates */ }
    }));
    // the Rust engine, when asked for (?rust=1): js/rust-project.js
    if (rustWanted()) await prepareRust();
    configsLoaded = true;
    return CONFIGS;
}

export const configsAreLoaded = () => configsLoaded;
/**
 * A family's config is keyed by its root's ORIGINAL id, which a renamed root
 * keeps as `uid`; so a rename no longer disconnects the family from its config.
 */
const keyOfRoot = (model, rootId) => model?.byId?.get(rootId)?.uid ?? rootId;
export const configFor = (rootId, model) => CONFIGS[keyOfRoot(model, rootId)] || CONFIGS[rootId] || (rootId === 'lastnu' && LASTNU?.language ? LASTNU_CONFIG : null);

/**
 * Lastnu, the language everyone uses, is built once from its sources
 * (scripts/build-lastnu.js) and shown as it was built: its dictionary, its
 * regular grammar and its spelling, nothing derived. The windows that open a
 * language (the dictionary, the translator, the profile sheet, the panel)
 * open it like any other.
 */
const LASTNU_CONFIG = { name: 'Lastnu', constructed: true };
let lastnuProject = null;
function lastnuState(L, node) {
    const parse = (ipa) => { try { return parseWord(ipa); } catch { return []; } };
    const inventory = { consonants: L.consonants.flatMap(parse), vowels: L.vowels.flatMap(parse) };
    const romanisation = buildRomanisation(inventory);
    const nameOf = (id) => node?.model?.byId?.get(id)?.name ?? id;
    const entries = L.entries.map((e) => ({
        ...e, form: parse(e.ipa), retired: false, paradigm: false, wider: false, irregular: false, derivedFrom: null,
        originText: e.road?.length > 1 ? `born in ${nameOf(e.road[0])}, taken into Lastnu` : e.domain === 'modern' ? 'coined in Lastnu from its own roots' : `from ${nameOf(e.from)}${e.sourceIpa ? ` /${e.sourceIpa}/` : ''}`,
    }));
    // each class as the panel and the translator read one: its example word, and each cell's form and sound
    const byId = new Map(entries.map((e) => [e.id, e]));
    const classes = Object.fromEntries(Object.entries(L.paradigm.classes).map(([k, c]) => [k, {
        ...c, exemplarGloss: byId.get(c.exemplarId)?.gloss ?? '', exemplarForm: byId.get(c.exemplarId)?.ipa ?? '',
        cells: Object.fromEntries(Object.entries(c.cells).map(([cell, ipa]) => [cell, { form: parse(ipa), ipa }])),
    }]));
    return {
        langId: 'lastnu', isProto: false, parentId: null, node: node?.lang ?? null, inventory, phonotactics: L.phonotactics, romanisation, phonemicRomanisation: romanisation,
        spellings: null, orthographyFrozen: false, entries, histories: new Map(), paradigm: { categories: L.paradigm.categories, classes }, syntax: L.syntax,
        changeSet: null, stats: null, constructed: true,
    };
}
function lastnuProjectFor(model) {
    if (!LASTNU?.language) return null;
    if (!lastnuProject || lastnuProject.model !== model) {
        const state = lastnuState(LASTNU.language, { model, lang: model?.byId?.get('lastnu') });
        lastnuProject = { model, constructed: true, stateOf: () => state, lineageAtYear: () => state, foundingOf: () => state, changeSetOf: () => null, setChangeSet() {}, nodeOf: (id) => model?.byId?.get(id) ?? null };
    }
    return lastnuProject;
}
export const configuredFamilies = () => Object.keys(CONFIGS);

/** Walk to the family root of a language. (model.familyRootOf is a Map of the same.) */
export function familyRootOf(model, langId) {
    const cached = model.familyRootOf?.get(langId);
    if (cached) return cached;
    let cur = model.byId.get(langId);
    let guard = 0;
    while (cur?.parentId && guard++ < 500) cur = model.byId.get(cur.parentId);
    return cur?.id ?? null;
}

/**
 * The engine project for whichever family this language belongs to, or null if
 * that family has no configuration.
 *
 * Projects are cached against the identity of the doc, so an edit to the chart
 * (a new node, a moved date) rebuilds them rather than serving a stale tree.
 */
export function projectFor(model, langId, presentYear, { shallow = false } = {}) {
    const rootId = familyRootOf(model, langId);
    if (!rootId) return null;
    if (rootId === 'lastnu') return lastnuProjectFor(model);
    const config = configFor(rootId, model);
    if (!config) return null;

    const cacheKey = signatureOf(model, rootId, presentYear, shallow);
    if (projects.has(cacheKey)) {
        const kept = projects.get(cacheKey);
        projects.delete(cacheKey);
        projects.set(cacheKey, kept);   // most recently used last
        return kept;
    }

    const tree = model.languages.filter((l) => familyRootOf(model, l.id) === rootId);
    if (!shallow && rustReady()) {
        const project = rustProjectFor(model, rootId, presentYear, config, tree);
        projects.set(cacheKey, project);
        while (projects.size > PROJECTS_KEPT) projects.delete(projects.keys().next().value);
        return project;
    }
    // the family's name for its stored derivations, as the scripts name it (scripts/world.js familyOfLang): its id where configured, else its first id
    const familyKey = CONFIGS[rootId] ? rootId : keyOfRoot(model, rootId);
    // the language's own line fetched at once (its stores and its ancestors'), the rest as the engine asks
    const line = [];
    for (let n = model.byId.get(langId); n && line.length < 80; n = n.parentId ? model.byId.get(n.parentId) : null) line.push(n.uid ?? n.id);
    fetchStored(familyKey, line, asStored(model, shallow));
    const project = createProject({
        tree,
        names: tree.map((l) => l.name),
        config: { ...config, rootId, presentYear },
        sidecar: SIDECARS[keyOfRoot(model, rootId)] || {},
        evidenceNames: (EVIDENCE[keyOfRoot(model, rootId)] || EVIDENCE[rootId])?.cities || [],
        lastnu: LASTNU,
        contact: CONTACT,
        contactTypology: CONTACT_TYPOLOGY,
        domestication: DOMESTICATION,
        environment: ENVIRONMENT,
        faiths: FAITHS,
        dialects: DIALECTS,
        // Contact from another family: that family's project, as the donor stood
        // then. One step of contact only (see scripts/world.js): a shallow
        // project, the donor's, resolves no foreign contact of its own.
        resolveExternal: shallow ? null : (langId, year) => {
            const flight = `${langId}@${year}`;
            if (inFlight.has(flight) || familyRootOf(model, langId) === rootId) return null;
            inFlight.add(flight);
            try {
                const other = projectFor(model, langId, presentYear, { shallow: true });
                return other ? stateAtYear(other, langId, year) : null;
            } finally {
                inFlight.delete(flight);
            }
        },
        borrowings: model.borrowings || [],
        cachedEdges: (k) => storedFor(familyKey, k, 'edge'),
        // contact, only for the chart the fingerprints were of (its saved revision): an edit since may have changed a donor
        cachedEvents: asStored(model, shallow) ? (k) => storedFor(familyKey, k, 'event') : null,
    });
    // a shallow project (a donor's, without its own foreign contact) keeps no contact of its own
    unsaved.add({ familyKey, project, asLoaded: asStored(model, shallow) });
    clearTimeout(saveTimer);
    saveTimer = setTimeout(saveGenerated, 4000);
    projects.set(cacheKey, project);
    while (projects.size > PROJECTS_KEPT) projects.delete(projects.keys().next().value);
    return project;
}

/**
 * The sound changes a project generated afresh, sent to the server to keep
 * (and kept here, so a second project of the family has them at once). Only
 * when the server's engine is the one this page loaded: a page left open over
 * an engine change sends nothing.
 */
let STORED = {}, STORED_ENGINE = null, STORED_REV = null, saveTimer = null;
const asStored = (model, shallow) => !shallow && STORED_REV != null && model?.rev === STORED_REV;
/**
 * A language's stores, fetched as the engine asks for them (a whole family's
 * are a few to twenty megabytes, so neither all when the page opens nor a
 * family at a time): its sound changes, and its contact and species when a
 * full project wants them, one request for each language of the family the
 * derivation passes through. The engine asks synchronously, so each waits on
 * the server a moment, once.
 */
function storedFor(family, key, kind) {
    const node = kind === 'edge' ? key : key.startsWith('species|') ? key.split('|')[1] : key.split('|')[0];
    fetchStored(family, [node], kind === 'event');
    const fam = STORED[family];
    return kind === 'edge' ? fam.edges[key] : fam.events[key];
}
/** The stores of these languages of a family not yet fetched, in one request (a language's line at once). */
function fetchStored(family, nodes, withEvents) {
    const fam = (STORED[family] ??= { fingerprint: null, edges: {}, events: {}, nodes: new Set() });
    const tag = withEvents ? 'v' : 'e';
    const want = nodes.filter((n) => !fam.nodes.has(`${n}|${tag}`) && !fam.nodes.has(`${n}|v`));
    if (!STORED_ENGINE || !want.length) return;
    for (const n of want) fam.nodes.add(`${n}|${tag}`);
    try {
        const x = new XMLHttpRequest();
        x.open('GET', `/api/cache/changesets?family=${encodeURIComponent(family)}&node=${want.map(encodeURIComponent).join(',')}${withEvents ? '' : '&parts=edges'}`, false);
        x.send();
        if (x.status === 200) {
            const j = JSON.parse(x.responseText);
            fam.fingerprint = j.fingerprint ?? fam.fingerprint;
            Object.assign(fam.edges, j.edges || {});
            if (j.events) Object.assign(fam.events, j.events);
        }
    } catch { /* not kept: worked out afresh */ }
}
/** What the page has of the stored derivations (for checking the cache from the console). */
export const storedInfo = () => ({ rev: STORED_REV, engine: STORED_ENGINE, families: Object.fromEntries(Object.entries(STORED).map(([k, v]) => [k, { edges: Object.keys(v.edges || {}).length, events: Object.keys(v.events || {}).length }])),
    projects: [...unsaved].map(({ familyKey, project: p, asLoaded }) => ({ familyKey, asLoaded, misses: p.eventMisses?.().slice(0, 3) || [], made: Object.keys(p.generatedEvents?.() || {}), madeEdges: Object.keys(p.generatedEdges?.() || {}) })) });
const unsaved = new Set();
function saveGenerated() {
    for (const item of [...unsaved]) {
        const fam = (STORED[item.familyKey] ??= { fingerprint: null, edges: {}, events: {}, nodes: new Set() });
        const fresh = (made, kept) => Object.fromEntries(Object.entries(made).filter(([k, v]) => ![kept[k] || []].flat().some((x) => x?.sig === v.sig)));
        const edges = fresh(item.project.generatedEdges(), fam.edges ??= {});
        const events = item.asLoaded ? fresh(item.project.generatedEvents(), fam.events ??= {}) : {};
        if (!Object.keys(edges).length && !Object.keys(events).length) continue;
        for (const [k, v] of Object.entries(edges)) fam.edges[k] = [v, ...[fam.edges[k] || []].flat()].slice(0, 4);
        for (const [k, v] of Object.entries(events)) fam.events[k] = [v, ...[fam.events[k] || []].flat()].slice(0, 4);
        if (STORED_ENGINE) fetch('/api/cache/changesets', { method: 'PUT', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ engine: STORED_ENGINE, fingerprint: fam.fingerprint, family: item.familyKey, edges, events }) }).catch(() => {});
    }
    // a project's later languages generate later: keep the last few in view a while
    if (unsaved.size > 12) for (const x of [...unsaved].slice(0, unsaved.size - 12)) unsaved.delete(x);
}
setInterval(() => { if (unsaved.size) saveGenerated(); }, 20000);

export { stateAtYear, cognateSet, diffStages };

/**
 * Living sister languages to compare a stage against.
 *
 * "Sisters" here means the other leaves of the family, not literal siblings:
 * the comparative table is most informative across the widest spread of
 * daughters, which is exactly how a real comparative table is built.
 */
export function comparisonSet(model, langId, limit = 5) {
    const rootId = familyRootOf(model, langId);
    if (!rootId) return [];
    const isLeaf = (l) => !model.languages.some((x) => x.parentId === l.id);
    const leaves = model.languages
        .filter((l) => familyRootOf(model, l.id) === rootId && isLeaf(l) && l.id !== langId)
        .sort((a, b) => (b.born ?? 0) - (a.born ?? 0));
    return [langId, ...leaves.slice(0, limit).map((l) => l.id)];
}
