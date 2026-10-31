/**
 * Each country's currency and capital, from DJ's wiki: the infoboxes of the
 * country pages in the miraheze-local checkout beside this repository
 * (pages/Main/<Country>.wiki, `| currency = [[Name]] (_) (CODE)`).
 *
 *   node scripts/build-canon-currencies.js [path/to/miraheze-local]
 *
 * Writes data/canon/currencies.json, read by the Views window's Artefacts
 * (a country's banknotes and coins carry its own currency's name). Canon
 * only: a country whose page names none has none here.
 */

import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const wiki = process.argv[2] || [path.join(root, '..', 'miraheze-local'), path.join(os.homedir(), 'miraheze-local'), path.join(os.homedir(), 'Documents', 'miraheze-local')].find((p) => fs.existsSync(path.join(p, 'pages', 'Main')));
if (!wiki) { console.error('No miraheze-local checkout found: give its path.'); process.exit(2); }
const sheets = JSON.parse(fs.readFileSync(path.join(root, 'data/canon/cities-by-state.json'), 'utf8')).states;

const field = (text, name) => {
    const m = new RegExp(`^\\s*\\|\\s*${name}\\s*=\\s*(.*)$`, 'im').exec(text);
    return m ? m[1].trim() : null;
};
const unlink = (s) => (s || '').replace(/<ref[^>]*\/>/gi, '').replace(/<ref[^>]*>[\s\S]*?(<\/ref>|$)/gi, '').replace(/\[\[([^\]|]+)\|([^\]]+)\]\]/g, '$2').replace(/\[\[([^\]]+)\]\]/g, '$1').replace(/<[^>]+>/g, '').replace(/\{\{[^}]*\}\}/g, '').trim();
const out = {};
for (const country of Object.keys(sheets).sort()) {
    const file = path.join(wiki, 'pages', 'Main', `${country.replace(/ /g, '_')}.wiki`);
    if (!fs.existsSync(file)) continue;
    const text = fs.readFileSync(file, 'utf8');
    const cur = field(text, 'currency');
    const m = cur && /\[\[([^\]|]+)(?:\|[^\]]*)?\]\][^()]*(?:\(([^)]*)\))?\s*(?:\(([A-Z]{2,4})\))?/.exec(cur);
    const entry = {};
    if (m) { entry.currency = m[1].trim(); const sym = (m[2] || '').trim(); if (sym && sym !== '_' && !sym.includes('{{')) entry.symbol = sym; if (m[3]) entry.code = m[3]; }
    const cap = unlink(field(text, 'capital'));
    if (cap) entry.capital = cap.split(/[,;(]/)[0].trim();
    const long = unlink(field(text, 'conventional_long_name'));
    if (long) entry.longName = long;
    if (Object.keys(entry).length) out[country] = entry;
}
fs.writeFileSync(path.join(root, 'data/canon/currencies.json'), `${JSON.stringify({
    _source: 'DJ\'s wiki (miraheze-local pages/Main/<Country>.wiki): each country\'s infobox currency (name, symbol, code), capital and long name. Written by scripts/build-canon-currencies.js; canon only.',
    countries: out,
}, null, 1)}\n`);
console.log(`Wrote data/canon/currencies.json: ${Object.keys(out).length} countries, ${Object.values(out).filter((x) => x.currency).length} with a currency.`);
for (const c of ['Lycroa', 'Ukhdari', 'Raledria', 'Acetoa', 'Dahe']) console.log(`  ${c}: ${JSON.stringify(out[c])}`);
