/**
 * How signs change (DJ, 19 Dec 2026).
 *
 * Sign languages change as spoken ones do, at a similar rate, by different
 * means. The tendencies below are those reported for ASL by Frishberg (1975,
 * "Arbitrariness and iconicity: historical change in American Sign Language",
 * Language 51), by comparing signs recorded in the 19th century with their
 * modern descendants, and for sign languages in general by Battison (1978)
 * and Klima and Bellugi (1979):
 *
 *   - unmarking: an odd handshape becomes one of the common few (A S B 5 1 C O);
 *   - centralising: signs made on the arm and trunk drift toward the face and
 *     the neutral signing space in front of the body;
 *   - reduction: large movements shrink and move from the shoulder and
 *     elbow to the wrist and fingers;
 *   - symmetry and dominance: two-handed signs lose the second hand or come
 *     to obey Battison's two conditions (params.js);
 *   - reduplication wears down, and contact loosens (a tap becomes a touch);
 *   - compounds fuse: two signs in a row become one, the first sign's
 *     movement lost and its handshape assimilated.
 *
 * Every such step loses part of the image the sign was coined with, so the
 * measured iconicity (lexicon.js iconicity) falls with age. Frequent signs go
 * first, as frequent words do. Separately a sign may be replaced: its image
 * is dropped for another. At 3% a generation of 25 years, two daughters of one
 * language keep about 60% cognate signs after 170 years, which is the figure
 * Woodward (1978) reports for ASL and French Sign Language.
 *
 * All draws come from streams derived from (seed, language, year, concept,
 * purpose), so one language's changes never move another's.
 */

import { derive } from '../rng.js';
import { CENTRALISE, HANDSHAPES, MOVEMENTS, nearestUnmarked, repairBattison } from './params.js';
import { coinSign, inherit } from './lexicon.js';

export const GENERATION = 25;

export const DEFAULT_DIALS = {
    erosion: 0.1,       // chance a tendency applies to a sign in a generation, before frequency
    replace: 0.03,      // chance a sign is replaced by a new coinage in a generation
    handLoss: 0.5,      // how readily two-handed signs lose a hand
};

const log = (sign, year, tendency, detail) => sign.history.push({ year, tendency, detail });

/** One generation of wear on one sign. `scale` shortens the step for a part-generation. */
export function erodeSign(sign, year, rng, dials, freq, scale = 1) {
    const p = dials.erosion * (0.6 + 0.8 * freq) * scale;
    const f = sign.form;
    if (!HANDSHAPES[f.hs].core && rng.bool(p * 1.4)) {
        const to = nearestUnmarked(f.hs);
        if (to !== f.hs) { log(sign, year, 'unmarking', `handshape ${f.hs} to ${to}`); f.hs = to; }
    }
    if (CENTRALISE[f.loc] && rng.bool(p)) {
        const to = CENTRALISE[f.loc];
        log(sign, year, 'centralising', `location ${f.loc} to ${to}`); f.loc = to;
        if (to === 'N') f.con = 'none';
    }
    const m = MOVEMENTS[f.mov];
    if (m.kind === 'path' && !m.both && rng.bool(p * 0.9)) {
        if (f.size === 'l') { f.size = 'm'; log(sign, year, 'reduction', 'a large movement becomes medium'); }
        else if (f.size === 'm') { f.size = 's'; log(sign, year, 'reduction', 'a medium movement becomes small'); }
        else if (rng.bool(0.4)) { const to = rng.pick(['bend', 'twist']); log(sign, year, 'reduction', `the arm movement ${f.mov} becomes a wrist movement (${to})`); f.mov = to; f.size = 'm'; }
    }
    if ((f.two === 'sym' || f.two === 'alt') && f.mov !== 'apart' && f.mov !== 'together' && rng.bool(p * dials.handLoss * (0.4 + freq))) {
        log(sign, year, 'one-handing', 'the second hand is dropped'); f.two = 0; f.ndhs = null;
    } else if (f.two === 'alt' && rng.bool(p)) {
        log(sign, year, 'symmetry', 'alternating hands come to move together'); f.two = 'sym';
    }
    if (f.con === 'tap' && rng.bool(p * 0.8)) { f.con = 'touch'; log(sign, year, 'contact', 'a tap loosens to a touch'); }
    if (f.rep > 1 && rng.bool(p * 0.7)) { log(sign, year, 'reduplication', `${f.rep} repetitions become ${f.rep - 1}`); f.rep -= 1; }
    if (f.then && rng.bool(p * 2.2)) {
        const t = f.then;
        log(sign, year, 'compound fusion', `the two parts fuse into one sign (${f.hs}+${t.hs} at ${f.loc}+${t.loc})`);
        f.hs = t.hs; f.mov = t.mov; f.rep = 1; f.con = t.con; f.size = t.size === 'm' ? 's' : t.size; f.pr = t.pr; f.fg = t.fg;
        if (t.two && !f.two) { f.two = t.two; f.ndhs = t.ndhs; }
        delete f.then;
    }
    repairBattison(f);
}

/**
 * A lexicon carried from one year to a later one, a generation at a time: each
 * sign wears, and some are replaced. `ctx`: { lang, seed, dials, freqOf, inventory }.
 */
export function evolveLexicon(lex, from, to, ctx) {
    const out = {};
    for (const [k, v] of Object.entries(lex)) out[k] = JSON.parse(JSON.stringify(v));
    for (let y = from; y < to;) {
        const step = Math.min(GENERATION, to - y);
        const scale = step / GENERATION;
        y += step;
        for (const k of Object.keys(out)) {
            const freq = ctx.freqOf(k);
            const rng = derive(ctx.seed, 'sign', ctx.lang, 'evolve', y, k);
            if (rng.bool(ctx.dials.replace * scale * (1.25 - 0.5 * freq))) {
                const prev = out[k];
                const fresh = coinSign(k, derive(ctx.seed, 'sign', ctx.lang, 'replace', y, k), { year: y, lang: ctx.lang, avoid: prev.motive.idx, inventory: ctx.inventory });
                fresh.replaced = prev.cog;
                out[k] = fresh;
            } else erodeSign(out[k], y, rng, ctx.dials, freq, scale);
        }
    }
    return out;
}

/**
 * Take signs from a donor lexicon (a standard that the schools teach, an
 * international sign): each concept where the donor's sign is a different
 * coinage is replaced with probability `rate`.
 */
export function borrowSigns(lex, donorLex, { rate, from, year, seed, lang }) {
    const out = {};
    for (const [k, v] of Object.entries(lex)) {
        const d = donorLex[k];
        if (d && d.cog !== v.cog && derive(seed, 'sign', lang, 'borrow', from, k).bool(rate)) {
            const s = inherit(d, { lang, year, via: from });
            s.origin = 'borrowed'; s.from = from; s.replaced = v.cog;
            delete s.form.nm.mouthing; delete s.mouthingFrom; delete s.variants;   // a loan carries the donor's sign, not its mouthing
            out[k] = s;
        } else out[k] = v;
    }
    return out;
}

/**
 * Initialised signs: where a school teaches the manual alphabet of the
 * written language, signs begin to take the handshape of the first letter of
 * the local word (ASL WATER is a W, FAMILY an F). That is the one way a
 * sign's form is shaped by the spoken language around it. `letterHand(concept)`
 * gives the handshape of that letter, or null where the script has none.
 */
export function initialiseSigns(lex, { rate, year, seed, lang, letterHand }) {
    const out = {};
    for (const [k, v] of Object.entries(lex)) {
        const hs = letterHand(k);
        if (hs && hs !== v.form.hs && v.motive.kind !== 'pointing' && derive(seed, 'sign', lang, 'initialise', k).bool(rate)) {
            const s = JSON.parse(JSON.stringify(v));
            s.history.push({ year, tendency: 'initialisation', detail: `handshape ${s.form.hs} becomes ${hs}, the first letter of the local word` });
            s.form.hs = hs; s.initialised = true;
            repairBattison(s.form);
            out[k] = s;
        } else out[k] = v;
    }
    return out;
}
