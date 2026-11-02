/**
 * What is said, with its beat (2 Nov 2026). The views show IPA as the
 * dictionary writes it, without stress marks; a voice needs to know where each
 * word's stress falls, and the language knows (its phonotactics' stress rule:
 * the first syllable, the last, the penult, the Latin rule...). So the IPA a ▶
 * says has each word of two or more syllables marked by that rule, unless the
 * word already carries its own mark (a lexical accent).
 *
 *   withStress(state, 'haˈnoro ponir') -> 'haˈnoro ˈponir'   (Lastnu stresses the penult)
 */

import { parseWord, wordToIpaStressed } from '../features.js';
import { markStress } from '../phonology/phonotactics.js';

const cache = new Map();

export function withStress(state, ipa) {
    if (!state?.phonotactics || !ipa) return ipa;
    const key = `${state.langId}|${ipa}`;
    if (cache.has(key)) return cache.get(key);
    const out = String(ipa).split(/(\s+|[|‖?!.,]+)/).map((w) => {
        if (!w || /^[\s|‖?!.,]+$/.test(w) || /[ˈˌ]/.test(w)) return w;
        try {
            const segs = parseWord(w);
            if (segs.filter((p) => p.type === 'V').length < 2) return w;
            // two vowels of one syllable (a diphthong, a long vowel written twice) carry one mark
            return wordToIpaStressed(markStress(segs, state.phonotactics, { force: true })).replace(/([ˈˌ][^ˈˌ]*?)[ˈˌ]/g, (m, a) => (/[aeiouyøœɛɔəɜɐɑɒæɪʊʌɨɯɤɵɘʉɞɶ]$/u.test(a.normalize('NFD').replace(/\p{M}/gu, '')) ? a : m));
        } catch { return w; }
    }).join('');
    if (cache.size > 5000) cache.clear();
    cache.set(key, out);
    return out;
}
