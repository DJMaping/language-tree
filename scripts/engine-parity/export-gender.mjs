/**
 * Parity export for js/engine/morphology/gender.js: node scripts/engine-parity/export-gender.mjs [out.json] [--lang a,b]
 * Real lexicons (scripts/world.js) and mutated copies of their words (a gender already set, a compound's head, a
 * derivative's affix and base, the glosses and domains the rules name, repeated ids), under every system and with
 * trimmed or odd value lists: genderOf, assignGenders (class prefix on and off; unchanged words as null),
 * pronounGender (the pronouns, and the stream's next draw after it), and the small functions.
 */
import * as G from '../../js/engine/morphology/gender.js';
import { derive } from '../../js/engine/rng.js';
import { run, write, plain, YEAR } from './plain.mjs';
import { pack } from './pack.mjs';

// a case's entries go packed (pack.mjs); the wrappers below unpack them
const unpack = (p) => p.entries.map((e) => (Array.isArray(e.form) ? { ...e, form: e.form.map((i) => p.phonemes[i]) } : e));

const cases = [];
cases.push(run('GENDER_SYSTEMS', [], () => Object.entries(G.GENDER_SYSTEMS)));
cases.push(run('GENDER_LABELS', [], () => Object.entries(G.GENDER_LABELS)));
cases.push(run('GENDER_RATES', [], () => Object.entries(G.GENDER_RATES).map(([k, v]) => [k, Object.entries(v)])));
cases.push(run('ANIMATE_GLOSSES', [], () => [...G.ANIMATE_GLOSSES]));
for (const s of ['none', 'sex2', 'sex3', 'animacy', 'classes', 'bogus']) for (const c of [null, 0, 1, 3, 5, 8, 12, -2, 2.7, -1.5])
    cases.push(run('genderValues', [s, c], (a, b) => (b == null ? G.genderValues(a) : G.genderValues(a, b))));
for (const g of [null, '', 'M', 'HUM', 'x']) cases.push(run('nounClassOf', [g], G.nounClassOf));
for (const c of [null, '', 'n', 'nHUM', 'nRND', 'nM', 'n1', 'vHUM', 'nHUMX', 'nABS']) cases.push(run('genderOfClass', [c], G.genderOfClass));

// a changed word, short: its key count, its last three keys (where a spread puts a new key) and the two it sets
const tail = (e) => { const k = Object.keys(e).filter((x) => e[x] !== undefined); return { n: k.length, last: k.slice(-3).join(','), gender: e.gender, class: e.class }; };
const SYSTEMS = ['none', 'sex2', 'sex3', 'animacy', 'classes', 'bogus'];
const VALUES = [null, ['M', 'F'], ['F', 'N'], ['M'], ['HUM', 'ANI', 'PLA'], ['AN', 'IN', 'F'], ['THG'], []];
const GLOSSES = ['woman', 'mother', 'queen', 'girl', 'man (male)', 'father', 'king', 'lord', 'god', 'thief', 'army', 'stick', 'rope (thick)', 'river', 'egg', 'stone', 'moon', 'head', 'water', 'idea'];
const DOMAINS = ['person', 'kinship', 'animal', 'plant', 'agriculture', 'tool', 'food', 'cognition', 'body', 'space', 'colour', 'motion', 'constructor', 'toString'];
const AFFIXES = ['DIM', 'AUG', 'COLL', 'AGENT', 'ABSTRACT', 'INSTRUMENT', 'PLACE', 'ADJZ', ''];

const g = derive('parity', 'gender', 'inputs');
const li = process.argv.indexOf('--lang');
const langs = li > 0 ? process.argv[li + 1].split(',') : ['casan', 'rterrider', 'sakernlesi', 'dorimian', 'mintarchesee'];
const { stateInWorld } = await import('../world.js');
let words = 0;
for (const id of langs) {
    const real = plain(stateInWorld(id, YEAR).entries);
    // link targets: real words only (their links are the lexicon's own, and never a cycle)
    const targets = real.map((e) => e.id);
    const syn = [];
    for (let i = 0; i < 1500; i++) {
        const e = JSON.parse(JSON.stringify(g.pick(real)));
        e.id = g.bool(0.03) ? g.pick(targets) : `syn-${i}`;
        if (g.bool(0.6)) e.pos = 'n';
        if (g.bool(0.3)) e.gloss = g.pick(GLOSSES);
        if (g.bool(0.3)) e.domain = g.pick(DOMAINS);
        if (g.bool(0.25)) e.gender = g.pick(['M', 'F', 'N', 'AN', 'IN', 'HUM', 'RND', 'x', '', null]);
        if (g.bool(0.15)) e.compoundOf = { head: g.pick([...targets.slice(0, 50), g.pick(targets), 'missing', 7, '']), modifier: g.pick(targets) };
        if (g.bool(0.2)) e.derivedFrom = { base: g.pick([g.pick(targets), 'missing']), affix: g.pick(AFFIXES) };
        if (g.bool(0.05)) e.paradigm = true;
        if (g.bool(0.1)) e.class = g.pick(['vx1', 'nx12', 'ax3', 'nHUM', 'n1', 'xx1', null]);
        if (g.bool(0.1)) e.form = e.form.slice(0, g.int(0, e.form.length));
        syn.push(e);
    }
    const entries = [...real, ...syn];
    words += entries.length;
    const combos = [];
    for (const s of SYSTEMS) for (const v of VALUES) for (const by of [true, false]) combos.push([s, v, by]);
    cases.push(run('genderOfAll', [pack(entries), combos], (pk, cs) => {
        const es = unpack(pk);
        const byId = new Map(es.map((e) => [e.id, e]));
        return cs.map(([s, v, by]) => es.map((e) => (v == null ? G.genderOf(e, s, by ? byId : undefined) : G.genderOf(e, s, by ? byId : undefined, v))));
    }));
    const acombos = [];
    for (const s of SYSTEMS) for (const v of [null, ['M', 'F'], ['HUM', 'ANI', 'PLA'], []]) for (const cp of [false, true]) acombos.push([s, v, cp]);
    // twice over: on the real words alone (gender and class as the lexicon has them) and with the mutated ones
    for (const es of [real, entries]) {
        cases.push(run('assignGenders', [pack(es), acombos], (pk, cs) => cs.map(([s, v, cp], _, __, xs = unpack(pk)) => {
            const out = v == null ? G.assignGenders(xs, s, undefined, { classPrefix: cp }) : G.assignGenders(xs, s, v, { classPrefix: cp });
            return out === xs ? 'same' : out.flatMap((e, i) => (e === xs[i] ? [] : [[i, tail(e)]]));
        })));
    }
    const pcombos = [];
    for (const s of SYSTEMS) for (let k = 0; k < 20; k++) pcombos.push([s, [id, 'pronouns', s, String(k)]]);
    const prons = real.filter((e) => e.pos === 'pron');
    for (const es of [prons, prons.filter((e) => e.gloss !== 'he'), [...syn.filter((e) => e.pos === 'pron'), ...prons]]) {
        cases.push(run('pronounGender', [pack(es), pcombos], (pk, cs) => cs.map(([s, seed], _, __, xs = unpack(pk)) => {
            const rng = derive(...seed);
            const out = G.pronounGender(xs, s, rng);
            return { changed: out.flatMap((e, i) => (e === xs[i] ? [] : [[i, { ...tail(e), form: e.form.map((p) => p.ipa).join('|'), ipa: e.ipa, syllables: e.syllables, sameWordAs: e.sameWordAs }]])), after: rng.next() };
        })));
    }
}
write('gender', cases, process.argv[2] && !process.argv[2].startsWith('--') ? process.argv[2] : undefined);
console.log(`${words} words`);
