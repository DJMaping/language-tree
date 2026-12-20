//! js/engine/text/translate.js: English analysed into clauses (`analyse`) and rendered in any language as it stands
//! (`render`). The analysis's objects are JavaScript's own (`v`), its regular expressions JavaScript's (`re`), and its
//! module state (the derived words read off English, the caches by state) kept as the JS keeps it, so cases run in
//! the JS's order give the JS's results.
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
