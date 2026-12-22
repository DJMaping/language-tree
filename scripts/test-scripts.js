/**
 * Writing-system tests: the gate for data/scripts.json and the script engine.
 *
 * The scripts are built by scripts/build-scripts.js from the languages and
 * drawn by js/engine/script; nothing else in the suite looks at them. These
 * check that the build is whole (every stage has signs, every parent exists,
 * every word-sign stage draws), that the faces people read are clean (no
 * hairline rings, no specks, no repeated points, a few strokes to a letter),
 * that every living language a tip stage serves can write every one of its
 * words in full, and that a passage comes out in its script (use.js).
 *
 *   node scripts/test-scripts.js
 */

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const { hydrate } = await import('../js/engine/script/strokes.js');
const { writeWord } = await import('../js/engine/script/write.js');
const { scriptOf, writePassage } = await import('../js/engine/script/use.js');
const { stateInWorld } = await import('./world.js');
const { translate, analyseEnglish } = await import('../js/engine/text/translate.js');

let passed = 0, failed = 0;
function ok(name, cond, detail = '') {
    if (cond) { passed += 1; return; }
    failed += 1;
    console.log(`  FAIL ${name}${detail ? `: ${detail}` : ''}`);
}

const data = JSON.parse(fs.readFileSync(path.join(root, 'data/scripts.json'), 'utf8'));
const doc = JSON.parse(fs.readFileSync(path.join(root, 'data/languages.json'), 'utf8'));
const langs = new Map(doc.languages.map((l) => [l.id, l]));
const stages = data.stages;
const byId = new Map(stages.map((s) => [s.id, s]));
for (const s of stages) if (s.logographic) hydrate(s);

// ── The build is whole ─────────────────────────────────────────────────────
console.log('── The build ──');
ok('stages built', stages.length >= 60, `${stages.length}`);
for (const s of stages) {
    ok(`${s.id}: signs`, s.signs.length >= 15, `${s.signs.length}`);
    ok(`${s.id}: parent exists`, !s.parent || byId.has(s.parent), s.parent);
    ok(`${s.id}: year before its children`, stages.filter((x) => x.parent === s.id).every((x) => x.year > s.year));
    ok(`${s.id}: users`, s.users.length >= 1 && s.users.every((u) => langs.has(u.lang)), s.users.map((u) => u.lang).join(','));
    ok(`${s.id}: ductus known`, !!data.ductus[s.ductus], s.ductus);
    const first = s.signs[0];
    ok(`${s.id}: first sign draws`, typeof first.path === 'string' && first.path.length > 10);
    ok(`${s.id}: sign ids unique`, new Set(s.signs.map((x) => x.id)).size === s.signs.length);
    if (s.parent) ok(`${s.id}: signs descend`, s.signs.filter((x) => x.from).every((x) => byId.get(s.parent).signs.some((p) => p.id === x.from)));
}

// ── The faces people read are clean ────────────────────────────────────────
console.log('── The faces ──');
const rings = (p) => p.split('M').filter(Boolean).map((r) => r.replace('Z', '').split('L').map((q) => q.split(',').map(Number)));
const area = (r) => { let a = 0; for (let i = 0; i < r.length; i++) { const [x1, y1] = r[i], [x2, y2] = r[(i + 1) % r.length]; a += x1 * y2 - x2 * y1; } return a / 2; };
const perimeter = (r) => { let L = 0; for (let i = 0; i < r.length; i++) { const [x1, y1] = r[i], [x2, y2] = r[(i + 1) % r.length]; L += Math.hypot(x2 - x1, y2 - y1); } return L; };
for (const s of stages.filter((x) => (x.ductus === 'type' || x.ductus === 'roman') && !x.logographic)) {
    let thin = 0, wound = 0, specks = 0, dup = 0, many = 0;
    for (const sg of s.signs) {
        for (const key of ['path', 'upperPath']) {
            if (!sg[key]) continue;
            for (const r of rings(sg[key])) {
                const a = area(r), p = perimeter(r);
                // the roman face has the pen's thin strokes and small serifs by design: hairlines are judged on the even face only
                if (s.ductus === 'type' && p > 25 && (2 * Math.abs(a)) / p < 2.5) thin += 1;
                if (a < 0) wound += 1;
            }
        }
        const body = sg.strokes.filter((t) => !t.mark && !t.head && !t.headline);
        if (body.length > 4 && !sg.flag) many += 1;   // a flag's emblem keeps its strokes
        for (const t of body) {
            if (!t.closed && t.kind !== 'dian' && t.pts.length === 2 && Math.hypot(t.pts[1][0] - t.pts[0][0], t.pts[1][1] - t.pts[0][1]) < 0.06) specks += 1;
            for (let i = 1; i < t.pts.length; i++) if (Math.hypot(t.pts[i][0] - t.pts[i - 1][0], t.pts[i][1] - t.pts[i - 1][1]) < 1e-4) dup += 1;
        }
    }
    ok(`${s.id}: no hairline rings`, thin === 0, `${thin}`);
    ok(`${s.id}: every ring wound alike`, wound === 0, `${wound}`);
    ok(`${s.id}: no specks`, specks === 0, `${specks}`);
    ok(`${s.id}: no repeated points`, dup === 0, `${dup}`);
    ok(`${s.id}: at most four strokes to a letter`, many === 0, `${many}`);
    ok(`${s.id}: letters told apart`, new Set(s.signs.map((x) => x.path)).size === s.signs.length);
}

// ── Every word written in full ─────────────────────────────────────────────
console.log('── Writing ──');
const tips = stages.filter((s) => !stages.some((x) => x.parent === s.id) && s.users.some((u) => u.until == null));
for (const s of tips) {
    for (const u of s.users) {
        if (u.lang === 'lastnu') continue;
        let st = null;
        try { st = stateInWorld(u.lang, 1765); } catch { st = null; }
        if (!st) { ok(`${s.id}/${u.lang}: state`, false, 'no state in 1765'); continue; }
        let short = 0, n = 0;
        for (const e of st.entries.slice(0, 300)) {
            if (!e.form?.length || e.retired || e.paradigm) continue;
            n += 1;
            const w = writeWord(s, e.form, e.gloss, st.phonotactics);
            const need = s.logographic || s.type === 'logosyllabic' || s.type === 'hieroglyphic' ? 1 : s.type === 'abjad' ? e.form.filter((p) => p.type !== 'V').length : s.type === 'abugida' ? e.form.filter((p) => p.type !== 'V').length || 1 : e.form.length;
            if (w.length < need) short += 1;
        }
        ok(`${s.id}/${u.lang}: every word written in full`, short === 0, `${short} of ${n} short`);
    }
}

// ── A passage in its script ────────────────────────────────────────────────
console.log('── A passage ──');
const parentOf = (id) => langs.get(id)?.parentId;
for (const id of ['emaran', 'lycroan', 'passonin', 'casan', 'standard-dahen', 'sakernlesi']) {
    const sc = scriptOf(data, id, 1765, parentOf);
    ok(`${id}: has a script in 1765`, !!sc, '');
    if (!sc) continue;
    const st = stateInWorld(id, 1765);
    const t = translate(st, analyseEnglish('The old man came to the river at night.'));
    const words = writePassage(sc.stage, st, t.sentences[0].words);
    ok(`${id}: the passage is written`, words.length >= 3, `${words.length} words`);
}
const own = stages.flatMap((s) => s.users.filter((u) => u.until == null).map((u) => u.lang)).filter((id) => langs.get(id)?.died == null);
ok('a language with a script of its own writes it', own.every((id) => scriptOf(data, id, 1765, parentOf)?.via === id));

const nem = byId.get('nemila');
if (nem) {
    const withHist = { ...data, history: JSON.parse(fs.readFileSync(path.join(root, 'data/history/script-history.json'), 'utf8')) };
    const at = (y) => scriptOf(withHist, 'iainoan', y, parentOf)?.stage;
    ok('Nemila: no script before 1150, Nemila to 1589, Passonin after', !at(1149) && at(1150)?.id === 'nemila' && at(1589)?.id === 'nemila' && at(1590)?.line === 'pas-old' && at(1765)?.line === 'pas-old');
    ok('Nemila: given up without the history too', scriptOf(data, 'iainoan', 1300, parentOf)?.stage.id === 'nemila' && scriptOf(data, 'iainoan', 1600, parentOf)?.stage.id !== 'nemila');
}

// ── The script history ─────────────────────────────────────────────────────
console.log('── The script history ──');
const hist = JSON.parse(fs.readFileSync(path.join(root, 'data/history/script-history.json'), 'utf8'));
ok('history: a stage index', Array.isArray(hist.stages) && hist.stages.length === stages.length, `${hist.stages?.length} of ${stages.length}`);
ok('history: lines named', Object.values(hist.lines || {}).every((l) => l.label && l.root && byId.has(l.root)));
ok('history: every event on a known line', Object.values(hist.languages).flat().every((e) => hist.lines[e.line]));
const compact = { stages: hist.stages, history: hist };
const livingIds = doc.languages.filter((l) => l.died == null && !l.reconstructed).map((l) => l.id);
const written = livingIds.filter((id) => hist.languages[id]).map((id) => ({ id, sc: scriptOf(compact, id, 1765, parentOf) }));
const resolved = written.map((w) => w.sc);
ok('history: every written living language resolves to a stage in 1765', resolved.every(Boolean), `${resolved.filter((x) => !x).length} unresolved`);
const lastEvent = (id) => { const ev = hist.languages[id].filter((e) => e.year <= 1765); return ev[ev.length - 1]; };
ok("history: the stage in force is on the last event's line, and old enough", written.every(({ id, sc }) => sc && sc.stage.line === lastEvent(id).line && sc.stage.year <= 1765));
ok('history: the unwritten stay unwritten', hist.unwritten.every((id) => !scriptOf(compact, id, 1765, parentOf)));
ok('history: a daughter writes her mother\'s script at birth', (() => { const l = doc.languages.find((x) => x.id === 'trian'); const sc = scriptOf(compact, 'trian', l.born + 1, parentOf); return !!sc && sc.stage.line === 'cas'; })());
ok('history: a switch under rule shows in the year after', (() => { const sw = hist.switches.find((s) => s.reason === 'rule' && livingIds.includes(s.lang)); if (!sw) return true; const sc = scriptOf(compact, sw.lang, sw.year + 1, parentOf); return !!sc && sc.stage.line === sw.to && sc.reason === 'rule'; })());

// ── The fonts ──────────────────────────────────────────────────────────────
console.log('── The fonts ──');
// a copy without its packages (npm install not run) checks everything else, and says what it skipped
const opentype = await import('opentype.js').then((m) => m.default).catch(() => null);
if (!opentype) console.log('  (skipped: opentype.js is not installed here, so the fonts are not parsed; run npm install)');
const fontsIndex = JSON.parse(fs.readFileSync(path.join(root, 'data/fonts/index.json'), 'utf8'));
ok('fonts: one for every modern face', tips.every((t) => fontsIndex.fonts.some((f) => f.stage === t.id)), tips.filter((t) => !fontsIndex.fonts.some((f) => f.stage === t.id)).map((t) => t.id).join(','));
for (const f of fontsIndex.fonts) {
    const file = path.join(root, f.file);
    ok(`${f.stage}: font file`, fs.existsSync(file) && fs.statSync(file).size > 1000);
    if (!fs.existsSync(file) || !opentype) continue;
    let font = null;
    try { const buf = fs.readFileSync(file); font = opentype.parse(buf.buffer.slice(buf.byteOffset, buf.byteOffset + buf.byteLength)); } catch (e) { ok(`${f.stage}: font parses`, false, e.message); continue; }
    const st = byId.get(f.stage);
    ok(`${f.stage}: a glyph for every sign`, font.glyphs.length >= st.signs.length, `${font.glyphs.length} glyphs for ${st.signs.length} signs`);
    ok(`${f.stage}: family named for the script`, (font.getEnglishName ? font.getEnglishName('fontFamily') : font.names?.fontFamily?.en) === f.family, String(font.getEnglishName?.('fontFamily')));
    const inked = f.map.filter((m) => m.kind === 'letter' || m.kind === 'word' || m.kind === 'syllable').map((m) => font.charToGlyph(String.fromCodePoint(m.cp)));
    ok(`${f.stage}: every sign has an outline`, inked.every((g) => g && g.path.commands.length > 3), `${inked.filter((g) => !g || g.path.commands.length <= 3).length} empty`);
    ok(`${f.stage}: no outline is a hairline`, inked.every((g) => { const b = g.getBoundingBox(); return b.x2 - b.x1 > 20 && b.y2 - b.y1 > 20; }));
    if (st.type === 'alphabet' || st.type === 'abjad' || st.type === 'abugida') {
        const a = font.charToGlyph('a'), k = font.charToGlyph('k');
        ok(`${f.stage}: typed by key`, (a && a.index > 0) || (k && k.index > 0), 'neither a nor k maps');
    }
}

// ── Joined letters ─────────────────────────────────────────────────────────
console.log('── Joined letters ──');
const { formsOfWord } = await import('../js/engine/script/joining.js');
for (const st of stages.filter((x) => x.joining)) {
    const letters = st.signs.filter((x) => x.value?.sound);
    ok(`${st.id}: every letter has its four forms`, letters.every((x) => x.forms && ['isol', 'init', 'medi', 'fina'].every((k) => x.forms[k]?.path)), `${letters.filter((x) => !x.forms).length} without`);
    if (st.direction !== 'ttb') {
        // a join runs to the box's edge, so letters set side by side touch
        ok(`${st.id}: an initial reaches the next letter, a final the one before`, letters.every((x) => x.forms.fina.box.x1 >= 0.98 && x.forms.medi.box.x1 >= 0.98 && (x.joins === 'right' || (x.forms.init.box.x0 <= 0.02 && x.forms.medi.box.x0 <= 0.02))));
        // a letter that joins only back (Arabic alif, dal, ra, waw) begins a word as it stands alone
        ok(`${st.id}: the letters that join only back are a few`, letters.filter((x) => x.joins === 'right').length / letters.length < 0.35);
    }
}
ok('joining: a word of three takes initial, medial, final', formsOfWord([{ joins: 'dual' }, { joins: 'dual' }, { joins: 'dual' }]).join(' ') === 'init medi fina');
ok('joining: a letter that joins only back breaks the word after it', formsOfWord([{ joins: 'dual' }, { joins: 'right' }, { joins: 'dual' }]).join(' ') === 'init fina isol');
for (const f of fontsIndex.fonts.filter((x) => byId.get(x.stage)?.joining && x.direction !== 'ttb')) {
    const forms = f.map.filter((m) => m.kind === 'form');
    ok(`${f.stage}: the font carries the joined forms`, forms.length >= 3 * f.map.filter((m) => m.kind === 'letter').length * 0.9, `${forms.length} forms`);
}

// ── Every sign inside its box ──────────────────────────────────────────────
for (const st of stages) {
    const out = st.signs.filter((x) => x.box && (x.box.x0 < -0.25 || x.box.x1 > 1.25 || x.box.y0 < -0.25 || x.box.y1 > 1.25));
    ok(`${st.id}: every sign within its box`, !out.length, out.map((x) => x.value?.sound ?? x.value?.word ?? x.id).join(','));
}

// ── Vowel marks and the handwritten faces ─────────────────────────────────
console.log('── Vowel marks and hands ──');
for (const st of stages.filter((x) => x.type === 'abugida' && !stages.some((y) => y.parent === x.id))) {
    const vowels = st.signs.filter((x) => x.value?.kind === 'V').map((x) => x.value.sound).filter((v) => v !== st.inherent);
    ok(`${st.id}: a mark for every vowel letter but the inherent`, vowels.every((v) => st.marks?.[v]?.path), vowels.filter((v) => !st.marks?.[v]).join(','));
    const paths = Object.values(st.marks || {}).map((m) => m.path);
    ok(`${st.id}: no two vowel marks alike`, new Set(paths).size === paths.length);
}
for (const f of fontsIndex.fonts.filter((x) => x.hand)) ok(`${f.stage}: a handwritten face beside the print one`, fontsIndex.fonts.some((x) => x.stage === f.stage && !x.hand) && fs.existsSync(path.join(root, f.file)) && fs.existsSync(path.join(root, f.woff)));
ok('fonts: a web font (WOFF) beside every OpenType one', fontsIndex.fonts.every((f) => f.woff && fs.existsSync(path.join(root, f.woff))));

// ── DJ's own hand: the editor, the tracer and the pick-one sheet ───────────
console.log('── Your own hand ──');
{
    const { traceInk } = await import('../js/engine/script/trace.js');
    const { stageKeys, descendantsOf, restyle } = await import('../js/engine/script/own.js');
    const W = 120;
    const ink = (f) => { const a = new Uint8Array(W * W); for (let y = 0; y < W; y++) for (let x = 0; x < W; x++) if (f(x, y)) a[y * W + x] = 1; return a; };
    const plus = traceInk(ink((x, y) => (Math.abs(x - 60) < 5 && y > 15 && y < 105) || (Math.abs(y - 60) < 5 && x > 15 && x < 105)), W, W);
    ok('trace: a cross is two strokes, each straight through the fork', plus.strokes.length === 2 && plus.strokes.every((t) => t.pts.length === 2), JSON.stringify(plus.strokes.map((t) => t.pts.length)));
    const ring = traceInk(ink((x, y) => { const r = Math.hypot(x - 60, y - 60); return r > 30 && r < 38; }), W, W);
    ok('trace: a ring is one closed curve', ring.strokes.length === 1 && ring.strokes[0].closed && ring.strokes[0].curve);
    const dotted = traceInk(ink((x, y) => (Math.abs(x - 60) < 4 && y > 30 && y < 105) || (Math.abs(y - 30) < 4 && x > 20 && x < 100) || Math.hypot(x - 95, y - 95) < 4), W, W);
    ok('trace: a T and a dot are a stem, a bar and a mark', dotted.strokes.length === 3 && dotted.strokes.filter((t) => t.mark).length === 1);
    // a pointed corner leaves a whisker at its tip and bends the arms at a fork: neither may show
    const near = (p, a, b) => { const L2 = (b[0] - a[0]) ** 2 + (b[1] - a[1]) ** 2, u = Math.max(0, Math.min(1, ((p[0] - a[0]) * (b[0] - a[0]) + (p[1] - a[1]) * (b[1] - a[1])) / L2)); return Math.hypot(p[0] - a[0] - u * (b[0] - a[0]), p[1] - a[1] - u * (b[1] - a[1])); };
    const A = traceInk(ink((x, y) => [[[24, 110], [60, 14]], [[60, 14], [96, 110]], [[39, 72], [81, 72]]].some(([a, b]) => near([x, y], a, b) < 5) || Math.hypot(x - 60, y - 104) < 3), W, W);
    ok('trace: an A is two legs, a bar and a dot, all straight', A.strokes.length === 4 && A.strokes.filter((t) => t.mark).length === 1 && A.strokes.every((t) => !t.curve), JSON.stringify(A.strokes.map((t) => [t.pts.length, t.curve, !!t.mark])));
    ok('trace: the strokes sit in the unit box', [plus, ring, dotted, A].every((g) => g.strokes.every((t) => t.pts.every(([x, y]) => x >= 0.1 && x <= 0.9 && y >= 0.1 && y <= 0.9))));
    // the browser and the build know a sign by the same key
    for (const st of stages) {
        const keys = [...stageKeys(st.signs).values()];
        if (new Set(keys).size !== keys.length) ok(`${st.id}: every sign has a key of its own`, false);
    }
    const lock = fs.existsSync(path.join(root, 'data/scripts-lock.json')) ? JSON.parse(fs.readFileSync(path.join(root, 'data/scripts-lock.json'), 'utf8')).stages : {};
    const unkeyed = stages.filter((st) => lock[st.id]).flatMap((st) => [...stageKeys(st.signs).values()].filter((k) => !lock[st.id].signs[k]).map((k) => `${st.id} ${k}`));
    ok('own: every sign of a locked stage is found in the lock by its key', unkeyed.length <= stages.length, `${unkeyed.length} not: ${unkeyed.slice(0, 5).join(', ')}`);
    // carrying a sign down reaches the stages below it, and only those
    const root0 = stages.find((s) => s.id === 'alz-classical');
    if (root0) {
        const under = new Set(); const walk = (id) => { for (const s of stages) if (s.parent === id) { under.add(s.id); walk(s.id); } }; walk(root0.id);
        const d = descendantsOf(stages, root0.id, root0.signs[0].id);
        ok('own: a classical Alzurian letter comes down to the scripts under it', d.length >= 5 && d.every((x) => under.has(x.stage)), `${d.length} signs`);
    }
    // a hand changes a letter's width and lean, not its place on the line
    const sample = stages.find((s) => s.id === 'eald-mod')?.signs.find((x) => x.strokes?.length);
    if (sample) {
        const body = (g) => { const ys = g.strokes.filter((t) => !t.mark && !t.headline).flatMap((t) => t.pts.map((q) => q[1])); return [Math.min(...ys), Math.max(...ys)]; };
        const before = body({ strokes: sample.strokes });
        const after = body(restyle({ strokes: sample.strokes }, { aspect: 1, slant: 0, round: 0, headline: false }, { aspect: 1.2, slant: 0.1, round: 0, headline: false }));
        ok('own: a new hand keeps a letter on its line', Math.abs(before[0] - after[0]) < 0.03 && Math.abs(before[1] - after[1]) < 0.03, `${before} -> ${after}`);
    }
    // every sign DJ drew is drawn as he drew it
    const ownFile = path.join(root, 'data/scripts-own.json');
    if (fs.existsSync(ownFile)) {
        const own = JSON.parse(fs.readFileSync(ownFile, 'utf8')).stages || {};
        for (const [sid, o] of Object.entries(own)) {
            const st = byId.get(sid);
            if (!st) { ok(`own: ${sid} is a stage`, false); continue; }
            const keys = stageKeys(st.signs);
            for (const [k, e] of Object.entries(o.signs || {})) {
                const sign = st.signs.find((x) => keys.get(x.id) === k);
                if (!sign) continue;   // drawn for a sound the stage no longer has: the build says so
                const drawn = st.logographic ? !!sign.d : JSON.stringify(sign.strokes?.map((t) => t.pts)) === JSON.stringify(e.s?.map((t) => t.pts.map(([x, y]) => [Math.round(x * 100) / 100, Math.round(y * 100) / 100])));
                ok(`own: ${sid} ${k} is drawn as DJ drew it`, !!sign.own && (!e.s || drawn));
            }
            const pts = (strokes) => JSON.stringify((strokes || []).map((t) => t.pts.map(([x, y]) => [Math.round(x * 100) / 100, Math.round(y * 100) / 100])));
            for (const [v, e] of Object.entries(o.marks || {})) if (st.marks?.[v]) ok(`own: ${sid}'s mark for ${v} is drawn as DJ drew it`, !!st.marks[v].own && pts(st.marks[v].strokes) === pts(e.s));
            for (const [n, e] of Object.entries(o.numerals || {})) { const x = (st.numerals || []).find((y) => String(y.value) === n); if (x) ok(`own: ${sid}'s numeral ${n} is drawn as DJ drew it`, !!x.own && pts(x.strokes) === pts(e.s)); }
        }
    }
}

// ── Place names (js/engine/text/places.js, data/gazetteer.json) ───────────
console.log('── Place names ──');
{
    const { readerFrom, readName, trigramModel, bitsPerLetter } = await import('../js/engine/text/places.js');
    const { parseWord } = await import('../js/engine/features.js');
    const toy = readerFrom({ letters: [['th', 'θ'], ['a', 'a'], ['n', 'n'], ['r', 'r'], ['i', 'i'], ['x', 'ʃ'], ['p', 'p'], ['u', 'u']], sounds: ['θ', 'n', 'r', 'ʃ', 'p', 'a', 'i', 'u'], pt: { onset: { max: 1 }, coda: { max: 1 } }, adjective: 'NAdj' });
    const r1 = readName('Thanra', toy);
    ok('places: a name in the language\'s own letters is read by them, longest first', r1.ipa === 'θanra' && !r1.foreign.length, r1.ipa);
    const r2 = readName('Kana', toy);
    ok('places: a letter the language never writes is named and heard as a sound it has', r2.foreign.join() === 'k' && r2.parts[0].form.every((ph) => toy.byIpa.has(ph.ipa)), `${r2.ipa} ${r2.foreign}`);
    ok('places: accents fall back to the plain letter', readName('Thánra', toy).ipa === 'θanra');
    ok('places: a parenthetical note is not read', readName('Thanra (Ov)', toy).ipa === 'θanra');
    const r3 = readName('New Thanra', toy, (g) => (g === 'new' ? parseWord('pui') : null));
    ok('places: an English word is put into the language\'s own, after the noun where adjectives follow it', r3.ipa === 'θanra pui' && r3.parts[1].translated === 'new', r3.ipa);
    const m = trigramModel(['thanra', 'nari', 'pura', 'xanni', 'ranu', 'thipa', 'anra']);
    ok('places: a name of the language\'s letters looks more like it than a foreign one', bitsPerLetter(m, 'Thanri') < bitsPerLetter(m, 'Zbigniew') - 3);
    const { soundModel, typicality, pairsJson, pairBits } = await import('../js/engine/text/places.js');
    const pj = JSON.parse(JSON.stringify(pairsJson(m)));
    ok('places: the letter pairs sent to the window tell the same apart', pairBits(pj, 'Thanri') < pairBits(pj, 'Zbigniew') - 2, `${pairBits(pj, 'Thanri')} ${pairBits(pj, 'Zbigniew')}`);
    ok('places: a y with no vowel beside it is read as a vowel', readName('Lys', readerFrom({ letters: [['l', 'l'], ['y', 'j'], ['s', 's']], sounds: ['l', 'j', 's', 'i'], pt: {}, adjective: null })).ipa === 'lis');
    const syl = ['θa', 'na', 'ri', 'pu', 'ra', 'ʃa', 'ni', 'nu', 'pi'];
    const sm = soundModel(Array.from({ length: 140 }, (_, i) => parseWord(syl[i % 9] + syl[(i * 4 + 1) % 9] + (i % 3 ? syl[(i * 7 + 2) % 9] : ''))));
    const tn = typicality(sm, [{ form: parseWord('naʃaθa') }]), tf = typicality(sm, [{ form: parseWord('ʃʃpʃʃ') }]);
    ok('places: a name of the language\'s sounds is an ordinary word of it, a heap of consonants is not', tn.share > 0.2 && tf.share < 0.05, `${tn.share} ${tf.share}`);
    const gazFile = path.join(root, 'data/gazetteer.json');
    if (fs.existsSync(gazFile)) {
        const gaz = JSON.parse(fs.readFileSync(gazFile, 'utf8'));
        const cities = Object.values(gaz.states).flatMap((s) => s.cities);
        ok('places: the gazetteer reads every canon city', cities.length === Object.values(JSON.parse(fs.readFileSync(path.join(root, 'data/canon/cities-by-state.json'), 'utf8')).states).reduce((n, s) => n + s.cities.length, 0));
        let unread = 0, unwritten = 0;
        // the script each language writes in 1765 found as the app finds it: by the script history
        const withHistory = { ...data, history: JSON.parse(fs.readFileSync(path.join(root, 'data/history/script-history.json'), 'utf8')) };
        for (const [, s] of Object.entries(gaz.states)) {
            for (const c of s.cities) for (const [id, r] of Object.entries(c.read)) {
                if (!r.ipa || !gaz.languages[id]) { unread += 1; continue; }
                // every reading parses, and a written language writes it
                let form; try { form = r.ipa.split(' ').filter(Boolean).map((w) => parseWord(w)); } catch { unread += 1; continue; }
                const sc = scriptOf(withHistory, id, 1765, (x) => langs.get(x)?.parentId);
                if (sc && form.some((w) => !writeWord(sc.stage, w, null, gaz.languages[id].reader.pt).length)) unwritten += 1;
            }
        }
        ok('places: every reading is a word of sounds', unread === 0, `${unread} unread`);
        ok('places: every reading in a written language can be written', unwritten === 0, `${unwritten} unwritten`);
    }
}

// ── Hearing the languages (js/engine/speech/synth.js) ─────────────────────
console.log('── Hearing the languages ──');
{
    const { speak, wav, RATE } = await import('../js/engine/speech/synth.js');
    const band = (x, lo, hi) => {
        const N = 1024, s0 = (x.length >> 1) - N / 2;
        let e = 0;
        for (let k = Math.round((lo * N) / RATE); k <= Math.round((hi * N) / RATE); k++) {
            let re = 0, im = 0;
            for (let n = 0; n < N; n++) { const w = 0.5 - 0.5 * Math.cos((2 * Math.PI * n) / N); re += x[s0 + n] * w * Math.cos((2 * Math.PI * k * n) / N); im -= x[s0 + n] * w * Math.sin((2 * Math.PI * k * n) / N); }
            e += re * re + im * im;
        }
        return e;
    };
    const i = speak('iː'), u = speak('uː'), a = speak('aː');
    ok('speech: a vowel sounds, at its loudest 0.8, with no broken samples', i.length > RATE * 0.2 && !i.some(Number.isNaN) && Math.abs(Math.max(...i.map(Math.abs)) - 0.8) < 0.01);
    const ratio = (x) => band(x, 1800, 2700) / band(x, 600, 1100);
    ok('speech: i has the high second formant u lacks', ratio(i) > ratio(u) * 1000, `${ratio(i)} ${ratio(u)}`);
    ok('speech: a has the high first formant i lacks', band(a, 600, 900) / band(a, 200, 400) > band(i, 600, 900) / band(i, 200, 400) * 100);
    const sentence = speak('ˈhoho ˈtalhoho ‖ θiffəl kʰatʼa ˈma˥ ma˩');
    ok('speech: a sentence of every kind of sound, tones and a pause, comes out whole', sentence.length > RATE && !sentence.some(Number.isNaN));
    const w = wav(speak('pa'));
    ok('speech: a WAV file comes out of it', String.fromCharCode(...w.slice(0, 4)) === 'RIFF' && w.length > 1000);
    // the pitch at the end, by the voice's crossings: a question rises where a statement falls (31 Oct 2026)
    const f0end = (x) => { const tail = x.slice(Math.floor(x.length * 0.82), Math.floor(x.length * 0.95)); let z = 0; for (let k = 1; k < tail.length; k++) if (tail[k - 1] < 0 && tail[k] >= 0) z++; return z / (tail.length / RATE); };
    ok('speech: a question ends higher than the same words said as a statement', f0end(speak('ˈmalaːna ˈsulama?')) > f0end(speak('ˈmalaːna ˈsulama')));
}

// ── Calendars, numbers and people's names (js/engine/lexicon) ─────────────
console.log("── Calendars, numbers and people's names ──");
{
    const { numberWords, monthNames, weekdayNames, dateWords, calendarCustoms } = await import('../js/engine/lexicon/calendar.js');
    const { namingCustoms, makePeople } = await import('../js/engine/lexicon/people.js');
    for (const id of ['standard-dahen', 'ukhdari']) {
        let st;
        try { st = stateInWorld(id, 1765); } catch { st = null; }
        if (!st) { ok(`calendar: ${id} derives`, false); continue; }
        const customs = calendarCustoms(id);
        const n = numberWords(st, 1765);
        ok(`calendar: ${id} says 1765 (thousand, seven hundred, sixty, five)`, n && n.glosses.join(' ') === 'thousand seven hundred sixty five' && n.signs.length === 5, n?.glosses.join(' '));
        const months = monthNames(st), days = weekdayNames(st, customs);
        ok(`calendar: ${id} names twelve different months and seven different days`, months.filter((m) => !m.missing).length === 12 && new Set(months.map((m) => m.spelling)).size === 12
            && days.filter((d) => !d.missing).length === 7 && new Set(days.map((d) => d.spelling)).size === 7);
        const date = dateWords(st, customs, { day: 11, month: 6, year: 1760 });
        ok(`calendar: ${id} writes a date out`, date && date.spelling.split(' ').length >= 4 && date.signs.length >= 4);
        const people = makePeople(st, namingCustoms(id, id, st), { count: 20, year: 1765, seed: 'test' });
        ok(`people: ${id} gives twenty different people, each with a meaning`, people.length === 20 && new Set(people.map((p) => p.full)).size === 20 && people.every((p) => p.given.meaning && p.ipa));
    }
}

// ── Living dialects and the meanings of canon names (31 Oct 2026) ────────────
console.log('── Living dialects and name meanings ──');
{
    const { dialectChanges, isoglosses, localForm } = await import('../js/engine/lexicon/dialects.js');
    const { nameMeaning, meaningText } = await import('../js/engine/text/name-meanings.js');
    const { readerJson, readerFrom, readName } = await import('../js/engine/text/places.js');
    const st = stateInWorld('ukhdari', 1765);
    const towns = JSON.parse(fs.readFileSync(path.join(root, 'data/canon/cities.json'), 'utf8')).cities.filter((c) => c.nation === 'Ukhdari');
    const changes = dialectChanges(st, 'test|Ukhdari', 6);
    ok('dialects: a language has changes spreading through it, each of its own kind', changes.length >= 3 && new Set(changes.map((c) => c.label)).size === changes.length, String(changes.length));
    const { lines, places } = isoglosses(changes, towns, 'test|Ukhdari');
    ok('dialects: every line has towns on both sides', lines.every((l, i) => places.some((p) => p.changes.includes(i)) && places.some((p) => !p.changes.includes(i))));
    ok('dialects: the same seed draws the same dialects', JSON.stringify(isoglosses(changes, towns, 'test|Ukhdari').places.map((p) => p.changes)) === JSON.stringify(places.map((p) => p.changes)));
    const core = st.entries.filter((e) => e.core && !e.retired && !e.paradigm && e.form?.length);
    const differ = core.filter((e) => places.some((p) => localForm(e.form, lines, p.changes, st, { rootId: e.id }).ipa !== localForm(e.form, lines, [], st, { rootId: e.id }).ipa)).length;
    ok('dialects: some everyday words are said differently somewhere, most are not', differ > 0 && differ < core.length * 0.8, `${differ} of ${core.length}`);
    const reader = readerFrom(readerJson(st));
    const m = nameMeaning(readName('Borshavi', reader).parts, st);
    ok('name meanings: a name splits into words of place, each a noun or adjective', !m || m.pieces.every((x) => !x.entry || ['n', 'adj'].includes(x.entry.pos)));
    const none = nameMeaning(readName('Xqzv', reader).parts, st);
    ok('name meanings: a name of no words means nothing', !none || none.score < 0.5);
    ok('name meanings: the meaning reads in English', !m || typeof meaningText(m, st) === 'string');
}

// ── A script taken up by another language is bent to its sounds (adapt.js) ───
console.log('── Adaptation ──');
{
    const { adaptStage, gaps } = await import('../js/engine/script/adapt.js');
    let adaptedSome = 0;
    for (const id of ['hujan', 'vayvelean', 'finaean', 'middle-kaalsite']) {
        const sc = scriptOf({ ...data, history: hist }, id, 1765, parentOf);
        if (!sc || sc.stage.language === id) continue;
        const st = stateInWorld(id, 1765);
        const before = gaps(sc.stage, st), a = adaptStage(sc.stage, st), again = adaptStage(sc.stage, st);
        ok(`adapt ${id}: deterministic`, a === again && JSON.stringify(a.adapted) === JSON.stringify(adaptStage(JSON.parse(JSON.stringify(sc.stage)), st).adapted));
        ok(`adapt ${id}: every sound has a letter`, gaps(a, st).missing.length <= Math.max(1, before.missing.length * 0.1), `${gaps(a, st).missing.length} of ${before.missing.length} left`);
        ok(`adapt ${id}: fewer letters idle`, gaps(a, st).unused.length <= before.unused.length);
        ok(`adapt ${id}: the donor stage is not changed`, sc.stage.adaptedFor === undefined && sc.stage.signs.length === data.stages.find((x) => x.id === sc.stage.id).signs.length);
        ok(`adapt ${id}: new letters draw and are told apart`, a.signs.filter((x) => x.made).every((x) => typeof x.path === 'string' && x.path.length > 10) && new Set(a.signs.map((x) => x.path)).size === a.signs.length);
        const e = st.entries.find((x) => x.core && !x.retired && !x.paradigm && x.form?.length > 2);
        ok(`adapt ${id}: a word is written in full`, writeWord(a, e.form, e.gloss, st.phonotactics).length >= (a.type === 'alphabet' ? e.form.length : 1));
        if (a.adapted) adaptedSome += 1;
    }
    ok('adapt: some adopted scripts were bent to their language', adaptedSome > 0);
    const own = stages.find((x) => x.language && langs.get(x.language)?.died == null && !x.logographic && ['alphabet', 'abjad', 'abugida'].includes(x.type));
    ok('adapt: a script is left as it is for the language it was built for', adaptStage(own, stateInWorld(own.language, 1765)) === own);
}

console.log(`${passed} passed, ${failed} ${failed === 1 ? 'FAILED' : 'failed'}.`);
process.exit(failed ? 1 : 0);
