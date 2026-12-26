/**
 * Therapeutic change — what a language does when sound change breaks it.
 *
 * Sound change is blind. It applies to whatever meets its environment, and it
 * does not care that the output of one merger is a word the language already
 * uses for something else. Left alone, that produces exactly what this corpus
 * produced: 57% of Standard Dahen's entries sharing a form with another word,
 * /rwo/ carrying 39 meanings, and — the failure that matters most — 87% of the
 * 284 languages with two closed-class meanings on one form, including 10% where
 * two PRONOUNS had fallen together. Saestnde used /t͡ɕi˩/ for "where", "he" and
 * "you (sg)" at once. No language does this. A pronoun system that cannot
 * distinguish second person from third is not a pronoun system.
 *
 * The reason no language does it is that homonymic clash is REPAIRED. This is
 * one of the oldest results in historical linguistics — Gilliéron's gat/cattus
 * study, where the Gascon reflexes of "cock" and "cat" fell together and the
 * dialects replaced the word for cock rather than tolerate it. The repair is
 * always lexical, never phonological: the sound change is not undone, a
 * different word is recruited for one of the meanings.
 *
 * Not every collision is repaired, and modelling that is the point. English
 * tolerates bank/bank, light/light, and hundreds more, because:
 *
 *   - they belong to different word classes, or different enough domains, so
 *     context disambiguates them for free;
 *   - or one of them is rare enough that the clash almost never arises.
 *
 * What is NOT tolerated is two frequent words of the same class competing for
 * the same slot, and above all a collision inside a closed class, where the
 * members are maximally frequent, maximally similar in distribution, and
 * genuinely cannot be told apart by context. So the intolerability score here is
 * built from exactly those factors, and only what scores above the threshold is
 * repaired.
 */

/**
 * Word classes whose members cannot be disambiguated by context, because they
 * occur in the same slots as each other and nowhere else. A collision here is
 * always repaired.
 */
const CLOSED_POS = new Set(['pron', 'num', 'dem', 'interrog', 'quant']);

/** Above this, a clash is intolerable and something gives way. */
const REPAIR_THRESHOLD = 6;

/**
 * Share of the lexicon that may be repaired on one edge.
 *
 * Repair is not instant. A clash is tolerated, complained about, and resolved
 * over generations, so an edge spanning a few centuries fixes some of its
 * collisions and passes the rest on. Fixing all of them at every stage would
 * make homophony impossible, which is its own kind of wrong.
 */
const REPAIR_BUDGET = 0.12;

/**
 * How badly does this pair of meanings need separating?
 *
 * Frequency enters through `rank`, which is Zipfian: rank 10 is a word said
 * constantly, rank 500 is one said occasionally. Two rank-500 words colliding is
 * a curiosity; two rank-10 words colliding is a problem the speech community
 * will actually solve.
 */
function intolerability(a, b) {
    const bothClosed = CLOSED_POS.has(a.pos) && CLOSED_POS.has(b.pos);

    /**
     * Different word classes usually disambiguate — English tolerates the noun
     * "bank" beside the verb "bank" without difficulty, because syntax tells
     * you which one you are looking at before the meaning is needed.
     *
     * That exemption does NOT extend to two closed classes. A pronoun and a
     * numeral occupy the same argument slots as each other, so "I saw kʰi" is
     * genuinely ambiguous between "you all" and "five" with no syntactic cue to
     * settle it. Exempting them on a part-of-speech difference is what left
     * /kʰi/ = "you (pl)" = "five" standing across the whole Qai subfamily after
     * the pronoun-on-pronoun clashes had been repaired.
     */
    if (a.pos !== b.pos && !bothClosed) return 0;
    let score = 0;

    if (CLOSED_POS.has(a.pos) || CLOSED_POS.has(b.pos)) score += 10;  // always repaired
    if (a.core && b.core) score += 3;
    if (a.domain && a.domain === b.domain) score += 2;

    // Frequency: both words common ⇒ the clash is met constantly.
    const worst = Math.max(a.rank ?? 999, b.rank ?? 999);
    if (worst < 100) score += 4;
    else if (worst < 250) score += 2;
    else if (worst < 500) score += 1;

    return score;
}

/**
 * Find a modifier to build a compound from.
 *
 * A repair has to produce a word the language could actually have coined, which
 * means it must be built out of material the language already has. Preference
 * order mirrors how compounds are actually formed: something from the same
 * semantic domain first (a "bird" repaired with a "wing"), then any common
 * concrete word. The modifier must be frequent — you compound with words
 * everybody knows — and must not be the victim or its clash partner.
 */
function pickModifier(victim, partner, pool, rng) {
    const usable = (e) => e && !e.retired && e.id !== victim.id && e.id !== partner.id
        && e.form?.length && e.form.length <= 4 && (e.rank ?? 999) < 300;

    const sameDomain = pool.filter((e) => usable(e) && e.domain && e.domain === victim.domain);
    if (sameDomain.length) return rng.pick(sameDomain);

    const common = pool.filter((e) => usable(e) && (e.rank ?? 999) < 150);
    if (common.length) return rng.pick(common);

    const any = pool.filter(usable);
    return any.length ? rng.pick(any) : null;
}

/**
 * Plan the repairs for one edge.
 *
 * Returns events in the shape `applyReplacements` already understands, so the
 * repair reuses the compound-building, retirement and etymology machinery that
 * ordinary lexical replacement uses — a therapeutically coined word is an
 * ordinary word from the moment it exists, and erodes like one.
 */
export function planTherapy(entries, rng, { year, budget = REPAIR_BUDGET, thorough = false, wider = [], pileup = false } = {}) {
    const live = entries.filter((e) => !e.retired && e.form?.length);
    if (live.length < 2) return [];
    /**
     * Therapy repairs LEXEMES. An inflected form that collides with another
     * word is fixed, if at all, by analogy within its paradigm, not by
     * compounding one cell; and a paradigm cell is not a word a speaker would
     * reach for as the modifier of a new compound either.
     */
    const lexemes = live.filter((e) => !e.paradigm);

    const groups = new Map();
    /**
     * PILE-UPS (19 Dec 2026; DJ: "change as much as you want"), for the
     * language as spoken now: the wider vocabulary (lexicon/wider.js) is
     * weighed too, and a form carrying more than PILEUP words gives way
     * beyond its commonest PILEUP, whatever their classes. Before, Ocunese
     * said 26 words as /e/ and Oulaonese 39 as /ra/. Earth's languages with
     * crowded syllables (Mandarin) answered with compounds, as this does.
     */
    const PILEUP = 3;
    const counted = pileup ? [...live, ...wider.filter((e) => !e.retired && e.form?.length)] : live;
    for (const e of counted) {
        const key = e.form.map((p) => p.ipa).join('');
        if (!groups.has(key)) groups.set(key, []);
        groups.get(key).push(e);
    }

    /**
     * Within one collision group the MOST FREQUENT word keeps the form and
     * every other member is a candidate to be rebuilt.
     *
     * Enumerating pairs was the obvious reading of "homonymic clash" and it
     * scales badly in exactly the case that matters. Sianan had 126 words
     * collapsed onto /je/; that is 7,875 pairs, and repairing pairwise can fix
     * at most half a group per edge because both members of a repaired pair are
     * consumed. A pile-up is not a set of independent pairs — it is one slot
     * with too many claimants, and the frequent claimant wins it.
     */
    const cap = Math.max(1, Math.round(live.length * budget));
    const candidates = [];

    /**
     * THOROUGH (4 Nov 2026), for the language as it is spoken now: each member
     * is weighed against EVERY commoner member it shares the form with, not the
     * commonest alone. When the commonest was of another class the rest were
     * never weighed against each other: the rerolled Anymnan's /ka/ was "I" and
     * also "hair", "foot", "heart" and "root", four common nouns tolerated
     * because each was set only beside a pronoun, which a noun does not clash
     * with. The commonest of a class keeps the form; the others of its class
     * give way.
     *
     * Only for the present, by DJ's leave to keep the rolls as they are: the
     * engine plans each stage's sound changes from the words the stage before
     * left, so repairing more in the past re-rolls nearly every word after it
     * (91 to 99% of most languages' words, measured). Repaired in the last
     * stage only, the languages keep every word but the clashing ones.
     */
    for (const [, members] of groups) {
        if (members.length < 2) continue;
        const ordered = [...members].sort((x, y) => (x.rank ?? 999) - (y.rank ?? 999));
        /**
         * A pile-up weighs more than its pairs (4 Nov 2026): the rerolled
         * Anymnan said "few", "cat", "horse", "cow", "husband", "snow" and seven
         * more as /i/, each pair tolerable alone. Mandarin's syllables carrying
         * dozens of meanings are why its words became compounds; every third
         * word on one form and beyond adds to every clash on it, up to four.
         */
        const crowd = Math.min(4, members.filter((e) => !e.paradigm).length - 2);
        for (let k = 1; k < ordered.length; k++) {
            const loser = ordered[k];
            if (loser.paradigm) continue;
            let worst = null, score = -1;
            for (const keeper of thorough ? ordered.slice(0, k) : ordered.slice(0, 1)) {
                // one word with two senses ("she" = "he", one "we" for both, a
                // polysemous word's second sense) is not a clash between two words
                if ((loser.sameWordAs ?? loser.id) === (keeper.sameWordAs ?? keeper.id)) continue;
                const s = intolerability(keeper, loser);
                // (the crowd presses only on a clash of one class: a noun beside a verb is told apart by its place)
                const pressed = s > 0 && thorough ? s + Math.max(0, crowd) : s;
                if (pressed > score) { score = pressed; worst = keeper; }
            }
            if (pileup && k >= PILEUP && (!worst || score < REPAIR_THRESHOLD)) {
                const keeper = ordered.find((x) => !x.paradigm && (x.sameWordAs ?? x.id) !== (loser.sameWordAs ?? loser.id));
                if (keeper) { candidates.push({ loser, keeper, score: REPAIR_THRESHOLD }); continue; }
            }
            if (worst && score >= REPAIR_THRESHOLD) candidates.push({ loser, keeper: worst, score });
        }
    }
    if (!candidates.length) return [];

    // Worst first, so a limited budget is spent where it matters.
    candidates.sort((x, y) => y.score - x.score || (x.loser.rank ?? 999) - (y.loser.rank ?? 999));

    const events = [];
    const spent = new Set();

    for (const { loser, keeper } of candidates) {
        if (events.length >= cap) break;
        if (spent.has(loser.id)) continue;

        const modifier = pickModifier(loser, keeper, lexemes, rng);
        if (!modifier) continue;

        spent.add(loser.id);
        events.push({
            from: loser.id,
            meaning: loser.retiredGloss || loser.gloss,
            strategy: 'compound',
            year,
            compound: { head: loser.id, modifier: modifier.id },
            therapeutic: { clashedWith: keeper.gloss, form: loser.ipa },
        });
    }
    return events;
}

/**
 * THE WIDER VOCABULARY'S CLASHES (19 Dec 2026).
 *
 * The wider words (lexicon/wider.js) yield to the older ones and never move
 * them, so `planTherapy` leaves them out, except for pile-ups in the present.
 * That kept them out of the repair, and they made most of the homophony left:
 * in three families' living languages, 62% of the words sharing a form were
 * wider words, mostly sharing it with another wider word, and two in five of
 * the basic words that shared a form shared it only with a wider word. The
 * living languages averaged 19-22% of all words and about 16% of basic words
 * sharing a form (scripts/lang-earth-report.js, two runs); Earth's common
 * words about 7% (Rodd, Gaskell & Marslen-Wilson 2002).
 *
 * Earth repairs such a clash on the rarer word, as Gascon rebuilt "cock"
 * rather than "cat" (Gilliéron & Roques 1912), and a rare word is the one a
 * clash costs: a hearer takes the form for the commoner word. So a wider word
 * gives way to any basic word it shares a form with, whatever its class (the
 * basic word is said so much more often that the rare one is heard as it),
 * and to an older or commoner word of its own part of speech (they compete
 * for one slot, as in `intolerability`). Two words of different parts of
 * speech, neither basic, are told apart by their place, as English bear and
 * bare are. Measured on three families (Kuhn, Arten, Dahen-Kino), words
 * sharing a form went from 19.5% to 11.5%, basic words from 16.0% to
 * 11.0%; the older words alone stayed where they were (16.6%, 16.3%).
 *
 * Only wider words are rebuilt, and as wider words, with a stream of their
 * own, so no older word changes on the edge. On later edges older words do:
 * replacement counts every word sharing a form (planReplacements
 * `ambiguityOf`) and takes compound partners from all of them.
 */
const WIDER_BUDGET = 0.12;
export function planWiderTherapy(entries, rng, { year, budget = WIDER_BUDGET } = {}) {
    const live = entries.filter((e) => !e.retired && e.form?.length && !e.paradigm);
    const wider = live.filter((e) => e.wider);
    if (!wider.length) return [];
    const groups = new Map();
    for (const e of live) {
        const key = e.form.map((p) => p.ipa).join('');
        if (!groups.has(key)) groups.set(key, []);
        groups.get(key).push(e);
    }
    const older = live.filter((e) => !e.wider);
    const candidates = [];
    for (const [, members] of groups) {
        if (members.length < 2 || !members.some((e) => e.wider)) continue;
        // the older words keep the form, then the commoner wider words
        const ordered = [...members].sort((x, y) => (x.wider ? 1 : 0) - (y.wider ? 1 : 0) || (x.rank ?? 999) - (y.rank ?? 999));
        for (let k = 1; k < ordered.length; k++) {
            const loser = ordered[k];
            // (a borrowed word is left as it came: rebuilt here it became a native compound, and the
            // living languages lost 0.4-0.9 points of their borrowed words, already below WOLD's)
            if (!loser.wider || loser.loan) continue;
            const keeper = ordered.slice(0, k).find((x) => (x.sameWordAs ?? x.id) !== (loser.sameWordAs ?? loser.id)
                && (x.pos === loser.pos || (x.core && !x.wider)));
            if (keeper) candidates.push({ loser, keeper, core: !!(keeper.core && !keeper.wider) });
        }
    }
    if (!candidates.length) return [];
    // a clash with a basic word first, then the commoner losers
    candidates.sort((x, y) => (y.core ? 1 : 0) - (x.core ? 1 : 0) || (x.loser.rank ?? 999) - (y.loser.rank ?? 999));
    const cap = Math.max(1, Math.round(wider.length * budget));
    const events = [];
    const spent = new Set();
    for (const { loser, keeper } of candidates) {
        if (events.length >= cap) break;
        if (spent.has(loser.id)) continue;
        const modifier = pickModifier(loser, keeper, older, rng);
        if (!modifier) continue;
        spent.add(loser.id);
        events.push({
            from: loser.id,
            meaning: loser.retiredGloss || loser.gloss,
            strategy: 'compound',
            year,
            compound: { head: loser.id, modifier: modifier.id },
            therapeutic: { clashedWith: keeper.gloss, form: loser.ipa },
        });
    }
    return events;
}

/**
 * A human-readable account of what was repaired, for the change log.
 */
export function formatTherapy(events) {
    return events
        .filter((e) => e.therapeutic)
        .map((e) => `/${e.therapeutic.form}/ "${e.meaning}" rebuilt — clashed with "${e.therapeutic.clashedWith}"`);
}

export { CLOSED_POS, REPAIR_THRESHOLD };
