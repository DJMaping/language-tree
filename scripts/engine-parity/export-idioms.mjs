/**
 * Parity export for js/engine/lexicon/idioms.js: node scripts/engine-parity/export-idioms.mjs [--lang a,b]
 * sayingsOf on real states under many family and language keys and every word order and adjective order (each
 * word given as its index in the entries); SEATS and SAYINGS whole.
 */
import * as I from '../../js/engine/lexicon/idioms.js';
import { derive } from '../../js/engine/rng.js';
import { write, plain, YEAR } from './plain.mjs';
import { stateInWorld } from '../world.js';

const li = process.argv.indexOf('--lang');
const langs = li > 0 ? process.argv[li + 1].split(',') : ['casan', 'trian', 'old-dahen', 'marame', 'anymnan', 'hyian', 'mylanese', 'pifanobi', 'duhmi'];
const g = derive('parity', 'idioms', 'inputs');
const cases = [{ fn: 'table:SEATS', args: [], out: I.SEATS }, { fn: 'table:SAYINGS', args: [], out: I.SAYINGS }];
const ORDERS = ['SOV', 'SVO', 'VSO', 'VOS', 'OVS', 'OSV', '', 'free', undefined];
for (const id of langs) {
    const st = stateInWorld(id, YEAR);
    const entries = st.entries.map((e) => ({ ...e, form: e.form.slice(0, 1) }));
    const runs = [];
    for (let k = 0; k < 60; k++) {
        const syntax = g.bool(0.1) ? undefined : { order: g.pick(ORDERS), adjective: g.pick(['AdjN', 'NAdj', undefined]) };
        if (k === 0) Object.assign(syntax ?? {}, st.syntax ? { order: st.syntax.order, adjective: st.syntax.adjective } : {});
        const familyKey = g.pick([st.node?.rootId ?? 'root', `fam${g.int(0, 999)}`, id]);
        const langKey = g.pick([id, `lang${g.int(0, 9999)}`]);
        const r = I.sayingsOf({ entries, syntax }, familyKey, langKey);
        runs.push({ args: { syntax: syntax ?? null, familyKey, langKey }, out: { seat: r.seat, sayings: r.sayings.map((s) => ({ ...s, words: s.words.map((w) => entries.indexOf(w)) })) } });
    }
    cases.push({ fn: 'sayingsOf', args: plain([entries, runs.map((r) => r.args)]), out: plain(runs.map((r) => r.out)) });
}
write('idioms', cases);
