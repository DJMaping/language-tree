/**
 * Place names in bulk for DJ's countries (4 Nov 2026, DJ: "huge amounts of
 * city names"): for each country, as many town names as asked, in the
 * language its people speak (its official language, as the place-names view
 * reads its canon cities: data/gazetteer.json), biggest place first, each
 * with what it meant and when it was coined (js/engine/lexicon/placenames.js).
 *
 *   node scripts/build-placenames.js Dahe Lycroa ... [--count 1000]   these countries
 *   node scripts/build-placenames.js --all [--count 1000]              every country with a language
 *
 * A colony of Atirha or New Ayre (data/settlers.json) also copies its
 * homelands' town names as Earth's settler countries do (Boston, Perth,
 * Córdoba), and is named first like the United States or Latin America.
 * Every name also has an English form, in the letters A to Z only.
 *
 * Writes data/placenames/<Country>.json and .csv. Proposals only: nothing here
 * touches the wiki or the canon city lists. No made name repeats a canon city's
 * name; a made one repeats only as Earth's do (Newton, Neustadt), within its
 * country or across a border where the language is shared, at the rate of the
 * Earth traditions the country is named like (data/real-toponymy.json).
 */

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { projectInWorld, stateInWorld } from './world.js';
import { makePlaceNames } from '../js/engine/lexicon/placenames.js';
import { namingCustoms, makePeople } from '../js/engine/lexicon/people.js';
import { derive } from '../js/engine/rng.js';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const args = process.argv.slice(2);
const countAt = args.indexOf('--count');
const count = countAt >= 0 ? Math.max(10, +args[countAt + 1] || 1000) : 1000;
const gaz = JSON.parse(fs.readFileSync(path.join(root, 'data/gazetteer.json'), 'utf8'));
// how Earth names its towns (scripts/real-toponymy.py, from GeoNames)
const REAL = JSON.parse(fs.readFileSync(path.join(root, 'data/real-toponymy.json'), 'utf8'));
const configs = JSON.parse(fs.readFileSync(path.join(root, 'data/lang-config.json'), 'utf8'));
const doc = JSON.parse(fs.readFileSync(path.join(root, 'data/languages.json'), 'utf8'));
const byId = new Map(doc.languages.map((l) => [l.id, l]));
const rootOf = (id) => { let n = byId.get(id); while (n?.parentId && byId.has(n.parentId)) n = byId.get(n.parentId); return n; };

// who settled each colony of Atirha and New Ayre (data/settlers.json, from the wiki): a colony copies its homelands' town names
const SETTLERS = JSON.parse(fs.readFileSync(path.join(root, 'data/settlers.json'), 'utf8'));
const asked = args.includes('--all') ? Object.keys(gaz.states) : args.filter((a, i) => !a.startsWith('--') && args[i - 1] !== '--count');
// (the homelands first, so a colony can copy their made names too)
const wanted = [...asked.filter((c) => !SETTLERS.colonies[c]), ...asked.filter((c) => SETTLERS.colonies[c])];
const unknown = wanted.filter((c) => !gaz.states[c]);
if (unknown.length) console.log(`No such country in the gazetteer: ${unknown.join(', ')}`);

// every canon city's name is taken, everywhere, before anything is made
const taken = new Map();
for (const s of Object.values(gaz.states)) for (const c of s.cities || []) taken.set(String(c.name).toLowerCase(), 'canon');

const outDir = path.join(root, 'data/placenames');
fs.mkdirSync(outDir, { recursive: true });
const csvCell = (v) => { const s = String(v ?? ''); return /[",\n]/.test(s) ? `"${s.replace(/"/g, '""')}"` : s; };
const started = Date.now();
const madeIn = new Map();
const madeNamesOf = (nation) => {
    if (!madeIn.has(nation)) {
        try { madeIn.set(nation, JSON.parse(fs.readFileSync(path.join(outDir, `${nation}.json`), 'utf8')).names); } catch { madeIn.set(nation, []); }
    }
    return madeIn.get(nation);
};
// a colony's homelands: their canon towns (with their names' sounds in the homeland's language) and their made ones
const transfersFor = (country) => {
    const col = SETTLERS.colonies[country];
    if (!col) return null;
    const rates = REAL.transfers?.[col.rates];
    if (!rates) return null;
    const sources = Object.entries(col.origins).filter(([nation]) => gaz.states[nation]).map(([nation, weight]) => {
        const home = gaz.states[nation];
        const hl = (home.official || []).find((id) => byId.has(id) && id !== 'lastnu');
        return { nation, weight,
            // (a canon name's bracket, "Fabiqu (Ov)", tells two towns apart at home; a colony copies the name)
            canon: (home.cities || []).map((c) => ({ name: String(c.name).replace(/\s*\(.*\)\s*$/, ''), ipa: (hl && c.read?.[hl]?.ipa) || '' })),
            made: madeNamesOf(nation).filter((r) => !['again', 'saint', 'person', 'transfer'].includes(r.shape) && !r.sameAs && !r.alsoIn && !r.name.includes('('))
                .map((r) => ({ name: r.name, english: r.english, ipa: r.ipa, rank: r.rank, meaning: r.meaning })) };
    });
    return { ...rates, sources, ownCanon: new Set((gaz.states[country].cities || []).map((c) => String(c.name).toLowerCase())) };
};
for (const country of wanted.filter((c) => gaz.states[c])) {
    const st = gaz.states[country];
    // its official language; where that is Lastnu (made, with no past to coin in) or none of the chart's, the language its
    // own canon towns' names look most like (the gazetteer's reading): whoever named its towns before
    let lang = (st.official || []).find((id) => byId.has(id) && id !== 'lastnu');
    let because = '';
    if (!lang) {
        const votes = new Map();
        for (const c of st.cities || []) (c.best || []).slice(0, 3).forEach(([id], k) => { if (id !== 'lastnu' && byId.has(id)) votes.set(id, (votes.get(id) || 0) + (3 - k)); });
        lang = [...votes.entries()].sort((a, b) => b[1] - a[1])[0]?.[0];
        because = lang ? ' (its towns\' names look most like it)' : '';
    }
    if (!lang) { console.log(`${country}: no language to name it in`); continue; }
    const project = projectInWorld(lang);
    const now = stateInWorld(lang, 1765);
    if (!project || !now) { console.log(`${country}: ${lang} could not be derived`); continue; }
    const t = Date.now();
    // founders with names in the language's own customs (lexicon/people.js)
    const fam = rootOf(lang);
    const seed = configs[fam?.id]?.seed ?? configs[fam?.uid]?.seed ?? fam?.id ?? lang;
    const customs = namingCustoms(seed, lang, now);
    // (each stage its own founders: a town named in Old Lycroan was founded by someone with an Old Lycroan name)
    const foundersAt = (state) => makePeople(state, customs, { count: 500, seed: `founders:${country}:${state.langId}` })
        .map((p) => ({ form: p.given?.form, spelling: p.given?.spelling, family: p.family ? { spelling: p.family.spelling, ipa: p.family.ipa } : null }))
        .filter((p) => p.form?.length);
    const made = makePlaceNames(project, lang, derive('placenames', country, lang), { count, real: REAL, taken, country, foundersAt,
        transfers: transfersFor(country), namedLike: SETTLERS.colonies[country]?.namedLike || null });
    madeIn.set(country, made.names);
    const rows = made.names.map((n) => ({ country, language: now.node?.name ?? lang, ...n }));
    fs.writeFileSync(path.join(outDir, `${country}.json`), JSON.stringify({ country, language: lang, made: new Date().toISOString(),
        namedLike: made.habit?.traditions, settledFrom: SETTLERS.colonies[country]?.origins || null, rivers: made.rivers, names: rows }, null, 1));
    const cols = ['rank', 'name', 'english', 'ipa', 'meaning', 'shape', 'head', 'mod', 'like', 'coinedIn', 'coinedSpelling', 'worn', 'readable', 'founder', 'river', 'sameAs', 'alsoIn'];
    fs.writeFileSync(path.join(outDir, `${country}.csv`), `${cols.join(',')}\n${rows.map((r) => cols.map((c) => csvCell(r[c])).join(',')).join('\n')}\n`);
    const like = (made.habit?.traditions || []).map((x) => x.name).join(' + ');
    const copied = rows.filter((r) => r.shape === 'transfer').length;
    console.log(`${country.padEnd(22)} ${String(rows.length).padStart(5)} names in ${((now.node?.name ?? lang) + because).padEnd(18)} like ${like.padEnd(24)}${copied ? ` ${copied} copied` : ''} ${((Date.now() - t) / 1000).toFixed(1)} s   e.g. ${rows.slice(0, 4).map((r) => r.name).join(', ')}`);
}
console.log(`Done in ${((Date.now() - started) / 1000).toFixed(0)} s; ${taken.size} names taken in all.`);
