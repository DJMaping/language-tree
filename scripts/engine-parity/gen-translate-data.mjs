/**
 * Writes engine/src/text/translate/tables.json: the module-private tables of js/engine/text/translate.js (the irregular
 * verbs, the pronouns, the prepositions, the word sets...), read out of its source as the JavaScript literals they are,
 * so the Rust port starts from the very same values and key order: node scripts/engine-parity/gen-translate-data.mjs
 * (The engine's own modules give the rest: english.js's senses, the concept list, the modern words, the months.)
 */
import fs from 'node:fs';
import { dict } from '../../js/engine/own.js';

const src = fs.readFileSync('js/engine/text/translate.js', 'utf8');
const names = ['IRREGULAR_VERBS', 'IRREGULAR_PLURALS', 'SAME_PLURAL', 'ORDINALS', 'UNDONE', 'SAME_PAST', 'TWO_OBJECTS', 'PEOPLE_ADJS', 'PRONOUNS', 'PREPS', 'MOTION', 'SPEECH_TO',
    'TIME_WORDS', 'TIME_NOUNS', 'THERE_VERBS', 'TIME_LEAD', 'CAUSE_VERBS', 'CONJ', 'SUBORDINATE', 'LINK_WORDS', 'COPULAR', 'WH', 'NUMBERS', 'QUANT', 'ADDRESSED', 'INTERJ',
    'DEFAULT_SENSE', 'SYNONYMS', 'EVIDENCE_WORDS', 'IRREGULAR_DEGREE', 'COMP_VERBS', 'REL_WORDS', 'AUX', 'DETS', 'CONTENT_NOUNS', 'TELL_VERBS', 'STATE_PARTICIPLES', 'PURE_PAST',
    'NAME_LEADS', 'NAME_KINDS', 'UNITS', 'ROLE_WORDS', 'APPROX', 'PERSON_OF', 'SHORT', 'PEOPLE', 'PEOPLE_DOMAINS', 'TEENS', 'TENS', 'ORD_UNITS', 'ORD_TEENS', 'ORD_TENS'];
const out = {};
for (const name of names) {
    const at = src.search(new RegExp('^(?:export )?const ' + name + ' = ', 'm'));
    if (at < 0) throw new Error('no table ' + name);
    let i = src.indexOf('=', at) + 1;
    const start = i;
    let depth = 0, q = null;
    for (; i < src.length; i++) {
        const c = src[i];
        if (q) { if (c === '\\') i++; else if (c === q) q = null; continue; }
        if (c === "'" || c === '"' || c === '`') { q = c; continue; }
        if (c === '/' && src[i + 1] === '/') { while (src[i] !== '\n') i++; continue; }
        if ('([{'.includes(c)) depth++;
        else if (')]}'.includes(c)) depth--;
        else if (c === ';' && depth === 0) break;
    }
    const v = new Function('dict', 'return ' + src.slice(start, i))(dict);
    out[name] = v instanceof Set ? { set: [...v] } : Array.isArray(v) ? { list: v } : { map: Object.entries(v) };
}
fs.writeFileSync('engine/src/text/translate/tables.json', JSON.stringify(out, null, 0) + '\n');
console.log('wrote engine/src/text/translate/tables.json', Object.keys(out).length, 'tables');
