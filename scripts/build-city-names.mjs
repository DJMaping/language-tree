/**
 * Every canon city's name, century by century, in the language spoken there
 * (DJ, 19 Dec 2026: "All names of cities will change with the languages
 * changed, don't worry about canon names for the cities").
 *
 *   npm run city-names     (after `andah-sim cities steered`; about 10 minutes)
 *
 * Reads data/sim/steered/city-languages.json (sim/src/cities.rs: the chart
 * language stage spoken at each city each century from when the place was
 * first settled) and writes data/sim/city-names.json:
 *
 *   city -> [{ century, language, name, ipa, how, ... }]
 *
 * One entry whenever the name, the language or how it came changes. `how`:
 *
 *   coined     the first name, made in the language then spoken there: a
 *              describing compound (the engine's own settlement names,
 *              names.js generateName), a founder's name and a head
 *              (Brigh-ton), "new" and a head (Newton), a river and a head
 *              (Plymouth), or a head alone (Bath). Not a canon name.
 *   worn       the same name, carried down the language's own sound changes
 *              since the century before (toponyms.js carryForward, here with
 *              each rule dated so a change inside one language is met too),
 *              a name wearing faster than its words (names.js wearName), at
 *              most once in six centuries (a name that lost a vowel every
 *              century would be one syllable in a thousand years).
 *   borrowed   a different language took the place and its people said the
 *              old name in their own sounds (contact.js adapt): Londinium
 *              became London, Constantinople became Istanbul.
 *   renamed    a different language took the place and gave it a name of its
 *              own, coined as the first was (Eboracum, Jorvik, York; the
 *              Turkish names of 1913-78).
 *
 * How often a conquering people renames rather than keeps (RENAME below):
 * Earth keeps most. England's names survived the Anglo-Saxons (rivers and
 * most big towns), Danes and Normans almost whole; the Americas kept
 * thousands of Native names beside the new ones; the hardest renaming of
 * modern times, Turkey's (state campaign, 1913-1978), changed about 35 to
 * 40 of every 100 village names (about 12,000 villages of some 35,000; the
 * Wikipedia article "Place name changes in Turkey", citing the Special
 * Commission for Name Change and Nisanyan's database), and that is a ceiling,
 * for a state set on it. So a take-over keeps the name in about four cases in
 * five where the new people are of the same family, and in about three in
 * four where not; the biggest places and capitals keep theirs more often
 * (Istanbul, London, Paris, Damascus all carried through).
 *
 * All draws come from derive('city-names', ...) streams of their own, so a
 * change here moves no word of any language.
 */

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { derive } from '../js/engine/rng.js';
import { stateInWorld, projectInWorld } from './world.js';
import { generateName, wearName } from '../js/engine/lexicon/names.js';
import { adapt } from '../js/engine/contact.js';
import { evolveWord } from '../js/engine/soundchange/apply.js';
import { repairHiatus, repairClusters, syllabify } from '../js/engine/phonology/phonotactics.js';
import { wordToIpa } from '../js/engine/features.js';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const RUN = process.argv[2] || 'steered';
const only = process.argv.includes('--only') ? process.argv[process.argv.indexOf('--only') + 1] : null;
const limit = process.argv.includes('--limit') ? Number(process.argv[process.argv.indexOf('--limit') + 1]) : Infinity;
const SRC = path.join(root, 'data/sim', RUN, 'city-languages.json');
const OUT = path.join(root, 'data/sim/city-names.json');
const doc = JSON.parse(fs.readFileSync(path.join(root, 'data/languages.json'), 'utf8'));
const byId = new Map(doc.languages.map((l) => [l.id, l]));
const started = Date.now();

/** The chance a different people, taking a place, gives it a name of their own (see header). */
const RENAME = { sameFamily: 0.2, otherFamily: 0.25, bigPlace: 0.5, capital: 0.4 };
/** A name's words are kept apart from the language's for at least this many years between wearings. */
const WEAR_EVERY = 600;
/** The lexicon of a language is read at the middle of 200-year bands (a state is costly to derive). */
const BAND = 200;

const capital = (s) => s.replace(/\p{L}/u, (c) => c.toUpperCase());
const plain = (g) => String(g).replace(/\s*\([^)]*\)/g, '');

// ---------------------------------------------------------------------------
// languages as they stood
// ---------------------------------------------------------------------------

const states = new Map();
const bandYear = (y) => Math.floor(y / BAND) * BAND + BAND / 2;
function stateOf(langId, year) {
    const key = `${langId}@${bandYear(year)}`;
    if (!states.has(key)) {
        let s = null;
        try { s = stateInWorld(langId, bandYear(year)); } catch (e) { s = null; }
        states.set(key, s && s.entries?.length ? s : null);
    }
    return states.get(key);
}

const isDescendant = (langId, anc) => { for (let c = byId.get(langId); c; c = byId.get(c.parentId)) if (c.id === anc) return true; return false; };
/** When the lines of two chart languages parted: the later birth of the two branches below their last common ancestor (null: different families). */
function partedAt(a, b) {
    const up = (id) => { const v = []; for (let c = byId.get(id); c; c = byId.get(c.parentId)) v.push(c); return v; };
    const A = up(a), B = up(b);
    const ids = new Set(B.map((n) => n.id));
    const ia = A.findIndex((n) => ids.has(n.id));
    if (ia < 0) return null;
    const common = A[ia].id;
    const ib = B.findIndex((n) => n.id === common);
    const ba = ia > 0 ? A[ia - 1].born : A[0].born, bb = ib > 0 ? B[ib - 1].born : B[0].born;
    return Math.max(ba, bb);
}
const familyKey = (id) => { let c = byId.get(id); while (c?.parentId && byId.has(c.parentId)) c = byId.get(c.parentId); return c?.id; };

// ---------------------------------------------------------------------------
// making a name
// ---------------------------------------------------------------------------

function wordsOf(state) {
    const by = new Map();
    for (const e of state.entries) {
        if (e.retired || e.paradigm || e.restricted || !e.form?.length) continue;
        if (!['n', 'adj', 'num'].includes(e.pos)) continue;
        const had = by.get(e.gloss);
        if (!had || (e.rank ?? 999) < (had.rank ?? 999)) by.set(e.gloss, e);
    }
    return by;
}
function clipTo(state, form, n) {
    const syl = syllabify(form, state.phonotactics);
    return syl.length <= n ? form : syl.slice(0, n).flatMap((x) => [...x.onset, ...x.nucleus, ...x.coda]);
}
const joinForms = (state, a, b) => repairClusters(repairHiatus([...a, ...b], state.phonotactics), state.phonotactics);

const HEADS = [['village', 3], ['town', 3], ['city', 1], ['fortress', 2], ['castle', 1], ['house', 1], ['field', 1.5], ['ford', 1], ['bridge', 1], ['hill', 1], ['market', 1], ['harbour', 1]];
const MOUTHS = ['mouth', 'bridge', 'ford', 'harbour', 'town', 'village', 'crossing'];
const SHAPES = [['descriptive', 0.42], ['founder', 0.24], ['new', 0.1], ['river', 0.14], ['simplex', 0.10]];
const draw = (rng, pairs) => {
    let r = rng.float(0, pairs.reduce((s, p) => s + p[1], 0));
    for (const [k, w] of pairs) if ((r -= w) < 0) return k;
    return pairs[pairs.length - 1][0];
};

/** A first name for a place, in the language as it stood. */
function coinName(state, rng, big) {
    const words = wordsOf(state);
    const heads = HEADS.filter(([g]) => words.has(g));
    const headOf = (list) => { const h = list.filter(([g]) => words.has(g)); return h.length ? words.get(draw(rng, h)) : null; };
    const adjFirst = state.syntax?.adjective !== 'NAdj';
    const ownerFirst = state.syntax?.genitive !== 'NGen';
    for (let tries = 0; tries < 30; tries++) {
        const shape = draw(rng, SHAPES.map(([k, w]) => [k, big && k === 'simplex' ? w * 0.3 : w]));
        let form = null, meaning = null;
        if (shape === 'descriptive') {
            const n = generateName(state, rng, { kind: 'settlement' });
            if (n) { form = n.form; meaning = n.gloss; }
        } else if (shape === 'founder') {
            const p = generateName(state, rng, { kind: 'person' });
            const h = headOf(HEADS);
            if (p && h) {
                const pf = clipTo(state, p.form, 2), hf = clipTo(state, h.form, 2);
                form = ownerFirst ? joinForms(state, pf, hf) : joinForms(state, hf, pf);
                meaning = `${p.spelling}'s ${plain(h.gloss)}`;
            }
        } else if (shape === 'new') {
            const nw = words.get('new'), h = headOf(HEADS);
            if (nw && h) {
                const a = clipTo(state, nw.form, 2), hf = clipTo(state, h.form, 2);
                form = adjFirst ? joinForms(state, a, hf) : joinForms(state, hf, a);
                meaning = `new ${plain(h.gloss)}`;
            }
        } else if (shape === 'river') {
            const r = generateName(state, rng, { kind: 'river' });
            const h = headOf(MOUTHS.map((g) => [g, 1]));
            if (r && h) {
                const rf = clipTo(state, r.form, 2), hf = clipTo(state, h.form, 2);
                form = ownerFirst ? joinForms(state, rf, hf) : joinForms(state, hf, rf);
                meaning = `${plain(h.gloss)} on the river ${r.spelling}`;
            }
        } else if (shape === 'simplex') {
            const h = headOf(HEADS);
            if (h) { form = clipTo(state, h.form, 3); meaning = `the ${plain(h.gloss)}`; }
        }
        if (!form) continue;
        // a made name is one to four syllables (a long compound is said short, as Brycgstow became Bristol)
        for (let i = 0; i < 4 && syllabify(form, state.phonotactics).length > 4; i++) form = repairClusters(wearName(form), state.phonotactics);
        form = clipTo(state, form, 4);
        if (form.length < 3 || form.length > 12 || syllabify(form, state.phonotactics).length < 2) continue;
        return { form, meaning, shape };
    }
    return null;
}

// ---------------------------------------------------------------------------
// carrying a name forward (toponyms.js carryForward, with every rule dated)
// ---------------------------------------------------------------------------

/** The nodes from `fromId` down to `toId` (a descendant), oldest first; null if not one. */
function pathDown(fromId, toId) {
    const nodes = [];
    for (let n = byId.get(toId); n; n = byId.get(n.parentId)) {
        nodes.unshift(n);
        if (n.id === fromId) return nodes;
    }
    return null;
}

const rulesOf = (project, nodeId) => { project.stateOf(nodeId); return project.changeSetOf(nodeId)?.rules || []; };

/**
 * A form carried from `y0` to `y1` through the rules dated in between: down
 * the path to a descendant, or (path = [one node]) inside one language.
 */
function carry(form, nodes, y0, y1, phonotactics, key) {
    const project = projectInWorld(nodes[0].id);
    if (!project) return { form, changed: false };
    let out = form, changed = false;
    nodes.forEach((node, i) => {
        const until = i < nodes.length - 1 ? Math.min(nodes[i + 1].born, y1) : y1;
        const rules = rulesOf(project, node.id).filter((r) => r.year != null && r.year > y0 && r.year <= until);
        if (!rules.length) return;
        const res = evolveWord(out, rules, { rootId: key, rank: 400, phonotactics, stageId: node.id });
        const next = repairClusters(repairHiatus(res.segments, phonotactics), phonotactics);
        if (wordToIpa(next) !== wordToIpa(out)) changed = true;
        out = next;
    });
    return { form: out, changed };
}

// ---------------------------------------------------------------------------
// the cities
// ---------------------------------------------------------------------------

const src = JSON.parse(fs.readFileSync(SRC, 'utf8'));
const stats = { cities: 0, borrowedUnchanged: 0, named: 0, coined: 0, worn: 0, borrowed: 0, renamed: 0, shifts: 0, noLanguage: 0, errors: 0, shiftsSameFamily: 0, shiftsOtherFamily: 0 };
const out = [];
const popRank = [...src.cities].sort((a, b) => b.pop - a.pop).map((c) => c.index);

function nameCity(city) {
    const rowsAll = city.centuries.filter((r) => r.chart);
    const names = [];
    let cur = null; // { lang, form, year, sinceWear, key }
    let ordinal = 0;
    const big = popRank.indexOf(city.index) < 60 || city.capital;
    const make = (lang, year, why) => {
        const st = stateOf(lang, year);
        const rng = derive('city-names', city.index, city.name, 'coin', ordinal++, why);
        return st ? { st, made: coinName(st, rng, big) } : { st, made: null };
    };
    for (let ri = 0; ri < rowsAll.length; ri++) {
        const row = rowsAll[ri], nextRow = rowsAll[ri + 1];
        const y = row.year;
        // the chart stage spoken; where it cannot be derived, its nearest relatives
        let lang = null, st = null;
        for (const cand of [row.chart, ...(row.alt || [])]) {
            const s = stateOf(cand, y);
            if (s) { lang = cand; st = s; break; }
        }
        if (!lang) continue;
        // a place is not named before the family's oldest chart language was spoken
        if (!cur && y < (byId.get(familyKey(lang))?.born ?? -Infinity)) continue;
        const spell = (form) => capital(st.romanisation.spell(form));
        let how = null, extra = {};
        if (!cur) {
            const { made } = make(lang, y, 'first');
            if (!made) continue;
            cur = { lang, form: made.form, year: y, sinceWear: 0, key: `c${city.index}` };
            how = 'coined';
            extra = { meaning: made.meaning, shape: made.shape };
            stats.coined++;
        } else {
            const wasForm = cur.form, wasName = names.length ? names[names.length - 1].name : null;
            const path = cur.lang === lang ? [byId.get(lang)] : pathDown(cur.lang, lang);
            // different people only where the line is another family, or the sim says the people changed and the two parted long ago
            const parted = path ? null : partedAt(cur.lang, lang);
            const sameFamily = parted != null;
            // (a place that flickers to another language for one century and back stays the same people's: the run's borders are noisy)
            const flicker = !path && nextRow && nextRow.chart !== row.chart && !(row.alt || []).includes(nextRow.chart) && (nextRow.chart === cur.lang || nextRow.line === rowsAll[ri - 1]?.line);
            const dialect = !path && (flicker || (sameFamily && (row.cont || y - parted < 600)));
            if (path || dialect) {
                // the same people, the same line of language: the name wears with its sound changes
                const nodes = path || [byId.get(lang)];
                const prevSt = stateOf(cur.lang, cur.year) || st;
                const r = carry(cur.form, nodes, cur.year, y, prevSt.phonotactics, cur.key);
                let form = r.form;
                if (!path) form = adapt(form, st); // (the speakers' sister speech: its sounds for any it lacks)
                cur.sinceWear += y - cur.year;
                if (cur.sinceWear >= WEAR_EVERY && r.changed && syllabify(form, st.phonotactics).length >= 3) { form = repairClusters(wearName(form), st.phonotactics); cur.sinceWear = 0; }
                cur.form = form; cur.lang = lang; cur.year = y;
                if (wordToIpa(form) !== wordToIpa(wasForm)) { how = 'worn'; stats.worn++; }
            } else {
                // a different people took the place
                stats.shifts++;
                const same = sameFamily;
                same ? stats.shiftsSameFamily++ : stats.shiftsOtherFamily++;
                const rng = derive('city-names', city.index, city.name, 'rename', ordinal++);
                let p = same ? RENAME.sameFamily : RENAME.otherFamily;
                if (city.capital) p *= RENAME.capital;
                else if (big) p *= RENAME.bigPlace;
                if (rng.bool(p)) {
                    const { made } = make(lang, y, 'renamed');
                    if (made) {
                        cur = { lang, form: made.form, year: y, sinceWear: 0, key: `c${city.index}r${ordinal}` };
                        how = 'renamed'; extra = { was: wasName, meaning: made.meaning, shape: made.shape };
                        stats.renamed++;
                    }
                }
                if (!how) {
                    const form = adapt(cur.form, st);
                    extra = { from: wasName, fromLanguage: cur.lang };
                    cur = { lang, form, year: y, sinceWear: 0, key: `c${city.index}b${ordinal}` };
                    how = 'borrowed'; stats.borrowed++;
                }
            }
        }
        const name = spell(cur.form);
        const last = names[names.length - 1];
        // nothing new this century: the name holds until the next entry
        // (a country's rule changes its language: the entry says so even where the name held)
        if (last && last.name === name && how !== 'renamed' && !(row.via === 'rule' && last.language !== lang)) continue;
        if (how === 'borrowed') stats.borrowedUnchanged += 0;
        if (!how) how = 'worn';
        names.push({ century: y, language: lang, name, ipa: wordToIpa(cur.form), how, ...extra });
    }
    return names;
}

let done = 0;
for (const city of src.cities) {
    if (only && city.name !== only) continue;
    if (done >= limit) break;
    done++;
    stats.cities++;
    let names = [];
    try { names = nameCity(city); } catch (e) { stats.errors++; console.error(`${city.name}: ${e.message}`); }
    if (!names.length) stats.noLanguage++; else stats.named++;
    out.push({ index: city.index, name: city.name, nation: city.nation, x: city.x, y: city.y, capital: city.capital, pop: city.pop, names });
    if (done % 25 === 0) console.error(`${done} cities, ${Math.round((Date.now() - started) / 1000)}s, ${states.size} states`);
}

const doc2 = {
    _readme: "Every canon city's name, century by century, in the language spoken there (DJ, 19 Dec 2026: city names change with the languages; canon names are not kept). Made by scripts/build-city-names.mjs from data/sim/<run>/city-languages.json. names: one entry whenever the name, the language or how it came changes; the name holds until the next entry. how: coined (a first name made in the language then spoken there), worn (the same name after the language's sound changes), borrowed (a different people took the place and said the old name in their own sounds), renamed (they gave it a name of their own). language is the chart language stage spoken then; name is spelled by that stage's own spelling.",
    run: RUN,
    params: { rename: RENAME, wearEvery: WEAR_EVERY, band: BAND },
    sources: { rename: 'Turkey 1913-1978: about 35 to 40 in 100 village names changed (https://en.wikipedia.org/wiki/Place_name_changes_in_Turkey, citing the Special Commission for Name Change and Nisanyan), a ceiling for a state campaign; England, the Americas and most conquests kept most names.' },
    stats,
    cities: out,
};
fs.writeFileSync(OUT, JSON.stringify(doc2));
states.clear();
console.error(JSON.stringify(stats), `${Math.round((Date.now() - started) / 1000)}s`);
