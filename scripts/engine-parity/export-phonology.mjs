/**
 * Parity export for js/engine/phonology/{phonotactics,profile,inventory,romanise,tidy}.js and
 * js/engine/speech/{stress,synth}.js, and the Unicode they need (engine/README.md):
 *
 *   node scripts/engine-parity/export-phonology.mjs [module ...]     (default: all eight)
 *
 * writes target/engine-parity/<module>.json for phonotactics, profile, inventory, romanise, tidy, stress, synth,
 * unicode. Real calls are recorded while five languages build (capture.mjs: casan, old-dahen, qai, iarevan,
 * lastnu), and synthetic cases on fixed seeds cover the rest. The private tables of each module are read out of
 * its source text and compared with the Rust copies.
 */
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture } from './capture.mjs';
import { run, write, plain } from './plain.mjs';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const src = (rel) => fs.readFileSync(path.join(root, rel), 'utf8');
/** A private `const NAME = <literal>;` out of a module's source. */
const table = (rel, name) => {
    const s = src(rel);
    const m = s.match(new RegExp(`^const ${name} = (.+);\\s*(//.*)?$`, 'm'))
        || s.match(new RegExp(`^const ${name} = ((?:new Set\\()?[\\[{][\\s\\S]*?\\n[\\]}]\\)?);`, 'm'));
    if (!m) throw new Error(`no ${name} in ${rel}`);
    return eval('(' + m[1] + ')');
};

const ALL = ['phonotactics', 'profile', 'inventory', 'romanise', 'tidy', 'stress', 'synth', 'unicode'];
const want = new Set(process.argv.slice(2).filter((a) => !a.startsWith('--')));
const doing = (m) => !want.size || want.has(m);
const LANGS = ['casan', 'old-dahen', 'qai', 'iarevan', 'lastnu'];

const { calls, states } = await capture(
    ['phonology/phonotactics.js', 'phonology/inventory.js', 'phonology/romanise.js', 'phonology/profile.js', 'phonology/tidy.js'],
    LANGS, { tidyLexicon: 2, reduceFrequent: 2, syllabify: 300, repairHiatus: 300, markStress: 300 }, 200);

const F = await import('../../js/engine/features.js');
const { derive } = await import('../../js/engine/rng.js');
const PT = await import('../../js/engine/phonology/phonotactics.js');
const PR = await import('../../js/engine/phonology/profile.js');
const INV = await import('../../js/engine/phonology/inventory.js');
const ROM = await import('../../js/engine/phonology/romanise.js');
const TIDY = await import('../../js/engine/phonology/tidy.js');
const ST = await import('../../js/engine/speech/stress.js');
const SY = await import('../../js/engine/speech/synth.js');

const recorded = (fn) => (calls.get(fn) || []);
const g = derive('parity', 'phonology', 'inputs');

// ---------------------------------------------------------------------------------------------------------------
// Shared synthetic material
// ---------------------------------------------------------------------------------------------------------------
const CONS = [];
for (const place of F.PLACES) for (const manner of F.MANNERS) for (const voice of [false, true]) for (const lateral of [false, true]) {
    for (const mods of [{}, { aspirated: true }, { palatalised: true }, { labialised: true }, { glottalised: true }, { long: true }]) {
        const c = F.consonant({ place, manner, voice, lateral, ...mods });
        if (!CONS.some((x) => x.ipa === c.ipa)) CONS.push(c);
    }
}
const VOWS = [];
for (let h = 1; h <= 5; h++) for (let b = 1; b <= 3; b++) for (const round of [false, true]) {
    for (const extra of [{}, { long: true }, { nasal: true }, { tone: 1 }, { tone: 3 }, { tone: 5 }, { stress: 1 }, { stress: 2 }, { long: true, nasal: true }]) {
        VOWS.push(F.vowel({ height: h, back: b, round, ...extra }));
    }
}
const COMMON = ['p', 't', 'k', 'b', 'd', 'ɡ', 'm', 'n', 'ŋ', 's', 'z', 'ʃ', 'f', 'v', 'h', 'l', 'r', 'ɾ', 'j', 'w', 'ʔ', 'x', 'tʰ', 'kʷ', 'nʲ', 'ɲ', 't͡s', 't͡ʃ']
    .map((s) => F.fromIpa(s)).filter(Boolean);
const PLAINV = ['a', 'e', 'i', 'o', 'u', 'ə', 'ɛ', 'ɔ', 'aː', 'iː', 'ã', 'y'].map((s) => F.fromIpa(s)).filter(Boolean);

const live = (st) => st.entries.filter((e) => !e.retired && e.form?.length);
/** A random word: real ones from the languages, and made ones over a small alphabet (so clusters and hiatus come up). */
function randomWord(st) {
    const r = g.next();
    if (st && r < 0.45) { const e = g.pick(live(st)); return e.form; }
    const n = g.int(1, 9);
    const w = [];
    const vset = g.bool(0.3) ? VOWS : PLAINV, cset = g.bool(0.25) ? CONS : COMMON;
    for (let i = 0; i < n; i++) w.push(g.bool(g.bool(0.2) ? 0.85 : 0.5) ? g.pick(cset) : g.pick(vset));
    if (g.bool(0.1)) w.push(w[w.length - 1], w[w.length - 1]);
    return w;
}
const statesList = LANGS.map((id) => states.get(id)).filter(Boolean);
const ptVariants = [];
for (const st of statesList) {
    const pt = st.phonotactics;
    ptVariants.push(pt);
    ptVariants.push({ ...pt, onset: { ...pt.onset, repair: 'deletion' } });
    ptVariants.push({ ...pt, onset: { ...pt.onset, repair: 'epenthesis', max: 1 }, nucleus: { ...pt.nucleus, epentheticVowel: 'i' } });
    ptVariants.push({ ...pt, onset: { ...pt.onset, max: 3, licensedExceptions: ['st', 'sp', 'str'], forbidden: ['ŋ', 'ʔ'] }, coda: { ...pt.coda, max: 2, allowed: null } });
    ptVariants.push({ ...pt, nucleus: { ...pt.nucleus, longVowels: false, diphthongs: ['ai', 'au', 'ia', 'ei', 'ou'] }, stress: { rule: 'moraicTrochee' } });
}
for (const rule of ['initial', 'final', 'penultimate', 'antepenultimate', 'moraicTrochee', 'iambic', 'weird']) {
    ptVariants.push({ ...PT.DEFAULT_PT, stress: { rule }, onset: { ...PT.DEFAULT_PT.onset, repair: g.bool(0.5) ? 'epenthesis' : 'deletion' } });
}
ptVariants.push({ onset: { max: 3, sonorityMinDistance: 1, licensedExceptions: [], forbidden: [] }, coda: { max: 3, allowed: null, licensedExceptions: [] }, nucleus: { diphthongs: ['ai'] } });
ptVariants.push({ onset: { max: 2, sonorityMinDistance: 2, licensedExceptions: [], forbidden: [], repair: 'epenthesis' }, coda: { max: 0, allowed: [], licensedExceptions: [] }, nucleus: { diphthongs: [], longVowels: true }, stress: { rule: 'final' } });

const out = {};
const push = (mod, c) => (out[mod] ||= []).push(c);
const stateFor = () => g.pick(statesList);

// ---------------------------------------------------------------------------------------------------------------
// phonotactics
// ---------------------------------------------------------------------------------------------------------------
if (doing('phonotactics')) {
    const M = 'phonotactics';
    for (const fn of ['syllabify', 'shapeOf', 'assignStress', 'repairHiatus', 'isLegalCoda', 'isLegalOnset', 'markStress', 'repairClusters', 'repairCodas', 'absorbGlides', 'buildPhonotactics']) {
        for (const c of recorded(fn)) push(M, c);
    }
    push(M, { fn: 'STRESS_RULES', args: [], out: plain(PT.STRESS_RULES) });
    push(M, { fn: 'DEFAULT_PT', args: [], out: plain(PT.DEFAULT_PT) });
    for (let k = 0; k < 4000; k++) {
        const st = stateFor();
        const w = randomWord(st);
        const pt = g.bool(0.1) ? undefined : g.pick(ptVariants);
        const r = g.int(0, 11);
        if (r === 0) push(M, run('syllabify', [w, pt], PT.syllabify));
        else if (r === 1 && pt) push(M, run('markStress', [w, pt, { force: g.bool(0.5) }], PT.markStress));
        else if (r === 2) push(M, run('repairHiatus', [w, pt], PT.repairHiatus));
        else if (r === 3) push(M, run('repairClusters', [w, pt], PT.repairClusters));
        else if (r === 4) push(M, run('repairCodas', [w, pt], PT.repairCodas));
        else if (r === 5) push(M, run('absorbGlides', [w], PT.absorbGlides));
        else if (r === 6 && pt) { const cl = w.filter((p) => p.type === 'C').slice(0, g.int(0, 4)); push(M, run('isLegalOnset', [cl, pt], PT.isLegalOnset)); }
        else if (r === 7 && pt) { const cl = w.filter((p) => p.type === 'C').slice(0, g.int(0, 4)); push(M, run('isLegalCoda', [cl, pt], PT.isLegalCoda)); }
        else if (r === 8) { const s = PT.syllabify(w, pt || PT.DEFAULT_PT); push(M, run('assignStress', [s, g.pick(['initial', 'final', 'penultimate', 'antepenultimate', 'moraicTrochee', 'iambic', 'x', undefined])], PT.assignStress)); }
        else if (r === 9) { const s = PT.syllabify(w, pt || PT.DEFAULT_PT); { const y = g.pick(s); push(M, run('weightOf', [y], PT.weightOf)); push(M, run('isHeavy', [y], PT.isHeavy)); } push(M, run('flatten', [s], PT.flatten)); push(M, run('shapeOf', [g.pick(s)], PT.shapeOf)); }
        else if (r === 10) push(M, run('markStress', [w, pt || PT.DEFAULT_PT], PT.markStress));
        else push(M, run('repairHiatus', [w], PT.repairHiatus));
    }
    for (const st of statesList) {
        for (const e of live(st).slice(0, 300)) {
            push(M, run('markStress', [e.form, st.phonotactics, { force: true }], PT.markStress));
            push(M, run('repairCodas', [e.form, st.phonotactics], PT.repairCodas));
        }
    }
    // buildPhonotactics on real and synthetic profiles with every option
    const profiles = [...recorded('mineProfile').map((c) => c.out), ...statesList.map((s) => s.profile).filter(Boolean)];
    for (let k = 0; k < 120; k++) {
        const prof = g.pick(profiles);
        const st = stateFor();
        const opts = {};
        if (g.bool(0.6)) opts.stress = g.pick(['initial', 'final', 'penultimate', 'antepenultimate', 'moraicTrochee', 'iambic', 'none']);
        if (g.bool(0.5)) opts.vowelLength = g.bool(0.5);
        if (g.bool(0.4)) opts.clusterCutoff = g.int(1, 4);
        if (g.bool(0.4)) opts.codaCutoff = g.int(1, 5);
        if (g.bool(0.4)) opts.diphthongCutoff = g.int(1, 6);
        if (g.bool(0.5)) opts.inventory = { consonants: g.sample(st.inventory.consonants, g.int(3, st.inventory.consonants.length)) };
        if (g.bool(0.5)) opts.segmentMap = new Map(g.sample(st.inventory.consonants, 4).map((c) => [c.ipa, g.pick(st.inventory.consonants).ipa]));
        const rng = derive('parity', 'pt', k);
        push(M, run('buildPhonotactics', [plain(prof), rng, opts], PT.buildPhonotactics));
    }
    for (const c of [...recorded('buildPhonotactics')]) push(M, run('formatPhonotactics', [c.out], PT.formatPhonotactics));
    for (const st of statesList) if (st.phonotactics.stress?.label) push(M, run('formatPhonotactics', [st.phonotactics], PT.formatPhonotactics));
}

// ---------------------------------------------------------------------------------------------------------------
// profile
// ---------------------------------------------------------------------------------------------------------------
if (doing('profile')) {
    const M = 'profile';
    for (const c of recorded('mineProfile')) push(M, c);
    const R = 'js/engine/phonology/profile.js';
    push(M, { fn: 'QUALIFIERS', args: [], out: [...table(R, 'QUALIFIERS')] });
    push(M, { fn: 'GLOSSONYM_SUFFIXES', args: [], out: table(R, 'GLOSSONYM_SUFFIXES') });
    push(M, { fn: 'READINGS', args: [], out: table(R, 'READINGS') });
    const ev = JSON.parse(src('data/evidence.json')).families;
    const doc = JSON.parse(src('data/languages.json'));
    const corpora = Object.entries(ev).filter(([, v]) => v.cities?.length).map(([, v]) => v.cities);
    corpora.push(doc.languages.map((l) => l.name));
    corpora.push(['Xuqilinese', 'Old Qai-Zhi', 'Zhao Qian', 'Qiu Xiang', 'Proto-Shie (Northern)', 'Xinjiang', 'Ngong', 'Jiangxi', 'Qian Dahen', 'Mao Zhu']);
    corpora.push(['Ywa', 'Vally', "O'Neill", 'Kh\u00e4\u00f6r\u00fc', 'Étienne—Saint-Ünd', 'Atirhan', 'Faigan', 'Ankotoan', 'Oldese', 'Northeastern Dahen', 'ŞİRİN', 'naïve café', 'Llwyd Ffordd', 'Ssjöberg', 'Brrr', 'Ü', 'Aa']);
    for (const names of corpora) {
        push(M, run('mineProfile', [names], (n) => PR.mineProfile(n)));
        push(M, run('mineProfile', [names, { reading: 'pinyin' }], PR.mineProfile));
        push(M, run('mineProfile', [names, { reading: 'generic', diphthongCutoff: 1 }], PR.mineProfile));
        push(M, run('mineProfile', [names, { diphthongCutoff: 2 }], PR.mineProfile));
        const stems = [...new Set(names.flatMap(PR.stemsOf))];
        push(M, run('detectReading', [stems], PR.detectReading));
        for (const n of names.slice(0, 200)) push(M, run('stemsOf', [n], PR.stemsOf));
        for (const s of stems.slice(0, 300)) {
            push(M, run('readStem', [s, 'generic'], PR.readStem));
            push(M, run('readStem', [s, 'pinyin'], PR.readStem));
        }
    }
    for (let k = 0; k < 400; k++) {
        const letters = 'abcdefghijklmnopqrstuvwxyzäöü ';
        const s = Array.from({ length: g.int(1, 14) }, () => (g.bool(0.03) ? g.pick(['-', "'", 'é', 'ñ', '(', '.', 'ŋ', '\u00a0']) : letters[g.int(0, letters.length - 1)])).join('');
        push(M, run('stemsOf', [s], PR.stemsOf));
        push(M, run('readStem', [s.replace(/\s/g, ''), g.pick(['generic', 'pinyin', 'other'])], PR.readStem));
        push(M, run('detectReading', [s.split(' ')], PR.detectReading));
    }
    for (const c of out[M].filter((x) => x.fn === 'mineProfile' && !x.out.$throw).slice(0, 60)) {
        push(M, run('formatProfile', [c.out], PR.formatProfile));
        push(M, run('formatProfile', [c.out, { limit: 5 }], PR.formatProfile));
    }
}

// ---------------------------------------------------------------------------------------------------------------
// inventory
// ---------------------------------------------------------------------------------------------------------------
if (doing('inventory')) {
    const M = 'inventory';
    for (const c of recorded('generateInventory')) push(M, c);
    push(M, { fn: 'SIZE_BANDS', args: [], out: INV.SIZE_BANDS });
    push(M, { fn: 'CANONICAL_VOWELS', args: [], out: INV.CANONICAL_VOWELS });
    push(M, { fn: 'CONSONANT_PRIOR', args: [], out: INV.CONSONANT_PRIOR });
    const profiles = [...recorded('mineProfile').map((c) => c.out), ...statesList.map((s) => plain(s.profile)).filter(Boolean)];
    const ev = JSON.parse(src('data/evidence.json')).families;
    for (const [, v] of Object.entries(ev)) if (v.cities?.length) profiles.push(plain(PR.mineProfile(v.cities)));
    for (const n of [3, 6, 12, 25]) profiles.push(plain(PR.mineProfile(JSON.parse(src('data/languages.json')).languages.slice(0, n * 4).map((l) => l.name))));
    for (let k = 0; k < 400; k++) {
        const prof = g.pick(profiles);
        const opts = {};
        if (g.bool(0.7)) opts.laryngeal = g.pick(['voicing', 'aspiration', 'asIs']);
        if (g.bool(0.3)) opts.marginalCutoff = g.int(0, 5);
        if (g.bool(0.5)) opts.vowelCount = g.pick([3, 4, 5, 6, 7, 2, 9, 5.5]);
        if (g.bool(0.3)) opts.vowelLength = g.bool(0.5);
        if (g.bool(0.3)) opts.withhold = g.sample(prof.consonants.map((c) => c.ipa), g.int(1, 4));
        if (g.bool(0.3)) opts.deriveFrom = Object.fromEntries(g.sample(prof.consonants, g.int(1, 3)).map((c) => [c.ipa, g.pick(['r', 's', 't', 'k', 'xx', 'ʂ', 'p'])]));
        if (g.bool(0.6)) opts.consonantTarget = g.pick([null, 0, 8, 11, 14, 18, 22, 26, 30, 36, 45]);
        push(M, run('generateInventory', [prof, derive('parity', 'inventory', k), opts], INV.generateInventory));
    }
    for (let k = 0; k < 300; k++) {
        push(M, run('estimateUnseen', [Array.from({ length: g.int(0, 30) }, () => g.int(1, g.bool(0.5) ? 3 : 60))], INV.estimateUnseen));
        const list = g.sample(CONS, g.int(0, 30));
        if (g.bool(0.1)) list.push(g.pick(VOWS));
        push(M, run('reconstructVoicingBehindAspiration', [list], INV.reconstructVoicingBehindAspiration));
        push(M, run('enforceUniversals', [list], INV.enforceUniversals));
        push(M, run('sortConsonants', [list], INV.sortConsonants));
    }
    for (const size of [0, 1, 2, 3, 4, 5, 6, 7, 8, 5.5, 3.2, -1]) for (const length of [false, true]) for (const nasal of [false, true]) {
        push(M, run('buildVowels', [size, { length, nasal }], INV.buildVowels));
    }
    for (const c of out[M].filter((x) => x.fn === 'generateInventory' && !x.out.$throw)) {
        push(M, run('formatInventory', [c.out], INV.formatInventory));
    }
}

// ---------------------------------------------------------------------------------------------------------------
// romanise
// ---------------------------------------------------------------------------------------------------------------
if (doing('romanise')) {
    const M = 'romanise';
    const R = 'js/engine/phonology/romanise.js';
    push(M, { fn: 'PREFERENCES', args: [], out: table(R, 'PREFERENCES') });
    push(M, { fn: 'SOFT_LETTER', args: [], out: table(R, 'SOFT_LETTER') });
    push(M, { fn: 'SUPRASEGMENTAL_MARKS', args: [], out: table(R, 'SUPRASEGMENTAL_MARKS').source });
    push(M, { fn: 'TONE_MARKS_ORTHO', args: [], out: table(R, 'TONE_MARKS_ORTHO') });
    const invs = [];
    for (const c of recorded('buildRomanisation')) { push(M, c); invs.push(c.args[0]); }
    for (const st of statesList) invs.push(plain({ consonants: st.inventory.consonants, vowels: st.inventory.vowels }));
    const prefKeys = Object.keys(table(R, 'PREFERENCES')).map((k) => F.fromIpa(k)).filter(Boolean);
    invs.push(plain({ consonants: prefKeys.filter((p) => p.type === 'C'), vowels: prefKeys.filter((p) => p.type === 'V') }));
    for (let k = 0; k < 300; k++) {
        const cons = g.sample(g.bool(0.5) ? CONS : prefKeys.filter((p) => p.type === 'C').concat(COMMON), g.int(0, 45));
        const vows = g.sample(g.bool(0.5) ? VOWS : PLAINV.concat(prefKeys.filter((p) => p.type === 'V')), g.int(0, 30));
        invs.push(plain({ consonants: cons, vowels: vows }));
    }
    const built = [];
    for (const inv of invs) {
        const c = run('buildRomanisation', [inv, g.bool(0.2) ? { name: 'reform' } : {}], ROM.buildRomanisation);
        push(M, c);
        built.push([inv, ROM.buildRomanisation(inv)]);
    }
    for (const [inv, rom] of built) {
        const pool = [...inv.consonants, ...inv.vowels];
        for (let k = 0; k < 12; k++) {
            const word = g.bool(0.6) && pool.length ? Array.from({ length: g.int(0, 8) }, () => g.pick(pool)) : randomWord(stateFor());
            push(M, { fn: 'spell', args: plain([rom, word]), out: rom.spell(word) });
        }
        push(M, run('formatRomanisation', [rom, inv], ROM.formatRomanisation));
    }
    for (const st of statesList) {
        const ents = live(st).slice(0, 400);
        const rom = st.romanisation;
        push(M, { fn: 'freezeSpellings', args: plain([ents.map((e) => ({ id: e.id, form: e.form })), rom]), out: plain(ROM.freezeSpellings(ents, rom)) });
        for (const e of ents.slice(0, 100)) {
            // the spellings table cut to this entry and a neighbour (all spellEntry reads)
            const sp = st.spellings ? new Map([...st.spellings].filter(([id]) => id === e.id || g.bool(0.002))) : null;
            push(M, { fn: 'spellEntry', args: plain([{ spellings: sp, romanisation: rom }, { id: e.id, form: e.form }]), out: ROM.spellEntry(st, e) });
        }
        for (const examples of [undefined, 30]) {
            const reduced = {
                romanisation: st.romanisation, phonemicRomanisation: st.phonemicRomanisation, spellings: st.spellings ?? null,
                entries: st.entries.map((e) => ({ id: e.id, form: e.form, ipa: e.ipa, gloss: e.gloss, retired: !!e.retired, paradigm: !!e.paradigm })),
                orthographyFrozenAt: st.orthographyFrozenAt,
            };
            push(M, { fn: 'orthographicDepth', args: plain([reduced, examples === undefined ? {} : { examples }]), out: plain(ROM.orthographicDepth(st, examples === undefined ? {} : { examples })) });
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// tidy
// ---------------------------------------------------------------------------------------------------------------
if (doing('tidy')) {
    const M = 'tidy';
    const summary = (ents, res) => {
        const changed = [];
        res.entries.forEach((e, i) => { if (e !== ents[i]) changed.push(i); });
        return { changed, entries: changed.map((i) => plain(res.entries[i])), merges: res.merges, reduced: res.reduced };
    };
    // the recorded big calls, again with the summary (the same arguments run through the same function)
    for (const fn of ['tidyLexicon', 'reduceFrequent']) {
        for (const c of recorded(fn)) {
            const ents = c.args[0];
            const f = fn === 'tidyLexicon' ? TIDY.tidyLexicon : TIDY.reduceFrequent;
            push(M, { fn, args: c.args, out: summary(ents, f(ents, ...c.args.slice(1))) });
        }
    }
    for (const st of statesList) {
        const base = st.entries.slice(0, 900);
        for (let k = 0; k < 3; k++) {
            // a rare segment or two, a triple, compounds and the wider vocabulary
            const ents = base.map((e) => {
                let form = e.form;
                if (g.bool(0.01)) form = [...form, g.pick(CONS)];
                if (g.bool(0.01)) form = [...form, g.pick(VOWS)];
                if (g.bool(0.01) && form.length) form = [form[0], form[0], form[0], ...form];
                // (a copy: two homophones of a real state can share one form array, which reduceFrequent reads as `form === e.form`; a JSON case cannot carry that, and project/evolve.rs keeps the identity itself, `shares_array`)
                const x = { ...e, form: [...form], ipa: form.map((p) => p.ipa).join('') };
                if (g.bool(0.2)) x.compoundOf = ['a', 'b'];
                if (g.bool(0.05)) x.wider = true;
                return x;
            });
            push(M, { fn: 'tidyLexicon', args: plain([ents]), out: summary(ents, TIDY.tidyLexicon(ents)) });
            const opts = g.pick([undefined, {}, { rankCutoff: 1000 }, { maxSteps: 4, rankCutoff: 2000 }, { maxSteps: 1 }]);
            push(M, { fn: 'reduceFrequent', args: plain(opts === undefined ? [ents] : [ents, opts]), out: summary(ents, TIDY.reduceFrequent(ents, opts)) });
            push(M, run('planPruning', [ents.filter((e) => !e.wider)], TIDY.planPruning));
        }
        // a vowel system past the ceiling
        const many = base.slice(0, 600).map((e, i) => ({ ...e, form: [...e.form.slice(0, 3), VOWS[(i * 7) % VOWS.length]] }));
        push(M, run('planPruning', [many], TIDY.planPruning));
        push(M, { fn: 'tidyLexicon', args: plain([many]), out: summary(many, TIDY.tidyLexicon(many)) });
    }
    for (let k = 0; k < 600; k++) {
        const w = randomWord(stateFor());
        const t = g.int(0, 3);
        const f = t === 0 && w.length ? [w[0], w[0], ...w] : t === 1 && w.length > 1 ? [...w.slice(0, 1), w[1], w[1], w[1], ...w.slice(1)] : w;
        push(M, run('capGeminates', [f], TIDY.capGeminates));
    }
}

// ---------------------------------------------------------------------------------------------------------------
// stress
// ---------------------------------------------------------------------------------------------------------------
if (doing('stress')) {
    const M = 'stress';
    const seps = [' ', '  ', ', ', '. ', ' | ', ' ‖ ', '? ', '!', ' ,', '\t'];
    let n = 0;
    for (const st of statesList) {
        for (const variant of [0, 1, 2]) {
            const state = { langId: `${st.langId}#${variant}`, phonotactics: variant === 0 ? st.phonotactics : g.pick(ptVariants) };
            const ents = live(st);
            for (let k = 0; k < 600; k++) {
                const words = Array.from({ length: g.int(1, 6) }, () => {
                    const e = g.pick(ents);
                    const r = g.next();
                    return r < 0.15 ? F.wordToIpaStressed(e.form) : r < 0.2 ? e.ipa + 'ʔ̰' : r < 0.25 ? 'ˈ' + e.ipa : e.ipa;
                });
                let text = words.map((w, i) => (i ? g.pick(seps) : '') + w).join('');
                if (g.bool(0.1)) text = g.pick(seps) + text + g.pick(seps);
                push(M, { fn: 'withStress', args: plain([state, text]), out: ST.withStress(state, text) });
                if (g.bool(0.05)) push(M, { fn: 'withStress', args: plain([state, text]), out: ST.withStress(state, text) });
                n += 1;
            }
            // two marks in one syllable: a diphthong, a long vowel written twice, an NFD-decomposable vowel
            for (const t of ['baˈi.ta', 'kaiˈla', 'saato', 'tóka', 'mãõ ruːa', 'ëa aë', 'pʰai', 'ʃœø', 'aeiou', 'ˌa', '']) {
                push(M, { fn: 'withStress', args: plain([state, t]), out: ST.withStress(state, t) });
            }
        }
    }
    push(M, { fn: 'withStress', args: plain([null, 'kana']), out: ST.withStress(null, 'kana') });
    push(M, { fn: 'withStress', args: plain([{ langId: 'x' }, 'kana']), out: ST.withStress({ langId: 'x' }, 'kana') });
    // the cache: the same langId with another phonotactics answers from it
    const a = { langId: 'cache-test', phonotactics: { ...PT.DEFAULT_PT, stress: { rule: 'initial' } } };
    const b = { langId: 'cache-test', phonotactics: { ...PT.DEFAULT_PT, stress: { rule: 'final' } } };
    for (const s of [a, b, a]) push(M, { fn: 'withStress', args: plain([s, 'tamarako sunima']), out: ST.withStress(s, 'tamarako sunima') });
}

// ---------------------------------------------------------------------------------------------------------------
// synth
// ---------------------------------------------------------------------------------------------------------------
if (doing('synth')) {
    const M = 'synth';
    const b64 = (a) => Buffer.from(a.buffer, a.byteOffset, a.byteLength).toString('base64');
    push(M, { fn: 'PLACE', args: [], out: table('js/engine/speech/synth.js', 'PLACE') });
    push(M, { fn: 'RATE', args: [], out: SY.RATE });
    for (let k = 0; k < 400; k++) {
        const f = {};
        if (g.bool(0.9)) f.height = g.bool(0.8) ? g.int(1, 5) : g.float(-1, 7);
        if (g.bool(0.9)) f.back = g.bool(0.8) ? g.int(1, 3) : g.float(0, 4);
        if (g.bool(0.5)) f.round = g.bool(0.5);
        push(M, run('vowelFormants', [f], SY.vowelFormants));
    }
    const texts = ['', '   ', '‖', 'a', 'ˈkantur ʔa', 'ˈkantur ʔa?', 'ta. ka! pa? ‖ ma | na', 'ra rra ɾa', 't͡sa d͡ʒa pʰa kʼa', 'a˥ a˩ a˧˥', 'ŋ̊a xxx 123 ?a', 'h ʔ ʕ ħ ɦ', 'mã nõ ɲĩ', 'ɬa ɮa ʎa ɫa', 'wa ja ɥa ʋa ɹa ɻa'];
    for (const st of statesList) {
        const ents = live(st);
        for (let k = 0; k < 25; k++) {
            const words = Array.from({ length: g.int(1, 5) }, () => (g.bool(0.5) ? F.wordToIpaStressed(g.pick(ents).form) : g.pick(ents).ipa));
            texts.push(words.map((w, i) => (i ? g.pick([' ', ' ', '. ', '? ', ' ‖ ', ', ']) : '') + w).join('') + g.pick(['', '.', '?', '!']));
        }
    }
    const optsList = [undefined, {}, { pitch: 210, scale: 1.17 }, { pitch: 90 }, { rate: 1.5 }, { rate: 0.6 }, { pitch: 150, rate: 1.2, scale: 0.9 }, { rate: 30 }];
    texts.forEach((t, i) => {
        const opts = i < 15 ? optsList[i % optsList.length] : g.pick(optsList);
        const args = opts === undefined ? [t] : [t, opts];
        const s = SY.speak(...args);
        // a few short ones sample by sample, so a diff names the sample
        if (s.length < 9000 && i % 5 === 0) push(M, { fn: 'speakSamples', args, out: Array.from(s) });
        push(M, { fn: 'speak', args, out: { n: s.length, b64: b64(s) } });
        if (i % 4 === 0) push(M, { fn: 'wav', args, out: b64(SY.wav(s)) });
    });
}

// ---------------------------------------------------------------------------------------------------------------
// unicode: every code point against Node's \p{L}, \p{M} and NFD/NFC/NFKD, then IPA strings
// ---------------------------------------------------------------------------------------------------------------
if (doing('unicode')) {
    const M = 'unicode';
    const ranges = (re) => {
        const r = [];
        let start = -1;
        for (let cp = 0; cp <= 0x110000; cp++) {
            const yes = cp < 0x110000 && !(cp >= 0xd800 && cp <= 0xdfff) && re.test(String.fromCodePoint(cp));
            if (yes && start < 0) start = cp;
            if (!yes && start >= 0) { r.push([start, cp - 1]); start = -1; }
        }
        return r;
    };
    push(M, { fn: 'ranges', args: ['L'], out: ranges(/^\p{L}$/u) });
    push(M, { fn: 'ranges', args: ['M'], out: ranges(/^\p{M}$/u) });
    for (const form of ['NFD', 'NFC']) {
        const changed = [];
        for (let cp = 0; cp < 0x110000; cp++) {
            if (cp >= 0xd800 && cp <= 0xdfff) continue;
            const s = String.fromCodePoint(cp);
            const n = s.normalize(form);
            if (n !== s) changed.push([cp, n]);
        }
        push(M, { fn: 'table', args: [form], out: changed });
    }
    const ipaChars = [...new Set([...CONS, ...VOWS].map((p) => p.ipa).join('') + 'ˈˌ̥̬̹̜̟̠̩̯̈̽˞̴̤̰̼̝̞̘̙̪̺̻̃ⁿˡ̚áéíóúàèìòùâêîôûãõñçüöäëïÿåøæœǎěǐǒǔāēīōūạẹịọụ\u1e9e\u0130')];
    for (let k = 0; k < 20000; k++) {
        const s = Array.from({ length: g.int(1, 10) }, () => g.pick(ipaChars)).join('');
        push(M, { fn: 'normalize', args: [s, 'NFD'], out: s.normalize('NFD') });
        if (k % 4 === 0) push(M, { fn: 'normalize', args: [s, 'NFC'], out: s.normalize('NFC') });
    }
}

for (const m of ALL) if (out[m]) write(m, out[m]);
