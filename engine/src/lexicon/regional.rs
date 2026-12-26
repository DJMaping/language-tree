//! js/engine/lexicon/regional.js: regional word layers (DJ, 21 Dec 2026, Raledrian).
//! A town says the donor's word where the standard has both a native word and a loan
//! from the donor, with the town's share; where the standard has only the native word
//! and the town's share is above the standard's, the donor's own word takes some meanings
//! (core words half as readily). One draw per meaning, shared by every town, so layers nest.

use crate::rng::derive;
use crate::types::{truthy, Entry, Word};

/// The standard's share of live entries borrowed from the donor.
pub fn standard_share(entries: &[Entry], is_donor: &dyn Fn(&str) -> bool) -> f64 {
    let live: Vec<&Entry> = entries.iter().filter(|e| !e.retired() && !truthy(e.get("paradigm")) && !e.form.is_empty()).collect();
    if live.is_empty() { return 0.0; }
    let n = live.iter().filter(|e| e.get("loan").and_then(|l| l.get("from")).and_then(|f| f.as_str()).map(|f| is_donor(f)).unwrap_or(false)).count();
    n as f64 / live.len() as f64
}

fn draw(seed: &str, gloss: &str, layer: &str) -> f64 {
    derive(&[seed, "regional", layer, gloss]).float(0.0, 1.0)
}

pub struct Layer<'a> {
    pub id: String,
    pub share: f64,
    pub standard: f64,
    pub donor_form: Box<dyn Fn(&str) -> Option<Word> + 'a>,
}

/// What a town says for one meaning: Some((form, layer)) or None for the standard's usual word.
/// `by_layer(id)` gives the standard's live (native, donor-loan) entries for the meaning.
pub fn town_word<'e>(gloss: &str, by_layer: &dyn Fn(&str) -> (Option<&'e Entry>, Option<&'e Entry>), layers: &[Layer], seed: &str, core: bool) -> Option<(Word, Option<String>)> {
    for l in layers {
        let (native, donor) = by_layer(&l.id);
        let r = draw(seed, gloss, &l.id);
        if let (Some(n), Some(d)) = (native, donor) {
            return Some(if r < l.share { (d.form.clone(), Some(l.id.clone())) } else { (n.form.clone(), None) });
        }
        if native.is_some() && donor.is_none() && l.share > l.standard {
            let p = (l.share - l.standard) / (1.0 - l.standard).max(1e-9) * if core { 0.5 } else { 1.0 };
            if r < p {
                if let Some(f) = (l.donor_form)(gloss).filter(|f| !f.is_empty()) { return Some((f, Some(l.id.clone()))); }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn draws_nest_and_match_the_js_stream() {
        // the same label as JS derive(seed, 'regional', layer, gloss)
        let a = draw("raledrian|0|Raledria", "water", "lycroan");
        assert!((0.0..1.0).contains(&a));
        // JS: derive('raledrian|0|Raledria', 'regional', 'lycroan', 'water').float(0, 1)
        assert_eq!(a, 0.10609481390565634);
        assert_eq!(a, draw("raledrian|0|Raledria", "water", "lycroan"));
    }
}
