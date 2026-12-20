/**
 * Coining signs (DJ, 19 Dec 2026).
 *
 * A sign is coined from an image (concepts.js): a community seizes on how the
 * thing is handled, what it looks like, or where it is on the body, and the
 * hands make that. A coinage is a bundle of parameters (params.js), its
 * motivation and an `ideal`, the form it was coined with. Iconicity is not
 * stored as a number to be lowered; it is measured, as the motivation's
 * strength times how much of the ideal form the sign still has. A sign eroded
 * (change.js) in three parameters of five keeps two fifths of its image,
 * which is what Frishberg (1975) found when she set ASL signs beside their
 * 19th-century forms: the same signs, less like the things they meant.
 *
 * The iconic image is not the spoken word: a sign is not derived from the
 * language spoken around it. BSL and ASL are mutually unintelligible although
 * both communities speak English; ASL descends from French Sign Language,
 * brought to Hartford in 1817 by Laurent Clerc and Thomas Gallaudet, and from
 * the local sign of Martha's Vineyard (Groce 1985). Nothing here reads a
 * spoken word to coin a sign. Only two things borrow from speech, and only
 * after the fact: initialised signs (change.js) take their handshape from the
 * first letter of the local word, and mouthings (generate.js) are the shape of
 * the spoken word on the lips.
 */

import { derive } from '../rng.js';
import { CONCEPT } from './concepts.js';
import { MOTIVATION } from './concepts.js';
import { parseSpec, repairBattison, nearestIn, formSimilarity } from './params.js';

const clone = (o) => JSON.parse(JSON.stringify(o));

/**
 * Coin a sign for a concept from one stream. `image` fixes which image (an
 * index), else one is drawn, never `avoid`. `inventory` restricts the
 * handshapes a young community has contrastive (Sandler 2011).
 */
export function coinSign(concept, rng, { year, lang, image = null, avoid = null, inventory = null }) {
    const c = CONCEPT[concept];
    const idxs = c.images.map((_, i) => i).filter((i) => i !== avoid);
    const idx = image ?? rng.pick(idxs.length ? idxs : [0]);
    const [kind, text, spec] = c.images[idx];
    const p = parseSpec(spec);
    const f = p.form;
    for (const [k, opts] of Object.entries(p.alt)) f[k] = rng.pick(opts);
    if (inventory) { f.hs = nearestIn(f.hs, inventory); if (f.then) f.then.hs = nearestIn(f.then.hs, inventory); }
    repairBattison(f);
    return {
        concept, cog: `${concept}:${lang}:${idx}:${year}`, form: f, ideal: clone(f),
        motive: { kind, image: text, idx }, base: MOTIVATION[kind], coinedYear: year, origin: 'coined', from: null, history: [],
    };
}

/** 0..1: how much of the image the sign keeps (its motivation times the share of its coined form left). */
export function iconicity(sign) {
    return +(sign.base * formSimilarity(sign.form, sign.ideal)).toFixed(3);
}

/** A copy of a sign for another language's lexicon (the descent changes nothing but the record). */
export function inherit(sign, { lang, year, via = null }) {
    const s = clone(sign);
    if (via) s.via = (sign.via ? sign.via + '>' : '') + via;
    return s;
}

/** A new lexicon: one coined sign for each concept. */
export function foundLexicon(concepts, seed, { lang, year, inventory = null }) {
    const lex = {};
    for (const k of concepts) lex[k] = coinSign(k, derive(seed, 'sign', lang, 'found', k), { year, lang, inventory });
    return lex;
}
