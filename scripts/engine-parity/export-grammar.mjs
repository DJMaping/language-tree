/**
 * Parity export for js/engine/morphology/{grammaticalisation,analogy,moods,evidentials,pronouns}.js and
 * js/engine/character.js (engine/README.md):
 *
 *   node --max-old-space-size=12000 scripts/engine-parity/export-grammar.mjs [module ...]   (default: all six)
 *
 * writes target/engine-parity/<module>.json. Real calls are recorded while eight families build (capture.mjs:
 * agglutinative casan, tonal iarevan, tonal isolating qai and carth, polysynthetic jathuan, lycroan, marame and
 * tyrnotean, whose evidentials are a past of their own). A call that takes an rng is replayed with a fresh derive()
 * stream and the stream's next draw after it (`after`). Every output is computed here from the plain copy of its
 * arguments, as the Rust side gets them, never taken from the recording (pronouns.js compares form arrays by
 * identity, which a plain copy does not keep). Then synthetic cases: each plan over a grid of spans, rates and seeds
 * on every recorded and final state, its events applied, hand-built event lists, every spec a proto can draw built.
 *
 * Lexicons, states and rulesets are written once per file (`$lex`, `$state`, `$rules`) and named by index. An output
 * lexicon is written entry by entry: the index of the input entry with the same id where the two are the same JSON,
 * else the entry in full (engine/src/parity/grammar.rs does the same).
 */
import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import { capture } from './capture.mjs';
import { plain } from './plain.mjs';

const ALL = ['grammaticalisation', 'analogy', 'moods', 'evidentials', 'pronouns', 'character'];
const want = new Set(process.argv.slice(2).filter((a) => !a.startsWith('--')));
const doing = (m) => !want.size || want.has(m);
const LANGS = ['casan', 'iarevan', 'qai', 'carth', 'jathuan', 'lycroan', 'marame', 'tyrnotean'];

const { calls, states } = await capture(
    ['morphology/grammaticalisation.js', 'morphology/analogy.js', 'morphology/moods.js', 'morphology/evidentials.js', 'morphology/pronouns.js', 'character.js'],
    LANGS, {
        planGrammaticalisation: 16, planCategoryLoss: 16, applyGrammaticalisation: 10, planLevellings: 16, applyLevellings: 8,
        buildMoodSystem: 20, planMoods: 16, applyMoods: 10, buildEvidentialSystem: 20, planEvidentials: 16, applyEvidentials: 10,
        buildPronounSystem: 20, planPronouns: 16, applyPronouns: 10, inferCharacter: 20, drawMoodSpec: 20, drawEvidentialSpec: 20, drawPronounSpec: 20,
        reduce: 300, analyseStem: 0, analyseStemRight: 0, commandCell: 0, prohibitiveForm: 0, moodValues: 0, evidentialValues: 0,
    }, 40);

const { derive } = await import('../../js/engine/rng.js');
const G = await import('../../js/engine/morphology/grammaticalisation.js');
const AN = await import('../../js/engine/morphology/analogy.js');
const MO = await import('../../js/engine/morphology/moods.js');
const EV = await import('../../js/engine/morphology/evidentials.js');
const PR = await import('../../js/engine/morphology/pronouns.js');
const CH = await import('../../js/engine/character.js');
const P = await import('../../js/engine/morphology/paradigm.js');

const recorded = (fn) => calls.get(fn) || [];
for (const [fn, list] of calls) console.log(`  recorded ${fn}: ${list.length}`);
const g = derive('parity', 'grammar', 'inputs');
const clone = (x) => (x == null ? x : JSON.parse(JSON.stringify(x)));

// ---------------------------------------------------------------------------------------------------------------
// Per-module case lists and registries
// ---------------------------------------------------------------------------------------------------------------
const out = {};
const regs = {};
const push = (mod, c) => (out[mod] ||= []).push(c);
const reg = (M) => (regs[M] ||= { lex: new Map(), lexes: [], state: new Map(), states: [], rules: new Map(), rulesets: [] });
const hash = (x) => crypto.createHash('sha1').update(JSON.stringify(x)).digest('hex');

/** A lexicon's index in module M (registering it): its entries as plain JSON. */
function lexOf(M, entries) {
    const r = reg(M);
    const p = plain(entries);
    const k = hash(p);
    if (!r.lex.has(k)) {
        r.lex.set(k, r.lexes.length);
        r.lexes.push(p);
        push(M, { fn: '$lex', args: [r.lexes.length - 1, p], out: null });
    }
    return r.lex.get(k);
}
const lexAt = (M, i) => regs[M].lexes[i];
/** A state's index (its lexicon, paradigm, phonotactics, syntax and langId). */
function stateOf(M, st) {
    const r = reg(M);
    const lx = lexOf(M, st.entries || []);
    const p = { lex: lx, paradigm: plain(st.paradigm ?? null), phonotactics: plain(st.phonotactics ?? null), syntax: plain(st.syntax ?? null) };
    if (st.langId !== undefined) p.langId = st.langId;
    const k = hash(p);
    if (!r.state.has(k)) {
        r.state.set(k, r.states.length);
        r.states.push(p);
        push(M, { fn: '$state', args: [r.states.length - 1, p], out: null });
    }
    return r.state.get(k);
}
/** The JS state for an index, as the plans read it. */
function stateAt(M, i) {
    const p = regs[M].states[i];
    const s = { entries: lexAt(M, p.lex), paradigm: clone(p.paradigm), phonotactics: p.phonotactics, syntax: p.syntax };
    if (p.langId !== undefined) s.langId = p.langId;
    return s;
}
function rulesOf(M, rules) {
    const r = reg(M);
    const p = plain(rules);
    const k = hash(p);
    if (!r.rules.has(k)) {
        r.rules.set(k, r.rulesets.length);
        r.rulesets.push(p);
        push(M, { fn: '$rules', args: [r.rulesets.length - 1, p], out: null });
    }
    return r.rules.get(k);
}
const rulesAt = (M, i) => regs[M].rulesets[i];

/** An output lexicon against its input. */
function enc(input, list) {
    const byId = new Map();
    input.forEach((e, i) => { if (!byId.has(e.id)) byId.set(e.id, i); });
    return list.map((e) => {
        const i = byId.get(e.id);
        if (i !== undefined && (input[i] === e || JSON.stringify(input[i]) === JSON.stringify(e))) return i;
        return plain(e);
    });
}
function run(fn, args, f) {
    try { return { fn, args: plain(args), out: plain(f(...args)) }; } catch (e) { return { fn, args: plain(args), out: { $throw: e.message } }; }
}
/** A case with an rng: the stream from the last argument, and its next draw after the call. */
const runR = (fn, args, seed, f) => run(fn, [...args, seed], (...a) => { const rng = derive(...a[a.length - 1]); const r = f(rng, ...a.slice(0, -1)); return { out: r, after: rng.next() }; });

let seedN = 0;
const seed = (M, fn) => ['parity', M, fn, String(seedN++)];
const GRID = [[0, 1000, 1], [100, 100, 1], [-500, 1500, 3], [0, 3000, 8], [200, 700, 0.5], [0, 2000, 15]];
const finals = LANGS.map((id) => states.get(id)).filter(Boolean);
const verbClasses = (st) => Object.entries(st.paradigm?.classes || {}).filter(([, c]) => c.pos === 'v').map(([k]) => k);
const pickN = (list, n) => (list.length <= n ? list : list.filter((_, i) => i % Math.ceil(list.length / n) === 0));

// ---------------------------------------------------------------------------------------------------------------
// grammaticalisation
// ---------------------------------------------------------------------------------------------------------------
if (doing('grammaticalisation')) {
    const M = 'grammaticalisation';
    push(M, run('CLINES', [], () => G.CLINES));
    for (const c of recorded('reduce')) push(M, run('reduce', c.args, G.reduce));
    for (const st of finals) {
        for (const e of st.entries.filter((x) => x.form?.length).slice(0, 120)) {
            for (const pos of ['prefix', 'suffix']) push(M, run('reduce', [e.form, st.phonotactics, pos], G.reduce));
        }
        push(M, run('affixPosition', [st.phonotactics], G.affixPosition));
        push(M, run('affixPosition', [{ ...st.phonotactics, stress: { rule: 'initial' } }], G.affixPosition));
    }
    push(M, run('affixPosition', [null], G.affixPosition));
    const planStates = [...recorded('planGrammaticalisation').map((c) => c.args[0]), ...finals];
    const lossPairs = recorded('planCategoryLoss').map((c) => [c.args[0], c.args[1], c.args[3] || {}]);
    for (const st of planStates) {
        const k = stateOf(M, st);
        for (const axis of ['verbal', 'nominal']) push(M, run('positionFor', [k, axis], (i, ax) => G.positionFor(stateAt(M, i), ax)));
        for (const [from, to, rate] of GRID) {
            for (let s = 0; s < 3; s++) {
                const c = runR('planGrammaticalisation', [k, from, to, rate], seed(M, 'plan'), (rng, i, f, t, r) => G.planGrammaticalisation(stateAt(M, i), rng, { from: f, to: t, rate: r }));
                push(M, c);
                const evs = c.out?.out || [];
                if (evs.length || s === 0) {
                    const S = regs[M].states[k];
                    push(M, run('applyGrammaticalisation', [S.lex, evs, S.phonotactics, S.paradigm?.categories ?? null],
                        (l, ev, pt, cats) => { const input = lexAt(M, l); const r = G.applyGrammaticalisation(input, ev, { phonotactics: pt, paradigm: cats ? { categories: cats } : undefined }); return { entries: enc(input, r.entries), applied: r.applied, categories: r.categories }; }));
                    push(M, run('formatGrammaticalisation', [evs], G.formatGrammaticalisation));
                }
            }
        }
    }
    for (const [st, rules, o] of lossPairs) {
        const k = stateOf(M, st);
        const rk = rulesOf(M, rules);
        const grid = [[o.from, o.to, o.rate ?? 1, o.wear ?? 0], [0, 1000, 1, 0], [0, 2000, 4, 0.5], [0, 3000, 10, 1], [50, 50, 1, 0]];
        for (const [from, to, rate, wear] of grid) {
            for (let s = 0; s < 3; s++) {
                const c = runR('planCategoryLoss', [k, rk, from, to ?? null, rate, wear], seed(M, 'loss'),
                    (rng, i, ri, f, t, r, w) => G.planCategoryLoss(stateAt(M, i), rulesAt(M, ri), rng, { from: f, to: t ?? undefined, rate: r, wear: w }));
                push(M, c);
                const evs = c.out?.out || [];
                if (evs.length) {
                    const S = regs[M].states[k];
                    push(M, run('applyGrammaticalisation', [S.lex, evs, S.phonotactics, S.paradigm?.categories ?? null],
                        (l, ev, pt, cats) => { const input = lexAt(M, l); const r = G.applyGrammaticalisation(input, ev, { phonotactics: pt, paradigm: cats ? { categories: cats } : undefined }); return { entries: enc(input, r.entries), applied: r.applied, categories: r.categories }; }));
                    push(M, run('formatGrammaticalisation', [evs], G.formatGrammaticalisation));
                }
            }
        }
    }
    for (const c of recorded('applyGrammaticalisation')) {
        const [entries, evs, o] = c.args;
        const l = lexOf(M, entries);
        push(M, run('applyGrammaticalisation', [l, evs, o?.phonotactics ?? null, o?.paradigm?.categories ?? null],
            (li, ev, pt, cats) => { const input = lexAt(M, li); const r = G.applyGrammaticalisation(input, ev, { phonotactics: pt, paradigm: cats ? { categories: cats } : undefined }); return { entries: enc(input, r.entries), applied: r.applied, categories: r.categories }; }));
    }
}

// ---------------------------------------------------------------------------------------------------------------
// analogy
// ---------------------------------------------------------------------------------------------------------------
if (doing('analogy')) {
    const M = 'analogy';
    // the class tables of every final state
    for (const st of finals) {
        const classes = new Map();
        for (const e of st.entries) {
            if (!P.isParadigmEntry(e) || P.isMoodCellEntry(e)) continue;
            const { cls, cell } = P.parseCellId(e.id);
            if (!classes.has(cls)) classes.set(cls, new Map());
            classes.get(cls).set(cell, e);
        }
        for (const [, m] of classes) {
            const pairs = [...m];
            const slots = new Map();
            for (const [c, e] of pairs) { const sl = c.split('.')[0]; if (!slots.has(sl)) slots.set(sl, []); slots.get(sl).push([c, e]); }
            for (const q of [0.6, 0.4, 0.9]) {
                push(M, run('analyseStem', [pairs, q], (p, qq) => AN.analyseStem(new Map(p), { quorum: qq })));
                push(M, run('analyseStemRight', [pairs, q], (p, qq) => AN.analyseStemRight(new Map(p), { quorum: qq })));
                for (const [, sp] of slots) push(M, run('analyseStemRight', [sp, q], (p, qq) => AN.analyseStemRight(new Map(p), { quorum: qq })));
            }
            // a levelled-looking table: every cell given the first cell's stem with a wrong vowel in one
            if (pairs.length >= 3) {
                const bent = pairs.map(([c, e], i) => [c, i === 1 && e.form.length > 1 ? { ...e, form: [...e.form.slice(1), e.form[0]] } : e]);
                push(M, run('analyseStem', [bent, 0.6], (p, qq) => AN.analyseStem(new Map(p), { quorum: qq })));
                push(M, run('analyseStemRight', [bent, 0.6], (p, qq) => AN.analyseStemRight(new Map(p), { quorum: qq })));
            }
        }
    }
    const pairs = recorded('planLevellings').map((c) => [c.args[0], c.args[1], c.args[3] || {}]);
    const hist = (entries) => entries.filter((e) => P.isParadigmEntry(e)).map((e) => [e.id, { rootId: e.id, protoForm: e.ipa ?? '', protoStage: 'p', steps: [] }]);
    for (const [st, rules, o] of pairs) {
        const k = stateOf(M, st);
        const rk = rulesOf(M, rules);
        const grid = [[o.from, o.to, o.rate ?? 1], [0, 1000, 1], [0, 3000, 6], [0, 2000, 15], [10, 10, 1]];
        for (const [from, to, rate] of grid) {
            for (let s = 0; s < 3; s++) {
                const c = runR('planLevellings', [k, rk, from, to ?? null, rate], seed(M, 'plan'),
                    (rng, i, ri, f, t, r) => AN.planLevellings(stateAt(M, i), rulesAt(M, ri), rng, { from: f, to: t ?? undefined, rate: r }));
                push(M, c);
                const evs = c.out?.out || [];
                push(M, run('formatLevellings', [evs], AN.formatLevellings));
                if (!evs.length && s) continue;
                const S = regs[M].states[k];
                const input = lexAt(M, S.lex);
                // applied to the parent's own lexicon (no sound change between), with and without histories
                for (const h of [hist(input), null]) {
                    push(M, run('applyLevellings', [S.lex, evs, h, 'stage-x'], (l, ev, hh, sid) => {
                        const inp = lexAt(M, l);
                        const hs = hh ? new Map(clone(hh)) : undefined;
                        const lens = new Map([...(hs || [])].map(([id, x]) => [id, x.steps.length]));
                        const r = AN.applyLevellings(inp, ev, { histories: hs, stageId: sid });
                        return { entries: enc(inp, r.entries), applied: r.applied, histories: [...(hs || [])].filter(([id, x]) => x.steps.length > lens.get(id)).map(([id, x]) => [id, x.steps.slice(lens.get(id))]) };
                    }));
                }
            }
        }
    }
    for (const c of recorded('applyLevellings')) {
        const [entries, evs, o] = c.args;
        const l = lexOf(M, entries);
        const ids = new Set(entries.filter((e) => P.isParadigmEntry(e)).map((e) => e.id));
        const h = o?.histories ? o.histories.filter(([id]) => ids.has(id)) : null;
        push(M, run('applyLevellings', [l, evs, h, o?.stageId ?? null], (li, ev, hh, sid) => {
            const inp = lexAt(M, li);
            const hs = hh ? new Map(clone(hh)) : undefined;
            const lens = new Map([...(hs || [])].map(([id, x]) => [id, x.steps.length]));
            const r = AN.applyLevellings(inp, ev, { histories: hs, stageId: sid ?? undefined });
            return { entries: enc(inp, r.entries), applied: r.applied, histories: [...(hs || [])].filter(([id, x]) => x.steps.length > lens.get(id)).map(([id, x]) => [id, x.steps.slice(lens.get(id))]) };
        }));
        push(M, run('formatLevellings', [evs], AN.formatLevellings));
    }
}

// ---------------------------------------------------------------------------------------------------------------
// moods
// ---------------------------------------------------------------------------------------------------------------
const TYPES = ['isolating', 'agglutinative', 'fusional', 'polysynthetic', undefined];
const ORDERS = ['SOV', 'SVO', 'VSO', 'VOS', 'OVS', 'OSV', undefined];
const buildArgs = (fn) => recorded(fn).map((c) => ({ pools: c.args[3]?.pools, morphs: c.args[3]?.morphs ?? null, headFinal: c.args[3]?.headFinal }));

if (doing('moods')) {
    const M = 'moods';
    push(M, run('tables', [], () => ({ PROHIBITIVE_SOURCES: MO.PROHIBITIVE_SOURCES, HORTATIVE_SOURCES: MO.HORTATIVE_SOURCES, IMPERATIVE_VALUES: MO.IMPERATIVE_VALUES, PROHIBITIVE_VALUES: MO.PROHIBITIVE_VALUES })));
    for (const c of recorded('drawMoodSpec')) push(M, runR('drawMoodSpec', [c.args[1]?.type ?? null, c.args[1]?.order ?? null, c.args[2] ?? {}], seed(M, 'spec'), (rng, t, o, d) => MO.drawMoodSpec(rng, { type: t ?? undefined, order: o ?? undefined }, d)));
    const DECL = [{}, { imperative: 'both' }, { imperative: 'none', irrealis: 'optative' }, { prohibitive: 'SS' }, { prohibitive: 'SN', irrealis: 'subjunctive' }, { imperative: '2pl', irrealis: 'hortative' }, { imperative: 'bogus', irrealis: 'none' }, { imperative: 'number-neutral', prohibitive: null }];
    for (const t of TYPES) for (const o of ORDERS) for (const d of DECL) for (let s = 0; s < 3; s++) {
        push(M, runR('drawMoodSpec', [t ?? null, o ?? null, d], seed(M, 'spec'), (rng, tt, oo, dd) => MO.drawMoodSpec(rng, { type: tt ?? undefined, order: oo ?? undefined }, dd)));
    }
    for (const x of [null, {}, { sg: 'own', pl: 'own' }, { sg: 'own', pl: 'sg' }, { sg: 'own', pl: 'indicative' }, { sg: 'indicative', pl: 'own' }, { sg: 'irrealis', pl: 'irrealis' }]) push(M, run('imperativeState', [x], MO.imperativeState));
    for (const x of [null, {}, { verb: 'imperative', neg: 'normal' }, { verb: 'irrealis', neg: 'particle' }, { verb: 'bare', neg: 'normal' }, { verb: null, neg: 'retained' }]) push(M, run('prohibitiveState', [x], MO.prohibitiveState));
    for (const x of [null, {}, { series: 'OPT' }, { series: 'SBJV', hortative: 'x' }, { series: null, hortative: 'mood:HORT:x' }, { hortative: null }]) push(M, run('irrealisState', [x], MO.irrealisState));
    for (const cats of [null, {}, { type: 'isolating' }, { type: 'fusional' }]) for (const syn of [null, { headFinal: true }, { headFinal: false }]) push(M, run('moodClass', [cats, syn], MO.moodClass));

    // the proto's build, as recorded and over every spec
    const bargs = buildArgs('buildMoodSystem');
    const doBuild = (l, para, spec, pools, pt, type, morphs, sd) => runR('buildMoodSystem', [l, para, spec, pools, pt, type ?? null, morphs], sd,
        (rng, li, pa, sp, po, ptt, ty, mo) => { const input = lexAt(M, li); const p = clone(pa); const r = MO.buildMoodSystem(input, p, sp, { pools: po, phonotactics: ptt, type: ty ?? undefined, morphs: mo ?? undefined, rng }); return { entries: enc(input, r.entries), system: r.system, paradigm: p ?? null }; });
    for (const c of recorded('buildMoodSystem')) {
        const [entries, paradigm, spec, o] = c.args;
        push(M, doBuild(lexOf(M, entries), paradigm, spec, o.pools, o.phonotactics, o.type, o.morphs ?? null, seed(M, 'build')));
    }
    const built = [];
    finals.forEach((st, i) => {
        const b = bargs[i % Math.max(1, bargs.length)];
        if (!b) return;
        const l = lexOf(M, st.entries);
        for (const imp of ['B', 'N', 'S', 'P', 'Z']) for (const proh of ['NN', 'NS', 'SN', 'SS']) for (const irr of ['none', 'H', 'O', 'J']) {
            if (g.bool(0.6)) continue;
            const spec = { imperative: imp, prohibitive: proh, irrealis: irr };
            const type = g.bool(0.2) ? 'isolating' : st.paradigm?.categories?.type;
            const c = doBuild(l, st.paradigm, spec, b.pools, st.phonotactics, type, g.bool(0.5) ? b.morphs : null, seed(M, 'build'));
            push(M, c);
            if (g.bool(0.25) && c.out?.out?.system) built.push([st, c.out.out, l]);
        }
    });
    // states: recorded plans, finals, and a few rebuilt with a new mood system
    const planStates = [...recorded('planMoods').map((c) => c.args[0]), ...finals];
    for (const [st, r, l] of built.slice(0, 24)) {
        const input = lexAt(M, l);
        const entries = r.entries.map((x) => (typeof x === 'number' ? input[x] : x));
        planStates.push({ ...st, entries, paradigm: { ...r.paradigm, categories: { ...r.paradigm.categories, moods: r.system } } });
    }
    const replacements = recorded('planMoods').map((c) => c.args[2]?.replacements || []).filter((x) => x.length);
    const handmade = (st) => {
        const id = (gl) => st.entries.find((e) => e.gloss === gl && !e.paradigm)?.id ?? 'nope';
        return [
            [{ system: 'imperative', step: 'plural-levelled', year: 1 }, { system: 'imperative', step: 'plural-renewed', via: 'person', year: 2 }, { system: 'imperative', step: 'imp-levelled', via: 'irrealis', year: 3 },
                { system: 'imperative', step: 'imp-renewed', to: 'B', year: 4 }, { system: 'imperative', step: 'imp-renewed', to: 'P', year: 5 }, { system: 'imperative', step: 'bogus', year: 6 }],
            [{ system: 'prohibitive', step: 'proh-renewed', source: 'not+want', sourceIds: [id('not'), id('want')], year: 1 }, { system: 'prohibitive', step: 'proh-verb', to: 'SS', year: 2 },
                { system: 'prohibitive', step: 'proh-levelled', year: 3 }, { system: 'prohibitive', step: 'proh-retained', sourceId: id('not'), year: 4 }, { system: 'prohibitive', step: 'proh-renewed', source: 'stop', sourceIds: [id('stop')], year: 5 }],
            [{ system: 'irrealis', step: 'hort-rise', sourceId: id('give'), year: 1 }, { system: 'irrealis', step: 'irr-bond', year: 2, attested: 'x' }, { system: 'irrealis', step: 'irr-generalised', year: 3 },
                { system: 'irrealis', step: 'sbjv-lost', year: 4 }, { system: 'irrealis', step: 'sbjv-rise', sourceId: id('if'), year: 5 }, { system: 'irrealis', step: 'opt-lost', year: 6 }, { system: 'irrealis', step: 'hort-lost', year: 7 }],
            [{ system: 'bogus', step: 'x', year: 1 }],
        ];
    };
    const applyCase = (l, evs, pt, paradigm, cats) => run('applyMoods', [l, evs, pt, paradigm, cats], (li, ev, ptt, pa, ct) => {
        const input = lexAt(M, li); const r = MO.applyMoods(input, ev, { phonotactics: ptt, paradigm: pa ?? undefined, categories: ct ?? undefined });
        return { entries: enc(input, r.entries), applied: r.applied, made: r.made ?? [], categories: r.categories };
    });
    for (const st of planStates) {
        const k = stateOf(M, st);
        const S = regs[M].states[k];
        const cats = S.paradigm?.categories ?? null;
        for (const [from, to, rate] of GRID) {
            for (let s = 0; s < 2; s++) {
                const reps = s && replacements.length ? replacements[g.int(0, replacements.length - 1)] : (s ? [{ gloss: 'not', year: 400 }] : []);
                const c = runR('planMoods', [k, from, to, rate, reps], seed(M, 'plan'), (rng, i, f, t, r, rp) => MO.planMoods(stateAt(M, i), rng, { from: f, to: t, rate: r, replacements: rp }));
                push(M, c);
                const evs = c.out?.out || [];
                if (evs.length || !s) push(M, applyCase(S.lex, evs, S.phonotactics, S.paradigm, cats));
            }
        }
        for (const evs of handmade(st)) push(M, applyCase(S.lex, evs, S.phonotactics, S.paradigm, cats));
        // reading
        for (const cls of verbClasses(S)) {
            for (const addressee of ['SG', 'PL', null]) {
                for (const polite of [null, { person: '3SG' }, { person: '3PL' }, { person: '2PL' }]) {
                    push(M, run('commandCell', [k, cls, addressee, polite], (i, c, ad, po) => MO.commandCell(stateAt(M, i), c, { addressee: ad ?? undefined, polite: po })));
                    push(M, run('prohibitiveForm', [k, cls, addressee, polite], (i, c, ad, po) => MO.prohibitiveForm(stateAt(M, i), c, { addressee: ad ?? undefined, polite: po ?? undefined })));
                }
            }
            for (const p of ['1SG', '2SG', '3PL', 'X']) push(M, run('irrealisCell', [k, cls, p], (i, c, pp) => MO.irrealisCell(stateAt(M, i), c, pp)));
        }
        push(M, run('moodValues', [k], (i) => MO.moodValues(stateAt(M, i))));
        push(M, run('describeMoods', [cats], MO.describeMoods));
        for (const cell of ['IMP.2SG', 'IMP.2PL', 'IRR.3SG', 'IRR.1PL', 'PRS.1SG', 'PST.3PL']) push(M, run('cellLabel', [cats, cell], MO.cellLabel));
    }
    for (const c of recorded('applyMoods')) {
        const [entries, evs, o] = c.args;
        push(M, applyCase(lexOf(M, entries), evs, o?.phonotactics, o?.paradigm ?? null, o?.categories ?? null));
    }
    push(M, run('describeMoods', [null], MO.describeMoods));
    const pt0 = finals[0].phonotactics;
    for (const st of finals) {
        const srcs = st.entries.filter((e) => ['not', 'want', 'stop', 'give'].includes(e.gloss) && !e.paradigm).slice(0, 3);
        if (!srcs.length) continue;
        push(M, run('makeMoodWord', ['PROH', srcs[0].form, srcs, st.phonotactics, 300, 'att'], MO.makeMoodWord));
        push(M, run('makeMoodWord', ['HORT', srcs[srcs.length - 1].form, [srcs[srcs.length - 1]], pt0, null, ''], MO.makeMoodWord));
    }
}

// ---------------------------------------------------------------------------------------------------------------
// evidentials
// ---------------------------------------------------------------------------------------------------------------
if (doing('evidentials')) {
    const M = 'evidentials';
    push(M, run('tables', [], () => ({ EVIDENTIAL_SOURCES: EV.EVIDENTIAL_SOURCES, EVIDENTIAL_VALUES: EV.EVIDENTIAL_VALUES, CODING_VALUES: EV.CODING_VALUES })));
    for (const t of TYPES) for (const syn of [null, {}, { order: 'SVO' }, { order: 'SOV' }, { dominant: false }, { headFinal: true, order: 'SVO' }, { headFinal: false, order: 'OVS' }, { order: 'VSO', headFinal: null }]) {
        push(M, run('evidClass', [t ?? null, syn], (tt, s) => EV.evidClass(tt ?? undefined, s ?? undefined)));
    }
    for (const c of recorded('drawEvidentialSpec')) push(M, runR('drawEvidentialSpec', [c.args[1]?.type ?? null, c.args[1]?.order ?? null, c.args[2] ?? {}], seed(M, 'spec'), (rng, t, o, d) => EV.drawEvidentialSpec(rng, { type: t ?? undefined, order: o ?? undefined }, d)));
    const DECL = [{}, { evidentials: 'none' }, { evidentials: 'Ip' }, { evidentials: 'Da' }, { evidentials: 'X' }, { evidentials: 'It' }, { evidentials: 'bogus' }, { evidentials: 'Dp' }];
    for (const t of TYPES) for (const o of ORDERS) for (const d of DECL) for (let s = 0; s < 3; s++) {
        push(M, runR('drawEvidentialSpec', [t ?? null, o ?? null, d], seed(M, 'spec'), (rng, tt, oo, dd) => EV.drawEvidentialSpec(rng, { type: tt ?? undefined, order: oo ?? undefined }, dd)));
    }
    const bargs = buildArgs('buildEvidentialSystem');
    const doBuild = (l, para, spec, pools, pt, type, morphs, hf, sd) => runR('buildEvidentialSystem', [l, para, spec, pools, pt, type ?? null, morphs, hf ?? null], sd,
        (rng, li, pa, sp, po, ptt, ty, mo, h) => { const input = lexAt(M, li); const p = clone(pa); const r = EV.buildEvidentialSystem(input, p, sp, { pools: po, phonotactics: ptt, type: ty ?? undefined, morphs: mo ?? undefined, headFinal: h ?? undefined, rng }); return { entries: enc(input, r.entries), system: r.system, paradigm: p ?? null }; });
    for (const c of recorded('buildEvidentialSystem')) {
        const [entries, paradigm, spec, o] = c.args;
        push(M, doBuild(lexOf(M, entries), paradigm, spec, o.pools, o.phonotactics, o.type, o.morphs ?? null, o.headFinal, seed(M, 'build')));
    }
    const SPECS = [null, { state: '0', terms: [] }, { state: 'Ip', terms: ['REP'] }, { state: 'Ip', terms: ['INFR'] }, { state: 'Ia', terms: ['REP', 'INFR'] }, { state: 'Im', terms: [] },
        { state: 'It', terms: [] }, { state: 'Dp', terms: ['DIR', 'REP'] }, { state: 'Da', terms: ['DIR', 'REP', 'INFR'] }, { state: 'Dt', terms: [] }, { state: 'X', terms: [] }, { state: 'Da', terms: ['DIR', 'INFR'] }];
    const built = [];
    finals.forEach((st, i) => {
        const b = bargs[i % Math.max(1, bargs.length)];
        if (!b) return;
        const l = lexOf(M, st.entries);
        for (const spec of SPECS) for (let s = 0; s < 2; s++) {
            const type = s && g.bool(0.3) ? 'isolating' : st.paradigm?.categories?.type;
            let para = st.paradigm;
            if (spec?.state === 'Im' && s) para = { ...para, categories: { ...para.categories, moods: { ...(para.categories.moods || {}), irrealis: { series: 'SBJV', hortative: null } } } };
            const c = doBuild(l, para, spec, b.pools, st.phonotactics, type, s ? b.morphs : null, s ? g.bool(0.5) : null, seed(M, 'build'));
            push(M, c);
            if (c.out?.out?.system) built.push([st, c.out.out, l]);
        }
    });
    const planStates = [...recorded('planEvidentials').map((c) => c.args[0]), ...finals];
    for (const [st, r, l] of built.filter((_, i) => i % 2 === 0).slice(0, 30)) {
        const input = lexAt(M, l);
        const entries = r.entries.map((x) => (typeof x === 'number' ? input[x] : x));
        planStates.push({ ...st, entries, paradigm: { ...r.paradigm, categories: { ...r.paradigm.categories, evidentials: r.system } } });
    }
    const pendings = recorded('planEvidentials').map((c) => c.args[2]?.pending || []).filter((x) => x.length);
    const applyCase = (l, evs, pt, cats, syn) => run('applyEvidentials', [l, evs, pt, cats, syn], (li, ev, ptt, ct, sy) => {
        const input = lexAt(M, li); const r = EV.applyEvidentials(input, ev, { phonotactics: ptt, categories: ct ?? undefined, syntax: sy ?? undefined });
        return { entries: enc(input, r.entries), applied: r.applied, made: r.made, categories: r.categories };
    });
    const handmade = [
        [{ step: 'rise', from: '0', to: 'Ip', term: 'REP', year: 1 }, { step: 'bond', from: 'Ip', to: 'Ia', year: 2 }, { step: 'dir-rise', from: 'Ia', to: 'Da', year: 3 }, { step: 'dir-lost', from: 'Da', to: 'Ia', year: 4 }, { step: 'lost', from: 'Ia', to: '0', year: 5 }],
        [{ step: 'reanalyse-perfect', from: '0', to: 'Dt', slot: 'PST', year: 1 }, { step: 'rise', from: 'Dt', to: 'X', year: 2 }, { step: 'lost', from: 'X', to: 'Dt', year: 3 }, { step: 'past-plain', from: 'Dt', to: '0', year: 4 }],
        [{ step: 'reanalyse-perfect', from: '0', to: 'It', slot: 'PRF', year: 1 }, { step: 'dir-rise', from: 'It', to: 'Dt', year: 2 }, { step: 'modal', from: 'Dt', to: 'Im', year: 3 }, { step: 'bond', from: '0', to: 'Ia', year: 4 }],
        [{ step: 'modal', from: '0', to: 'Im', year: 1 }, { step: 'lost', from: 'Im', to: '0', year: 2 }, { step: 'rise', from: '0', to: 'Ip', term: 'INFR', year: 3 }, { step: 'rise', from: '0', to: 'Ip', term: 'REP', year: 3 }, { step: 'dir-rise', from: 'Ip', to: 'Dp', year: 4 }, { step: 'bond', from: 'Dp', to: 'Da', year: 5 }, { step: 'bogus', from: 'Da', year: 6 }],
    ];
    for (const st of planStates) {
        const k = stateOf(M, st);
        const S = regs[M].states[k];
        const cats = S.paradigm?.categories ?? null;
        for (const [from, to, rate] of GRID) {
            for (let s = 0; s < 2; s++) {
                const pend = s && pendings.length ? pendings[g.int(0, pendings.length - 1)] : (s ? [{ cell: 'PRF', year: from + 100 }] : []);
                const c = runR('planEvidentials', [k, from, to, rate, pend], seed(M, 'plan'), (rng, i, f, t, r, pd) => EV.planEvidentials(stateAt(M, i), rng, { from: f, to: t, rate: r, pending: pd }));
                push(M, c);
                const evs = c.out?.out || [];
                if (evs.length || !s) push(M, applyCase(S.lex, evs, S.phonotactics, cats, S.syntax));
            }
        }
        for (const evs of handmade) {
            push(M, applyCase(S.lex, evs, S.phonotactics, cats, S.syntax));
            if (cats) push(M, applyCase(S.lex, evs, S.phonotactics, { ...cats, moods: { irrealis: { series: 'SBJV' } } }, { polar: 'particle-initial' }));
        }
        push(M, run('evidentialValues', [k], (i) => EV.evidentialValues(stateAt(M, i))));
        push(M, run('describeEvidentials', [cats], EV.describeEvidentials));
        push(M, run('evidentialState', [cats?.evidentials ?? null], EV.evidentialState));
        for (const w of ['reported', 'inferred', 'seen', 'bogus']) push(M, run('chooseTerm', [cats, w], EV.chooseTerm));
    }
    for (const c of recorded('applyEvidentials')) {
        const [entries, evs, o] = c.args;
        push(M, applyCase(lexOf(M, entries), evs, o?.phonotactics, o?.categories ?? null, o?.syntax ?? null));
    }
    for (const x of [null, {}, { terms: {} }, { terms: { REP: { coding: 'tense' }, INFR: { coding: 'affix' } } }, { terms: { DIR: { coding: 'particle' } } }]) push(M, run('evidentialState', [x], EV.evidentialState));
    push(M, run('describeEvidentials', [null], EV.describeEvidentials));
    push(M, run('chooseTerm', [null, 'seen'], EV.chooseTerm));
    for (const st of finals) {
        const srcs = st.entries.filter((e) => ['say', 'seem', 'see', 'think'].includes(e.gloss) && !e.paradigm).slice(0, 3);
        for (const src of srcs) for (const term of ['REP', 'INFR', 'DIR']) for (const bound of [null, 'prefix', 'suffix']) {
            push(M, run('makeMarker', [term, src, st.phonotactics, bound, bound ? 250 : null], (t, so, pt, b, y) => EV.makeMarker(t, so, pt, { bound: b, year: y })));
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// pronouns
// ---------------------------------------------------------------------------------------------------------------
if (doing('pronouns')) {
    const M = 'pronouns';
    push(M, run('tables', [], () => ({ POLITE_STRATEGIES: PR.POLITE_STRATEGIES, SUBJECT_HOSTS: PR.SUBJECT_HOSTS })));
    const pickDecl = (d) => { const o = {}; for (const k of ['clusivity', 'polite']) if (d && k in d && d[k] !== undefined) o[k] = d[k]; return o; };
    for (const c of recorded('drawPronounSpec')) push(M, runR('drawPronounSpec', [pickDecl(c.args[1])], seed(M, 'spec'), (rng, d) => PR.drawPronounSpec(rng, d)));
    const DECL = [{}, { clusivity: true }, { clusivity: false }, { clusivity: null }, { polite: 'none' }, { polite: null }, { polite: 'noun' }, { polite: 'she', clusivity: true }, { polite: 'they' }];
    for (const d of DECL) for (let s = 0; s < 40; s++) push(M, runR('drawPronounSpec', [d], seed(M, 'spec'), (rng, dd) => PR.drawPronounSpec(rng, dd)));
    const doBuild = (l, spec, sd) => runR('buildPronounSystem', [l, spec], sd, (rng, li, sp) => { const input = lexAt(M, li); const r = PR.buildPronounSystem(input, sp, rng); return { entries: enc(input, r.entries), system: r.system }; });
    for (const c of recorded('buildPronounSystem')) push(M, doBuild(lexOf(M, c.args[0]), c.args[1] ?? null, seed(M, 'build')));
    const SPECS = [null, { clusivity: true, polite: null }, { clusivity: false, polite: 'plural' }, { clusivity: true, polite: 'noun' }, { clusivity: false, polite: 'they' }, { clusivity: false, polite: 'she' }];
    for (const st of finals) {
        const l = lexOf(M, st.entries);
        for (const spec of SPECS) for (let s = 0; s < 3; s++) push(M, doBuild(l, spec, seed(M, 'build')));
        // the respect nouns gone: 'noun' falls back to the plural
        const noNouns = st.entries.filter((e) => !['lord', 'honour', 'elder', 'teacher', 'chief', 'guest'].includes(e.gloss));
        push(M, doBuild(lexOf(M, noNouns), { clusivity: true, polite: 'noun' }, seed(M, 'build')));
        for (const position of ['prefix', 'suffix']) {
            push(M, run('fuseSubject', [l, { position, year: 500, attested: 'a' }, st.phonotactics], (li, o, pt) => {
                const input = lexAt(M, li); const r = PR.fuseSubject(input, o, pt); return r && { entries: enc(input, r.entries), changed: r.changed, made: r.made };
            }));
        }
        // a lexicon without verb cells, so a class gets a present of six
        const bare = st.entries.filter((e) => !(P.isParadigmEntry(e) && e.id.split(':')[1]?.[0] === 'v'));
        const lb = lexOf(M, bare);
        push(M, run('fuseSubject', [lb, { position: 'prefix', year: 7 }, st.phonotactics], (li, o, pt) => {
            const input = lexAt(M, li); const r = PR.fuseSubject(input, o, pt); return r && { entries: enc(input, r.entries), changed: r.changed, made: r.made };
        }));
    }
    const planStates = [...recorded('planPronouns').map((c) => c.args[0]), ...finals];
    const applyCase = (l, evs, pt, cats) => run('applyPronouns', [l, evs, pt, cats], (li, ev, ptt, ct) => {
        const input = lexAt(M, li); const r = PR.applyPronouns(input, ev, { phonotactics: ptt, categories: ct ?? undefined });
        return { entries: enc(input, r.entries), applied: r.applied, changed: r.changed, made: r.made, categories: r.categories };
    });
    const handmade = (st) => {
        const id = (gl) => st.entries.find((e) => e.gloss === gl && !e.paradigm)?.id ?? 'nope';
        return [
            [{ step: 'polite-rise', strategy: 'plural', sourceGloss: 'you (pl)', year: 1 }, { step: 'polite-generalised', year: 2 }, { step: 'polite-rise', strategy: 'noun', sourceId: id('lord'), sourceGloss: 'lord', year: 3 }, { step: 'polite-dropped', year: 4 }],
            [{ step: 'inclusive-rise', year: 1 }, { step: 'inclusive-lost', keep: 'inclusive', year: 2 }, { step: 'inclusive-rise', year: 3 }, { step: 'inclusive-lost', keep: 'exclusive', year: 4 }],
            [{ step: 'subject-affix', position: 'prefix', year: 1 }, { step: 'subject-clitic', host: 'verb', year: 2 }, { step: 'subject-free', year: 3 }, { step: 'subject-clitic', host: 'aux', year: 4 }, { step: 'subject-affix', position: 'suffix', year: 5, attested: 'q' }],
            [{ step: 'polite-rise', strategy: 'they', year: 1 }, { step: 'polite-rise', strategy: 'she', year: 2 }, { step: 'bogus', year: 3 }],
        ];
    };
    for (const st of planStates) {
        const k = stateOf(M, st);
        const S = regs[M].states[k];
        const cats = S.paradigm?.categories ?? null;
        for (const [from, to, rate] of GRID) {
            for (let s = 0; s < 3; s++) {
                const c = runR('planPronouns', [k, from, to, rate], seed(M, 'plan'), (rng, i, f, t, r) => PR.planPronouns(stateAt(M, i), rng, { from: f, to: t, rate: r }));
                push(M, c);
                const evs = c.out?.out || [];
                if (evs.length || !s) push(M, applyCase(S.lex, evs, S.phonotactics, cats));
            }
        }
        const variants = cats ? [cats, { ...cats, pronouns: { clusivity: true, polite: { strategy: 'plural', person: '2PL' }, subject: { stage: 'clitic', host: 'verb' } } }, { ...cats, type: 'isolating', persons: [], tenses: [], pronouns: { clusivity: false, polite: null, subject: { stage: 'clitic', host: 'second' } } }] : [null];
        for (const v of variants) for (const evs of handmade(st)) push(M, applyCase(S.lex, evs, S.phonotactics, v));
        push(M, run('describePronouns', [cats?.pronouns ?? null], PR.describePronouns));
        // a state whose clitics are pending, planned
        if (cats) {
            const ks = stateOf(M, { ...st, paradigm: { ...st.paradigm, categories: variants[1] } });
            for (const [from, to, rate] of GRID.slice(2)) push(M, runR('planPronouns', [ks, from, to, rate], seed(M, 'plan'), (rng, i, f, t, r) => PR.planPronouns(stateAt(M, i), rng, { from: f, to: t, rate: r })));
        }
    }
    for (const c of recorded('applyPronouns')) {
        const [entries, evs, o] = c.args;
        push(M, applyCase(lexOf(M, entries), evs, o?.phonotactics, o?.categories ?? null));
    }
    for (const sys of [null, { clusivity: true, polite: { strategy: 'noun', sourceGloss: 'lord' }, subject: { stage: 'clitic', host: 'aux' } }, { clusivity: false, polite: { strategy: 'they' }, subject: { stage: 'clitic', host: 'x' } }, { polite: { strategy: 'zzz' } }]) {
        push(M, run('describePronouns', [sys], PR.describePronouns));
    }
}

// ---------------------------------------------------------------------------------------------------------------
// character
// ---------------------------------------------------------------------------------------------------------------
if (doing('character')) {
    const M = 'character';
    push(M, run('tables', [], () => ({ CASE_RATES: Object.entries(CH.CASE_RATES), EXTRA_CASES: CH.EXTRA_CASES })));
    for (const c of recorded('inferCharacter')) push(M, runR('inferCharacter', [c.args[0] ?? null, c.args[2] ?? {}], seed(M, 'real'), (rng, p, d) => CH.inferCharacter(p ?? undefined, rng, d)));
    const profiles = recorded('inferCharacter').map((c) => c.args[0]).filter(Boolean);
    const SYL = [null, 0, 1, 1.2, 1.6, 1.61, 2, 2.4, 2.79, 2.8, 2.9, 2.99, 3, 3.4, 4.2];
    const V = (n, long) => Array.from({ length: n }, (_, i) => ({ ipa: 'aeiouəɛɔɨʉ'[i % 10] + (long && i % 2 ? 'ː' : '') }));
    const MORPH = [{}, { polite: null }, { polite: 'none' }, { clusivity: false }, { cases: [] }, { cases: ['NOM', 'ERG'] }, { tenses: ['PRS', 'PST'] }, { tenses: ['PRS'] },
        { personPosition: 'prefix' }, { gender: 'classes', genderCount: 6 }, { gender: 'sex2' }, { evidentials: 'none' }, { evidentials: 'X' }, { evidentials: 'It' }, { evidentials: 'Dt' },
        { evidentials: 'Ia' }, { type: 'bogus' }, { type: 'isolating' }, { type: 'polysynthetic' }, { type: 'fusional', alignment: 'erg-abs' }, { objectAgreement: false, agreement: 'absolutive' },
        { tensePosition: 'prefix', personPosition: 'prefix' }, { nounClassPrefix: false, gender: 'classes' }, { classifiers: 'obligatory' }, { definiteArticle: 'word', indefiniteArticle: null },
        { imperative: 'none', prohibitive: 'SS', irrealis: 'optative' }, { clusivity: true, polite: 'noun' }, { gender: null, genderCount: 5 }];
    const TOP = [{}, { stress: 'initial' }, { stress: 'final' }, { syntax: { order: 'VSO' } }, { syntax: { order: 'SOV', headFinal: true } }, { laryngeal: 'voicing' }, { vowelCount: 4 }, { vowelCount: null }, { stress: null, syntax: { order: null } }];
    let n = 0;
    for (const syl of SYL) {
        for (let i = 0; i < 60; i++) {
            const profile = syl === null && i % 3 === 0 ? null : { ...(profiles.length && i % 4 === 0 ? profiles[i % profiles.length] : {}), ...(syl === null ? {} : { meanSyllablesPerWord: syl }), ...(i % 5 === 1 ? { vowels: V(g.int(3, 9), i % 2 === 0) } : {}) };
            const top = TOP[i % TOP.length];
            const morph = MORPH[(i * 7 + n) % MORPH.length];
            const declared = { ...top, ...(i % 6 === 5 ? {} : { morphology: morph }) };
            push(M, runR('inferCharacter', [profile, declared], seed(M, 'syn'), (rng, p, d) => CH.inferCharacter(p ?? undefined, rng, d)));
            n++;
        }
    }
    for (const d of MORPH) for (const top of TOP) push(M, runR('inferCharacter', [{ meanSyllablesPerWord: 2.5 }, { ...top, morphology: d }], seed(M, 'grid'), (rng, p, dd) => CH.inferCharacter(p, rng, dd)));
}

// ---------------------------------------------------------------------------------------------------------------
// write: every phoneme once per file, {"$ph": i} in its place (engine/src/parity/mod.rs decodes and encodes)
// ---------------------------------------------------------------------------------------------------------------
function writeModule(m, cases) {
    const index = new Map(), list = [];
    const isPh = (x) => x && typeof x === 'object' && !Array.isArray(x) && typeof x.ipa === 'string' && (x.type === 'C' || x.type === 'V') && x.f && typeof x.f === 'object';
    const enc1 = (x) => {
        if (Array.isArray(x)) return x.map(enc1);
        if (isPh(x)) {
            const k = JSON.stringify(x);
            if (!index.has(k)) { index.set(k, list.length); list.push(x); }
            return { $ph: index.get(k) };
        }
        if (x && typeof x === 'object') { const o = {}; for (const [k, v] of Object.entries(x)) o[k] = enc1(v); return o; }
        return x;
    };
    const file = path.join('target/engine-parity', `${m}.json`);
    fs.mkdirSync(path.dirname(file), { recursive: true });
    const body = cases.map((c) => JSON.stringify({ fn: c.fn, args: enc1(c.args), out: enc1(c.out) }));
    const fd = fs.openSync(file, 'w');
    fs.writeSync(fd, `{"module":${JSON.stringify(m)},"phonemes":${JSON.stringify(list)},"cases":[`);
    body.forEach((c, i) => fs.writeSync(fd, (i ? ',' : '') + c));
    fs.writeSync(fd, ']}');
    fs.closeSync(fd);
    const real = cases.filter((c) => !c.fn.startsWith('$')).length;
    console.log(`${m}: ${real} cases (+${cases.length - real} registrations) -> ${file}`);
}
for (const m of ALL) if (doing(m) && out[m]) writeModule(m, out[m]);
