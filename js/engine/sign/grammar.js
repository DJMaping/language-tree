/**
 * A sign language's grammar in outline (DJ, 19 Dec 2026).
 *
 * What is common to the world's sign languages, and why it is not the grammar
 * of the spoken language nearby:
 *
 *   - Space carries grammar. Referents are set at places in the signing space
 *     and a verb of transfer or perception moves between them: GIVE goes from
 *     the giver's place to the receiver's (directional or "agreeing" verbs;
 *     Padden 1988). Plain verbs do not move, and take a pointing sign instead.
 *   - Topic and comment: the thing talked about is set first, with raised
 *     brows and a pause, and what is said of it follows (Liddell 1980 on ASL).
 *   - Non-manual markers do what intonation and particles do in speech: raised
 *     brows for a yes/no question, furrowed brows for a content question,
 *     a headshake for negation, mouth gestures for adverbs (Baker-Shenk 1983;
 *     Liddell 1980).
 *   - Classifier constructions: a handshape that stands for a class of thing
 *     (a person, a vehicle, a flat surface) moves to show where it goes and how
 *     (Supalla 1986; Emmorey 2003).
 *   - Numbers, plurals and aspect are made by changes of the same movement:
 *     repetition for plural, a slow circling for "continually".
 *
 * Village sign languages are different at first. Al-Sayyid Bedouin Sign
 * Language arose within a community with a high rate of hereditary deafness
 * in the last century; within a generation or two it had a consistent SOV
 * order, and the early studies found no agreement in space (Sandler, Meir,
 * Padden and Aronoff 2005, PNAS 102). Kata Kolok, the village sign language of Bengkala in
 * Bali, is used by deaf and hearing villagers alike (Marsaja 2008).
 *
 * A daughter inherits its mother's grammar and each feature may change by
 * chance, rarely: grammar is the most conservative level of a sign language.
 */

import { derive } from '../rng.js';
import { HANDSHAPES } from './params.js';

export const OPTIONS = {
    order: ['SOV', 'SVO'],
    agreement: ['full', 'partial', 'none'],
    timeline: ['sagittal', 'lateral'],
    whPosition: ['final', 'initial', 'both'],
    negation: ['headshake with the verb', 'a sign NOT at the end', 'headshake and a sign NOT'],
    plural: ['reduplication', 'sweeping the sign across space', 'a quantifier sign'],
    numbers: ['one hand to five, then the other hand to ten', 'one hand for one to nine', 'a base of five: the open hand is five'],
    topic: ['raised brows and a pause', 'raised brows and a head tilt', 'a pause and a nod'],
};
const CLASSES = {
    person: ['1', 'V'],
    vehicle: ['3', 'B', 'Bb'],
    animal: ['V', 'Cl', 'U'],
    flatThing: ['B', 'Bb'],
    roundThing: ['C', 'O'],
    thinThing: ['I', '1', 'L'],
    smallHandled: ['Pn', 'Fo', 'F'],
};

/** A fresh grammar, drawn from the language's own stream. */
export function freshGrammar(lang, seed, { village = false } = {}) {
    const rng = derive(seed, 'sign', lang, 'grammar');
    const g = {
        order: village ? 'SOV' : rng.pickWeighted(OPTIONS.order, (o) => (o === 'SOV' ? 0.55 : 0.45)),
        agreement: village ? 'none' : rng.pickWeighted(OPTIONS.agreement, (a) => (a === 'full' ? 0.5 : a === 'partial' ? 0.35 : 0.15)),
        timeline: rng.pick(OPTIONS.timeline),
        whPosition: rng.pick(OPTIONS.whPosition),
        negation: rng.pick(OPTIONS.negation),
        plural: rng.pick(OPTIONS.plural),
        numbers: rng.pick(OPTIONS.numbers),
        topic: rng.pick(OPTIONS.topic),
        classifiers: Object.fromEntries(Object.entries(CLASSES).map(([k, v]) => [k, rng.pick(v)])),
        nonmanual: { yesNo: village ? 'face and body forward, a held look' : 'brows raised, head forward', wh: village ? 'a pointing sign and a questioning look' : 'brows furrowed, head tilted', negation: 'headshake', conditional: 'brows raised, then a pause' },
        roleShift: !village || rng.bool(0.6),
    };
    if (village) {
        g.space = 'absolute: signers point to real places, hills and houses, instead of setting up loci';
        g.timeline = 'none: time is told from the sun or by an event';
    } else g.space = 'relative: referents are set at loci in the signing space';
    return g;
}

/** A daughter's grammar: its mother's, with each feature changing by chance (`years` since the split). */
export function inheritGrammar(parent, lang, seed, years) {
    const rng = derive(seed, 'sign', lang, 'grammar-drift');
    const g = JSON.parse(JSON.stringify(parent));
    const p = Math.min(0.5, 0.12 * (years / 100));
    for (const k of ['order', 'agreement', 'timeline', 'whPosition', 'negation', 'plural', 'numbers', 'topic']) {
        if (rng.bool(p)) { const was = g[k]; const to = rng.pick(OPTIONS[k].filter((x) => x !== was)); if (to) g[k] = to; }
    }
    for (const k of Object.keys(g.classifiers)) if (rng.bool(p)) g.classifiers[k] = rng.pick(CLASSES[k]);
    return g;
}

/** Four example clauses, in glosses (capitals, as sign linguists write them) with their non-manuals above. */
export function exampleClauses(g, gloss) {
    const S = (k) => (gloss[k] || k).toUpperCase().replace(/ \(.*\)/, '');
    const svo = (s, o, v) => (g.order === 'SOV' ? `${s} ${o} ${v}` : `${s} ${v} ${o}`);
    const out = [];
    out.push({ en: 'I see the dog.', gloss: svo(S('I'), S('dog'), S('see')), nm: g.agreement === 'none' ? 'SEE stays at the eye; no movement toward the dog' : 'SEE moves from the signer toward the place where DOG was set' });
    out.push({ en: 'My mother drinks water.', gloss: `${S('mother')} ${S('I')}-POSS ${g.order === 'SOV' ? `${S('water')} ${S('drink')}` : `${S('drink')} ${S('water')}`}`, nm: `topic MOTHER: ${g.topic}` });
    out.push({ en: 'Do you know my father?', gloss: `${S('you')} ${S('father')} ${S('I')}-POSS ${S('know')}`, nm: `yes/no question: ${g.nonmanual.yesNo}` });
    out.push({ en: 'Who gives water?', gloss: g.whPosition === 'initial' ? `WHO ${S('give')} ${S('water')}` : g.whPosition === 'final' ? `${S('give')} ${S('water')} WHO` : `WHO ${S('give')} ${S('water')} WHO`, nm: `content question: ${g.nonmanual.wh}` });
    out.push({ en: 'I do not know.', gloss: g.negation.includes('NOT') ? `${S('I')} ${S('know')} NOT` : `${S('I')} ${S('know')}`, nm: `negation: ${g.nonmanual.negation}` });
    return out;
}

/** The classifier handshapes, with what each stands for, for the view. */
export function classifierTable(g) {
    return Object.entries(g.classifiers).map(([cls, hs]) => ({ class: cls.replace(/([A-Z])/g, ' $1').toLowerCase(), hs, name: HANDSHAPES[hs].name }));
}
