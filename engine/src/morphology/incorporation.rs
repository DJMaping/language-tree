//! js/engine/morphology/incorporation.js: an object noun built into its verb (Mohawk "water-fetch"), the habitual
//! activities Mithun found incorporated almost everywhere.
use crate::features::word_to_ipa;
use crate::jsmath;
use crate::lexicon::roots::class_of;
use crate::phonology::phonotactics::{repair_hiatus, syllabify, PtView};
use crate::rng::Rng;
use crate::types::{Entry, Rest};
use crate::fx::IndexMap;
use serde_json::{json, Value};

/// verb gloss, noun gloss, the activity's name. Commonest first (Mithun 1984).
pub const INCORPORATIONS: &[[&str; 3]] = &[
    ["eat", "meat", "eat meat"],
    ["drink", "water", "drink water"],
    ["carry", "water", "fetch water"],
    ["cut", "tree", "fell trees"],
    ["build", "house", "build a house"],
    ["make", "fire", "make a fire"],
    ["hunt", "animal", "hunt game"],
    ["eat", "fish", "eat fish"],
    ["cook", "meat", "cook meat"],
    ["wash", "cloth", "do the washing"],
    ["sew", "cloth", "sew clothes"],
    ["make", "rope", "make rope"],
    ["make", "boat", "build a boat"],
    ["sing", "song", "sing songs"],
    ["drink", "milk", "drink milk"],
    ["sell", "salt", "trade salt"],
];

pub fn incorporations_value() -> Value { json!(INCORPORATIONS) }

/// `incorporate(entries, phonology, rng, {share})` (share defaults to 0.75).
pub fn incorporate(entries: &[Entry], pt: &PtView, rng: &mut Rng, share: Option<f64>) -> Vec<Entry> {
    let share = share.unwrap_or(0.75);
    let mut by: IndexMap<&str, &Entry> = IndexMap::default();
    for e in entries { if e.derived_from.is_none() && !by.contains_key(e.gloss.as_str()) { by.insert(e.gloss.as_str(), e); } }
    let mut out = vec![];
    for [v, n, gloss] in INCORPORATIONS {
        let (Some(verb), Some(noun)) = (by.get(v), by.get(n)) else { continue };
        if verb.pos != "v" || noun.pos != "n" { continue; }
        if !rng.bool(share) { continue; }
        let mut joined = noun.form.clone();
        joined.extend(verb.form.iter().cloned());
        let form = repair_hiatus(&joined, Some(pt));
        let mut rest = Rest::new();
        rest.insert("compoundOf".into(), json!({"head": verb.id, "headGloss": verb.gloss, "modifier": noun.id, "modifierGloss": noun.gloss, "year": null, "incorporated": true}));
        out.push(Entry::new(crate::types::EntryData {
            id: format!("inc:{}+{}", noun.id, verb.id),
            ipa: word_to_ipa(&form),
            class: Some(class_of(&form, "v")),
            syllables: Some(syllabify(&form, pt).len() as f64),
            key_order: Default::default(),
            form,
            gloss: gloss.to_string(),
            pos: "v".into(),
            domain: verb.domain.clone(),
            core: false,
            rank: jsmath::round(jsmath::max(verb.rank, noun.rank) * 1.3),
            zipf: None,
            shape: None,
            stress_index: None,
            irregular: false,
            derived_from: None,
            rest,
        }));
    }
    out
}
