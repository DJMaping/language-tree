/**
 * Parity export for js/engine/text/english.js: node scripts/engine-parity/export-english.mjs [out.json] [--lang a,b]
 * Every table whole (in key order), the SUFFIXES rules, and each rule on every word: the tables' keys and values,
 * the words of their phrases, real lexicons' glosses (--lang, scripts/world.js) and generated strings (doubled
 * letters, IPA, astral characters, line breaks).
 */
import * as EN from '../../js/engine/text/english.js';
import { derive } from '../../js/engine/rng.js';
import { run, write, YEAR } from './plain.mjs';

const cases = [];
for (const k of ['SENSES', 'MORE_SYNONYMS', 'ADJ_SENSES', 'NOUN_SENSES', 'VERB_SENSES']) cases.push(run(k, [], () => Object.entries(EN[k])));
cases.push(run('SUFFIXES', [], () => EN.SUFFIXES.map((r) => ({ source: r.re.source, flags: r.re.flags, affix: r.affix, from: r.from, to: r.to, minStem: r.minStem }))));

const words = new Set();
const add = (s) => { for (const w of [s, ...s.split(/[\s(),]+/)]) if (w) words.add(w); };
for (const k of ['SENSES', 'MORE_SYNONYMS', 'ADJ_SENSES', 'NOUN_SENSES', 'VERB_SENSES']) for (const [a, b] of Object.entries(EN[k])) { add(a); add(b); }
const li = process.argv.indexOf('--lang');
const langs = li > 0 ? process.argv[li + 1].split(',') : ['casan', 'dorimian'];
const { stateInWorld } = await import('../world.js');
for (const id of langs) for (const e of stateInWorld(id, YEAR).entries) add(e.gloss);
const g = derive('parity', 'english', 'inputs');
const LET = ['a', 'e', 'i', 'o', 'u', 'y', 'r', 's', 't', 'l', 'n', 'ss', 'tt', 'ion', 'at', 'iv', 'il', 'ness', 'less', 'er', 'ar', 'ism', 'é', 'ʃ', 'ə', '😀', '\n', 'll', 'ee', 'y'];
for (let i = 0; i < 4000; i++) words.add(Array.from({ length: g.int(1, 6) }, () => g.pick(LET)).join(''));
for (const w of ['', 'er', 'y', 'xx', '😀😀', 'a\n\n', 'ness', 'ation', 'station', 'creation', 'happiness']) words.add(w);

const list = [...words];
for (let r = 0; r < EN.SUFFIXES.length; r++) {
    const rule = EN.SUFFIXES[r];
    cases.push(run('suffix', [r, list], (_, ws) => ws.map((w) => {
        const t = rule.re.test(w);
        const stem = w.replace(rule.re, '');
        return [t, stem, rule.bases(stem), rule.bases(w)];
    })));
}
write('english', cases, process.argv[2] && !process.argv[2].startsWith('--') ? process.argv[2] : undefined);
console.log(`${list.length} words x ${EN.SUFFIXES.length} rules`);
