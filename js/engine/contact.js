/**
 * Language contact: loanwords, and why they can be dated.
 *
 * The chart already draws borrowing arrows between languages, each with a year
 * and a kind. This turns them into events with consequences.
 *
 * ## The diagnostic that makes this worth building
 *
 * A borrowed word enters the recipient language at a moment in time, and from
 * then on it is an ordinary word: it undergoes every sound change that happens
 * AFTER it arrived, and none of the ones that happened before. So the shape of a
 * loan tells you when it was borrowed.
 *
 * English borrowed the same French word twice. *Chief* came in early enough to
 * undergo the change that turned /tʃ/ into… no, the other way round: it arrived
 * while French still had /tʃ/, and kept it. *Chef* arrived centuries later,
 * after French had shifted /tʃ/ to /ʃ/, and so has /ʃ/. Same source word, two
 * dates, and you can read the date off the consonant. Likewise *catch* vs
 * *chase*, *warranty* vs *guarantee*, *cattle* vs *chattel*.
 *
 * That is what `enteredAt` does here. A loan carries the year it arrived, and
 * the rule engine skips every rule dated before it. The result is a lexicon
 * with visible strata — and the panel can say "this word entered before the
 * palatalisation of c.900; that one after".
 *
 * ## The four kinds are not interchangeable
 *
 * The chart's four borrowing kinds describe genuinely different social
 * situations, and they leave different fingerprints:
 *
 *   SUBSTRATE   the language people shifted AWAY from. Contributes few words,
 *               and those it does are local and unglamorous: place names,
 *               plants, animals, landscape. Its real legacy is phonological.
 *               (Brythonic in English; pre-Roman Iberian in Spanish.)
 *   SUPERSTRATE the language of an incoming elite that was then absorbed.
 *               Contributes prestige vocabulary: law, war, government,
 *               religion, fine food. (Norman French in English — beef, pork,
 *               court, judge, army, parliament.)
 *   ADSTRATE    neighbours of roughly equal standing trading over a long
 *               period. Borrows freely across domains, nouns first.
 *               (Dutch and English; Japanese and Korean.)
 *   AREAL       a sprachbund. Contributes STRUCTURE rather than words —
 *               shared features across unrelated languages in one region.
 *               (The Balkan sprachbund's postposed articles; Mainland SE Asia.)
 *
 * ## The borrowability hierarchy
 *
 * Nouns borrow most freely, then verbs and adjectives, then function words,
 * then bound morphology, which almost never borrows at all. This ordering is
 * one of the most robust findings in contact linguistics (Thomason & Kaufman's
 * borrowing scale), and it is why English has thousands of French nouns and
 * essentially no French inflection.
 */

import { isIrregularClass } from './morphology/paradigm.js';
import { classOf } from './lexicon/roots.js';
import { CORE_LOAN_CEILING } from './lexicon/replacement.js';
import { wordToIpa, isVowel } from './features.js';
import { derive } from './rng.js';
import { arrivalOf } from './contact-time.js';
import { repairHiatus, repairClusters, syllabify, isLegalOnset, isLegalCoda } from './phonology/phonotactics.js';

/** The relative ease with which each word class is borrowed. */
export const BORROWABILITY = { n: 1.0, adj: 0.45, v: 0.4, adv: 0.2, num: 0.1, adp: 0.06, pron: 0.02, conj: 0.02, dem: 0.01, interrog: 0.01, part: 0.02, neg: 0.005, quant: 0.05 };

/**
 * What each kind of contact actually transfers.
 *
 * `rate` is words per contact event as a fraction of the recipient's lexicon —
 * deliberately small. Even the Norman conquest, the most lopsided contact
 * situation in the history of English, left the core vocabulary intact.
 */
/** Basic meanings a contact of strength 1 takes, relative to a superstrate (makeLoans). */
const CORE_TAKE = { superstrate: 1, loan: 1.2, substrate: 0.5, areal: 0.2 };
/**
 * Words come from many sources (DJ, 18 Dec 2026: "most of words in English
 * come from all different languages ... the words all appear in one big go
 * instead of slow additions"). Earth's measure is the World Loanword Database
 * (Haspelmath & Tadmor 2009, 41 languages): loans are 31.2% of nouns, 15.2%
 * of adjectives and adverbs, 14.0% of verbs, and 5% of the 200 least
 * borrowable meanings. Measured over the 177 living languages (19 Dec 2026)
 * the engine gave a median of 7.5% of nouns, 2.2% of verbs: a third of
 * Earth's. Each contact now brings this many times the words it did, which
 * gives nouns 21%, verbs 10%, adjectives 12% (mean) and a median language of
 * 5,460 words (was 4,861): two-thirds of Earth's mean. 5.5 ran the measuring
 * script out of memory, so this is held where every build still fits.
 */
export const LEXICAL_SCALE = 3.5;

/** How readily a word made with one of the donor's endings is taken, against a plain word. */
const MADE = 0.15;

export const CONTACT_KINDS = {
    substrate: {
        label: 'substrate',
        rate: 0.02,
        domains: ['nature', 'plant', 'animal', 'weather', 'space', 'agriculture'],
        note: 'The language people shifted away from. Few words, and local ones — landscape, flora, fauna. Its real legacy is phonological, not lexical.',
        analogue: 'Brythonic in English (few words, but the river names survive: Avon, Thames, Ouse)',
    },
    superstrate: {
        label: 'superstrate',
        rate: 0.06,
        domains: ['society', 'war', 'religion', 'trade', 'food', 'craft', 'cognition'],
        note: 'An incoming elite, later absorbed. Prestige vocabulary: law, war, government, fine food.',
        analogue: 'Norman French in English — beef, pork, court, judge, army, parliament, while cow, pig and swine stayed English',
    },
    loan: {
        label: 'adstrate / loanwords',
        rate: 0.04,
        domains: null, // borrows across the board
        note: 'Neighbours of roughly equal standing. Borrows freely, nouns first.',
        analogue: 'Dutch and English across the North Sea; Japanese and Korean',
    },
    areal: {
        label: 'areal / sprachbund',
        rate: 0.01,
        domains: ['nature', 'society', 'trade'],
        structural: true,
        note: 'Convergence across a region regardless of ancestry. Transfers STRUCTURE more than words.',
        analogue: 'The Balkan sprachbund: Albanian, Romanian, Bulgarian and Greek share a postposed article and a lost infinitive without sharing an ancestor',
    },
};

// ---------------------------------------------------------------------------
// Adapting a foreign word
// ---------------------------------------------------------------------------

/**
 * Distance between two phonemes in feature space.
 *
 * Used to find the nearest native segment to a foreign one. This is exactly
 * what speakers do when they borrow a word containing a sound their language
 * lacks: English /θ/ becomes /t/, /s/ or /f/ in the borrowing language
 * depending on which is nearest in ITS inventory, which is why "thing" is
 * borrowed differently into French, German and Japanese.
 */
const PLACE_ORDER = ['bilabial', 'labiodental', 'dental', 'alveolar', 'postalveolar', 'retroflex', 'alveolopalatal', 'palatal', 'velar', 'labiovelar', 'uvular', 'pharyngeal', 'glottal'];
const MANNER_ORDER = ['stop', 'affricate', 'fricative', 'nasal', 'trill', 'tap', 'approximant'];

function distance(a, b) {
    if (a.type !== b.type) return 100;
    if (a.type === 'V') {
        return Math.abs(a.f.height - b.f.height) * 1.4
            + Math.abs(a.f.back - b.f.back) * 1.2
            + (a.f.round === b.f.round ? 0 : 1)
            + (a.f.long === b.f.long ? 0 : 0.6)
            + (a.f.nasal === b.f.nasal ? 0 : 0.8)
            + ((a.f.tone || 0) === (b.f.tone || 0) ? 0 : 0.3);
    }
    const dp = Math.abs(PLACE_ORDER.indexOf(a.f.place) - PLACE_ORDER.indexOf(b.f.place));
    const dm = Math.abs(MANNER_ORDER.indexOf(a.f.manner) - MANNER_ORDER.indexOf(b.f.manner));
    // An obstruent and a sonorant are not near neighbours however close their
    // place: speakers borrowing /x/ reach for /k/ or /h/, never for /ŋ/.
    const sonorant = (x) => ['nasal', 'trill', 'tap', 'approximant'].includes(x.f.manner);
    const classGap = sonorant(a) === sonorant(b) ? 0 : 3;
    return dp * 0.8 + dm * 1.3 + classGap
        + (a.f.voice === b.f.voice ? 0 : 1.1)
        + (a.f.lateral === b.f.lateral ? 0 : 1.5)
        + (a.f.aspirated === b.f.aspirated ? 0 : 0.5)
        + (a.f.palatalised === b.f.palatalised ? 0 : 0.4)
        + (a.f.labialised === b.f.labialised ? 0 : 0.4);
}

/** The nearest segment the recipient language actually has. */
export function nearest(ph, inventory) {
    const pool = ph.type === 'V' ? inventory.vowels : inventory.consonants;
    if (!pool.length) return ph;
    let best = pool[0], bestD = Infinity;
    for (const cand of pool) {
        const d = distance(ph, cand);
        if (d < bestD) { bestD = d; best = cand; }
    }
    return best;
}

/**
 * Adapt a foreign word to the recipient's phonology.
 *
 * Two steps, in the order speakers do them: substitute each foreign segment
 * with the nearest native one, then repair whatever syllable structure that
 * leaves. Japanese borrowing "strike" gives /sɯtoraiki/ — every consonant is
 * substituted AND vowels are inserted to break clusters Japanese does not
 * permit. Both steps are needed; either alone gives the wrong answer.
 */
export function adapt(form, recipientState, keep = null) {
    const substituted = form.map((ph) => (keep?.has(ph.ipa) ? ph : nearest(ph, recipientState.inventory)));
    /**
     * To the syllables the borrower's words actually have (`shape`, from the
     * year of contact: project.js soundsAt), where those are simpler than its
     * canon: a language whose words have lost their clusters takes
     * Christmas as Hawaiian kalikimaka does, not with its st intact.
     */
    const pt = recipientState.shape ? {
        ...recipientState.phonotactics,
        onset: { ...recipientState.phonotactics.onset, max: Math.min(recipientState.phonotactics.onset?.max ?? 9, Math.max(1, recipientState.shape.onset)),
            repair: recipientState.phonotactics.onset?.repair && recipientState.phonotactics.onset.repair !== 'none' ? recipientState.phonotactics.onset.repair : 'epenthesis' },
        coda: { ...recipientState.phonotactics.coda, max: Math.min(recipientState.phonotactics.coda?.max ?? 9, recipientState.shape.coda) },
    } : recipientState.phonotactics;
    let out = repairHiatus(substituted, pt);
    out = repairClusters(out, pt);
    return openCodas(out, { ...recipientState, phonotactics: pt });
}

/**
 * A closing consonant the borrower does not allow gets a vowel after it:
 * Japanese says sutoraiki for "strike" and Hawaiian kalikimaka for
 * "Christmas", keeping every consonant and opening every syllable. The
 * onset repair alone let loans carry codas into open-syllable languages, and
 * a few heavy contacts were enough to close a language's syllables for good.
 * The vowel is the borrower's own high front one, else its high back one,
 * else its first.
 */
function openCodas(form, recipientState) {
    const pt = recipientState.phonotactics;
    const max = pt?.coda?.max;
    if (!Number.isInteger(max)) return form;
    const sylls = syllabify(form, pt);
    if (!sylls.some((x) => x.coda.length > max || (x.coda.length > 1 && !isLegalCoda(x.coda, pt)))) return form;
    const vs = recipientState.inventory.vowels.filter((v) => !v.f.long && !v.f.nasal && !v.f.tone);
    const v = vs.find((x) => x.f.height === 1 && x.f.back === 1) || vs.find((x) => x.f.height === 1) || vs[0];
    if (!v) return form;
    const out = [];
    for (const x of sylls) {
        let keepN = x.coda.length;
        while (keepN > max || (keepN > 1 && !isLegalCoda(x.coda.slice(0, keepN), pt))) keepN -= 1;
        out.push(...(x.appendix || []), ...x.onset, ...x.nucleus, ...x.coda.slice(0, keepN));
        for (const c of x.coda.slice(keepN)) out.push(c, v);
    }
    return out;
}

/**
 * The foreign sounds a heavy contact leaves in the language.
 *
 * Light contact reshapes every loan to the borrower's own sounds. Long, heavy
 * contact lets some through, and they stay: English took /v/ and the /ʒ/ of
 * "measure" with its French words, Swahili /θ ð ɣ/ with its Arabic ones,
 * Persian /q/ and Hindi /z f/ the same way (DJ, 22 Oct 2026: "heavy contact
 * only"). A consonant gets through when the contact's loans carry it often
 * (in one loan in twenty or more) and it fills a gap in a series the
 * borrower has (Japanese, with no l at all, never took one from English);
 * the commonest first, each by a draw
 * that rises with the strength (none below 1.5, one in eight at 2, one in two
 * at 3.5 and over), a rare kind of sound (pharyngeal, uvular, ejective,
 * implosive, labial-velar, "th") a third as often (Swahili took Arabic's th
 * but made its pharyngeals h), and one at most from any one contact, two from
 * the heaviest (English took two from French in three centuries). Rule and
 * neighbours lend sounds this way; a shift leaves its mark otherwise.
 */
const marked = (ph) => ['pharyngeal', 'uvular', 'labiovelar'].includes(ph.f.place)
    || ph.f.glottalised || (ph.f.place === 'dental' && ph.f.manner === 'fricative');
function foreignSounds(words, recipientState, kind, strength, rng) {
    const kept = new Set();
    if (kind === 'substrate' || strength < 1.5) return kept;
    const have = new Set(recipientState.inventory.consonants.map((c) => c.ipa));
    const n = new Map();
    const seg = new Map();
    for (const w of words) {
        for (const ph of new Set(w.form)) {
            if (ph.type !== 'C' || have.has(ph.ipa)) continue;
            n.set(ph.ipa, (n.get(ph.ipa) || 0) + 1);
            seg.set(ph.ipa, ph);
        }
    }
    const p = Math.min(0.5, Math.max(0, 0.25 * (strength - 1.5)));
    const most = strength >= 3 ? 2 : 1;
    const cons = recipientState.inventory.consonants;
    const often = Math.max(3, words.length / 20);
    for (const ipa of [...n.keys()].sort((a, b) => n.get(b) - n.get(a) || a.localeCompare(b))) {
        if (kept.size >= most || n.get(ipa) < often) break;
        const ph = seg.get(ipa);
        // a gap in a series the language has: the same kind of sound at another place
        // (θ beside s and f), or the other voicing at this place (ʒ beside ʃ, v beside f)
        const fits = cons.some((c) => c.f.manner === ph.f.manner && c.f.lateral === ph.f.lateral && c.f.voice === ph.f.voice)
            || cons.some((c) => c.f.place === ph.f.place && c.f.manner === ph.f.manner && c.f.lateral === ph.f.lateral);
        if (fits && rng.bool(p * (marked(ph) ? 0.3 : 1))) kept.add(ipa);
    }
    return kept;
}

// ---------------------------------------------------------------------------
// Selecting what gets borrowed
// ---------------------------------------------------------------------------

/**
 * Choose which of the donor's words are borrowed.
 *
 * Weighted by the borrowability hierarchy and by the semantic domains the
 * contact type actually transfers. Frequency matters in the opposite direction
 * to what you might expect: the recipient's OWN high-frequency core vocabulary
 * is what resists replacement, so loans cluster in the mid and low frequency
 * range. Nobody borrows a word for "two" or "eye".
 */
/**
 * How readily each field of meaning is borrowed on Earth: the share of loans
 * in it across the 41 languages of the World Loanword Database (Haspelmath and
 * Tadmor 2009, rounded): religion and belief most, then clothing, the house,
 * law and society, farming and food; the body, the senses, space and number
 * least. The wider vocabulary's loans are drawn by it (makeLoans), so that a
 * language borrows across its fields as Earth's do.
 */
const WOLD = { religion: 41, craft: 37, dwelling: 37, society: 31, agriculture: 30, plant: 30, food: 30, war: 28, trade: 27, animal: 25, cognition: 24, tool: 24,
    action: 22, time: 23, speech: 22, nature: 20, weather: 20, quality: 20, colour: 20, kinship: 15, body: 14, perception: 11, space: 14, quantity: 13, motion: 15, person: 15, grammar: 5 };

export function selectLoans(donorState, kind, rng, count, strength = 1, coreWant = 0, opts = {}) {
    const spec = CONTACT_KINDS[kind] || CONTACT_KINDS.loan;
    // by Earth's borrowability (WOLD): every field open, the contact's own fields half as likely again
    const byField = opts.wold ? (e) => (WOLD[e.domain] ?? 20) / 25 * (spec.domains?.includes(e.domain) ? 1.5 : 1) : () => 1;
    const pool = donorState.entries.filter((e) => {
        /**
         * A language does not borrow its neighbour's obsolete vocabulary. It
         * borrows what the neighbour SAYS. 114 of 1470 loanwords were being
         * lifted out of the donor's retired stock and arriving with the literal
         * display string "(archaic)" welded onto the gloss.
         *
         * The underlying smell is that `retired` is encoded twice — as a flag
         * and as a suffix on the gloss — and only the flag should ever be
         * load-bearing.
         */
        if (e.retired || e.restricted) return false;
        // a word, not one of its inflected forms or a classifier ("eat.PRS.3SG" is no loanword)
        if (e.paradigm || e.classifier || /^(para|clf):/.test(e.id)) return false;
        if (e.core && e.rank < 120) return false;         // core vocabulary is not borrowed
        if (spec.domains && !opts.wold && !spec.domains.includes(e.domain)) return false;
        return (BORROWABILITY[e.pos] ?? 0.05) > 0.02;
    });
    if (!pool.length) return [];

    const chosen = [];
    const seen = new Set();
    // what a borrower takes is words, not a language's ways of making them: English took French noble and
    // nobility, never a "little nobility" or "the act of closing"
    const weight = (x) => (BORROWABILITY[x.pos] ?? 0.05) * byField(x) * (x.derivedFrom ? MADE : 1);
    if (opts.stable) {
        /**
         * Each meaning by a draw of its own (`stable`, the wider pass of
         * makeLoans): borrowed where its own number falls under its share of
         * the `count`, so as many come as a weighted draw would bring, and a
         * meaning added to the dictionary later (a new wave of wider.js)
         * moves no loan the language already had. One draw over the whole
         * pool chose anew among all of them each time (DJ, 31 Oct 2026, the
         * third wave).
         */
        const total = pool.reduce((s, x) => s + weight(x), 0);
        for (const e of pool) {
            if (seen.has(e.id)) continue;
            if (derive(opts.stable, e.gloss, e.pos).float(0, 1) >= Math.min(0.95, (count * weight(e)) / total)) continue;
            seen.add(e.id);
            chosen.push(e);
        }
    } else for (let i = 0; i < count * 8 && chosen.length < count; i++) {
        const e = rng.pickWeighted(pool, weight);
        if (!e || seen.has(e.id)) continue;
        seen.add(e.id);
        chosen.push(e);
    }
    /**
     * And the donor's words for some of its basic meanings. A draw over the
     * whole lexicon seldom lands on one (none to nine of a language's 100-500
     * loans), yet basic words are borrowed, and the heavier the contact the
     * deeper it reaches (Thomason and Kaufman's borrowing scale): ordinary
     * contact lends the less stable basic words in its own domains; long,
     * heavy rule lends basic words of any kind, and further up the list,
     * as Norse gave English sky, skin, egg, leg, give and they, and Chinese
     * gave Japanese, Korean and Vietnamese their numerals. How many is
     * makeLoans' `coreWant`; such a loan may win at once (`displaces`) or sit
     * beside the native word until one of them wins (lexicon/replacement.js
     * LOAN_PULL).
     */
    const floor = Math.max(40, 120 - 30 * Math.max(0, strength - 1));
    const anyDomain = strength >= 1.5;
    const band = donorState.entries.filter((e) => e.core && !e.retired && !e.restricted && !seen.has(e.id) && !e.paradigm && !e.classifier
        && e.rank >= floor && (anyDomain || !spec.domains || spec.domains.includes(e.domain))
        && (BORROWABILITY[e.pos] ?? 0.05) > (strength >= 3 ? 0.005 : 0.02));
    const want = Math.min(band.length, coreWant);
    for (let i = 0; i < want * 4 && want && band.length; i++) {
        const e = rng.pickWeighted(band, (x) => (BORROWABILITY[x.pos] ?? 0.05) * Math.min(4, x.rank / 100));
        if (!e || seen.has(e.id)) continue;
        seen.add(e.id);
        chosen.push(e);
        if (chosen.length >= count + want) break;
    }
    return chosen;
}

/** A state without its relic and learned-grammar words, each word a relic displaced given back (makeLoans). */
function asNeighboursKnow(st) {
    if (!st?.entries?.some((e) => e.beforeRelic || e.loan?.relic || e.faith?.grammar)) return st;
    const entries = [];
    for (const e of st.entries) {
        if (e.loan?.relic || e.faith?.grammar) continue;
        if (!e.beforeRelic) { entries.push(e); continue; }
        const { beforeRelic, retiredGloss, replacedBy, ...rest } = e;
        entries.push({ ...rest, retired: false, gloss: beforeRelic.gloss, rank: beforeRelic.rank });
    }
    return { ...st, entries };
}

/**
 * Build the loanwords a contact event delivers.
 *
 * @param donorState      the donor language AT the year of contact
 * @param recipientState  the recipient, at the same moment
 * @param borrowing       { id, fromId, toId, year, label, kind }
 */
export function makeLoans(donorState, recipientState, borrowing, rng) {
    /**
     * Both languages as a neighbour knows them: without the dead dialects' words and the holy languages'
     * learned ones, and with each word a relic displaced as it was (lexicon/relics.js relicWins). They are
     * no evidence, and no neighbour's loans move for them: every pass below sees what it saw without them.
     */
    donorState = asNeighboursKnow(donorState);
    recipientState = asNeighboursKnow(recipientState);
    /**
     * The wider vocabulary (lexicon/wider.js) is lent apart: the older words
     * are chosen exactly as before, from the older words only, and the wider
     * ones in a second pass on a stream of their own, as many again for their
     * share of the dictionary. So adding the wider words moves no older loan.
     */
    const hasWider = (st) => (st?.entries || []).some((e) => e.wider);
    // every loan by Earth's borrowability of its field (WOLD, selectLoans): the scripts are locked, so the older words may move (DJ, 30 Oct 2026)
    if (!hasWider(donorState) && !hasWider(recipientState)) return loansFrom(donorState, recipientState, borrowing, rng, { wold: true });
    const part = (st, w) => ({ ...st, entries: st.entries.filter((e) => !!e.wider === w) });
    const older = loansFrom(part(donorState, false), part(recipientState, false), borrowing, rng, { wold: true });
    const wd = part(donorState, true), wr = part(recipientState, true);
    if (!wd.entries.length || !wr.entries.length) return older;
    // and none for a meaning the borrower has among its older words: the wider pass fills the wider meanings only
    const held = new Set(recipientState.entries.filter((e) => !e.wider && !e.retired).map((e) => `${e.gloss}|${e.pos}`));
    // (each wider meaning by a draw of its own: a later wave of meanings moves none of these either; selectLoans `stable`)
    const wider = loansFrom(wd, wr, borrowing, derive(String(borrowing.id), 'wider-loans'), { wold: true, stable: `${borrowing.id}:wider-loan` }).filter((l) => !held.has(`${l.gloss}|${l.pos}`));
    // a tamed animal or crop the donor has and the borrower lacks travels with the contact (lexicon/species.js):
    // the commonest loans of all are for new things, as Nahuatl tomatl and Taino maiz went round the world
    const lacks = new Set(recipientState.entries.filter((e) => !e.retired && !e.paradigm).map((e) => e.gloss));
    for (const l of wider) lacks.add(l.gloss);
    const strength = borrowing.strength != null ? Math.max(0, Math.min(5, borrowing.strength)) : 1;
    const species = [];
    for (const d of donorState.entries) {
        if (!d.species || d.retired || d.paradigm || lacks.has(d.gloss)) continue;
        if (!derive(String(borrowing.id), 'species', d.gloss).bool(Math.min(0.9, 0.5 * strength) * (borrowing.share ?? 1))) continue;
        const arrives = arrivalOf(borrowing, d.gloss, d.pos);
        const form = adapt(d.form, soundsThen(recipientState, arrives));
        if (!form?.length) continue;
        lacks.add(d.gloss);
        species.push({
            id: `loan:${borrowing.id}:${d.id}`, form, ipa: wordToIpa(form), gloss: d.gloss, pos: d.pos, domain: d.domain, core: false,
            rank: d.rank, zipf: 0, class: classOf(form, d.pos), syllables: syllabify(form, recipientState.phonotactics).length, irregular: false, derivedFrom: null,
            loan: { from: borrowing.fromId, borrowingId: borrowing.id, kind: borrowing.kind || 'loan', strength, year: arrives, label: borrowing.label, donorForm: d.ipa, adapted: wordToIpa(form) !== d.ipa },
            enteredAt: arrives, species: { ...d.species, how: 'contact' }, wider: true,
        });
    }
    return [...older, ...wider.map((l) => ({ ...l, wider: true })), ...species];
}

/**
 * The borrower as it sounded when a word arrived (`later`: its sounds every
 * so often along the contact, where they changed; project.js contactEvent).
 */
function soundsThen(recipientState, year) {
    let then = recipientState;
    for (const x of recipientState.later || []) if (x.year <= year) then = x;
    return then === recipientState ? recipientState : { ...recipientState, inventory: then.inventory };
}

function loansFrom(donorState, recipientState, borrowing, rng, opts = {}) {
    const kind = borrowing.kind || 'loan';
    const spec = CONTACT_KINDS[kind] || CONTACT_KINDS.loan;
    /**
     * `strength` scales how much this contact delivered. 1 is the typical
     * amount for its kind; the Norman conquest of English was perhaps a 3, a
     * few trade words across a border a 0.2. Real contact situations differ by
     * more than an order of magnitude, so one arrow is not like another.
     */
    const strength = borrowing.strength != null ? Math.max(0, Math.min(5, borrowing.strength)) : 1;
    // and its share of the words where the language lives through a part of the contact (contact-time.js acrossStages)
    const part = borrowing.share ?? 1;
    const count = Math.max(1, Math.round(recipientState.entries.length * spec.rate * LEXICAL_SCALE * strength * part));
    /**
     * Basic words, to Earth's measure (DJ, 22 Oct 2026: "Earth's range"): a
     * typical contact takes about 1% of the borrower's basic meanings, the
     * Norman conquest's strength (3) about 5%, the longest, heaviest rule 8%:
     * twice as many loans for basic meanings come, and half win at once
     * (`displaces`: Old
     * English ey gave way to Norse egg, niman to taka, while the Danes were
     * still there). It gets harder the more of them are loans already, to
     * none past a fifth (lexicon/replacement.js CORE_LOAN_CEILING).
     * project.js evolve() retires the native word.
     */
    const core = recipientState.entries.filter((e) => e.core && !e.retired && !e.paradigm && !e.sameWordAs);
    const native = new Set(core.map((e) => `${e.gloss}|${e.pos}`));
    const loaned = core.length ? core.filter((e) => e.loan).length / core.length : 0;
    const room = Math.max(0, 1 - loaned / CORE_LOAN_CEILING);
    const take = (CORE_TAKE[kind] ?? 0) * 0.01 * Math.pow(strength, 1.5) * core.length * part;
    const words = selectLoans(donorState, kind, rng, count, strength, Math.round(take / 0.5), opts);
    const kept = foreignSounds(words, recipientState, kind, strength, rng);
    // which of the loans for a basic meaning win at once: `take` of them at most, fewer as the room runs out
    const eligible = rng.shuffle(words.filter((w) => w.core && native.has(`${w.retiredGloss ?? w.restrictedFrom ?? w.gloss}|${w.pos}`)).map((w) => w.id));
    const wins = new Set(eligible.slice(0, Math.round(take * room)));

    return words.map((w) => {
        const gloss = w.retiredGloss ?? w.restrictedFrom ?? w.gloss;
        // the year this word came, along the contact (contact-time.js)
        const arrives = arrivalOf(borrowing, gloss, w.pos);
        const form = adapt(w.form, soundsThen(recipientState, arrives), kept);
        const displaces = wins.has(w.id);
        return {
            id: `loan:${borrowing.id}:${w.id}`,
            form,
            ipa: wordToIpa(form),
            // The donor's MEANING, never its display annotation.
            gloss,
            pos: w.pos,
            domain: w.domain,
            core: false,
            // Loans sit in the mid-frequency band: common enough to survive,
            // never as common as inherited core vocabulary.
            rank: Math.max(150, w.rank),
            zipf: 0,
            // the donor's own paradigm for a common word is not the loan's (morphology/irregular.js)
            class: w.class && isIrregularClass(w.class) ? (w.baseClass ?? classOf(form, w.pos)) : w.class,
            syllables: syllabify(form, recipientState.phonotactics).length,
            irregular: false,
            derivedFrom: null,
            // The bit that makes a loan datable.
            loan: {
                from: borrowing.fromId,
                borrowingId: borrowing.id,
                kind,
                strength,
                year: arrives,
                label: borrowing.label || spec.label,
                donorForm: w.ipa,
                adapted: wordToIpa(form) !== w.ipa,
                displaces: displaces || undefined,
                // foreign sounds this contact left in the language (foreignSounds)
                sounds: kept.size && form.some((ph) => kept.has(ph.ipa)) ? [...new Set(form.filter((ph) => kept.has(ph.ipa)).map((ph) => ph.ipa))] : undefined,
            },
            enteredAt: arrives,
        };
    });
}

/**
 * Which structural features an areal contact transfers.
 *
 * A sprachbund spreads STRUCTURE, not vocabulary — and it does so between
 * languages that are not related, which makes it the only mechanism in the
 * engine that can produce shared features across family boundaries. Reported
 * rather than applied for now: the structural side needs the morphology and
 * syntax layers to land first.
 */
export function arealFeatures(donorState, recipientState) {
    const out = [];
    const donorTone = donorState.inventory.vowels.some((v) => v.f.tone);
    const recTone = recipientState.inventory.vowels.some((v) => v.f.tone);
    if (donorTone && !recTone) {
        out.push({ feature: 'tone', note: 'the donor is tonal and the recipient is not — tone spreads areally, which is how Mainland SE Asia became a tone area across four unrelated families' });
    }
    const donorCoda = donorState.phonotactics.coda?.allowed?.length ?? 0;
    const recCoda = recipientState.phonotactics.coda?.allowed?.length ?? 0;
    if (Math.abs(donorCoda - recCoda) >= 3) {
        out.push({ feature: 'syllable canon', note: `donor licenses ${donorCoda} coda types, recipient ${recCoda} — syllable structure converges in long contact` });
    }
    return out;
}

/**
 * Group a language's loans into datable STRATA.
 *
 * This is the display the whole mechanism exists for: the same donor,
 * contributing at different dates, leaves layers that can be told apart by
 * which sound changes they did and did not undergo.
 */
export function strata(entries, changeSetsByYear = []) {
    const byEvent = new Map();
    for (const e of entries) {
        if (!e.loan) continue;
        const key = e.loan.borrowingId;
        if (!byEvent.has(key)) {
            byEvent.set(key, { ...e.loan, words: [], rulesEscaped: [] });
        }
        const s = byEvent.get(key);
        s.words.push(e);
        // a contact's words come over generations: the layer is dated by its first
        if (e.loan.year != null && (s.year == null || e.loan.year < s.year)) s.year = e.loan.year;
    }
    for (const s of byEvent.values()) {
        // Every change dated before the loan arrived is one it escaped — and
        // escaping it is exactly what marks the word as late.
        s.rulesEscaped = changeSetsByYear.filter((r) => r.year != null && s.year != null && r.year < s.year);
    }
    return [...byEvent.values()].sort((a, b) => (a.year ?? 0) - (b.year ?? 0));
}
