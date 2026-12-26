/**
 * A script taken up by another people sometimes turns round (DJ, 19 Dec
 * 2026): Greek wrote the Phoenician letters left to right, mirrored; the
 * Uyghur turned the Sogdian letters to run down the page.
 *
 * ## Earth's cases
 *
 * Every adoption of a script by another language that Daniels and Bright
 * (The World's Writing Systems, 1996) and Salomon (Indian Epigraphy, 1998)
 * describe with a direction, by the age of the donor's writing when it was
 * taken: cut or painted on stone, clay and pots (epigraphic), written with
 * pen or brush in books (manuscript), or printed (print). A turn is a
 * mirror (right to left became left to right, or back) or a rotation
 * (lines across became columns, or the reverse).
 *
 * The rate is the count of this table: a count over a list of the cases
 * the handbooks give, not a survey (every print case kept its direction,
 * and Ogham is a cipher on Latin's letter order rather than its shapes,
 * counted here because it turned the line). The pattern is the one
 * historians of writing draw: directions were loose while writing was cut
 * in stone, and settled once there were books to copy, so a script learnt
 * from books keeps its direction, and one learnt in print always has.
 *
 * Boustrophedon, "as the ox ploughs", was the in-between stage of several
 * turns: the earliest Greek inscriptions (the Gortyn code, about 450 BC)
 * run right to left and left to right in turn, the letters facing the way
 * of the line, before Greek settled left to right in the 5th century BC;
 * early Latin (the Lapis Niger) and Sabaean did the same before Latin
 * settled left to right and Sabaean right to left. The engine's own script
 * history writes a boustrophedon stage where it hands one down
 * (scripts/build-scripts.js: the Saetnde script) and mirrors the letters
 * when the line settles (adopt.js); a people taking up a script later
 * turns straight to the new direction (turnStage).
 *
 * Sources: Daniels and Bright, The World's Writing Systems (1996); Salomon,
 * Indian Epigraphy (1998); Jeffery, The Local Scripts of Archaic Greece
 * (1961, on boustrophedon); Wikipedia, "Old Turkic script" (right to left,
 * after the Sogdian fashion), "Ogham", "Tifinagh", "Ge'ez script".
 */

import { mirror as flip, rotate, symmetric, toPath, inkBox } from './strokes.js';
import { derive } from '../rng.js';

export const EARTH_CASES = [
    // epigraphic
    ['Phoenician', 'Greek', 'epigraphic', 'mirror', 'right to left, then as the ox ploughs, then left to right with every letter turned over'],
    ['Phoenician', 'Paleo-Hebrew', 'epigraphic', 'keep'],
    ['Phoenician', 'Aramaic', 'epigraphic', 'keep'],
    ['Phoenician', 'Punic', 'epigraphic', 'keep'],
    ['Proto-Sinaitic', 'Phoenician', 'epigraphic', 'keep'],
    ['Ancient South Arabian', 'Ge\'ez', 'epigraphic', 'mirror', 'Sabaean ran right to left; Ge\'ez settled left to right'],
    ['Euboean Greek', 'Etruscan', 'epigraphic', 'keep'],
    ['Etruscan', 'Latin', 'epigraphic', 'mirror', 'the earliest Latin (the Lapis Niger) runs as the ox ploughs; Latin settled left to right'],
    ['North Italic', 'Elder Futhark runes', 'epigraphic', 'mirror', 'the North Italic alphabets ran right to left; the runes settled left to right'],
    ['Greek', 'Lydian', 'epigraphic', 'mirror', 'Lydian ran right to left'],
    ['Greek', 'Phrygian', 'epigraphic', 'keep'],
    ['Greek', 'Carian', 'epigraphic', 'keep'],
    ['Latin', 'Ogham', 'epigraphic', 'rotate', 'cut up the edge of a standing stone, bottom to top'],
    ['Punic', 'Libyco-Berber', 'epigraphic', 'rotate', 'written mostly in columns, bottom to top'],
    ['Aramaic', 'Kharosthi', 'epigraphic', 'keep'],
    ['Cuneiform', 'Old Persian', 'epigraphic', 'keep'],
    ['Egyptian demotic', 'Meroitic', 'epigraphic', 'keep'],
    ['Old Turkic', 'Old Hungarian', 'epigraphic', 'keep'],
    // manuscript
    ['Imperial Aramaic', 'Brahmi', 'manuscript', 'mirror', 'Aramaic ran right to left, Brahmi left to right (the Semitic origin as Salomon gives it)'],
    ['Aramaic', 'Hebrew square script', 'manuscript', 'keep'],
    ['Aramaic', 'Syriac', 'manuscript', 'keep'],
    ['Aramaic', 'Nabataean', 'manuscript', 'keep'],
    ['Aramaic', 'Pahlavi', 'manuscript', 'keep'],
    ['Aramaic', 'Sogdian', 'manuscript', 'keep'],
    ['Pahlavi', 'Avestan', 'manuscript', 'keep'],
    ['Sogdian', 'Old Turkic', 'manuscript', 'keep', 'cut in stone right to left, after the Sogdian fashion'],
    ['Sogdian', 'Old Uyghur', 'manuscript', 'rotate', 'the letters turned a quarter to run down the page'],
    ['Old Uyghur', 'Mongolian', 'manuscript', 'keep'],
    ['Mongolian', 'Manchu', 'manuscript', 'keep'],
    ['Tibetan', '\'Phags-pa', 'manuscript', 'rotate', 'Tibetan letters set in columns, top to bottom'],
    ['Nabataean', 'Arabic', 'manuscript', 'keep'],
    ['Arabic', 'Persian', 'manuscript', 'keep'],
    ['Arabic', 'Ottoman Turkish', 'manuscript', 'keep'],
    ['Arabic', 'Urdu', 'manuscript', 'keep'],
    ['Arabic', 'Jawi', 'manuscript', 'keep'],
    ['Arabic', 'Ajami', 'manuscript', 'keep'],
    ['Arabic', 'Thaana', 'manuscript', 'keep'],
    ['Greek', 'Coptic', 'manuscript', 'keep'],
    ['Greek', 'Gothic', 'manuscript', 'keep'],
    ['Greek', 'Glagolitic', 'manuscript', 'keep'],
    ['Greek', 'Cyrillic', 'manuscript', 'keep'],
    ['Greek', 'Armenian', 'manuscript', 'keep'],
    ['Latin', 'Old English', 'manuscript', 'keep'],
    ['Latin', 'Old Irish', 'manuscript', 'keep'],
    ['Chinese', 'Japanese', 'manuscript', 'keep'],
    ['Chinese', 'Korean hanja', 'manuscript', 'keep'],
    ['Chinese', 'Vietnamese chữ Nôm', 'manuscript', 'keep'],
    ['Brahmi', 'Tamil', 'manuscript', 'keep'],
    ['Pallava', 'Old Khmer', 'manuscript', 'keep'],
    ['Pallava', 'Kawi', 'manuscript', 'keep'],
    // print
    ['Latin', 'Turkish (1928)', 'print', 'keep'],
    ['Latin', 'Vietnamese quốc ngữ', 'print', 'keep'],
    ['Latin', 'Indonesian', 'print', 'keep'],
    ['Latin', 'Hawaiian', 'print', 'keep'],
    ['Latin', 'Cherokee', 'print', 'keep'],
    ['Cyrillic', 'Kazakh', 'print', 'keep'],
    ['Cyrillic', 'Mongolian (1941)', 'print', 'keep'],
    ['Hebrew', 'Yiddish (print)', 'print', 'keep'],
    ['Arabic', 'Somali (Arabic, print)', 'print', 'keep'],
];

/** Each age's share of turns, mirrors and rotations, counted from the table. */
export const RATES = (() => {
    const out = {};
    for (const [, , era, what] of EARTH_CASES) {
        const o = (out[era] ??= { n: 0, mirror: 0, rotate: 0 });
        o.n += 1;
        if (what !== 'keep') o[what] += 1;
    }
    for (const o of Object.values(out)) { o.turn = (o.mirror + o.rotate) / o.n; o.mirrorShare = o.mirror + o.rotate ? o.mirror / (o.mirror + o.rotate) : 0; }
    return out;
})();

/** The age of a script's writing by its ductus: cut or painted, written, or printed. */
export const eraOf = (stage) => (['roman', 'type'].includes(stage.ductus) ? 'print' : ['pen', 'brush'].includes(stage.ductus) ? 'manuscript' : 'epigraphic');
const horizontal = (d) => d === 'ltr' || d === 'rtl';

/**
 * Whether a people taking up a script line writes it the other way: null
 * (as the donor does), or { turn: 'mirror' | 'rotate', across, era }. `stage`
 * is the stage they took up, which gives the age of its writing; `key` names
 * the line and the adopting language, so the draw is made once for them and
 * every later stage of the line and every daughter writes it the same way.
 */
export function turnOnAdoption(stage, key, seed) {
    if (!stage || stage.direction === 'boustrophedon' || !stage.direction) return null;
    const era = eraOf(stage);
    const rate = RATES[era];
    const r = derive(seed, 'direction', key);
    if (!rate || !r.bool(rate.turn)) return null;
    const across = r.bool(0.5) ? 'ltr' : 'rtl';
    return { turn: horizontal(stage.direction) && r.bool(rate.mirrorShare) ? 'mirror' : 'rotate', across, era };
}

/** The direction a turned stage runs. */
export function turnedDirection(stage, t) {
    if (!t || !stage.direction || stage.direction === 'boustrophedon') return stage.direction;
    if (t.turn === 'mirror' && horizontal(stage.direction)) return stage.direction === 'ltr' ? 'rtl' : 'ltr';
    return horizontal(stage.direction) ? 'ttb' : t.across;
}

/** A stage's signs turned over or a quarter round, as the new direction asks; returns the turned stage. */
export function turnStage(stage, t, langId) {
    const direction = turnedDirection(stage, t);
    if (!direction || direction === stage.direction) return stage;
    const mirrored = horizontal(stage.direction) && horizontal(direction);
    t = { ...t, turn: mirrored ? 'mirror' : 'rotate', direction };
    const deg = stage.direction === 'ttb' ? -90 : 90;
    const turnG = (g) => (mirrored ? (symmetric(g) ? g : flip(g)) : rotate(g, deg));
    const redo = (strokes) => { const g = turnG({ strokes }); return { strokes: g.strokes, path: toPath(g, stage.ductus, 100), box: inkBox(g) }; };
    const signs = stage.signs.map((s) => {
        if (!s.strokes) return s;
        const a = redo(s.strokes);
        const out = { ...s, strokes: a.strokes, path: a.path, box: a.box };
        if (s.upperStrokes) { const u = redo(s.upperStrokes); out.upperStrokes = u.strokes; out.upperPath = u.path; out.upperBox = u.box; }
        if (s.forms) out.forms = Object.fromEntries(Object.entries(s.forms).map(([k, f]) => [k, f.strokes ? (({ strokes, path, box }) => ({ ...f, strokes, path, box }))(redo(f.strokes)) : f]));
        return out;
    });
    const marks = stage.marks ? Object.fromEntries(Object.entries(stage.marks).map(([k, m]) => [k, m.strokes ? { ...m, strokes: redo(m.strokes).strokes, path: redo(m.strokes).path } : m])) : stage.marks;
    const label = (d) => ({ ltr: 'left to right', rtl: 'right to left', ttb: 'top to bottom' })[d] || d;
    return {
        ...stage, signs, marks, direction: t.direction, turnedFor: langId,
        changes: [...(stage.changes || []), {
            year: null, kind: t.turn, note: `as ${langId} writes it: ${label(t.direction)} where the ${stage.name} runs ${label(stage.direction)}, the signs ${t.turn === 'mirror' ? 'turned over' : 'turned a quarter'}`,
            analogue: t.turn === 'mirror' ? 'Greek mirrored the Phoenician letters; Ge\'ez and Brahmi turned their donors\' right-to-left writing round' : 'the Uyghur turned the Sogdian letters to run down the page; Ogham ran up the edge of the stone',
        }],
    };
}
