/**
 * What language each city on DJ's City Population map speaks, read off his language map (4 Nov 2026, DJ: "look at the
 * linguistic map in the andah language map, then map out all the cities names, use that to work out its names").
 *
 * The map is the 1765 commoners' keyframe (data/language-maps/AFA/commoners/1765 AFA - commoners.png: what ordinary
 * people speak, each language painted in its key colour, data/language-maps/key.json). A city takes the language painted
 * most around it (a 7x7 patch; a port on the sea's edge looks further inland, up to 12 pixels), and DJ's word where he has
 * given it (OVERRIDE). Writes tools/renamer/source/city-langs.json {key: langId}.
 *
 *   node scripts/city-languages.mjs
 */
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { readPng } from './png-read.mjs';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const DATA = path.join(root, 'tools/renamer/data');
const map = readPng(path.join(root, 'data/language-maps/AFA/commoners/1765 AFA - commoners.png'));
const key = JSON.parse(fs.readFileSync(path.join(root, 'data/language-maps/key.json'), 'utf8')).languages;
const gaz = JSON.parse(fs.readFileSync(path.join(root, 'data/gazetteer.json'), 'utf8'));
const hex = (h) => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16));
const KEY = Object.entries(key).map(([id, h]) => [id, hex(h)]);
// DJ's word, 4 Nov 2026: "Eteretes speaks Trian / Chaenia speaks Trian and Seytinemasi"
const OVERRIDE = { Eteretes: ['trian'], Chaenia: ['trian', 'seytinemasi'] };
const sx = map.width / 10000, sy = map.height / 5000;

function langAt(x, y, reach) {
  const votes = new Map();
  for (let dy = -reach; dy <= reach; dy++) for (let dx = -reach; dx <= reach; dx++) {
    const [r, g, b] = map.rgb(x * sx + dx, y * sy + dy);
    let best = null, bd = 1e9;
    for (const [id, [R, G, B]] of KEY) { const d = (r - R) ** 2 + (g - G) ** 2 + (b - B) ** 2; if (d < bd) { bd = d; best = id; } }
    if (bd > 30 * 30) continue;            // sea, empty land, a border: no language
    votes.set(best, (votes.get(best) || 0) + 1 / (1 + Math.abs(dx) + Math.abs(dy)));
  }
  return [...votes.entries()].sort((a, b) => b[1] - a[1])[0]?.[0] || null;
}

const out = {};
const report = {};
for (const file of fs.readdirSync(DATA).filter((f) => f.endsWith('.json') && !['index.json', 'map.json'].includes(f))) {
  const rd = JSON.parse(fs.readFileSync(path.join(DATA, file), 'utf8'));
  const c = rd.c, counts = new Map();
  for (const row of rd.cities) {
    const [k, , , lon, lat] = row;
    if (lon == null) continue;
    const x = (lon + 180) / 360 * 10000, y = (90 - lat) / 180 * 5000;
    let id = null;
    for (const reach of [3, 6, 12]) { id = langAt(x, y, reach); if (id) break; }
    const allowed = OVERRIDE[c];
    if (allowed && !allowed.includes(id)) {
      // a language DJ named for the country: the one of his painted nearest here, else his first
      let best = allowed[0];
      for (const reach of [6, 12, 24, 48]) { const near = langAtAmong(x, y, reach, allowed); if (near) { best = near; break; } }
      id = best;
    }
    if (id) { out[k] = id; counts.set(id, (counts.get(id) || 0) + 1); }
  }
  // a language under just one city of a country, and not one DJ named for it, is a speck of a border: the country's own
  const main = [...counts.entries()].sort((a, b) => b[1] - a[1])[0]?.[0];
  for (const row of rd.cities) {
    const id = out[row[0]];
    if (id && id !== main && counts.get(id) === 1 && !(OVERRIDE[c] || []).includes(id)) { out[row[0]] = main; counts.delete(id); counts.set(main, counts.get(main) + 1); }
  }
  report[c] = [...counts.entries()].sort((a, b) => b[1] - a[1]);
}
function langAtAmong(x, y, reach, ids) {
  const want = KEY.filter(([id]) => ids.includes(id));
  const votes = new Map();
  for (let dy = -reach; dy <= reach; dy += 2) for (let dx = -reach; dx <= reach; dx += 2) {
    const [r, g, b] = map.rgb(x * sx + dx, y * sy + dy);
    for (const [id, [R, G, B]] of want) if ((r - R) ** 2 + (g - G) ** 2 + (b - B) ** 2 < 30 * 30) votes.set(id, (votes.get(id) || 0) + 1);
  }
  return [...votes.entries()].sort((a, b) => b[1] - a[1])[0]?.[0] || null;
}
fs.writeFileSync(path.join(root, 'tools/renamer/source/city-langs.json'), JSON.stringify(out));
fs.writeFileSync(path.join(root, 'tools/renamer/source/city-langs-by-country.json'), JSON.stringify(report, null, 1));
const n = Object.keys(out).length, langs = new Set(Object.values(out));
const multi = Object.entries(report).filter(([, v]) => v.length > 1);
console.log(`${n} cities placed in ${langs.size} languages; ${multi.length} countries speak more than one in their cities`);
console.log(Object.entries(gaz.states).length ? '' : '');
