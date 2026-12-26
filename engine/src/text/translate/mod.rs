//! The translator: English analysed into clauses (`analyse`) and rendered in any language as it stands
//! (`render`). It was ported from JavaScript and keeps its ways: the analysis's objects (`v`), the regular
//! expressions (`re`) and the module state (words derived while reading English, caches by state), so results depend
//! on the order of calls as they did there. tables.json and ../english_data.rs are edited by hand.
//!
//! The translator (DJ, 17 Oct 2026: "would it be possible to add a
//! translator? I can add a sentence and get the translated results").
//!
//! Two halves, and nothing in either is written per language:
//!
//!   ANALYSE  an English sentence into what it means grammatically: clauses,
//!            each with a verb (tense, negation, question), a subject, an
//!            object and obliques, each noun phrase with its number, its
//!            determiner, adjectives, numeral and possessor. English is only
//!            the way in; what comes out is the same glossed structure the
//!            sample sentences use (text/sentence.js).
//!   RENDER   that structure in any language as it stands: its own words (a
//!            meaning it has replaced comes out in its new word), its own
//!            endings (the cells that travelled through its sound changes),
//!            its own word order, adjective and possessor order, prepositions
//!            or postpositions where it has no case for the job, its own way
//!            of saying "not" and of asking a yes-no question, its future,
//!            perfect and progressive where it has grown them, its incorporated
//!            verbs where it is polysynthetic, and the modern words it coined
//!            or borrowed.
//!
//! So a translation is a reading of the model, and stays right as the model
//! changes. A word the language has no meaning for comes through in English
//! in angle brackets and is listed, which is also a list of what the
//! lexicon lacks.
//!
//! Deliberately a small grammar of English: simple and compound sentences,
//! statements, yes-no and wh-questions, commands, negation, the tenses with
//! their auxiliaries, copulas, possessives, numerals, coordination; and
//! since 31 Oct 2026 relative clauses ("the man who stole the horse"), what
//! is said or thought ("he said that the king died"), the passive (said as
//! the active), months, dates and numbers of several words.
//!
//! Relative clauses (31 Oct 2026): "the king, who was old, died", "the man
//! who stole the horse", "the house that Jack built", "the house I live in"
//! is not read (it has no word to say it is one), "the town where I was
//! born", "the man whose son died", "the day that he came". Each is taken
//! out of the sentence before it is split into clauses, read as a clause of
//! its own with a gap where the noun it is about would stand, and hung on
//! that noun (np.rel), so the sentence around it reads as if it were not
//! there: "the king died".
//!
//! How a language makes a relative clause, from what it is like, as Earth's
//! split (WALS 90A and 122A-123A; Keenan and Comrie 1977):
//!
//!   before the noun (Japanese, Turkish, Korean, Mandarin): the clause with
//!            a gap and nothing more where the verb takes endings (Japanese
//!            kinō kita hito "yesterday came person"), else a linking word
//!            after it, from "that" (Mandarin lái de rén);
//!   after the noun, with cases: a relative pronoun, its "who" or "which",
//!            in the gap's case, first in the clause (Latin quem vīdī,
//!            German den ich sah, Russian kotorogo);
//!   after the noun, without: an unchanging word first in the clause, from
//!            "that" (English that, Arabic alladhī, Indonesian yang), "where"
//!            (Modern Greek pou), "place" (Thai thîi) or "which" (Persian
//!            ke, Hindi jo); and where the verb comes first (Arabic, Irish,
//!            Welsh) and in some others (Hebrew), a pronoun in the gap of an
//!            object ("the book that I read it").
//!
//! The choice among the words is the language's own (drawn from its id), so
//! sisters may differ, as relativisers are often renewed.
//!
//! How a language marks what is said or thought (31 Oct 2026): first in the
//! clause where its complementisers open their clauses (English that,
//! German dass, Arabic anna), last where they close them (Japanese to,
//! Korean -ko; syntax/parameters.js). The word is "that" (English, German,
//! from the demonstrative), or "say" (Ewe bé, Thai wâa, Korean -ko, Japanese
//! to as a quotative: the commonest source in Africa and Asia), or none, the
//! clause set beside the verb (Mandarin, and English "I think he came").
//! Which is the language's own, drawn from its id.
pub mod v;
pub mod re;
pub mod data;
pub mod types;
pub mod lex;
pub mod words;
pub mod tok;
pub mod np;
pub mod clause;
pub mod rel;
pub mod analyse;
pub mod state;
pub mod render;

pub use lex::DERIVED;
pub use words::{english_past, english_plural, english_word};
pub use analyse::analyse_english;
pub use render::{class_for, complementiser_for, grammar_notes, lookup, relative_strategy, short_gloss, translate, translate_text, translate_value, W};
pub use state::TState;
