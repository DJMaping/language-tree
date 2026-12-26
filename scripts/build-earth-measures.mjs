/**
 * Earth's side of the maps that andah-engine measures feeds (Typology maps: number bases, colour words, kinship):
 * one dot per language or society, in the same classes as Andah's. Writes data/canon/earth-measures.json.
 *
 *   node scripts/build-earth-measures.mjs <folder of WALS's CLDF csv files> <folder of the Ethnographic Atlas's>
 *
 * Sources: WALS Online 131A (Comrie) and 133A (Kay & Maffi), github.com/cldf-datasets/wals; Murdock's Ethnographic
 * Atlas EA027 in D-PLACE, github.com/D-PLACE/dplace-dataset-ea. Neither is kept in this repository.
 */
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const [walsDir, eaDir] = process.argv.slice(2);
if (!walsDir || !eaDir) { console.error('usage: node scripts/build-earth-measures.mjs <wals cldf folder> <ethnographic atlas cldf folder>'); process.exit(2); }

/** A CSV file's rows as objects (quoted fields may hold commas, quotes and line breaks). */
function csv(file) {
    const text = fs.readFileSync(file, 'utf8');
    const rows = [[]];
    let cell = '', quoted = false;
    for (let i = 0; i < text.length; i++) {
        const c = text[i];
        if (quoted) { if (c !== '"') cell += c; else if (text[i + 1] === '"') { cell += '"'; i++; } else quoted = false; continue; }
        if (c === '"') quoted = true;
        else if (c === ',') { rows.at(-1).push(cell); cell = ''; }
        else if (c === '\n') { rows.at(-1).push(cell.replace(/\r$/, '')); cell = ''; rows.push([]); }
        else cell += c;
    }
    if (cell || rows.at(-1).length) rows.at(-1).push(cell);
    const [head, ...body] = rows.filter((r) => r.length > 1);
    return body.map((r) => Object.fromEntries(head.map((h, i) => [h, r[i] ?? ''])));
}

const BASE = { Decimal: 'decimal', 'Hybrid vigesimal-decimal': 'hybrid vigesimal-decimal', 'Pure vigesimal': 'pure vigesimal', 'Other base': 'other base', 'Extended body-part system': 'body parts', Restricted: 'restricted' };
const COLOURS = { '3-4': '3-4', '4.5-5.5': '5', '6-6.5': '6', '7-7.5': '7', '8-8.5': '8', '9-10': '9-10', 11: '11' };
const KIN = { Hawaiian: 'Hawaiian', Iroquois: 'Iroquois', Eskimo: 'Eskimo', Descriptive: 'Sudanese', Sudanese: 'Sudanese', Omaha: 'Omaha', Crow: 'Crow' };

function dots(dir, valuesFile, placesFile, parameter, paramCol, langCol, classes) {
    const codes = new Map(csv(path.join(dir, 'codes.csv')).map((r) => [r.ID, r.Name]));
    const at = new Map(csv(path.join(dir, placesFile)).map((r) => [r.ID, r]));
    const out = [];
    for (const v of csv(path.join(dir, valuesFile))) {
        if (v[paramCol] !== parameter) continue;
        const cls = classes[codes.get(v.Code_ID) ?? v.Value];
        const l = at.get(v[langCol]);
        if (!cls || !l || l.Latitude === '') continue;
        out.push([l.Name, +(+l.Latitude).toFixed(2), +(+l.Longitude).toFixed(2), cls]);
    }
    return out;
}

const features = {
    base: dots(walsDir, 'values.csv', 'languages.csv', '131A', 'Parameter_ID', 'Language_ID', BASE),
    colourTerms: dots(walsDir, 'values.csv', 'languages.csv', '133A', 'Parameter_ID', 'Language_ID', COLOURS),
    kinship: dots(eaDir, 'data.csv', 'societies.csv', 'EA027', 'Var_ID', 'Soc_ID', KIN),
};
for (const [k, v] of Object.entries(features)) { if (!v.length) throw new Error(`no Earth values for ${k}: are these the right folders?`); console.log(`${k}: ${v.length}`); }
const file = path.join(path.dirname(fileURLToPath(import.meta.url)), '..', 'data/canon/earth-measures.json');
fs.writeFileSync(file, `{"_source": "WALS Online 131A (Comrie) and 133A (Kay & Maffi), CC BY 4.0; Ethnographic Atlas EA027 (Murdock et al. 1999) through D-PLACE, CC BY-NC 4.0 (not for commercial use). Built by scripts/build-earth-measures.mjs.",\n${Object.entries(features).map(([k, v]) => `"${k}": [\n${v.map((r) => JSON.stringify(r)).join(',\n')}\n]`).join(',\n')}}\n`);
