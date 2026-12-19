//! js/engine/text/phrasebook.js: what a traveller needs in a language, by section, in plain English the translator
//! reads, and the conversations heard between two people. Pure data, generated from the JS
//! (scripts/engine-parity/gen-text-data.mjs).

/// A phrasebook section: `{id, title, phrases}`.
#[derive(Clone, Copy, Debug)]
pub struct PhraseSection { pub id: &'static str, pub title: &'static str, pub phrases: &'static [&'static str] }

/// A conversation: `{id, title, who, lines: [[speaker, text], ...]}`.
#[derive(Clone, Copy, Debug)]
pub struct Conversation {
    pub id: &'static str,
    pub title: &'static str,
    pub who: &'static [&'static str],
    pub lines: &'static [(u8, &'static str)],
}

include!("phrasebook_data.rs");
