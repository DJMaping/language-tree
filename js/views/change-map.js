/**
 * One sound change on the map (DJ's map idea 12, 21 Dec 2026; Views > Through
 * time, colour by "a sound change"): where a change had happened by a year,
 * lately or long ago, and where it had not, so its spread can be watched and
 * its isogloss drawn, as in Wenker's and Gilliéron's atlases.
 *
 * The changes are the languages' own dated ones (data/sim/measures/
 * sound-changes.json, `andah-engine measures`). A language has a change if it
 * made it itself or was born of one that already had.
 */

export const CHANGE_VALUES = ['in the last 300 years', '300 to 1,000 years before', 'longer ago', 'not', 'no record'];
const RGB = { 'in the last 300 years': [214, 72, 36], '300 to 1,000 years before': [232, 140, 72], 'longer ago': [240, 196, 142], not: [150, 174, 200], 'no record': [92, 96, 104] };
export const changeRgb = (v) => RGB[v] ?? RGB['no record'];

/** The year a language's line last made change `k`, by `year`; null if it never had, undefined if nothing is known of it. */
export function changeYear(data, parentOf, bornOf, id, k, year) {
    let known = false, best = null;
    for (let at = id, until = year, seen = 0; at && seen < 60; seen++) {
        const own = data.languages[at];
        if (own) {
            known = true;
            for (const [i, y] of own) if (i === k && y <= until && (best == null || y > best)) best = y;
        }
        // a mother's changes after her daughter left her never reached the daughter
        until = Math.min(until, bornOf(at) ?? until);
        at = parentOf(at);
    }
    return known ? best : undefined;
}

export function changeValue(data, parentOf, bornOf, id, k, year) {
    const y = changeYear(data, parentOf, bornOf, id, k, year);
    if (y === undefined) return 'no record';
    if (y === null) return 'not';
    return year - y <= 300 ? CHANGE_VALUES[0] : year - y <= 1000 ? CHANGE_VALUES[1] : CHANGE_VALUES[2];
}

/** The changes worth a map (more than one language made them), by kind, commonest first: [[kind, [[index, label, n]]]]. */
export function changeChoices(data) {
    const by = new Map();
    data.changes.forEach(([label, kind, n], i) => { if (n > 1) { if (!by.has(kind)) by.set(kind, []); by.get(kind).push([i, label, n]); } });
    return [...by.entries()].sort((a, b) => b[1].length - a[1].length);
}
