/**
 * Parity export for js/engine/sign/*.js (engine/README.md): params, concepts, lexicon, change, fingerspell, grammar,
 * generate, languages and draw, as one module, `sign`.
 *
 *   node scripts/engine-parity/export-signs.mjs
 *   cargo run -p andah-engine --release -- parity sign target/engine-parity/sign.json
 *
 * The real build: scripts/build-signs.js runs with generate.js wrapped (its writes under data/ swallowed), and its
 * buildSignLanguages input (the spoken words of views.json and Lastnu, each national script in 1765, the letter
 * counts, the atlas facts) and output are recorded. Then the same input on other seeds and years, with high dials
 * (compound fusion, wrist reduction, alternation to symmetry), and every form of the result drawn. Generated cases
 * on fixed seeds cover each exported function. An rng is passed as its derive label; a case that takes one records
 * the stream's next draw after the call (`next`), so a missing or extra draw shows. A function that changes its
 * argument in place records the argument after the call.
 */
import module from 'node:module';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { plain, write } from './plain.mjs';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const REC = [];
globalThis.__signRec = REC;
module.registerHooks({
    resolve(spec, ctx, next) {
        const r = next(spec, ctx);
        return !r.url.includes('?') && r.url.endsWith('/js/engine/sign/generate.js') ? { ...r, url: r.url + '?sign-wrap', shortCircuit: true } : r;
    },
    load(url, ctx, next) {
        if (!url.endsWith('?sign-wrap')) return next(url, ctx);
        const base = JSON.stringify(url.slice(0, -'?sign-wrap'.length) + '?orig');
        const code = `import * as M from ${base};\nexport * from ${base};\n`
            + 'export function buildSignLanguages(input) { const snap = JSON.parse(JSON.stringify(input)); const out = M.buildSignLanguages(input); globalThis.__signRec.push({ input: snap, out }); return out; }\n';
        return { format: 'module', source: code, shortCircuit: true };
    },
});

const P = await import('../../js/engine/sign/params.js');
const C = await import('../../js/engine/sign/concepts.js');
const L = await import('../../js/engine/sign/lexicon.js');
const CH = await import('../../js/engine/sign/change.js');
const FS = await import('../../js/engine/sign/fingerspell.js');
const G = await import('../../js/engine/sign/grammar.js');
const GEN = await import('../../js/engine/sign/generate.js?orig');
const LANGS = await import('../../js/engine/sign/languages.js');
const D = await import('../../js/engine/sign/draw.js');
const { derive } = await import('../../js/engine/rng.js');

const cases = [];
const push = (fn, args, f) => { try { cases.push({ fn, args: plain(args), out: plain(f()) }); } catch (e) { cases.push({ fn, args: plain(args), out: { $throw: e.message } }); } };
const g = derive('parity-sign');
const pick = (a) => a[g.int(0, a.length - 1)];
const clone = (o) => JSON.parse(JSON.stringify(o));

// ── the real build ───────────────────────────────────────────────────────────
{
    const real = fs.writeFileSync, realMk = fs.mkdirSync;
    const inData = (p) => path.resolve(String(p)).startsWith(path.join(root, 'data'));
    fs.writeFileSync = (p, d, ...r) => (inData(p) ? undefined : real(p, d, ...r));
    fs.mkdirSync = (p, ...r) => (inData(p) ? undefined : realMk(p, ...r));
    const log = console.log; console.log = () => {};
    await import('../build-signs.js');
    console.log = log; fs.writeFileSync = real; fs.mkdirSync = realMk;
}
if (REC.length !== 1) throw new Error(`build-signs made ${REC.length} builds`);
const INPUT = REC[0].input;
console.log('recorded the build:', Object.keys(REC[0].out.languages).length, 'languages');

// ── tables ───────────────────────────────────────────────────────────────────
cases.push({ fn: 'tables', args: [], out: plain({
    HANDSHAPES: P.HANDSHAPES, UNMARKED: P.UNMARKED, LOCATIONS: P.LOCATIONS, CENTRALISE: P.CENTRALISE, MOVEMENTS: P.MOVEMENTS, CONTACTS: P.CONTACTS,
    DIRS: P.DIRS, SIZES: P.SIZES, BROWS: P.BROWS, HEADS: P.HEADS, MOUTHS: P.MOUTHS, MOTIVATION: C.MOTIVATION, CONCEPTS: C.CONCEPTS,
    CONCEPT_KEYS: C.CONCEPT_KEYS, GENERATION: CH.GENERATION, DEFAULT_DIALS: CH.DEFAULT_DIALS, OPTIONS: G.OPTIONS, SIGN_SOURCES: GEN.SIGN_SOURCES,
    NATIONS: LANGS.NATIONS, SPEC: LANGS.SPEC,
}) });

// ── params ───────────────────────────────────────────────────────────────────
const HS = Object.keys(P.HANDSHAPES), LOCS = Object.keys(P.LOCATIONS), MOVS = Object.keys(P.MOVEMENTS), CONS = Object.keys(P.CONTACTS);
const DIRK = Object.keys(P.DIRS), SIZ = Object.keys(P.SIZES), BRW = Object.keys(P.BROWS), HDS = Object.keys(P.HEADS), MTH = Object.keys(P.MOUTHS);
function randForm(depth = 0) {
    const f = P.blankForm();
    f.hs = pick(HS); f.pr = pick(DIRK); f.fg = pick(DIRK); f.loc = pick(LOCS); f.mov = pick(MOVS); f.con = pick(CONS);
    f.rep = pick([1, 1, 1, 2, 3, 4]); f.size = pick(SIZ); f.two = pick([0, 0, 0, 'sym', 'alt', 'base']); f.ndhs = g.bool(0.5) ? null : pick(HS);
    f.nm = { brow: pick(BRW), head: pick(HDS), mouth: pick(MTH) };
    if (g.bool(0.2)) f.nm.mouthing = pick(['ab', 'tʃa', 'ŋoː', 'e']);
    if (depth === 0 && g.bool(0.3)) f.then = randForm(1);
    return f;
}
const ids = [...HS, 'Q', 'zz'];
push('handDistance', [ids], () => ids.map((a) => ids.map((b) => P.handDistance(a, b))));
push('nearestUnmarked', [ids], () => ids.map(P.nearestUnmarked));
for (let k = 0; k < 300; k++) {
    const set = HS.filter(() => g.bool(0.3));
    if (!set.length) set.push(pick(HS));
    const id = pick(ids);
    push('nearestIn', [id, set], () => P.nearestIn(id, set));
}
push('blankForm', [], P.blankForm);
const specs = C.CONCEPTS.flatMap((c) => c.images.map((im) => im[2]));
const TOK = ['hs=B', 'hs=1|X', 'hs=5|Bb|B', 'loc=Ch', 'loc=Mo|Ck', 'mov=down', 'mov=out|in', 'pr=b', 'fg=u|d', 'con=tap', 'rep=2', 'rep=x', 'rep=', 'two=sym', 'two=0', 'two=base', 'ndhs=B', 'ndhs=A|S', 'size=l', 'size=s|l',
    'nm=brow:up', 'nm=head:tilt,mouth:puff', 'nm=mouth:down', 'foo=bar', 'loose', 'hs=', 'a=b=c', 'two=alt|sym'];
for (let k = 0; k < 400; k++) {
    const n = g.int(0, 6);
    let s = Array.from({ length: n }, () => pick(TOK)).join(pick([' ', '  ', ' \t ']));
    if (g.bool(0.25)) s = ' ' + s + ' ';
    if (g.bool(0.3)) s += ' then ' + Array.from({ length: g.int(0, 4) }, () => pick(TOK)).join(' ');
    if (g.bool(0.05)) s += ' then hs=A then hs=O';
    specs.push(s);
}
specs.push('', ' ', 'then', ' then ', 'hs=B then ');
for (const s of specs) push('parseSpec', [s], () => P.parseSpec(s));
for (let k = 0; k < 3000; k++) {
    const f = randForm();
    const before = clone(f);
    push('battison', [before], () => { const faults = P.battisonFaults(f); P.repairBattison(f); return { faults, repaired: f, faultsAfter: P.battisonFaults(f) }; });
}
const FORMS = [];
for (let k = 0; k < 3000; k++) FORMS.push(randForm());
for (let k = 0; k < FORMS.length; k += 50) {
    const batch = FORMS.slice(k, k + 50);
    push('notation', [batch], () => batch.map((f) => ({ ham: P.ham(f), stokoe: P.stokoe(f), describe: P.describe(f) })));
    push('formDifference', [batch], () => batch.map((f, i) => { const o = batch[(i * 7 + 3) % batch.length]; return { d: P.formDifference(f, o), s: P.formSimilarity(f, o), self: P.formSimilarity(f, f) }; }));
}

// ── lexicon ──────────────────────────────────────────────────────────────────
const INV = [['A', 'B', '5', '1', 'C', 'O', 'V', 'Ag'], ['B', '5'], ['1', 'S', 'X', 'Cl', 'Hn'], HS];
let lab = 0;
const rngCase = (fn, args, f) => { const label = `sign-case/${lab++}`; push(fn, [label, ...args], () => { const r = derive(label); const out = f(r); return { out, next: r.next() }; }); };
for (const c of C.CONCEPTS) {
    for (let k = 0; k < 12; k++) {
        const opts = { year: pick([1380, 1500, 1765.5, -20]), lang: pick(['emaran-sl', 'x', 'lastnu-sl']) };
        if (g.bool(0.3)) opts.image = g.int(0, c.images.length - 1);
        if (g.bool(0.4)) opts.avoid = g.int(0, c.images.length - 1);
        if (g.bool(0.3)) opts.inventory = pick(INV);
        rngCase('coinSign', [c.key, opts], (r) => L.coinSign(c.key, r, opts));
    }
}
const SIGNS = [];
for (let k = 0; k < 600; k++) {
    const c = pick(C.CONCEPTS);
    const s = L.coinSign(c.key, derive('sign-pool', k), { year: 1500, lang: 'pool' });
    if (g.bool(0.6)) s.form = randForm();
    if (g.bool(0.3)) s.via = 'a>b';
    SIGNS.push(s);
}
push('iconicity', [SIGNS], () => SIGNS.map(L.iconicity));
for (let k = 0; k < 100; k++) {
    const s = pick(SIGNS);
    const via = pick([null, undefined, 'emaran-sl', '']);
    push('inherit', [s, via ?? null], () => L.inherit(s, { lang: 'x', year: 1, via }));
}
for (const [seed, lang, year, inv] of [['andah-signs', 'emaran-sl', 1470, null], ['s2', 'lurvani-sign', 1590, INV[0]], [17, 'q', -5, null], ['s3', 'r', 1700.5, INV[2]]]) {
    push('foundLexicon', [seed, lang, year, inv], () => L.foundLexicon(C.CONCEPT_KEYS, seed, { lang, year, inventory: inv }));
}

// ── change ───────────────────────────────────────────────────────────────────
const DIALS = [CH.DEFAULT_DIALS, { erosion: 0.9, replace: 0.03, handLoss: 0.5 }, { erosion: 0.5, replace: 0.2, handLoss: 1 }, { erosion: 0.07, replace: 0.02, handLoss: 0.5 }];
for (let k = 0; k < 4000; k++) {
    const s = clone(pick(SIGNS));
    if (g.bool(0.5)) s.form = randForm();
    const dials = pick(DIALS), freq = pick([0.5, 0.6, 0.8, 1, 0.9]), scale = pick([1, 1, 0.4, 0.2]), year = g.int(1400, 1800);
    const before = clone(s);
    rngCase('erodeSign', [before, year, dials, freq, scale], (r) => { CH.erodeSign(s, year, r, dials, freq, scale); return s; });
}
const freqTable = Object.fromEntries(C.CONCEPTS.map((c) => [c.key, c.freq]));
const LEX = [];
for (let k = 0; k < 6; k++) LEX.push(L.foundLexicon(C.CONCEPT_KEYS, `lexpool/${k}`, { lang: `l${k}`, year: 1400 + k * 30, inventory: k === 5 ? INV[0] : null }));
for (let k = 0; k < 24; k++) {
    const lex = pick(LEX);
    const from = 1400 + g.int(0, 200), to = from + pick([0, 10, 25, 26, 60, 200, 376, 5.5]);
    const ctx = { lang: `ev${k}`, seed: pick(['andah-signs', 'z', 42]), dials: pick(DIALS), inventory: g.bool(0.2) ? INV[0] : null };
    const fq = g.bool(0.5) ? freqTable : Object.fromEntries(C.CONCEPT_KEYS.map((c) => [c, g.float(0, 1)]));
    push('evolveLexicon', [lex, from, to, { ...ctx, freq: fq }], () => CH.evolveLexicon(lex, from, to, { ...ctx, freqOf: (c) => fq[c] }));
}
for (let k = 0; k < 24; k++) {
    const lex = pick(LEX), donor = g.bool(0.2) ? lex : pick(LEX);
    const d2 = clone(donor);
    for (const s of Object.values(d2)) if (g.bool(0.3)) { s.form.nm.mouthing = 'ka'; s.mouthingFrom = 'kaa'; s.variants = [{ hs: 'B' }]; }
    const rate = pick([0.1, 0.5, 1]), from = pick(['lastnu-sl', 'x']), seed = pick(['andah-signs', 7]), lang = `b${k}`;
    push('borrowSigns', [lex, d2, { rate, from, seed, lang }], () => CH.borrowSigns(lex, d2, { rate, from, year: 1756, seed, lang }));
}
for (let k = 0; k < 24; k++) {
    const lex = pick(LEX);
    const hands = Object.fromEntries(C.CONCEPT_KEYS.map((c) => [c, g.bool(0.3) ? null : pick(HS)]));
    const rate = pick([0.1, 0.35, 1]), seed = pick(['andah-signs', 3]), lang = `i${k}`, year = 1746;
    push('initialiseSigns', [lex, { rate, year, seed, lang, hands }], () => CH.initialiseSigns(lex, { rate, year, seed, lang, letterHand: (c) => hands[c] }));
}

// ── fingerspell ──────────────────────────────────────────────────────────────
const SOUNDS = ['p', 't', 'k', 'b', 'd', 'g', 'm', 'n', 'ŋ', 's', 'ʃ', 'h', 'l', 'r', 'j', 'w', 'tʃ', 'ts', 'kʷ', 'ʔ', 'a', 'e', 'i', 'o', 'u', 'ə', 'aː', 'ɛ'];
const TYPES = ['alphabet', 'abjad', 'abugida', 'hieroglyphic', 'logographic', 'syllabary'];
const SCRIPTS = [];
for (let k = 0; k < 200; k++) {
    const type = pick(TYPES);
    const letters = SOUNDS.filter(() => g.bool(0.6)).map((s) => ({ key: s, kind: /^[aeiouəɛ]/.test(s) ? 'V' : pick(['C', 'C', 'S']), ...(g.bool(0.7) ? { glyph: `M${g.int(0, 9)}` } : {}) }));
    if (g.bool(0.1)) letters.push({ ...letters[0] ?? { key: 'x', kind: 'C' } });
    const script = { type, letters };
    if (type === 'abugida' && g.bool(0.8)) { script.vowelMarks = SOUNDS.filter(() => g.bool(0.2)).map((key) => ({ key })); if (g.bool(0.5)) script.inherent = 'a'; }
    SCRIPTS.push(script);
    const handed = pick(['one', 'two', undefined]);
    const freq = g.bool(0.2) ? undefined : Object.fromEntries(SOUNDS.filter(() => g.bool(0.7)).map((s) => [s, g.int(0, 500)]));
    const lang = `fs${k}`, seed = pick(['andah-signs', 'q', 5]);
    push('buildFingerspelling', [{ lang, seed, script, handed: handed ?? null, freq: freq ?? null }], () => FS.buildFingerspelling({ lang, seed, script, handed, freq }));
}
for (let k = 0; k < 50; k++) {
    const fs1 = FS.buildFingerspelling({ lang: 'lh', seed: 'x', script: pick(SCRIPTS) });
    const keys = [...SOUNDS, 'zz'];
    push('letterHand', [fs1, keys], () => keys.map((key) => FS.letterHand(fs1, key)));
}
push('letterHand', [null, ['a']], () => [FS.letterHand(null, 'a')]);

// ── grammar ──────────────────────────────────────────────────────────────────
const GRAMS = [];
for (let k = 0; k < 600; k++) {
    const lang = `g${k}`, seed = pick(['andah-signs', 'y', k]), village = g.bool(0.3);
    push('freshGrammar', [lang, seed, village], () => G.freshGrammar(lang, seed, { village }));
    GRAMS.push(G.freshGrammar(lang, seed, { village }));
}
push('freshGrammar', ['dflt', 'andah-signs', null], () => G.freshGrammar('dflt', 'andah-signs'));
for (let k = 0; k < 600; k++) {
    const parent = pick(GRAMS), lang = `h${k}`, seed = pick(['andah-signs', 'w']), years = pick([0, 10, 50, 100, 186, 300, 416, 1000]);
    push('inheritGrammar', [parent, lang, seed, years], () => G.inheritGrammar(parent, lang, seed, years));
}
const GLOSS = Object.fromEntries(C.CONCEPTS.map((c) => [c.key, c.gloss]));
const GLOSS2 = { ...GLOSS, I: 'me (myself)', dog: 'hound (the beast) (x)', see: '', mother: 'straße', father: 'ǆe' };
for (const gr of GRAMS.slice(0, 200)) push('grammarTables', [gr], () => ({ ex: G.exampleClauses(gr, GLOSS), ex2: G.exampleClauses(gr, GLOSS2), cls: G.classifierTable(gr) }));

// ── generate ─────────────────────────────────────────────────────────────────
push('buildSignLanguages', [INPUT], () => GEN.buildSignLanguages(clone(INPUT)));
if (JSON.stringify(cases[cases.length - 1].out) !== JSON.stringify(plain(REC[0].out))) throw new Error('the re-run build differs from the recorded one');
const variants = [];
for (const [seed, year] of [['andah-signs', 1600], ['andah-signs', 1700], ['andah-signs', 1900], ['andah-signs', 2200], ['other', 1776], [99, 1776], ['x', 1708]]) variants.push({ ...clone(INPUT), seed, year });
{
    const v = clone(INPUT);
    for (const id of Object.keys(v.spec)) v.spec[id].dials = { erosion: 0.6, replace: 0.08, handLoss: 1 };
    v.year = 1900; variants.push(v);
    const w = clone(INPUT); delete w.spoken; delete w.facts; delete w.freq; variants.push(w);
    const x = clone(INPUT); x.spec['dahen-sl'].handed = 'one'; x.spec['emaran-sl'].handed = 'two'; delete x.spec['arten-sl'].handed; x.spec['estijan-sl'].origin.koine = true; variants.push(x);
}
for (const v of variants) push('buildSignLanguages', [v], () => GEN.buildSignLanguages(clone(v)));

// ── draw ─────────────────────────────────────────────────────────────────────
const ORI = [...DIRK, null, undefined];
for (const hs of [...HS, 'zz', null]) push('handSvg', [hs], () => ORI.flatMap((pr) => ORI.map((fg) => D.handSvg(hs, { pr, fg }))).concat([D.handSvg(hs)]));
const drawForms = [];
for (const b of [REC[0].out, ...cases.filter((c) => c.fn === 'buildSignLanguages').slice(1, 4).map((c) => c.out)]) {
    for (const l of Object.values(b.languages)) for (const s of Object.values(l.lexicon)) drawForms.push(s.form, s.ideal);
}
drawForms.push(...FORMS.slice(0, 1500));
for (let k = 0; k < drawForms.length; k += 100) {
    const batch = drawForms.slice(k, k + 100);
    push('draw', [batch], () => batch.map((f, i) => ({ body: D.bodySvg(f), sign: i % 3 === 0 ? D.signSvg(f, { width: 140 }) : D.signSvg(f) })));
}

write('sign', cases);
const count = {};
for (const c of cases) count[c.fn] = (count[c.fn] || 0) + 1;
console.log(count);
