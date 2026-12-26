/**
 * When a contact's words arrive, and which of them nobody notices (DJ, 18 and
 * 22 Dec 2026: "the words all appear in one big go instead of slow
 * additions"; yes to spreading them).
 *
 * ARRIVAL. Every loan of a contact used to enter in the contact's one year:
 * 2,409 of Emaran's in 1350. On Earth they come over generations. Dated by
 * their first record, of a thousand French words in English some 45 came in
 * the first two centuries after 1066, 200 in the third, 300 in the fourth,
 * most of all from 1351 to 1400, and fewer in every century since. Lockhart
 * (The Nahuas after the Conquest, 1992) found the same in Nahuatl after 1519:
 * hardly a Spanish word for a generation, then nouns in numbers for a century,
 * and verbs and small words only after about 1650. So a contact's words come
 * on a curve that rises and falls, nouns ahead of the rest: over three
 * centuries from the start of a conqueror's rule, two and a half of trade, and
 * a little over one where a people gives up its own language for another
 * (they bring its words with them, early). Where the maps say when it ended,
 * lending goes on a century after it, as French words did after the crown was
 * lost. It ends with the language itself, or with the present.
 *
 * TWINS. A word borrowed from a close relative often sounds as the native word
 * already does. Speakers take it for their own word, so there is no loan to
 * show: English has Norse skirt beside shirt, and nobody can say which of the
 * two gave it "house". Emaran held 2,092 such pairs, a word beside its own near copy.
 */

import { derive } from './rng.js';
import { evolveWord } from './soundchange/apply.js';
import { dict } from './own.js';

/** Years a contact goes on lending, where the maps do not say. */
const SPAN = dict({ superstrate: 300, loan: 250, substrate: 120, areal: 200 });
/** Years it goes on after the rule or the neighbourhood ends. */
const TAIL = 100;
/** Where on the curve the most words come: nouns, then the rest. */
const PEAK = dict({ superstrate: [0.45, 0.7], loan: [0.45, 0.65], substrate: [0.2, 0.35], areal: [0.5, 0.6] });

/** The last year a contact lends in, the borrower living on. */
export function lendsUntil(borrowing) {
    if (borrowing.year == null) return null;
    return borrowing.until != null && borrowing.until >= borrowing.year ? borrowing.until + TAIL : borrowing.year + (SPAN[borrowing.kind || 'loan'] ?? SPAN.loan);
}

// a triangle on [0, 1] with its top at m: the share of the words in by then, and when a share of them is in
const inBy = (x, m) => (x <= 0 ? 0 : x >= 1 ? 1 : x < m ? (x * x) / m : 1 - ((1 - x) * (1 - x)) / (1 - m));
const whenIn = (u, m) => (u < m ? Math.sqrt(u * m) : 1 - Math.sqrt((1 - u) * (1 - m)));

/**
 * The year one word arrives, on a stream of its own. `curve` is the whole
 * contact, [first year, last year]; a language that lives through a part of it
 * (from the contact's year to `to`) gets the words of that part.
 */
export function arrivalOf(borrowing, gloss, pos) {
    const c = borrowing.curve;
    if (!c || !(c.to > borrowing.year)) return borrowing.year;
    const [nouns, rest] = PEAK[borrowing.kind || 'loan'] ?? PEAK.loan;
    const m = pos === 'n' ? nouns : rest;
    const span = c.end - c.start;
    const lo = inBy((borrowing.year - c.start) / span, m), hi = inBy((c.to - c.start) / span, m);
    const u = lo + (hi - lo) * derive(String(borrowing.id), 'arrival', gloss, pos).float(0, 1);
    return Math.max(borrowing.year, Math.min(c.to, c.start + Math.round(span * whenIn(u, m))));
}

/**
 * A contact as its borrower lives through it: in one piece where the language
 * lasts as long, else in one piece per stage, each with its `share` of the
 * words. Middle Emaran, ruled from 1350, became Emaran in 1397 with the
 * rule and its words still coming. `line` is the borrower and the stages after
 * it, [{ id, born, end }]. The first piece is the contact itself; the later ones
 * lend words only.
 */
export function acrossStages(borrowing, line) {
    const until = lendsUntil(borrowing);
    if (until == null || !line.length) return [borrowing];
    const start = Math.max(borrowing.year, line[0].born);
    const end = Math.min(until, line[line.length - 1].end);
    if (!(end > start)) return [borrowing];
    const [nouns] = PEAK[borrowing.kind || 'loan'] ?? PEAK.loan;
    const by = (y) => inBy((y - start) / (end - start), nouns);
    const out = [];
    for (const [i, l] of line.entries()) {
        const from = i ? l.born : start, to = Math.min(end, l.end);
        if (i && from >= end) break;
        const share = Math.round((by(to) - by(from)) * 1000) / 1000;
        const piece = { ...borrowing, curve: { start, end, to }, share };
        out.push(i ? { ...piece, id: `${borrowing.id}:on:${l.id}`, toId: l.id, year: from, wordsOnly: true } : piece);
    }
    return out;
}

/** How far apart two words sound: the share of their sounds that differ (stress and length aside). */
export function soundGap(a, b) {
    const x = a.map((p) => plain(p)), y = b.map((p) => plain(p));
    const n = Math.max(x.length, y.length);
    if (!n) return 0;
    let row = Array.from({ length: y.length + 1 }, (_, j) => j);
    for (let i = 1; i <= x.length; i++) {
        const next = [i];
        for (let j = 1; j <= y.length; j++) next.push(Math.min(row[j] + 1, next[j - 1] + 1, row[j - 1] + (x[i - 1] === y[j - 1] ? 0 : 1)));
        row = next;
    }
    return row[y.length] / n;
}
const plain = (p) => p.ipa.replace(/[ˈˌː]/gu, '');

/** At this gap or under, a loan is taken for the native word. */
const TWIN = 0.34;

/**
 * A contact's loans without the twins: each is held against the words the
 * borrower has for the same meaning, as they were said the year it arrived,
 * and against the loans it took before (`before`, as adapted).
 */
export function dropTwins(loans, state, rules, before = []) {
    const own = new Map();
    const put = (e) => { const k = `${e.gloss}|${e.pos}`; if (!own.has(k)) own.set(k, []); own.get(k).push(e); };
    for (const e of state.entries) if (!e.retired && !e.paradigm && !e.classifier && e.form?.length) put(e);
    const earlier = new Map();
    for (const e of before) {
        const k = `${e.gloss}|${e.pos}`;
        if (!earlier.has(k)) earlier.set(k, []);
        earlier.get(k).push(e);
    }
    return loans.filter((l) => {
        const k = `${l.gloss}|${l.pos}`;
        for (const e of earlier.get(k) || []) if (soundGap(e.form, l.form) <= TWIN) return false;
        const mine = own.get(k);
        if (!mine) return true;
        const upTo = rules.filter((r) => r.year == null || r.year <= l.enteredAt);
        for (const e of mine) {
            const now = evolveWord(e.form, upTo, { rootId: e.id, rank: e.rank, domain: e.domain, pos: e.pos, phonotactics: state.phonotactics, enteredAt: e.enteredAt }).segments;
            if (soundGap(now, l.form) <= TWIN) return false;
        }
        return true;
    });
}
