/**
 * Parity export for js/engine/script/* (strokes, pictograms, joining, marks, hands, evolve, own, trace, logo, hiero):
 *   node scripts/engine-parity/export-script.mjs [out.json] [--only strokes,evolve,...]
 * Every case's fn is "<module>.<function>". Inputs: the real glyphs of data/scripts.json (alphabets' strokes and the
 * word-sign stages' encoded `d`), the pictograms, random glyphs from fixed seeds, and for logo and hiero the build's
 * own stage specs replayed on real language states (scripts/world.js). Each call gets a plain copy of its args.
 */
import fs from 'node:fs';
import * as S from '../../js/engine/script/strokes.js';
import * as PIC from '../../js/engine/script/pictograms.js';
import * as J from '../../js/engine/script/joining.js';
import * as M from '../../js/engine/script/marks.js';
import * as H from '../../js/engine/script/hands.js';
import * as E from '../../js/engine/script/evolve.js';
import * as O from '../../js/engine/script/own.js';
import * as T from '../../js/engine/script/trace.js';
import * as LG from '../../js/engine/script/logo.js';
import * as HI from '../../js/engine/script/hiero.js';
import { derive } from '../../js/engine/rng.js';
import { plain, write } from './plain.mjs';

const oi = process.argv.indexOf('--only');
const only = oi > 0 ? new Set(process.argv[oi + 1].split(',')) : null;
const want = (m) => !only || only.has(m);
const cases = [];
const copy = (x) => JSON.parse(JSON.stringify(plain(x)));
/** Trailing undefined args are left off (JSON would make them null, which a default does not replace). */
const trim = (args) => { const a = args.slice(); while (a.length && a[a.length - 1] === undefined) a.pop(); return a; };
/** A case: the JS runs on a plain copy of the args, so both sides start from the same objects. */
function run(fn, args, f) {
    const a = copy(trim(args));
    try { cases.push({ fn, args: a, out: plain(f(...copy(a))) }); } catch (e) { cases.push({ fn, args: a, out: { $throw: e.message } }); }
}
/** A case whose JS needs things that are not data (an rng, step functions): `make` builds them from the plain args. */
function runWith(fn, args, make) {
    const a = copy(trim(args));
    try { cases.push({ fn, args: a, out: plain(make(copy(a))) }); } catch (e) { cases.push({ fn, args: a, out: { $throw: e.message } }); }
}
const rngOf = (parts) => derive(...parts);

// ---------------------------------------------------------------------------------------------------------------
// Inputs
// ---------------------------------------------------------------------------------------------------------------
const SCRIPTS = JSON.parse(fs.readFileSync('data/scripts.json', 'utf8'));
const g0 = derive('parity', 'script', 'inputs');
const real = [];        // alphabet glyphs, with their stage
const realD = [];       // word-sign glyphs as `d`, with their stage's ductus
for (const st of SCRIPTS.stages) {
    st.signs.forEach((x, i) => {
        if (x.strokes && (i % 3 === 0 || g0.bool(0.15))) real.push({ g: { strokes: x.strokes }, stage: st.id, ductus: st.ductus, sign: x });
        if (x.d && g0.bool(0.03)) realD.push({ d: x.d, ductus: st.ductus });
    });
}
const KINDS = ['heng', 'shu', 'pie', 'na', 'dian', 'zhe'];
function randStroke(r) {
    const n = r.pick([1, 2, 2, 2, 3, 3, 4, 5, 6, 8, 12]);
    const pts = [];
    let x = r.float(0, 1), y = r.float(0, 1);
    for (let i = 0; i < n; i++) {
        if (r.bool(0.08) && pts.length) pts.push(pts[pts.length - 1].slice());
        else { x = r.bool(0.3) ? x : Math.min(1.1, Math.max(-0.1, x + r.float(-0.4, 0.4))); y = r.bool(0.3) ? y : Math.min(1.1, Math.max(-0.1, y + r.float(-0.4, 0.4))); pts.push([x, y]); }
    }
    const s = { pts, curve: r.bool(0.45), closed: r.bool(0.15) };
    if (r.bool(0.1)) s.mark = true;
    if (r.bool(0.05)) s.headline = true;
    if (r.bool(0.05)) s.head = true;
    if (r.bool(0.1)) s.kind = r.pick(KINDS);
    if (r.bool(0.05)) s.vowelMark = true;
    if (r.bool(0.05)) delete s.curve;
    return s;
}
function randGlyph(r) { const n = r.pick([0, 1, 1, 2, 2, 3, 3, 4, 5, 6, 9]); return { strokes: Array.from({ length: n }, () => randStroke(r)) }; }
const rand = Array.from({ length: 400 }, () => randGlyph(g0));
const pics = PIC.DRAWABLE.map((c) => PIC.pictogram(c));
const glyphs = [...real.map((x) => x.g), ...realD.slice(0, 300).map((x) => S.decodeStrokes(x.d)), ...pics, ...rand];
const DK = [...Object.keys(S.DUCTUS), 'nope'];
console.log(`inputs: ${real.length} real alphabet glyphs, ${realD.length} word-sign glyphs, ${rand.length} random`);

// ---------------------------------------------------------------------------------------------------------------
// strokes, pictograms
// ---------------------------------------------------------------------------------------------------------------
if (want('strokes')) {
    run('strokes.DUCTUS', [], () => S.DUCTUS);
    for (const [i, g] of glyphs.entries()) {
        const r = derive('parity', 'script', 'strokes', String(i));
        run('strokes.glyph', [g.strokes], S.glyph);
        run('strokes.clone', [g], S.clone);
        run('strokes.bbox', [g], S.bbox);
        run('strokes.fit', [g], S.fit);
        run('strokes.fit', [g, 0.08, 0.92], S.fit);
        run('strokes.rotate', [g, r.pick([90, -90, 180, 45, 13.7, -33])], S.rotate);
        run('strokes.mirror', [g], S.mirror);
        run('strokes.flipY', [g], S.flipY);
        run('strokes.symmetric', [g], S.symmetric);
        run('strokes.similarity', [g, glyphs[r.int(0, glyphs.length - 1)]], S.similarity);
        if (i % 4 === 0) run('strokes.similarity', [g, S.mirror(g)], S.similarity);
        run('strokes.sampled', [g, r.pick([4, 8, 10])], S.sampled);
        run('strokes.inkBox', [g], S.inkBox);
        run('strokes.strokeCount', [g], S.strokeCount);
        run('strokes.encodeStrokes', [g], S.encodeStrokes);
        for (const s of g.strokes.slice(0, 2)) { run('strokes.strokeLength', [s], S.strokeLength); run('strokes.stroke', [s.pts, s], S.stroke); }
        const dk = r.pick(DK);
        run('strokes.toRings', [g, dk, r.pick([4, 10])], S.toRings);
        run('strokes.toPath', [g, dk], S.toPath);
        if (i % 3 === 0) for (const k of DK) run('strokes.toPath', [g, k, 100, 4], S.toPath);
    }
    run('strokes.stroke', [[[0, 1]]], S.stroke);
    { const r = derive('parity', 'script', 'dist'); for (let i = 0; i < 50; i++) run('strokes.dist', [[r.float(-1, 1), r.float(-1, 1)], [r.float(-1, 1), r.float(-1, 1)]], S.dist); }
    for (const x of realD) { run('strokes.decodeStrokes', [x.d], S.decodeStrokes); run('strokes.hydratedPath', [x.d, x.ductus], (d, k) => S.toPath(S.decodeStrokes(d), k, 100, 4)); }
    run('strokes.decodeStrokes', ['c:0102 :0304 o:', 'm:12345'].slice(0, 1), S.decodeStrokes);
}
if (want('pictograms')) {
    run('pictograms.DRAWABLE', [], () => PIC.DRAWABLE);
    for (const c of [...PIC.DRAWABLE, 'nothing', 'man']) run('pictograms.pictogram', [c], PIC.pictogram);
}

// ---------------------------------------------------------------------------------------------------------------
// joining, marks, hands: the real stages' signs (their strokes as the glyph, as the build has them)
// ---------------------------------------------------------------------------------------------------------------
const asSign = (x) => { const o = {}; for (const [k, v] of Object.entries(x)) if (!['path', 'box', 'strokes', 'upperPath', 'upperBox', 'upperStrokes', 'forms', 'd'].includes(k)) o[k] = v; if (x.strokes) o.glyph = { strokes: x.strokes }; return o; };
const STAGES = SCRIPTS.stages.filter((st) => !st.logographic).map((st) => ({ ...st, signs: st.signs.map(asSign) }));
if (want('joining')) {
    const r = derive('parity', 'script', 'joining');
    for (const st of STAGES) {
        const forced = { joining: true, direction: st.direction };
        for (const x of st.signs) {
            run('joining.joinClass', [x], J.joinClass);
            run('joining.joinForms', [x, { joining: st.joining, direction: st.direction }], J.joinForms);
            if (!st.joining && r.bool(0.3)) run('joining.joinForms', [x, forced], J.joinForms);
            if (r.bool(0.15)) run('joining.joinForms', [{ ...x, rasm: r.pick(['alif', 'dal', 'ra', 'waw', 'ba']) }, { joining: true, direction: r.pick(['rtl', 'ttb', 'ltr']) }], J.joinForms);
        }
    }
    for (const g of rand) run('joining.joinForms', [{ id: 'x', glyph: g, rasm: r.pick(['alif', 'ba', undefined]) }, { joining: true, direction: r.pick(['rtl', 'ttb']) }], J.joinForms);
    run('joining.joinForms', [{ id: 'x' }, { joining: true }], J.joinForms);
    for (let i = 0; i < 300; i++) run('joining.formsOfWord', [Array.from({ length: r.int(0, 7) }, () => (r.bool(0.2) ? {} : { joins: r.pick(['dual', 'right', null]) }))], J.formsOfWord);
}
if (want('marks')) {
    const r = derive('parity', 'script', 'marks');
    const VOW = ['a', 'e', 'i', 'o', 'u', 'ə', 'ɛ', 'ɔ', 'ɪ', 'ʊ', 'y', 'ø', 'ɯ', 'ɤ', 'æ', 'ɒ', 'aː', 'ẽ', 'õ', 'iː', 'ɘ', 'ɐ', 'ʉ', 'e˥', 'a˩', 'ɨ', 'œ'];
    for (const v of VOW) run('marks.markPlace', [v], M.markPlace);
    for (const st of STAGES) {
        const own = [...new Set(st.signs.filter((x) => x.value?.kind === 'V').map((x) => x.value.sound))];
        if (!own.length && r.bool(0.7)) continue;
        for (let k = 0; k < 3; k++) {
            const vowels = [...new Set([...r.sample(VOW, r.int(3, 12)), ...own])];
            const stage = { signs: st.signs, inherent: k === 2 ? r.pick([null, '', 'e', 'ə']) : st.inherent, style: k === 1 ? { headline: true } : st.style };
            run('marks.vowelMarks', [stage, vowels], (s, v) => M.vowelMarks(s, v, () => null));
        }
    }
}
if (want('hands')) {
    const r = derive('parity', 'script', 'hands');
    for (const st of STAGES) {
        if (!r.bool(0.45) && !st.signs.some((x) => x.rasm || x.arch)) continue;
        run('hands.rasmScript', [st.signs, { shape: r.pick([null, 'squat']) }], H.rasmScript);
        if (r.bool(0.5) || st.signs.length > 63) run('hands.archScript', [st.signs], H.archScript);
    }
    for (let i = 0; i < 20; i++) { const sg = r.sample(rand, r.int(1, 30)).map((g, k) => ({ id: 's' + k, glyph: g, marked: r.bool(0.2) ? 1 : undefined })); run('hands.rasmScript', [sg], H.rasmScript); run('hands.archScript', [sg], H.archScript); }
}

// ---------------------------------------------------------------------------------------------------------------
// evolve: every change on every input glyph, with the option sets the build uses; rng as derive parts
// ---------------------------------------------------------------------------------------------------------------
const OPTS = {
    simplify: [undefined, { maxStrokes: 3 }, { maxStrokes: 5 }, { maxStrokes: 4, keep: 1, tolerance: 0.03 }, { maxStrokes: 2, keep: 0 }],
    straighten: [undefined, { snap: 45 }, { snap: 0 }, { snap: 30 }],
    cursivise: [undefined, { slant: 0.1 }, { slant: 0.06 }, { slant: 0.1, join: 0.3 }, { slant: 0 }],
    typeset: [undefined, { maxStrokes: 3 }, { maxStrokes: 4, grid: 24 }, { maxStrokes: 12, grid: 24, snapDeg: 12 }, { maxStrokes: 3, snapDeg: 40, square: true }, { square: true }],
    lattice: [undefined, { maxStrokes: 4, rows: 5 }, { maxStrokes: 3 }, { maxStrokes: 3, rows: 5 }],
    headLoops: [undefined, { share: 0.5 }, { share: 1, r: 0.05 }],
    roundHand: [undefined, { bow: 0.12 }],
    finish: [undefined, { maxStrokes: 12 }, { snapDeg: 20, weld: 0.08, reach: 0.2, maxStrokes: 3 }],
};
const STYLES = [null, { aspect: 1, slant: 0, round: 0, headline: false, tall: 0 }, { aspect: 0.9, slant: 0.04, round: -0.07, headline: false, tall: 0 }, { aspect: 1.2, slant: 0.1, round: 0.5, headline: true, tall: 0.1 }, { aspect: 0.85, slant: 0, round: -0.6, headline: false }, { aspect: 1.1, slant: 0.12, round: 0.9 }];
if (want('evolve')) {
    const r = derive('parity', 'script', 'evolve');
    for (const [i, g] of glyphs.entries()) {
        const rp = ['parity', 'evolve', String(i)];
        const o = (k) => OPTS[k][i % OPTS[k].length];
        runWith('evolve.drift', [g, rp, r.pick([undefined, 0.03, 0.02, 0.01])], ([g, p, a]) => E.drift(g, rngOf(p), a));
        runWith('evolve.simplify', [g, rp, o('simplify')], ([g, p, x]) => E.simplify(g, rngOf(p), x));
        runWith('evolve.straighten', [g, rp, o('straighten')], ([g, p, x]) => E.straighten(g, rngOf(p), x));
        runWith('evolve.cursivise', [g, rp, o('cursivise')], ([g, p, x]) => E.cursivise(g, rngOf(p), x));
        run('evolve.rotate', [g, r.pick([90, -90, 180, 15])], E.rotate);
        run('evolve.mirror', [g], E.mirror);
        run('evolve.standardise', [g], E.standardise);
        run('evolve.typeset', [g, o('typeset')], E.typeset);
        runWith('evolve.lattice', [g, rp, o('lattice')], ([g, p, x]) => E.lattice(g, rngOf(p), x));
        run('evolve.tidy', [g], E.tidy);
        runWith('evolve.headLoops', [g, rp, o('headLoops')], ([g, p, x]) => E.headLoops(g, rngOf(p), x));
        runWith('evolve.roundHand', [g, rp, o('roundHand')], ([g, p, x]) => E.roundHand(g, rngOf(p), x));
        runWith('evolve.circlise', [g, rp], ([g, p]) => E.circlise(g, rngOf(p)));
        run('evolve.unframe', [g], E.unframe);
        runWith('evolve.thaiBody', [g, rp], ([g, p]) => E.thaiBody(g, rngOf(p)));
        run('evolve.finish', [g, o('finish')], E.finish);
        if (i % 2 === 0) for (const st of STYLES.slice(1)) run('evolve.applyStyle', [g, st, STYLES[r.int(0, STYLES.length - 1)]], E.applyStyle);
        run('evolve.applyStyle', [g, null], E.applyStyle);
        for (const s of g.strokes.slice(0, 2)) run('evolve.peucker', [s.pts, r.pick([0.06, 0.12, 0.03, 0.0001])], E.peucker);
        run('evolve.joinTouching', [g.strokes, r.pick([0.05, 0.22, 0.3])], E.joinTouching);
        // a chain of changes, as a stage applies them
        if (i % 5 === 0) runWith('evolve.chain', [g, rp], ([g, p]) => { const q = rngOf(p); return E.finish(E.typeset(E.cursivise(E.simplify(E.straighten(g, q), q, { maxStrokes: 3 }), q), { maxStrokes: 4 })); });
    }
    for (let k = 0; k < 300; k++) {
        const parent = k % 3 === 0 ? null : STYLES[1 + (k % (STYLES.length - 1))];
        runWith('evolve.houseStyle', [['parity', 'style', String(k)], parent, r.pick([undefined, 0.35, 0.08, 0.15])], ([p, parent, f]) => E.houseStyle(rngOf(p), parent, f));
    }
    // distinguish: whole stages' signs (alphabets), and random sets
    for (const st of STAGES) runWith('evolve.distinguish', [st.signs, ['parity', 'distinguish', st.id], r.pick([undefined, 0.9, 0.8])], ([sg, p, t]) => E.distinguish(sg, rngOf(p), t));
    for (let k = 0; k < 40; k++) { const sg = r.sample(rand, r.int(2, 25)).map((g, j) => ({ id: 's' + j, glyph: g, ...(r.bool(0.2) ? { marked: r.int(1, 2) } : {}) })); sg.push({ ...sg[0], id: 'twin' }); runWith('evolve.distinguish', [sg, ['parity', 'distinguish', String(k)]], ([sg, p]) => E.distinguish(sg, rngOf(p))); }
}

// ---------------------------------------------------------------------------------------------------------------
// own: lock keys on every real sign, descent over the real stage tree (sent once: own.setStages), restyle
// ---------------------------------------------------------------------------------------------------------------
if (want('own')) {
    const r = derive('parity', 'script', 'own');
    const slim = SCRIPTS.stages.map((st) => ({ id: st.id, parent: st.parent, signs: st.signs.map((x) => { const o = { id: x.id, from: x.from, value: x.value }; if (x.splitFrom) o.splitFrom = x.splitFrom; return o; }) }));
    for (const st of slim) { for (const x of st.signs) if (r.bool(0.2)) run('own.lockKey', [x], O.lockKey); run('own.stageKeys', [st.signs], O.stageKeys); }
    for (const x of [{ id: 'a' }, { id: 3, value: {} }, { value: null, id: 'b' }, { id: 'c', value: { sound: null, syllable: 'ka' } }, { id: 'd', value: { mark: 'word' } }, { id: 'e', value: { word: 'sun', sound: 0 } }]) run('own.lockKey', [x], O.lockKey);
    run('own.stageKeys', [[{ id: 'a', value: { sound: 'p' } }, { id: 'b', value: { sound: 'p' } }, { id: 'a', value: { sound: 't' } }, { id: 'c', value: { sound: 'p' } }]], O.stageKeys);
    cases.push({ fn: 'own.setStages', args: [slim], out: null });
    for (const st of slim) {
        if (!r.bool(0.35)) continue;
        run('own.stagesBelow', [st.id], (id) => O.stagesBelow(slim, id).map((x) => x.id));
        for (let k = 0; k < 3; k++) { const x = r.pick(st.signs); if (x) run('own.descendantsOf', [st.id, x.id], (a, b) => O.descendantsOf(slim, a, b)); }
    }
    run('own.descendantsOf', ['nope', 'x'], (a, b) => O.descendantsOf(slim, a, b));
    for (const [i, g] of glyphs.entries()) {
        if (i % 2) continue;
        const from = STYLES[r.int(0, STYLES.length - 1)], to = STYLES[r.int(0, STYLES.length - 1)];
        run('own.restyle', [g, from, to, { typed: r.bool(0.3) }], O.restyle);
        if (i % 10 === 0) run('own.restyle', [g, from, to], O.restyle);
        run('own.round2', [g.strokes], O.round2);
    }
    for (const a of STYLES.slice(1)) for (const b of [...STYLES.slice(1), undefined]) run('own.handWords', [a, b], O.handWords);
    run('own.OWN_CHANGE', [1765], O.OWN_CHANGE);
}

// ---------------------------------------------------------------------------------------------------------------
// trace: inks drawn from shapes and from real glyphs (a pen of a few pixels), each thinned, run, joined and traced
// ---------------------------------------------------------------------------------------------------------------
if (want('trace')) {
    const r = derive('parity', 'script', 'trace');
    const inkOf = (W, H, f) => { const a = []; for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) a.push(f(x, y) ? 1 : 0); return a; };
    const segNear = (p, a, b) => { const L2 = (b[0] - a[0]) ** 2 + (b[1] - a[1]) ** 2 || 1e-9, u = Math.max(0, Math.min(1, ((p[0] - a[0]) * (b[0] - a[0]) + (p[1] - a[1]) * (b[1] - a[1])) / L2)); return Math.hypot(p[0] - a[0] - u * (b[0] - a[0]), p[1] - a[1] - u * (b[1] - a[1])); };
    const inks = [];
    const W = 120;
    inks.push([inkOf(W, W, (x, y) => (Math.abs(x - 60) < 5 && y > 15 && y < 105) || (Math.abs(y - 60) < 5 && x > 15 && x < 105)), W, W]);
    inks.push([inkOf(W, W, (x, y) => { const q = Math.hypot(x - 60, y - 60); return q > 30 && q < 38; }), W, W]);
    inks.push([inkOf(W, W, (x, y) => (Math.abs(x - 60) < 4 && y > 30 && y < 105) || (Math.abs(y - 30) < 4 && x > 20 && x < 100) || Math.hypot(x - 95, y - 95) < 4), W, W]);
    inks.push([inkOf(W, W, (x, y) => [[[24, 110], [60, 14]], [[60, 14], [96, 110]], [[39, 72], [81, 72]]].some(([a, b]) => segNear([x, y], a, b) < 5) || Math.hypot(x - 60, y - 104) < 3), W, W]);
    inks.push([inkOf(10, 6, () => 0), 10, 6]);
    inks.push([inkOf(9, 9, (x, y) => x === 4 && y === 4), 9, 9]);
    for (const [i, g] of glyphs.entries()) {
        if (i % 25 !== 3) continue;
        const w = r.int(50, 100), h = r.bool(0.7) ? w : r.int(40, 100), pen = r.float(1.5, 5);
        const lines = S.sampled(S.fit(g), 8).map((l) => l.map(([x, y]) => [x * w, y * h]));
        inks.push([inkOf(w, h, (x, y) => lines.some((l) => l.some((q, k) => (k === 0 ? Math.hypot(x - q[0], y - q[1]) < pen : segNear([x, y], l[k - 1], q) < pen)))), w, h]);
    }
    for (const [ink, w, h] of inks) {
        run('trace.thin', [ink, w, h], (a, w, h) => Array.from(T.thin(Uint8Array.from(a), w, h)));
        const sk = Array.from(T.thin(Uint8Array.from(ink), w, h));
        run('trace.runs', [sk, w, h], T.runs);
        const rs = T.runs(Uint8Array.from(sk), w, h);
        run('trace.joinThrough', [rs, r.pick([2, 3, 4])], T.joinThrough);
        run('trace.traceInk', [ink, w, h], T.traceInk);
        run('trace.traceInk', [ink, w, h, { tolerance: r.pick([0.005, 0.02]), spur: r.pick([0.02, 0.1]) }], T.traceInk);
    }
    for (let k = 0; k < 60; k++) { const n = r.int(0, 3000), lo = r.int(0, 200), hi = r.int(lo, 255); run('trace.otsu', [Array.from({ length: n }, () => r.int(lo, hi))], T.otsu); }
}

// ---------------------------------------------------------------------------------------------------------------
// logo and hiero: the build's Dahen word-sign chain (scripts/build-scripts.js DAHEN, specs copied without their
// notes) on the real language states, and the Areoix Lie hieroglyphs on an invented donor; the glyph changes on
// every stage's glyphs. States go once (logo.setState) as the part the word-signs read.
// ---------------------------------------------------------------------------------------------------------------
if (want('logo') || want('hiero')) {
    const { stateInWorld } = await import('../world.js');
    const { inventScript } = await import('../../js/engine/script/adopt.js');
    const SEED = 'scripts/0001';
    const slim = (st) => ({ langId: st.langId, consonants: st.inventory.consonants.map((c) => c.ipa), entries: st.entries.map((e) => ({
        id: e.id, gloss: e.gloss, ipa: e.ipa, form: (e.form || []).map((q) => ({ ipa: q.ipa, type: q.type })), core: !!e.core, rank: e.rank ?? null, domain: e.domain, pos: e.pos,
        retired: !!e.retired, paradigm: !!e.paradigm, sameWordAs: !!e.sameWordAs, wider: !!e.wider, derivedFrom: e.derivedFrom ? { base: e.derivedFrom.base, affix: e.derivedFrom.affix } : null })) });
    const states = new Map();
    const stateOf = (lang, year) => {
        const k = lang + '@' + year;
        if (!states.has(k)) { const st = stateInWorld(lang, year); states.set(k, st); cases.push({ fn: 'logo.setState', args: [k, slim(st)], out: null }); }
        return [k, states.get(k)];
    };
    const STEP = { straighten: (g, r, o) => E.straighten(g, r, o), drift: (g, r, a) => E.drift(g, r, a), roundOut: (g) => LG.roundOut(g), sealify: (g) => LG.sealify(g), standardise: (g) => E.standardise(g),
        squareRings: (g) => LG.squareRings(g), libian: (g, r, o) => LG.libian(g, r, o), regularise: (g) => LG.regularise(g), kaishu: (g) => LG.kaishu(g), typeset: (g, r, o) => E.typeset(g, o), finish: (g, r, o) => E.finish(g, o),
        contract: (g, r, o) => LG.contract(g, r, o), simplify: (g, r, o) => E.simplify(g, r, o) };
    const DAHEN = [
        { id: 'dah-proto', name: 'Dahen proto-writing', year: -6600, stateYear: -4500, lang: 'proto-dahen-kino', op: 'logo', ductus: 'incised', direction: 'ttb', type: 'pictographic', pictures: 18, picturesOnly: true },
        { id: 'dah-oracle', name: 'Dahen bone script', year: -3200, lang: 'proto-dahen-kino', parent: 'dah-proto', op: 'logo', ductus: 'incised', direction: 'ttb', grow: 260, stand: true, steps: [['straighten', { snap: 0 }], ['drift', 0.02]] },
        { id: 'dah-bronze', name: 'Dahen bronze script', year: -2000, lang: 'old-dahen', parent: 'dah-oracle', op: 'logo', ductus: 'cast', direction: 'ttb', grow: 220, steps: [['roundOut'], ['drift', 0.015]] },
        { id: 'dah-seal', name: 'Dehlan seal script', year: -207, lang: 'middle-dahen', parent: 'dah-bronze', op: 'logo', ductus: 'seal', direction: 'ttb', grow: 200, steps: [['sealify'], ['standardise']] },
        { id: 'dah-clerical', name: 'Dahen clerical script', year: 60, lang: 'middle-dahen', parent: 'dah-seal', op: 'logo', ductus: 'brush', direction: 'ttb', grow: 150, radicalForms: true, tellApart: true, steps: [['squareRings'], ['libian', { maxStrokes: 9 }], ['regularise']] },
        { id: 'dah-regular', name: 'Dahen regular script', year: 400, lang: 'dahen', parent: 'dah-clerical', op: 'logo', ductus: 'brush', direction: 'ttb', grow: 120, radicalForms: true, steps: [['kaishu'], ['regularise']] },
        { id: 'dah-print', name: 'Dahen script in print', year: 1050, lang: 'dahen', parent: 'dah-regular', op: 'logo', ductus: 'song', direction: 'ttb', grow: 80, radicalForms: true, steps: [['typeset', { maxStrokes: 12, grid: 24, snapDeg: 12 }], ['finish', { maxStrokes: 12 }]] },
        { id: 'dah-mod', name: 'Simplified Dahen script', year: 1700, lang: 'standard-dahen', parent: 'dah-print', op: 'logo', ductus: 'type', direction: 'ltr', grow: 30, radicalForms: true, simplified: true, tellApart: true, steps: [['typeset', { maxStrokes: 9, grid: 24 }], ['finish', { maxStrokes: 12 }]] },
        { id: 'san', name: 'Sanagaran script', year: 800, lang: 'sanagaran', parent: 'dah-regular', op: 'logo-adopt', ductus: 'brush', direction: 'ttb' },
        { id: 'san-print', name: 'Sanagaran script in print', year: 1500, lang: 'sanagaran', parent: 'san', op: 'logo', ductus: 'song', direction: 'ttb', grow: 40, radicalForms: true, steps: [['typeset', { maxStrokes: 12, grid: 24, snapDeg: 12 }], ['finish', { maxStrokes: 12 }]] },
        { id: 'kas', name: 'Kaastini script', year: 1050, lang: 'kaastini', parent: 'dah-regular', op: 'logo-adopt', ductus: 'brush', direction: 'ttb' },
        { id: 'kas-mod', name: 'Kaastini script', year: 1700, lang: 'kaastini', parent: 'kas', op: 'logo', ductus: 'type', direction: 'ttb', grow: 20, radicalForms: true, steps: [['typeset', { maxStrokes: 12 }], ['finish', { maxStrokes: 12 }]] },
    ];
    const built = new Map();
    const logoGlyphs = [];
    const callStage = (spec, parent, st, rngParts, forParts) => {
        const steps = (spec.steps || []).map(([k, o]) => (g, r) => STEP[k](g, r, o));
        const o = { id: spec.id, name: spec.name, year: spec.year, parent, state: st, rng: derive(...rngParts), steps, grow: spec.grow || 0, pictures: spec.pictures, picturesOnly: spec.picturesOnly, stand: spec.stand, tellApart: spec.tellApart, ductus: spec.ductus, direction: spec.direction, type: spec.type, radicalForms: spec.radicalForms, simplified: spec.simplified };
        if (forParts) o.rngFor = (key) => derive(...forParts, key);
        return LG.logoStage(o);
    };
    const optsOf = (spec) => { const o = { ...spec }; delete o.parent; delete o.lang; delete o.op; delete o.stateYear; return o; };
    if (want('logo')) for (const spec of DAHEN) {
        const [k, st] = stateOf(spec.lang, spec.stateYear ?? spec.year);
        const parent = spec.parent ? built.get(spec.parent) : null;
        const pc = parent ? copy(parent) : null;
        let stage;
        if (spec.op === 'logo-adopt') {
            stage = LG.logoAdopt({ id: spec.id, name: spec.name, year: spec.year, donor: pc, state: st, ductus: spec.ductus, direction: spec.direction });
            cases.push({ fn: 'logo.logoAdopt', args: [optsOf(spec), pc, k], out: copy(stage) });
        } else {
            stage = callStage(spec, pc, st, [SEED, spec.id], [SEED, spec.id]);
            cases.push({ fn: 'logo.logoStage', args: [optsOf(spec), pc, k, [SEED, spec.id], [SEED, spec.id]], out: copy(stage) });
            if (spec.id === 'dah-oracle' || spec.id === 'dah-clerical' || spec.id === 'dah-mod') {
                const alt = { ...spec, grow: Math.min(spec.grow, 60) };
                const s2 = callStage(alt, copy(pc), st, ['parity', 'logo', spec.id], null);
                cases.push({ fn: 'logo.logoStage', args: [optsOf(alt), pc, k, ['parity', 'logo', spec.id], null], out: copy(s2) });
            }
        }
        built.set(spec.id, copy(stage));
        for (const x of stage.signs) if (x.glyph) logoGlyphs.push(copy(x.glyph));
        // wordOf and soundLike on this state
        const r = derive('parity', 'logo', 'words', spec.id);
        for (let i = 0; i < 60; i++) { const e = r.pick(st.entries); run('logo.wordOf', [k, r.bool(0.8) ? e.gloss : 'no such gloss'], (k2, g) => { const w = LG.wordOf(st, g); return w ? w.id : null; }); }
        const forms = st.entries.map((e) => (e.form || []).map((q) => ({ ipa: q.ipa, type: q.type })));
        for (let i = 0; i < 300; i++) run('logo.soundLike', [r.pick(forms), r.bool(0.05) ? null : r.pick(forms)], LG.soundLike);
    }
    if (want('logo')) {
        const r = derive('parity', 'logo', 'glyphs');
        const pool = [...logoGlyphs.filter((_, i) => i % 7 === 0), ...glyphs.filter((_, i) => i % 3 === 0)];
        for (const [i, g] of pool.entries()) {
            for (const f of ['squareRings', 'standUp', 'roundOut', 'sealify', 'regularise', 'kaishu']) run('logo.' + f, [g], LG[f]);
            run('logo.libian', [g, ['parity', 'libian', String(i)], r.pick([undefined, { maxStrokes: 9 }, { maxStrokes: 4, grid: 8, wide: 1.1 }])], (g, p, o) => LG.libian(g, derive(...p), o));
            run('logo.contract', [g, r.pick([undefined, { maxStrokes: 5, reach: 0.12 }, { maxStrokes: 2, reach: 0.4 }])], (g, o) => LG.contract(g, null, o));
            run('logo.compose', [g, r.pick(pool), r.pick(['left', 'top', 'bottom', 'enclose'])], LG.compose);
        }
        cases.push({ fn: 'logo.RADICAL', args: [], out: copy(LG.RADICAL) });
        cases.push({ fn: 'logo.STANDING', args: [], out: [...LG.STANDING] });
    }
    if (want('hiero')) {
        const [k0, st0] = stateOf('proto-arten', -900);
        const donor = copy(inventScript({ id: 'are-proto', name: 'Areoix Lie proto-writing', year: -900, state: st0, rng: derive(SEED, 'are-proto'), ductus: 'painted', direction: 'rtl', vary: 0.04, byUse: true }));
        const [k1, st1] = stateOf('arten', -500);
        const opts = { id: 'are-hiero', name: 'Arten hieroglyphs', year: -500, ductus: 'relief', direction: 'rtl' };
        const stage = HI.hieroScript({ ...opts, donor: copy(donor), state: st1, rng: derive(SEED, 'are-hiero') });
        cases.push({ fn: 'hiero.hieroScript', args: [opts, donor, k1], out: copy(stage) });
        for (const lang of ['proto-arten', 'arten']) { const [k2, st2] = stateOf(lang, lang === 'arten' ? 100 : -900); const o2 = { id: 'x-' + lang, year: 5 }; cases.push({ fn: 'hiero.hieroScript', args: [o2, donor, k2], out: copy(HI.hieroScript({ ...o2, donor: copy(donor), state: st2 })) }); }
        const next = { id: 'are-hieratic', name: 'Arten hieratic', signs: [] };
        run('hiero.carryReadings', [next, copy(stage)], HI.carryReadings);
        run('hiero.carryReadings', [next, donor], HI.carryReadings);
        run('hiero.carryReadings', [{ id: 'y' }, { consonantSigns: { p: 'a:b:c' }, logoMark: 'a:stroke' }], HI.carryReadings);
    }
}

write('script', cases, process.argv.slice(2).find((a, i, all) => !a.startsWith('--') && all[i - 1] !== '--only'));
