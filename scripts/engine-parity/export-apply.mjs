/**
 * Parity export for js/engine/soundchange/apply.js (engine/README.md):
 *
 *   node --max-old-space-size=8000 scripts/engine-parity/export-apply.mjs [out.json] [--lang a,b,...]
 *
 * The real calls: every evolveLexicon the engine makes while the languages build (project.evolve on each edge and
 * each lifetime, lineageAtYear's truncated sets, planLevellings and planCategoryLoss projecting paradigm cells),
 * recorded through a module hook with their full arguments. Then synthetic cases on real lexicons and real edge
 * rules: evolveLexicon with loans dated into the ruleset, wider and retired words, rules built to merge words
 * (inhibition) and to empty them (the minimal word); evolveWord, trace, formatChangeLog, inventoryFromLexicon and
 * diffInventories.
 *
 * Compression (both sides do the same): forms are indices into one phoneme table; rules are indices into one rule
 * table; an input history keeps only the steps whose rule is in the call's ruleset (the only ones the output reads,
 * through stats.byRule) and its full length; an output history is its new steps only, an output entry its form,
 * ipa and key order.
 */
import module from 'node:module';
import fs from 'node:fs';
import { fileURLToPath } from 'node:url';
import { plain, write } from './plain.mjs';
import { Phonemes } from './pack.mjs';

const li = process.argv.indexOf('--lang');
const LANGS = li > 0 ? process.argv[li + 1].split(',') : ['casan', 'old-dahen', 'marame', 'hyian', 'duhmi'];
const CAP_LEX = 70;

const P = new Phonemes();
const ruleIndex = new Map();
const ruleList = [];
const ruleAt = (r) => {
    const k = JSON.stringify(plain(r));
    if (!ruleIndex.has(k)) { ruleIndex.set(k, ruleList.length); ruleList.push(JSON.parse(k)); }
    return ruleIndex.get(k);
};
const packEntry = (e) => { const p = plain(e); if (Array.isArray(e.form)) p.form = P.form(plain(e.form)); return p; };
/** An input history: the steps of this ruleset's rules, and how many there were in all. */
const packHistIn = (h, ruleIds) => { const p = plain(h); const n = p.steps.length; p.steps = p.steps.filter((s) => ruleIds.has(s.ruleId)); return [p, n]; };
/** An output history: its new steps, beyond the `n` it came in with. */
const packHistOut = (h, n) => { const p = plain(h); p.steps = p.steps.slice(n); return p; };
// (a key whose value is undefined is not written, as plain() drops it)
const packEntryOut = (e) => [P.form(plain(e.form)), e.ipa, Object.keys(e).filter((k) => e[k] !== undefined && typeof e[k] !== 'function').join(',')];

function lexCase(entries, rules, opts, out, origin) {
    const ruleIds = new Set(rules.map((r) => r.id));
    const hIn = new Map();
    const histories = [];
    const ids = new Set(entries.map((e) => e.id));
    for (const [id, h] of opts.histories || []) {
        if (!ids.has(id)) continue;
        const [p, n] = packHistIn(h, ruleIds);
        hIn.set(id, n);
        histories.push([id, p, n]);
    }
    const args = [entries.map(packEntry), rules.map(ruleAt), {
        ...(opts.phonotactics ? { phonotactics: plain(opts.phonotactics) } : {}),
        ...(opts.stageId !== undefined ? { stageId: opts.stageId } : {}),
        histories,
    }, origin];
    if (out.$throw) return { fn: 'evolveLexicon', args, out };
    return {
        fn: 'evolveLexicon', args,
        out: {
            entries: out.entries.map(packEntryOut),
            histories: [...out.histories].map(([id, h]) => [id, packHistOut(h, hIn.get(id) ?? 0)]),
            stats: plain(out.stats),
        },
    };
}

// ── the real calls, recorded while the languages build ──────────────────────────────────────────────────────
const cases = [];
let seenLex = 0;
globalThis.__applyRecord = (fn, a, call) => {
    if (fn !== 'evolveLexicon') return call();
    const i = seenLex++;
    const keep = cases.length < CAP_LEX && (i < CAP_LEX / 2 || i % 11 === 0);
    if (!keep) return call();
    // the inputs as they were before the call
    const entries = a[0].slice();
    const rules = a[1].slice();
    const opts = { ...(a[2] || {}) };
    const out = call();
    cases.push(lexCase(entries, rules, opts, out, 'real'));
    return out;
};
const wanted = (url) => !url.includes('?') && url.endsWith('/js/engine/soundchange/apply.js');
module.registerHooks({
    resolve(spec, ctx, next) {
        const r = next(spec, ctx);
        return wanted(r.url) ? { ...r, url: r.url + '?parity-wrap', shortCircuit: true } : r;
    },
    load(url, ctx, next) {
        if (!url.endsWith('?parity-wrap')) return next(url, ctx);
        const base = url.slice(0, -'?parity-wrap'.length);
        const src = fs.readFileSync(fileURLToPath(base), 'utf8');
        const fns = [...src.matchAll(/^export function (\w+)/gm)].map((m) => m[1]);
        let code = `import * as M from ${JSON.stringify(base + '?orig')};\nconst R = globalThis.__applyRecord;\n`;
        for (const f of fns) code += `export function ${f}(...a) { return R(${JSON.stringify(f)}, a, () => M.${f}(...a)); }\n`;
        return { format: 'module', source: code, shortCircuit: true };
    },
});
const world = await import('../world.js');
const states = [];
for (const id of LANGS) { states.push(world.stateInWorld(id)); states.push(world.stateInWorld(id, 1765)); } // no year: no loans; 1765: the language as the app has it, thousands of loans
const realCount = cases.length;
console.log(`${seenLex} evolveLexicon calls while building, ${realCount} recorded`);
globalThis.__applyRecord = (fn, a, call) => call();

// ── synthetic cases ─────────────────────────────────────────────────────────────────────────────────────────
const A = await import('../../js/engine/soundchange/apply.js?orig');
const R = await import('../../js/engine/soundchange/rule.js');
const { derive, hashString } = await import('../../js/engine/rng.js');
const { wordToIpa } = await import('../../js/engine/features.js');
const g = derive('parity', 'apply', 'inputs');

// the real edge rules, per language
const edgeRules = [];
for (const id of LANGS) {
    const p = world.projectInWorld(id);
    for (const k of Object.keys(p.serialise().edges || {})) {
        const cs = p.changeSetOf(k);
        if (cs?.rules?.length) edgeRules.push({ id: k, cs });
    }
}
console.log(`${edgeRules.length} edges`);

// rules made to merge words and to empty them
const V = { type: 'V' }, C = { type: 'C' };
const harsh = [
    { a: V, b: { empty: true }, env: { after: [{ boundary: '#' }] } },
    { a: C, b: { empty: true }, env: { after: [{ boundary: '#' }] } },
    { a: C, b: { empty: true }, env: { before: [{ boundary: '#' }] } },
    { a: { type: 'C', manner: 'stop' }, b: { delta: { voice: false } } },
    { a: { type: 'C' }, b: { delta: { place: 'alveolar' } }, env: { before: [V] } },
    { a: V, b: { set: 'a' }, env: { before: [C] } },
    { a: V, b: { delta: { height: 3, back: 2, round: false } }, env: { after: [C] }, probability: 0.7 },
    { a: { seq: [C, V] }, b: { empty: true }, env: { after: [{ boundary: '#' }] } },
    { a: { seq: [V, C] }, b: { empty: true }, env: { before: [{ boundary: '#' }] } },
    { a: V, b: { empty: true } },
    { a: C, b: { empty: true } },
    { a: { type: 'V', stress: 'unstressed' }, b: { empty: true } },
];
const harshRules = harsh.map((s, k) => R.makeRule({ id: `harsh-${k}`, year: k % 4 === 0 ? null : -500 + 300 * k, ...s }));

// branch coverage, read back from what the JS wrote (and from a mirror of its loop for the rest)
const hits = { blockedSame: 0, blockedOther: 0, mergerExempt: 0, wider: 0, nonCompeting: 0, enteredSkip: 0, minimalWord: 0, diffusion: 0 };
function mirror(entries, rules, phonotactics) {
    const { markStress } = PTmod;
    const words = entries.map((e) => ({ e, competes: !e.paradigm && !e.retired, form: phonotactics ? markStress(e.form, phonotactics) : e.form }));
    const pk = (f) => wordToIpa(f).replace(/[ˈˌ]/gu, '');
    const owners = new Map();
    const own = (k, pos, d) => { if (!owners.has(k)) owners.set(k, new Map()); const m = owners.get(k); m.set(pos, (m.get(pos) || 0) + d); };
    for (const w of words) if (w.competes && !w.e.wider) own(pk(w.form), w.e.pos, 1);
    for (const rule of rules) {
        const merger = !(rule.probability != null && rule.probability < 1) && (!rule.env || (!rule.env.before?.length && !rule.env.after?.length));
        for (const w of words) {
            if (w.e.enteredAt != null && rule.year != null && rule.year < w.e.enteredAt) { hits.enteredSkip++; continue; }
            const res = R.applyRule(w.form, rule, { rootId: w.e.id, rank: w.e.rank, domain: w.e.domain, pos: w.e.pos, diffusionKey: w.e.paradigm?.stem ?? w.e.id });
            if (res.applied) {
                if (!res.segments.length && w.form.length) { hits.minimalWord++; continue; }
                if (!w.competes) hits.nonCompeting++;
                if (w.competes) {
                    const from = pk(w.form), to = pk(res.segments);
                    if (to !== from && merger && owners.get(to)) hits.mergerExempt++;
                    const rivals = to !== from && !merger ? owners.get(to) : null;
                    if (rivals) {
                        const same = (rivals.get(w.e.pos) || 0) > 0;
                        const any = [...rivals.values()].some((n) => n > 0);
                        const p = same ? 0.6 : any ? 0.25 : 0;
                        if (p > 0 && (hashString(`inhibit|${rule.id}|${w.e.id}`) % 100000) / 100000 < p) { if (same) hits.blockedSame++; else hits.blockedOther++; continue; }
                    }
                    if (!w.e.wider) { own(from, w.e.pos, -1); own(to, w.e.pos, 1); } else hits.wider++;
                }
                w.form = res.segments;
            } else if (res.skipped === 'diffusion') hits.diffusion++;
        }
    }
}
const PTmod = await import('../../js/engine/phonology/phonotactics.js');

const runLex = (entries, rules, opts, origin) => {
    let out;
    try { out = A.evolveLexicon(entries, rules, opts); } catch (e) { out = { $throw: e.message }; }
    if (!out.$throw) try { mirror(entries, rules, opts.phonotactics); } catch { /* the JS threw too */ }
    cases.push(lexCase(entries, rules, opts, out, origin));
};

for (let k = 0; k < states.length; k++) {
    const st = states[k];
    const all = st.entries.filter((e) => e.form?.length);
    for (let rep = 0; rep < 6; rep++) {
        const edge = edgeRules[g.int(0, edgeRules.length - 1)];
        let entries = g.sample(all, rep < 2 ? 1500 : 400).map((e, i) => {
            const x = { ...e };
            if (i % 9 === 0) x.enteredAt = g.int(-1500, 1700);
            if (i % 13 === 0) x.wider = true;
            if (i % 17 === 0) x.retired = true;
            if (i % 29 === 0) delete x.enteredAt;
            return x;
        });
        let rules = rep % 3 === 2 ? [...edge.cs.rules, ...harshRules] : rep % 3 === 1 ? [...harshRules.slice(3, 7), ...edge.cs.rules] : edge.cs.rules;
        const histories = rep % 2 ? st.histories : new Map();
        runLex(entries, rules, { phonotactics: rep === 4 ? undefined : st.phonotactics, stageId: `syn-${k}-${rep}`, histories }, 'synthetic');
    }
    // the paradigm cells and the words one word apart, with harsh rules alone
    const cells = all.filter((e) => e.paradigm).slice(0, 600);
    if (cells.length) runLex(cells, harshRules, { phonotactics: st.phonotactics, stageId: `cells-${k}` }, 'cells');
    runLex(g.sample(all, 800), harshRules, { stageId: `harsh-${k}` }, 'harsh');
}
console.log('branch hits:', JSON.stringify(hits));
for (const [k, v] of Object.entries(hits)) if (!v) console.log(`  WARNING: no ${k}`);

// evolveWord: real words through real edges, with and without history, phonotactics and an arrival date
for (let n = 0; n < 1500; n++) {
    const st = states[n % states.length];
    const e = st.entries[g.int(0, st.entries.length - 1)];
    if (!e.form?.length) continue;
    const edge = edgeRules[g.int(0, edgeRules.length - 1)];
    const rules = n % 7 === 0 ? [...edge.cs.rules, ...harshRules] : edge.cs.rules;
    const h = n % 3 === 0 ? st.histories.get(e.id) : undefined;
    const ctx = { rootId: e.id, rank: n % 11 === 0 ? undefined : e.rank, domain: e.domain, pos: e.pos, stageId: `w-${n}`,
        ...(n % 2 ? { phonotactics: st.phonotactics } : {}), ...(h ? { history: h } : {}),
        ...(n % 5 === 0 ? { enteredAt: g.int(-1500, 1700) } : {}), ...(n % 4 === 0 ? { diffusionKey: `dk${n % 3}` } : {}) };
    const hn = h ? h.steps.length : 0;
    let out;
    try { const r = A.evolveWord(e.form, rules, ctx); out = { segments: P.form(plain(r.segments)), ipa: r.ipa, history: packHistOut(r.history, hn) }; } catch (err) { out = { $throw: err.message }; }
    const cctx = { ...ctx, ...(h ? { history: { ...plain(h), steps: [] } } : {}) };
    cases.push({ fn: 'evolveWord', args: [P.form(plain(e.form)), rules.map(ruleAt), plain(cctx)], out });
    if (n % 3 === 1) {
        let t;
        try { t = A.trace(e.form, rules, ctx); } catch (err) { t = { $throw: err.message }; }
        cases.push({ fn: 'trace', args: [P.form(plain(e.form)), rules.map(ruleAt), plain({ ...ctx, history: undefined })], out: t });
    }
}

// formatChangeLog: each edge with its stats from a real run, and without
for (const [i, { id, cs }] of edgeRules.entries()) {
    const st = states[i % states.length];
    const ev = A.evolveLexicon(st.entries.slice(0, 300), cs.rules, { phonotactics: st.phonotactics, stageId: id });
    const opts = i % 3 === 0 ? {} : i % 3 === 1 ? { from: cs.from, to: cs.to } : { from: cs.from };
    let out; try { out = A.formatChangeLog(cs.rules, ev.stats, opts); } catch (e) { out = { $throw: e.message }; }
    cases.push({ fn: 'formatChangeLog', args: [cs.rules.map(ruleAt), plain(ev.stats.byRule), plain(opts)], out });
    let out2; try { out2 = A.formatChangeLog(cs.rules, null, opts); } catch (e) { out2 = { $throw: e.message }; }
    cases.push({ fn: 'formatChangeLog', args: [cs.rules.map(ruleAt), null, plain(opts)], out: out2 });
}
cases.push({ fn: 'formatChangeLog', args: [harshRules.map(ruleAt), [['harsh-0', 0], ['harsh-1', 1], ['harsh-2', 7]], { from: -5, to: 3.5 }], out: A.formatChangeLog(harshRules, { byRule: new Map([['harsh-0', 0], ['harsh-1', 1], ['harsh-2', 7]]) }, { from: -5, to: 3.5 }) });

// the inventory a lexicon uses, and the difference between two
for (const st of states) {
    const before = A.inventoryFromLexicon(st.entries);
    const edge = edgeRules[g.int(0, edgeRules.length - 1)];
    const after = A.evolveLexicon(st.entries, edge.cs.rules, { phonotactics: st.phonotactics, stageId: 'x' }).entries;
    const inv = A.inventoryFromLexicon(after);
    cases.push({ fn: 'inventoryFromLexicon', args: [st.entries.map((e) => P.form(plain(e.form || [])))], out: plain(before) });
    cases.push({ fn: 'inventoryFromLexicon', args: [after.map((e) => P.form(plain(e.form)))], out: plain(inv) });
    cases.push({ fn: 'diffInventories', args: [plain(before), plain(inv)], out: plain(A.diffInventories(before, inv)) });
    cases.push({ fn: 'diffInventories', args: [plain(st.inventory), plain(inv)], out: plain(A.diffInventories(st.inventory, inv)) });
}

console.log(`${cases.length} cases (${realCount} real evolveLexicon), ${P.list.length} phonemes, ${ruleList.length} rules`);
const out = process.argv[2] && !process.argv[2].startsWith('--') ? process.argv[2] : 'target/engine-parity/apply.json';
fs.mkdirSync('target/engine-parity', { recursive: true });
fs.writeFileSync(out, JSON.stringify({ module: 'apply', cases: [{ fn: '$tables', args: [P.list, ruleList], out: null }, ...cases] }));
console.log(`apply: ${cases.length} cases -> ${out} (${(fs.statSync(out).size / 1e6).toFixed(0)} MB)`);
