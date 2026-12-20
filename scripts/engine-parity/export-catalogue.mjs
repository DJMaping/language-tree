/**
 * Parity export for js/engine/soundchange/catalogue.js: node scripts/engine-parity/export-catalogue.mjs [out.json] [--lang a,b]
 *
 * One `setup` case per (inventory, phonotactics, ctx): every template's applies, dynamicWeight and build (each
 * template on its own derive('parity', 'catalogue', i, id) stream, with the stream's next draw after the build, so a
 * draw-count difference shows), and applicable(). Inventories are real languages' (with their phonotactics and a
 * sample of their words as the probe) and synthetic ones made to reach every template and branch; ctx is varied
 * (undefined, open, isolating, consonantTarget/Count, pt null). Then the tables: PAIRED, CONSONANT_EFFECT,
 * PAIR_CHANCE, byId.
 */
import * as K from '../../js/engine/soundchange/catalogue.js';
import { consonant, vowel, parseWord } from '../../js/engine/features.js';
import { derive } from '../../js/engine/rng.js';
import { write, plain } from './plain.mjs';
import { stateInWorld } from '../world.js';

const li = process.argv.indexOf('--lang');
const langs = li > 0 ? process.argv[li + 1].split(',') : ['casan', 'trian', 'old-dahen', 'marame', 'anymnan', 'hyian', 'mylanese', 'pifanobi', 'duhmi'];
const g = derive('parity', 'catalogue', 'inputs');
const cases = [];
const coverage = new Map(K.CATALOGUE.map((t) => [t.id, { applies: 0, built: 0, threw: 0 }]));

const tryOut = (f) => { try { const v = f(); return v === undefined ? { $undefined: true } : v; } catch (e) { return { $throw: e.message }; } };

function setup(inv, pt, ctx) {
    const i = cases.length;
    const per = K.CATALOGUE.map((t) => {
        const applies = tryOut(() => t.applies(inv, pt, ctx));
        const dw = typeof t.dynamicWeight === 'function' ? tryOut(() => t.dynamicWeight(inv, pt, ctx)) : null;
        const rng = derive('parity', 'catalogue', i, t.id);
        const spec = tryOut(() => t.build(inv, rng, pt, ctx));
        const next = rng.next();
        const c = coverage.get(t.id);
        if (applies === true) c.applies++;
        if (spec && !spec.$throw && !spec.$undefined) c.built++;
        if (spec?.$throw) c.threw++;
        return { id: t.id, applies, dw, spec, next };
    });
    const applicable = tryOut(() => K.applicable(inv, pt, ctx).map((t) => t.id));
    const pc = Object.fromEntries(Object.entries(K.PAIR_CHANCE).map(([k, v]) => [k, typeof v === 'function' ? v(inv, pt, ctx) : v]));
    const args = [inv, pt, ctx === undefined ? null : ctx, ctx === undefined, i];
    cases.push({ fn: 'setup', args: plain(args), out: plain({ per, applicable, pairChance: pc }) });
}

// ── real languages ───────────────────────────────────────────────────────────────────────────────────────────
let basePt = null, baseEntry = null;
const stripProbe = (e) => ({ ...e, histories: undefined });
for (const [id, yr] of langs.flatMap((l) => [[l, undefined], [l, 1765]])) {   // no year (no loans) and 1765 (the app's language, loans in)
    const st = stateInWorld(id, yr);
    const words = st.entries.filter((e) => e.form?.length);
    const probe = g.sample(words, 80).map(stripProbe);
    const inv = st.inventory, pt = st.phonotactics;
    basePt ??= pt;
    baseEntry ??= stripProbe(words.find((e) => !e.paradigm && !e.compoundOf && !e.derivedFrom));
    setup(inv, pt, undefined);
    setup(inv, pt, { probe, morphology: 'fusional' });
    setup(inv, pt, { probe, morphology: 'isolating', open: true, consonantTarget: 18, consonantCount: inv.consonants.length + 3 });
    setup(inv, pt, { probe: probe.slice(0, 10), open: false, consonantTarget: 30 });
    setup(inv, null, { probe });
    setup(inv, pt, { probe: [] });
    // the probe reshaped: monosyllables, geminates, glide clusters, closed syllables
    const mono = probe.map((e) => ({ ...e, form: e.form.slice(0, Math.max(1, e.form.findIndex((p) => p.type === 'V') + 1)) }));
    setup(inv, pt, { probe: mono, morphology: 'isolating' });
    const gem = probe.map((e, k) => {
        const f = [...e.form];
        const c = f.findIndex((p) => p.type === 'C');
        if (c >= 0 && k % 2 === 0) f.splice(c, 0, f[c]);
        return { ...e, form: f };
    });
    setup(inv, pt, { probe: gem, open: true });
}

// ── synthetic inventories ────────────────────────────────────────────────────────────────────────────────────
const C = (ipa, f) => consonant(ipa, f);
const Vw = (ipa, f) => vowel(ipa, f);
const parsed = (s) => parseWord(s);
const tryPh = (s) => { try { const w = parseWord(s); return w.length === 1 ? w[0] : null; } catch { return null; } };
const CONS = ['p', 'b', 't', 'd', 'k', 'ɡ', 'q', 'ʔ', 'f', 'v', 's', 'z', 'ʃ', 'ʒ', 'x', 'ɣ', 'χ', 'ʁ', 'h', 'θ', 'ð', 'm', 'n', 'ŋ', 'l', 'r', 'ɾ', 'ɹ', 'j', 'w',
    't͡ʃ', 'd͡ʒ', 't͡s', 'pʰ', 'tʰ', 'kʰ', 'kʷ', 'ɡʷ', 'qʷ', 'pʼ', 'tʼ', 'kʼ', 'ɓ', 'ɗ', 'tʲ', 'nʲ', 'ɬ', 'ʈ', 'ɳ', 'ħ', 'ʕ', 'ɕ', 't͡ɕ', 'kː', 'ç', 'β', 'ɸ', 'ʎ', 'ɲ']
    .map(tryPh).filter((p) => p && p.type === 'C');
const VOWS = ['a', 'e', 'i', 'o', 'u', 'ə', 'ɛ', 'ɔ', 'y', 'ø', 'ɯ', 'ɨ', 'æ', 'ɑ', 'aː', 'iː', 'uː', 'ã', 'ẽ', 'õ', 'á', 'à', 'ɪ', 'ʊ', 'œ', 'ʌ', 'ɐ']
    .map(tryPh).filter((p) => p && p.type === 'V');
const DIPH = ['ai', 'au', 'ei', 'oi', 'ou', 'eu', 'ia', 'ua'];
const ptOf = (inv, k) => ({
    ...basePt,
    nucleus: { ...basePt.nucleus, diphthongs: g.sample(DIPH, k % 4), longVowels: g.bool(0.5) },
    coda: { ...basePt.coda, max: k % 3, allowed: g.sample([...inv.consonants.map((c) => c.ipa), 's', 'h', 'ʔ', 'n', 'r'], g.int(0, 8)) },
});
const wordsFrom = (inv, n) => {
    const out = [];
    for (let k = 0; k < n; k++) {
        const f = [];
        const syl = g.int(1, 3);
        for (let s = 0; s < syl; s++) {
            if (g.bool(0.8)) f.push(g.pick(inv.consonants));
            if (g.bool(0.15)) f.push(g.pick(inv.consonants));
            f.push(g.pick(inv.vowels));
            if (g.bool(0.3)) f.push(g.pick(inv.consonants));
        }
        if (g.bool(0.1) && f.length > 1) f.splice(1, 0, f[0].type === 'C' ? f[0] : f[1]);
        const e = { ...baseEntry, id: `w${k}`, form: f, rank: k, syllables: syl, derivedFrom: null };
        delete e.paradigm; delete e.compoundOf;
        if (g.bool(0.1)) e.paradigm = { of: 'x' };
        if (g.bool(0.1)) e.compoundOf = ['a', 'b'];
        if (g.bool(0.05)) e.derivedFrom = { base: 'y', affix: 'z' };
        out.push(e);
    }
    return out;
};
for (let k = 0; k < 700; k++) {
    let consonants = g.sample(CONS, g.int(k < 6 ? 0 : 4, Math.min(CONS.length, 40)));
    const vowels = g.sample(VOWS, g.int(k === 3 ? 0 : 1, 12));
    // toned vowels sometimes
    if (g.bool(0.2)) for (let q = 0; q < vowels.length; q++) if (g.bool(0.4)) vowels[q] = { ...vowels[q], f: { ...vowels[q].f, tone: g.pick([0, 1, 2, 5]) } };
    // force some pairings so every template meets its trigger
    const force = { 0: ['j'], 1: ['t', 'k'], 2: ['l', 'r'], 3: ['s', 'n', 'h'] }[k % 7];
    if (force) for (const ipa of force) { const p = tryPh(ipa); if (p && !consonants.some((c) => c.ipa === ipa)) consonants = [...consonants, p]; }
    const inv = { consonants, vowels };
    if (g.bool(0.5)) inv.counts = new Map(consonants.map((c) => [c.ipa, g.int(0, 50)]));
    const pt = ptOf(inv, k);
    const words = vowels.length && consonants.length ? wordsFrom(inv, g.int(0, 40)) : [];
    const ctx = g.pick([
        undefined,
        { probe: words },
        { probe: words, morphology: 'isolating', open: true },
        { probe: words, morphology: g.pick(['agglutinative', 'fusional', 'isolating']), open: g.bool(0.5), consonantTarget: g.int(8, 40), consonantCount: g.int(5, 45) },
        { probe: [], open: true, consonantCount: 0 },
        {},
    ]);
    setup(inv, g.bool(0.08) ? null : pt, ctx);
}

// ── tables ───────────────────────────────────────────────────────────────────────────────────────────────────
cases.push({ fn: 'table:CATALOGUE', args: [], out: K.CATALOGUE.map((t) => ({ id: t.id, category: t.category, weight: t.weight, dynamic: typeof t.dynamicWeight === 'function' })) });
cases.push({ fn: 'table:PAIRED', args: [], out: plain(K.PAIRED) });
cases.push({ fn: 'table:CONSONANT_EFFECT', args: [], out: plain(K.CONSONANT_EFFECT) });
cases.push({ fn: 'table:PAIR_CHANCE', args: [], out: Object.fromEntries(Object.entries(K.PAIR_CHANCE).map(([k, v]) => [k, typeof v === 'function' ? 'fn' : v])) });
for (const id of [...K.CATALOGUE.map((t) => t.id), 'nope', '']) {
    const t = K.byId(id);
    cases.push({ fn: 'byId', args: [id], out: t ? { id: t.id, category: t.category, weight: t.weight } : null });
}

write('catalogue', cases, process.argv[2] && !process.argv[2].startsWith('--') ? process.argv[2] : undefined);
for (const [id, c] of coverage) if (!c.built || !c.applies) console.log('  low coverage:', id, JSON.stringify(c));
console.log([...coverage].map(([id, c]) => `${id}:${c.built}`).join(' '));
