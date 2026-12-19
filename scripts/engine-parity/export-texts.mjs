/**
 * Parity export for js/engine/text/texts.js: node scripts/engine-parity/export-texts.mjs [out.json]
 * TEXTS, and fillText on every text with names present, missing, null, empty and numeric, and on generated texts
 * full of placeholders well and badly formed.
 */
import { TEXTS, fillText } from '../../js/engine/text/texts.js';
import { derive } from '../../js/engine/rng.js';
import { run, write } from './plain.mjs';

const cases = [run('TEXTS', [], () => TEXTS)];
const g = derive('parity', 'texts', 'inputs');
const KEYS = ['city', 'country', 'x', 'name_1', 'Ünï', 'a b', '', 'CITY', '9'];
const VALUES = ['Kahina', 'Port Ayre', '', null, undefined, 42, 1.5, 'Ẓé {city}', '$&', '$1', 'a\nb'];
const namesOf = () => {
    const o = {};
    for (const k of KEYS) if (g.bool(0.5)) o[k] = g.pick(VALUES);
    return o;
};
for (const t of TEXTS) {
    for (const names of [{}, { city: 'Kahina' }, { country: 'Ayre' }, { city: 'Kahina', country: 'Ayre' }, { city: '', country: null }, { city: 7 }])
        cases.push(run('fillText', [t, names], fillText));
    for (let i = 0; i < 40; i++) cases.push(run('fillText', [t, namesOf()], fillText));
}
const FRAG = ['{city}', '{country}', '{x}', '{name_1}', '{}', '{ city}', '{{city}}', '{city', 'city}', '{Ünï}', '{9}', '{a b}', ' the ', 'Kahina', 'ẞ', '😀', '\n', '{CITY}', '}{', '{_}'];
for (let i = 0; i < 3000; i++) {
    const s = () => Array.from({ length: g.int(0, 6) }, () => g.pick(FRAG)).join('');
    const t = { id: `t${i}`, name: s() || 'Name', title: s(), paragraphs: Array.from({ length: g.int(0, 5) }, s) };
    cases.push(run('fillText', [t, namesOf()], fillText));
}
write('texts', cases, process.argv[2]);
