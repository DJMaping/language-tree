/**
 * Parity export for js/engine/lexicon/{naming,numbase,colour,replacement,colexify}.js and
 * js/engine/morphology/irregular.js (engine/README.md):
 *
 *   node --max-old-space-size=12000 scripts/engine-parity/export-replacement.mjs [module ...]
 *
 * writes target/engine-parity/<module>.json for naming, numbase, colour, replacement, colexify, irregular. The real
 * calls the build makes into the last five are recorded while nine languages build (as export-lexicon.mjs does:
 * an rng is written as its seed label, a stream function as the label it prefixes) and re-run here on fresh
 * streams; a call that takes an rng also records that stream's next draw after it, so a missing or extra draw
 * shows. Synthetic cases on fixed seeds cover the rest. naming runs customsOf over the chart itself.
 *
 * Phonemes are written once per file (case 0 `$phonemes`, then `{"$ph": i}`). A lexicon a function returns is
 * written against its input: an entry whose JSON text is an input entry's is `{"$in": i}` (the first such), others
 * in full; the Rust side encodes its own output by the same rule.
 */
import module from 'node:module';
import fs from 'node:fs';
import { fileURLToPath } from 'node:url';
import { plain, write, YEAR } from './plain.mjs';

const ALL = ['naming', 'numbase', 'colour', 'replacement', 'colexify', 'irregular'];
const want = new Set(process.argv.slice(2).filter((a) => !a.startsWith('--')));
const doing = (m) => !want.size || want.has(m);
const LANGS = ['casan', 'old-dahen', 'qai', 'iarevan', 'marame', 'silans', 'tyrnotean', 'carth', 'lastnu'];

// ---------------------------------------------------------------------------------------------------------------
// Recording
// ---------------------------------------------------------------------------------------------------------------
const TARGETS = ['lexicon/numbase.js', 'lexicon/colour.js', 'lexicon/replacement.js', 'lexicon/colexify.js', 'morphology/irregular.js'];
const isRng = (x) => x && typeof x === 'object' && typeof x.next === 'function' && 'seedLabel' in x;
function probe(f) {
    const r = f('\u0001');
    const l = r.seedLabel;
    return l.endsWith('\u0000\u0001') ? { $stream: l.slice(0, -2) } : { $shared: l };
}
function snap(x) {
    if (typeof x === 'function') return probe(x);
    if (isRng(x)) return { seedLabel: x.seedLabel };
    if (x && typeof x === 'object' && !Array.isArray(x) && !(x instanceof Map) && !(x instanceof Set)) {
        const fns = Object.entries(x).filter(([, v]) => typeof v === 'function');
        if (fns.length && !('ipa' in x)) {
            const o = plain(x);
            for (const [k, v] of fns) if (k === 'streamFor' || k === 'rngFor') o[k] = probe(v);
            return o;
        }
    }
    return plain(x);
}
// the part of a state each planner reads
const slimState = (s) => (s && typeof s === 'object' && 'entries' in s ? { entries: s.entries, ...(s.paradigm ? { paradigm: s.paradigm } : {}) } : s);
const SHAPE = {
    planReplacements: (a) => [slimState(a[0]), ...a.slice(1)], planColexification: (a) => [slimState(a[0]), ...a.slice(1)],
    planColourGrowth: (a) => [slimState(a[0]), ...a.slice(1)], planBaseShift: (a) => [slimState(a[0]), ...a.slice(1)],
    planSuppletion: (a) => [slimState(a[0]), ...a.slice(1)],
};
const recorded = new Map();
const seenN = new Map();
const CAP = { affixShapes: 12, colourTerms: 40, numberBaseOf: 40, quinaryDigits: 30, colexValues: 40, hasSuppletion: 40, planReplacements: 16, applyReplacements: 16, colexifyProto: 10, colourStageProto: 10, composeDigits: 10, composeHundred: 10, markIrregulars: 10, applySuppletion: 16, renewIrregulars: 16, formatReplacements: 10 };
globalThis.__parityRecord = (fn, args, call) => {
    const i = seenN.get(fn) || 0;
    seenN.set(fn, i + 1);
    const cap = CAP[fn] ?? 40;
    const list = recorded.get(fn) || [];
    if (!(list.length < cap && (i < cap / 2 || i % 23 === 0))) return call();
    const entry = { fn, args: (SHAPE[fn] ? SHAPE[fn](args) : args).map(snap) };
    list.push(entry);
    recorded.set(fn, list);
    const out = call();
    entry.orig = JSON.stringify(plain(out));
    return out;
};
const wanted = (url) => !url.includes('?') && TARGETS.some((t) => url.endsWith('/js/engine/' + t));
module.registerHooks({
    resolve(spec, ctx, next) {
        const r = next(spec, ctx);
        return wanted(r.url) ? { ...r, url: r.url + '?parity-wrap', shortCircuit: true } : r;
    },
    load(url, ctx, next) {
        // the changeset cache (scripts/cs-cache.js) neither read nor written: every edge is planned afresh, so the
        // planners' real calls are made (and recorded), and nothing under data/ is touched
        if (url.endsWith('/scripts/cs-cache.js')) {
            return { format: 'module', shortCircuit: true, source: `import path from 'node:path';
export const CS_DIR = path.join(process.cwd(), 'target', 'engine-parity', 'no-cache');
export function readFamilyCache() { return { edges: {}, events: {} }; }
export function mergeFamilyCache() {}` };
        }
        if (!url.endsWith('?parity-wrap')) return next(url, ctx);
        const base = url.slice(0, -'?parity-wrap'.length);
        const src = fs.readFileSync(fileURLToPath(base), 'utf8');
        const fns = [...src.matchAll(/^export function (\w+)/gm)].map((m) => m[1]);
        const arrows = [...src.matchAll(/^export const (\w+) = \(/gm)].map((m) => m[1]);
        const consts = [...src.matchAll(/^export const (\w+)/gm)].map((m) => m[1]).filter((c) => !arrows.includes(c));
        let code = `import * as M from ${JSON.stringify(base + '?orig')};\nconst R = globalThis.__parityRecord;\n`;
        for (const f of [...fns, ...arrows]) code += `export function ${f}(...a) { return R(${JSON.stringify(f)}, a, () => M.${f}(...a)); }\n`;
        for (const c of consts) code += `export const ${c} = M.${c};\n`;
        if (/^export \{ isIrregularClass \}/m.test(src)) code += 'export const isIrregularClass = M.isIrregularClass;\n';
        return { format: 'module', source: code, shortCircuit: true };
    },
});

const world = await import('../world.js');
const states = new Map();
const t0 = Date.now();
for (const id of LANGS) states.set(id, world.stateInWorld(id, YEAR));
console.log(`built ${LANGS.length} languages in ${((Date.now() - t0) / 1000).toFixed(1)} s`);

const NB = await import('../../js/engine/lexicon/numbase.js?orig');
const CO = await import('../../js/engine/lexicon/colour.js?orig');
const RP = await import('../../js/engine/lexicon/replacement.js?orig');
const CX = await import('../../js/engine/lexicon/colexify.js?orig');
const IR = await import('../../js/engine/morphology/irregular.js?orig');
const NM = await import('../../js/engine/lexicon/naming.js');
const { buildModel } = await import('../../js/model.js');
const { derive } = await import('../../js/engine/rng.js');

// ---------------------------------------------------------------------------------------------------------------
// Phoneme table, lexicons against their input, argument revival
// ---------------------------------------------------------------------------------------------------------------
class Table {
    constructor() { this.index = new Map(); this.list = []; }
    at(p) { const k = JSON.stringify(p); if (!this.index.has(k)) { this.index.set(k, this.list.length); this.list.push(p); } return this.index.get(k); }
}
const isPh = (x) => x && typeof x === 'object' && !Array.isArray(x) && typeof x.ipa === 'string' && (x.type === 'C' || x.type === 'V') && x.f && typeof x.f === 'object';
function packPh(x, t) {
    if (Array.isArray(x)) return x.map((v) => packPh(v, t));
    if (x && typeof x === 'object') {
        if (isPh(x)) return { $ph: t.at(x) };
        const o = {};
        for (const [k, v] of Object.entries(x)) o[k] = packPh(v, t);
        return o;
    }
    return x;
}
/** A lexicon against its input: `{"$in": i}` for an entry whose text is input entry i's (the first). */
function against(out, input) {
    const idx = new Map();
    input.forEach((e, i) => { const k = JSON.stringify(plain(e)); if (!idx.has(k)) idx.set(k, i); });
    return out.map((e) => { const k = JSON.stringify(plain(e)); return idx.has(k) ? { $in: idx.get(k) } : plain(e); });
}
function revive(x, key) {
    if (x && typeof x === 'object' && !Array.isArray(x)) {
        if ('$stream' in x) { const p = x.$stream; return (k) => derive(p, k); }
        if ('$shared' in x) { const r = derive(x.$shared); return () => r; }
        if (Object.keys(x).length === 1 && typeof x.seedLabel === 'string') return derive(x.seedLabel);
        const o = {};
        for (const [k, v] of Object.entries(x)) o[k] = revive(v, k);
        return o;
    }
    if (Array.isArray(x)) return key === 'exclude' ? new Set(x) : x.map((v) => revive(v));
    return x;
}
/** The next draw of every rng among the (revived) args, after the call. */
const after = (live) => live.filter(isRng).map((r) => r.next());

const outs = {};
const push = (m, c) => (outs[m] ||= []).push(c);
/**
 * A case. `lex(out, args)` rewrites a lexicon output against an input; an rng argument gets its next draw recorded
 * as `$after`.
 */
function run(fn, args, f, { lex = null, live = null } = {}) {
    const shown = args.map(snap);
    const L = live || shown.map((a) => revive(a));
    let out;
    try {
        const o = f(...L);
        out = lex ? lex(o, L) : plain(o);
        const a = after(L);
        if (a.length) out = { out, $after: a };
    } catch (e) { out = { $throw: e.message }; }
    return { fn, args: shown, out };
}
const rerunDiffers = new Map();
function rec(fn, f, opts = {}) {
    return (recorded.get(fn) || []).map((c) => {
        const r = run(fn, c.args, f, opts);
        const again = (() => { try { return JSON.stringify(plain(f(...c.args.map((a) => revive(a))))); } catch { return null; } })();
        if (again !== c.orig) rerunDiffers.set(fn, (rerunDiffers.get(fn) || 0) + 1);
        return r;
    });
}
const g = derive('parity', 'replacement', 'inputs');
const realStates = [...states.values()].filter((s) => s.entries && s.phonotactics);
const lexOf = (i) => (o, L) => against(o, L[i]);

// ---------------------------------------------------------------------------------------------------------------
// naming: customsOf over the chart, sessions of calls sharing one memo
// ---------------------------------------------------------------------------------------------------------------
if (doing('naming')) {
    const M = 'naming';
    const doc = JSON.parse(fs.readFileSync('data/languages.json', 'utf8'));
    const model = buildModel(doc);
    const langs = doc.languages.map((l) => ({ id: l.id, uid: l.uid, name: l.name, born: l.born, died: l.died, parentId: l.parentId }));
    push(M, { fn: '$model', args: ['chart', langs, doc.borrowings], out: null });
    push(M, { fn: 'tables', args: [], out: { DESCENT: NM.DESCENT, SECOND: NM.SECOND, MARRIAGE: NM.MARRIAGE, DRIFT: NM.DRIFT } });
    const seeds = Object.fromEntries(doc.languages.map((l) => [l.id, model.familyRootOf.get(l.id) ?? l.id]));
    // sessions: one memo each, as the JS keeps it on the model
    const sessions = [
        { pf: 'none', contact: true }, { pf: 'hash', contact: true }, { pf: 'all', contact: true }, { pf: 'hash', contact: false },
    ];
    const pfOf = (mode) => (id) => (mode === 'all' ? true : mode === 'none' ? false : derive('pf', id).bool(0.4));
    const YEARS = [-3000, -500, 0, 400, 999, 1000, 1001, 1500, 1765, 2026];
    for (const [si, s] of sessions.entries()) {
        const m = { byId: model.byId, borrowings: model.borrowings ?? doc.borrowings };
        const calls = [];
        const r = derive('parity', 'naming', String(si));
        for (const l of doc.languages) for (const y of r.sample(YEARS, 3)) calls.push([l.id, y]);
        for (let k = 0; k < 200; k++) calls.push([r.pick(doc.languages).id, r.int(-4000, 2100)]);
        calls.push(['no-such-language', 1765]);
        const seedOf = (id) => seeds[id];
        const results = calls.map(([id, y]) => { const c = NM.customsOf(m, id, y, { seedOf, possessorFirst: pfOf(s.pf), contact: s.contact }); return c ? { c, d: NM.describeCustoms(c) } : null; });
        push(M, { fn: 'customsOf', args: ['chart', seeds, s.pf, s.contact, calls], out: plain(results) });
    }
    // synthetic charts: short lines with many borrowings, several in one year (the sort's ties)
    for (let k = 0; k < 60; k++) {
        const r = derive('parity', 'naming', 'synthetic', String(k));
        const n = r.int(2, 12);
        const L = [];
        for (let i = 0; i < n; i++) {
            const parent = i && r.bool(0.7) ? L[r.int(0, i - 1)] : null;
            const born = parent ? (parent.born ?? 0) + r.int(0, 2000) : r.pick([undefined, -3000, -800, 0, 500]);
            L.push({ id: `l${i}`, uid: r.bool(0.2) ? `u${i}` : undefined, name: r.bool(0.8) ? `Lang ${i}` : undefined, born, died: r.bool(0.3) ? (born ?? 0) + r.int(0, 3000) : undefined, parentId: parent ? parent.id : (r.bool(0.1) ? 'ghost' : undefined) });
        }
        const B = [];
        for (let i = 0; i < r.int(0, 25); i++) {
            const to = r.pick(L), from = r.pick(L);
            B.push({ id: r.bool(0.8) ? `b${i}` : undefined, fromId: r.bool(0.95) ? from.id : 'ghost', toId: to.id, year: r.bool(0.85) ? r.pick([(to.born ?? 0) + 100, (to.born ?? 0) + 300, (to.born ?? 0) + 100, 1000, 1500]) : undefined, kind: r.pick([undefined, 'loan', 'superstrate', 'substrate', 'areal', 'odd']) });
        }
        const byId = new Map(L.map((l) => [l.id, l]));
        push(M, { fn: '$model', args: [`syn${k}`, plain(L), plain(B)], out: null });
        const seeds2 = Object.fromEntries(L.map((l) => [l.id, r.bool(0.5) ? `fam${k}` : r.int(0, 999)]));
        const calls = [];
        for (let i = 0; i < 30; i++) calls.push([r.pick(L).id, r.pick([-3000, 0, 999, 1000, 1765, 2500, r.int(-4000, 3000)])]);
        const pf = r.pick(['none', 'hash', 'all']), contact = r.bool(0.8);
        const results = calls.map(([id, y]) => { const c = NM.customsOf({ byId, borrowings: B }, id, y, { seedOf: (x) => seeds2[x], possessorFirst: pfOf(pf), contact }); return c ? { c, d: NM.describeCustoms(c) } : null; });
        push(M, { fn: 'customsOf', args: [`syn${k}`, seeds2, pf, contact, calls], out: plain(results) });
    }
    // describeCustoms on every combination, and odd objects
    for (const descent of ['patrilineal', 'matrilineal', 'bilateral', 'double']) for (const second of ['none', 'parent', 'clan', 'inherited', 'odd']) for (const parent of ['father', 'mother', 'both', undefined])
        for (const marriage of ['keep', 'husband', 'both', 'wife', undefined]) for (const ff of [false, true]) for (const byname of [false, true]) {
            const c = { descent, second, parent, familyFirst: ff, byname, marriage };
            push(M, { fn: 'describeCustoms', args: [plain(c)], out: NM.describeCustoms(c) });
        }
    push(M, { fn: 'describeCustoms', args: [{}], out: NM.describeCustoms({}) });
}

// ---------------------------------------------------------------------------------------------------------------
// numbase
// ---------------------------------------------------------------------------------------------------------------
if (doing('numbase')) {
    const M = 'numbase';
    push(M, { fn: 'consts', args: [], out: { EARTH_131A: NB.EARTH_131A, SHIFT: NB.SHIFT } });
    for (let k = 0; k < 3000; k++) { const key = g.bool(0.3) ? g.int(0, 99999) : `fam/${k}`; push(M, run('familyBase', [key], NB.familyBase)); }
    for (const c of rec('composeDigits', NB.composeDigits, { lex: lexOf(0) })) push(M, c);
    for (const c of rec('composeHundred', NB.composeHundred, { lex: lexOf(0) })) push(M, c);
    for (const c of rec('numberBaseOf', NB.numberBaseOf)) push(M, c);
    for (const c of rec('planBaseShift', NB.planBaseShift)) push(M, c);
    // numeral roots under keys of every base
    const NUM = ['one', 'two', 'three', 'four', 'five', 'six', 'seven', 'eight', 'nine', 'ten', 'twenty', 'hundred', 'thirty', 'forty', 'eighty'];
    const keys = { quinary: [], pure: [], hybrid: [], decimal: [] };
    for (let k = 0; keys.quinary.length < 6 || keys.pure.length < 6; k++) { const key = `base/${k}`; const b = NB.familyBase(key); if (keys[b].length < 6) keys[b].push(key); }
    for (const st of realStates) {
        const roots = st.entries.filter((e) => NUM.includes(e.gloss) || g.bool(0.01)).slice(0, 400);
        for (const b of Object.keys(keys)) for (const key of keys[b].slice(0, 3)) {
            push(M, run('composeDigits', [roots, st.phonotactics, key], NB.composeDigits, { lex: lexOf(0) }));
            push(M, run('composeHundred', [roots, st.phonotactics, key], NB.composeHundred, { lex: lexOf(0) }));
        }
        push(M, run('numberBaseOf', [st.entries], NB.numberBaseOf));
        push(M, run('quinaryDigits', [st.entries], NB.quinaryDigits));
    }
    // vigesimal lexicons built here, and the shift planned on them
    for (let k = 0; k < 120; k++) {
        const st = g.pick(realStates);
        const roots = st.entries.filter((e) => NUM.includes(e.gloss) && !e.retired && !e.paradigm).map((e) => ({ ...e }));
        const by = new Map(roots.map((r) => [r.gloss, r]));
        const kind = g.pick(['pure', 'hybrid', 'decimal', 'none', 'modifier']);
        for (const r of roots) {
            if (['thirty', 'forty', 'eighty'].includes(r.gloss) && kind !== 'decimal') r.compoundOf = kind === 'none' ? null : kind === 'modifier' ? { modifierGloss: 'two twenty', headGloss: 'x' } : { numeral: g.pick(['two twenty', 'twenty ten', 'four ten']), modifierGloss: 'two', headGloss: 'twenty' };
            if (r.gloss === 'hundred' && kind === 'pure') r.compoundOf = { numeral: 'five twenty' };
            if (r.gloss === 'six' && g.bool(0.3)) r.compoundOf = { numeral: 'five one' };
        }
        if (g.bool(0.1)) by.get('ten') && roots.splice(roots.indexOf(by.get('ten')), 1);
        const opts = { from: g.pick([0, 500, -1000]), to: g.pick([undefined, 800, 2000, 3500]), rate: g.pick([undefined, 0.5, 1, 3]), wear: g.pick([undefined, 0, 0.2, 1, 2]), exclude: g.bool(0.2) ? roots.filter(() => g.bool(0.3)).map((e) => e.id) : undefined };
        for (const key of Object.keys(opts)) if (opts[key] === undefined) delete opts[key];
        push(M, run('planBaseShift', [{ entries: roots }, { seedLabel: `parity\u0000nb\u0000${k}` }, opts], NB.planBaseShift));
        push(M, run('numberBaseOf', [roots], NB.numberBaseOf));
        push(M, run('quinaryDigits', [roots], NB.quinaryDigits));
    }
}

// ---------------------------------------------------------------------------------------------------------------
// colour
// ---------------------------------------------------------------------------------------------------------------
const COLOURISH = new Set([...CO.BASIC_COLOURS, ...Object.values(CO.DERIVED).flatMap((d) => d.things)]);
if (doing('colour')) {
    const M = 'colour';
    push(M, { fn: 'consts', args: [], out: { PRIMARY: CO.PRIMARY, SECONDARY: CO.SECONDARY, BASIC_COLOURS: CO.BASIC_COLOURS, DERIVED: CO.DERIVED, GROWTH: CO.GROWTH } });
    for (const c of rec('colourStageProto', CO.colourStageProto, { lex: lexOf(0) })) push(M, c);
    for (const c of rec('planColourGrowth', CO.planColourGrowth)) push(M, c);
    for (const c of rec('keepColoursOnStage', CO.keepColoursOnStage)) push(M, c);
    for (const c of rec('colourTerms', CO.colourTerms)) push(M, c);
    for (let k = 0; k < 300; k++) {
        const st = g.pick(realStates);
        let es = st.entries.filter((e) => COLOURISH.has(e.gloss) || g.bool(0.003));
        // make some colours one word, or described, or drop some
        es = es.map((e) => (CO.SECONDARY.includes(e.gloss) && g.bool(0.3) ? { ...e, colourDescribed: g.bool(0.5) || undefined, sameWordAs: g.bool(0.5) ? g.pick(es).id : undefined } : e)).filter(() => g.bool(0.93));
        if (g.bool(0.3)) { const a = es.find((e) => e.gloss === 'green'), b = es.find((e) => e.gloss === 'blue'); if (a && b) es = es.map((e) => (e === b ? { ...e, ipa: a.ipa } : e)); }
        push(M, run('colourTerms', [es], CO.colourTerms));
        if (k % 2 === 0) push(M, run('colourStageProto', [es, st.phonotactics, { $stream: `parity\u0000colour\u0000${k}` }], CO.colourStageProto, { lex: lexOf(0) }));
        const opts = { from: g.pick([0, 500, -1000]), to: g.pick([undefined, 800, 2000, 6000]), rate: g.pick([undefined, 1, 4]), exclude: g.bool(0.2) ? es.filter(() => g.bool(0.2)).map((e) => e.id) : undefined };
        for (const key of Object.keys(opts)) if (opts[key] === undefined) delete opts[key];
        push(M, run('planColourGrowth', [{ entries: es }, { $stream: `parity\u0000colour-growth\u0000${k}` }, opts], CO.planColourGrowth));
        // keep: ordinary replacements of colours and their broad terms
        const evs = [];
        for (let i = 0; i < g.int(0, 8); i++) {
            const from = g.pick(es);
            if (!from) break;
            evs.push(plain({ year: g.bool(0.9) ? g.int(0, 2000) : undefined, meaning: from.gloss, from: from.id, to: g.bool(0.4) ? g.pick(es).id : null, strategy: g.pick(['compound', 'fresh', 'loan', 'neighbour']), colour: g.bool(0.1) ? 'brown' : undefined,
                compound: g.bool(0.5) ? { head: from.id, modifier: g.pick(es).id } : null, fresh: g.bool(0.5) ? { affix: 'DIM', position: 'suffix', morph: 'la' } : null }));
        }
        push(M, run('keepColoursOnStage', [evs, es], CO.keepColoursOnStage));
    }
}

// ---------------------------------------------------------------------------------------------------------------
// replacement
// ---------------------------------------------------------------------------------------------------------------
if (doing('replacement')) {
    const M = 'replacement';
    push(M, { fn: 'consts', args: [], out: { CORE_LOAN_CEILING: RP.CORE_LOAN_CEILING } });
    for (const c of rec('planReplacements', RP.planReplacements)) push(M, c);
    for (const c of rec('applyReplacements', RP.applyReplacements, { lex: lexOf(0) })) push(M, c);
    for (const c of rec('affixShapes', RP.affixShapes)) push(M, c);
    for (const c of rec('formatReplacements', RP.formatReplacements)) push(M, c);
    for (let k = 0; k < 400; k++) push(M, run('replacementCount', [g.int(0, 400), g.pick([0, 100, 1000, 2500, -50, g.int(1, 5000)]), g.pick([undefined, 0.5, 1, 2.3])].filter((x) => x !== undefined), RP.replacementCount));
    // planned and applied on the real lexicons, under fresh seeds and options
    for (let k = 0; k < 40; k++) {
        const st = g.pick(realStates);
        const opts = { from: g.pick([0, 500, -1500]), to: g.pick([undefined, 900, 2500, 5000]), rate: g.pick([undefined, 0.5, 1, 3]) };
        if (g.bool(0.15)) opts.count = g.int(0, 40);
        for (const key of Object.keys(opts)) if (opts[key] === undefined) delete opts[key];
        const state = { entries: st.entries };
        push(M, run('planReplacements', [state, { seedLabel: `parity\u0000rp\u0000${k}` }, opts], RP.planReplacements));
        const evs = RP.planReplacements(state, derive('parity', 'rp', String(k)), opts);
        // with colour and base events, and the colours kept on stage, as generate.js merges them
        const more = [...evs, ...CO.planColourGrowth(state, (key) => derive('parity', 'rp', String(k), 'colour', key), { from: opts.from, to: (opts.to ?? opts.from) + 3000, rate: 3 })];
        const kept = CO.keepColoursOnStage(more, st.entries).sort((x, y) => x.year - y.year);
        push(M, run('applyReplacements', [st.entries, kept, g.bool(0.85) ? st.phonotactics : undefined].filter((x, i) => i < 2 || x !== undefined), RP.applyReplacements, { lex: lexOf(0) }));
        push(M, run('formatReplacements', [kept, st.entries], RP.formatReplacements));
        if (k % 4 === 0) push(M, run('affixShapes', [st.entries], RP.affixShapes));
    }
    // applied twice over: events from one plan applied, then the next plan's on the result (undefined keys kept in place)
    for (let k = 0; k < 6; k++) {
        const st = g.pick(realStates);
        let es = st.entries;
        const all = [];
        for (let round = 0; round < 3; round++) {
            const evs = RP.planReplacements({ entries: es }, derive('parity', 'rp2', String(k), String(round)), { from: round * 1000, to: round * 1000 + 1500, rate: 3 });
            all.push(...evs);
        }
        push(M, run('applyReplacements', [es, all, st.phonotactics], RP.applyReplacements, { lex: lexOf(0) }));
    }
    push(M, run('applyReplacements', [[], []], RP.applyReplacements, { lex: lexOf(0) }));
    push(M, run('formatReplacements', [[], []], RP.formatReplacements));
}

// ---------------------------------------------------------------------------------------------------------------
// colexify
// ---------------------------------------------------------------------------------------------------------------
if (doing('colexify')) {
    const M = 'colexify';
    push(M, { fn: 'consts', args: [], out: { COLEXIFICATIONS: CX.COLEXIFICATIONS, TRIPLES: CX.TRIPLES } });
    for (const c of rec('colexifyProto', CX.colexifyProto, { lex: lexOf(0) })) push(M, c);
    for (const c of rec('planColexification', CX.planColexification)) push(M, c);
    for (const c of rec('colexValues', CX.colexValues)) push(M, c);
    const { WIDER_COLEX } = await import('../../js/engine/lexicon/wider.js');
    const WG = new Set(WIDER_COLEX.flatMap((c) => [c.a, c.b, ...(c.partners || [])]));
    for (let k = 0; k < 200; k++) {
        const st = g.pick(realStates);
        let es = st.entries.filter((e) => COLOURISH.has(e.gloss) || WG.has(e.gloss) || ['hand', 'arm', 'finger', 'long', 'big', 'small', 'child', 'sky', 'sea', 'night', 'shadow'].includes(e.gloss) || g.bool(0.01));
        if (g.bool(0.3)) { const a = es.find((e) => e.gloss === 'green'), b = es.find((e) => e.gloss === 'blue'); if (a && b) es = es.map((e) => (e === b ? { ...e, ipa: a.ipa, sameWordAs: a.id } : e)); }
        if (g.bool(0.2)) { const a = es.find((e) => e.gloss === 'black'), b = es.find((e) => e.gloss === 'green'); if (a && b) es = es.map((e) => (e === b ? { ...e, ipa: a.ipa } : e)); }
        const opts = g.bool(0.6) ? { streamFor: { $stream: `parity\u0000cx-proto\u0000${k}` } } : {};
        push(M, run('colexifyProto', [es, { seedLabel: `parity\u0000cx\u0000${k}` }, opts], CX.colexifyProto, { lex: lexOf(0) }));
        const wider = g.bool(0.4);
        const po = { from: g.pick([0, 500]), to: g.pick([undefined, 1000, 4000, 9000]), rate: g.pick([undefined, 1, 5]), exclude: g.bool(0.2) ? es.filter(() => g.bool(0.2)).map((e) => e.id) : undefined };
        if (wider) { po.wider = true; po.rngFor = { $stream: `parity\u0000cx-wider\u0000${k}` }; }
        for (const key of Object.keys(po)) if (po[key] === undefined) delete po[key];
        push(M, run('planColexification', [{ entries: es }, wider ? null : { seedLabel: `parity\u0000cx-plan\u0000${k}` }, po], CX.planColexification));
        push(M, run('colexValues', [es], CX.colexValues));
    }
}

// ---------------------------------------------------------------------------------------------------------------
// irregular
// ---------------------------------------------------------------------------------------------------------------
if (doing('irregular')) {
    const M = 'irregular';
    push(M, { fn: 'consts', args: [], out: { IRREGULAR_VERBS: IR.IRREGULAR_VERBS, IRREGULAR_NOUNS: IR.IRREGULAR_NOUNS, SUPPLETION_SOURCES: IR.SUPPLETION_SOURCES } });
    for (const c of rec('markIrregulars', IR.markIrregulars, { lex: lexOf(0) })) push(M, c);
    for (const c of rec('planSuppletion', IR.planSuppletion)) push(M, c);
    const supLex = (o, L) => ({ entries: against(o.entries, L[0]), applied: plain(o.applied), changed: plain(o.changed) });
    const renLex = (o, L) => ({ entries: against(o.entries, L[0]), made: plain(o.made), dropped: plain(o.dropped) });
    for (const c of rec('applySuppletion', IR.applySuppletion, { lex: supLex })) push(M, c);
    for (const c of rec('renewIrregulars', IR.renewIrregulars, { lex: renLex })) push(M, c);
    for (const c of rec('hasSuppletion', IR.hasSuppletion)) push(M, c);
    for (const st of realStates) {
        if (!st.paradigm) continue;
        push(M, run('markIrregulars', [st.entries], IR.markIrregulars, { lex: lexOf(0) }));
        for (const kind of [undefined, null, 'tense']) push(M, run('hasSuppletion', kind === undefined ? [st.entries] : [st.entries, kind], IR.hasSuppletion));
        for (let k = 0; k < 6; k++) {
            const opts = { from: 0, to: g.pick([1000, 5000, 20000]), rate: g.pick([undefined, 1, 4]) };
            if (opts.rate === undefined) delete opts.rate;
            const state = { entries: st.entries, paradigm: st.paradigm };
            push(M, run('planSuppletion', [state, { seedLabel: `parity\u0000sup\u0000${st.langId}\u0000${k}` }, opts], IR.planSuppletion));
            // events for every irregular verb and noun class, applied
            const evs = [];
            const verbs = st.entries.filter((e) => !e.retired && !e.paradigm && IR.isIrregularClass(e.class ?? ''));
            for (const a of g.sample(verbs, 4)) {
                const donor = g.pick(st.entries.filter((e) => e.pos === a.pos && e.form?.length && !e.paradigm));
                const slot = a.pos === 'n' ? 'PL' : g.pick([...(st.paradigm.categories?.tenses || ['PST']).slice(1), 'PST']);
                if (donor) evs.push({ kind: 'suppletion', year: g.int(0, 2000), cls: a.class, slot, lexeme: a.id, gloss: a.gloss, donor: g.bool(0.95) ? donor.id : 'nope', donorGloss: donor.gloss, note: 'x', attested: 'y' });
            }
            push(M, run('applySuppletion', [st.entries, evs, { phonotactics: st.phonotactics, paradigm: st.paradigm }], IR.applySuppletion, { lex: supLex }));
        }
        // renewal after the irregular words lost their meanings
        const moved = st.entries.map((e) => (IR.IRREGULAR_VERBS.includes(e.gloss) && !e.paradigm && g.bool(0.4) ? { ...e, retired: true } : e));
        push(M, run('renewIrregulars', [moved, { paradigm: st.paradigm, phonotactics: st.phonotactics }], IR.renewIrregulars, { lex: renLex }));
        push(M, run('renewIrregulars', [st.entries, { paradigm: st.paradigm, phonotactics: st.phonotactics }], IR.renewIrregulars, { lex: renLex }));
    }
    push(M, run('renewIrregulars', [[], {}], IR.renewIrregulars, { lex: renLex }));
    push(M, run('applySuppletion', [[], []], IR.applySuppletion, { lex: supLex }));
}

for (const m of ALL) {
    if (!doing(m) || !outs[m]) continue;
    const t = new Table();
    const cases = outs[m].map((c) => ({ fn: c.fn, args: packPh(plain(c.args), t), out: packPh(c.out, t) }));
    write(m, [{ fn: '$phonemes', args: [t.list], out: null }, ...cases]);
}
console.log('re-run differs from the build:', JSON.stringify([...rerunDiffers]));
console.log('recorded:', [...recorded.keys()].map((f) => `${f} ${(recorded.get(f) || []).length}`).join(', '));
