// Checks data/sim/creoles/chart-entries.json against js/validate.js on a copy of the chart; writes nothing.
import fs from 'node:fs';
import { validateDoc } from '../../js/validate.js';
const doc = JSON.parse(fs.readFileSync('data/languages.json', 'utf8'));
const add = JSON.parse(fs.readFileSync('data/sim/creoles/chart-entries.json', 'utf8')).languages;
const before = validateDoc(doc);
doc.languages.push(...add);
const r = validateDoc(doc);
console.log('base errors:', JSON.stringify(before.errors ?? before).slice(0, 200));
console.log('with', add.length, 'creoles:', JSON.stringify(r.errors ?? r).slice(0, 1500));
