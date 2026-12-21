/**
 * Parity export for js/engine/contact.js, lexicon/{modern,faith,species}.js and text/places.js (engine/README.md):
 *
 *   node --max-old-space-size=14000 scripts/engine-parity/export-contact.mjs [module ...] [--lang a,b,...]
 *
 * writes target/engine-parity/<module>.json for contact, modern, faith, species, places. The real calls the build
 * makes into the first four are recorded while several families build (with the changeset cache stubbed out, as
 * export-replacement.mjs does, so every contact, species and modern word is worked out and none read back), and
 * re-run here on fresh streams: an rng is written as its seed label, a stream function as the label it prefixes,
 * and a call that takes an rng records that stream's next draw after it (`$after`). Synthetic cases on fixed seeds
 * cover the rest, on the same languages. places runs on every living language built, and Lastnu as
 * scripts/build-gazetteer.js reads it.
 *
 * Phonemes are written once per file (case 0 `$phonemes`, then `{"$ph": i}`). Language states once each
 * (`$state` cases, then `{"$st": i, shape?}` in the arguments): their entries, inventory, phonotactics and profile.
 * An entry whose form holds the same phoneme OBJECT twice carries `$same` (for each place, the first place holding
 * that object): contact.js foreignSounds counts sounds by object (`new Set(w.form)`), so identity is part of the input.
 */
import module from 'node:module';
import fs from 'node:fs';
import { fileURLToPath } from 'node:url';
import { plain, write, YEAR } from './plain.mjs';

const ALL = ['contact', 'modern', 'faith', 'species', 'places'];
const argv = process.argv.slice(2);
const langArg = argv.find((a) => a.startsWith('--lang'));
const want = new Set(argv.filter((a) => !a.startsWith('--') && !(langArg === '--lang' && a === argv[argv.indexOf('--lang') + 1])));
const doing = (m) => !want.size || want.has(m);
const LANGS = (langArg ? (langArg.includes('=') ? langArg.split('=')[1] : argv[argv.indexOf('--lang') + 1]) : 'seljan,emaran,verstian,mylanese,vesozatan,standard-dahen,hadan,lycroan').split(',');

// ---------------------------------------------------------------------------------------------------------------
// Recording
// ---------------------------------------------------------------------------------------------------------------
const TARGETS = ['contact.js', 'lexicon/modern.js', 'lexicon/faith.js', 'lexicon/species.js'];
const isRng = (x) => x && typeof x === 'object' && typeof x.next === 'function' && 'seedLabel' in x;
function probe(f) {
    const r = f('\u0001');
    const l = r.seedLabel;
    return l.endsWith('\u0000\u0001') ? { $stream: l.slice(0, -2) } : { $shared: l };
}

// the state table: a state's entries, inventory, phonotactics and profile written once, by identity
const ids = new WeakMap();
let nextId = 1;
const idOf = (o) => { if (!o || typeof o !== 'object') return String(o); if (!ids.has(o)) ids.set(o, nextId++); return ids.get(o); };
const stateKey = new Map();
const stateLive = [];    // index -> live slim state (identity kept)
const stateCases = [];   // index -> $state case (plain)
// entries by identity, each written once: a state's entries are indices into this pool
const entryIdx = new WeakMap();
const entryPlain = [];
const entryOf = (e) => {
    if (!entryIdx.has(e)) { const p = plain(e); const s = sameOf(e.form); if (s) p.$same = s; entryIdx.set(e, entryPlain.length); entryPlain.push(p); }
    return entryIdx.get(e);
};
function sameOf(form) {
    if (!Array.isArray(form)) return null;
    const s = form.map((p) => form.indexOf(p));
    return s.some((x, j) => x !== j) ? s : null;
}
function tableState(st) {
    const k = [idOf(st.entries), idOf(st.inventory), idOf(st.phonotactics), idOf(st.profile)].join('|');
    if (stateKey.has(k)) return stateKey.get(k);
    const i = stateLive.length;
    stateKey.set(k, i);
    const live = { entries: st.entries };
    if (st.inventory) live.inventory = st.inventory;
    if ('phonotactics' in st) live.phonotactics = st.phonotactics;
    if ('profile' in st) live.profile = st.profile;
    stateLive.push(live);
    const entries = (st.entries || []).map(entryOf);
    const inv = st.inventory ? { consonants: plain(st.inventory.consonants), vowels: plain(st.inventory.vowels), ...(st.inventory.segmentMap ? { segmentMap: plain(st.inventory.segmentMap) } : {}) } : undefined;
    stateCases.push({ fn: '$state', args: [i, plain({ entries, inventory: inv, phonotactics: st.phonotactics, profile: st.profile })], out: null });
    return i;
}
const isState = (x) => x && typeof x === 'object' && !Array.isArray(x) && Array.isArray(x.entries) && !isRng(x);
function snapState(st) {
    if (!isState(st)) return plain(st);
    return { $st: tableState(st), ...('shape' in st ? { shape: plain(st.shape) } : {}) };
}
const LASTNU = JSON.parse(fs.readFileSync('data/lastnu.json', 'utf8'));
function snap(x) {
    if (typeof x === 'number' && Number.isNaN(x)) return { $nan: true };
    if (typeof x === 'function') return probe(x);
    if (isRng(x)) return { seedLabel: x.seedLabel };
    if (isState(x)) return snapState(x);
    if (x && typeof x === 'object' && !Array.isArray(x) && !(x instanceof Map) && !(x instanceof Set) && !('ipa' in x)) {
        if (x.words && x.language && x.roots) return { $lastnu: true };
        if ('rng' in x || 'lastnu' in x) {
            const o = {};
            for (const [k, v] of Object.entries(x)) if (v !== undefined) o[k] = snap(v);
            return o;
        }
    }
    return plain(x);
}
// the part of a state each function reads
const slim = (s) => (s && typeof s === 'object' && Array.isArray(s.entries) ? { entries: s.entries, inventory: s.inventory, phonotactics: s.phonotactics, profile: s.profile, ...('shape' in s ? { shape: s.shape } : {}) } : s);
const SHAPE = {
    makeLoans: (a) => [slim(a[0]), slim(a[1]), ...a.slice(2)],
    adapt: (a) => [a[0], slim(a[1]), ...a.slice(2)],
    arealFeatures: (a) => [slim(a[0]), slim(a[1])],
    coinModern: (a) => [a[0].gloss, slim(a[1]), { born: a[2]?.born }, ...a.slice(3)],
    internationalism: (a) => [a[0].gloss, slim(a[1]), { born: a[2]?.born }, ...a.slice(3)],
    faithLoans: (a) => [a[0], a[1] ? { entries: a[1].entries } : a[1], slim(a[2]), ...a.slice(3)],
    coinSpecies: (a) => [a[0], slim(a[1]), ...a.slice(2)],
    borrowSpecies: (a) => [a[0], a[1] ? { entries: a[1].entries } : a[1], a[2], slim(a[3]), ...a.slice(4)],
    speciesOfFamily: (a) => ['$domestication', ...a.slice(1)],
};
const recorded = new Map();
const seenN = new Map();
const CAP = { makeLoans: 60, adapt: 600, nearest: 200, arealFeatures: 60, coinModern: 400, internationalism: 400, faithLoans: 120, coinSpecies: 150, borrowSpecies: 150, speciesOfFamily: 40, speciesConcepts: 40 };
globalThis.__parityRecord = (fn, args, call) => {
    const i = seenN.get(fn) || 0;
    seenN.set(fn, i + 1);
    const cap = CAP[fn] ?? 40;
    const list = recorded.get(fn) || [];
    if (!(list.length < cap && (i < cap / 2 || i % 7 === 0))) return call();
    const shaped = SHAPE[fn] ? SHAPE[fn](args) : args;
    const entry = { fn, live: shaped, args: shaped.map(snap) };
    list.push(entry);
    recorded.set(fn, list);
    const out = call();
    entry.orig = JSON.stringify(plain(out));
    return out;
};
const wanted = (url) => !url.includes('?') && TARGETS.some((t) => url.endsWith('/js/engine/' + t));
module.registerHooks({
    resolve(spec, ctx, next) {
        const r = next(spec, ctx);
        return wanted(r.url) ? { ...r, url: r.url + '?parity-wrap', shortCircuit: true } : r;
    },
    load(url, ctx, next) {
        // the changeset cache (scripts/cs-cache.js) neither read nor written: every edge and every contact is worked
        // out afresh, so the real calls are made (and recorded), and nothing under data/ is touched
        if (url.endsWith('/scripts/cs-cache.js')) {
            return { format: 'module', shortCircuit: true, source: `import path from 'node:path';
export const CS_DIR = path.join(process.cwd(), 'target', 'engine-parity', 'no-cache');
export function readFamilyCache() { return { edges: {}, events: {} }; }
export function mergeFamilyCache() {}` };
        }
        if (!url.endsWith('?parity-wrap')) return next(url, ctx);
        const base = url.slice(0, -'?parity-wrap'.length);
        const src = fs.readFileSync(fileURLToPath(base), 'utf8');
        const fns = [...src.matchAll(/^export function (\w+)/gm)].map((m) => m[1]);
        const consts = [...src.matchAll(/^export const (\w+)/gm)].map((m) => m[1]);
        let code = `import * as M from ${JSON.stringify(base + '?orig')};\nconst R = globalThis.__parityRecord;\n`;
        for (const f of fns) code += `export function ${f}(...a) { return R(${JSON.stringify(f)}, a, () => M.${f}(...a)); }\n`;
        for (const c of consts) code += `export const ${c} = M.${c};\n`;
        return { format: 'module', source: code, shortCircuit: true };
    },
});

const world = await import('../world.js');
const states = new Map();
const t0 = Date.now();
for (const id of LANGS) { try { states.set(id, world.stateInWorld(id, YEAR)); } catch (e) { console.log(`${id}: ${e.message}`); } }
console.log(`built ${states.size} languages in ${((Date.now() - t0) / 1000).toFixed(1)} s`);

const C = await import('../../js/engine/contact.js?orig');
const MO = await import('../../js/engine/lexicon/modern.js?orig');
const FA = await import('../../js/engine/lexicon/faith.js?orig');
const SP = await import('../../js/engine/lexicon/species.js?orig');
const PL = await import('../../js/engine/text/places.js');
const { derive } = await import('../../js/engine/rng.js');
const { parseWord } = await import('../../js/engine/features.js');
const { syllabify } = await import('../../js/engine/phonology/phonotactics.js');
const DOMESTICATION = JSON.parse(fs.readFileSync('data/canon/domestication.json', 'utf8'));

// ---------------------------------------------------------------------------------------------------------------
// Phonemes, revival, cases
// ---------------------------------------------------------------------------------------------------------------
class Table {
    constructor() { this.index = new Map(); this.list = []; }
    at(p) { const k = JSON.stringify(p); if (!this.index.has(k)) { this.index.set(k, this.list.length); this.list.push(p); } return this.index.get(k); }
}
const isPh = (x) => x && typeof x === 'object' && !Array.isArray(x) && typeof x.ipa === 'string' && (x.type === 'C' || x.type === 'V') && x.f && typeof x.f === 'object';
function packPh(x, t) {
    if (Array.isArray(x)) return x.map((v) => packPh(v, t));
    if (x && typeof x === 'object') {
        if (isPh(x)) return { $ph: t.at(x) };
        const o = {};
        for (const [k, v] of Object.entries(x)) o[k] = packPh(v, t);
        return o;
    }
    return x;
}
function revive(x, key) {
    if (x && typeof x === 'object' && !Array.isArray(x)) {
        if ('$stream' in x) { const p = x.$stream; return (k) => derive(p, k); }
        if ('$shared' in x) { const r = derive(x.$shared); return () => r; }
        if ('$st' in x) return { ...stateLive[x.$st], ...('shape' in x ? { shape: x.shape } : {}) };
        if ('$lastnu' in x) return LASTNU;
        if ('$nan' in x) return NaN;
        if (Object.keys(x).length === 1 && typeof x.seedLabel === 'string') return derive(x.seedLabel);
        const o = {};
        for (const [k, v] of Object.entries(x)) o[k] = revive(v, k);
        return o;
    }
    if (Array.isArray(x)) return x.map((v) => revive(v));
    return x;
}
/** The next draw of every rng among the (revived) args, and of an options object's `rng`, after the call. */
const after = (live) => live.flatMap((a) => (isRng(a) ? [a] : a && typeof a === 'object' && isRng(a.rng) ? [a.rng] : [])).map((r) => r.next());

const outs = {};
const push = (m, c) => (outs[m] ||= []).push(c);
/** A case: args shown by `snap`, the function run on them revived (`fix` turns revived args into the JS call's). */
function run(fn, args, f, { fix = (L) => L, enc = (o) => plain(o) } = {}) {
    const shown = args.map(snap);
    const L = shown.map((a, i) => (fn === 'adapt' && i === 2 && Array.isArray(a) ? new Set(a) : revive(a)));
    let out;
    try {
        const o = f(...fix(L));
        out = enc(o, L);
        const a = after(L);
        if (a.length) out = { out, $after: a };
    } catch (e) { out = { $throw: e.message }; }
    return { fn, args: shown, out };
}
const rerunDiffers = new Map();
function rec(fn, f, opts = {}) {
    return (recorded.get(fn) || []).map((c) => {
        const r = run(fn, c.live, f, opts);
        const again = (() => { const s = c.live.map(snap); try { const L = s.map((a, i) => (fn === 'adapt' && i === 2 && Array.isArray(a) ? new Set(a) : revive(a))); return JSON.stringify(plain(f(...(opts.fix || ((x) => x))(L)))); } catch { return null; } })();
        if (again !== c.orig) rerunDiffers.set(fn, (rerunDiffers.get(fn) || 0) + 1);
        return r;
    });
}
const g = derive('parity', 'contact', 'inputs');
const realStates = [...states.values()].filter((s) => s.entries && s.phonotactics);
const slimOf = (s) => ({ entries: s.entries, inventory: s.inventory, phonotactics: s.phonotactics, profile: s.profile });
const byGloss = (MO.MODERN).reduce((m, x) => m.set(x.gloss, x), new Map());
const modernFix = (L) => [byGloss.get(L[0]), ...L.slice(1)];

// identity: how often a donor word holds one consonant as two objects
{
    let differ = 0, words = 0;
    for (const c of recorded.get('makeLoans') || []) for (const e of c.live[0].entries) {
        words += 1;
        const objs = new Set(e.form), byIpa = new Set((e.form || []).map((p) => p.ipa));
        if (objs.size !== byIpa.size) differ += 1;
    }
    console.log(`identity: ${differ} of ${words} donor words in the recorded makeLoans hold a phoneme as two objects`);
}

// ---------------------------------------------------------------------------------------------------------------
// contact
// ---------------------------------------------------------------------------------------------------------------
const KINDS = [undefined, 'loan', 'superstrate', 'substrate', 'areal', 'odd'];
const STRENGTHS = [undefined, null, 0, 0.2, 1, 1.5, 2, 3, 3.5, 5, 7];
if (doing('contact')) {
    const M = 'contact';
    push(M, { fn: 'consts', args: [], out: { BORROWABILITY: C.BORROWABILITY, LEXICAL_SCALE: C.LEXICAL_SCALE, CONTACT_KINDS: C.CONTACT_KINDS } });
    for (const c of rec('makeLoans', C.makeLoans)) push(M, c);
    for (const c of rec('adapt', C.adapt)) push(M, c);
    for (const c of rec('nearest', C.nearest)) push(M, c);
    for (const c of rec('arealFeatures', C.arealFeatures)) push(M, c);
    const sts = realStates.map(slimOf);
    // nearest: every sound of every language in every other's inventory
    for (const a of sts) for (const b of sts) {
        const sounds = [...a.inventory.consonants, ...a.inventory.vowels];
        push(M, run('nearestAll', [sounds, { consonants: b.inventory.consonants, vowels: b.inventory.vowels }], (ss, inv) => ss.map((p) => C.nearest(p, inv))));
    }
    push(M, run('nearest', [parseWord('a')[0], { consonants: [], vowels: [] }], C.nearest));
    // adapt: real words into every language, under shapes and kept sounds
    const SHAPES = ['absent', null, { onset: 0, coda: 0 }, { onset: 1, coda: 1 }, { onset: 3, coda: 2 }, { onset: 2, coda: 0 }];
    for (const a of sts) for (const b of sts) {
        const words = g.sample(a.entries.filter((e) => e.form?.length), 30);
        for (const sh of SHAPES) {
            const rs = sh === 'absent' ? b : { ...b, shape: sh };
            const keep = g.bool(0.3) ? [...new Set(words.flatMap((w) => w.form).filter((p) => p.type === 'C' && g.bool(0.2)).map((p) => p.ipa))] : undefined;
            push(M, run('adaptAll', [words.map((w) => w.form), rs, keep ?? null], (fs_, st, k) => fs_.map((f) => C.adapt(f, st, k ? new Set(k) : null))));
        }
    }
    // arealFeatures on every pair
    for (const a of sts) for (const b of sts) push(M, run('arealFeatures', [a, b], C.arealFeatures));
    // selectLoans over kinds, counts, strengths and options; the result as indices into the donor's entries
    const selEnc = (o, L) => o.map((e) => L[0].entries.indexOf(e));
    for (let k = 0; k < 160; k++) {
        const d = g.pick(sts);
        const opts = g.pick([{}, { wold: true }, { wold: true, stable: `parity:${k}` }, { stable: `p${k}` }]);
        const args = [d, g.pick(KINDS), { seedLabel: `parity\u0000sel\u0000${k}` }, g.pick([0, 1, 5, 40, 200, g.int(1, 600)]), g.pick([1, 0.5, 1.5, 2, 3, 4]), g.pick([0, 0, 2, 8, 30]), opts];
        push(M, run('selectLoans', args, C.selectLoans, { enc: selEnc }));
    }
    // makeLoans: pairs of languages, every kind and strength, with and without the wider words, shaped and not
    const nw = new Map();
    const noWider = (s) => { if (!nw.has(s.entries)) nw.set(s.entries, s.entries.filter((e) => !e.wider)); return { ...s, entries: nw.get(s.entries) }; };
    for (let k = 0; k < 90; k++) {
        const d = g.pick(sts), r = g.pick(sts);
        const w = g.pick(['both', 'both', 'none', 'donor', 'rec']);
        const dd = w === 'both' || w === 'donor' ? d : noWider(d), rr0 = w === 'both' || w === 'rec' ? r : noWider(r);
        const sh = g.pick(SHAPES);
        const rr = sh === 'absent' ? rr0 : { ...rr0, shape: sh };
        const b = { id: g.bool(0.9) ? `b${k}` : undefined, fromId: g.bool(0.95) ? 'donor' : undefined, toId: 'rec', year: g.bool(0.9) ? g.int(-1000, 1765) : undefined,
            label: g.pick([undefined, '', 'trade words']), kind: g.pick(KINDS), strength: g.pick(STRENGTHS) };
        for (const key of Object.keys(b)) if (b[key] === undefined) delete b[key];
        push(M, run('makeLoans', [dd, rr, b, { seedLabel: `parity\u0000ml\u0000${k}` }], C.makeLoans));
    }
    // strata: the languages' own loans, against dated rules; words as indices into the entries
    for (const s of realStates) {
        const rules = (s.changeSet?.rules || []).map((r) => ({ id: r.id, year: r.year })).concat([{ id: 'x', year: null }, { id: 'y' }, { id: 'z', year: -5000 }]);
        const enc = (o, L) => o.map((x) => ({ ...plain({ ...x, words: undefined }), words: x.words.map((w) => L[0].indexOf(w)) }));
        push(M, run('strata', [s.entries, rules], C.strata, { enc }));
        push(M, run('strata', [s.entries], C.strata, { enc }));
    }
    const fake = [{ id: 'a', loan: { borrowingId: 'x', year: 900 } }, { id: 'b', loan: { borrowingId: 1, year: null } }, { id: 'c', loan: { borrowingId: '1' } }, { id: 'd', loan: { borrowingId: 'x', year: 1 } }, { id: 'e' }, { id: 'f', loan: { year: 5, words: 3 } }]
        .map((e) => ({ form: [], ipa: '', gloss: e.id, pos: 'n', domain: 'x', core: false, rank: 1, irregular: false, derivedFrom: null, ...e }));
    push(M, run('strata', [fake, [{ year: 0 }, { year: 899 }, { year: 900 }, { year: '5' }]], C.strata, { enc: (o, L) => o.map((x) => ({ ...plain({ ...x, words: undefined }), words: x.words.map((w) => L[0].indexOf(w)) })) }));
}

// ---------------------------------------------------------------------------------------------------------------
// modern
// ---------------------------------------------------------------------------------------------------------------
if (doing('modern')) {
    const M = 'modern';
    push(M, { fn: 'consts', args: [], out: { LASTNU_FROM: MO.LASTNU_FROM, MODERN: MO.MODERN, MODERN_PARTS: MO.MODERN_PARTS } });
    for (const c of rec('coinModern', MO.coinModern, { fix: modernFix })) push(M, c);
    for (const c of rec('internationalism', MO.internationalism, { fix: modernFix })) push(M, c);
    const sts = realStates.map(slimOf);
    // every modern thing in every language: open, origin, Lastnu or none, the year and the node's birth
    for (const s of sts) {
        // the language with some of the modern words already, and without some calque parts
        const variants = [s, { ...s, entries: s.entries.filter((e) => !(e.domain === 'modern') && g.bool(0.9)) }];
        for (const [vi, st] of variants.entries()) for (const m of MO.MODERN) {
            const k = `${vi}:${m.gloss}:${realStates.indexOf(realStates.find((x) => x.entries === s.entries))}`;
            const opts = { open: g.pick([0, 0.3, 1, g.float(0, 1)]), lastnu: g.bool(0.85) ? LASTNU : null, rng: { seedLabel: `parity\u0000cm\u0000${k}` },
                ...(g.bool(0.5) ? { year: g.pick([1650, 1700, 1720, 1765, m.year]) } : {}), ...(g.bool(0.2) ? { isOrigin: true } : {}) };
            const node = { born: g.pick([undefined, null, -500, 1000, 1690, 1710]) };
            push(M, run('coinModern', [m.gloss, st, node, opts], MO.coinModern, { fix: modernFix }));
            // beside the word just coined (internationalism only lends a word the language already has one for),
            // and now and then once the Lastnu word is in already
            if (vi === 0 && g.bool(0.4)) {
                const coined = MO.coinModern(m, st, node, { ...opts, rng: derive('parity', 'coined', k) });
                if (coined) {
                    const extra = g.bool(0.1) ? [coined, { ...coined, id: `modern:${m.gloss}:lastnu` }] : g.bool(0.1) ? [{ ...coined, retired: true }] : [coined];
                    const with_ = { ...st, entries: [...st.entries, ...extra] };
                    const io = { open: g.pick([1, 1, 0.6, 0.2]), lastnu: LASTNU, rng: { seedLabel: `parity\u0000in2\u0000${k}` }, end: g.pick([1765, 1720, 1800, 1700]) };
                    push(M, run('internationalism', [m.gloss, with_, { born: g.pick([undefined, null, -500, 1690, 1710, 1750]) }, io], MO.internationalism, { fix: modernFix }));
                }
            }
            const io = { open: g.pick([0, 0.5, 1]), lastnu: g.bool(0.9) ? LASTNU : undefined, rng: { seedLabel: `parity\u0000in\u0000${k}` }, end: g.pick([null, 1765, 1600, 1750, 1800]) };
            push(M, run('internationalism', [m.gloss, st, node, io], MO.internationalism, { fix: modernFix }));
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// faith
// ---------------------------------------------------------------------------------------------------------------
if (doing('faith')) {
    const M = 'faith';
    push(M, { fn: 'consts', args: [], out: { SACRED: FA.SACRED, TRADE_SHARE: FA.TRADE_SHARE, FAITH_WORDS: FA.FAITH_WORDS } });
    for (const c of rec('faithLoans', FA.faithLoans)) push(M, c);
    const sts = realStates.map(slimOf);
    for (let k = 0; k < 200; k++) {
        const faith = g.pick([...Object.keys(FA.SACRED), 'Nobody']);
        const sacred = g.bool(0.9) ? { entries: g.pick(sts).entries } : null;
        const st = g.pick(sts);
        const shaped = g.bool(0.5) ? { ...st, shape: g.pick([null, { onset: 1, coda: 0 }, { onset: 2, coda: 1 }]) } : st;
        push(M, run('faithLoans', [faith, sacred, shaped, g.int(-1000, 1765), { $stream: `parity\u0000faith\u0000${k}` }, g.pick([1, 0.25, 0.5, 2])], FA.faithLoans));
    }
}

// ---------------------------------------------------------------------------------------------------------------
// species
// ---------------------------------------------------------------------------------------------------------------
if (doing('species')) {
    const M = 'species';
    const spFix = (L) => L.map((x) => (x === '$domestication' ? DOMESTICATION : x));
    push(M, { fn: '$domestication', args: [DOMESTICATION], out: null });
    for (const c of rec('speciesOfFamily', SP.speciesOfFamily, { fix: spFix })) push(M, c);
    for (const c of rec('speciesConcepts', SP.speciesConcepts)) push(M, c);
    for (const c of rec('coinSpecies', SP.coinSpecies)) push(M, c);
    for (const c of rec('borrowSpecies', SP.borrowSpecies)) push(M, c);
    const fams = Object.values(DOMESTICATION.families);
    for (const f of fams) {
        push(M, run('speciesOfFamily', ['$domestication', f.root], SP.speciesOfFamily, { fix: spFix }));
        push(M, run('speciesOfFamily', ['$domestication', 'nobody', f.root], SP.speciesOfFamily, { fix: spFix }));
        push(M, run('speciesConcepts', [f], SP.speciesConcepts));
    }
    push(M, run('speciesOfFamily', ['$domestication', 'nobody'], SP.speciesOfFamily, { fix: spFix }));
    push(M, run('speciesOfFamily', [null, 'x'], SP.speciesOfFamily));
    push(M, run('speciesConcepts', [null], SP.speciesConcepts));
    const all = fams.flatMap((f) => [...(f.proto || []), ...(f.later || [])]);
    const sts = realStates.map(slimOf);
    const glosses = new Set(sts.flatMap((x) => x.entries.map((e) => e.gloss)));
    const known = all.filter((s) => glosses.has(s.gloss));
    for (let k = 0; k < 300; k++) {
        const s = g.bool(0.6) && known.length ? g.pick(known) : g.pick(all);
        const st = g.pick(sts);
        push(M, run('coinSpecies', [s, st, { seedLabel: `parity\u0000cs\u0000${k}` }, s.year ?? g.int(-3000, 1700)], SP.coinSpecies));
        const donor = g.bool(0.85) ? { entries: g.pick(sts).entries } : null;
        const shaped = g.bool(0.5) ? { ...st, shape: g.pick([null, { onset: 1, coda: 0 }]) } : st;
        push(M, run('borrowSpecies', [s, donor, g.pick(['lender', 'proto-x']), shaped, { seedLabel: `parity\u0000bs\u0000${k}` }, s.year ?? 0], SP.borrowSpecies));
    }
}

// ---------------------------------------------------------------------------------------------------------------
// places
// ---------------------------------------------------------------------------------------------------------------
if (doing('places')) {
    const M = 'places';
    push(M, { fn: 'tables', args: [], out: { STATE_ALIAS: PL.STATE_ALIAS, ENGLISH: PL.ENGLISH } });
    const cities = JSON.parse(fs.readFileSync('data/canon/cities-by-state.json', 'utf8')).states;
    const names = [...new Set(Object.values(cities).flatMap((s) => s.cities || []))].map(String);
    // made names: accents, digraphs, y, doubled letters, apostrophes, hyphens, parentheticals, English words
    const LET = ['a', 'e', 'i', 'o', 'u', 'y', 'th', 'sh', 'ch', 'kh', 'ng', 'ny', 'tch', 'sch', 'qu', 'ck', 'ph', 'dz', 'b', 'c', 'd', 'f', 'g', 'h', 'j', 'k', 'l', 'm', 'n', 'p', 'r', 's', 't', 'v', 'w', 'x', 'z',
        'é', 'ü', 'ø', 'æ', 'œ', 'ð', 'þ', 'ß', 'ł', "'", 'ñ', 'ç', 'ő', 'ǎ', 'ṣ', 'ạ̈', 'ʻ', 'ş', '1', '.', 'Ä', 'Þ', 'Y', 'ss', 'nn', 'll'];
    const made = [];
    for (let k = 0; k < 1500; k++) {
        const w = () => { let s = ''; for (let i = 0; i < g.int(1, 7); i++) s += g.pick(LET); return g.bool(0.4) ? s[0].toUpperCase() + s.slice(1) : s; };
        let n = w();
        if (g.bool(0.3)) n = `${g.pick(['New', 'Port', 'Saint', 'St', 'North', 'Lake', 'Mount', 'The', 'Fort', 'Old', 'Upper', 'City'])} ${n}`;
        if (g.bool(0.2)) n += g.pick([' (Ov)', ' (a (b) c)', ' (open', '-' + w(), ' – ' + w(), ' of ' + w(), '  ', '\n(x)']);
        if (g.bool(0.1)) n = `${n} ${g.pick(['Islands', 'Bay', 'West', 'Cape'])}`;
        made.push(n);
    }
    made.push('', ' ', 'Port', 'New', 'the', 'Of The', 'Yy', 'Dy', 'Lys', 'Hanna', 'Rossa', "O'Neill", 'Ðorð', 'Ǆemal', 'ǅa', 'İstanbul', 'ΣΑΣ', 'Øster-Ålby');
    push(M, { fn: 'plainAll', args: [names.concat(made)], out: names.concat(made).map((s) => PL.plain(s)) });
    push(M, { fn: 'nameWordsAll', args: [names.concat(made)], out: names.concat(made).map((s) => PL.nameWords(s)) });
    // readers: every living language built, and Lastnu as build-gazetteer reads it
    const readers = [];
    for (const st of realStates) readers.push({ id: st.langId, st, json: JSON.parse(JSON.stringify(PL.readerJson(st))) });
    {
        const L = LASTNU.language;
        const { buildRomanisation } = await import('../../js/engine/phonology/romanise.js');
        const inventory = { consonants: L.consonants.flatMap((x) => parseWord(x)), vowels: L.vowels.flatMap((x) => parseWord(x)) };
        const romanisation = buildRomanisation(inventory);
        const st = { inventory, phonotactics: L.phonotactics, syntax: L.syntax, romanisation, phonemicRomanisation: romanisation, spellings: null, entries: L.entries.map((e) => ({ ...e, form: parseWord(e.ipa) })) };
        readers.push({ id: 'lastnu', st, json: JSON.parse(JSON.stringify(PL.readerJson(st))), spell: (e) => romanisation.spell(e.form) });
    }
    for (const r of readers) {
        const st = r.st;
        const rom = st.phonemicRomanisation || st.romanisation;
        // readerJson from the pieces it reads (romanisations as JSON, the inventory, the phonotactics, the syntax's adjective)
        push(M, { fn: 'readerJson', args: [plain({ map: st.romanisation?.map }), st.phonemicRomanisation ? plain({ map: st.phonemicRomanisation.map }) : null, plain({ consonants: st.inventory.consonants, vowels: st.inventory.vowels }), plain(st.phonotactics), st.syntax ? (st.syntax.adjective ?? null) : '$nosyntax'], out: r.json });
        const reader = PL.readerFrom(r.json);
        push(M, { fn: 'readerFrom', args: [r.json], out: plain({ ...reader, pt: undefined, adjective: undefined }) });
        const live = st.entries.filter((e) => !e.retired && !e.paradigm);
        const words = {};
        for (const gl of ['new', 'old', 'harbour', 'port', 'fortress', 'fort', 'castle', 'holy', 'east', 'west', 'north', 'south', 'upper', 'above', 'up', 'lower', 'below', 'down', 'lake', 'mountain', 'cape', 'bay', 'city', 'town', 'island']) {
            const e = live.find((x) => x.gloss === gl && x.core) || live.find((x) => x.gloss === gl);
            if (e && g.bool(0.85)) words[gl] = e.form.map((ph) => ph.ipa).join('');
        }
        const wordFor = (gl) => (Object.hasOwn(words, gl) ? parseWord(words[gl]) : null);
        const spell = r.spell || ((e) => (rom?.spell ? rom.spell(e.form) : e.ipa));
        const model = PL.trigramModel(live.map((e) => spell(e)));
        const sounds = PL.soundModel(live.map((e) => e.form || []));
        const mj = PL.modelToJson(model), sj = PL.modelToJson(sounds);
        const sample = g.sample(names, 700).concat(g.sample(made, 500));
        const read = sample.map((n) => PL.readName(n, reader, wordFor));
        push(M, { fn: 'readAll', args: [r.json, words, sample, sj], out: plain(read.map((x) => ({ x, breaks: PL.syllableBreaks(x.parts, reader, syllabify), typ: PL.typicality(sounds, x.parts) }))) });
        push(M, { fn: 'readAllNoWords', args: [r.json, sample.slice(0, 200)], out: plain(sample.slice(0, 200).map((n) => PL.readName(n, reader))) });
        push(M, { fn: 'readWordAll', args: [r.json, sample.flatMap((n) => PL.nameWords(n)).slice(0, 800)], out: plain(sample.flatMap((n) => PL.nameWords(n)).slice(0, 800).map((w) => PL.readWord(w, reader))) });
        const spellings = live.map((e) => spell(e));
        push(M, { fn: 'trigramModel', args: [spellings], out: { model: plain(model), json: mj, pairs: PL.pairsJson(model) } });
        push(M, { fn: 'soundModel', args: [live.map((e) => e.form || [])], out: { model: plain(sounds), json: sj } });
        push(M, { fn: 'bits', args: [mj, sample], out: sample.map((n) => [PL.bitsPerLetter(PL.modelFromJson(mj), n), PL.pairBits(PL.pairsJson(model), n)]) });
        push(M, { fn: 'modelFromJson', args: [mj], out: plain(PL.modelFromJson(mj)) });
        push(M, { fn: 'modelFromJson', args: [sj], out: plain(PL.modelFromJson(sj)) });
        // a translation's words with names in it
        const tw = [{ spelling: 'the', gloss: 'the' }, { spelling: 'Port Kahina', proper: true, form: [] }, { spelling: g.pick(names), proper: 1 }, { spelling: 'x', proper: false, form: parseWord('ka') }, { spelling: '', proper: true }];
        push(M, { fn: 'wordsWithNames', args: [r.json, plain(tw)], out: plain(PL.wordsWithNames(st, tw)) });
        push(M, { fn: 'wordsWithNames', args: [r.json, plain(tw.filter((w) => !w.proper))], out: plain(PL.wordsWithNames(st, tw.filter((w) => !w.proper))) });
    }
    // odd readers: no pt, a null pt, letters of several sizes
    const oj = { letters: [['sh', 'ʃ'], ['a', 'a'], ['y', 'j'], ['tʃ', 'x'], ['ee', 'eː'], ['q', 'notipa']], sounds: ['ʃ', 'a', 'j', 'eː', 'k', 'zz', ''], adjective: 'NAdj' };
    for (const pt of [undefined, null, { onset: { max: 1 }, coda: { max: 0 }, nucleus: {} }]) {
        const j = pt === undefined ? oj : { ...oj, pt };
        const reader = PL.readerFrom(j);
        const ns = ['Shay', 'Dy', 'Yasha', 'Port Shee', 'New Qay', 'Strand-Lake', 'Qq'];
        push(M, { fn: 'readAll', args: [j, { new: 'na', port: '' }, ns, null], out: plain(ns.map((n) => { const x = PL.readName(n, reader, (gl) => (gl === 'new' ? parseWord('na') : gl === 'port' ? [] : null)); return { x, breaks: PL.syllableBreaks(x.parts, reader, syllabify), typ: null }; })) });
    }
    // pairBits with the browser's memo in place
    const pj = PL.pairsJson(PL.trigramModel(['abc', 'bca', 'ab-c']));
    pj.ctx = { a: 5, b: 1 };
    push(M, { fn: 'pairBits', args: [pj, ['abc', 'Port Abba', 'zz']], out: ['abc', 'Port Abba', 'zz'].map((n) => PL.pairBits(pj, n)) });
}

const all = [];
for (const m of ALL) {
    if (!doing(m) || !outs[m]) continue;
    const t = new Table();
    const used = new Set();
    const find = (x) => { if (Array.isArray(x)) x.forEach(find); else if (x && typeof x === 'object') { if (typeof x.$st === 'number') used.add(x.$st); Object.values(x).forEach(find); } };
    for (const c of outs[m]) find(c.args);
    const st = [...used].sort((a, b) => a - b).map((i) => stateCases[i]);
    const ents = [...new Set(st.flatMap((c) => c.args[1].entries))].sort((a, b) => a - b);
    const entCases = [];
    for (let i = 0; i < ents.length; i += 4000) { const ix = ents.slice(i, i + 4000); entCases.push({ fn: '$entries', args: [ix, ix.map((k) => entryPlain[k])], out: null }); }
    const cases = [...entCases, ...st, ...outs[m]].map((c) => ({ fn: c.fn, args: packPh(plain(c.args), t), out: packPh(c.out, t) }));
    write(m, [{ fn: '$phonemes', args: [t.list], out: null }, ...cases]);
    all.push(m);
}
console.log('re-run differs from the build:', JSON.stringify([...rerunDiffers]));
console.log('recorded:', [...recorded.keys()].map((f) => `${f} ${(recorded.get(f) || []).length}/${seenN.get(f)}`).join(', '));
