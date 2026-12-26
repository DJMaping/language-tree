/**
 * Two words for one thing do not stay two words for one thing (DJ, 22 Dec
 * 2026, yes to "duplicates part ways or one dies").
 *
 * A borrowed word that came in beside a native one sat there for good with
 * the very same meaning: 57% of Emaran's meanings had two words or more and
 * nothing to tell them apart. No language keeps that up (Bréal 1897, the "law
 * of differentiation"; Samuels, Linguistic Evolution, 1972). Within some
 * generations one of three things happens:
 *
 *   the native word goes   English lost here "army", æþele "noble" and stow
 *                          "place" to French words
 *   the loan goes          the dictionaries are full of French words that
 *                          English used for a century and dropped
 *   they part ways         one takes a narrower sense (cow and beef, house and
 *                          mansion) or a level of speech (begin and commence,
 *                          hide and conceal)
 *
 * About a third part ways at once: the word was taken for the narrower thing.
 * The rest are settled 30 to 180 years after the loan arrives, basic meanings
 * three times as slowly, so the words of the last few generations are still
 * undecided, as they are on Earth.
 *
 * A basic word (`core`) is never lost here: whether a loan beats it is
 * replacement's to say (lexicon/replacement.js LOAN_PULL). Words of a
 * scripture, modern things and dead languages have their own ways in and are
 * left alone.
 */

import { derive } from '../rng.js';
import { dict } from '../own.js';

/** What comes of a pair, by the contact's kind: [the native word goes, the loan goes], the rest part ways. */
const FATE = dict({ superstrate: [0.35, 0.25], loan: [0.3, 0.3], substrate: [0.1, 0.5], areal: [0.2, 0.4] });
/** The share that part ways the year the loan arrives. */
const AT_ONCE = 0.35;
const EATEN = new Set(['cow', 'bull', 'ox', 'calf (animal)', 'pig', 'boar', 'sheep', 'lamb', 'goat', 'deer', 'chicken', 'hen', 'duck', 'goose', 'rabbit', 'hare']);
/** The narrower senses a loan takes, by its kind and field, each as on Earth. */
const SENSES = [
    { kinds: ['superstrate'], of: (e) => EATEN.has(e.gloss), sense: 'as meat', attested: 'English cow, pig, sheep and deer beside French beef, pork, mutton and venison' },
    { kinds: ['superstrate'], of: (e) => e.pos === 'n' && e.domain === 'dwelling', sense: 'grand', attested: 'English house beside French mansion, hall beside palace' },
    { kinds: ['superstrate'], of: (e) => e.pos === 'n' && (e.domain === 'craft' || e.domain === 'tool'), sense: 'fine', attested: 'English stool beside French chair, board beside table: the better kind took the French word' },
    { kinds: ['loan', 'areal'], of: (e) => e.pos === 'n' && ['dwelling', 'craft', 'tool', 'food'].includes(e.domain), sense: 'foreign style', attested: 'Japanese to is a sliding door and doa (English door) a hinged one; gohan is rice in a bowl and raisu rice on a plate' },
];
/** Otherwise a level of speech, by the contact's kind. */
const LEVEL = dict({
    superstrate: ['formal', 'English begin, hide and ask beside French commence, conceal and demand'],
    loan: ['fashionable', 'Japanese torikeshi and kyanseru (English cancel), the newer word the smarter'],
    areal: ['fashionable', 'Japanese torikeshi and kyanseru (English cancel), the newer word the smarter'],
    substrate: ['rustic', 'English brock (Welsh broch) beside badger, a country word'],
});

/** Whether a word is a neighbour's, taken in ordinary contact. */
const ordinary = (e) => e.loan && e.id.startsWith('loan:') && !e.loan.learned && !e.loan.displaces && !e.loan.relic && !e.species && !e.faith && !e.core && !e.replaced;

/** When and how a loan's rivalry is settled: its own draws, the same however long the language is followed. */
function fateOf(e, key) {
    const r = derive(...key, 'settle', e.id);
    const [native, loan] = FATE[e.loan.kind] ?? FATE.loan;
    const u = r.float(0, 1), once = r.bool(AT_ONCE), wait = 30 + Math.round(r.float(0, 150));
    const fate = u < native ? 'native goes' : u < native + loan ? 'loan goes' : 'part ways';
    return { fate, wait: fate === 'part ways' && once ? 0 : wait };
}

/**
 * Settle every pair whose time has come by `to`.
 * @param key  the language's seed and roll
 */
export function settlePairs(entries, { from, to, key }) {
    const live = (e) => !e.retired && !e.paradigm && !e.classifier;
    const at = new Map();
    entries.forEach((e, i) => { if (live(e)) { const k = `${e.gloss}|${e.pos}`; if (!at.has(k)) at.set(k, []); at.get(k).push(i); } });
    const due = [];
    for (const list of at.values()) {
        if (list.length < 2) continue;
        for (const i of list) {
            const e = entries[i];
            if (!ordinary(e) || e.settled || e.enteredAt == null || e.enteredAt > to) continue;
            const { fate, wait } = fateOf(e, key);
            // (a basic meaning's words are given longer)
            const basic = list.some((j) => entries[j].core);
            const year = Math.max(from, e.enteredAt + wait * (basic ? 3 : 1));
            if (year <= to) due.push({ i, fate, year });
        }
    }
    if (!due.length) return entries;
    due.sort((a, b) => a.year - b.year || (entries[a.i].id < entries[b.i].id ? -1 : 1));
    const out = entries.slice();
    const shared = new Set(entries.filter((e) => e.sameWordAs && !e.retired).map((e) => e.sameWordAs));
    const retire = (i, by, year) => { out[i] = { ...out[i], gloss: `${out[i].gloss} (archaic)`, retired: true, retiredGloss: out[i].gloss, replacedBy: by, rank: Math.max(out[i].rank, 400), settled: { fate: 'gone', year } }; };
    for (const { i, fate, year } of due) {
        const e = out[i];
        if (!live(e)) continue;
        // its rivals: plain words for the same thing that were there first
        const rivals = at.get(`${e.gloss}|${e.pos}`).filter((j) => j !== i && live(out[j]) && out[j].gloss === e.gloss && !out[j].register
            && (out[j].enteredAt == null || out[j].enteredAt < e.enteredAt || (out[j].enteredAt === e.enteredAt && out[j].id < e.id)));
        if (!rivals.length) continue;
        const kept = rivals.some((j) => out[j].core || shared.has(out[j].id));
        if (fate === 'loan goes') { retire(i, out[rivals[0]].id, year); continue; }
        if (fate === 'native goes' && !kept) {
            for (const j of rivals) retire(j, e.id, year);
            out[i] = { ...e, settled: { fate: 'won', year } };
            continue;
        }
        const kind = e.loan.kind || 'loan';
        const s = SENSES.find((x) => x.kinds.includes(kind) && x.of(e));
        if (s) {
            out[i] = { ...e, gloss: `${e.gloss} (${s.sense})`, settled: { fate: 'narrowed', from: e.gloss, year, attested: s.attested } };
        } else {
            const [register, attested] = LEVEL[kind] ?? LEVEL.loan;
            out[i] = { ...e, register, settled: { fate: 'level', year, attested } };
        }
    }
    return out;
}
