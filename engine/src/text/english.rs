//! More of English for the translator: SENSES (words and phrases said with others), MORE_SYNONYMS, ADJ_SENSES,
//! NOUN_SENSES and VERB_SENSES (english_data.rs, in the order they are tried), and SUFFIXES, English derivation read
//! back to its base.
//!
//! More of English for the translator (DJ, 31 Oct 2026: "I want to basically
//! be able to type a sentence and have it in that language and in that text,
//! like a proper translator"). Measured against the 12,000 commonest English
//! words (wordfreq), the translator knew 58% of the first thousand and a third
//! of the first five thousand. Three things here close most of the gap
//! without a single new word in any language:
//!
//!   SENSES    English words with no meaning of their own in the lexicon,
//!             said with the ones it has, as a translator would: "maybe" is
//!             "perhaps", "everyone" is "all people", "together" is "with
//!             each other", "during" is "in";
//!   SYNONYMS  English words for a meaning the lexicon already has under
//!             another word ("permit" is "allow", "leader" is "chief");
//!   SUFFIXES  English derivation read back to its base: "leader" is the
//!             language's "one who leads", "golden" its "of or like gold",
//!             "darkness" its "darkness" (lexicon/derivation.js), coined
//!             afresh with the language's own affix where it has not made
//!             that word (translate.js coinDerived).
//!
//! The rest (words the world needs and the lexicon has no root for) are new
//! concepts (lexicon/wider.js).
use crate::js::{from16, to16};

include!("english_data.rs");

/// A table's value for a key (`TABLE[key]`), None where it has none.
pub fn lookup(table: &[(&'static str, &'static str)], key: &str) -> Option<&'static str> {
    table.iter().find(|(k, _)| *k == key).map(|(_, v)| *v)
}

/// The base spellings a rule tries, one closure per rule in the JS (`bases: (s) => [...]`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bases { Agent, Ist, Quality, Action, Adjz, Y, Less, Dim }

/// One English suffix: `{re, affix, from, to, bases, minStem?}`. `re` is an alternation of literal endings
/// anchored at the end (`/(?:er|or|ar)$/`), kept as its alternatives.
#[derive(Clone, Copy, Debug)]
pub struct Suffix {
    pub alts: &'static [&'static str],
    pub affix: &'static str,
    pub from: &'static str,
    pub to: &'static str,
    pub bases: Bases,
    pub min_stem: Option<f64>,
}

pub const SUFFIXES: &[Suffix] = &[
    Suffix { alts: &["er", "or", "ar"], affix: "AGENT", from: "v", to: "n", bases: Bases::Agent, min_stem: None },
    Suffix { alts: &["ist"], affix: "AGENT", from: "v", to: "n", bases: Bases::Ist, min_stem: None },
    Suffix { alts: &["ness", "ity", "ty"], affix: "ABSTRACT", from: "adj", to: "n", bases: Bases::Quality, min_stem: None },
    Suffix { alts: &["ment", "ion", "ation", "ition", "ance", "ence", "al", "age"], affix: "ABSTRACT", from: "v", to: "n", bases: Bases::Action, min_stem: None },
    Suffix { alts: &["en", "al", "ic", "ical", "ous", "ful", "ish", "ern", "ary", "ive", "ian"], affix: "ADJZ", from: "n", to: "adj", bases: Bases::Adjz, min_stem: None },
    // rainy, windy, rocky, sunny: the weather and the ground, where English makes most of them
    Suffix { alts: &["y"], affix: "ADJZ", from: "n", to: "adj", bases: Bases::Y, min_stem: Some(3.0) },
    Suffix { alts: &["less"], affix: "PRIV", from: "n", to: "adj", bases: Bases::Less, min_stem: None },
    Suffix { alts: &["let", "ling", "ette"], affix: "DIM", from: "n", to: "n", bases: Bases::Dim, min_stem: None },
];

/// `s.replace(/X$/, to)` for a literal ending X.
fn replace_end(s: &str, x: &str, to: &str) -> String {
    match s.strip_suffix(x) { Some(stem) => format!("{}{}", stem, to), None => s.to_string() }
}

/// JS `.` without the `s` flag: any code unit but a line terminator.
fn dot(u: u16) -> bool { !matches!(u, 0x0a | 0x0d | 0x2028 | 0x2029) }

/// `s.replace(/(.)\1$/, '$1')`: a doubled last letter (code unit) made single.
fn undouble(s: &str) -> String {
    let u = to16(s);
    let n = u.len();
    if n >= 2 && u[n - 1] == u[n - 2] && dot(u[n - 1]) { from16(&u[..n - 1]) } else { s.to_string() }
}

impl Suffix {
    /// The match of `re` in `w`: the longest alternative `w` ends with (the leftmost match of an alternation
    /// anchored at the end), or None.
    pub fn matched(&self, w: &str) -> Option<&'static str> {
        let mut best: Option<&'static str> = None;
        for a in self.alts { if w.ends_with(a) && best.is_none_or(|b| a.len() > b.len()) { best = Some(a); } }
        best
    }

    /// `rule.re.test(w)`
    pub fn test(&self, w: &str) -> bool { self.matched(w).is_some() }

    /// `w.replace(rule.re, '')`
    pub fn strip(&self, w: &str) -> String {
        match self.matched(w) { Some(m) => w[..w.len() - m.len()].to_string(), None => w.to_string() }
    }

    /// `rule.bases(s)`
    pub fn bases(&self, s: &str) -> Vec<String> {
        match self.bases {
            Bases::Agent => vec![s.to_string(), format!("{}e", s), undouble(s), replace_end(s, "i", "y")],
            Bases::Ist => vec![s.to_string(), format!("{}e", s)],
            Bases::Quality => vec![s.to_string(), replace_end(s, "i", "y"), format!("{}e", s), replace_end(s, "il", "le")],
            Bases::Action => vec![s.to_string(), format!("{}e", s), format!("{}ate", s), replace_end(s, "at", ""), replace_end(s, "s", "d"), undouble(s)],
            Bases::Adjz => vec![s.to_string(), format!("{}e", s), format!("{}y", s), undouble(s), replace_end(s, "i", "y"), replace_end(s, "at", "e"), replace_end(s, "iv", "e")],
            Bases::Y => vec![s.to_string(), undouble(s), format!("{}e", s)],
            Bases::Less => vec![s.to_string(), replace_end(s, "i", "y")],
            Bases::Dim => vec![s.to_string()],
        }
    }

    /// The regex's source, as the JS writes it (`rule.re.source`).
    pub fn source(&self) -> String {
        if self.alts.len() == 1 { format!("{}$", self.alts[0]) } else { format!("(?:{})$", self.alts.join("|")) }
    }
}
