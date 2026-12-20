/**
 * Parity export for js/engine/lexicon/semantics.js: node scripts/engine-parity/export-semantics.mjs [out.json] [--lang a,b]
 * The tables and indices; validatePaths over concept lists; driftCount; planShifts and planWiderShifts on real
 * states at many spans and rates (with the next draw after each); applyShifts of what they plan plus odd events
 * (output: the entries that changed and those appended); falseFriends between sisters and between a state and
 * itself shifted; formatShifts.
 */
import * as S from '../../js/engine/lexicon/semantics.js';
import { conceptList } from '../../js/engine/lexicon/swadesh.js';
import { WIDER_SHIFTS } from '../../js/engine/lexicon/wider.js';
import { derive } from '../../js/engine/rng.js';
import { run, write, plain, YEAR } from './plain.mjs';
import { stateInWorld } from '../world.js';

const li = process.argv.indexOf('--lang');
const langs = li > 0 ? process.argv[li + 1].split(',') : ['casan', 'trian', 'old-dahen', 'marame', 'hyian', 'pifanobi'];
const g = derive('parity', 'semantics', 'inputs');
const cases = [];

cases.push({ fn: 'table:SHIFT_TYPES', args: [], out: S.SHIFT_TYPES });
cases.push({ fn: 'table:SHIFT_PATHS', args: [], out: S.SHIFT_PATHS });
cases.push({ fn: 'table:CATEGORY_CHANGING_PATHS', args: [], out: S.CATEGORY_CHANGING_PATHS });
cases.push({ fn: 'table:ALL_PATHS', args: [], out: S.ALL_PATHS });
cases.push({ fn: 'table:PATH_GLOSSES', args: [], out: [...S.PATH_GLOSSES] });

const concepts = conceptList(5000);
const glosses = [...new Set([...S.PATH_GLOSSES, ...concepts.map((c) => c.gloss), 'nope', ''])];
for (const x of glosses) {
    cases.push(run('shiftsFrom', [x], S.shiftsFrom));
    cases.push(run('shiftsInto', [x], S.shiftsInto));
}
for (let k = 0; k < 600; k++) {
    const p = g.bool(0.5) ? g.pick(S.ALL_PATHS) : null;
    const a = p ? p.from : g.pick(glosses), b = p && g.bool(0.8) ? p.to : g.pick(glosses);
    cases.push(run('shiftBetween', [a, b], S.shiftBetween));
}
for (const n of [0, 100, 207, 600, 900, 1400, 2380, 5000]) {
    const list = conceptList(n).map((c) => ({ gloss: c.gloss, pos: c.pos }));
    cases.push(run('validatePaths', [list], S.validatePaths));
    const odd = list.map((c) => (g.bool(0.05) ? { ...c, pos: g.pick(['n', 'v', 'adj', 'adp', 'pron']) } : c));
    cases.push(run('validatePaths', [odd], S.validatePaths));
}
for (let k = 0; k < 400; k++) {
    const args = [g.int(0, 3000), g.pick([0, 1, 50, 250, 333, 1000, 2500, -100, g.int(-500, 4000)]), g.pick([1, 0.5, 2, 1.37, 0, g.float(0, 3)])];
    if (k % 5 === 0) args.pop();
    cases.push(run('driftCount', args, S.driftCount));
}

const OPTS = () => {
    const from = g.int(-3000, 1500);
    const o = { from };
    if (g.bool(0.85)) o.to = from + g.pick([0, 50, 200, 450, 1000, 2000, g.int(1, 3000), -100]);
    if (g.bool(0.5)) o.rate = g.pick([0.5, 1, 1.5, 3, 0]);
    if (g.bool(0.15)) o.count = g.int(0, 12);
    return o;
};
const states = langs.map((id) => [id, stateInWorld(id, YEAR)]);
// (no function here reads a form: each keeps its first two phonemes, to keep the export small)
const strip = (e) => ({ ...e, form: e.form.slice(0, 2) });
const shifted = {};
for (const [id, st] of states) {
    const entries = st.entries.map(strip);
    // planShifts
    const optsList = Array.from({ length: 30 }, OPTS);
    const planned = [];
    const outs = optsList.map((o, k) => {
        const rng = derive('parity', 'semantics', id, k);
        try { const ev = S.planShifts({ entries }, rng, o); planned.push(...ev); return { events: ev, next: rng.next() }; } catch (e) { return { $throw: e.message }; }
    });
    cases.push({ fn: 'planShifts', args: plain([id, entries, optsList]), out: plain(outs) });
    // planWiderShifts (every path, and a subset)
    const wOpts = Array.from({ length: 20 }, OPTS);
    const wOuts = wOpts.map((o, k) => {
        const paths = k % 4 === 3 ? g.sample(WIDER_SHIFTS, 10) : WIDER_SHIFTS;
        const ev = S.planWiderShifts({ entries }, (key) => derive('parity', 'wider-shift', id, k, key), paths, o);
        planned.push(...ev);
        return { paths, events: ev };
    });
    cases.push({ fn: 'planWiderShifts', args: plain([id, entries, wOpts.map((o, k) => ({ ...o, paths: wOuts[k].paths }))]), out: plain(wOuts.map((x) => x.events)) });
    // applyShifts: the planned events (sorted by year), then odd ones
    const live = entries.filter((e) => !e.retired && !e.paradigm);
    const odd = [];
    for (let k = 0; k < 40; k++) {
        const e = g.pick(live), d = g.pick(entries);
        odd.push({ year: g.int(-2000, 1700), id: g.bool(0.9) ? e.id : 'nope', fromGloss: g.bool(0.85) ? e.gloss : 'zzz', toGloss: g.pick(glosses), type: 'metaphor', attested: 'x', displaced: g.pick([null, d.id, 'nope', e.id]), ...(g.bool(0.3) ? { wider: true } : {}) });
    }
    const events = [...planned].sort((x, y) => x.year - y.year);
    const lists = [events, odd, [...events, ...odd], [...odd, ...odd], []];
    const outs2 = lists.map((evs) => {
        const out = S.applyShifts(entries, evs);
        const changed = [];
        out.forEach((e, i) => { if (i >= entries.length || e !== entries[i]) changed.push([i, e]); });
        if (evs === events) shifted[id] = out;
        cases.push(run('formatShifts', [evs], S.formatShifts));
        return { len: out.length, changed };
    });
    cases.push({ fn: 'applyShifts', args: plain([entries, lists]), out: plain(outs2) });
}
cases.push(run('formatShifts', [null], S.formatShifts));

// falseFriends
const ff = (a, b, opts) => cases.push(run('falseFriends', [{ entries: a }, { entries: b }, opts], (x, y, o) => S.falseFriends(x, y, o)));
const ids = Object.keys(shifted);
for (let i = 0; i < ids.length; i++) {
    const base = states.find(([id]) => id === ids[i])[1].entries.map(strip);
    ff(base, shifted[ids[i]], undefined);
    ff(shifted[ids[i]], base, { limit: 5 });
    for (const j of [(i + 1) % ids.length]) if (i !== j) ff(shifted[ids[i]], shifted[ids[j]], g.bool(0.5) ? undefined : { limit: g.int(0, 400) });
}

write('semantics', cases, process.argv[2] && !process.argv[2].startsWith('--') ? process.argv[2] : undefined);
