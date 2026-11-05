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
import { syllabify, repairClusters } from '../js/engine/phonology/phonotactics.js';
import { parseWord, wordToIpa } from '../js/engine/features.js';
import { englishName } from '../js/engine/lexicon/placenames.js';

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
// a sound in the language's own letters (the first letter it writes for that sound)
const letterOf = new Map();
const spell = (id, ipas) => {
  if (!letterOf.has(id)) {
    const m = new Map();
    for (const [l, ipa] of gaz.languages[id]?.reader?.letters || []) { if (!m.has(ipa)) m.set(ipa, l); if (!m.has(base(ipa))) m.set(base(ipa), l); }
    letterOf.set(id, m);
  }
  const m = letterOf.get(id);
  return ipas.map((ipa) => m.get(ipa) ?? m.get(base(ipa)) ?? base(ipa)).join('');
};
const cap = (s) => s.replace(/^(['ʼ]?)(\p{L})/u, (x, a, b) => a + b.toUpperCase());
const lev = (a, b) => {
  const d = Array.from({ length: a.length + 1 }, (_, i) => [i, ...Array(b.length).fill(0)]);
  for (let j = 1; j <= b.length; j++) d[0][j] = j;
  for (let i = 1; i <= a.length; i++) for (let j = 1; j <= b.length; j++) d[i][j] = Math.min(d[i - 1][j] + 1, d[i][j - 1] + 1, d[i - 1][j - 1] + (a[i - 1] === b[j - 1] ? 0 : 1));
  return d[a.length][b.length];
};
// each city's language off DJ's language map, and the map's name for a language now spoken as its standard
const cityLang = (() => { try { return JSON.parse(fs.readFileSync(path.join(root, 'tools/renamer/source/city-langs.json'), 'utf8')); } catch { return {}; } })();
const LIVING = { dahen: 'standard-dahen' };
// made names their language cannot say (scripts/renamer-realism.mjs --pools): never offered as the name like it
const UNSAY = (() => { try { return Object.fromEntries(Object.entries(JSON.parse(fs.readFileSync(path.join(root, 'tools/renamer/source/unsayable.json'), 'utf8'))).map(([f, v]) => [f, new Set(v)])); } catch { return {}; } })();
const ESTATE = Object.fromEntries(Object.keys(gaz.states).map((s) => [s.toLowerCase(), s]));

const out = {};
const count = [0, 0, 0];
for (const file of fs.readdirSync(DATA).filter((f) => f.endsWith('.json') && !['index.json', 'map.json'].includes(f))) {
  const rd = JSON.parse(fs.readFileSync(path.join(DATA, file), 'utf8'));
  const c = rd.c;
  let made = null;
  try { made = JSON.parse(fs.readFileSync(path.join(root, 'data/placenames', `${c}.json`), 'utf8')); } catch { /* none */ }
  const mainLang = made?.language;
  if (!mainLang || !reader(mainLang)) continue;
  const st = gaz.states[c] || gaz.states[ESTATE[c.toLowerCase()]];
  const mainPool = made;
  for (const row of rd.cities) {
    const [key, name, , , , , added] = row;
    if (added) continue;
    // judged in the city's own language, from DJ's language map (scripts/city-languages.mjs), where it can be read
    const cityL = LIVING[cityLang[key]] || cityLang[key];
    const lang = cityL && reader(cityL) ? cityL : mainLang;
    const R = reader(lang);
    const have = new Set([...R.byIpa.keys()].map(base));
    const canonRead = new Map((st?.cities || []).map((x) => [x.name, x.read?.[lang]]));
    let made = mainPool, madeFile = `data/placenames/${c}.json`;
    if (lang !== mainLang) { try { made = JSON.parse(fs.readFileSync(path.join(root, 'data/placenames/local', `${c}__${lang}.json`), 'utf8')); madeFile = `data/placenames/local/${c}__${lang}.json`; } catch { made = mainPool; } }
    const noSay = UNSAY[madeFile] || new Set();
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
    // a realistic name like it (DJ: "can you give me a name that's similar to it that's realistic?"): the name as the
    // language says it, its clusters mended, in the language's own letters; where that is the name itself, or still
    // will not do, the made name closest to it
    let like = null;
    if (grade < 2) {
      const words = r.parts.map((p) => {
        let f;
        // (the vowels as the language reads them; only a syllable it cannot build is mended)
        try { f = parseWord(p.form.map((x) => x.ipa).join('')); if (breaks) f = repairClusters(f, R.pt); } catch { f = null; }
        // a cluster still too long loses consonants, as a borrowed word does (the onset keeps its last ones, the coda its first)
        if (f) {
          try {
            const omax = R.pt?.onset?.max ?? 9, cmax = R.pt?.coda?.max ?? 9;
            f = syllabify(f, R.pt).flatMap((sy) => [...sy.onset.slice(Math.max(0, sy.onset.length - omax)), ...sy.nucleus, ...sy.coda.slice(0, cmax)]);
          } catch { /* keep it */ }
        }
        return f;
      });
      if (words.every((w) => w?.length)) {
        const sp = words.map((w) => cap(spell(lang, w.map((x) => wordToIpa([x]))))).join(' ');
        const again = readName(sp, R, null);
        const ok = !syllableBreaks(again.parts, R, syllabify) && !again.foreign.some((l) => !(SOUNDS[l.toLowerCase()] || [l.toLowerCase()]).some((ipa) => have.has(base(ipa))));
        if (ok && sp.toLowerCase() !== core.toLowerCase()) like = [sp, englishName(sp), words.map((w) => wordToIpa(w)).join(' '), `${core} as ${L} says it`];
      }
      if (!like && made) {
        const e = core.toLowerCase();
        const pool = made.names.filter((x) => x.shape !== 'transfer' && !x.sameAs && !x.name.includes('(') && !noSay.has(x.name));
        // nearest in spelling for its length, the same first letter breaking ties
        const best = pool.map((x) => { const t = String(x.english || x.name).toLowerCase(); return [x, lev(e, t) / Math.max(e.length, t.length) - (t[0] === e[0] ? 0.05 : 0)]; }).sort((a, b) => a[1] - b[1])[0];
        if (best) like = [best[0].name, best[0].english || englishName(best[0].name), best[0].ipa || '', `the made name closest to it, “${best[0].meaning}”`];
      }
    }
    // a name the language can say as it is can be kept as one of its own (DJ: "can I just click like an OK? And then it
    // gives the language for it"): [7] true, [8] how the language spells it
    const sayable = !breaks && !missing.length;
    const own = sayable ? r.parts.map((p) => cap(spell(lang, p.form.map((x) => x.ipa)))).join(' ') : null;
    // [9] the language it was judged in (the city's own)
    out[key] = [grade, why, r.ipa, ...(like || [null, null, null, null]), sayable, own, nameOf(lang)];
    count[grade]++;
  }
}
fs.writeFileSync(path.join(root, 'tools/renamer/source/fit.json'), JSON.stringify(out));
console.log(`${Object.keys(out).length} names of your sheets' cities judged: ${count[2]} realistic, ${count[1]} could be, ${count[0]} not realistic`);
