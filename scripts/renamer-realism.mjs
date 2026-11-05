/**
 * One realism check over every city as it is named now in the City Renamer (5 Nov 2026, DJ: "Give one last realism
 * check"): DJ's picks, Claude's, kept canon names and names not yet changed alike. Each name is checked for:
 *   say       its language can say it (no syllable it cannot build, no sound it lacks), read as renamer-fit.mjs reads
 *   english   its English (map) form reads easily: no rude English word, not 13+ letters or 6+ syllables, no start or
 *             run English never has (the rules of scripts/renamer-tidy.py)
 *   lang      it is in the language DJ's language map gives the city (or a homeland copy)
 *   place     a sea name is on the coast, a river name on a river or coast
 *   twice     no other country has a city of the same name (copies of a homeland town, and Phuris's world copies, aside)
 * Writes tools/renamer/source/realism.json (one row per city that fails anything) and prints a summary by who named it.
 * With --pools it instead lists, per name pool, the made names their language cannot say (unsayable.json), which
 * scripts/renamer-tidy.py --realism leaves out when it picks again.
 *
 *   node scripts/renamer-realism.mjs [--names <dir of renames docs>] [--pools]
 */
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { readerFrom, readName, syllableBreaks } from '../js/engine/text/places.js';
import { syllabify } from '../js/engine/phonology/phonotactics.js';
import { parseWord } from '../js/engine/features.js';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const arg = (k, d) => (process.argv.includes(k) ? process.argv[process.argv.indexOf(k) + 1] : d);
const NAMES = arg('--names', path.join(root, 'tools/renamer/current/renames'));
const DATA = path.join(root, 'tools/renamer/data');
const gaz = JSON.parse(fs.readFileSync(path.join(root, 'data/gazetteer.json'), 'utf8'));
const index = JSON.parse(fs.readFileSync(path.join(DATA, 'index.json'), 'utf8'));
const LANGS = index.langs;
const LIVING = { dahen: 'standard-dahen' };
const cityLang = JSON.parse(fs.readFileSync(path.join(root, 'tools/renamer/source/city-langs.json'), 'utf8'));
let copiers = {};
try { copiers = JSON.parse(fs.readFileSync(path.join(root, 'tools/renamer/world-copiers.json'), 'utf8')).countries; } catch { /* none */ }

// the sounds each Latin letter may stand for (as renamer-fit.mjs)
const SOUNDS = { th: ['θ', 'ð', 'tʰ', 't'], ph: ['f', 'pʰ', 'ɸ'], ch: ['tʃ', 'x', 'ʃ', 'k', 'tɕ'], kh: ['x', 'kʰ', 'χ'], gh: ['ɣ', 'ɡ', 'ʁ'],
  dj: ['dʒ', 'ɟ', 'dʑ'], zh: ['ʒ', 'ʐ', 'ʑ'], sh: ['ʃ', 'ɕ', 'ʂ'], qu: ['kw', 'k'], ng: ['ŋ'], c: ['k', 's', 'tʃ'], y: ['j', 'i', 'y'], j: ['dʒ', 'j', 'ʒ', 'ɟ'], q: ['k', 'q'], x: ['ks', 'x', 'ɕ', 'ʃ'], g: ['ɡ'],
  r: ['r', 'ɾ', 'ɹ', 'ʀ', 'ʁ', 'ɽ'], l: ['l', 'ɫ', 'ʎ', 'ɭ'], h: ['h', 'ɦ', 'x'], w: ['w', 'ʋ'], v: ['v', 'β', 'ʋ'], e: ['e', 'ɛ', 'e̞', 'ə'],
  o: ['o', 'ɔ', 'o̞'], i: ['i', 'ɪ'], u: ['u', 'ʊ'], a: ['a', 'ɑ', 'ɐ', 'æ'], s: ['s', 'ʃ'], z: ['z', 'ʒ'], t: ['t', 'tʰ', 'ʈ'], d: ['d', 'ɖ'],
  k: ['k', 'kʰ'], p: ['p', 'pʰ'], b: ['b', 'β'], f: ['f', 'ɸ'], m: ['m'], n: ['n', 'ɳ'] };
const base = (ipa) => String(ipa).normalize('NFD').replace(/[ːˑˈˌ˥˦˧˨˩̀-̂̄̌]/g, '').normalize('NFC');
const readers = new Map();
const reader = (id) => { if (!readers.has(id)) readers.set(id, gaz.languages[id] ? readerFrom(gaz.languages[id].reader) : null); return readers.get(id); };
const nameOf = (id) => gaz.languages[id]?.name || id;

const say = (name, lang, ipa) => {
  const R = reader(lang);
  if (!R) return null;
  const have = new Set([...R.byIpa.keys()].map(base));
  // a made name is judged as it is said (its spelling may be historical, as English "Leicester"), not as its letters read
  if (ipa) {
    const words = String(ipa).split(/\s+/).filter(Boolean).map((w) => { try { return parseWord(w); } catch { return null; } });
    if (words.every(Boolean)) {
      const lack = [...new Set(words.flat().filter((p) => p.type && !have.has(base(p.ipa))).map((p) => p.ipa))];
      const omax = R.pt?.onset?.max ?? 9, cmax = R.pt?.coda?.max ?? 9;
      let bad = '';
      for (const w of words) { try { for (const sy of syllabify(w, R.pt)) if (!bad && (sy.onset.length > omax || sy.coda.length > cmax)) bad = (sy.onset.length > omax ? sy.onset : sy.coda).map((x) => x.ipa).join(''); } catch { /* none */ } }
      if (bad) return `${nameOf(lang)} can't put /${bad}/ in one syllable`;
      if (lack.length) return `${nameOf(lang)} has no /${lack.join('/, /')}/ sound`;
      return '';
    }
  }
  const r = readName(name, R, null);
  if (syllableBreaks(r.parts, R, syllabify)) return `${nameOf(lang)} can't build one of its syllables`;
  const missing = [...new Set(r.foreign.map((l) => l.toLowerCase()))].filter((l) => !(SOUNDS[l] || [l]).some((ipa) => have.has(base(ipa))));
  if (missing.length) return `${nameOf(lang)} has no ${missing.map((m) => `“${m}”`).join(' or ')} sound`;
  return '';
};

// the English form (scripts/renamer-tidy.py)
const ODD_START = /^(hn|nr|ml|mn|nm|tl|sr|pf|dz|ng|mb|nd|nt|rr|ll|hl|hr|hw|pn|ps|pt|tk|kt|gb|kp|bv|vl|zr|xr|fm|lh|rh|wr|yh|jh|mr|tn|tm|km|dl|dn|bn|fk|xk|pm|pk|kh[^aeiou]|ph[^aeiouy]|qw)/;
const RUDE = new Set(('fart farts shit piss cum cock dick tit tits ass arse butt poo poop porn sex fuck cunt twat wank bum crap damn hell nazi rape slut whore fag '
  + 'retard kill death dead vomit puke turd anus penis vagina boob boobs bitch bastard prick pussy scum satan sperm semen nob knob dung pus').split(' '));
const RUDE_IN = /fuck|cunt|nigg|shit|twat|wank|rape|piss|porn|cock|dick/;
const english = (en) => {
  const low = en.toLowerCase(), letters = low.replace(/[^a-z]/g, '');
  const why = [];
  if ((low.match(/[a-z]+/g) || []).some((w) => RUDE.has(w)) || RUDE_IN.test(letters)) why.push('an English rude word');
  if (letters.length >= 13) why.push('long');
  if ((letters.match(/[aeiouy]+/g) || []).length >= 6) why.push('6+ syllables');
  for (const w of low.split(/\s+/)) {
    if (ODD_START.test(w)) why.push(`starts ${w.slice(0, 2)}`);
    if (/(.)\1\1/.test(w)) why.push('tripled letter');
    if (/khh|hh|ww|yy|aaa|iii|uuu|ooo|xx|qq/.test(w)) why.push('hard run');
    if (/[^aeiouy]{4,}/.test(w)) why.push('four consonants');
    if (/[aeiou]{4,}/.test(w)) why.push('four vowels');
    if (/q(?!u)[^aeiouy]/.test(w)) why.push('q + consonant');
    if ((w.match(/h/g) || []).length >= 3) why.push('many h');
  }
  return [...new Set(why)];
};
const SEA = /\b(sea|harbour|port|bay|coast|beach|shore|lagoon|cape|point|tide|whale|seal|driftwood)\b/;
const WATER = /\b(river|stream|ford|bridge|mouth|dam|delta|rapids|ferry)\b/;
const plain = (s) => String(s).replace(/\s*\(.*\)\s*$/, '');
const latin = (s) => s.normalize('NFD').replace(/[^\p{L}\s'-]/gu, '').replace(/['’ʼ]/g, '').normalize('NFC');

// --pools: which made names in each name pool its language cannot say (for re-picking: tools/renamer/source/unsayable.json)
if (process.argv.includes('--pools')) {
  const out = {};
  const PN = path.join(root, 'data/placenames');
  const files = [...fs.readdirSync(PN).filter((f) => f.endsWith('.json')).map((f) => path.join(PN, f)),
    ...fs.readdirSync(path.join(PN, 'local')).filter((f) => f.endsWith('.json') && !f.endsWith('__world.json')).map((f) => path.join(PN, 'local', f))];
  let n = 0, bad = 0;
  for (const f of files) {
    let d;
    try { d = JSON.parse(fs.readFileSync(f, 'utf8')); } catch { continue; }
    if (!d.names || !d.language || !reader(LIVING[d.language] || d.language)) continue;
    const lang = LIVING[d.language] || d.language;
    const no = [...new Set(d.names.filter((r) => r.shape !== 'transfer' && r.ipa && say(r.name, lang, r.ipa)).map((r) => r.name))];
    n += d.names.length; bad += no.length;
    out[path.relative(root, f).replace(/\\/g, '/')] = no;
  }
  fs.writeFileSync(path.join(root, 'tools/renamer/source/unsayable.json'), JSON.stringify(out));
  console.log(`${files.length} pools, ${n} names: ${bad} their language cannot say`);
  process.exit(0);
}

const store = {};
for (const f of fs.readdirSync(NAMES).filter((f) => f.endsWith('.json'))) {
  const d = JSON.parse(fs.readFileSync(path.join(NAMES, f), 'utf8'));
  if (d.country) store[d.country] = d.map || {};
}
const cities = [];
for (const file of fs.readdirSync(DATA).filter((f) => f.endsWith('.json') && !['index.json', 'map.json'].includes(f))) {
  const rd = JSON.parse(fs.readFileSync(path.join(DATA, file), 'utf8'));
  let main = null;
  try { main = JSON.parse(fs.readFileSync(path.join(root, 'data/placenames', `${rd.c}.json`), 'utf8')).language; } catch { /* none */ }
  for (const row of rd.cities) {
    const [key, old, pop, , , cap, added, geo] = row;
    const p = store[rd.c]?.[key];
    const who = !p ? 'unchanged' : p.kept ? 'kept' : p.auto ? 'Claude' : 'DJ';
    const name = p ? p.name : plain(old);
    const en = (p && p.english) || latin(plain(name));
    const mapLang = LIVING[cityLang[key]] || cityLang[key] || main;
    const li = p?.lang ?? row[9];
    const pickLang = li != null && LANGS[li] ? (LIVING[LANGS[li][0]] || LANGS[li][0]) : mapLang;
    const copy = / after /.test(` ${p?.meaning || ''}`) || /^after /.test(p?.meaning || '');
    cities.push({ country: rd.c, key, old: plain(old), pop: pop || 0, cap: !!cap, added: !!added, geo: geo || 0, who, name, en, ipa: p?.ipa || '', meaning: p?.meaning || '', mapLang, pickLang, copy });
  }
}
// a name used in two countries
// (a colony's copy of a homeland town is no second use: Boston, Lincolnshire and Boston, Massachusetts)
const where = new Map();
for (const c of cities) {
  if (c.copy) continue;
  const k = c.en.toLowerCase();
  if (!where.has(k)) where.set(k, new Set());
  where.get(k).add(c.country);
}
const rows = [];
const tally = {};
for (const c of cities) {
  const faults = [];
  // say it: in the language it is named in (a world copy keeps its own; an unchanged sheet name in the city's language)
  const s = say(c.name, c.copy ? c.pickLang : (c.who === 'unchanged' ? c.mapLang : c.pickLang), c.who === 'Claude' || c.who === 'DJ' ? c.ipa : '');
  if (s) faults.push(['say', s]);
  const e = english(c.en);
  if (e.length) faults.push(['english', e.join(', ')]);
  if (c.who !== 'unchanged' && !c.copy && c.pickLang && c.mapLang && c.pickLang !== c.mapLang) faults.push(['lang', `in ${nameOf(c.pickLang)}, the map says ${nameOf(c.mapLang)}`]);
  const m = c.meaning.toLowerCase();
  if (!c.copy && SEA.test(m) && !(c.geo & 1)) faults.push(['place', `“${c.meaning}” but not on the coast`]);
  else if (!c.copy && WATER.test(m) && !(c.geo & 3)) faults.push(['place', `“${c.meaning}” but on no river or coast`]);
  // (a country that copies the world's known places, Phuris, copies this one: no fault in either)
  const others = [...(where.get(c.en.toLowerCase()) || [])].filter((x) => x !== c.country && !copiers[x]);
  if (others.length && !c.copy && !(copiers[c.country])) faults.push(['twice', `also in ${others.join(', ')}`]);
  const t = (tally[c.who] ||= { cities: 0, ok: 0, say: 0, english: 0, lang: 0, place: 0, twice: 0 });
  t.cities++;
  if (!faults.length) t.ok++;
  for (const [k] of faults) t[k]++;
  if (faults.length) rows.push({ ...c, faults });
}
fs.writeFileSync(path.join(root, 'tools/renamer/source/realism.json'), JSON.stringify(rows, null, 1));
const all = Object.values(tally).reduce((a, t) => a + t.cities, 0), ok = Object.values(tally).reduce((a, t) => a + t.ok, 0);
console.log(`${all} cities: ${ok} pass every check (${(100 * ok / all).toFixed(1)}%)`);
for (const [who, t] of Object.entries(tally)) console.log(`  ${who.padEnd(10)} ${String(t.cities).padStart(5)} cities, ${String(t.ok).padStart(5)} pass; can't say ${t.say}, English ${t.english}, language ${t.lang}, place ${t.place}, in two countries ${t.twice}`);
