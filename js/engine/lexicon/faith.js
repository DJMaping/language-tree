/**
 * The words of a faith, from its sacred language (DJ, 30 Oct 2026: faith
 * words "from each religion's sacred language, the way Latin, Arabic and Pali
 * words spread with their faiths", the sacred languages my picks for his
 * veto).
 *
 * A people that takes up a faith takes many of its words from the language
 * of its scriptures, in their classical form: English has Latin altar,
 * saint and scripture, Persian and Turkish have Arabic dua and namaz's
 * neighbours, Thai has Pali and Sanskrit for monk, merit and sin. The
 * sacred language is the one its founders spoke, frozen as it stood then;
 * its own descendants keep their native words. Each word is taken or not on
 * its own (roughly half the nouns, a third of the verbs, as Latin's share of
 * English church vocabulary), and a taken word displaces the native one.
 *
 * The faiths and the years each language took one up come from
 * scripts/build-script-history.js (data/history/script-history.json
 * `faiths`): the faith of its lands, from when someone who held it reached
 * them. Every word is of the wider vocabulary (lexicon/wider.js), so none of
 * this moves an older word.
 */

import { wordToIpa } from '../features.js';
import { syllabify } from '../phonology/phonotactics.js';
import { classOf } from './roots.js';
import { adapt } from '../contact.js';
import { dict } from '../own.js';

/**
 * Each religion's sacred language and the year its words are frozen at. Empty
 * until DJ names them (30 Oct 2026: none of my picks were right, "come back to
 * this later"), so no faith lends words yet; the machinery waits. An entry is
 * { lang: '<language id>', year: <the year its words are frozen at>, note }.
 */
export const SACRED = dict({
    // DJ, 19 Dec 2026: "Go for it", after seeing each placed where its faith
    // first appears on his religion maps (data/sim/holy-languages-small.png).
    // The year is the faith's founding (data/history/script-history.json
    // `religions`), or the language's first year if it is younger.
    Kallimethra: { lang: 'aram', year: -1000, note: 'the people who first carried it' },
    Kelhari: { lang: 'classical-ukhdari', year: -200, note: 'Classical Ukhdari, of the Alzurian abjad' },
    Imarel: { lang: 'proto-quaians', year: -400, note: 'Old Quian, of the Quian letters' },
    Thessovai: { lang: 'osnealan', year: -300, note: 'Old Osnealan' },
    // DJ, 20 Dec 2026, asked which language was spoken in Verste in 500 AFA,
    // where Srivandha began (scripts/build-script-history.js `homeland`):
    // "Zanalaric". So its holy words are Proto-Zanalaric's, not Old
    // Sakernlesi's (approved 19 Dec): Verstian and the other Zanalaric
    // languages keep them as their own inherited words, and only believers
    // outside the family borrow them. Its script is still the Sakernlesi one.
    Srivandha: { lang: 'proto-zanalaric', year: 500, note: 'Proto-Zanalaric, as spoken in Verste where the faith began (DJ, 20 Dec 2026)' },
    Passanu: { lang: 'passonin', year: 500, note: 'Old Passonin' },
    Tzinalli: { lang: 'proto-arten', year: -2800, note: 'Old Arten, of the Arten glyphs of Areoix Lie (founded 3000 BFA, before the language\'s first year)' },
});

/**
 * A people that trades with believers but keeps its own faith takes fewer of
 * the faith's words, and through its trading partners, as Swahili took
 * Arabic words with Islam's traders and Malay took Sanskrit ones before
 * either converted (DJ, 19 Dec 2026: "yes"). The share of the believers'
 * rate, a guess between none and the believers' own.
 */
export const TRADE_SHARE = 0.25;

/** The words a faith brings, and how readily each is taken (nouns more than verbs). */
export const FAITH_WORDS = [
    ['prayer', 'n', 0.55], ['worship', 'v', 0.35], ['faith', 'n', 0.5], ['heaven', 'n', 0.45], ['hell', 'n', 0.45],
    ['shrine', 'n', 0.5], ['altar', 'n', 0.6], ['pilgrim', 'n', 0.55], ['pilgrimage', 'n', 0.55], ['saint', 'n', 0.6],
    ['monk', 'n', 0.6], ['prophet', 'n', 0.6], ['ritual', 'n', 0.5], ['offering', 'n', 0.4], ['scripture', 'n', 0.65],
    ['sin', 'n', 0.45], ['virtue', 'n', 0.45], ['afterlife', 'n', 0.4], ['heretic', 'n', 0.55], ['convert', 'v', 0.35],
    ['bless', 'v', 0.35], ['pray', 'v', 0.3],
    // (DJ, 22 Dec 2026, yes to the missing faith words, lexicon/wider.js)
    ['hymn', 'n', 0.5], ['incense', 'n', 0.5], ['sermon', 'n', 0.5], ['creed', 'n', 0.6], ['relic', 'n', 0.55], ['paradise', 'n', 0.55],
    ['angel', 'n', 0.6], ['forgiveness', 'n', 0.35], ['vow', 'n', 0.4], ['penance', 'n', 0.5], ['miracle', 'n', 0.5], ['revelation', 'n', 0.5],
    ['salvation', 'n', 0.5], ['priestess', 'n', 0.4], ['nun', 'n', 0.55], ['abbot', 'n', 0.6], ['novice', 'n', 0.5], ['disciple', 'n', 0.5],
    ['congregation', 'n', 0.5], ['sect', 'n', 0.5], ['heresy', 'n', 0.6], ['blasphemy', 'n', 0.55], ['purification', 'n', 0.4], ['meditation', 'n', 0.5],
    ['chant', 'n', 0.4], ['procession', 'n', 0.45], ['martyr', 'n', 0.6], ['sanctuary', 'n', 0.5], ['preach', 'v', 0.35], ['repent', 'v', 0.3],
    ['anoint', 'v', 0.35], ['consecrate', 'v', 0.4], ['meditate', 'v', 0.4], ['atone', 'v', 0.3], ['ordain', 'v', 0.4], ['prophesy', 'v', 0.35],
    ['sacred', 'adj', 0.3], ['divine', 'adj', 0.4], ['pious', 'adj', 0.35], ['profane', 'adj', 0.4], ['eternal', 'adj', 0.35],
];

/**
 * A faith's words in a language that took it up in `year`, from the sacred
 * language's state at its frozen year. `rngFor(gloss)` gives each word its
 * own draw; words the language does not have a slot for are skipped.
 */
export function faithLoans(faith, sacredState, state, year, rngFor, share = 1) {
    const S = SACRED[faith];
    if (!S || !sacredState) return [];
    const out = [];
    for (const [gloss, pos, p] of FAITH_WORDS) {
        if (!rngFor(gloss).bool(p * share)) continue;
        const w = sacredState.entries.find((e) => e.gloss === gloss && e.pos === pos && !e.retired && !e.paradigm);
        if (!w) continue;
        const form = adapt(w.form, state);
        if (!form?.length) continue;
        out.push({
            id: `faith:${faith}:${gloss}|${pos}`, form, ipa: wordToIpa(form), gloss, pos, domain: 'religion', core: false,
            rank: w.rank, zipf: 0, class: classOf(form, pos), syllables: syllabify(form, state.phonotactics).length, irregular: false, derivedFrom: null,
            loan: { from: S.lang, borrowingId: `faith:${faith}`, kind: 'loan', learned: true, strength: share, year, label: share < 1 ? `the ${faith} scriptures, through its traders` : `the ${faith} scriptures`, donorForm: w.ipa, adapted: wordToIpa(form) !== w.ipa, displaces: true },
            faith: { name: faith, year, sacred: S.lang },
            enteredAt: year, wider: true,
        });
    }
    return out;
}
