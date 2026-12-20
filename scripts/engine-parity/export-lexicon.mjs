/**
 * Parity export for js/engine/lexicon/{roots,compounds,derivation,environment,calendar,people}.js and
 * js/engine/morphology/incorporation.js (engine/README.md):
 *
 *   node --max-old-space-size=8000 scripts/engine-parity/export-lexicon.mjs [module ...]
 *
 * writes target/engine-parity/<module>.json for roots, compounds, derivation, environment, incorporation, calendar,
 * people. The proto pipeline's real calls (generateLexicon, compoundWider, composeTens, buildPools, generateAffixes,
 * deriveLexemes, incorporate, coinEnvironment, environmentConcepts, classOf) are recorded while nine languages of
 * seven families build; each is re-run here on fresh streams (an rng is written as its seed label, a streamFor as the
 * label it prefixes). Synthetic cases on fixed seeds cover the rest; calendar and people run on real states (tonal,
 * frozen spellings and the built Lastnu among them). People's customs are also merged with a language's own
 * (lexicon/naming.js customsOf on the chart, as the People's names view merges them) and with made-up ones covering
 * every second name, line, byname and marriage custom.
 *
 * Phonemes are written once per file: case 0 is `$phonemes` (the table), and every phoneme object anywhere in a case
 * is `{"$ph": index}` (parity/lexicon.rs puts them back, and packs its own output the same way).
 */
import module from 'node:module';
import fs from 'node:fs';
import { fileURLToPath } from 'node:url';
import { plain, write, YEAR } from './plain.mjs';

const ALL = ['roots', 'compounds', 'derivation', 'environment', 'incorporation', 'calendar', 'people'];
const want = new Set(process.argv.slice(2).filter((a) => !a.startsWith('--')));
const doing = (m) => !want.size || want.has(m);
const LANGS = ['casan', 'old-dahen', 'qai', 'iarevan', 'marame', 'silans', 'tyrnotean', 'carth', 'lastnu'];

// ---------------------------------------------------------------------------------------------------------------
// Recording (as capture.mjs, with rngs and stream functions written as labels)
// ---------------------------------------------------------------------------------------------------------------
const TARGETS = ['lexicon/roots.js', 'lexicon/compounds.js', 'lexicon/derivation.js', 'lexicon/environment.js', 'morphology/incorporation.js'];
const isRng = (x) => x && typeof x === 'object' && typeof x.next === 'function' && 'seedLabel' in x;
function probe(f) {
    const r = f('\u0001');
    const l = r.seedLabel;
    return l.endsWith('\u0000\u0001') ? { $stream: l.slice(0, -2) } : { $shared: l };
}
function snap(x) {
    if (typeof x === 'function') return probe(x);
    if (isRng(x)) return { seedLabel: x.seedLabel };
    if (x && typeof x === 'object' && !Array.isArray(x) && !(x instanceof Map) && !(x instanceof Set)) {
        const fns = Object.entries(x).filter(([, v]) => typeof v === 'function');
        if (fns.length && !('ipa' in x)) {
            const o = plain(x);
            for (const [k, v] of fns) if (k === 'streamFor' || k === 'rngFor') o[k] = probe(v);
            return o;
        }
    }
    return plain(x);
}
const recorded = new Map();
const seenN = new Map();
const CAP = { classOf: 600, environmentConcepts: 40, coinEnvironment: 24 };
globalThis.__parityRecord = (fn, args, call) => {
    const i = seenN.get(fn) || 0;
    seenN.set(fn, i + 1);
    const cap = CAP[fn] ?? 60;
    const list = recorded.get(fn) || [];
    if (!(list.length < cap && (i < cap / 2 || i % 37 === 0))) return call();
    const entry = { fn, args: args.map(snap) };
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
for (const id of LANGS) states.set(id, world.stateInWorld(id, YEAR));
console.log(`built ${LANGS.length} languages in ${((Date.now() - t0) / 1000).toFixed(1)} s`);

// the originals, unwrapped
const R = await import('../../js/engine/lexicon/roots.js?orig');
const C = await import('../../js/engine/lexicon/compounds.js?orig');
const D = await import('../../js/engine/lexicon/derivation.js?orig');
const E = await import('../../js/engine/lexicon/environment.js?orig');
const I = await import('../../js/engine/morphology/incorporation.js?orig');
const CAL = await import('../../js/engine/lexicon/calendar.js');
const PEO = await import('../../js/engine/lexicon/people.js');
const NAMING = await import('../../js/engine/lexicon/naming.js');
const CHART = (await import('../../js/model.js')).buildModel(JSON.parse(fs.readFileSync('data/languages.json', 'utf8')));
const F = await import('../../js/engine/features.js');
const { derive } = await import('../../js/engine/rng.js');

// ---------------------------------------------------------------------------------------------------------------
// Phoneme table and argument revival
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
/** A recorded argument back to what the JS takes: rngs and streams from their labels, Maps where the engine has them. */
function revive(x) {
    if (x && typeof x === 'object' && !Array.isArray(x)) {
        if ('$stream' in x) { const p = x.$stream; return (k) => derive(p, k); }
        if ('$shared' in x) { const r = derive(x.$shared); return () => r; }
        if (Object.keys(x).length === 1 && typeof x.seedLabel === 'string') return derive(x.seedLabel);
        const o = {};
        for (const [k, v] of Object.entries(x)) o[k] = revive(v);
        if (Array.isArray(o.segmentMap)) o.segmentMap = new Map(o.segmentMap);
        if (Array.isArray(o.counts)) o.counts = new Map(o.counts);
        return o;
    }
    if (Array.isArray(x)) return x.map(revive);
    return x;
}
/** A case: the args as written (labels), the output of the JS run on revived args. */
function run(fn, args, f, live) {
    const shown = args.map(snap);
    let out;
    try { out = plain(f(...(live || shown.map(revive)))); } catch (e) { out = { $throw: e.message }; }
    return { fn, args: shown, out };
}

/** A recorded call re-run on fresh streams; counts those whose output is not what the build got (a stream drawn before). */
const rerunDiffers = new Map();
function rec(fn, f, shape = (a) => a, live = (a) => a.map(revive)) {
    return (recorded.get(fn) || []).map((c) => {
        const args = shape(c.args);
        const r = run(fn, args, f, live(args));
        if (JSON.stringify(r.out) !== c.orig) rerunDiffers.set(fn, (rerunDiffers.get(fn) || 0) + 1);
        return r;
    });
}
const outs = {};
const withGloss = (a) => ({ ...a, gloss: D.DERIVATIONS.find((d) => d.key === a.key).gloss });
const ENV_GLOSSES = new Set(Object.values(E.ENV_WORDS).flat().map(([gl]) => gl));
const envRelevant = (e) => ENV_GLOSSES.has(e.gloss) || g.bool(0.01);
const INC_GLOSSES = new Set(I.INCORPORATIONS.flatMap(([v, n]) => [v, n]));
const incRelevant = (e) => INC_GLOSSES.has(e.gloss) || g.bool(0.03);
const push = (m, c) => (outs[m] ||= []).push(c);
const g = derive('parity', 'lexicon', 'inputs');
const statesList = [...states.values()];
const realStates = statesList.filter((s) => s.entries && s.phonotactics);

// shared synthetic material
const COMMON = ['p', 't', 'k', 'b', 'd', 'ɡ', 'm', 'n', 'ŋ', 's', 'z', 'ʃ', 'f', 'v', 'h', 'l', 'r', 'ɾ', 'j', 'w', 'ʔ', 'x', 'tʰ', 'kʷ', 'nʲ', 'ɲ', 't͡s', 't͡ʃ']
    .map((s) => F.fromIpa(s)).filter(Boolean);
const PLAINV = ['a', 'e', 'i', 'o', 'u', 'ə', 'ɛ', 'ɔ', 'aː', 'iː', 'ã', 'y', 'a˥', 'e˩'].map((s) => { try { return F.parseWord(s)[0]; } catch { return F.fromIpa(s); } }).filter(Boolean);
function randomWord(st) {
    if (st && g.bool(0.5)) { const e = g.pick(st.entries.filter((x) => x.form?.length)); if (e) return e.form; }
    const n = g.int(1, 8);
    const w = [];
    for (let i = 0; i < n; i++) w.push(g.bool(0.5) ? g.pick(COMMON) : g.pick(PLAINV));
    return w;
}
const ptVariants = [];
for (const st of realStates) {
    const pt = st.phonotactics;
    ptVariants.push(pt);
    ptVariants.push({ ...pt, onset: { ...pt.onset, max: 3, licensedExceptions: ['st', 'pr', 'kl', 'tr', 'xx!'] }, coda: { ...pt.coda, max: 2, allowed: null } });
    ptVariants.push({ ...pt, nucleus: { ...pt.nucleus, diphthongs: ['ai', 'au', 'ia', 'ei', 'ou', 'q?'] }, coda: { ...pt.coda, max: 0 }, stress: { rule: g.pick(['initial', 'final', 'moraicTrochee', 'iambic', 'antepenultimate']) } });
    ptVariants.push({ ...pt, coda: { ...pt.coda, allowed: ['n', 's', 'k'] }, onset: { ...pt.onset, repair: 'epenthesis' } });
}
const profiles = realStates.map((s) => s.profile).filter((p) => p && p.consonants);
const inventories = realStates.map((s) => s.inventory);

// ---------------------------------------------------------------------------------------------------------------
// roots
// ---------------------------------------------------------------------------------------------------------------
if (doing('roots')) {
    const M = 'roots';
    for (const c of rec('generateLexicon', R.generateLexicon)) push(M, c);
    for (const c of rec('buildPools', R.buildPools, (a) => a, (a) => [revive(a[0]), revive(a[1]), new Map(a[2] || [])])) push(M, c);
    for (const c of rec('classOf', R.classOf)) push(M, c);
    push(M, { fn: 'SUPPLETION_CANDIDATES', args: [], out: R.SUPPLETION_CANDIDATES });
    for (const p of profiles) push(M, run('shapeStats', [p], R.shapeStats));
    for (let k = 0; k < 40; k++) {
        const p = g.pick(profiles);
        const q = { ...p, syllableShapes: g.sample(p.syllableShapes, g.int(0, p.syllableShapes.length)), meanSyllablesPerWord: g.pick([undefined, 0, 1.1, 2.6, 4.2, p.meanSyllablesPerWord]) };
        push(M, run('shapeStats', [q], R.shapeStats));
    }
    // classOf on random words and every pos
    for (let k = 0; k < 3000; k++) {
        const st = g.pick(realStates);
        const w = g.bool(0.05) ? [] : randomWord(st);
        push(M, run('classOf', [w, g.pick(['n', 'v', 'adj', 'pron', 'num', 'adv', 'x'])], R.classOf));
    }
    // makeRootForm: pools from real inventories and profiles, every phonotactics variant
    for (let k = 0; k < 2500; k++) {
        const st = g.pick(realStates);
        const inv = g.bool(0.7) ? st.inventory : g.pick(inventories);
        const prof = g.pick(profiles);
        const segMap = g.bool(0.5) ? (inv.segmentMap || new Map()) : new Map(g.sample(inv.consonants, 3).map((c) => [c.ipa, g.pick(inv.consonants).ipa]));
        const pt = g.pick(ptVariants);
        const statsIn = g.bool(0.8) ? prof : { ...prof, meanSyllablesPerWord: g.pick([1, 1.3, 3, 5]) };
        const rank = g.pick([1, 5, 40, 120, 399, 400, 2000, g.int(1, 3000)]);
        const wider = g.bool(0.25);
        push(M, run('makeRootForm', [{ inventory: inv, profile: statsIn, segmentMap: segMap }, pt, rank, wider, { seedLabel: `parity\u0000mrf\u0000${k}` }], (ph, ptx, rk, wd, rng) => {
            const pools = R.buildPools(ph.inventory, ph.profile, ph.segmentMap);
            return R.makeRootForm(pools, ptx, R.shapeStats(ph.profile), rng, rk, wd);
        }, [{ inventory: inv, profile: statsIn, segmentMap: segMap }, pt, rank, wider, derive(`parity\u0000mrf\u0000${k}`)]));
    }
    // generateLexicon on small concept lists, every option
    const conceptsOf = (st) => st.entries.filter((e) => !e.derivedFrom && e.gloss).slice(0, 400).map((e) => ({ gloss: e.gloss, pos: e.pos, domain: e.domain, core: e.core, ...(e.wider ? { wider: true } : {}) }));
    for (let k = 0; k < 60; k++) {
        const st = g.pick(realStates);
        let cs = g.sample(conceptsOf(st), g.int(1, 120));
        if (g.bool(0.3)) cs = cs.concat(g.sample(cs, 5));                                  // repeated glosses
        if (g.bool(0.3)) cs.push({ gloss: 'extra', pos: 'n', domain: 'x', core: false, rankAs: g.pick([cs[0].gloss, 'nothing']) });
        if (g.bool(0.2)) cs.push({ gloss: 'tundra', pos: 'n', domain: 'nature', core: false, wider: true, environment: 'cold' }, { gloss: 'goat', pos: 'n', domain: 'animal', core: false, wider: true, species: { kind: 'animal', hearth: 'x', how: 'native', year: -900 } });
        const ph = { inventory: st.inventory, phonotactics: g.pick(ptVariants), profile: g.pick(profiles), segmentMap: st.inventory.segmentMap || new Map() };
        const opts = {};
        if (g.bool(0.6)) opts.streamFor = { $stream: `parity\u0000lex\u0000${k}` };
        if (g.bool(0.3)) opts.maxRetries = g.pick([0, 1, 3]);
        if (g.bool(0.3)) opts.jitterBlock = g.pick([1, 5, 100]);
        const args = [cs, ph, { seedLabel: `parity\u0000lexmain\u0000${k}` }, opts];
        push(M, run('generateLexicon', args, R.generateLexicon, revive(plain(args).map((a, i) => (i === 3 ? opts : a)))));
    }
    // formatLexicon on the lexicons made above
    for (const c of outs[M].filter((x) => x.fn === 'generateLexicon' && !x.out.$throw).slice(0, 25)) {
        const lex = revive(c.out);
        const st = g.pick(realStates);
        push(M, { fn: 'formatLexicon', args: [c.out, {}], out: R.formatLexicon(lex) });
        push(M, { fn: 'formatLexicon', args: [c.out, { limit: 5, romanisation: plain(st.romanisation) }], out: R.formatLexicon(lex, { limit: 5, romanise: st.romanisation.spell }) });
    }
}

// ---------------------------------------------------------------------------------------------------------------
// compounds
// ---------------------------------------------------------------------------------------------------------------
const protoLexicons = (recorded.get('generateLexicon') || []).filter((c) => c.args[0].length > 500).map((c) => R.generateLexicon(...c.args.map(revive)).roots);
if (doing('compounds')) {
    const M = 'compounds';
    push(M, { fn: 'WIDER_COMPOUNDS', args: [], out: C.WIDER_COMPOUNDS });
    for (const c of rec('compoundWider', C.compoundWider)) push(M, c);
    for (const c of rec('composeTens', C.composeTens)) push(M, c);
    const parts = new Set(Object.entries(C.WIDER_COMPOUNDS).flat(2));
    for (let k = 0; k < 40; k++) {
        const roots = g.pick(protoLexicons).filter((r) => (parts.has(r.gloss) && g.bool(0.9)) || g.bool(0.02));
        if (g.bool(0.3)) roots.push({ ...g.pick(roots), wider: true, gloss: 'kitchen' }, { ...g.pick(roots), wider: true, gloss: 'crossroads' });
        const pt = g.pick(ptVariants);
        push(M, run('compoundWider', [roots, g.pick(['isolating', 'polysynthetic', 'agglutinative', 'fusional', 'other']), pt, { $stream: `parity\u0000cw\u0000${k}` }], C.compoundWider));
    }
    const NUM = ['one', 'two', 'three', 'four', 'five', 'six', 'seven', 'eight', 'nine', 'ten', 'twenty', 'thirty', 'forty', 'fifty', 'sixty', 'seventy', 'eighty', 'ninety'];
    for (let k = 0; k < 80; k++) {
        const roots = g.pick(protoLexicons).filter((r) => NUM.includes(r.gloss) || g.bool(0.01));
        let rs = roots;
        if (g.bool(0.3)) rs = roots.filter((r) => !['twenty', 'four', 'ten'].includes(r.gloss) || g.bool(0.5));
        if (g.bool(0.2)) rs = rs.map((r) => (r.gloss === 'forty' || r.gloss === 'thirty' ? { ...r, wider: false } : r));
        push(M, run('composeTens', [rs, g.pick(ptVariants), g.bool(0.2) ? g.int(0, 999) : `fam/${k}`], C.composeTens));
    }
}

// ---------------------------------------------------------------------------------------------------------------
// derivation
// ---------------------------------------------------------------------------------------------------------------
if (doing('derivation')) {
    const M = 'derivation';
    push(M, { fn: 'DERIVATIONS', args: [], out: plain(D.DERIVATIONS) });
    for (const c of rec('generateAffixes', D.generateAffixes)) push(M, c);
    for (const c of rec('deriveLexemes', D.deriveLexemes, (a) => a, (a) => { const v = a.map(revive); v[1] = v[1].map(withGloss); return v; })) push(M, c);
    // the gloss functions on every gloss of the languages, and odd ones
    const glosses = [...new Set(realStates.flatMap((s) => s.entries.map((e) => e.gloss)).filter(Boolean))].slice(0, 6000);
    glosses.push('fly', 'say', 'stab', 'make', 'have', 'buy', 'fix', 'go', 'wash', 'catch', 'eye', 'y', '', 'tie', 'see', 'swim', 'xy', 'ay', 'é', 'ö');
    push(M, run('glosses', [glosses], (gs) => gs.map((x) => D.DERIVATIONS.map((d) => [d.gloss(x, 'v'), d.gloss(x, 'n'), d.gloss(x, 'adj')]))));
    for (let k = 0; k < 120; k++) {
        const st = g.pick(realStates);
        const pt = g.pick(ptVariants);
        const pools = R.buildPools(g.bool(0.7) ? st.inventory : g.pick(inventories), g.pick(profiles), st.inventory.segmentMap || new Map());
        const opts = g.bool(0.7) ? { suffixShare: g.pick([0.05, 0.3, 0.7, 0.9, 1, undefined, null]) } : {};
        push(M, run('generateAffixes', [{ phonotactics: pt }, pools, { seedLabel: `parity\u0000aff\u0000${k}` }, opts], D.generateAffixes));
    }
    // tiny pools (one or two sounds), so twenty tries can all collide and the affix keeps an empty ipa
    for (let k = 0; k < 60; k++) {
        const st = g.pick(realStates);
        const pools = R.buildPools({ consonants: g.sample(st.inventory.consonants, g.int(1, 2)), vowels: g.sample(st.inventory.vowels.filter((v) => !v.f.long), 1) }, g.pick(profiles));
        push(M, run('generateAffixes', [{ phonotactics: g.pick(ptVariants) }, pools, { seedLabel: `parity\u0000tiny\u0000${k}` }, {}], D.generateAffixes));
    }
    const affixSets = outs[M].filter((c) => c.fn === 'generateAffixes' && !c.out.$throw).map((c) => c.out);
    for (let k = 0; k < 40; k++) {
        const roots = g.bool(0.6) ? g.pick(protoLexicons) : g.pick(realStates).entries.filter((e) => e.form?.length).slice(0, 800);
        const affixes = revive(g.pick(affixSets)).map(withGloss);
        const opts = {};
        if (g.bool(0.6)) opts.streamFor = { $stream: `parity\u0000der\u0000${k}` };
        if (g.bool(0.3)) opts.limit = g.int(0, 400);
        const pt = g.pick(ptVariants);
        const args = [roots, affixes, { phonotactics: pt }, { seedLabel: `parity\u0000dershared\u0000${k}` }, opts];
        push(M, run('deriveLexemes', args, D.deriveLexemes, [roots, affixes, { phonotactics: pt }, derive(`parity\u0000dershared\u0000${k}`), revive(opts)]));
    }
    for (const a of affixSets.slice(0, 30)) push(M, run('formatAffixes', [a], D.formatAffixes));
}

// ---------------------------------------------------------------------------------------------------------------
// environment
// ---------------------------------------------------------------------------------------------------------------
if (doing('environment')) {
    const M = 'environment';
    push(M, { fn: 'ENV_WORDS', args: [], out: E.ENV_WORDS });
    for (const c of rec('environmentConcepts', E.environmentConcepts)) push(M, c);
    for (const c of rec('coinEnvironment', E.coinEnvironment, (a) => [a[0], { entries: a[1].entries.filter(envRelevant), inventory: a[1].inventory, phonotactics: a[1].phonotactics, profile: a[1].profile }, ...a.slice(2)])) push(M, c);
    const FL = ['cold', 'polar', 'dry', 'tropical', 'coast'];
    for (let m = 0; m < 32; m++) push(M, run('environmentConcepts', [Object.fromEntries(FL.map((f, i) => [f, (m >> i) & 1 ? g.pick([true, 1, 'yes']) : g.pick([false, 0, null])]))], E.environmentConcepts));
    push(M, run('environmentConcepts', [null], E.environmentConcepts));
    push(M, run('environmentConcepts', [undefined], E.environmentConcepts));
    for (let k = 0; k < 60; k++) {
        const st = g.pick(realStates);
        const flags = Object.fromEntries(FL.map((f) => [f, g.bool(0.4)]));
        let entries = st.entries.filter(envRelevant);
        if (g.bool(0.4)) entries = entries.filter((e) => !e.environment || g.bool(0.5));
        const lite = { entries, inventory: st.inventory, phonotactics: g.bool(0.8) ? st.phonotactics : g.pick(ptVariants), profile: g.pick([st.profile, ...profiles]) };
        if (g.bool(0.2)) lite.inventory = { ...st.inventory, segmentMap: undefined };
        push(M, run('coinEnvironment', [flags, lite, { $stream: `parity\u0000env\u0000${k}` }, g.pick([-500, 0, 1200, 1765.5])], E.coinEnvironment));
    }
}

// ---------------------------------------------------------------------------------------------------------------
// incorporation
// ---------------------------------------------------------------------------------------------------------------
if (doing('incorporation')) {
    const M = 'incorporation';
    push(M, { fn: 'INCORPORATIONS', args: [], out: I.INCORPORATIONS });
    for (const c of rec('incorporate', I.incorporate, (a) => [a[0].filter(incRelevant), ...a.slice(1)])) push(M, c);
    for (let k = 0; k < 80; k++) {
        const roots = (g.bool(0.6) ? g.pick(protoLexicons) : g.pick(realStates).entries.filter((e) => e.form?.length)).filter(incRelevant);
        const opts = g.bool(0.5) ? { share: g.pick([0, 0.3, 0.75, 1]) } : g.bool(0.5) ? {} : undefined;
        const args = [roots, { phonotactics: g.pick(ptVariants) }, { seedLabel: `parity\u0000inc\u0000${k}` }];
        if (opts !== undefined) args.push(opts);
        push(M, run('incorporate', args, I.incorporate));
    }
}

// ---------------------------------------------------------------------------------------------------------------
// calendar and people (real states)
// ---------------------------------------------------------------------------------------------------------------
/**
 * What calendar and people read of a state. Each language is written once (`$state`, kept by the Rust side under
 * its id); a case names it and a variant: `{syntax: 'same' | 'none' | {key: value, ...} over the state's, drop:
 * [glosses whose entries are left out]}`.
 */
const slim = (st) => ({ entries: st.entries, phonotactics: st.phonotactics, romanisation: plain(st.romanisation), syntax: st.syntax });
function variantOf(st, spec) {
    const syntax = spec.syntax === 'same' ? st.syntax : spec.syntax === 'none' ? undefined : { ...st.syntax, ...spec.syntax };
    const entries = spec.drop?.length ? st.entries.filter((e) => !spec.drop.includes(e.gloss)) : st.entries;
    return { entries, phonotactics: st.phonotactics, romanisation: st.romanisation, syntax };
}
const stateCase = (id, st) => ({ fn: '$state', args: [id, slim(st)], out: null });
if (doing('calendar')) {
    const M = 'calendar';
    push(M, { fn: 'MONTH_MEANINGS', args: [], out: CAL.MONTH_MEANINGS });
    push(M, { fn: 'ENGLISH_MONTHS', args: [], out: CAL.ENGLISH_MONTHS });
    for (let k = 0; k < 400; k++) push(M, run('calendarCustoms', [g.bool(0.2) ? g.int(0, 99999) : `fam/${k}`], CAL.calendarCustoms));
    for (const [id, st] of states) {
        push(M, stateCase(id, st));
        const nums = [0, 1, 2, 7, 10, 11, 19, 20, 21, 30, 45, 99, 100, 101, 110, 200, 999, 1000, 1001, 1100, 1765, 2000, 9999, 10000, 12345, 99999, 100000, 123456, 999999,
            1e6, 5e6, 1e9, -7, -1765, 3.7, -0.5, 0.2, NaN, Infinity, -Infinity, 1e21];
        for (let k = 0; k < 150; k++) nums.push(g.int(1, 3000), g.int(1, 2e6));
        const base = variantOf(st, { syntax: 'same' });
        push(M, run('numberWords', [id, nums.map(String)], () => nums.map((n) => CAL.numberWords(base, n)), []));
        const specs = [{ syntax: 'same' }, { syntax: { adjective: 'NAdj' } }, { syntax: { adjective: 'AdjN' } }, { syntax: 'none' },
            { syntax: 'same', drop: ['moon', 'snow', 'day', 'three'] }, { syntax: 'same', drop: ['moon'] }, { syntax: 'same', drop: ['moon', 'month', 'one'] }];
        for (const spec of specs) {
            const v = variantOf(st, spec);
            const customs = [];
            for (let k = 0; k < 8; k++) customs.push(CAL.calendarCustoms(`${id}/${k}`));
            customs.push({ weekdays: 'elements', dateOrder: 'dmy' }, { weekdays: 'numbered', dateOrder: 'mdy' }, { weekdays: 'numbered', dateOrder: 'ymd' });
            const dates = customs.map(() => ({ day: g.pick([1, 15, 31, 0, 2.5, 1765]), month: g.pick([1, 6, 12, 0, 13, 2.5]), year: g.pick([1765, -300, 2026, 0, 1]) }));
            push(M, run('calendar', [id, spec, customs, dates], () => ({
                months: CAL.monthNames(v),
                weekdays: customs.map((c) => CAL.weekdayNames(v, c)),
                dates: customs.map((c, i) => CAL.dateWords(v, c, dates[i])),
            }), []));
        }
    }
}
if (doing('people')) {
    const M = 'people';
    push(M, { fn: 'SURNAMES_FROM', args: [], out: PEO.SURNAMES_FROM });
    // makePeople's private cap (the first \p{L} upper-cased; its one line, copied) over every letter, after an apostrophe or not
    const capOf = (s) => s.replace(/\p{L}/u, (c) => c.toUpperCase());
    const letters = [];
    for (let cp = 0; cp <= 0x10ffff; cp++) if ((cp < 0xd800 || cp > 0xdfff) && /\p{L}/u.test(String.fromCodePoint(cp))) letters.push(String.fromCodePoint(cp));
    const capIn = letters.map((c, i) => (i % 3 === 0 ? `'${c}a` : i % 3 === 1 ? `${c}${c}` : `-ʔ${c}`)).concat(['', "'", '123', 'ǆa', 'ßa', 'ŉ']);
    push(M, { fn: 'cap', args: [capIn], out: capIn.map(capOf) });
    for (let k = 0; k < 300; k++) {
        const st = g.pick(statesList);
        const syn = g.bool(0.7) ? st.syntax : g.pick([undefined, { genitive: 'GenN' }, { genitive: 'NGen' }]);
        push(M, run('namingCustoms', [g.bool(0.2) ? g.int(0, 9999) : `fam/${k % 40}`, g.pick(LANGS), { syntax: syn }], PEO.namingCustoms));
    }
    for (const given of ['two', 'one', 'god']) for (const family of ['inherited', 'parent', 'none']) for (const familyFirst of [false, true]) {
        push(M, run('describeCustoms', [{ given, family, familyFirst, possessorFirst: false }], PEO.describeCustoms));
    }
    const HEADS = ['wolf', 'bear', 'eagle', 'lion', 'horse', 'hawk', 'deer', 'spear', 'shield', 'sword', 'guard', 'friend', 'king', 'lord', 'stone', 'star', 'light', 'heart'];
    for (const [id, st] of states) {
        push(M, stateCase(id, st));
        const specs = [{ syntax: 'same' }, { syntax: { adjective: 'NAdj' } }, { syntax: 'none' }, { syntax: { genitive: 'GenN' } },
            { syntax: 'same', drop: ['god', 'son', 'daughter', 'smith', 'hill', 'red'] },
            { syntax: 'same', drop: ['god', 'son', 'daughter', 'child', ...HEADS] },
            { syntax: 'same', drop: ['smith', 'farmer', 'fisherman', 'hunter', 'priest', 'shepherd', 'weaver', 'potter', 'carpenter', 'merchant', 'soldier', 'son'] }];
        const runs = [];
        for (let k = 0; k < 140; k++) {
            const spec = g.pick(specs);
            const v = variantOf(st, spec);
            let customs = g.bool(0.5) ? PEO.namingCustoms(`fam/${id}/${k}`, id, v)
                : { given: g.pick(['two', 'one', 'god']), family: g.pick(['inherited', 'parent', 'none']), familyFirst: g.bool(0.5), possessorFirst: g.bool(0.5) };
            // a language's own customs merged over them (naming.js), from the chart or made up (k < 60 keeps the old cases)
            if (k >= 60) {
                const own = g.bool(0.5) && CHART.byId.get(id)
                    ? NAMING.customsOf(CHART, g.pick([id, ...CHART.languages.map((l) => l.id)]), g.pick([-500, 800, 1200, 1765]), { seedOf: (x) => CHART.familyRootOf.get(x) ?? x, possessorFirst: () => g.bool(0.5) })
                    : { descent: 'x', second: g.pick(['none', 'parent', 'clan', 'inherited', '', null]), parent: g.pick(['father', 'mother', 'both', undefined, null]), familyFirst: g.bool(0.5), byname: g.pick([true, false, undefined]), marriage: g.pick(['keep', 'husband', 'both', 'wife', undefined]) };
                customs = { ...customs, ...own, history: undefined };
            }
            const opts = {};
            if (g.bool(0.7)) opts.count = g.pick([1, 5, 20, 60]);
            if (g.bool(0.6)) opts.sex = g.pick(['mixed', 'women', 'men']);
            if (g.bool(0.6)) opts.year = g.pick([-400, 1149, 1150, 1765]);
            if (g.bool(0.8)) opts.seed = `${id}|${k}`;
            runs.push({ spec, customs, opts });
        }
        push(M, run('makePeople', [id, runs], () => runs.map((r) => PEO.makePeople(variantOf(st, r.spec), r.customs, r.opts)), []));
    }
}

for (const m of ALL) {
    if (!doing(m) || !outs[m]) continue;
    const t = new Table();
    const cases = outs[m].map((c) => ({ fn: c.fn, args: packPh(plain(c.args), t), out: packPh(c.out, t) }));
    write(m, [{ fn: '$phonemes', args: [t.list], out: null }, ...cases]);
}
const n = (f) => (recorded.get(f) || []).length;
console.log('re-run differs from the build:', JSON.stringify([...rerunDiffers]));
console.log('recorded:', [...recorded.keys()].map((f) => `${f} ${n(f)}`).join(', '));
