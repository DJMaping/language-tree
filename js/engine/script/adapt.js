/**
 * A script taken up by another language is bent to that language's sounds.
 *
 * `adoptScript` (adopt.js) does this once, for the language a stage was built
 * for. Every other language that takes the stage up later (a faith, a ruler,
 * a neighbour: data/history/script-history.json) used to write with the
 * donor's letters as they stood, a sound without a letter being spelled with
 * the nearest letter and a letter for a sound the language lacks sitting
 * idle. This is the missing step: `adaptStage(stage, state)` returns the
 * stage as this language writes it.
 *
 * ## What happens, and how often it happens on Earth
 *
 * A sound with no letter gets one by one of the roads below. The weights are
 * the engine's estimates of the attested mix (they are not counted from a
 * survey; Wells 2000 and Daniels and Bright 1996 describe the roads, not
 * their shares), set so that each kind of script leans where its Earth
 * relatives lean:
 *
 *   diacritic    a dot, bar or ring on the nearest letter. The commonest road
 *                for Latin (Czech and Polish carons and dots, Vietnamese,
 *                Turkish ç ş ğ) and the usual one for Arabic: Persian پ چ ژ گ
 *                are ب ج ز ک with more dots or a stroke, Urdu ٹ ڈ ڑ are ت د ر
 *                with a small ط above (Persian alphabet; Urdu alphabet).
 *   shape        the letter itself changed: a hook, tail, bar through, a
 *                second stroke. Cyrillic for Kazakh and Ukrainian (ө ү қ ң, ґ
 *                є ї), Latin for Hausa (ɓ ɗ ƙ), and most of all the Brahmi
 *                family, where each language redrew letters for its own
 *                sounds (Tamil, Sinhala, Burmese, the Ethiopic orders).
 *   digraph      two letters for one sound, no new letter: English sh ch th,
 *                German sch, Spanish ll ch, Albanian dh gj. Alphabets only,
 *                and only where the pair would not already be a sequence of
 *                two sounds the language has (the n-g, s-h trouble English
 *                and Gaelic meet).
 *   repurpose    a letter whose sound the language lacks is given a new
 *                sound: Greek turned the Phoenician ʔ h ħ ʕ into vowels
 *                (adopt.js), Latin C, Q, X and Y took Greek values, Turkish
 *                c is /dʒ/, Spanish and Basque z, x, and Hungarian cs.
 *
 * Letters for sounds the language does not have are then either dropped (Greek
 * lost san and koppa, Latin lost Z, the 1928 Turkish reform q w x, Vietnamese
 * Quoc ngu f j w z) or kept for loanwords and names (Persian keeps the Arabic
 * ث ص ض ط ظ, which it reads as s s z t z; Finnish keeps b c f; Kazakh
 * Cyrillic keeps Russian ё щ ъ ь ы). Here a fraction are dropped and the rest
 * flagged `loanOnly`.
 *
 * Sources: Wells, "Orthographic diacritics and multilingual computing" (Language
 * Problems and Language Planning 24, 2000; phon.ucl.ac.uk/home/wells/dia);
 * Daniels and Bright, The World's Writing Systems (1996); the Wikipedia
 * articles Persian alphabet, Urdu alphabet, Kazakh alphabet, Cyrillic
 * alphabets, Latin-script alphabets, Digraph (orthography).
 *
 * Every draw has its own stream, derive(seed, stage, language, purpose, ...),
 * so a language's letters do not depend on any other language's and rolling
 * one language again moves no other.
 */

import { derive } from '../rng.js';
import { parseWord } from '../features.js';
import { toPath, inkBox, similarity } from './strokes.js';
import { MARKS, featureDist } from './adopt.js';
import { turnStage } from './direction.js';

export const ADAPT_SEED = 'script-adapt/0001';

/** Marks are told apart by the road they are: a dot, bar or ring is a diacritic, the rest change the letter's shape. */
const DIACRITIC = new Set(['a dot above', 'a dot below', 'a bar above', 'a bar below', 'a ring above']);
const KINDS = { diacritic: MARKS.filter((m) => DIACRITIC.has(m.label)), shape: MARKS.filter((m) => !DIACRITIC.has(m.label)) };

const PLAIN = /[˥-˩ːʰʲʷʼ̞̃]/gu;
export const plainOf = (ipa) => (ipa || '').replace(PLAIN, '');
const VOWEL_RE = /[aeiouəɛɔɪʊɨʉɯyøœæɑɒʌɤɐ]/u;
const kindOf = (s) => s.value?.kind ?? (VOWEL_RE.test(s.value?.sound || '') ? 'V' : 'C');

/** How much of each road a kind of script takes (see the header). */
const WEIGHTS = {
    alphabet: { diacritic: 0.35, shape: 0.15, digraph: 0.25, repurpose: 0.25 },
    abjad: { diacritic: 0.8, shape: 0.15, digraph: 0, repurpose: 0.05 },
    abugida: { diacritic: 0.3, shape: 0.5, digraph: 0, repurpose: 0.2 },
};
/** Of the letters a language has no sound for, the share dropped (the rest are kept for loanwords). */
const DROP = 0.6;

const segOf = (() => {
    const c = new Map();
    return (s) => { if (!c.has(s)) { let p = null; try { p = parseWord(s)[0] || null; } catch { p = null; } c.set(s, p); } return c.get(s); };
})();
const dist = (a, b) => { const x = segOf(a), y = segOf(b); return x && y ? featureDist(x, y) : 50; };

/** What a language needs of a script: its sounds (plain), by kind. */
function soundsOf(stage, state) {
    const cons = [...new Set(state.inventory.consonants.map((c) => plainOf(c.ipa)).filter(Boolean))];
    const vows = stage.type === 'abjad' ? [] : [...new Set(state.inventory.vowels.map((v) => plainOf(v.ipa)).filter(Boolean))];
    return { cons, vows };
}

/** The sounds a stage leaves a language without a letter for, and the letters it has no sound for. */
export function gaps(stage, state) {
    if (!['alphabet', 'abjad', 'abugida'].includes(stage.type) || !state?.inventory) return { missing: [], unused: [] };
    const { cons, vows } = soundsOf(stage, state);
    const have = new Set(stage.signs.filter((s) => s.value?.sound).map((s) => plainOf(s.value.sound)));
    const covered = (v) => have.has(v) || (stage.type === 'abugida' && (stage.marks?.[v] || v === stage.inherent)) || !!stage.digraphs?.[v];
    const missing = [...cons.filter((c) => !covered(c)).map((s) => [s, 'C']), ...vows.filter((v) => !covered(v)).map((s) => [s, 'V'])];
    const mine = new Set([...cons, ...vows]);
    const unused = stage.signs.filter((s) => s.value?.sound && !mine.has(plainOf(s.value.sound)) && !(stage.type === 'abjad' && kindOf(s) === 'V'));
    return { missing, unused };
}

/** The sounds the language has in a row inside its words, to keep a digraph from reading as two sounds. */
function sequences(state) {
    const seen = new Set();
    for (const e of state.entries || []) {
        if (!e.core || e.retired || e.paradigm || !e.form?.length) continue;
        for (let i = 1; i < e.form.length; i++) seen.add(`${plainOf(e.form[i - 1].ipa)}|${plainOf(e.form[i].ipa)}`);
    }
    return seen;
}

const round2 = (strokes) => strokes.map((t) => ({ ...t, pts: t.pts.map(([x, y]) => [Math.round(x * 100) / 100, Math.round(y * 100) / 100]) }));
const CACHE = new WeakMap();

/**
 * The stage as `state`'s language writes it. A stage built for this very
 * language (`stage.language`), or a kind of script that has no letters for
 * sounds (logographic, pictographic), is returned as it is. Otherwise a copy:
 * new letters for missing sounds, letters given new sounds, unused letters
 * dropped or flagged `loanOnly`, and `adapted` listing what was done.
 */
export function adaptStage(stage, state, seed = ADAPT_SEED, { turn = null } = {}) {
    if (!stage || !state?.inventory || stage.logographic || !['alphabet', 'abjad', 'abugida'].includes(stage.type)) return stage;
    if (stage.language === state.langId || stage.adaptedFor || stage.turnedFor) return stage;
    const key = `${state.langId}|${seed}|${turn ? `${turn.turn}:${turn.across}` : ''}|${[...state.inventory.consonants, ...state.inventory.vowels].map((p) => p.ipa).join(',')}`;
    let per = CACHE.get(stage);
    if (!per) CACHE.set(stage, (per = new Map()));
    if (per.has(key)) return per.get(key);
    // a people that took the script up may write it the other way round (direction.js: Greek, Brahmi, Old Uyghur)
    const out = build(turn ? turnStage(stage, turn, state.langId) : stage, state, seed);
    per.set(key, out);
    return out;
}

function build(stage, state, seed) {
    const lang = state.langId;
    const w = WEIGHTS[stage.type];
    const { missing, unused } = gaps(stage, state);
    if (!missing.length && !unused.length) return stage;
    const mine = new Set([...soundsOf(stage, state).cons, ...soundsOf(stage, state).vows]);
    let signs = stage.signs.map((s) => ({ ...s }));
    const spare = new Set(unused.map((s) => s.id));            // letters still without a sound
    const seqs = sequences(state);
    const log = { made: [], repurposed: [], digraphs: [], dropped: [], loanOnly: [] };
    const digraphs = { ...(stage.digraphs || {}) };
    const marks = stage.marks ? { ...stage.marks } : null;
    const taken = new Set();
    const bySound = (snd) => signs.find((s) => s.value?.sound && plainOf(s.value.sound) === snd && !spare.has(s.id));

    // the nearest sounds are settled first, as a scribe takes the easy ones first
    const order = missing.map(([snd, kind]) => {
        const near = signs.filter((s) => s.value?.sound && kindOf(s) === kind && !spare.has(s.id)).map((s) => ({ s, d: dist(snd, plainOf(s.value.sound)) })).sort((a, b) => a.d - b.d || (a.s.id < b.s.id ? -1 : 1))[0];
        return { snd, kind, near };
    }).sort((a, b) => (a.near?.d ?? 99) - (b.near?.d ?? 99) || (a.snd < b.snd ? -1 : 1));

    for (const { snd, kind, near } of order) {
        const rng = derive(seed, stage.id, lang, 'sound', snd);
        const base = near?.s;
        if (!base) continue;
        const opts = [];
        const repCands = [...spare].map((id) => signs.find((s) => s.id === id)).filter((s) => s && (kind === 'V' || kindOf(s) === 'C') && (kindOf(s) === kind ? dist(snd, plainOf(s.value.sound)) <= 4 : kind === 'V'));
        if (w.repurpose && repCands.length) opts.push(['repurpose', w.repurpose]);
        if (w.diacritic) opts.push(['diacritic', w.diacritic]);
        if (w.shape) opts.push(['shape', w.shape]);
        // a digraph: the nearest letter and a second (h for a fricative or affricate, the letter doubled for a nasal or liquid, else h)
        let pair = null;
        if (w.digraph && kind === 'C') {
            const f = segOf(snd)?.f || {};
            const second = ['fricative', 'affricate'].includes(f.manner) ? 'h' : ['nasal', 'trill', 'tap'].includes(f.manner) || f.lateral ? plainOf(base.value.sound) : f.place === 'palatal' ? 'j' : 'h';
            const sb = bySound(second);
            if (sb && !seqs.has(`${plainOf(base.value.sound)}|${second}`) && !Object.values(digraphs).some((d) => d[0] === plainOf(base.value.sound) && d[1] === second)) pair = [plainOf(base.value.sound), second];
            if (pair) opts.push(['digraph', w.digraph]);
        }
        const road = rng.pickWeighted(opts, (o) => o[1])[0];
        if (road === 'digraph') { digraphs[snd] = pair; log.digraphs.push(`${snd} = ${pair.join('+')}`); continue; }
        if (road === 'repurpose') {
            const c = rng.pick(repCands);
            const at = signs.findIndex((s) => s.id === c.id);
            log.repurposed.push(`${c.value.sound} -> ${snd}`);
            signs[at] = { ...c, value: { ...c.value, sound: snd, kind }, origin: `${c.origin ? `${c.origin}; ` : ''}given to ${snd} in ${lang}, which has no ${c.value.sound}`, repurposed: c.value.sound };
            spare.delete(c.id);
            if (stage.type === 'abugida' && kind === 'V' && marks && !marks[snd]) addMark(marks, stage, snd, near.s, signs[at], rng, taken);
            continue;
        }
        // diacritic or shape: a mark not yet put on this letter, and a result that is no other letter
        const pool = KINDS[road].map((m, i) => [m, i]).filter(([, i]) => !taken.has(`${base.id}|${road}|${i}`));
        const pool2 = pool.length ? pool : KINDS[road === 'shape' ? 'diacritic' : 'shape'].map((m, i) => [m, i + 100]);
        let made = null;
        for (let tries = 0; tries < pool2.length && !made; tries++) {
            const [m, i] = rng.pick(pool2.filter(([, j]) => !taken.has(`${base.id}|${road}|${j}`)).length ? pool2.filter(([, j]) => !taken.has(`${base.id}|${road}|${j}`)) : pool2);
            taken.add(`${base.id}|${road}|${i}`);
            const g = m.apply({ strokes: base.strokes.map((t) => ({ ...t, pts: t.pts.map((q) => q.slice()) })) });
            if (signs.some((s) => s.strokes && similarity({ strokes: s.strokes }, g) >= 0.97)) continue;
            made = { m, g, i };
        }
        if (!made) continue;
        const sign = newSign(stage, base, made.g, snd, kind, made.m.label, lang, road);
        signs.push(sign);
        log.made.push(`${snd} (${base.value.sound} with ${made.m.label})`);
        if (stage.type === 'abugida' && kind === 'V' && marks && !marks[snd]) addMark(marks, stage, snd, base, sign, rng, taken);
    }

    // letters still without a sound: dropped, or kept for loanwords
    for (const id of [...spare]) {
        const s = signs.find((x) => x.id === id);
        const drop = derive(seed, stage.id, lang, 'drop', id).pickWeighted([true, false], (v) => (v ? DROP : 1 - DROP));
        if (drop) { signs = signs.filter((x) => x.id !== id); log.dropped.push(s.value.sound); }
        else { signs = signs.map((x) => (x.id === id ? { ...x, loanOnly: true } : x)); log.loanOnly.push(s.value.sound); }
    }
    if (!log.made.length && !log.repurposed.length && !log.digraphs.length && !log.dropped.length && !log.loanOnly.length) return stage;
    const note = [
        log.made.length && `new letters for ${log.made.join(', ')}`,
        log.digraphs.length && `digraphs ${log.digraphs.join(', ')}`,
        log.repurposed.length && `letters given new sounds ${log.repurposed.join(', ')}`,
        log.dropped.length && `letters dropped ${log.dropped.join(' ')}`,
        log.loanOnly.length && `kept for loanwords ${log.loanOnly.join(' ')}`,
    ].filter(Boolean).join('; ');
    const unusedAfter = signs.filter((s) => s.value?.sound && !mine.has(plainOf(s.value.sound)) && !(stage.type === 'abjad' && kindOf(s) === 'V')).length;
    return {
        ...stage, signs, marks, digraphs: Object.keys(digraphs).length ? digraphs : undefined, adaptedFor: lang,
        adapted: { ...log, unusedBefore: unused.length, unusedAfter, missingBefore: missing.length },
        changes: [...(stage.changes || []), { year: null, kind: 'adaptation', note: `as ${lang} writes it: ${note}`, analogue: 'Persian پ چ ژ گ and Urdu ٹ ڈ ڑ from Arabic letters; Czech č š ž; Kazakh ө ү қ ң; Greek vowels from Phoenician consonants' }],
    };
}

/** A letter made from `base` by a mark: its strokes, ink and, for a bicameral or joined script, its capital and joined forms. */
function newSign(stage, base, g, snd, kind, label, lang, road) {
    const apply = (strokes) => KINDS.diacritic.concat(KINDS.shape).find((m) => m.label === label).apply({ strokes: strokes.map((t) => ({ ...t, pts: t.pts.map((q) => q.slice()) })) }).strokes;
    const strokes = round2(g.strokes);
    const sign = {
        ...base, id: `${base.id.split('+')[0]}+${lang}:${snd}`.replace(/[^\w:+~]/g, '_'), concept: null, word: null, value: { sound: snd, kind }, from: base.from ?? null, splitFrom: base.id,
        origin: `${base.value.sound} with ${label}, for ${snd} in ${lang} (${road})`, made: true, adapted: road,
        strokes, path: toPath(g, stage.ductus, 100), box: inkBox(g),
    };
    delete sign.repurposed; delete sign.loanOnly;
    if (base.upperStrokes) { const u = { strokes: apply(base.upperStrokes) }; sign.upperStrokes = round2(u.strokes); sign.upperPath = toPath(u, stage.ductus, 100); sign.upperBox = inkBox(u); }
    if (base.forms) {
        sign.forms = Object.fromEntries(Object.entries(base.forms).map(([k, f]) => { const fg = { strokes: apply(f.strokes) }; return [k, { path: toPath(fg, stage.ductus, 100), box: inkBox(fg), strokes: round2(fg.strokes) }]; }));
    }
    return sign;
}

/** An abugida's vowel mark for a new vowel: the nearest vowel's mark with a tick, in the same place. */
function addMark(marks, stage, snd, base, sign, rng, taken) {
    const from = marks[plainOf(base.value.sound)] || Object.values(marks)[0];
    if (!from?.strokes) return;
    const tick = { pts: [[0.72, 0.02], [0.78, 0.12]], curve: false, closed: false };
    const g = { strokes: [...from.strokes, tick] };
    marks[snd] = { at: from.at, from: sign.id, path: toPath(g, stage.ductus, 100), strokes: g.strokes };
}

/** For reports: how a stage stands for a language, before and after adaptation. */
export function coverage(stage, state, seed = ADAPT_SEED) {
    const before = gaps(stage, state);
    const adapted = adaptStage(stage, state, seed);
    const after = gaps(adapted, state);
    return { missingBefore: before.missing.length, missingAfter: after.missing.length, unusedBefore: before.unused.length, unusedAfter: after.unused.length, adapted };
}
