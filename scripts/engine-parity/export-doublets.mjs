/**
 * Parity export for js/engine/lexicon/doublets.js and learned.js (modules doublets, learned):
 *   node scripts/engine-parity/export-doublets.mjs [--pairs recipient:donor,...]
 *
 * The world derives no foreign contact here (scripts/world.js gives these states no loans), so the loans are
 * made as contact.js makes them (`loan:<borrowingId>:<donor entry id>`, contact.js makeLoans' loan record) from a
 * sister's real words, plain, learned (markLearned), twice over, at known and unknown dates, some landing on the
 * native form, some with the donor's history; then findDoublets on the recipient's real entries and histories
 * with and without bornOf (the doc's birth years) and without histories; describeDoublet and formatDoublets of
 * every result; sourceRootOf and routeOf of every entry and of odd ids. learned: expandClassicalSource on every
 * family's config and tree and on varied specs; markLearned; dropAlreadyBorrowed.
 */
import fs from 'node:fs';
import * as D from '../../js/engine/lexicon/doublets.js';
import * as L from '../../js/engine/lexicon/learned.js';
import { derive } from '../../js/engine/rng.js';
import { run, write, plain } from './plain.mjs';
import { stateInWorld } from '../world.js';

const pi = process.argv.indexOf('--pairs');
const pairs = (pi > 0 ? process.argv[pi + 1] : 'trian:casan,casan:trian,old-dahen:old-dahen,duhmi:duhmi').split(',').map((p) => p.split(':'));
const g = derive('parity', 'doublets', 'inputs');
const doc = JSON.parse(fs.readFileSync('data/languages.json', 'utf8'));
const configs = JSON.parse(fs.readFileSync('data/lang-config.json', 'utf8'));
const born = Object.fromEntries(doc.languages.map((l) => [l.id, l.born]));
const bornOf = (id) => born[id] ?? null;
const slim = (e) => ({ ...e, form: e.form.slice(0, 1) });

const dc = [];
const lc = [];
const states = new Map();
const st = (id) => { if (!states.has(id)) states.set(id, stateInWorld(id)); return states.get(id); };

for (const [rid, did] of pairs) {
    const R = st(rid), Dn = st(did);
    const native = R.entries.filter((e) => !e.paradigm);
    const donorWords = Dn.entries.filter((e) => !e.paradigm);
    const loans = [];
    const histories = new Map(R.histories);
    const fromIds = [did, rid, 'nowhere', Dn.parentId ?? did];
    for (let b = 0; b < 8; b++) {
        const bid = g.pick([`b${b}`, `learned:${rid}:${g.int(0, 1700)}`, `map:${b}:x`]);
        const year = g.pick([g.int(-1500, 1765), g.int(-500, 1765), null, undefined]);
        const from = g.pick(fromIds);
        const borrowing = { id: bid, fromId: from, toId: rid, year, kind: g.pick(['loan', 'superstrate']), learned: g.bool(0.4) };
        let made = g.sample(donorWords, g.int(20, 120)).map((d) => {
            const e = { ...d, id: `loan:${bid}:${d.id}`, core: false, irregular: false, derivedFrom: null,
                loan: { from, borrowingId: bid, kind: borrowing.kind, strength: 1, ...(year !== undefined ? { year } : {}), label: 'x', donorForm: d.ipa, adapted: g.bool(0.5) } };
            if (g.bool(0.1)) e.ipa = native.find((n) => n.id === d.id)?.ipa ?? e.ipa;   // landed on the native form
            if (g.bool(0.05)) e.register = g.pick(['formal', 'vulgar', '']);
            if (g.bool(0.03)) delete e.loan.borrowingId;
            if (g.bool(0.3) && Dn.histories.get(d.id)) histories.set(e.id, Dn.histories.get(d.id));
            return e;
        });
        lc.push(run('markLearned', [made.map(slim), borrowing], L.markLearned));
        made = L.markLearned(made, borrowing);
        lc.push(run('dropAlreadyBorrowed', [made.map(slim), [...native.slice(0, 600), ...loans].map(slim), borrowing], L.dropAlreadyBorrowed));
        loans.push(...made);
    }
    const entries = [...R.entries.map(slim), ...loans.map(slim)];
    const hist = [...histories].filter(([id]) => entries.some((e) => e.id === id));
    for (const [withBorn, withHist] of [[true, true], [false, true], [true, false]]) {
        const state = { entries, histories: withHist ? new Map(hist) : undefined };
        const sets = D.findDoublets(state, withBorn ? { bornOf } : {});
        dc.push({ fn: 'findDoublets', args: plain([entries, withHist ? hist : null, withBorn ? born : null]), out: plain(sets) });
        for (const s of sets) dc.push(run('describeDoublet', [s], D.describeDoublet));
        for (const limit of [undefined, 0, 1, 3, 12, 1000]) dc.push(run('formatDoublets', [sets, limit === undefined ? undefined : { limit }], (x, o) => D.formatDoublets(x, o)));
    }
    for (const e of entries) {
        if (!e.loan && !g.bool(0.1)) continue;
        dc.push(run('sourceRootOf', [{ ...e, form: [] }], D.sourceRootOf));
        dc.push(run('routeOf', [{ ...e, form: [] }], D.routeOf));
    }
}
// the languages as the app has them (1765: thousands of real loans, with their own ids, kinds and years)
{
    for (const id of new Set(pairs.flat())) {
        const S = stateInWorld(id, 1765);
        const entries = S.entries.map(slim);
        const hist = [...S.histories].filter(([hid]) => S.entries.some((e) => e.id === hid));
        for (const [withBorn, withHist] of [[true, true], [false, true], [true, false]]) {
            const state = { entries, histories: withHist ? new Map(hist) : undefined };
            const sets = D.findDoublets(state, withBorn ? { bornOf } : {});
            dc.push({ fn: 'findDoublets', args: plain([entries, withHist ? hist : null, withBorn ? born : null]), out: plain(sets) });
            for (const s of sets.slice(0, 400)) dc.push(run('describeDoublet', [s], D.describeDoublet));
            for (const limit of [undefined, 3, 1000]) dc.push(run('formatDoublets', [sets, limit === undefined ? undefined : { limit }], (x, o) => D.formatDoublets(x, o)));
        }
        let n = 0;
        for (const e of entries) {
            if (!e.loan && !g.bool(0.03)) continue;
            if (n++ > 3000) break;
            dc.push(run('sourceRootOf', [{ ...e, form: [] }], D.sourceRootOf));
            dc.push(run('routeOf', [{ ...e, form: [] }], D.routeOf));
        }
        console.log(`${id}@1765: ${entries.filter((e) => e.loan).length} loans`);
    }
}
const odd = ['r0001', 'r12', 'r123x', 'r1234+AGENT', 'cmp:r0001+r0002', 'para:c:PST', 'loan:b1:r0001', 'loan:b1:', 'loan:learned:x:450:cmp:r0586+r0124', 'loan:a:b:c', 'loan:', 'x', 'R0001', 'r٠١٢٣', 'loan:b:para:x', ''];
const base = st(pairs[0][0]).entries[0];
for (const id of odd) for (const loan of [undefined, null, { borrowingId: 'b1' }, { borrowingId: 'learned:x' }, { learned: true, from: 'a', classicalSource: 'c', year: 3 }, { from: 'q' }, {}]) {
    const e = { ...base, form: [], id, ...(loan !== undefined ? { loan } : {}) };
    dc.push(run('sourceRootOf', [e], D.sourceRootOf));
    dc.push(run('routeOf', [e], D.routeOf));
}
dc.push(run('formatDoublets', [[]], (x) => D.formatDoublets(x)));
write('doublets', dc);

// learned
const rootOf = (l) => { let x = l; const by = new Map(doc.languages.map((y) => [y.id, y])); while (x.parentId && by.has(x.parentId)) x = by.get(x.parentId); return x.id; };
for (const [fam, cfg] of Object.entries(configs)) {
    if (fam.startsWith('_') || !cfg || typeof cfg !== 'object') continue;
    const tree = doc.languages.filter((l) => rootOf(l) === fam);
    lc.push(run('expandClassicalSource', [cfg, tree, { presentYear: 1765 }], L.expandClassicalSource));
    if (!tree.length) continue;
    for (let k = 0; k < 12; k++) {
        const src = g.pick(tree);
        const spec = { sourceId: g.bool(0.9) ? src.id : 'nope' };
        if (g.bool(0.5)) spec.from = g.pick([g.int(-2000, 1700), null]);
        if (g.bool(0.3)) spec.to = g.int(-500, 1900);
        if (g.bool(0.5)) spec.everyYears = g.pick([50, 100, 250, 333, 500, 1000, null]);
        if (g.bool(0.3)) spec.strength = g.pick([0.5, 2, null, 'x']);
        lc.push(run('expandClassicalSource', [{ classical: spec }, tree, g.bool(0.5) ? { presentYear: g.int(1000, 1900) } : {}], L.expandClassicalSource));
    }
}
lc.push(run('expandClassicalSource', [{}, doc.languages.slice(0, 5), {}], L.expandClassicalSource));
lc.push(run('expandClassicalSource', [{ classical: null }, doc.languages.slice(0, 5), {}], L.expandClassicalSource));
lc.push(run('markLearned', [[], null], L.markLearned));
lc.push(run('dropAlreadyBorrowed', [[], [], { learned: true }], L.dropAlreadyBorrowed));
write('learned', lc);
