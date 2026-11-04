/**
 * Is each city's own name a realistic name for its country's language? (4 Nov 2026, DJ: "for each name that's left of
 * the original cities, can you give like a little thing that says, is this a realistic name or no?")
 *
 * A name is read in the language the City Renamer names that country in (data/placenames/<Country>.json), as
 * data/gazetteer.json reads it, and judged the way a speaker would hear it:
 *   2 realistic      the language can say it as it is, and it sounds like the language's own words
 *   1 could be       it can say it, but it sounds stranger than nearly all its own words, or it lacks one sound
 *                    of it and would say it with a near one (a borrowed or very old name)
 *   0 not realistic  a syllable the language cannot build, or two or more sounds it does not have
 * with a short reason and how the language would say it. Letters the language does not write are no fault where it has
 * the sound (a spelling, not a sound). Writes tools/renamer/source/fit.json {key: [grade, reason, ipa]}, which
 * scripts/renamer-data.py adds to each city.
 *
 *   node scripts/renamer-fit.mjs
 */
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { readerFrom, readName, syllableBreaks } from '../js/engine/text/places.js';
import { syllabify } from '../js/engine/phonology/phonotactics.js';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const gaz = JSON.parse(fs.readFileSync(path.join(root, 'data/gazetteer.json'), 'utf8'));
const DATA = path.join(root, 'tools/renamer/data');
const slug = (c) => c.replace(/[^A-Za-z0-9]+/g, '-').replace(/^-|-$/g, '');
// what each Latin letter can sound like as names are read (any one will do)
const SOUNDS = { th: ['θ', 'ð', 'tʰ', 't'], ph: ['f', 'pʰ', 'ɸ'], ch: ['tʃ', 'x', 'ʃ', 'k', 'tɕ'], kh: ['x', 'kʰ', 'χ'], gh: ['ɣ', 'ɡ', 'ʁ'],
  dj: ['dʒ', 'ɟ', 'dʑ'], zh: ['ʒ', 'ʐ', 'ʑ'], sh: ['ʃ', 'ɕ', 'ʂ'], qu: ['kw', 'k'], ng: ['ŋ'], c: ['k', 's', 'tʃ'], y: ['j', 'i', 'y'], j: ['dʒ', 'j', 'ʒ', 'ɟ'], q: ['k', 'q'], x: ['ks', 'x', 'ɕ', 'ʃ'], g: ['ɡ'],
  r: ['r', 'ɾ', 'ɹ', 'ʀ', 'ʁ', 'ɽ'], l: ['l', 'ɫ', 'ʎ', 'ɭ'], h: ['h', 'ɦ', 'x'], w: ['w', 'ʋ'], v: ['v', 'β', 'ʋ'], e: ['e', 'ɛ', 'e̞', 'ə'],
  o: ['o', 'ɔ', 'o̞'], i: ['i', 'ɪ'], u: ['u', 'ʊ'], a: ['a', 'ɑ', 'ɐ', 'æ'], s: ['s', 'ʃ'], z: ['z', 'ʒ'], t: ['t', 'tʰ', 'ʈ'], d: ['d', 'ɖ'],
  k: ['k', 'kʰ'], p: ['p', 'pʰ'], b: ['b', 'β'], f: ['f', 'ɸ'], m: ['m'], n: ['n', 'ɳ'] };
const base = (ipa) => String(ipa).normalize('NFD').replace(/[ːˑˈˌ˥˦˧˨˩̀-̂̄̌]/g, '').normalize('NFC');
// sounds near enough that a speaker says one for the other (a borrowed name: t for t', i for e, r for l)
const NEAR = [['p', 'b', 'pʼ', 'pʰ', 'ɓ', 'ɸ', 'f', 'v', 'β'], ['t', 'd', 'tʼ', 'tʰ', 'ɗ', 'ʈ', 'ɖ', 'θ', 'ð'], ['k', 'ɡ', 'kʼ', 'kʰ', 'kʷ', 'q', 'qʼ', 'x', 'ɣ', 'χ'],
  ['s', 'z', 'ʃ', 'ʒ', 'ɕ', 'ʑ', 'ʂ', 'ʐ', 'θ', 'ð'], ['tʃ', 'dʒ', 't͡ʃ', 'd͡ʒ', 't͡ɕ', 'd͡ʑ', 'ts', 'dz', 't͡s', 'ʃ', 'ʒ', 'ɕ'], ['l', 'r', 'ɾ', 'ɹ', 'ʎ', 'ɭ', 'ɫ', 'ʀ', 'ʁ', 'ɽ'],
  ['m', 'n', 'ŋ', 'ɲ', 'ɴ', 'ɳ'], ['j', 'w', 'ʋ', 'i', 'u'], ['h', 'ħ', 'ɦ', 'x', 'χ', 'ʔ'], ['e', 'ɛ', 'e̞', 'i', 'ɪ', 'ə', 'ɜ'], ['o', 'ɔ', 'o̞', 'u', 'ʊ', 'ɒ'], ['a', 'ɑ', 'ɐ', 'æ', 'ə', 'ʌ']];
const readers = new Map();
const reader = (id) => { if (!readers.has(id)) readers.set(id, gaz.languages[id] ? readerFrom(gaz.languages[id].reader) : null); return readers.get(id); };
const nameOf = (id) => gaz.languages[id]?.name || id;
const ESTATE = Object.fromEntries(Object.keys(gaz.states).map((s) => [s.toLowerCase(), s]));

const out = {};
const count = [0, 0, 0];
for (const file of fs.readdirSync(DATA).filter((f) => f.endsWith('.json') && !['index.json', 'map.json'].includes(f))) {
  const rd = JSON.parse(fs.readFileSync(path.join(DATA, file), 'utf8'));
  const c = rd.c;
  let made = null;
  try { made = JSON.parse(fs.readFileSync(path.join(root, 'data/placenames', `${c}.json`), 'utf8')); } catch { /* none */ }
  const lang = made?.language;
  const R = lang && reader(lang);
  if (!R) continue;
  const st = gaz.states[c] || gaz.states[ESTATE[c.toLowerCase()]];
  const canonRead = new Map((st?.cities || []).map((x) => [x.name, x.read?.[lang]]));
  const have = new Set([...R.byIpa.keys()].map(base));
  for (const row of rd.cities) {
    const [key, name, , , , , added] = row;
    if (added) continue;
    const core = String(name).replace(/\s*\(.*\)\s*$/, '');
    const r = readName(core, R, null);
    const breaks = syllableBreaks(r.parts, R, syllabify);
    const missing = [...new Set(r.foreign.map((l) => l.toLowerCase()))].filter((l) => !(SOUNDS[l] || [l]).some((ipa) => have.has(base(ipa))));
    const farOff = missing.filter((l) => !(SOUNDS[l] || [l]).some((c) => NEAR.some((g) => g.includes(c) && g.some((x) => have.has(base(x))))));
    // the syllable it cannot build, as heard
    let bad = '';
    if (breaks) {
      const omax = R.pt?.onset?.max ?? 9, cmax = R.pt?.coda?.max ?? 9;
      for (const pt of r.parts) { try { for (const sy of syllabify(pt.form, R.pt)) if (!bad && (sy.onset.length > omax || sy.coda.length > cmax)) bad = (sy.onset.length > omax ? sy.onset : sy.coda).map((x) => x.ipa).join(''); } catch { /* none */ } }
    }
    const typical = canonRead.get(core)?.typical ?? canonRead.get(name)?.typical ?? null;
    let grade, why;
    const L = nameOf(lang);
    const list = (xs) => xs.map((x) => `“${x}”`).join(xs.length > 2 ? ', ' : ' or ');
    if (breaks) { grade = 0; why = `${L} can't put ${bad ? `/${bad}/` : 'those sounds'} together in one syllable`; }
    else if (farOff.length) { grade = 0; why = `${L} has nothing like the ${list(farOff)} sound`; }
    else if (missing.length >= 3) { grade = 0; why = `${L} has none of the ${list(missing)} sounds`; }
    else if (missing.length) { grade = 1; why = `${L} has no ${list(missing)} sound, ${missing.length > 1 ? "so it uses near sounds" : "so it uses a near sound"}, as with a borrowed or very old name`; }
    else if (typical != null && typical < 0.01) { grade = 1; why = `${L} can say it, but it sounds stranger than nearly all ${L} words`; }
    else { grade = 2; why = `${L} can say it as it is${typical != null && typical >= 0.05 ? ', and it sounds like its own words' : ''}`; }
    out[key] = [grade, why, r.ipa];
    count[grade]++;
  }
}
fs.writeFileSync(path.join(root, 'tools/renamer/source/fit.json'), JSON.stringify(out));
console.log(`${Object.keys(out).length} names of your sheets' cities judged: ${count[2]} realistic, ${count[1]} could be, ${count[0]} not realistic`);
