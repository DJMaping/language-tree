/** Parity export for js/engine/features.js: node scripts/engine-parity/export-features.mjs [out.json] */
import * as F from '../../js/engine/features.js';
import { derive } from '../../js/engine/rng.js';
import { run, write } from './plain.mjs';

const cases = [];
const g = derive('parity', 'features', 'inputs');
const MODS = ['aspirated', 'glottalised', 'palatalised', 'labialised', 'long'];
const phs = new Map();
const keep = (p) => { if (p && !phs.has(JSON.stringify(p))) phs.set(JSON.stringify(p), p); };

for (const place of [...F.PLACES, 'nowhere']) for (const manner of [...F.MANNERS, 'click']) for (const voice of [false, true]) for (const lateral of [false, true]) {
    for (let k = 0; k < 8; k++) {
        const spec = { place, manner, voice, lateral };
        for (const m of MODS) if (g.bool(0.3)) spec[m] = true;
        const c = run('consonant', [spec], F.consonant);
        cases.push(c); keep(c.out);
    }
}
cases.push(run('consonant', [{}], F.consonant));
for (const height of [-1, 0, 1, 1.4, 1.5, 2, 2.5, 3, 4, 4.5, 5, 6]) for (const back of [0, 1, 1.5, 2, 2.5, 3, 4]) for (const round of [false, true]) {
    for (const tone of [null, 0, 1, 2, 3, 4, 5, 6, 2.5, -1]) {
        const spec = { height, back, round, tone, nasal: g.bool(0.3), long: g.bool(0.3), stress: g.int(0, 2) };
        const c = run('vowel', [spec], F.vowel);
        cases.push(c); keep(c.out);
    }
}
cases.push(run('vowel', [{}], F.vowel));
const all = [...phs.values()];
const ipas = [...new Set(all.map((p) => p.ipa))];
const junk = ['', '?', 'ː', 'xx', 'tʰʰ', 'a˥˩', 'kʷʲː', 'b̥', 'ʔ̬', 'ãː˧', 'ɡ͡b', 'nope', 'ʰa', 'aʰ', 'p̪'];
for (const s of [...ipas, ...junk]) cases.push(run('fromIpa', [s], F.fromIpa));

// words: random symbols, stress marks, dots, spaces
const SYM = [...ipas.filter((s) => s !== '?' && !s.includes('?')), 'ˈ', 'ˌ', '.', ' ', '\t'];
const words = [];
for (let i = 0; i < 1500; i++) words.push(Array.from({ length: g.int(1, 9) }, () => g.pick(SYM)).join(''));
words.push('kanta', 'ˈpatreː', 'paˈteːr', 't͡ʃʰa', 'aqx#', 'ab?c', 'k a n', 'ˈˌa');
for (const w of words) {
    const c = run('parseWord', [w], F.parseWord);
    cases.push(c);
    if (Array.isArray(c.out)) { cases.push(run('wordToIpaStressed', [c.out], F.wordToIpaStressed)); cases.push(run('wordToIpa', [c.out], F.wordToIpa)); }
}
for (const p of all) { cases.push(run('describe', [p], F.describe)); cases.push(run('sonorityOf', [p], F.sonorityOf)); }
cases.push(run('describe', [null], F.describe));
cases.push(run('sonorityOf', [null], F.sonorityOf));

const MATCHERS = [
    { type: 'C', manner: 'stop', voice: false }, { type: 'V', height: [1, 2] }, { manner: { not: 'stop' } }, { is: 'p' }, { is: ['a', 'i', 'u'] },
    { class: 'obstruent' }, { class: ['nasal', 'liquid'] }, { any: [{ is: 'j' }, { type: 'V', back: 1 }] }, { height: { min: 2, max: 4 } },
    { height: { min: 2.5 } }, { voice: { not: true } }, { tone: null }, { tone: { not: null } }, { stress: 1 }, { place: ['velar', 'uvular'] },
    { type: 'V', round: true, long: false }, { nope: 1 }, { nope: { not: 1 } }, { back: { max: 1 } }, { voice: { min: 1 } }, { place: { min: 'm' } },
    { is: null }, { type: null }, { any: [] }, { any: null, is: 'a' }, {}, { long: true, class: 'consonant' }, { manner: 'nasal', place: { not: ['alveolar'] } },
];
const sample = all.filter((_, i) => i % 7 === 0);
for (const p of sample) for (const m of MATCHERS) cases.push(run('matches', [p, m], F.matches));
for (const m of MATCHERS.slice(0, 4)) cases.push(run('matches', [null, m], F.matches));
for (const p of sample) for (const c of [...Object.keys(F.NATURAL_CLASSES), 'bogus']) cases.push(run('inClass', [p, c], F.inClass));

const DELTAS = [
    { voice: true }, { voice: false }, { height: '-1' }, { height: '+1' }, { back: '+0.5' }, { height: 2 }, { manner: 'fricative' }, { place: 'palatal' },
    { type: 'V', height: 1, back: 1 }, { type: 'C', place: 'velar', manner: 'approximant', voice: true }, { tone: '+1' }, { tone: 3 }, { stress: '+1' },
    { long: true }, { nasal: true }, { aspirated: true }, { glottalised: true }, { palatalised: true }, { labialised: true }, { lateral: true, manner: 'approximant' },
    { manner: 'trill', lateral: true }, { height: '-2', round: true }, { manner: 'tap' }, { place: 'glottal', manner: 'fricative' }, {},
];
for (const p of sample) for (const d of DELTAS) cases.push(run('applyDelta', [p, d], F.applyDelta));
write('features', cases, process.argv[2]);
