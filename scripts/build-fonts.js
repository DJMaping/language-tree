/**
 * Fonts of the scripts: one OpenType font for each face people read, made
 * from the glyphs of data/scripts.json, so the wiki, the atlases and DJ's
 * own documents can set text in them (DJ's plan, 29 Oct 2026: font files
 * after the script map).
 *
 *   node scripts/build-fonts.js [stage ids...]   -> data/fonts/<stage>.otf, data/fonts/index.json
 *
 * With no ids, every modern face (the tips of the script tree). Each sign's
 * inked rings (strokes.js toRings) are united into one outline, since a font
 * may not have overlapping contours (polygon-clipping does what a type
 * designer's "remove overlap" does), and set in a 1000-unit em: the foot of
 * the unit box on the baseline, its top at 760, so a sign that reaches
 * below the box descends. Letters are keyed for typing: a Latin letter where
 * the sound is one (type "ka", see the script's k and a), the IPA letter
 * where the sound is one (ʃ θ ŋ), capitals to the capital letters of a
 * two-case script, and every sign in the Private Use Area from U+E000 in
 * the order of the script, which index.json lists with each sign's value,
 * so that word-signs and marks can be typed by code. A joining script's
 * letters have their four forms (js/engine/script/joining.js): the
 * isolated one on the keys, and the initial, medial and final each at a
 * code point of its own after the signs, as Unicode gives Arabic its
 * presentation forms (U+FE70 onwards), and as the OpenType init, medi and
 * fina substitutions. The Scripts page's Type tab picks the forms as you
 * type; a word processor that shapes only Unicode's own scripts can be
 * given the form code points directly.
 *
 * The letters a language adds when it takes a script up (js/engine/script/
 * adapt.js: a dot, bar or hook on the nearest letter, a letter given a new
 * sound, a vowel mark for a new vowel) come last: every living language that
 * writes the stage in 1765 is adapted as the app adapts it, the letters are
 * united per stage (one for each shape and sound) and set in the Private Use
 * Area after everything above, so no code point of an earlier build moves.
 * Each is listed in index.json with `adapted` (how it was made and the
 * languages that use it). A digraph is two letters of the script, so it needs
 * no glyph. The IPA letter types one where that key is free.
 */

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import opentype from 'opentype.js';
import polygonClipping from 'polygon-clipping';
import zlib from 'node:zlib';
import crypto from 'node:crypto';
import { toRings, decodeStrokes } from '../js/engine/script/strokes.js';
import { contract } from '../js/engine/script/logo.js';
import { derive } from '../js/engine/rng.js';
import { scriptOf } from '../js/engine/script/use.js';
import { adaptStage } from '../js/engine/script/adapt.js';
import { stateInWorld } from './world.js';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const data = JSON.parse(fs.readFileSync(path.join(root, 'data/scripts.json'), 'utf8'));
/**
 * Each font's fingerprint at the last build (index.json `hash`): a font whose
 * signs, names and forms are as they were is not written again. opentype.js
 * stamps the time it writes into every font, so rewriting them all made every
 * font file in git change at every build, even after a save that touched one
 * sign.
 */
const OLD = (() => { try { return new Map(JSON.parse(fs.readFileSync(path.join(root, 'data/fonts/index.json'), 'utf8')).fonts.map((f) => [f.file, f])); } catch { return new Map(); } })();
const LAST = new Map([...OLD].map(([k, f]) => [k, f.hash]));
/** An earlier font's glyphs by name (to read the shape of an adapted letter an older index did not fingerprint). */
const oldGlyphs = (file) => {
    try { const b = fs.readFileSync(path.join(root, file)); const f = opentype.parse(b.buffer.slice(b.byteOffset, b.byteOffset + b.byteLength)); const m = new Map(); for (let i = 0; i < f.glyphs.length; i++) { const g = f.glyphs.get(i); m.set(g.name, canon(g.path)); } return m; } catch { return new Map(); }
};
/** A path's contours as whole-unit points (a font stores integers), closing point dropped: the same whether it is read from a font or still being built (a font stores the close its own way). */
const canon = (p) => { const out = []; let cur = null; for (const c of p.commands) { const x = Math.round(c.x), y = Math.round(c.y); if (c.type === 'M') { cur = [[x, y]]; out.push(cur); } else if (c.type === 'L' && cur && !(cur[cur.length - 1][0] === x && cur[cur.length - 1][1] === y)) cur.push([x, y]); } return JSON.stringify(out.map((r) => (r.length > 1 && r[0][0] === r[r.length - 1][0] && r[0][1] === r[r.length - 1][1] ? r.slice(0, -1) : r))); };
const shapeHash = (d) => crypto.createHash('sha1').update(d).digest('hex').slice(0, 12);
/** What names an adapted letter across rebuilds: its kind, sound, road, source and the shape drawn. */
const identOf = (kind, sound, how, from, pathData) => `${kind}|${sound}|${how}|${from ?? ''}|${shapeHash(pathData)}`;
let kept = 0;
const stages = data.stages;
const byId = new Map(stages.map((s) => [s.id, s]));
const want = process.argv.slice(2);
const tips = stages.filter((s) => !stages.some((x) => x.parent === s.id) && s.users.some((u) => u.until == null));
const chosen = want.length ? want.map((id) => byId.get(id)).filter(Boolean) : tips;

const strokesOf = (sign, upper = false) => (upper ? sign.upperStrokes : sign.strokes) || (sign.d ? decodeStrokes(sign.d).strokes : null);

/**
 * The letters adaptation adds for the languages writing each chosen stage in
 * 1765: stage id -> [{ kind: 'letter'|'mark', sign|mark, sound, how, from, languages }],
 * one for each shape and sound.
 */
async function adaptedLetters(chosenStages) {
    const wanted = new Set(chosenStages.map((s) => s.id));
    const out = new Map();
    let hist = null;
    try { hist = JSON.parse(fs.readFileSync(path.join(root, 'data/history/script-history.json'), 'utf8')); } catch { return out; }
    const doc = JSON.parse(fs.readFileSync(path.join(root, 'data/languages.json'), 'utf8'));
    const langs = new Map(doc.languages.map((l) => [l.id, l]));
    const withHistory = { ...data, history: hist };
    for (const l of doc.languages) {
        if (l.died != null || l.reconstructed) continue;
        const sc = scriptOf(withHistory, l.id, 1765, (id) => langs.get(id)?.parentId);
        if (!sc || sc.stage.language === l.id || !wanted.has(sc.stage.id)) continue;
        let st = null;
        try { st = stateInWorld(l.id, 1765); } catch { st = null; }
        if (!st?.inventory) continue;
        const ad = adaptStage(sc.stage, st);
        if (ad === sc.stage || !ad.adapted) continue;
        const list = out.get(sc.stage.id) || out.set(sc.stage.id, []).get(sc.stage.id);
        const note = (key, rec) => { const f = list.find((x) => x.key === key); if (f) { if (!f.languages.includes(l.id)) f.languages.push(l.id); } else list.push({ key, ...rec, languages: [l.id] }); };
        for (const s of ad.signs) {
            if (!(s.made || s.repurposed) || !s.value?.sound || !strokesOf(s)) continue;
            note(`L|${s.value.sound}|${JSON.stringify(strokesOf(s))}`, { kind: 'letter', sign: s, sound: s.value.sound, how: s.made ? (s.adapted || 'shape') : 'repurpose', from: s.made ? s.splitFrom : s.repurposed });
        }
        for (const [v, m] of Object.entries(ad.marks || {})) if (!sc.stage.marks?.[v] && m.strokes?.length) note(`M|${v}|${JSON.stringify(m.strokes)}`, { kind: 'mark', mark: m, sound: v, how: 'mark' });
    }
    return out;
}
const EXTRA = await adaptedLetters(chosen);
for (const st of chosen) if (EXTRA.has(st.id)) st.extra = EXTRA.get(st.id);

const EM = 1000, TOP = 0.12, FOOT = 0.88, BEARING = 50;
const X = (x) => Math.round(x * EM);
const Y = (y) => Math.round((FOOT - y) * EM);
const PUA = 0xe000;
const LATIN = /^[a-z]$/;
const IPA_TO_LATIN = { 'ɡ': 'g' };
const bicameralKey = (latin) => (LATIN.test(latin) ? [latin.toUpperCase()] : []);

/** One outline from a sign's rings: the rings united, as a font must have them, in font units. */
function outline(rings, dx = 0) {
    if (!rings.length) return new opentype.Path();
    const polys = rings.map((r) => [r.map(([x, y]) => [X(x + dx), Y(y)])]);
    let union;
    try { union = polygonClipping.union(...polys); } catch { union = polys; }
    const p = new opentype.Path();
    for (const poly of union) for (const ring of poly) {
        // the union gives outer rings anticlockwise and holes clockwise in y-up coordinates, as PostScript wants
        const pts = ring[0][0] === ring[ring.length - 1][0] && ring[0][1] === ring[ring.length - 1][1] ? ring.slice(0, -1) : ring;
        if (pts.length < 3) continue;
        p.moveTo(pts[0][0], pts[0][1]);
        for (let i = 1; i < pts.length; i++) p.lineTo(pts[i][0], pts[i][1]);
        p.close();
    }
    return p;
}

const inkOf = (strokes) => { const b = { x0: 1, x1: 0 }; for (const t of strokes) if (!t.headline) for (const [x] of t.pts) { b.x0 = Math.min(b.x0, x); b.x1 = Math.max(b.x1, x); } return b.x1 > b.x0 ? b : { x0: 0.12, x1: 0.88 }; };

/**
 * The hand beside each print face (DJ's plan, step 6: "a handwritten face
 * beside each print face"): the same letters as people write them now, with
 * the line's own tool (the pen, brush or leaf of the last stage before
 * print), leaning, rounded and now and then looped, as cursive sits beside
 * print; the word-signs in a running hand, their strokes run together as
 * Chinese running script runs the printed characters. The letters keep their
 * baseline and their joins, so a joined script's hand still joins.
 */
const PRINT = new Set(['type', 'roman', 'song', 'print']);
function handDuctus(stage) {
    let s = stage;
    while (s && PRINT.has(s.ductus)) s = byId.get(s.parent);
    return s && s.line === stage.line ? s.ductus : 'pen';
}
function handStrokes(strokes, rng, logographic) {
    if (!strokes?.length) return strokes;
    if (logographic) return contract({ strokes }, rng, { maxStrokes: 5, reach: 0.28 }).strokes;
    // strokes that nearly meet run into one, as a pen does without lifting (the letter keeps its place on the line)
    let out = strokes.filter((t) => !t.mark).map((t) => ({ ...t, pts: t.pts.map((q) => q.slice()) }));
    const marks = strokes.filter((t) => t.mark);
    const d = (a, b) => Math.hypot(a[0] - b[0], a[1] - b[1]);
    for (let joined = true; joined;) {
        joined = false;
        for (let i = 0; i < out.length && !joined; i++) for (let j = i + 1; j < out.length && !joined; j++) {
            const a = out[i], b = out[j];
            if (a.closed || b.closed) continue;
            const A = a.pts, B = b.pts;
            const pairs = [[A[A.length - 1], B[0], () => [...A, ...B]], [A[A.length - 1], B[B.length - 1], () => [...A, ...[...B].reverse()]], [A[0], B[B.length - 1], () => [...B, ...A]], [A[0], B[0], () => [...[...A].reverse(), ...B]]];
            const hit = pairs.find(([p, q]) => d(p, q) < 0.14);
            if (!hit) continue;
            out[i] = { ...a, curve: true, pts: hit[2]() };
            out.splice(j, 1);
            joined = true;
        }
    }
    out = out.map((t) => {
        // leaning forward from the baseline, rounder, now and then looped where the pen doubles back
        let pts = t.pts.map(([x, y]) => [x + 0.28 * (0.68 - y), y]);
        if (!t.closed && pts.length >= 3 && rng.bool(0.35)) {
            const i = rng.int(1, pts.length - 2), [x, y] = pts[i];
            pts = [...pts.slice(0, i), [x - 0.045, y - 0.05], [x + 0.045, y - 0.05], ...pts.slice(i)];
        }
        return { ...t, curve: pts.length >= 3 ? true : t.curve, pts };
    });
    return [...out, ...marks.map((t) => ({ ...t, pts: t.pts.map(([x, y]) => [x + 0.28 * (0.68 - y), y]) }))];
}
/** An adapted letter in the hand: the stroke draw is keyed by the letter's number n, which a rebuild keeps. */
function handExtra(x, n, stageId, lg) {
    const rngOf = (k) => derive('hand', stageId, k);
    return x.kind === 'mark'
        ? { ...x, mark: { ...x.mark, strokes: handStrokes(x.mark.strokes, rngOf(`xmark:${n}`), false) } }
        : { ...x, sign: { ...x.sign, d: undefined, strokes: handStrokes(strokesOf(x.sign), rngOf(`xs:${n}`), lg), upperStrokes: x.sign.upperStrokes ? handStrokes(x.sign.upperStrokes, rngOf(`xs:${n}:upper`), lg) : undefined,
            forms: x.sign.forms ? Object.fromEntries(Object.entries(x.sign.forms).map(([k, f]) => [k, { ...f, strokes: handStrokes(f.strokes, rngOf(`xs:${n}:${k}`), false) }])) : undefined } };
}
function handStage(stage) {
    const lg = !!stage.logographic;
    const rngOf = (k) => derive('hand', stage.id, k);
    return {
        ...stage, id: `${stage.id}-hand`, hand: true, of: stage.id, ductus: handDuctus(stage),
        signs: stage.signs.map((x) => ({
            ...x, d: undefined, strokes: handStrokes(strokesOf(x), rngOf(x.id), lg),
            upperStrokes: x.upperStrokes ? handStrokes(x.upperStrokes, rngOf(`${x.id}:upper`), lg) : undefined,
            forms: x.forms ? Object.fromEntries(Object.entries(x.forms).map(([k, f]) => [k, { ...f, strokes: handStrokes(f.strokes, rngOf(`${x.id}:${k}`), false) }])) : undefined,
        })),
        marks: stage.marks ? Object.fromEntries(Object.entries(stage.marks).map(([v, m]) => [v, { ...m, strokes: handStrokes(m.strokes, rngOf(`mark:${v}`), false) }])) : stage.marks,
        numerals: (stage.numerals || []).map((n) => ({ ...n, strokes: handStrokes(n.strokes, rngOf(`num:${n.value}`), false) })),
        extra: stage.extra,   // handwritten at the build, once the letters' numbers are settled (handExtra)
    };
}

/**
 * The font as WOFF too, for web pages (the wiki, the atlases): its tables
 * compressed with zlib, as the WOFF 1.0 format has them (W3C, 2012). Every
 * browser reads it; no tool beyond Node is needed to make it.
 */
function woff(otf) {
    const n = otf.readUInt16BE(4);
    const tables = [];
    for (let i = 0; i < n; i++) {
        const r = 12 + i * 16;
        const tag = otf.toString('latin1', r, r + 4), checksum = otf.readUInt32BE(r + 4), offset = otf.readUInt32BE(r + 8), length = otf.readUInt32BE(r + 12);
        const raw = otf.subarray(offset, offset + length);
        const z = zlib.deflateSync(raw, { level: 9 });
        tables.push({ tag, checksum, length, data: z.length < length ? z : raw });
    }
    const pad = (x) => (x + 3) & ~3;
    let off = 44 + 20 * n;
    const dir = Buffer.alloc(20 * n);
    tables.forEach((t, i) => {
        dir.write(t.tag, i * 20, 'latin1'); dir.writeUInt32BE(off, i * 20 + 4); dir.writeUInt32BE(t.data.length, i * 20 + 8);
        dir.writeUInt32BE(t.length, i * 20 + 12); dir.writeUInt32BE(t.checksum, i * 20 + 16);
        t.at = off; off += pad(t.data.length);
    });
    const head = Buffer.alloc(44);
    head.write('wOFF', 0, 'latin1'); otf.copy(head, 4, 0, 4); head.writeUInt32BE(off, 8); head.writeUInt16BE(n, 12);
    head.writeUInt32BE(12 + 16 * n + tables.reduce((a, t) => a + pad(t.length), 0), 16); head.writeUInt16BE(1, 20);
    const out = Buffer.alloc(off);
    head.copy(out, 0); dir.copy(out, 44);
    for (const t of tables) t.data.copy(out, t.at);
    return out;
}

const index = [];
fs.mkdirSync(path.join(root, 'data/fonts'), { recursive: true });
for (const stage of [...chosen, ...chosen.filter((s) => s.type !== 'hieroglyphic').map(handStage)]) {
    const family = `Andah ${stage.name.replace(/ script( in print)?$/, '').replace(/^(Modern|Simplified) /, '')}${stage.hand ? ' Hand' : ''}`;
    const glyphs = [new opentype.Glyph({ name: '.notdef', unicode: 0, advanceWidth: 600, path: (() => { const p = new opentype.Path(); p.moveTo(80, 0); p.lineTo(520, 0); p.lineTo(520, 700); p.lineTo(80, 700); p.close(); p.moveTo(140, 60); p.lineTo(140, 640); p.lineTo(460, 640); p.lineTo(460, 60); p.close(); return p; })() })];
    glyphs.push(new opentype.Glyph({ name: 'space', unicode: 32, advanceWidth: stage.separator === 'none' ? 120 : 320, path: new opentype.Path() }));
    const map = [];
    const pendingForms = [];
    const taken = new Set([0, 32]);
    let pua = PUA;
    // the code points the adapted letters had in the last build are kept for them (below): a sign added since never takes one
    const reserved = new Set((OLD.get(`data/fonts/${stage.id}.otf`)?.map || []).filter((m) => m.adapted || (m.kind === 'form' && m.name.startsWith('adapt_')) || (m.kind === 'capital' && m.name.startsWith('adapt_cap_'))).map((m) => m.cp));
    const add = (name, strokes, value, kind, codes, { joined = false, fixed = null, dry = false } = {}) => {
        if (!strokes?.length) return null;
        const ink = inkOf(strokes);
        const width = ink.x1 - ink.x0;
        // a letter with forms of its own joins by them (its join runs to its box's edge); else it carries the stroke along the line
        const joining = !!stage.joining && (kind === 'letter' || kind === 'form') && !joined;
        const touching = kind === 'form' || joined;
        const dx = BEARING / EM - ink.x0;
        const rings = toRings({ strokes }, stage.ductus, stage.logographic ? 4 : 10);
        // a joining script's letters carry the stroke along the line (write.js draws it under each word)
        // (down the page, a spine the full height of the em, so letters set one under another join: Mongolian's stem)
        if (joining) rings.push(stage.direction === 'ttb' ? [[0.48, TOP - 0.12], [0.525, TOP - 0.12], [0.525, 1], [0.48, 1]] : [[ink.x0 - 0.02, 0.66], [ink.x1 + 0.02, 0.66], [ink.x1 + 0.02, 0.705], [ink.x0 - 0.02, 0.705]]);
        const sits = kind === 'mark' && value?.at !== 'after';   // a mark above or below has no width; one after the letter has its own
        const advance = sits ? 0 : Math.round(width * EM) + (joining || touching ? 0 : 2 * BEARING);
        // a vowel mark has no width of its own: it is drawn back over the letter before it, at a letter's middle
        const letters = glyphs.filter((g) => g.name.startsWith('sign_') && g.advanceWidth > 0);
        const back = sits ? -(letters.reduce((a, g) => a + g.advanceWidth, 0) / Math.max(1, letters.length)) / 2 / EM - (ink.x0 + ink.x1) / 2 : 0;
        const pathOf = outline(rings, sits ? back : joining ? -ink.x0 + 0.02 : touching ? -ink.x0 : dx);
        if (dry) return canon(pathOf);
        const unicodes = [];
        for (const c of codes) { const cp = typeof c === 'number' ? c : c.codePointAt(0); if (!taken.has(cp)) { unicodes.push(cp); taken.add(cp); } }
        if (fixed != null && taken.has(fixed)) throw new Error(`${stage.id}: code point ${fixed.toString(16)} is already taken`);
        if (fixed == null) while (taken.has(pua) || reserved.has(pua)) pua++;
        const cp = fixed ?? pua++; unicodes.push(cp); taken.add(cp);
        glyphs.push(new opentype.Glyph({ name, unicode: unicodes[0], unicodes, advanceWidth: sits ? 0 : Math.max(advance, 80), path: pathOf }));
        map.push({ cp, keys: unicodes.filter((u) => u !== cp).map((u) => String.fromCodePoint(u)), name, value, kind });
        return unicodes;
    };
    const safe = (s) => s.replace(/[^A-Za-z0-9]/g, '_');
    // the signs: letters by their sounds, word-signs by their words, syllable signs by their syllables
    for (const [i, sign] of stage.signs.entries()) {
        const v = sign.value || {};
        const sound = v.sound ?? null;
        const codes = [];
        if (sound) {
            const plain = sound.replace(/[ʲʷʰʼ̃ː]/gu, '');
            const latin = IPA_TO_LATIN[plain] || plain;
            if (LATIN.test(latin)) { codes.push(latin); if (!stage.bicameral || !sign.upperStrokes) codes.push(latin.toUpperCase()); }
            if ([...sound].length === 1 && sound.codePointAt(0) > 127) codes.push(sound);
        }
        const label = v.sound ?? v.syllable ?? v.word ?? v.reading ?? v.mark ?? `sign${i}`;
        const kindOf = v.sound ? 'letter' : v.syllable ? 'syllable' : v.mark ? 'mark' : 'word';
        const isolated = sign.forms && stage.direction !== 'ttb' ? sign.forms.isol.strokes : strokesOf(sign);
        add(`sign_${safe(String(label))}_${i}`, isolated, { ...v, concept: sign.concept ?? undefined, ...(sign.joins ? { joins: sign.joins } : {}) }, kindOf, codes, { joined: !!sign.forms && stage.direction !== 'ttb' });
        // (a script written down the page keeps its forms to the app's drawing: browsers set private-use letters sideways in vertical text)
        if (sign.forms && stage.direction !== 'ttb') pendingForms.push({ sign, label, i, base: map[map.length - 1] });
        if (sign.upperStrokes && sound) {
            const plain = (IPA_TO_LATIN[sound.replace(/[ʲʷʰʼ̃ː]/gu, '')] || sound.replace(/[ʲʷʰʼ̃ː]/gu, ''));
            add(`cap_${safe(String(label))}_${i}`, strokesOf(sign, true), { ...v, capital: true }, 'capital', LATIN.test(plain) ? [plain.toUpperCase()] : []);
        }
    }
    // the joined forms, after every sign, each at its own code point (as Arabic's presentation forms)
    const substitutions = [];
    for (const { sign, label, i, base } of pendingForms) {
        if (!base) continue;
        for (const form of ['init', 'medi', 'fina']) {
            const f = sign.forms[form];
            if (!f?.strokes?.length) continue;
            add(`sign_${safe(String(label))}_${i}.${form}`, f.strokes, { sound: sign.value?.sound, form, of: base.cp }, 'form', []);
            map[map.length - 1].form = form; map[map.length - 1].of = base.cp;
            substitutions.push({ feature: form, sub: glyphs.findIndex((g) => g.name === base.name), by: glyphs.length - 1 });
        }
    }
    // a hieroglyphic script's consonant signs are typed by their consonants too
    if (stage.consonantSigns) for (const [c, id] of Object.entries(stage.consonantSigns)) {
        const sign = stage.signs.find((x) => x.id === id);
        const plain = IPA_TO_LATIN[c] || c;
        if (!sign || !LATIN.test(plain)) continue;
        const g = glyphs.find((x) => x.name.startsWith('sign_') && map.find((m) => m.name === x.name)?.value?.word === sign.value?.word);
        if (g && !taken.has(plain.codePointAt(0))) { g.unicodes.push(plain.codePointAt(0)); taken.add(plain.codePointAt(0)); map.find((m) => m.name === g.name).keys.push(plain); }
    }
    // an abjad has no vowel letters: a Latin vowel typed in one is nothing, not another font's letter
    if (stage.type === 'abjad') for (const v of 'aeiouAEIOU') if (!taken.has(v.codePointAt(0))) { glyphs.push(new opentype.Glyph({ name: `blank_${v}`, unicode: v.codePointAt(0), advanceWidth: 0, path: new opentype.Path() })); taken.add(v.codePointAt(0)); }
    // the vowel marks and the numerals
    for (const [vowel, m] of Object.entries(stage.marks || {})) add(`mark_${safe(vowel)}`, m.strokes, { mark: vowel, at: m.at }, 'mark', []);
    for (const n of stage.numerals || []) add(`num_${n.value}`, n.strokes || (n.path ? null : null), { numeral: n.value }, 'numeral', n.value <= 9 ? [String(n.value)] : []);
    // the letters adaptation adds, after everything above so that no earlier code point moves, and none ever changes meaning:
    // a letter that is still adapted keeps the code point (and capital and forms) it had; one no language writes now is
    // retired (its entry stays, its code point is never used again); a new one takes the next code point after the highest ever used
    const oldFile = OLD.get(`data/fonts/${stage.id}.otf`);
    const oldAd = (oldFile?.map || []).filter((m) => m.adapted || (m.kind === 'form' && m.name.startsWith('adapt_')));
    const numOf = (m) => +/_(\d+)(\.\w+)?$/.exec(m.name)?.[1];
    if (!stage.hand && stage.extra) {
        let glyphsOld = null;
        const oldIdent = (m) => { if (m.ident) return m.ident; if (m.retired) return null; glyphsOld ||= oldGlyphs(`data/fonts/${stage.id}.otf`); const d = glyphsOld.get(m.name); return d == null ? null : identOf(m.kind, m.value.sound ?? m.value.mark, m.adapted.how, m.adapted.from, d); };
        const units = oldAd.filter((m) => m.kind === 'letter' || m.kind === 'mark').map((b) => { const n = numOf(b); return { b, n, ident: oldIdent(b), cap: oldAd.find((m) => m.kind === 'capital' && m.name.startsWith('adapt_cap_') && numOf(m) === n), forms: oldAd.filter((m) => m.kind === 'form' && m.of === b.cp) }; });
        const byIdent = new Map(units.filter((u) => u.ident).map((u) => [u.ident, u]));
        const handOld = OLD.get(`data/fonts/${stage.id}-hand.otf`)?.map || [];
        let nextN = Math.max(-1, ...units.map((u) => u.n)) + 1;
        const claimed = new Set();
        for (const x of stage.extra) {
            const isol = x.kind === 'mark' ? x.mark.strokes : (x.sign.forms && stage.direction !== 'ttb' ? x.sign.forms.isol.strokes : strokesOf(x.sign));
            const v = x.kind === 'mark' ? { mark: x.sound, at: x.mark.at } : { ...(x.sign.value || {}) };
            x.ident = identOf(x.kind, x.sound, x.how, x.from, add('probe', isol, v, x.kind, [], { joined: x.kind === 'letter' && !!x.sign.forms && stage.direction !== 'ttb', dry: true }));
            const u = byIdent.get(x.ident);
            if (u && !claimed.has(u)) { claimed.add(u); x.assign = { n: u.n, base: u.b.cp, cap: u.cap?.cp, forms: Object.fromEntries(u.forms.map((f) => [f.form, f.cp])) }; }
            else x.assign = { n: nextN++, forms: {} };
        }
        const top = Math.max(0, ...oldAd.map((m) => m.cp), ...handOld.map((m) => m.cp));
        for (const x of stage.extra) x.assign.floor = top + 1;
    }
    for (const x of stage.extra || []) if (x.assign?.floor) pua = Math.max(pua, x.assign.floor);
    const addedForms = [];
    for (const x0 of stage.extra || []) {
        const A = x0.assign, n = A.n;
        const x = stage.hand ? handExtra(x0, n, stage.of, !!stage.logographic) : x0;
        const note = { how: x.how, from: x.from, languages: x.languages };
        if (x.kind === 'mark') {
            if (add(`adapt_mark_${safe(x.sound)}_${n}`, x.mark.strokes, { mark: x.sound, at: x.mark.at }, 'mark', [], { fixed: A.base })) { const e = map[map.length - 1]; e.adapted = note; e.ident = x0.ident; A.base = e.cp; }
            continue;
        }
        const sign = x.sign, sound = x.sound, v = sign.value || {};
        const codes = [];
        const plain = sound.replace(/[ʲʷʰʼ̃ː]/gu, '');
        const latin = IPA_TO_LATIN[plain] || plain;
        if (LATIN.test(latin)) { codes.push(latin); if (!stage.bicameral || !sign.upperStrokes) codes.push(latin.toUpperCase()); }
        if ([...sound].length === 1 && sound.codePointAt(0) > 127) codes.push(sound);
        const joinedForms = !!sign.forms && stage.direction !== 'ttb';
        if (!add(`adapt_${safe(sound)}_${n}`, joinedForms ? sign.forms.isol.strokes : strokesOf(sign), { ...v, ...(sign.joins ? { joins: sign.joins } : {}) }, 'letter', codes, { joined: joinedForms, fixed: A.base })) continue;
        const base = map[map.length - 1];
        base.adapted = note; base.ident = x0.ident; A.base = base.cp;
        if (joinedForms) addedForms.push({ sign, n, base, sound, A });
        if (sign.upperStrokes) { add(`adapt_cap_${safe(sound)}_${n}`, strokesOf(sign, true), { ...v, capital: true }, 'capital', bicameralKey(latin), { fixed: A.cap }); map[map.length - 1].adapted = note; A.cap = map[map.length - 1].cp; }
    }
    for (const { sign, n, base, sound, A } of addedForms) for (const form of ['init', 'medi', 'fina']) {
        const f = sign.forms[form];
        if (!f?.strokes?.length) continue;
        add(`adapt_${safe(sound)}_${n}.${form}`, f.strokes, { sound, form, of: base.cp }, 'form', [], { fixed: A.forms[form] });
        map[map.length - 1].form = form; map[map.length - 1].of = base.cp; A.forms[form] = map[map.length - 1].cp;
        substitutions.push({ feature: form, sub: glyphs.findIndex((g) => g.name === base.name), by: glyphs.length - 1 });
    }
    // what is no longer made: kept in the index so its code point is never used again
    {
        const live = new Set(map.map((m) => m.cp));
        let go = null;
        for (const m of oldAd.filter((o) => !live.has(o.cp))) {
            let ident = m.ident;
            if (!ident && !m.retired && (m.kind === 'letter' || m.kind === 'mark')) { go ||= oldGlyphs(oldFile.file); const d = go.get(m.name); if (d != null) ident = identOf(m.kind, m.value.sound ?? m.value.mark, m.adapted.how, m.adapted.from, d); }
            map.push({ ...m, retired: true, ...(ident ? { ident } : {}) });
        }
    }
    const font = new opentype.Font({ familyName: family, styleName: 'Regular', unitsPerEm: EM, ascender: Math.round((FOOT - TOP) * EM) + 40, descender: -Math.round((1 - FOOT) * EM) - 80, glyphs });
    // (opentype.js wants the features in alphabetical order: fina, init, medi)
    for (const s of substitutions.sort((a, b) => a.feature.localeCompare(b.feature))) if (s.sub > 0) font.substitution.addSingle(s.feature, { sub: s.sub, by: s.by }, 'DFLT', 'dflt');
    const file = `data/fonts/${stage.id}.otf`;
    const hash = crypto.createHash('sha1').update(JSON.stringify([family, EM, glyphs.map((g) => [g.name, g.unicodes, g.advanceWidth, g.path.toPathData(3)]), substitutions])).digest('hex').slice(0, 16);
    if (LAST.get(file) === hash && fs.existsSync(path.join(root, file)) && fs.existsSync(path.join(root, file.replace(/\.otf$/, '.woff')))) kept += 1;
    else {
        const otf = Buffer.from(font.toArrayBuffer());
        fs.writeFileSync(path.join(root, file), otf);
        fs.writeFileSync(path.join(root, file.replace(/\.otf$/, '.woff')), woff(otf));
    }
    index.push({ stage: stage.hand ? stage.of : stage.id, ...(stage.hand ? { hand: true, ductus: stage.ductus } : {}), name: stage.name, family, file, woff: file.replace(/\.otf$/, '.woff'), direction: stage.direction, type: stage.type, ...(stage.inherent ? { inherent: stage.inherent } : {}), glyphs: glyphs.length - 2, hash, map });
    console.log(`${stage.id.padEnd(10)} ${family.padEnd(24)} ${String(glyphs.length - 2).padStart(4)} glyphs  ${map.filter((m) => m.keys.length).length} typed by key`);
}
if (!want.length) {
    fs.writeFileSync(path.join(root, 'data/fonts/index.json'), JSON.stringify({ _readme: 'The fonts of the scripts (scripts/build-fonts.js): one OpenType font per modern face, with each sign’s code point (cp, in the Private Use Area), the keys that type it, its value and kind, and a fingerprint of its contents (hash): a font whose contents have not changed is not written again.', fonts: index }));
    console.log(`Wrote ${index.length - kept} fonts (${kept} unchanged, left as they were) and data/fonts/index.json.`);
}
