/**
 * Court speech (DJ, 21 Dec 2026, language idea 4): what is said in front of a
 * king, and of him, in a language's own words.
 *
 * WHAT COURTS DO ON EARTH
 *
 *  Some courts have a whole second vocabulary for the ruler's body and doings
 *  (Thai rachasap; Javanese krama inggil, a few hundred words, mostly parts of
 *  the body, actions and possessions: Poedjosoedarmo 1968, "Javanese speech
 *  levels", Indonesia 6). Its words come from four places:
 *
 *   the prestige language   Thai rachasap is largely Khmer and Sanskrit; the
 *                           English after 1066 dined and slept in chambers
 *                           with the French words;
 *   the past                a court keeps a word, or a way of saying it, that
 *                           the street has dropped;
 *   pictures                a Thai king goes to heaven, a Chinese emperor's
 *                           death is a mountain falling (beng), his face is
 *                           heaven's face;
 *   a mark of holiness      Thai phra- before the king's hand, foot and eye.
 *
 *  And everywhere the ruler is not named but pointed at from below: Pharaoh is
 *  "great house", the Ottoman court the "high gate", a Chinese emperor's "you"
 *  is "beneath the steps", a Thai king's "the dust under the royal feet", and
 *  a Persian says "your slave" for "I" (Brown & Levinson 1987, Politeness;
 *  Head 1978, "Respect degrees in pronominal reference").
 *
 * WHAT THE ENGINE DOES
 *
 *  A family keeps one kind of court (drawn from its seed); a language goes its
 *  own way one time in four, as with its swearing. Every court word is one the
 *  language has or had: a loan with a finer meaning, a word the street has
 *  since replaced (the retired entries), or the word as it was said some
 *  centuries before (its own derivation history). Nothing is added to the
 *  dictionary, and each draw has its own derive() stream. The rates are a
 *  guess at how common each kind is, not a count.
 */

import { derive } from '../rng.js';
import { dict } from '../own.js';
import { parseWord } from '../features.js';
import { spellEntry } from '../phonology/romanise.js';

export const COURTS = [
    { id: 'whole', share: 0.2, name: 'A court language of its own', earth: 'Thai, Javanese, Tibetan', note: 'the ruler\u2019s body, food, sleep and speech all have words nobody else is given' },
    { id: 'foreign', share: 0.25, name: 'The court borrows its words', earth: 'English after 1066, Russian in the 1700s', note: 'the fine word is the foreign one' },
    { id: 'old', share: 0.25, name: 'The court speaks as people used to', earth: 'the court Japanese of the palace women, the law French and "oyez" of England', note: 'it keeps words and sounds the street has dropped' },
    { id: 'titles', share: 0.3, name: 'Only the titles differ', earth: 'most of Europe', note: 'the ruler is addressed from below, and everything else is plain speech' },
];

/** What a court will not say plainly: the plain meaning, and the finer meanings a loan for it may have (English eat, dine). */
export const DOINGS = [
    ['eat', ['feast', 'taste (v)', 'swallow']], ['drink', ['taste (v)', 'swallow']], ['sleep', ['rest', 'dream', 'lie (down)']],
    ['say', ['tell', 'announce', 'command', 'speak']], ['see', ['look', 'watch']], ['hear', ['listen', 'obey']],
    ['give', ['offer', 'reward', 'gift']], ['walk', ['march', 'travel', 'wander']], ['want', ['need']],
    ['know', ['understand', 'learn', 'wisdom']], ['angry', ['anger']], ['house', ['palace', 'castle']], ['food', ['feast', 'meal']],
    ['child', ['heir', 'prince', 'offspring']], ['wife', ['queen', 'bride']], ['word', ['command', 'speech', 'law']],
];
export const BODY = ['eye', 'hand', 'foot', 'face', 'head', 'mouth'];
/** Pictures: what is meant, the pictures attested, and where. In a pair the second word is the thing, the first says whose or which. */
export const PICTURES = dict({
    ruler: [[['big', 'house'], 'great house', 'Egyptian pr-\u02bf\u0101, Pharaoh'], [['high', 'gate'], 'high gate', 'the Ottoman Sublime Porte; Japanese mikado, "honourable gate"'], [['sky', 'son'], 'son of the sky', 'Chinese tianzi, the Son of Heaven']],
    you: [[['foot', 'dust'], 'the dust of the feet', 'Thai, "the dust beneath the royal feet"'], [['step', 'foot'], 'the foot of the steps', 'Chinese bixia, "beneath the steps"'], [['big', 'shadow'], 'the great shadow', 'the Persian and Mughal "shadow of God"']],
    I: [[['slave'], 'slave', 'Persian bande, Malay sahaya'], [['servant'], 'servant', 'Thai and Vietnamese forms for "I" meaning servant'], [['foot', 'dust'], 'the dust of the feet', 'courtly Urdu khaksar, "dust-like"']],
    die: [[['sky', 'go'], 'go to the sky', 'Thai, of a king: "go to heaven"'], [['mountain', 'fall'], 'a mountain falls', 'Chinese beng, of an emperor'], [['sun', 'fall'], 'the sun falls', 'the sun-kings of Egypt, whose death was a joining with the sun'], [['sleep'], 'sleep', 'the "falling asleep" of Christian kings']],
    face: [[['sky', 'face'], 'the sky\u2019s face', 'Chinese tianyan, "heaven\u2019s countenance"'], [['sun', 'face'], 'the sun\u2019s face', 'Persian royal poetry']],
});

const spokenOf = (st) => {
    const by = new Map();
    for (const e of st.entries) if (!e.retired && !e.paradigm && e.form?.length && (!by.has(e.gloss) || (e.core && !by.get(e.gloss).core))) by.set(e.gloss, e);
    return by;
};

/** The family's kind of court, or the language's own. */
export function courtOf(familySeed, langKey) {
    const draw = (r) => { let x = r.float(0, 1); for (const c of COURTS) { x -= c.share; if (x < 0) return c; } return COURTS.at(-1); };
    const family = draw(derive(familySeed, 'court'));
    const r = derive(familySeed, langKey, 'court-own');
    const court = r.bool(0.25) ? draw(r) : family;
    return { court, own: court.id !== family.id };
}

/** A word as it was said in a year: its derivation run only so far. */
function olderForm(state, entry, year) {
    const h = state.histories?.get?.(entry.id);
    if (!h?.steps?.length) return null;
    let ipa = h.protoForm ?? null;
    for (const s of h.steps) if (s.applied && s.year != null && s.year <= year) ipa = s.to;
    return ipa && ipa !== entry.ipa ? ipa : null;
}

/**
 * The court speech of a language: how the ruler is spoken to and of, and the
 * court's words beside the street's. `year` is the year it is heard in.
 */
export function courtSpeech(state, familySeed, langKey, year, { lag = 300 } = {}) {
    const by = spokenOf(state);
    const { court, own } = courtOf(familySeed, langKey);
    const rng = (...k) => derive(familySeed, langKey, 'court', ...k);
    const spell = (form) => state.romanisation.spell(form);
    const adjFirst = state.syntax?.adjective === 'AdjN', ownerFirst = state.syntax?.genitive === 'GenN';
    const say = (e) => ({ ipa: e.ipa, spelling: spellEntry(state, e) || spell(e.form), gloss: e.gloss });
    const plain = (g) => (by.has(g) ? say(by.get(g)) : null);
    const phrase = (glosses) => {
        const es = glosses.map((g) => by.get(g));
        if (es.some((e) => !e)) return null;
        // a describing word or an owner before its noun or after it, as the language sets them; a verb by its clause order
        const verbLast = es[1]?.pos === 'v', first = es[0]?.pos === 'adj' ? adjFirst : verbLast ? !/^V/.test(state.syntax?.order || 'SVO') : ownerFirst;
        const seq = es.length < 2 || first ? es : [es[1], es[0]];
        return { ipa: seq.map((e) => e.ipa).join(' '), spelling: seq.map((e) => spellEntry(state, e) || spell(e.form)).join(' '), gloss: seq.map((e) => e.gloss).join(' ') };
    };
    const picture = (key) => {
        const able = PICTURES[key].map(([g, literal, earth]) => ({ said: phrase(g), literal, earth })).filter((x) => x.said);
        return able.length ? able[rng('picture', key).int(0, able.length - 1)] : null;
    };

    const address = [['The ruler, spoken of', 'ruler', 'king'], ['\u201cYou\u201d, to the ruler', 'you', 'you (polite)'], ['\u201cI\u201d, to the ruler', 'I', 'I']]
        .map(([label, key, g]) => { const p = picture(key); return p && { label, plain: plain(g) ?? (key === 'you' ? plain('you (sg)') : null), ...p }; }).filter(Boolean);
    const death = picture('die');
    const words = [];
    if (death && court.id !== 'titles') words.push({ meaning: 'die', plain: plain('die'), court: death.said, how: `a picture: \u201c${death.literal}\u201d`, earth: death.earth });

    // how a court of this kind makes a finer word, its own way first
    const loan = (g, finer) => { for (const f of finer) { const e = by.get(f); if (e?.loan && !e.loan.relic && e !== by.get(g)) return { court: say(e), how: `a borrowed word; in the street it means \u201c${f}\u201d`, from: e.loan.from }; } return null; };
    const lostWord = (g) => {
        const e = state.entries.filter((x) => x.retired && x.retiredGloss === g && x.form?.length && x.ipa !== by.get(g)?.ipa).at(-1);
        return e ? { court: { ...say(e), gloss: g }, how: 'the old word, which the street has replaced' } : null;
    };
    const oldSound = (g) => {
        const e = by.get(g), ipa = e && olderForm(state, e, year - lag);
        if (!ipa) return null;
        try { return { court: { ipa, spelling: spell(parseWord(ipa)), gloss: g }, how: `the same word as it was said ${lag} years before` }; } catch { return null; }
    };
    const ways = { whole: [loan, lostWord, oldSound], foreign: [loan, lostWord], old: [lostWord, oldSound], titles: [] }[court.id];
    for (const [g, finer] of DOINGS) {
        if (!by.has(g)) continue;
        for (const way of ways) { const w = way(g, finer); if (w) { words.push({ meaning: g, plain: plain(g), ...w }); break; } }
    }
    if (court.id === 'whole') {
        const mark = ['holy', 'high', 'big'].find((g) => by.has(g));
        for (const g of BODY) {
            if (!by.has(g)) continue;
            const pic = g === 'face' ? picture('face') : null;
            const p = pic?.said ?? (mark && phrase([mark, g]));
            if (p) words.push({ meaning: `${g} (the ruler\u2019s)`, plain: plain(g), court: p, how: pic ? `a picture: \u201c${pic.literal}\u201d` : `marked \u201c${mark}\u201d`, earth: pic?.earth ?? 'Thai phra- before the king\u2019s hand, foot and eye' });
        }
    }
    return { court, own, address, words };
}
