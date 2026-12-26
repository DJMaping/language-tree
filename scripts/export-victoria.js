/**
 * People's names and town names for each Ayuma culture of DJ's Victoria 3 mod,
 * made from the chart language the culture speaks at the mod's start.
 *
 *   npm run victoria                          writes data/victoria/out/
 *   npm run victoria -- --only lycroan,delare  prints those, writes nothing
 *   npm run victoria -- --mod "<mod folder>"  also writes culture_names.merged.csv
 *
 * data/victoria/ayuma-cultures.json says which language each culture speaks.
 * The mod itself is only ever read: its name pipeline reads
 * tools/data/culture_names.csv, so the export is in that file's columns, and
 * --mod merges into a copy of it. A row the mod marks "canon" (the 1704 World
 * Cup squads) is DJ's lore and is never replaced; neither is a culture outside
 * this list. Nothing here changes a word of any language.
 */

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { projectInWorld, stateInWorld, worldOf } from './world.js';
import { buildModel } from '../js/model.js';
import { namingCustoms, makePeople } from '../js/engine/lexicon/people.js';
import { customsOf } from '../js/engine/lexicon/naming.js';
import { makePlaceNames } from '../js/engine/lexicon/placenames.js';
import { derive } from '../js/engine/rng.js';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const outDir = path.join(root, 'data/victoria/out');
const read = (rel) => JSON.parse(fs.readFileSync(path.join(root, rel), 'utf8'));
const GIVEN = 40;
const FAMILY = 60;
const TOWNS = 60;

const list = read('data/victoria/ayuma-cultures.json');
const only = process.argv.includes('--only') ? new Set(process.argv[process.argv.indexOf('--only') + 1].split(',')) : null;
const modAt = process.argv.indexOf('--mod');
const mod = modAt >= 0 ? process.argv[modAt + 1] : null;

const world = worldOf();
const model = buildModel(world.doc);
const REAL = read('data/real-toponymy.json');
const seedOf = (id) => { const r = model.familyRootOf.get(id); return (world.configs[r] ?? world.configs[model.byId.get(r)?.uid])?.seed ?? r; };

// Victoria 3 treats each name as a localisation key and splits lists on spaces,
// so a key is plain ASCII and the proper spelling goes in the .yml. The an_
// prefix keeps a short name from overriding one of the game's own keys.
const keyOf = (name) => name.normalize('NFD').replace(/\p{M}/gu, '').replace(/ŋ/g, 'ng').replace(/ɓ/g, 'b').replace(/ɗ/g, 'd')
    .replace(/[^A-Za-z0-9-]+/g, '_').replace(/^_+|_+$/g, '') || 'Name';
const loc = new Map(); // key -> spelling, one for the whole export
const keyFor = (spelling) => {
    const base = `an_${keyOf(spelling)}`;
    for (let n = 1; ; n++) {
        const key = n === 1 ? base : `${base}_${n}`;
        if (!loc.has(key)) { loc.set(key, spelling); return key; }
        if (loc.get(key) === spelling) return key;
    }
};

/** Fills `set` (spelling -> meaning) from batches of people until it holds `want`. */
function gather(state, customs, sex, want, seed, year, pick) {
    const set = new Map();
    for (let batch = 1; batch <= 8 && set.size < want; batch++) {
        for (const p of makePeople(state, customs, { count: want, sex, year, seed: `${seed}|${batch}` })) {
            const n = pick(p);
            if (n?.spelling && set.size < want && !set.has(n.spelling)) set.set(n.spelling, n.meaning);
        }
    }
    return set;
}

const results = [];
for (const [culture, { language }] of Object.entries(list.cultures)) {
    if (only && !only.has(culture)) continue;
    const node = model.byId.get(language);
    const state = node && stateInWorld(language, list.year);
    if (!state) throw new Error(`${culture}: no language "${language}" to read in ${list.year}`);
    const familySeed = seedOf(language);
    const own = customsOf(model, language, list.year, {
        seedOf, possessorFirst: (id) => stateInWorld(id, list.year)?.syntax?.genitive === 'GenN',
    });
    const customs = { ...namingCustoms(familySeed, node.uid ?? language, state), ...own };
    const men = gather(state, customs, 'men', GIVEN, `vic3|${culture}|men`, list.year, (p) => p.given);
    const women = gather(state, customs, 'women', GIVEN, `vic3|${culture}|women`, list.year, (p) => p.given);
    // A people with no second name still needs last names in the game: theirs are bynames and parents' names.
    const families = gather(state, customs, 'men', FAMILY, `vic3|${culture}|family`, list.year, (p) => p.family);
    if (families.size < FAMILY / 2) {
        for (const [s, m] of gather(state, { ...customs, second: 'parent', parent: 'father' }, 'men', FAMILY - families.size, `vic3|${culture}|parent`, list.year, (p) => p.family)) families.set(s, m);
    }
    const towns = makePlaceNames(projectInWorld(language), language, derive('victoria', culture, language), {
        count: TOWNS, real: REAL, country: culture,
        foundersAt: (st) => makePeople(st, customs, { count: 200, year: list.year, seed: `vic3|${culture}|founders|${st.langId}` })
            .map((p) => ({ form: p.given?.form, spelling: p.given?.spelling, family: p.family ? { spelling: p.family.spelling, ipa: p.family.ipa } : null }))
            .filter((p) => p.form?.length),
    }).names;
    results.push({ culture, language: node.name, men, women, families, towns });
    console.log(`${culture.padEnd(12)} ${node.name.padEnd(14)} ${men.size} men, ${women.size} women, ${families.size} family, ${towns.length} towns  e.g. ${[...men.keys()][0]} ${[...families.keys()][0] ?? ''}, ${towns[0]?.name ?? ''}`);
}

const csvCell = (v) => (/[",\n]/.test(String(v ?? '')) ? `"${String(v).replace(/"/g, '""')}"` : String(v ?? ''));
const source = (language) => `language tree: ${language} in ${list.year} AFA`;
const rowOf = (r) => ({
    culture: r.culture,
    source: source(r.language),
    first_names: [...r.men.keys()].map(keyFor).join(' '),
    last_names: [...r.families.keys()].map(keyFor).join(' '),
    female_first_names: [...r.women.keys()].map(keyFor).join(' '),
});
const COLS = ['culture', 'source', 'first_names', 'last_names', 'female_first_names'];
const writeCsv = (file, cols, rows) => fs.writeFileSync(path.join(outDir, file), `${cols.join(',')}\n${rows.map((r) => cols.map((c) => csvCell(r[c])).join(',')).join('\n')}\n`);

if (only) process.exit(0); // a partial run is for looking at: it must not replace the full files
fs.mkdirSync(outDir, { recursive: true });
const rows = results.map(rowOf);
writeCsv('culture_names.csv', COLS, rows);

// meanings, to read and to prune by
writeCsv('name_meanings.csv', ['culture', 'kind', 'name', 'meaning'], results.flatMap((r) => [
    ...[...r.men].map(([name, meaning]) => ({ culture: r.culture, kind: 'man', name, meaning })),
    ...[...r.women].map(([name, meaning]) => ({ culture: r.culture, kind: 'woman', name, meaning })),
    ...[...r.families].map(([name, meaning]) => ({ culture: r.culture, kind: 'family', name, meaning })),
]));
writeCsv('town_names.csv', ['culture', 'language', 'name', 'meaning', 'ipa'],
    results.flatMap((r) => [...new Map(r.towns.map((t) => [t.name, t])).values()].map((t) => ({ culture: r.culture, language: r.language, name: t.name, meaning: t.meaning, ipa: t.ipa }))));

const yml = [...loc].sort(([a], [b]) => a.localeCompare(b))
    .map(([k, v]) => ` ${k}: "${v.replace(/"/g, "'")}"`);
fs.writeFileSync(path.join(outDir, 'andah_names_l_english.yml'), `\uFEFFl_english:\n${yml.join('\n')}\n`);

if (mod) {
    // the mod's own list with only the placeholder rows of these cultures replaced
    const file = path.join(mod, 'tools/data/culture_names.csv');
    const parse = (text) => {
        const lines = [[]];
        let cell = '', quoted = false;
        for (let i = 0; i < text.length; i++) {
            const c = text[i];
            if (quoted) { if (c === '"' && text[i + 1] === '"') { cell += '"'; i++; } else if (c === '"') quoted = false; else cell += c; }
            else if (c === '"') quoted = true;
            else if (c === ',') { lines.at(-1).push(cell); cell = ''; }
            else if (c === '\n') { lines.at(-1).push(cell); cell = ''; lines.push([]); }
            else if (c !== '\r') cell += c;
        }
        if (cell) lines.at(-1).push(cell);
        const [head, ...body] = lines.filter((l) => l.length > 1);
        return body.map((l) => Object.fromEntries(head.map((h, i) => [h.replace(/^\uFEFF/, ''), l[i] ?? ''])));
    };
    const old = parse(fs.readFileSync(file, 'utf8'));
    const made = new Map(rows.map((r) => [r.culture, r]));
    const canon = old.filter((r) => made.has(r.culture) && r.source.startsWith('canon'));
    const merged = old.map((r) => (made.has(r.culture) && !r.source.startsWith('canon') ? made.get(r.culture) : r));
    merged.push(...rows.filter((r) => !old.some((o) => o.culture === r.culture)));
    writeCsv('culture_names.merged.csv', COLS, merged);
    console.log(`merged: ${canon.length} canon row(s) kept as they are (${canon.map((r) => r.culture).join(', ')})`);
}
console.log(`${results.length} cultures written to ${path.relative(root, outDir)}`);
