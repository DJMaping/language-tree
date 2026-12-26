// CLI: `npm test` — unit tests for the pure logic the timeline-accuracy
// features rely on: schema validation of the newer language fields
// (reconstructed / bornCirca / diedCirca / diverged / populationSeries / region)
// and the vitality derivation in model.js (vitalityOf / vitalityAt).
//
// Zero-dependency, same spirit as scripts/validate.js — just imports the shared
// browser modules (they are DOM-free) and asserts against them.

import fs from 'node:fs';
import { changeValue } from '../js/views/change-map.js';
import { ASKED, question, kmBetween, placePoints } from '../js/views/guess-pick.js';
import { aliveInLine, marksOf } from '../js/wiki-history.js';
import { runsOf, townName } from '../js/views/sim-map-data.js';
import { rulings, oneWordFor } from '../js/engine/lexicon/academy.js';
import { parseWord } from '../js/engine/features.js';
import { validateDoc } from '../js/validate.js';
import { buildModel } from '../js/model.js';
import { compare, lev } from '../js/views/drift-measure.js';
import { wordGroups, groupKey, endingNote, loanDonor } from '../js/views/word-groups.js';

let pass = 0, fail = 0;
const ok = (cond, msg) => { if (cond) pass++; else { fail++; console.error(`  FAIL: ${msg}`); } };
const eq = (a, b, msg) => ok(a === b, `${msg} (got ${JSON.stringify(a)}, want ${JSON.stringify(b)})`);
const hasErr = (errors, path) => errors.some(e => e.path === path);

// A minimal valid document; each test tweaks a clone.
const base = () => ({ config: { presentYear: 1765 }, languages: [{ id: 'a', name: 'A', born: 0 }], borrowings: [], events: [] });
const modelOf = (languages) => buildModel({ config: { presentYear: 1765 }, languages });

// --- validation: new optional language fields -----------------------------

eq(validateDoc(base()).length, 0, 'baseline doc is valid');

{
    const d = base(); d.languages[0].reconstructed = 'yes';
    ok(hasErr(validateDoc(d), 'languages[0].reconstructed'), 'non-boolean reconstructed is flagged');
}
{
    const d = base(); d.languages[0].bornCirca = 1;
    ok(hasErr(validateDoc(d), 'languages[0].bornCirca'), 'non-boolean bornCirca is flagged');
}
{
    const d = base(); d.languages[0].diedCirca = 'x';
    ok(hasErr(validateDoc(d), 'languages[0].diedCirca'), 'non-boolean diedCirca is flagged');
}
{
    const d = base(); d.languages[0].diverged = 'x';
    ok(hasErr(validateDoc(d), 'languages[0].diverged'), 'non-boolean diverged is flagged');
}
{
    const d = base(); d.languages[0].diverged = true; // no died
    ok(hasErr(validateDoc(d), 'languages[0].diverged'), 'diverged without a died year is flagged');
}
{
    const d = base(); d.languages[0].died = 100; d.languages[0].diverged = true;
    eq(validateDoc(d).length, 0, 'diverged with a died year is valid');
}
{
    // "Evolved away" needs no death date when a successor supplies the end year:
    // a stage successor counts, not only a branch daughter.
    const d = base();
    d.languages[0].diverged = true; // no died
    d.languages.push({ id: 'b', name: 'B', born: 500, parentId: 'a', relation: 'stage' });
    eq(validateDoc(d).length, 0, 'diverged with a stage successor and no died is valid');
}
{
    const d = base();
    d.languages[0].diverged = true; // no died
    d.languages.push({ id: 'b', name: 'B', born: 300, parentId: 'a', relation: 'branch' });
    eq(validateDoc(d).length, 0, 'diverged with a branch daughter and no died is valid');
}

// --- diverged end year derived from the last successor (no died needed) ----
eq(modelOf([
    { id: 'a', name: 'A', born: 0, diverged: true },
    { id: 'b', name: 'B', born: 500, parentId: 'a', relation: 'stage' },
]).diedOf({ id: 'a', name: 'A', born: 0, diverged: true }), 500,
    'diverged end derives from a stage successor birth when no died');

eq(modelOf([
    { id: 'a', name: 'A', born: 0, diverged: true },
    { id: 'b', name: 'B', born: 300, parentId: 'a', relation: 'branch' },
    { id: 'c', name: 'C', born: 700, parentId: 'a', relation: 'stage' },
]).diedOf({ id: 'a', name: 'A', born: 0, diverged: true }), 700,
    'diverged end is the LAST successor birth across branch + stage');
{
    const d = base(); d.languages[0].region = 42;
    ok(hasErr(validateDoc(d), 'languages[0].region'), 'non-string region is flagged');
}
{
    const d = base(); d.languages[0].populationSeries = { year: 1, count: 2 };
    ok(hasErr(validateDoc(d), 'languages[0].populationSeries'), 'non-array populationSeries is flagged');
}
{
    const d = base(); d.languages[0].populationSeries = [{ year: 'x', count: 5 }];
    ok(hasErr(validateDoc(d), 'languages[0].populationSeries[0].year'), 'non-integer population year is flagged');
}
{
    const d = base(); d.languages[0].populationSeries = [{ year: 1000, count: -3 }];
    ok(hasErr(validateDoc(d), 'languages[0].populationSeries[0].count'), 'negative population count is flagged');
}
{
    const d = base();
    Object.assign(d.languages[0], {
        died: 1500, reconstructed: true, bornCirca: true, diedCirca: true,
        region: 'North', populationSeries: [{ year: 0, count: 10 }, { year: 1500, count: 20 }],
    });
    eq(validateDoc(d).length, 0, 'all new fields set validly → 0 errors');
}

// --- vitalityOf: overall (latest) classification --------------------------

eq(modelOf([{ id: 'x', name: 'X', born: 1000 }]).vitalityOf('x'), null, 'no series → no vitality');

eq(modelOf([{ id: 'x', name: 'X', born: 1000, populationSeries: [{ year: 1000, count: 10 }, { year: 1500, count: 100 }] }])
    .vitalityOf('x').level, 'ne', 'latest at peak → NE (safe)');

eq(modelOf([{ id: 'x', name: 'X', born: 1000, populationSeries: [{ year: 1000, count: 100 }, { year: 1200, count: 80 }, { year: 1500, count: 60 }] }])
    .vitalityOf('x').level, 'vu', 'falling to 0.6 of peak → VU (vulnerable)');

eq(modelOf([{ id: 'x', name: 'X', born: 1000, populationSeries: [{ year: 1000, count: 100 }, { year: 1500, count: 20 }] }])
    .vitalityOf('x').level, 'se', 'fallen to 0.2 of peak → SE (severely endangered)');

eq(modelOf([{ id: 'x', name: 'X', born: 1000, populationSeries: [{ year: 1000, count: 100 }, { year: 1500, count: 10 }] }])
    .vitalityOf('x').level, 'cr', 'fallen to 0.1 of peak → CR (critically endangered)');

eq(modelOf([{ id: 'x', name: 'X', born: 1000, populationSeries: [{ year: 1000, count: 100 }, { year: 1200, count: 20 }, { year: 1500, count: 30 }] }])
    .vitalityOf('x').level, 'de', 'recovering from 0.2 of peak → promoted one step to DE');

eq(modelOf([{ id: 'x', name: 'X', born: 1000, populationSeries: [{ year: 1000, count: 100 }, { year: 1200, count: 60 }, { year: 1500, count: 70 }] }])
    .vitalityOf('x').level, 'vu', 'recovering at 0.7 of peak → VU (promotion capped, NE only via peak)');

eq(modelOf([{ id: 'x', name: 'X', born: 1000, populationSeries: [{ year: 1000, count: 50 }] }])
    .vitalityOf('x').level, 'ne', 'single point at its own peak → NE (no crash)');

// ex only for a true extinction (died, no stage successor, not diverged)
eq(modelOf([{ id: 'x', name: 'X', born: 1000, died: 1500, populationSeries: [{ year: 1000, count: 100 }, { year: 1500, count: 100 }] }])
    .vitalityOf('x').level, 'ex', 'extinct language → EX');

ok(modelOf([{ id: 'x', name: 'X', born: 1000, died: 1500, diverged: true, populationSeries: [{ year: 1000, count: 100 }, { year: 1500, count: 100 }] }])
    .vitalityOf('x').level !== 'ex', 'diverged language is not "ex"');

{
    const m = modelOf([
        { id: 'old', name: 'Old', born: 1000, died: 1200, populationSeries: [{ year: 1000, count: 50 }, { year: 1200, count: 50 }] },
        { id: 'mod', name: 'Mod', born: 1200, parentId: 'old', relation: 'stage' },
    ]);
    ok(m.vitalityOf('old').level !== 'ex', 'stage hand-over (died but has a stage successor) is not "ex"');
}

// --- vitalityAt: scrub/play-head classification ---------------------------

{
    const m = modelOf([{ id: 'x', name: 'X', born: 1000, populationSeries: [{ year: 1000, count: 0 }, { year: 1500, count: 100 }] }]);
    eq(m.vitalityAt('x', 900), null, 'before birth → no badge');
    eq(m.vitalityAt('x', 1250).latest.count, 50, 'interpolates population at the scrub year');
    eq(m.vitalityAt('x', 1100).level, 'de', 'early in a growing series (0.2 of peak, rising) → promoted to DE');
    eq(m.vitalityAt('x', 1500).level, 'ne', 'grown to its peak → NE (safe)');
}
{
    const m = modelOf([{ id: 'x', name: 'X', born: 1000, died: 1400, populationSeries: [{ year: 1000, count: 100 }, { year: 1400, count: 100 }] }]);
    eq(m.vitalityAt('x', 1500).level, 'ex', 'past the death year of an extinct language → EX');
}

// --- core model structure (regression net for model.js refactors) ---------

{
    const m = modelOf([
        { id: 'p', name: 'Proto', born: -100 },
        { id: 'o', name: 'Old', born: 0, parentId: 'p', relation: 'stage' },
        { id: 'm', name: 'Modern', born: 200, parentId: 'o', relation: 'stage' },
        { id: 'd1', name: 'D1', born: 50, parentId: 'o', relation: 'branch', color: '#123456' },
        { id: 'd2', name: 'D2', born: 60, parentId: 'o', relation: 'branch' },
        { id: 'gd', name: 'GD', born: 120, parentId: 'd1', relation: 'branch' },
    ]);

    eq(m.chainOf(m.byId.get('p')).map(x => x.id).join(','), 'p,o,m', 'chainOf walks the stage chain in order');
    eq(m.roots.map(r => r.id).join(','), 'p', 'the only root is the family head');
    eq((m.branchChildren.get('o') ?? []).map(c => c.id).join(','), 'd1,d2', 'branch children sort by birth year');

    eq(m.colorOf.get('gd'), '#123456', 'an explicit color flows down to a descendant');
    eq(m.colorOf.get('d2'), 'var(--fam-0)', 'a language with no override inherits the family palette slot');

    const lin = m.lineageOf('d1');
    ok(['p', 'o', 'd1', 'gd'].every(id => lin.has(id)), 'lineageOf spans ancestors and descendants');
    ok(!lin.has('d2'), 'lineageOf excludes a sibling branch');

    eq(m.siblingsOf('d1').map(s => s.id).join(','), 'd1,d2', 'siblingsOf matches the layout packing order');
    ok(m.blockersOf('o').length >= 3, 'blockersOf lists the languages that depend on a node');
}

// --- How different are they: the drift measure ----------------------------

{
    eq(lev('abc', 'abc'), 0, 'identical words are 0 apart');
    eq(lev('abc', 'xyz'), 1, 'wholly different words are 1 apart');
    eq(lev('abcd', 'abxd'), 0.25, 'one segment in four is a quarter');
    const A = { ids: ['r1', 'r2', 'compound', null, 'r5'], words: ['pa', 'ta', 'kapa', null, 'sa'] };
    const B = { ids: ['r1', 'loan:x', 'compound', 'r4', 'r5'], words: ['pa', 'zu', 'napa', 'ma', 'so'] };
    const c = compare(A, B, ['one', 'two', 'three', 'four', 'five']);
    eq(c.both, 3, 'a gap and two compounds are left out of the count');
    eq(c.kept, 2, 'two meanings keep their root');
    eq(+c.lex.toFixed(3), 0.333, 'one meaning in three replaced');
    eq(c.sound, 0.25, 'sound change is read on the kept words only: pa=pa, sa>so is 0.5, mean 0.25');
    eq(+c.combined.toFixed(3), 0.292, 'combined is half and half');
    eq(c.replaced[0].how, 'a loan', 'a replaced word says it was a loan');
}

// --- Language academies and mistranslations -------------------------------

{
    const w = (id, ipa, gloss, extra = {}) => ({ id, ipa, gloss, rank: 1, form: parseWord(ipa), ...extra });
    const loan = (from, year, kind = 'loan', borrowingId = 'b') => ({ loan: { from, year, kind, borrowingId } });
    const st = {
        phonotactics: { onset: { max: 1 }, coda: { max: 1 } },
        entries: [
            w('r1', 'pata', 'king'), w('r2', 'pata', 'abolish'), w('r3', 'sami', 'move'), w('r4', 'kilu', 'picture'),
            w('l1', 'rone', 'king', loan('x', 1600)), w('l2', 'fide', 'video', loan('lastnu', 1700)), w('l3', 'ɡosu', 'tea', loan('x', 1650)),
            w('l4', 'vin', 'wine', loan('x', 900)), w('l5', 'beli', 'wine', loan('y', 1700)),
            w('l6', 'dodo', 'picture', loan('d', 1700, 'dialect')), w('l7', 'nonu', 'move', loan('old', 1600, 'superstrate', 'learned:z:1600')),
        ],
    };
    const by = new Map(rulings(st, 1500).map((r) => [r.foreign.gloss, r]));
    eq([...by.keys()].sort().join(), 'king,tea,video,wine', 'dialect and learned words are not foreign');
    eq(by.get('king').entry.id, 'r1', 'its own word is put forward');
    eq(by.get('wine').entry.id, 'l4', 'a loan older than the window counts as home');
    eq(by.get('video').ruling, 'coined', 'a modern thing gets a compound of its own words');
    eq(by.get('tea').ruling, 'kept', 'with no word of its own the foreign one stays');
    eq(oneWordFor(st, ['king', 'abolish']).ipa, 'pata', 'two meanings on one sound are found');
    eq(oneWordFor(st, ['king', 'move']), null, 'and two sounds are not');
}

// --- One sound change on the map ------------------------------------------

{
    const data = { changes: [], languages: { mother: [[0, 100], [1, 900]], child: [[2, 1200]] } };
    const parentOf = (id) => ({ child: 'mother' })[id], bornOf = (id) => ({ mother: 0, child: 500 })[id];
    const at = (id, k, y) => changeValue(data, parentOf, bornOf, id, k, y);
    eq(at('child', 0, 600), '300 to 1,000 years before', 'a daughter has what her mother did before she left');
    eq(at('child', 1, 1500), 'not', 'and not what her mother did after');
    eq(at('child', 2, 1100), 'not', 'a change yet to come has not happened');
    eq(at('child', 2, 1300), 'in the last 300 years', 'and is recent once it has');
    eq(at('nobody', 0, 1300), 'no record', 'an unmeasured language says so');
}

// --- the clickable maps ----------------------------------------------------

{
    eq(runsOf([{ year: 0, name: 'A' }, { year: 100, name: 'A' }, { year: 200, name: 'B' }, { year: 300, name: 'A' }]).map((r) => `${r.name} ${r.from}-${r.to}`).join(), 'A 0-100,B 200-200,A 300-300', 'centuries of one speech join, a return starts again');
    const town = { names: [{ century: 100, name: 'Old' }, { century: 500, name: 'New' }] };
    eq(townName(town, 0), null, 'a town has no name before its first');
    eq(townName(town, 499)?.name, 'Old', 'a name holds until the next');
    eq(townName(town, 500)?.name, 'New', 'and changes with it');
}

// --- the wiki's history on the tree ----------------------------------------

{
    const raw = (f) => JSON.parse(fs.readFileSync(new URL(`../data/${f}`, import.meta.url), 'utf8'));
    const model = buildModel(raw('languages.json')), wiki = raw('history/wiki-events.json');
    const ids = [...wiki.events, ...wiki.colonies].flatMap((e) => [...e.from, ...e.to]);
    eq(ids.filter((id) => !model.byId.has(id)).join(), '', 'every language the wiki history names is on the chart');
    eq([...wiki.events, ...wiki.colonies].filter((e) => e.endYear != null && e.endYear < e.year).length, 0, 'nothing ends before it begins');
    const marks = marksOf(model, wiki);
    eq([...marks].filter(([id, l]) => l.some((m) => model.byId.get(id).born > m.year)).length, 0, 'no language is marked before it was born');
    eq(marks.get('old-ealdorii')?.some((m) => m.label === 'Yethran conquest of Alzuria'), true, 'the Yethran conquest stands on Old Ealdorii');
    const line = buildModel({ config: {}, languages: [{ id: 'a', name: 'A', born: 0 }, { id: 'b', name: 'B', born: 500, parentId: 'a', relation: 'branch' }] });
    eq(aliveInLine(line, 'b', 300), 'a', 'before a language was born its mother was spoken');
    eq(aliveInLine(line, 'b', -10), null, 'and before her, nobody known');
}

// --- guess the language ----------------------------------------------------

{
    const pool = ['a1', 'a2', 'a3', 'a4', 'b1', 'b2', 'c1', 'd1', 'e1'].map((id) => ({ id, family: id[0] }));
    let seed = 7;
    const rnd = () => { seed = (seed * 16807) % 2147483647; return seed / 2147483647; };
    let fair = 0, kin = 0, hardA = 0;
    const N = 300;
    for (let i = 0; i < N; i++) {
        const easy = question(pool, { glosses: ASKED, rnd }), hard = question(pool, { glosses: ASKED, hard: true, rnd });
        if (easy.options.includes(easy.id) && new Set(easy.options.map((o) => o[0])).size === 4 && new Set(easy.glosses).size === 6) fair++;
        if (hard.id[0] === 'a') { hardA++; if (hard.options.every((o) => o[0] === 'a')) kin++; }
    }
    eq(fair, N, 'an easy question has its answer among four families, and six different words');
    eq(kin, hardA, 'a hard one keeps to the family');
    eq(pool.some((p) => p.id === question(pool, { glosses: ASKED, recent: pool.slice(1).map((x) => x.id), rnd }).id && p.id !== 'a1'), false, 'a language asked lately waits');
    eq(Math.round(kmBetween([0, 0], [90, 0])), 10008, 'a quarter of the way round');
    eq([placePoints(0), placePoints(1733) > 45 && placePoints(1733) < 50, placePoints(15000)].join(), '100,true,0', 'points fall with distance');
}

// --- word across the tree --------------------------------------------------

{
    eq([groupKey('r0145+DIM@1093'), groupKey('cmp:r0163+r0145+DIM@-363'), groupKey('r0153~all'), groupKey('loan:dahen')].join(' '), 'r0145 cmp:r0163+r0145 r0153~all loan:dahen', 'an added ending leaves it the same word; a compound is its own');
    eq(endingNote('r0145+DIM@1093'), 'with a “little” ending', 'the ending is said in words');
    const rows = [
        { id: 'p', name: 'Proto', born: 0, living: false, set: 'r0001' },
        { id: 'a', name: 'A', born: 10, living: true, set: 'cmp:r0002+r0001+DIM@20' },
        { id: 'b', name: 'B', born: 10, living: true, set: 'r0001+AUG@30' },
        { id: 'c', name: 'C', born: 10, living: true, set: 'r0001' },
    ];
    const g = wordGroups(rows, 'p', { byId: new Map() });
    const m = { byId: new Map([['ost', {}], ['ak', {}]]), borrowings: [{ id: 'h-1', fromId: 'ost' }] };
    eq(['loan:ak', 'loan:h-1:r0001+DIM@5', 'loan:sim:areal:ak:ost:-5:r0001', 'loan:learned:ost:5:r0001', 'loan:zz:r1'].map((s) => loanDonor(s, m) ?? '-').join(' '), 'ak ost ak ost -', 'a word built on a loan still says who lent it');
    eq(g.map((x) => `${x.letter} ${x.living} ${x.text}`).join(' | '), 'A 2 the old word of Proto | B 1 a new compound, first in A, with word A inside it', 'the most spoken word is A, and a compound says what it holds');
}

// --- report ---------------------------------------------------------------

console.log(`${pass} passed, ${fail} failed.`);
process.exit(fail ? 1 : 0);
