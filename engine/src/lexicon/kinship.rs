//! Kinship terms by culture (DJ's language idea 17, 21 Dec 2026): which of Murdock's systems a people sorts its
//! relatives by, and its own words for them. Changes no word.
//!
//! The six systems (Murdock, *Social Structure*, 1949) differ in who shares a word. A Hawaiian system calls every
//! uncle "father" and every cousin "brother" or "sister"; an Eskimo one (English) has uncles and cousins apart from the
//! household but all alike; an Iroquois one splits the father's brother (a "father") from the mother's (an "uncle"),
//! and so their children; Crow and Omaha do the same and also skip a generation on one side; a Sudanese one names
//! every relative apart (Latin, Arabic, Chinese).
//!
//! Earth's shares are the Ethnographic Atlas's (EA027, 937 societies coded: Hawaiian 338, Iroquois 256, Eskimo 110,
//! Sudanese and Descriptive 96, Omaha 79, Crow 58). A system is inherited and now and then replaced (Passmore & Jordan
//! 2020, "No universals in the cultural evolution of kinship terminology"), so sisters mostly share one. A language
//! whose word for "cousin" is its word for "brother" (lexicon/wider.js `brother-cousin`) already has a Hawaiian system,
//! and only such a language does.
use crate::lexicon::colour::same_word;
use crate::lexicon::numbase::live;
use crate::rng::derive;
use crate::types::Entry;
use serde_json::{json, Value};

/// The systems other than Hawaiian, with the Atlas's counts.
const SYSTEMS: [(&str, f64); 5] = [("Iroquois", 256.0), ("Eskimo", 110.0), ("Sudanese", 96.0), ("Omaha", 79.0), ("Crow", 58.0)];
/// Years in which a line has replaced its system with about a 63% chance (an estimate: sister languages a few thousand
/// years apart mostly agree, whole families do not).
const LASTING: f64 = 6000.0;

fn draw(seed: &str, at: &str) -> &'static str {
    let total: f64 = SYSTEMS.iter().map(|s| s.1).sum();
    let mut x = derive(&[seed, "kinship", at]).float(0.0, total);
    for (name, w) in SYSTEMS { if x < w { return name; } x -= w; }
    SYSTEMS[0].0
}

/// The system of a language from its line, oldest first: (id, year born).
pub fn system_of(seed: &str, line: &[(String, f64)], end: f64, entries: &[Entry]) -> &'static str {
    if same_word(live(entries, "brother"), live(entries, "cousin")) { return "Hawaiian"; }
    let mut now = draw(seed, "root");
    for (i, (id, born)) in line.iter().enumerate() {
        let until = line.get(i + 1).map_or(end, |n| n.1);
        let p = 1.0 - (-(until - born).max(0.0) / LASTING).exp();
        if derive(&[seed, "kinship-shift", id]).bool(p) { now = draw(seed, id); }
    }
    now
}

/// Who each relative is called, as meanings: one is a word, two a phrase ("the brother of the father").
pub fn terms_of(system: &str) -> [(&'static str, &'static [&'static str]); 12] {
    const F: &[&str] = &["father"]; const M: &[&str] = &["mother"]; const U: &[&str] = &["uncle"]; const A: &[&str] = &["aunt"];
    const B: &[&str] = &["brother"]; const Z: &[&str] = &["sister"]; const C: &[&str] = &["cousin"];
    // father's brother, mother's brother, father's sister, mother's sister, then the children (sons, daughters) of the
    // father's brother, the mother's sister's as his; the mother's brother's; the father's sister's
    let x: [&[&str]; 10] = match system {
        "Hawaiian" => [F, F, M, M, B, Z, B, Z, B, Z],
        "Iroquois" => [F, U, A, M, B, Z, C, C, C, C],
        "Crow" => [F, U, A, M, B, Z, &["son"], &["daughter"], F, A],
        "Omaha" => [F, U, A, M, B, Z, U, M, &["nephew"], &["niece"]],
        "Sudanese" => [&["father", "brother"], &["mother", "brother"], &["father", "sister"], &["mother", "sister"], &["uncle", "son"], &["uncle", "daughter"],
            &["mother", "brother", "son"], &["mother", "brother", "daughter"], &["aunt", "son"], &["aunt", "daughter"]],
        _ => [U, U, A, A, C, C, C, C, C, C],
    };
    [("father", F), ("father's brother", x[0]), ("mother's brother", x[1]), ("mother", M), ("mother's sister", x[3]), ("father's sister", x[2]),
        ("father's brother's son", x[4]), ("father's brother's daughter", x[5]), ("mother's brother's son", x[6]), ("mother's brother's daughter", x[7]),
        ("father's sister's son", x[8]), ("father's sister's daughter", x[9])]
}

/// Each relative with the language's own words: `[relative, meaning, spelling]`, the owner first or last as its genitive
/// goes. A term it lacks a word for is left out.
pub fn kin_words(system: &str, entries: &[Entry], owner_first: bool, spell: &dyn Fn(&Entry) -> String) -> Vec<Value> {
    terms_of(system).iter().filter_map(|(who, glosses)| {
        let mut words: Vec<String> = glosses.iter().map(|g| live(entries, g).map(spell)).collect::<Option<_>>()?;
        if !owner_first { words.reverse(); }
        Some(json!([who, glosses.join("'s "), words.join(" ")]))
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn each_system_merges_whom_it_should() {
        let term = |s: &str, who: &str| terms_of(s).iter().find(|t| t.0 == who).unwrap().1.join(" ");
        assert_eq!(term("Hawaiian", "mother's brother"), "father");
        assert_eq!(term("Eskimo", "mother's brother"), term("Eskimo", "father's brother"));
        for s in ["Iroquois", "Crow", "Omaha"] {
            assert_eq!(term(s, "father's brother"), "father");
            assert_ne!(term(s, "father's brother's son"), term(s, "mother's brother's son"));
        }
        assert_eq!(term("Crow", "father's sister's son"), "father");
        assert_eq!(term("Omaha", "mother's brother's son"), "uncle");
        let all: std::collections::HashSet<_> = terms_of("Sudanese").iter().map(|t| t.1).collect();
        assert_eq!(all.len(), 12);
    }
    #[test]
    fn a_line_that_does_not_age_keeps_its_system() {
        let line = vec![("a".to_string(), 0.0), ("b".to_string(), 0.0)];
        assert_eq!(system_of("s", &line, 0.0, &[]), draw("s", "root"));
    }
}
