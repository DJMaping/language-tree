/**
 * A meaning as the views show it. The engine makes a derived meaning's words
 * by simple rules ("thing for be borning", "one who judge (v)s") and keys its
 * draws by them, so changing them there would give thousands of words new
 * forms. They are put into proper English here instead, where they are read,
 * with Andah's own species names (engine/lexicon/relabel.js).
 */
import { shownGloss as relabelled } from './engine/lexicon/relabel.js';
import { dict } from './engine/own.js';

const PLURALS = dict({ child: 'children', man: 'men', woman: 'women', foot: 'feet', tooth: 'teeth', mouse: 'mice', goose: 'geese', leaf: 'leaves', knife: 'knives', wife: 'wives', wolf: 'wolves', life: 'lives', half: 'halves', thief: 'thieves', sheep: 'sheep', deer: 'deer', fish: 'fish' });
/** Whole phrases the rules get wrong. */
const PHRASES = [
    [/\bbe borning\b/g, 'being born'], [/\bbing\b/g, 'being'], [/\bdieing\b/g, 'dying'], [/\blieing\b/g, 'lying'], [/\btieing\b/g, 'tying'],
    [/\bforbiding\b/g, 'forbidding'], [/\bbegining\b/g, 'beginning'], [/\bforgeting\b/g, 'forgetting'],
    [/(act of|thing for|place of) musting\b/g, '$1 having to'], [/(act of|thing for|place of) canning\b/g, '$1 being able'],
    [/\bone who musts\b/g, 'one who must'], [/\bone who cans\b/g, 'one who can'],
];

const ing = (w) => (/[^aeiou]e$/.test(w) ? `${w.slice(0, -1)}ing` : /^[^aeiou]*[aeiou][bdgklmnprt]$/.test(w) ? `${w}${w.slice(-1)}ing` : `${w}ing`);
const s = (w) => (/[^aeiou]y$/.test(w) ? `${w.slice(0, -1)}ies` : /(s|x|z|ch|sh|o)$/.test(w) ? `${w}es` : `${w}s`);
const quality = (w) => (/[ai]ble$/.test(w) ? `${w.slice(0, -3)}bility` : /[^aeiou]y$/.test(w) && w.length > 4 ? `${w.slice(0, -1)}iness` : `${w}ness`);

export function tidyGloss(g) {
    if (typeof g !== 'string') return g;
    let out = g;
    for (const [from, to] of PHRASES) out = out.replace(from, to);
    // an ending put after the note that tells senses apart goes on the word: "save (rescue)ing" is "saving (rescue)"
    out = out.replace(/([a-z]+) (\([^)]*\))s collectively/g, (m, w, note) => `${PLURALS[w] ?? s(w)} ${note} collectively`);
    out = out.replace(/([a-z]+) (\([^)]*\))(ing|ness|s)\b/g, (m, w, note, end) => `${end === 'ing' ? ing(w) : end === 's' ? s(w) : quality(w)} ${note}`);
    out = out.replace(/\b([a-z]+?)s collectively\b/g, (m, w) => (PLURALS[w] ? `${PLURALS[w]} collectively` : m));
    // "happyness", "availableness"
    out = out.replace(/\b([a-z]{3,}[^aeiou])yness\b/g, '$1iness').replace(/\b([a-z]+)[ai]bleness\b/g, (m) => quality(m.slice(0, -4)));
    return out;
}

/** The meaning as shown: proper English, Andah's species by their own names. */
export const shownGloss = (g) => relabelled(tidyGloss(g));
