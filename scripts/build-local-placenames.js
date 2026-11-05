/**
 * Place-name pools for the languages a country's cities speak, beyond the one its names were first made in (4 Nov 2026,
 * DJ: "look at the linguistic map ... map out all the cities names, use that to work out its names"). Each city's
 * language comes from DJ's 1765 language map (scripts/city-languages.mjs -> tools/renamer/source/city-langs-by-country.json);
 * for every country and language there with no pool yet, this makes one the way scripts/build-placenames.js makes a
 * country's (the language's own naming habit, founders with its own names, rivers first), about four names for each of
 * its cities there, none repeating a canon town or a name already made. A colony's settler copies stay in its first pool.
 *
 * Writes data/placenames/local/<Country>__<langId>.json ({country, language, names}).
 *
 *   node scripts/build-local-placenames.js
 */
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { projectInWorld, stateInWorld } from './world.js';
import { makePlaceNames } from '../js/engine/lexicon/placenames.js';
import { namingCustoms, makePeople } from '../js/engine/lexicon/people.js';
import { derive } from '../js/engine/rng.js';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const read = (p) => JSON.parse(fs.readFileSync(path.join(root, p), 'utf8'));
const gaz = read('data/gazetteer.json');
const REAL = read('data/real-toponymy.json');
const configs = read('data/lang-config.json');
const doc = read('data/languages.json');
const byId = new Map(doc.languages.map((l) => [l.id, l]));
const rootOf = (id) => { let n = byId.get(id); while (n?.parentId && byId.has(n.parentId)) n = byId.get(n.parentId); return n; };
const byCountry = read('tools/renamer/source/city-langs-by-country.json');
// the map's name for a language whose speech is now its standard (Dahen: Standard Dahen, as the gazetteer reads it)
const LIVING = { dahen: 'standard-dahen' };
export const living = (id) => LIVING[id] || id;

const outDir = path.join(root, 'data/placenames/local');
fs.mkdirSync(outDir, { recursive: true });
// every canon town's name, and every name made already, is taken
const taken = new Map();
for (const s of Object.values(gaz.states)) for (const c of s.cities || []) taken.set(String(c.name).toLowerCase(), 'canon');
const mainOf = new Map();
for (const f of fs.readdirSync(path.join(root, 'data/placenames')).filter((f) => f.endsWith('.json'))) {
  const d = read(`data/placenames/${f}`);
  mainOf.set(d.country, d.language);
  for (const r of d.names) if (!taken.has(r.name.toLowerCase())) taken.set(r.name.toLowerCase(), d.country);
}
for (const f of fs.readdirSync(outDir).filter((f) => f.endsWith('.json'))) for (const r of read(`data/placenames/local/${f}`).names) taken.set(r.name.toLowerCase(), 'local');

const jobs = [];
for (const [country, langs] of Object.entries(byCountry)) {
  for (const [lid, n] of langs) {
    const lang = living(lid);
    if (lang === mainOf.get(country) || !byId.has(lang)) continue;
    const file = path.join(outDir, `${country}__${lang}.json`);
    if (fs.existsSync(file)) continue;
    jobs.push({ country, lang, n, file });
  }
}
console.log(`${jobs.length} pools to make`);
const started = Date.now();
const projects = new Map();
for (const { country, lang, n, file } of jobs.sort((a, b) => a.lang.localeCompare(b.lang))) {
  const t = Date.now();
  let project = projects.get(lang), now;
  try {
    if (!project) { project = projectInWorld(lang); projects.set(lang, project); }
    now = stateInWorld(lang, 1765);
  } catch (e) { console.log(`${country} / ${lang}: could not be derived (${e.message})`); continue; }
  if (!project || !now) { console.log(`${country} / ${lang}: could not be derived`); continue; }
  const fam = rootOf(lang);
  const seed = configs[fam?.id]?.seed ?? configs[fam?.uid]?.seed ?? fam?.id ?? lang;
  const customs = namingCustoms(seed, lang, now);
  const foundersAt = (state) => makePeople(state, customs, { count: 300, seed: `founders:${country}:${lang}:${state.langId}` })
    .map((p) => ({ form: p.given?.form, spelling: p.given?.spelling, family: p.family ? { spelling: p.family.spelling, ipa: p.family.ipa } : null }))
    .filter((p) => p.form?.length);
  const count = Math.max(80, Math.min(1000, n * 4));
  let made;
  try {
    made = makePlaceNames(project, lang, derive('placenames', country, lang), { count, real: REAL, taken, country, foundersAt, transfers: null, namedLike: null });
  } catch (e) { console.log(`${country} / ${lang}: ${e.message}`); continue; }
  const rows = made.names.map((r) => ({ country, language: now.node?.name ?? lang, ...r }));
  fs.writeFileSync(file, JSON.stringify({ country, language: lang, made: new Date().toISOString(), namedLike: made.habit?.traditions, rivers: made.rivers, names: rows }, null, 1));
  console.log(`${country.padEnd(20)} ${(now.node?.name ?? lang).padEnd(22)} ${String(n).padStart(4)} cities ${String(rows.length).padStart(5)} names ${((Date.now() - t) / 1000).toFixed(1)} s  e.g. ${rows.slice(0, 4).map((r) => r.english || r.name).join(', ')}`);
}
console.log(`Done in ${((Date.now() - started) / 1000).toFixed(0)} s`);
