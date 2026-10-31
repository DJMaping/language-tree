/**
 * Meanings of canon names (DJ, 31 Oct 2026): a canon place name read in its
 * language's sounds (places.js readName) and split, where it can be, into
 * the language's own words, as a name's etymology is told: Oxford "ford of
 * the oxen", Reykjavík "smoky bay", Kyoto "capital city". The words of a
 * compound name are often clipped (the engine's own compounds keep the
 * first word's first syllables, lexicon/compounds.js), so a piece may be a
 * whole word or the start of one; a linking sound between them may be left
 * over. A name that splits into no words of the language is said to have no
 * clear meaning in it, as most of the world's oldest names have none.
 *
 *   nameMeaning(parts, state) -> { pieces, score, covered } | null
 */

const CLIP = 0.6, LEFT = 1.4, SUB = 0.9;

/**
 * What place names are made of, on Earth (the meanings of England's, the
 * Netherlands' and Japan's town names, which are nearly all of these): the
 * land and the water (hill, river, ford, bay), what people built there
 * (town, bridge, mill), the sky, what grows and lives there, colours, sizes
 * and ages, the quarters of the sky, and the gods and the great. A name
 * that reads as "book lip gift" reads as nothing.
 */
const TOPONYMIC = new Set([
    // the land and the water
    'hill', 'mountain', 'peak', 'ridge', 'pass', 'valley', 'plain', 'field', 'meadow', 'pasture', 'forest', 'wood', 'grove', 'jungle', 'stone', 'rock', 'sand', 'desert',
    'oasis', 'river', 'stream', 'lake', 'pond', 'sea', 'ocean', 'bay', 'island', 'shore', 'coast', 'beach', 'cliff', 'cave', 'marsh', 'spring', 'well', 'waterfall',
    'ford', 'mouth', 'head', 'harbour', 'port', 'delta', 'gorge', 'slope', 'earth', 'land', 'water', 'mud', 'salt', 'ice', 'snow',
    // what people built
    'town', 'village', 'city', 'house', 'home', 'hut', 'fortress', 'castle', 'tower', 'wall', 'gate', 'bridge', 'road', 'market', 'temple', 'shrine', 'altar', 'camp',
    'farm', 'garden', 'orchard', 'vineyard', 'inn', 'palace', 'mill', 'yard', 'courtyard', 'barn', 'church',
    // the sky and the weather
    'sun', 'moon', 'star', 'sky', 'wind', 'rain', 'cloud', 'fire', 'light', 'dawn', 'morning', 'evening', 'summer', 'winter',
    // what grows and lives there
    'tree', 'oak', 'pine', 'palm', 'birch', 'willow', 'cedar', 'olive', 'apple', 'grape', 'fig', 'flower', 'grass', 'reed', 'bamboo', 'bush', 'herb',
    'bird', 'eagle', 'hawk', 'owl', 'swan', 'dove', 'raven', 'crow', 'wolf', 'bear', 'deer', 'boar', 'fox', 'lion', 'tiger', 'horse', 'ox', 'cow', 'bull', 'goat', 'sheep', 'fish', 'snake', 'whale', 'seal', 'bee',
    // what they were like
    'white', 'black', 'red', 'green', 'yellow', 'blue', 'grey', 'brown', 'golden', 'gold', 'silver', 'iron', 'big', 'small', 'great', 'little', 'old', 'new', 'high', 'low',
    'long', 'wide', 'deep', 'cold', 'hot', 'warm', 'dark', 'bright', 'holy', 'good', 'beautiful', 'rich', 'far', 'near', 'green', 'dry', 'wet', 'clear', 'quiet', 'round', 'flat', 'steep',
    'north', 'south', 'east', 'west', 'upper', 'lower', 'first', 'middle',
    // the holy and the great
    'god', 'goddess', 'spirit', 'saint', 'king', 'queen', 'lord', 'chief', 'heaven',
]);

/** The language's words, by their first sound, longest first: whole words and their starts. */
const INDEX = new WeakMap();
function indexOf(state) {
    if (INDEX.has(state)) return INDEX.get(state);
    const by = new Map();
    const seen = new Set();
    for (const e of state.entries) {
        if (e.retired || e.paradigm || e.derivedFrom || !e.form || e.form.length < 2 || !['n', 'adj'].includes(e.pos) || !TOPONYMIC.has(e.gloss.replace(/\s*\(.*\)$/, '')) || e.born != null || (e.domain === 'body' && !['mouth', 'head'].includes(e.gloss))
            || /^(one who|the act of|thing for|place of|of or like|without|little|great) |collectively|again and again|\(archaic\)/.test(e.gloss)) continue;
        const ipa = e.form.map((p) => p.ipa);
        const key = `${ipa.join('')}|${e.gloss}`;
        if (seen.has(key)) continue;
        seen.add(key);
        if (!by.has(ipa[0])) by.set(ipa[0], []);
        by.get(ipa[0]).push({ e, ipa, core: !!e.core });
    }
    for (const list of by.values()) list.sort((a, b) => b.ipa.length - a.ipa.length || b.core - a.core);
    INDEX.set(state, by);
    return by;
}

const isVowel = (ipa) => /[aeiouyæøœɑɒɔəɛɜɞɤɨɪʉʊʌɯɐ]/.test(ipa);

/**
 * One word of a name (its sounds, as IPA strings) split into words: the
 * cheapest cover, by dynamic programming over the sounds. A whole word costs
 * nothing, a clipped one a little, one sound different a little more, a
 * sound left over most.
 */
function split(sounds, by) {
    const n = sounds.length;
    const best = Array(n + 1).fill(null);
    best[0] = { cost: 0, pieces: [] };
    for (let i = 0; i < n; i++) {
        if (!best[i]) continue;
        const here = best[i];
        // a sound left over (a linking vowel, an ending)
        const skip = { cost: here.cost + LEFT, pieces: here.pieces };
        if (!best[i + 1] || skip.cost < best[i + 1].cost) best[i + 1] = skip;
        for (const w of by.get(sounds[i]) || []) {
            // the word whole, or its start (at least two sounds and a vowel), with at most one sound different
            for (let len = Math.min(w.ipa.length, n - i); len >= 2; len--) {
                const whole = len === w.ipa.length;
                // a piece of three sounds or more; a whole word of two only if it is of the basic vocabulary
                if (len < 3 && !(whole && w.core)) continue;
                let diff = 0;
                for (let k = 0; k < len && diff < 2; k++) if (w.ipa[k] !== sounds[i + k]) diff += 1;
                if (diff > 1 || (diff && len < 4)) continue;
                const part = w.ipa.slice(0, len);
                if (!part.some(isVowel)) continue;
                const cost = here.cost + (whole ? 0 : CLIP) + diff * SUB;
                if (!best[i + len] || cost < best[i + len].cost) best[i + len] = { cost, pieces: [...here.pieces, { at: i, len, entry: w.e, whole, diff }] };
            }
        }
    }
    return best[n];
}

/**
 * What a name means in a language, if anything: `parts` are its words read
 * in the language (readName(...).parts). Returns the pieces (each with its
 * entry, whether it is the whole word, the sounds it covers), a score from
 * 0 (no meaning) to 1 (every sound a whole word), and the share of sounds
 * the words cover; null where it splits into nothing.
 */
export function nameMeaning(parts, state) {
    const by = indexOf(state);
    const pieces = [];
    let sounds = 0, covered = 0, cost = 0;
    for (const p of parts) {
        const ipa = p.form.map((ph) => ph.ipa);
        sounds += ipa.length;
        if (p.translated) { pieces.push({ translated: p.translated, text: p.text }); covered += ipa.length; continue; }
        const b = split(ipa, by);
        if (!b) continue;
        cost += b.cost;
        for (const x of b.pieces) { pieces.push({ ...x, text: ipa.slice(x.at, x.at + x.len).join('') }); covered += x.len; }
    }
    if (!pieces.length || !sounds) return null;
    // one or two words is a name's usual make; three is a guess, more is none
    const words = pieces.filter((x) => x.entry).length;
    if (words > 3) return null;
    const score = Math.max(0, 1 - cost / (sounds * LEFT) - Math.max(0, words - 2) * 0.25) * (covered / sounds) ** 2;
    return { pieces, score: +score.toFixed(2), covered: +(covered / sounds).toFixed(2) };
}

/** The meaning in English, in the language's order of modifier and head turned to English's: "white hill". */
export function meaningText(m, state) {
    const glosses = m.pieces.map((x) => x.translated ?? x.entry?.gloss.replace(/\s*\(.*\)$/, '')).filter(Boolean);
    if (glosses.length < 2) return glosses.join('');
    // a language with its adjectives after the noun puts the head first ("hill white"), so English reads it backwards
    const headFirst = state.syntax?.adjective === 'NAdj';
    return (headFirst ? [...glosses].reverse() : glosses).join(' ');
}
