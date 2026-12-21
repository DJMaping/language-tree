//! js/engine/lexicon/academy.js: what a language academy would rule on, and one word with several meanings.
//! Reads the language as it is; changes no word.
use super::modern::MODERN;
use crate::features::word_to_ipa;
use crate::phonology::phonotactics::{mark_stress, repair_hiatus, syllabify, PtView};
use crate::types::{truthy, Entry, Ph};
use std::collections::{HashMap, HashSet};

fn live(e: &Entry) -> bool { !e.retired() && !truthy(e.get("paradigm")) && !e.form.is_empty() }

/// Not one of the derived forms' own names ("little duck", "one who enters"): their base word is the one ruled on.
fn plain(e: &Entry) -> bool {
    const MADE: [&str; 9] = ["one who ", "the act of ", "of or like ", "place of ", "thing for ", "cause to ", "little ", "great ", "without "];
    e.derived_from.is_none() && !MADE.iter().any(|m| e.gloss.starts_with(m)) && !e.gloss.ends_with(" collectively")
}

/// The year a word came in: `e.enteredAt ?? e.loan.year`.
fn entered(e: &Entry) -> Option<f64> {
    e.get("enteredAt").and_then(|y| y.as_f64()).or_else(|| e.loan().and_then(|l| l.get("year")).and_then(|y| y.as_f64()))
}

fn compound(pt: &PtView, a: &[Ph], b: &[Ph]) -> Vec<Ph> {
    let syl = syllabify(a, pt);
    let mut first: Vec<Ph> = if syl.len() > 2 { syl[..2].iter().flat_map(|x| x.onset.iter().chain(&x.nucleus).chain(&x.coda).cloned()).collect() } else { a.to_vec() };
    first.extend(b.iter().cloned());
    mark_stress(&repair_hiatus(&first, Some(pt)), pt, false)
}

pub enum Verdict<'a> {
    /// its own word, put forward
    Own(&'a Entry),
    /// a compound of its own words
    Coined { form: Vec<Ph>, ipa: String, parts: [&'a Entry; 2], analogue: &'static str },
    /// the foreign word stays
    Kept,
}
pub struct Ruling<'a> { pub foreign: &'a Entry, pub year: Option<f64>, pub verdict: Verdict<'a> }

/// `rulings(state, since)`: one per meaning, commonest first.
pub fn rulings<'a>(entries: &'a [Entry], pt: &PtView, since: f64) -> Vec<Ruling<'a>> {
    let foreign = |e: &Entry| e.loan().is_some_and(|l| {
        l.get("kind").and_then(|k| k.as_str()) != Some("dialect") && !l.get("borrowingId").and_then(|b| b.as_str()).is_some_and(|b| b.starts_with("learned:"))
    }) && entered(e).is_some_and(|y| y >= since);
    let mut own: HashMap<&str, &Entry> = HashMap::new();
    for e in entries.iter().filter(|e| live(e) && !foreign(e)) { own.entry(e.gloss.as_str()).or_insert(e); }
    let mut list: Vec<&Entry> = entries.iter().filter(|e| live(e) && foreign(e) && plain(e)).collect();
    list.sort_by(|a, b| a.rank.total_cmp(&b.rank));
    let mut seen = HashSet::new();
    list.into_iter().filter(|e| seen.insert(e.gloss.as_str())).map(|e| {
        let home = own.get(e.gloss.as_str()).copied().filter(|h| h.ipa != e.ipa);
        let verdict = if let Some(h) = home { Verdict::Own(h) } else {
            let coined = MODERN.iter().rfind(|m| m.gloss == e.gloss).and_then(|m| Some((m, [*own.get(m.calque[0])?, *own.get(m.calque[1])?])));
            match coined {
                Some((m, parts)) => { let form = compound(pt, &parts[0].form, &parts[1].form); Verdict::Coined { ipa: word_to_ipa(&form), form, parts, analogue: m.analogue } }
                None => Verdict::Kept,
            }
        };
        Ruling { foreign: e, year: entered(e), verdict }
    }).collect()
}

/// `oneWordFor(state, glosses)`: the language's own word with all of these meanings at once, by sound.
pub fn one_word_for<'a>(entries: &'a [Entry], glosses: &[&str]) -> Option<(&'a str, Vec<&'a Entry>)> {
    let by: Vec<Vec<&Entry>> = glosses.iter().map(|g| entries.iter().filter(|e| live(e) && e.loan().is_none() && e.gloss == *g).collect()).collect();
    by.first()?.iter().find_map(|first| {
        let mut out = vec![*first];
        for list in &by[1..] { out.push(list.iter().find(|x| x.ipa == first.ipa)?); }
        Some((first.ipa.as_str(), out))
    })
}
