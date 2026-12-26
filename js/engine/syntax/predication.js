/**
 * How a language says "be", "have" and "it rains" (DJ, 26 Dec 2026: "massive
 * improvements"). Every language said them as English does, with a verb "be",
 * a verb "have" and a dummy "it"; Earth's mostly do not.
 *
 *   copula      "the man is a king": a verb (English), nothing in the present
 *               (Arabic, Indonesian), nothing only for "he, she, it, they"
 *               (Hungarian), or a pronoun (Hebrew hu, and Mandarin shì, once
 *               "this"). Zero copula is possible in 175 of 386 (WALS 120A).
 *   adjective   "the man is old": the adjective takes the verb's endings, as
 *               in Japanese and Mandarin (WALS 118A: 151 of 386 do, 103 mix),
 *               or is said as "a king" is, through the copula.
 *   locative    "the king is in the house": the same verb, or one of its own,
 *               as Spanish estar ("stand") beside ser (WALS 119A: different in
 *               269 of 386).
 *   possession  "I have a dog" (WALS 117A, 240 languages): a verb "have" (63),
 *               "I am with a dog" (59), "at me is a dog" (48), "as for me, a
 *               dog is" (48), "my dog is" (22).
 *   existential "there is a house": with the verb of being somewhere, or with
 *               "have" (French il y a, Mandarin yǒu).
 *   weather     "it rains": the verb alone (Latin pluit), "rain falls" (Japanese
 *               ame ga furu), "rain comes", "the sky rains", "rain rains", or
 *               a dummy "it" (Eriksen, Kittilä and Kolehmainen 2010; the
 *               shares here are estimates).
 *
 * Drawn at the root and inherited, so a family shares them; they change along
 * the lineage, and spread to neighbours, as possession and the zero copula do
 * in areas on Earth. They change no word, only how a sentence is put together.
 */

const weighted = (rng, table) => rng.pickWeighted(table, (x) => x[1])[0];

/** The values each can take, with their shares at the root. */
export const PREDICATION = {
    copula: [['verb', 0.5], ['zero', 0.3], ['zero-third', 0.12], ['pronoun', 0.08]],
    adjectivePredicate: [['verbal', 0.45], ['copula', 0.55]],
    locative: [['be', 0.34], ['sit', 0.23], ['stand', 0.17], ['live', 0.13], ['stay', 0.13]],
    possession: [['have', 0.26], ['comitative', 0.25], ['locative', 0.2], ['topic', 0.2], ['genitive', 0.09]],
    existential: [['be', 0.75], ['have', 0.25]],
    weather: [['bare', 0.3], ['falls', 0.3], ['comes', 0.15], ['sky', 0.1], ['cognate', 0.1], ['dummy', 0.05]],
};

/** Ways each changes: what it can turn into, and how readily in a thousand years. */
const PATHS = {
    // the copula cycle: a pronoun hardens into a verb, a verb wears away, a pronoun fills the gap (Stassen; Hebrew, Mandarin)
    copula: { verb: [['zero', 0.06]], zero: [['pronoun', 0.08], ['verb', 0.03]], 'zero-third': [['zero', 0.05], ['verb', 0.06]], pronoun: [['verb', 0.15]] },
    adjectivePredicate: { verbal: [['copula', 0.04]], copula: [['verbal', 0.03]] },
    locative: { be: [['stand', 0.015], ['sit', 0.02], ['live', 0.01], ['stay', 0.01]], sit: [['be', 0.02]], stand: [['be', 0.02]], live: [['be', 0.02]], stay: [['be', 0.02]] },
    // "have" grows from "hold" or "with" (Romance tenēre, Bantu -na), and can give way to "at me is" (Russian)
    possession: { have: [['locative', 0.015]], comitative: [['have', 0.06]], locative: [['have', 0.03]], topic: [['have', 0.03]], genitive: [['topic', 0.03], ['locative', 0.02]] },
    existential: { be: [['have', 0.02]], have: [['be', 0.02]] },
    weather: { bare: [['falls', 0.02]], falls: [['bare', 0.015], ['comes', 0.01]], comes: [['falls', 0.02]], sky: [['bare', 0.02]], cognate: [['falls', 0.02]], dummy: [['bare', 0.05]] },
};

/** How readily a neighbour's way is taken over, at contact weight 1. */
const AREAL = { possession: 0.14, copula: 0.14, weather: 0.1, existential: 0.08, adjectivePredicate: 0.07, locative: 0.07 };

const WHAT = {
    copula: { verb: 'a verb "be"', zero: 'no word for "is"', 'zero-third': 'no word for "is" of a third person', pronoun: 'a pronoun for "is"' },
    adjectivePredicate: { verbal: 'adjectives taking the verb\'s endings', copula: 'adjectives said like nouns' },
    locative: { be: 'the same verb for being somewhere', sit: '"sit" for being somewhere', stand: '"stand" for being somewhere', live: '"live" for being somewhere', stay: '"stay" for being somewhere' },
    possession: { have: 'a verb "have"', comitative: '"I am with it"', locative: '"at me it is"', topic: '"as for me, it is"', genitive: '"mine is"' },
    existential: { be: '"there is" with the verb of being', have: '"there is" with "have"' },
    weather: { bare: '"rains"', falls: '"rain falls"', comes: '"rain comes"', sky: '"the sky rains"', cognate: '"rain rains"', dummy: '"it rains"' },
};
export const PREDICATION_LABEL = { copula: '"is"', adjectivePredicate: 'adjectives as predicates', locative: 'being somewhere', possession: '"have"', existential: '"there is"', weather: 'the weather' };
export const describePredication = (syntax) => Object.keys(PREDICATION).filter((k) => syntax?.[k]).map((k) => WHAT[k][syntax[k]]);

/** The root's ways, from its own stream so no other draw moves. */
export function generatePredication(rng, declared = {}) {
    const out = {};
    for (const [key, table] of Object.entries(PREDICATION)) {
        const drawn = weighted(rng, table);
        out[key] = declared[key] || drawn;
    }
    return out;
}

/** The changes on one edge: its own drift, and what neighbours pass on. -> syntax events. */
export function planPredicationChange(syntax, rng, { from, to, rate = 1, areal = [], weight } = {}) {
    if (!syntax) return [];
    const events = [];
    const span = Math.max(1, (to ?? from) - from);
    const at = (t) => Math.round(from + t * span);
    for (const key of Object.keys(PREDICATION)) {
        const has = syntax[key];
        if (!has) continue;
        let next = null, donor = null, year = null;
        for (const a of areal) {
            const theirs = a.donorSyntax?.[key];
            const w = weight(a, rate);
            if (!theirs || theirs === has || !(w > 0) || !rng.bool(Math.min(0.6, AREAL[key] * w))) continue;
            next = theirs; donor = a.from; year = a.year ?? at(0.5);
            break;
        }
        if (!next) {
            const steps = PATHS[key][has] || [];
            const total = steps.reduce((s, x) => s + x[1], 0);
            if (!total || !rng.bool(Math.min(0.5, total * (span / 1000) * rate))) continue;
            next = weighted(rng, steps);
            year = at(0.35 + rng.next() * 0.5);
        }
        events.push({
            year, parameter: key, from: has, to: next, cause: donor ? 'areal' : 'drift', ...(donor ? { donor } : {}),
            note: `${PREDICATION_LABEL[key]}: ${WHAT[key][next]} in place of ${WHAT[key][has]}${donor ? ', as the neighbouring language says it' : ''}`,
            analogue: ANALOGUE[key],
        });
    }
    return events;
}

const ANALOGUE = {
    copula: 'Mandarin shì was "this" and became "is"; Russian lost its "is" in the present',
    adjectivePredicate: 'Japanese adjectives take tense endings; English ones need "is"',
    locative: 'Spanish estar, "stand", came to mean "be" somewhere',
    possession: 'Latin said mihi est, "to me is"; its daughters say "I have"',
    existential: 'French il y a, "it there has"',
    weather: 'Weather is said differently even by close relatives',
};

/**
 * What a language has taken from its area (scripts/build-language-areas.js,
 * data/lang-config.json `areas`): the choices it shares with its neighbours,
 * whatever their families, as dated changes.
 */
export function areaChanges(syntax, area, { from, to } = {}, done = []) {
    if (!syntax || !area || (to ?? from) < area.since) return [];
    // an area's way comes after anything the family had already done with that choice
    const year = (key) => Math.max(area.since, from, ...done.filter((c) => c.parameter === key).map((c) => c.year));
    const wanted = { ...area };
    // verb before object all but rules out "that" closing its clause or "than" after the standard (Dryer; Greenberg 22)
    if (area.order?.startsWith('V') || area.order === 'SVO') {
        if (syntax.complementiser === 'final') wanted.complementiser = 'initial';
        if (syntax.comparative === 'standard-marker-adjective') wanted.comparative = 'adjective-marker-standard';
    }
    // nor does contact easily give a verb-object language postpositions, or the reverse (WALS 85A by 83A: 8% and 3%)
    const vo = /^V|^SVO$/.test(wanted.order ?? syntax.order ?? '');
    if (wanted.adposition === (vo ? 'postposition' : 'preposition')) delete wanted.adposition;
    return Object.entries(wanted)
        .filter(([key, value]) => key !== 'since' && key !== 'headFinal' && syntax[key] !== value)
        .map(([key, value]) => ({
            year: year(key), parameter: key, from: syntax[key], to: value, cause: 'areal',
            note: `taken from the languages around it, whatever their family`,
            analogue: 'the Balkans, South Asia and mainland South-East Asia share grammar across families',
        }));
}
