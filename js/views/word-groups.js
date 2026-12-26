/**
 * Which words are the same word, for Word across the tree: turns the lexicon's ids (`r0145`,
 * `r0145+DIM@1093`, `cmp:r0163+r0145+DIM@-363`, `r0153~all`, `loan:dahen`, `compound`) into groups a
 * person can read. No DOM, so scripts/test.js can check it.
 */

/**
 * The language a `loan:` set came from, or null. Usually `loan:<language>`; a word built on a borrowed one
 * keeps the loan's own id instead (`loan:<borrowing>:<word>`, `loan:sim:areal:<from>:<to>:…`,
 * `loan:learned:<from>:…`), and only the borrowing says whose it was.
 */
export function loanDonor(set, model) {
    const rest = set.slice(5);
    if (model.byId.has(rest)) return rest;
    const p = rest.split(':');
    const from = p[0] === 'sim' ? p[2] : p[0] === 'learned' ? p[1] : model.borrowings?.find((b) => b.id === p[0])?.fromId;
    return from && model.byId.has(from) ? from : null;
}

/** The group an id belongs to: an ending added to a word leaves it the same word; a new compound is a new one. */
export function groupKey(set) {
    if (!set) return '';
    if (set.startsWith('loan:') || set === 'compound') return set;
    const bare = set.replace(/@-?\d+/g, '');
    if (bare.startsWith('cmp:')) return `cmp:${bare.slice(4).split('+').filter((p) => /^r\d+/.test(p)).map((p) => p.split('~')[0]).join('+')}`;
    if (bare.includes('~')) return bare.split('+')[0];
    return bare.split('+')[0];
}

const ENDINGS = { DIM: 'a “little” ending', ADJDIM: 'a “somewhat” ending', AUG: 'a “big” ending', INTENS: 'a strengthening ending', COLL: 'a collective ending' };
/** What was added to the group's word in this one form, in words ('' for nothing). */
export function endingNote(set) {
    if (!set || set.startsWith('loan:') || set === 'compound') return '';
    const names = [...set.replace(/@-?\d+/g, '').matchAll(/\+([A-Z]+)/g)].map((m) => ENDINGS[m[1]] ?? 'an ending');
    return names.length ? `with ${[...new Set(names)].join(' and ')}` : '';
}

/**
 * The groups of a family's forms for one meaning, the most spoken first. `rows`: every language of the
 * family with its `id`, `name`, `born`, `living`, `form` and `set`, the proto first.
 */
export function wordGroups(rows, rootId, model) {
    const by = new Map();
    for (const r of rows) {
        const key = groupKey(r.set);
        if (!key) continue;
        const g = by.get(key) || by.set(key, { key, living: 0, all: 0, first: r }).get(key);
        g.all += 1;
        if (r.living) g.living += 1;
        if (r.id === rootId || (g.first.id !== rootId && r.born < g.first.born)) g.first = r;
    }
    const groups = [...by.values()].sort((a, b) => b.living - a.living || b.all - a.all);
    groups.forEach((g, i) => { g.letter = i < 26 ? String.fromCharCode(65 + i) : `${i + 1}`; });
    for (const g of groups) {
        const { key, first } = g;
        const where = first.id === rootId ? `already in ${first.name}` : `first in ${first.name}`;
        if (key.startsWith('loan:')) {
            const donor = model?.byId.get(loanDonor(key, model));
            g.text = donor ? `borrowed from ${donor.name}` : 'a borrowed word';
        }
        // views.json gives every compound of two roots the one id, so these cannot be told apart
        else if (key === 'compound') g.text = first.id === rootId ? `the two-part word of ${first.name}, or a newer compound` : 'a compound of two words (not all the same two)';
        else if (key.startsWith('cmp:')) {
            const inside = groups.filter((o) => o !== g && key.slice(4).split('+').includes(o.key)).map((o) => o.letter);
            g.text = `a new compound, ${where}${inside.length ? `, with word ${inside.join(' and ')} inside it` : ''}`;
        } else if (key.includes('~')) g.text = `another word whose meaning stretched to cover this one, ${where}`;
        else g.text = first.id === rootId ? `the old word of ${first.name}` : `a word ${where}`;
    }
    return groups;
}
