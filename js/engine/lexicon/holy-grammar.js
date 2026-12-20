/**
 * Holy languages lend grammar (DJ, 19 Dec 2026: "Sure if you think that
 * works"), to the written register, rarely and in the attested ways.
 *
 * ## What a liturgical language lends besides words
 *
 * A faith's language is read and copied for centuries by the believers'
 * learned class, and their own written language comes to imitate it. What
 * it takes is, in order of how often it happens on Earth:
 *
 *   1. **Connectives.** Clause-linking words are the commonest grammatical
 *      loans of all, contrast before alternative before addition: "but" >
 *      "or" > "and" (Matras 2009, Contact Linguistics, p. 161; Matras 1998,
 *      "Utterance modifiers and universals of grammatical borrowing").
 *      Turkish took ama, fakat and lâkin "but", ve "and", çünkü "because" and
 *      ki "that" from Arabic and Persian; Persian and Urdu lekin "but";
 *      Swahili lakini "but" from Arabic; Russian ibo "for" from Church
 *      Slavonic. Each sits beside the native word, in the formal register.
 *   2. **Derivational patterns and plurals that come with the loanwords.**
 *      Persian and Urdu keep many Arabic nouns' Arabic plurals in writing
 *      (ketāb, pl. kotob), mostly in writing: in speech they are often taken
 *      as singulars or given the Persian -hā (Encyclopaedia Iranica, on the
 *      Arabic elements in Persian); English keeps Latin and Greek
 *      plurals for a few learned words (data, criteria, alumni). They belong
 *      to the loanword, never spread to native words, and are optional.
 *      The same goes for affixes: they arrive inside loanwords and only
 *      become productive once dozens of such loans share them (English -ity
 *      and -ment from French and Latin, some two centuries after the loans).
 *   3. **Formal word-order calques.** Ottoman Turkish wrote Persian-style
 *      possessive phrases with the ezafe (devlet-i aliyye, "the sublime
 *      state", head first, against Turkish's possessor first) and Persian-
 *      style ki-clauses after the noun (Kerslake 1998, "Ottoman Turkish", in
 *      The Turkic Languages; Yağmur 2025); English and the other European
 *      languages wrote absolute participle clauses after Latin's ablative
 *      absolute ("all things considered"), Old Russian its dative absolute
 *      after Church Slavonic and Greek, and Japanese kanbun reading imposed
 *      Classical Chinese's order on formal prose. All of it in writing: the
 *      spoken language's own order did not move.
 *
 * Core grammar (cases, tenses, agreement) is almost never borrowed this way
 * (Thomason and Kaufman 1988's borrowing scale puts it at intense contact
 * with widespread bilingualism, which a scripture's language does not give).
 *
 * ## Who
 *
 * Only a people that took up the faith itself (lexicon/faith.js), not one
 * that only traded with believers: grammatical borrowing needs a learned
 * class reading the holy language daily. And only once its own language is
 * written (project.js standardisedAt): a formal written register is what
 * imitates the holy books, so the grammar arrives in the year both hold.
 *
 * ## How often
 *
 * The connectives at the rates below (a guess from the Earth cases: of the
 * believer languages of Arabic, Persian, Latin, Church Slavonic, Pali and
 * Classical Chinese, about half took a "but" and fewer an "or" or "and");
 * a learned plural kept with `LEARNED_PLURAL` of the faith's nouns where both
 * languages mark the plural; each word-order calque where the holy
 * language's order differs, at `CALQUE`. Each is drawn on its own stream.
 * Constructions are recorded on the language (state.learnedGrammar) and
 * change no word and no everyday order.
 */

import { adapt } from '../contact.js';
import { wordToIpa } from '../features.js';
import { syllabify } from '../phonology/phonotactics.js';
import { classOf } from './roots.js';
import { inflect } from '../text/sentence.js';

/** Connectives a holy language lends to its believers' written language, and how readily (Matras's ranking). */
export const CONNECTIVES = [
    ['but', 0.3], ['because', 0.2], ['if', 0.15], ['or', 0.12], ['although', 0.12],
    ['and', 0.08], ['than', 0.05], ['until', 0.05], ['unless', 0.05],
];
/** Of the faith's nouns, the share kept with their holy plural in writing (where both languages mark the plural). */
export const LEARNED_PLURAL = 0.15;
/** A formal word-order calque, where the holy language's order differs from the believers'. */
export const CALQUE = 0.3;
/** An absolute participle clause, where the holy language has case. */
export const ABSOLUTE = 0.15;

/** The calques: which syntax parameter, and the Earth case it models. */
const CALQUES = {
    genitive: { what: (d) => (d === 'NGen' ? 'the possessed noun first, joined to its possessor' : 'the possessor before the noun'),
        attested: 'Ottoman Turkish wrote Persian ezafe phrases (devlet-i aliyye) against Turkish possessor-first order (Kerslake 1998; Yağmur 2025); Urdu formal names and titles (Mirza-e-Ghalib)' },
    relative: { what: (d) => (d === 'NRel' ? 'relative clauses after the noun, opened by a word' : 'relative clauses before the noun'),
        attested: 'Ottoman Turkish ki-clauses after the noun, after Persian (Kerslake 1998); English relative "which" clauses shaped on Latin qui' },
    complementiser: { what: (d) => (d === 'initial' ? 'a word for "that" opening a said or known clause' : 'a word for "that" closing the clause'),
        attested: 'Turkish ki "that", from Persian, opening its clause where Turkish clauses end in -dIğI' },
};

/**
 * The grammar a holy language lends one believer language in `year` (when it
 * has both the faith and a written standard). `sacred` is the holy language
 * as frozen; `recipient` the believer's state then (project.js soundsAt);
 * `faithWords` the loans lexicon/faith.js gave it, to which learned plurals
 * and affixes are attached. `rngFor(...keys)` gives each draw its own stream.
 * -> { loans, constructions, words } (words: faithWords, annotated)
 */
export function holyGrammar(faith, sacred, recipient, year, faithWords, rngFor) {
    const out = { loans: [], constructions: [], words: faithWords };
    if (!sacred?.entries?.length || !recipient?.entries?.length) return out;
    const live = recipient.entries.filter((e) => !e.retired && !e.paradigm);
    const forms = new Set(live.map((e) => e.ipa));
    // 1. connectives, formal, beside the native word
    for (const [gloss, p] of CONNECTIVES) {
        if (!rngFor('connective', gloss).bool(p)) continue;
        const w = sacred.entries.find((e) => e.gloss === gloss && e.pos === 'conj' && !e.retired && !e.paradigm);
        const mine = live.find((e) => e.gloss === gloss && e.pos === 'conj');
        if (!w?.form?.length || !mine) continue;
        const form = adapt(w.form, recipient);
        if (!form?.length) continue;
        const ipa = wordToIpa(form);
        // no second word with a form the language already uses (a clash its speakers would not take)
        if (forms.has(ipa)) continue;
        forms.add(ipa);
        out.loans.push({
            id: `faith:${faith}:grammar:${gloss}|conj`, form, ipa, gloss, pos: 'conj', domain: 'grammar', core: false, register: 'formal',
            rank: Math.max(150, w.rank ?? 150), zipf: 0, class: classOf(form, 'conj'), syllables: syllabify(form, recipient.phonotactics).length,
            // (with the wider vocabulary: a learned word moves no count the language plans by, lexicon/relics.js)
            irregular: false, derivedFrom: null, wider: true,
            loan: { from: sacred.langId ?? null, borrowingId: `faith:${faith}:grammar`, kind: 'loan', learned: true, strength: 1, year,
                label: `the ${faith} scriptures' written style`, donorForm: w.ipa, adapted: ipa !== w.ipa, grammar: 'connective' },
            faith: { name: faith, year, sacred: sacred.langId ?? null, grammar: true },
            enteredAt: year,
        });
        out.constructions.push({ kind: 'connective', gloss, form: ipa, year, faith, note: `a written "${gloss}" from the ${faith} scriptures, beside the language's own`,
            attested: 'Turkish ama, fakat, lâkin "but" and ve "and" from Arabic; Swahili lakini; Russian ibo "for" from Church Slavonic (Matras 2009: but > or > and)' });
    }
    // 2. plurals and affixes that came in with the faith's words
    const dc = sacred.paradigm?.categories, rc = recipient.paradigm?.categories;
    const plurals = (dc?.numbers || []).includes('PL') && (rc?.numbers || []).includes('PL');
    const affixes = new Map();
    out.words = faithWords.map((l) => {
        const w = sacred.entries.find((e) => e.gloss === l.gloss && e.pos === l.pos && !e.retired && !e.paradigm);
        if (!w) return l;
        let loan = l.loan;
        if (w.derivedFrom?.affix) {
            loan = { ...loan, donorAffix: w.derivedFrom.affix };
            if (!affixes.has(w.derivedFrom.affix)) affixes.set(w.derivedFrom.affix, []);
            affixes.get(w.derivedFrom.affix).push(l.gloss);
        }
        if (plurals && l.pos === 'n' && rngFor('plural', l.gloss).bool(LEARNED_PLURAL)) {
            const cells = Object.keys(sacred.paradigm?.classes?.[w.class]?.cells || {}).filter((c) => c.split('.').pop() === 'PL');
            const first = dc.cases?.[0];
            const cell = cells.find((c) => c === 'PL') || cells.find((c) => c.split('.')[0] === first) || cells[0];
            const pl = cell ? inflect(w, cell, sacred) : null;
            if (pl?.length && wordToIpa(pl) !== w.ipa) {
                const adapted = adapt(pl, recipient);
                if (adapted?.length) {
                    // metadata only: the plural of the written register, as the holy books have it (no form in the lexicon)
                    loan = { ...loan, learnedPlural: { ipa: wordToIpa(adapted), donorIpa: wordToIpa(pl), register: 'written' } };
                    out.constructions.push({ kind: 'plural', gloss: l.gloss, form: wordToIpa(adapted), year, faith,
                        note: `"${l.gloss}" keeps the ${faith} scriptures' plural in writing`, attested: 'Persian and Urdu Arabic plurals (ketāb, kotob), mostly in writing (Encyclopaedia Iranica); English data, criteria, alumni' });
                }
            }
        }
        return loan === l.loan ? l : { ...l, loan };
    });
    for (const [affix, glosses] of affixes) {
        if (glosses.length < 2) continue;
        out.constructions.push({ kind: 'affix', affix, words: glosses, year, faith, productive: false,
            note: `the ${faith} scriptures' "${affix}" in ${glosses.length} of their words; not yet used on the language's own`,
            attested: 'English -ity and -ment arrived inside French and Latin loans and grew productive only later (Dalton-Puffer 1996)' });
    }
    // 3. formal word order
    const ds = sacred.syntax || {}, rs = recipient.syntax || {};
    for (const k of Object.keys(CALQUES)) {
        const d = ds[k], r = rs[k];
        if (!d || !r || d === r || d === 'mixed' || !rngFor('calque', k).bool(CALQUE)) continue;
        out.constructions.push({ kind: 'order', parameter: k, everyday: r, formal: d, year, faith, register: 'written',
            note: `formal writing has ${CALQUES[k].what(d)}, after the ${faith} scriptures; speech keeps ${r}`, attested: CALQUES[k].attested });
    }
    if ((dc?.cases || []).length >= 3 && rngFor('absolute').bool(ABSOLUTE)) {
        out.constructions.push({ kind: 'absolute', year, faith, register: 'written',
            note: `an absolute participle clause ("the prayers said, they left") in formal writing, after the ${faith} scriptures' case-marked one`,
            attested: 'English absolute clauses after the Latin ablative absolute; the Old Russian dative absolute after Church Slavonic and Greek' });
    }
    return out;
}
