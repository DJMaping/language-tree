/**
 * Parity export for js/engine/export/lexurgy.js (engine/README.md):
 *
 *   node --max-old-space-size=8000 scripts/engine-parity/export-lexurgy.mjs [out.json] [--lang a,b,...]
 *
 * Every edge of the families of the languages given, as a whole Lexurgy file against its parent's inventory (and
 * against other inventories), every one of their rules alone, the rules the catalogue builds on real inventories,
 * and a hand-made set for the odd paths.
 */
import { ruleToLexurgy, changeSetToLexurgy } from '../../js/engine/export/lexurgy.js';
import * as R from '../../js/engine/soundchange/rule.js';
import { CATALOGUE } from '../../js/engine/soundchange/catalogue.js';
import { derive } from '../../js/engine/rng.js';
import { run, write, plain, YEAR } from './plain.mjs';
import { stateInWorld, projectInWorld } from '../world.js';

const li = process.argv.indexOf('--lang');
const langs = li > 0 ? process.argv[li + 1].split(',') : ['casan', 'trian', 'old-dahen', 'marame', 'anymnan', 'hyian', 'mylanese', 'pifanobi', 'duhmi'];
const g = derive('parity', 'lexurgy', 'inputs');
const cases = [];

const edges = [];
const invs = [];
for (const id of langs) {
    const st = stateInWorld(id, YEAR);
    invs.push(st.inventory);
    const p = projectInWorld(id);
    for (const k of Object.keys(p.serialise().edges || {})) {
        const cs = p.changeSetOf(k);
        if (!cs?.rules) continue;
        const parent = cs.parentId ? p.stateOf(cs.parentId) : null;
        edges.push({ cs, inv: parent?.inventory || st.inventory });
        if (parent) invs.push(parent.inventory);
    }
}
console.log(`${edges.length} edges, ${invs.length} inventories`);

const V = { type: 'V' }, C = { type: 'C' };
const odd = [
    { a: { seq: [V, { boundary: '#' }] }, b: { delta: { long: true } } },
    { a: { seq: [C, C] }, b: { swap: true } },
    { a: C, b: { assimilate: { from: 'after', features: ['place'] } } },
    { a: { seq: [V, C] }, b: { keep: 0, delta: { long: true } } },
    { a: { seq: [V, C] }, b: { keep: null } },
    { a: { empty: true }, b: { set: 'ə' }, env: { before: [{ boundary: '#' }], after: [{ any: [C, { boundary: '#' }] }] } },
    { a: '∅', b: { set: ['i', null, 'j'] }, env: { before: [C], after: [C] } },
    { a: V, b: { set: null } },
    { a: V, b: { set: 7 } },
    { a: V, b: { empty: true }, env: { after: [{ not: C }] } },
    { a: C, b: { delta: { voice: true } }, env: { before: [{ not: { boundary: '#' } }] } },
    { a: C, b: { delta: { voice: true } }, env: { before: [V], after: [{ any: [V, { boundary: '#' }] }] } },
    { a: C, b: { delta: { voice: true } }, env: { after: [{ any: [{ boundary: '#' }] }] } },
    { a: { type: 'C', manner: 'click' }, b: { delta: { voice: true } } },
    { a: { type: 'C', manner: 'click' }, b: { set: 'x' } },
    { a: { seq: [] }, b: { set: 'x' } },
    { a: { seq: [{ type: 'C', manner: 'click' }, V] }, b: { set: 'x' } },
    { a: { seq: [C, { seq: [V] }] }, b: { set: 'x' } },
    { a: { match: { type: 'C', manner: 'nasal' } }, b: { delta: { place: 'velar' } }, env: { after: [{ type: 'C', place: 'velar' }] } },
    { a: { type: 'V', stress: 'stressed' }, b: { delta: { height: '+1' } } },
    { a: V, b: { seq: [C, V] } },
    { a: V, b: { type: 'C', manner: 'nasal' } },
    { a: V, b: {} },
    { a: V, b: '∅' },
    { a: V, b: { set: 'a' }, env: { before: [{ boundary: '#' }, C], after: [] } },
    { a: null, b: { set: 'a' } },
    { a: { is: ['p', 't', 'k'] }, b: { set: 'f' }, env: { before: [{ class: ['nasal'] }] } },
    { a: C, b: { delta: { type: 'V', height: 1 } } },
    { a: V, b: { delta: { type: 'C', manner: 'approximant' } } },
];
const oddRules = odd.map((spec, k) => R.makeRule({ id: `odd ${k}!`, label: `odd ${k}`, template: k % 3 ? null : `t-${k % 5}`, analogue: k % 4 ? null : 'cf.', ...spec }));

const built = [];
for (const [k, inv] of invs.entries()) {
    if (k > 20) break;
    for (const t of CATALOGUE) {
        let spec = null;
        try { spec = t.build(inv, derive('parity', 'lexurgy', k, t.id), {}, { probe: [], morphology: 'fusional' }); } catch { spec = null; }
        if (spec) built.push(R.makeRule({ ...spec, id: `${t.id}-${k}`, category: t.category, template: t.id, year: 100 }));
    }
}

for (const { cs, inv } of edges) {
    cases.push(run('changeSetToLexurgy', [cs, { inventory: inv }, {}], changeSetToLexurgy));
    const other = invs[g.int(0, invs.length - 1)];
    cases.push(run('changeSetToLexurgy', [cs, { inventory: other }, { name: 'Other Name' }], changeSetToLexurgy));
    for (const r of cs.rules) { cases.push(run('ruleToLexurgy', [r, inv], ruleToLexurgy)); cases.push(run('ruleToLexurgy', [r, other], ruleToLexurgy)); }
}
for (const r of [...built, ...oddRules]) for (let k = 0; k < 3; k++) cases.push(run('ruleToLexurgy', [r, invs[g.int(0, invs.length - 1)]], ruleToLexurgy));
const fake = { childId: 'x', from: -1500.5, to: 1e21, rules: [...oddRules, ...built.slice(0, 60)] };
cases.push(run('changeSetToLexurgy', [fake, { inventory: invs[0] }, {}], changeSetToLexurgy));
cases.push(run('changeSetToLexurgy', [{ ...fake, interval: 37.25 }, { inventory: { consonants: [], vowels: [] } }, { name: '' }], changeSetToLexurgy));

write('lexurgy', cases, process.argv[2] && !process.argv[2].startsWith('--') ? process.argv[2] : undefined);
