/**
 * The measure behind How different are they (views/drift.js), kept free of the
 * DOM so the tests can run it. See drift.js for what it measures and why.
 */

/** The same edit distance as scripts/build-views.js: per IPA character, over the longer word. */
export function lev(a, b) {
    const A = [...a], B = [...b];
    const d = Array.from({ length: A.length + 1 }, (_, i) => [i, ...Array(B.length).fill(0)]);
    for (let j = 1; j <= B.length; j++) d[0][j] = j;
    for (let i = 1; i <= A.length; i++) for (let j = 1; j <= B.length; j++) {
        d[i][j] = Math.min(d[i - 1][j] + 1, d[i][j - 1] + 1, d[i - 1][j - 1] + (A[i - 1] === B[j - 1] ? 0 : 1));
    }
    return d[A.length][B.length] / Math.max(1, A.length, B.length);
}

/** Compare a daughter's 207 words with an ancestor's. */
export function compare(A, B, glosses) {
    let both = 0, kept = 0, ph = 0;
    const replaced = [], changed = [];
    for (let k = 0; k < glosses.length; k++) {
        const a = A.ids[k], b = B.ids[k];
        if (!a || !b) continue;
        if (a === 'compound' && b === 'compound') continue;   // two compounds: cannot tell whether one is the other
        both++;
        if (a === b) {
            kept++;
            const d = lev(A.words[k], B.words[k]);
            ph += d;
            if (d > 0) changed.push({ gloss: glosses[k], from: A.words[k], to: B.words[k], d });
        } else {
            replaced.push({ gloss: glosses[k], from: A.words[k], to: B.words[k], how: b.startsWith('loan:') ? 'a loan' : b === 'compound' ? 'a compound' : 'a new root' });
        }
    }
    const lex = both ? 1 - kept / both : null;
    const sound = kept ? ph / kept : null;
    return { both, kept, lex, sound, combined: lex == null || sound == null ? lex : 0.5 * lex + 0.5 * sound, replaced, changed };
}
