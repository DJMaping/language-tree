/**
 * Fingerspelling: a manual alphabet taken from the national script (DJ,
 * 19 Dec 2026).
 *
 * Fingerspelling is the one place a sign language leans on the written form of
 * the language around it. ASL and French Sign Language spell with one hand,
 * one shape for each letter of the Latin alphabet; BSL, Auslan and New Zealand
 * Sign Language spell with two, the signing hand touching the other; Japanese
 * Sign Language has a manual kana syllabary, and signers of both Japanese and
 * Chinese also trace characters in the air or on the palm, since a logography
 * has no letters to spell with. The manual alphabet copies the writing system:
 * an alphabet gets a shape per letter, an abjad (Hebrew, Arabic) per consonant,
 * an abugida a shape per consonant with the vowel shown by a change of the
 * hand, and so on.
 *
 * Andah's national scripts (data/scripts.json, as the script history puts
 * them in 1765) include every one of these kinds, so each language here is
 * spelled from its own script:
 *
 *   alphabet      a manual letter for every sign of the script
 *   abjad         a manual letter for every consonant; the script writes no vowels
 *   abugida       a manual letter per consonant sign, vowels by the palm's turn
 *   hieroglyphic  the uniliteral consonant signs (as in Egyptian) are spelled
 *   logographic   no letters: the character is traced in the air; names are
 *                 spelled on a small manual set of the spoken language's sounds
 *
 * Whether the alphabet uses one hand or two is a matter of descent, passed
 * down the school lineage with the first teachers (ASL and LSF share it, as do
 * BSL and Auslan), so the builder gives it as `handed`. Letters are shared out
 * by frequency: the commonest letters get the commonest, easiest handshapes.
 */

import { derive } from '../rng.js';
import { HANDSHAPES, blankForm, repairBattison } from './params.js';

const ROUNDS = [
    { pr: 'f', fg: 'u' },   // palm to the viewer, fingers up: the first round of shapes
    { pr: 'i', fg: 'u' },
    { pr: 'f', fg: 'd' },
    { pr: 'd', fg: 'f' },
];
const VOWEL_MOD_DIRS = ['f', 'u', 'd', 'i', 'o', 'b'];

function handOrder(rng) {
    const pool = Object.keys(HANDSHAPES);
    const out = [];
    while (pool.length) {
        const pick = rng.pickWeighted(pool, (id) => Math.pow(HANDSHAPES[id].w, 1.4));
        out.push(pick); pool.splice(pool.indexOf(pick), 1);
    }
    return out;
}

/**
 * script: { type, letters: [{ key, kind: 'C'|'V'|'S', glyph? }], vowelMarks?: [{ key }], inherent? }
 * freq: { key: count } from the spoken language's words (optional).
 */
export function buildFingerspelling({ lang, seed, script, handed = 'one', freq = {} }) {
    const rng = derive(seed, 'sign', lang, 'fingerspell');
    const type = script.type;
    let letters = script.letters.slice();
    const notes = [];
    if (type === 'logographic') notes.push('The script has no letters. Signers trace the character in the air or on the palm; names and new words are spelled on a small manual set of the spoken language\u2019s consonants.');
    if (type === 'abjad') notes.push('The script writes consonants only, so the manual alphabet does too; a vowel is not spelled unless a word needs it for sense.');
    if (type === 'hieroglyphic') notes.push('Only the uniliteral consonant signs of the script are spelled; every other sign is signed as a whole word (the script\u2019s determinatives become the sign\u2019s classifier).');
    if (type === 'abugida') notes.push('Each consonant is spelled with its own handshape; the vowel after it is shown by turning the palm, the inherent vowel being the unturned hand.');
    letters.sort((a, b) => (freq[b.key] || 0) - (freq[a.key] || 0));
    const order = handOrder(rng);
    const forms = new Map();
    if (handed === 'two' && type !== 'logographic') {
        // BSL-style: vowels pointed at the fingertips of the other hand, consonants on its palm
        let vi = 0, ci = 0;
        for (const l of letters) {
            const f = blankForm();
            f.two = 'base'; f.ndhs = 'B'; f.pr = 'b'; f.fg = 'f';
            if (l.kind === 'V' && vi < 5) { f.hs = '1'; f.ndhs = '5'; f.loc = `Ft${++vi}`; f.con = 'touch'; f.fg = 'f'; }
            else {
                f.hs = order[ci % order.length]; f.loc = 'Hp'; f.con = ci % 3 === 0 ? 'touch' : ci % 3 === 1 ? 'tap' : 'brush';
                f.mov = ci % 3 === 2 ? 'across' : 'hold'; f.size = 's'; ci++;
            }
            repairBattison(f);
            forms.set(l.key, f);
        }
    } else {
        letters.forEach((l, i) => {
            const f = blankForm();
            const r = ROUNDS[Math.min(ROUNDS.length - 1, Math.floor(i / order.length))];
            f.hs = order[i % order.length]; f.pr = r.pr; f.fg = r.fg; f.loc = 'N'; f.mov = 'hold';
            forms.set(l.key, f);
        });
    }
    const out = letters.map((l) => ({ key: l.key, kind: l.kind, glyph: l.glyph ?? null, form: forms.get(l.key) }));
    const result = { type, handed: type === 'logographic' ? 'one' : handed, letters: out, tracing: type === 'logographic', notes };
    if (type === 'abugida' && script.vowelMarks?.length) {
        result.vowelMods = script.vowelMarks.map((m, i) => ({ key: m.key, palm: VOWEL_MOD_DIRS[(i + 1) % VOWEL_MOD_DIRS.length] }));
        result.inherent = script.inherent ?? null;
    }
    return result;
}

/** The handshape a letter key is spelled with (for initialised signs), or null. */
export function letterHand(fs, key) {
    const l = fs?.letters.find((x) => x.key === key);
    return l ? l.form.hs : null;
}
