/**
 * Parity export for js/engine/lexicon/colonial.js (engine/README.md):
 *
 *   node --max-old-space-size=12000 scripts/engine-parity/export-colonial.mjs [--lang a,b,...]
 *   cargo run -p andah-engine --release -- parity colonial target/engine-parity/colonial.json
 *
 * Real states as the app derives them (scripts/world.js projectInWorld(id).stateOf(id), their last changeset's
 * rules with them): the mothers of the colonial varieties in data/sim/steered/colonies.json and a few others. On
 * each, colonialVariety for its real colonies and made-up ones (founded before, inside and after the last edge,
 * independent or still held), and colonialForm over a sample of words (live, retired, paradigm cells) with each
 * variety, and with every change marked missed so the replay through the rules runs on every word.
 *
 * The first case, `$tables`, holds the phonemes; each `$state` registers a state with its forms as `{"$ph": i}`
 * and its histories.
 */
import fs from 'node:fs';
import * as C from '../../js/engine/lexicon/colonial.js';
import { derive } from '../../js/engine/rng.js';
import { write, plain, run } from './plain.mjs';
import { projectInWorld } from '../world.js';

const li = process.argv.indexOf('--lang');
const LANGS = li > 0 ? process.argv[li + 1].split(',') : ['emaran', 'estijan', 'ersuckl', 'lycroan', 'easuhuran', 'casan', 'trian', 'old-dahen'];
const COLONIES = JSON.parse(fs.readFileSync('data/sim/steered/colonies.json', 'utf8')).colonies;
const g = derive('parity', 'colonial', 'inputs');

const phList = [], phIdx = new Map();
const pack = (x) => {
    if (Array.isArray(x)) return x.map(pack);
    if (x && typeof x === 'object') {
        if (typeof x.ipa === 'string' && (x.type === 'C' || x.type === 'V') && x.f && typeof x.f === 'object') {
            const k = JSON.stringify(x);
            if (!phIdx.has(k)) { phIdx.set(k, phList.length); phList.push(x); }
            return { $ph: phIdx.get(k) };
        }
        const o = {};
        for (const [k, v] of Object.entries(x)) o[k] = pack(v);
        return o;
    }
    return x;
};

const cases = [];
let states = 0;
const perFn = new Map();
const push = (c) => { cases.push(c); perFn.set(c.fn, (perFn.get(c.fn) ?? 0) + 1); };
for (const id of LANGS) {
    let st;
    try { st = projectInWorld(id)?.stateOf(id); } catch (e) { console.log(`  ${id}: ${e.message}`); continue; }
    if (!st?.entries) { console.log(`  ${id}: no state`); continue; }
    const sid = states++;
    const slim = { langId: st.langId, inventory: { consonants: st.inventory.consonants, vowels: st.inventory.vowels }, phonotactics: st.phonotactics, paradigm: st.paradigm, syntax: st.syntax, changeSet: st.changeSet ? { rules: st.changeSet.rules } : st.changeSet };
    const entries = pack(plain(st.entries));
    const histories = plain([...st.histories].filter(([k]) => st.entries.some((e) => e.id === k)));
    cases.push({ fn: '$state', args: [sid, pack(plain(slim)), entries, histories], out: null });
    // its colonies: the real ones (by the language the mother speaks in 1765) and made-up ones around its last edge
    const cs = st.changeSet ?? {};
    const name = st.node?.name ?? id;
    const real = COLONIES.filter((c) => (c.motherLanguage1765 ?? '').toLowerCase() === name.toLowerCase()).slice(0, 4)
        .map((c) => ({ name: c.colony, from: c.from, independence: c.independence ?? null }));
    const lo = Number.isFinite(cs.from) ? cs.from : 1000, hi = Number.isFinite(cs.to) ? cs.to : 1765;
    const made = [
        { name: 'before', from: lo - 50, independence: null },
        { name: 'early', from: lo + 10, independence: lo + 80 },
        { name: 'middle', from: Math.round((lo + hi) / 2), independence: Math.round((lo + hi) / 2) + 40 },
        { name: 'late', from: hi - 60, independence: null },
        { name: 'after', from: hi + 10, independence: null },
        { name: 'random', from: g.int(lo, hi), independence: g.pick([null, g.int(lo, hi + 50)]) },
    ];
    const live = st.entries.filter((e) => !e.retired && !e.paradigm && e.form?.length);
    const other = st.entries.filter((e) => e.retired || e.paradigm);
    for (const [k, colony] of [...real, ...made].entries()) {
        const seed = `parity-colonial|${id}|${colony.name}|${k}`;
        push(run('colonialVariety', [sid, colony, seed], () => C.colonialVariety(st, colony, seed)));
        if (k % 2 && k !== real.length) continue;
        const v = C.colonialVariety(st, colony, seed);
        const all = { ...v, lag: (cs.rules ?? []).map((r) => ({ id: r.id, label: r.label, year: r.year, missed: true })) };
        const ids = [...g.sample(live, 40), ...g.sample(other, 10)].map((e) => e.id);
        for (const [force, variety] of [[false, v], [true, all]]) {
            push(run('colonialForm', [sid, colony, seed, force, ids], () => ids.map((eid) => {
                const e = st.entries.find((x) => x.id === eid);
                return C.colonialForm(e, st.histories.get(eid), variety, st);
            })));
        }
    }
    console.log(`${id}: ${cases.length} cases so far`);
}
cases.unshift({ fn: '$tables', args: [phList], out: null });
push({ fn: 'tables', args: [], out: { COLONIAL_LAG: C.COLONIAL_LAG, NEW_LAND_COMPOUNDS: C.NEW_LAND_COMPOUNDS, NEW_LAND_TRANSFERS: C.NEW_LAND_TRANSFERS } });
console.log([...perFn].map(([f, n]) => `${f} ${n}`).join(', '));
write('colonial', cases);
process.exit(0);
