/**
 * The gazetteer: every canon city read in its country's language.
 *
 *   node scripts/build-gazetteer.js        (npm run gazetteer; about a minute)
 *
 * For each of DJ's canon cities (data/canon/cities-by-state.json, one sheet
 * per country), in each official language of its country (the chart's own,
 * the languages' `areas`, as the Language map shows them, then the atlas's,
 * data/canon/people-atlas-languages.json; a colonial one where neither
 * names one the engine has):
 *   read     how the language's speakers say it: by the language's own
 *            spelling, a letter it never writes heard as its nearest sound
 *            (js/engine/text/places.js), with those letters named;
 *   breaks   how many of its syllables the language's own rules forbid;
 *   bits     how like the language's own words it looks (letter trigrams,
 *            bits per letter: fewer is more alike).
 * And over every living language, the three it looks most like, so a name
 * that is foreign to its country's language says where it seems to come
 * from (a people before, a coloniser, a neighbour).
 *
 * Writes data/gazetteer.json for the Views window's Place names, with each
 * reading language's spelling and sounds, so the window can read any typed
 * name too, and draws every name in the script the language writes
 * (data/scripts.json). Rerun after editing the chart or the canon cities;
 * the window warns when the chart has changed since. Nothing it writes
 * changes a word.
 */

import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import { fileURLToPath } from 'node:url';
import { createProject } from '../js/engine/project.js';
import { familyInputs } from './world.js';
import { spellEntry, buildRomanisation } from '../js/engine/phonology/romanise.js';
import { syllabify } from '../js/engine/phonology/phonotactics.js';
import { readerJson, readerFrom, readName, syllableBreaks, trigramModel, bitsPerLetter, soundModel, typicality, pairsJson, modelToJson, modelFromJson, ENGLISH, STATE_ALIAS } from '../js/engine/text/places.js';
import { parseWord } from '../js/engine/features.js';
import { familyFingerprints } from './fingerprint.js';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const read = (rel) => JSON.parse(fs.readFileSync(path.join(root, rel), 'utf8'));
const raw = fs.readFileSync(path.join(root, 'data/languages.json'), 'utf8');
const doc = JSON.parse(raw);
const configs = read('data/lang-config.json');
const atlas = read('data/canon/people-atlas-languages.json').states;
const sheets = read('data/canon/cities-by-state.json').states;
const positioned = read('data/canon/cities.json').cities;
const started = Date.now();
const NAME_GLOSSES = [...new Set(Object.values(ENGLISH).flat())];

const byId = new Map(doc.languages.map((l) => [l.id, l]));
const rootOf = (l) => { let c = l; while (c.parentId && byId.has(c.parentId)) c = byId.get(c.parentId); return c.id; };
const familyName = new Map((doc.families || []).map((f) => [f.rootId, f.name]));
const isStageParent = new Set(doc.languages.filter((l) => l.relation === 'stage').map((l) => l.parentId));
const living = (l) => l.died == null && !l.diverged && !isStageParent.has(l.id) && !l.generated;

/** The atlas names one official language unlike its box on the chart (the sheets' country spellings: places.js STATE_ALIAS). */
const LANG_ALIAS = { uularini: 'Uularin' };
const byName = new Map(doc.languages.map((l) => [l.name.toLowerCase(), l]));
const areasOf = new Map();
for (const l of doc.languages) for (const a of l.areas || []) { if (!areasOf.has(a.state)) areasOf.set(a.state, []); areasOf.get(a.state).push({ id: l.id, role: a.role }); }
const isUnder = (id, anc) => { for (let c = byId.get(id); c; c = byId.get(c.parentId)) if (c.id === anc) return true; return false; };
const langOf = (name) => byName.get(String(name).toLowerCase()) || byName.get(String(LANG_ALIAS[String(name).toLowerCase()] || '').toLowerCase()) || null;

/**
 * Each family's languages are kept in data/cache/builds/gazetteer/ with the
 * family's fingerprint (scripts/fingerprint.js), so after a reroll only that
 * family, and the families that borrow from it, are derived again; the
 * names are then read and ranked against every language from the cache, in
 * seconds. --all derives every family afresh.
 */
const FINGERPRINTS = familyFingerprints(doc, configs);
const CACHE = path.join(root, 'data/cache/builds/gazetteer');
fs.mkdirSync(CACHE, { recursive: true });
const ALL = process.argv.includes('--all');
const fromCache = (fam) => {
    if (ALL) return null;
    try { const c = JSON.parse(fs.readFileSync(path.join(CACHE, `${fam}.json`), 'utf8')); return c.fingerprint === FINGERPRINTS[fam] ? c : null; } catch { return null; }
};
const toLang = (x) => ({ ...x, reader: readerFrom(x.json), model: modelFromJson(x.model), sounds: modelFromJson(x.sounds), wordFor: (g) => (x.words[g] ? parseWord(x.words[g]) : null) });
let derivedFamilies = 0;

// every living language with an engine: its reader, its trigrams, its words for the English parts of names
const langs = new Map();
for (const fam of Object.keys(configs).filter((k) => !k.startsWith('_'))) {
    const tree = doc.languages.filter((l) => rootOf(l) === fam);
    if (!tree.length) continue;
    const cached = fromCache(fam);
    if (cached) {
        for (const x of cached.languages) langs.set(x.id, toLang(x));
        continue;
    }
    derivedFamilies += 1;
    const forCache = [];
    const project = createProject({
        tree, names: tree.map((l) => l.name),
        config: { ...configs[fam], rootId: fam, presentYear: doc.config.presentYear },
        borrowings: doc.borrowings || [], ...familyInputs(fam),
    });
    for (const l of tree.filter(living)) {
        let st;
        try { st = project.stateOf(l.id); } catch { continue; }
        if (!st) continue;
        const live = st.entries.filter((e) => !e.retired && !e.paradigm);
        // only plain copies are kept: an entry holds its derivation, and keeping one keeps the whole family's
        const words = {};
        for (const g of NAME_GLOSSES) {
            const e = live.find((x) => x.gloss === g && x.core) || live.find((x) => x.gloss === g);
            if (e) words[g] = e.form.map((ph) => ph.ipa).join('');
        }
        const json = JSON.parse(JSON.stringify(readerJson(st)));
        const x = { id: l.id, name: l.name, family: familyName.get(fam) ?? fam, json, words,
            model: modelToJson(trigramModel(live.map((e) => spellEntry(st, e)))), sounds: modelToJson(soundModel(live.map((e) => e.form || []))) };
        forCache.push(x);
        langs.set(l.id, toLang(x));
    }
    fs.writeFileSync(path.join(CACHE, `${fam}.json`), JSON.stringify({ fingerprint: FINGERPRINTS[fam], languages: forCache }));
    process.stdout.write(`${(familyName.get(fam) ?? fam).padEnd(18)} ${String(tree.filter(living).length).padStart(3)} living\n`);
}
console.log(`${derivedFamilies} famil${derivedFamilies === 1 ? 'y' : 'ies'} derived, the rest from the cache.`);

/**
 * Lastnu, the language everyone uses, official in a score of countries: read
 * as it was built (data/lastnu.json, scripts/build-lastnu.js), no derivation.
 */
{
    const L = (() => { try { return JSON.parse(fs.readFileSync(path.join(root, 'data/lastnu.json'), 'utf8')).language; } catch { return null; } })();
    if (L && byId.has('lastnu')) {
        const inventory = { consonants: L.consonants.flatMap((x) => parseWord(x)), vowels: L.vowels.flatMap((x) => parseWord(x)) };
        const romanisation = buildRomanisation(inventory);
        const st = { inventory, phonotactics: L.phonotactics, syntax: L.syntax, romanisation, phonemicRomanisation: romanisation, spellings: null };
        const live = L.entries.map((e) => ({ ...e, form: parseWord(e.ipa) }));
        const words = {};
        for (const g of NAME_GLOSSES) { const e = live.find((x) => x.gloss === g && x.core) || live.find((x) => x.gloss === g); if (e) words[g] = e.ipa; }
        const json = JSON.parse(JSON.stringify(readerJson(st)));
        langs.set('lastnu', toLang({ id: 'lastnu', name: 'Lastnu', family: 'Lastnu', json, words,
            model: modelToJson(trigramModel(live.map((e) => romanisation.spell(e.form)))), sounds: modelToJson(soundModel(live.map((e) => e.form))) }));
        console.log('Lastnu read from data/lastnu.json.');
    }
}

const pos = new Map(positioned.map((c) => [`${c.nation}|${c.name}`, c]));
const states = {};
const usedLangs = new Set();
const agree = new Map();   // family -> [names whose best language is of the country's family, names]
for (const [state, sheet] of Object.entries(sheets).sort(([a], [b]) => a.localeCompare(b))) {
    const at = atlas[state] || atlas[STATE_ALIAS[state]];
    // the chart's own official languages first (as the Language map shows them), the atlas's after, then a colonial one
    const chart = (role) => (areasOf.get(state) || areasOf.get(STATE_ALIAS[state]) || []).filter((a) => a.role === role).map((a) => a.id);
    // an atlas language that is now a family of its own speech (Dahen: its dialects and its standard) is read in its standard
    const living = (id) => (langs.has(id) ? id : [...langs.keys()].find((x) => byId.get(x)?.name === `Standard ${byId.get(id)?.name}` && isUnder(x, id)) ?? id);
    const official = [...new Set([...chart('official'), ...(at?.off || []).map(([n]) => langOf(n)?.id)].filter(Boolean).map(living).filter((id) => langs.has(id)))];
    if (!official.length) official.push(...new Set(chart('colonial').filter((id) => langs.has(id))));
    const cities = [];
    for (const name of sheet.cities) {
        const ranked = [...langs.values()].map((L) => [L.id, bitsPerLetter(L.model, name)]).filter(([, b]) => b != null).sort((a, b) => a[1] - b[1]);
        const best = ranked.slice(0, 3).map(([id, b]) => [id, +b.toFixed(2)]);
        // a country with no official language the engine has reads its names in the language they look most like
        const readIn = official.length ? official : best.slice(0, 1).map(([id]) => id);
        const readings = {};
        for (const id of readIn) {
            const L = langs.get(id);
            const r = readName(name, L.reader, L.wordFor);
            const t = typicality(L.sounds, r.parts);
            readings[id] = {
                ipa: r.ipa,
                ...(r.foreign.length ? { foreign: r.foreign } : {}),
                ...(syllableBreaks(r.parts, L.reader, syllabify) ? { breaks: syllableBreaks(r.parts, L.reader, syllabify) } : {}),
                // the meaning of each word put into the language's own (New, Port), lined up with the words of `ipa`
                ...(r.parts.some((p) => p.translated) ? { glosses: r.parts.map((p) => p.translated ?? null) } : {}),
                bits: +(ranked.find(([x]) => x === id)?.[1] ?? 0).toFixed(2),
                rank: ranked.findIndex(([x]) => x === id) + 1,
                // as a word of the language, however spelled: the share of its own words less like its words than this
                typical: t ? +t.share.toFixed(2) : null,
            };
            usedLangs.add(id);
        }
        const p = pos.get(`${state}|${name}`) || pos.get(`${STATE_ALIAS[state]}|${name}`);
        cities.push({ name, ...(p ? { pop: p.pop, ...(p.capital ? { capital: true } : {}) } : {}), read: readings, best });
        if (official.length) {
            const fam = langs.get(official[0]).family;
            const a = agree.get(fam) || [0, 0];
            a[0] += langs.get(best[0][0]).family === fam ? 1 : 0;
            a[1] += 1;
            agree.set(fam, a);
        }
    }
    states[state] = { continent: sheet.continent, official, ...(official.length ? {} : { guessed: true }), cities };
}

// the languages the window needs: every one a name is read in, and every one a name looks like
for (const s of Object.values(states)) for (const c of s.cities) for (const [id] of c.best) usedLangs.add(id);
const languages = {};
for (const id of [...usedLangs].sort()) {
    const L = langs.get(id);
    languages[id] = { name: L.name, family: L.family, reader: L.json };
}

const families = Object.fromEntries([...agree].sort(([a], [b]) => a.localeCompare(b)).map(([f, [n, of]]) => [f, { names: of, alike: +(n / of).toFixed(3) }]));
const out = {
    _readme: 'Built by scripts/build-gazetteer.js (npm run gazetteer) for the Views window\'s Place names: every canon city read in its country\'s official languages (how it is said, the letters the language never writes, syllables its rules forbid, bits per letter under its letter trigrams) and the three living languages it looks most like. Rerun after editing the chart or the canon cities. Changes no word.',
    docHash: crypto.createHash('sha1').update(raw.replace(/\r/g, '')).digest('hex').slice(0, 12),
    // how many living languages each name was set against
    candidates: langs.size,
    languages, states, families,
    // every living language's letter pairs, so a name typed in the window can be set against them all
    pairs: Object.fromEntries([...langs.values()].map((L) => [L.id, { name: L.name, family: L.family, ...pairsJson(L.model) }])),
};
fs.writeFileSync(path.join(root, 'data/gazetteer.json'), `${JSON.stringify(out)}\n`);

const all = Object.values(states).flatMap((s) => s.cities);
const readOwn = all.flatMap((c) => Object.values(c.read));
console.log(`\n${all.length} names in ${Object.keys(states).length} countries, ${Object.keys(languages).length} languages, ${((Date.now() - started) / 1000).toFixed(0)} s`);
console.log(`read with no foreign letter: ${(100 * readOwn.filter((r) => !r.foreign).length / readOwn.length).toFixed(0)}%; within the language's syllable rules: ${(100 * readOwn.filter((r) => !r.breaks).length / readOwn.length).toFixed(0)}%`);
const pct = (f) => `${(100 * readOwn.filter(f).length / readOwn.length).toFixed(0)}%`;
console.log(`as words of their language, once read: ordinary ${pct((r) => r.typical >= 0.25)}, unusual ${pct((r) => r.typical != null && r.typical < 0.25 && r.typical >= 0.05)}, stranger than nearly all its words ${pct((r) => r.typical != null && r.typical < 0.05)}`);
console.log('names that look most like a language of their country\'s family:');
for (const [f, v] of Object.entries(families)) console.log(`  ${f.padEnd(18)} ${String(Math.round(v.alike * 100)).padStart(3)}% of ${v.names}`);
console.log('Wrote data/gazetteer.json');
