//! js/engine/lexicon/faith.js: the words of a faith, from its sacred language as it stood when the faith arose.
use crate::contact::{adapt, new_entry, CState};
use crate::features::word_to_ipa;
use crate::lexicon::roots::class_of;
use crate::phonology::phonotactics::syllabify;
use crate::rng::Rng;
use crate::types::{truthy, Entry, Rest};
use serde_json::{json, Map, Value};

/// One of `SACRED`: a religion's sacred language and the year its words are frozen at.
#[derive(Clone, Copy, Debug)]
pub struct Sacred { pub faith: &'static str, pub lang: &'static str, pub year: f64, pub note: &'static str }

/// `SACRED`, in the object's order.
pub const SACRED: &[Sacred] = &[
    Sacred { faith: "Kallimethra", lang: "aram", year: -1000.0, note: "the people who first carried it" },
    Sacred { faith: "Kelhari", lang: "classical-ukhdari", year: -200.0, note: "Classical Ukhdari, of the Alzurian abjad" },
    Sacred { faith: "Imarel", lang: "proto-quaians", year: -400.0, note: "Old Quian, of the Quian letters" },
    Sacred { faith: "Thessovai", lang: "osnealan", year: -300.0, note: "Old Osnealan" },
    // DJ, 20 Dec 2026: Verste's language in 500 AFA, where Srivandha began, was "Zanalaric" (faith.js).
    Sacred { faith: "Srivandha", lang: "proto-zanalaric", year: 500.0, note: "Proto-Zanalaric, as spoken in Verste where the faith began (DJ, 20 Dec 2026)" },
    Sacred { faith: "Passanu", lang: "passonin", year: 500.0, note: "Old Passonin" },
    Sacred { faith: "Tzinalli", lang: "proto-arten", year: -2800.0, note: "Old Arten, of the Arten glyphs of Areoix Lie (founded 3000 BFA, before the language's first year)" },
];

/// `SACRED[faith]`.
pub fn sacred(faith: &str) -> Option<&'static Sacred> { SACRED.iter().find(|s| s.faith == faith) }

/// `SACRED` as the JS object.
pub fn sacred_value() -> Value {
    Value::Object(SACRED.iter().map(|s| (s.faith.to_string(), json!({"lang": s.lang, "year": s.year, "note": s.note}))).collect())
}

/// `TRADE_SHARE`.
pub const TRADE_SHARE: f64 = 0.25;

/// `FAITH_WORDS`: gloss, part of speech, how readily it is taken.
pub const FAITH_WORDS: &[(&str, &str, f64)] = &[
    ("prayer", "n", 0.55), ("worship", "v", 0.35), ("faith", "n", 0.5), ("heaven", "n", 0.45), ("hell", "n", 0.45),
    ("shrine", "n", 0.5), ("altar", "n", 0.6), ("pilgrim", "n", 0.55), ("pilgrimage", "n", 0.55), ("saint", "n", 0.6),
    ("monk", "n", 0.6), ("prophet", "n", 0.6), ("ritual", "n", 0.5), ("offering", "n", 0.4), ("scripture", "n", 0.65),
    ("sin", "n", 0.45), ("virtue", "n", 0.45), ("afterlife", "n", 0.4), ("heretic", "n", 0.55), ("convert", "v", 0.35),
    ("bless", "v", 0.35), ("pray", "v", 0.3), ("hymn", "n", 0.5), ("incense", "n", 0.5), ("sermon", "n", 0.5),
    ("creed", "n", 0.6), ("relic", "n", 0.55), ("paradise", "n", 0.55), ("angel", "n", 0.6), ("forgiveness", "n", 0.35),
    ("vow", "n", 0.4), ("penance", "n", 0.5), ("miracle", "n", 0.5), ("revelation", "n", 0.5), ("salvation", "n", 0.5),
    ("priestess", "n", 0.4), ("nun", "n", 0.55), ("abbot", "n", 0.6), ("novice", "n", 0.5), ("disciple", "n", 0.5),
    ("congregation", "n", 0.5), ("sect", "n", 0.5), ("heresy", "n", 0.6), ("blasphemy", "n", 0.55), ("purification", "n", 0.4),
    ("meditation", "n", 0.5), ("chant", "n", 0.4), ("procession", "n", 0.45), ("martyr", "n", 0.6), ("sanctuary", "n", 0.5),
    ("preach", "v", 0.35), ("repent", "v", 0.3), ("anoint", "v", 0.35), ("consecrate", "v", 0.4), ("meditate", "v", 0.4),
    ("atone", "v", 0.3), ("ordain", "v", 0.4), ("prophesy", "v", 0.35), ("sacred", "adj", 0.3), ("divine", "adj", 0.4),
    ("pious", "adj", 0.35), ("profane", "adj", 0.4), ("eternal", "adj", 0.35),
];

/// `faithLoans(faith, sacredState, state, year, rngFor, share)`: the faith's words in a language that took it up in
/// `year`. `sacred_entries` are the sacred language's entries at its frozen year (None: no such state).
pub fn faith_loans(faith: &str, sacred_entries: Option<&[Entry]>, state: &CState, year: &Value, rng_for: &dyn Fn(&str) -> Rng, share: f64) -> Vec<Entry> {
    let (Some(s), Some(entries)) = (sacred(faith), sacred_entries) else { return vec![] };
    let mut out = vec![];
    for &(gloss, pos, p) in FAITH_WORDS {
        if !rng_for(gloss).bool(p * share) { continue; }
        let Some(w) = entries.iter().find(|e| e.gloss == gloss && e.pos == pos && !e.retired() && !truthy(e.get("paradigm"))) else { continue };
        let form = adapt(&w.form, state, None);
        if form.is_empty() { continue; }
        let mut loan = Map::new();
        loan.insert("from".into(), json!(s.lang));
        loan.insert("borrowingId".into(), json!(format!("faith:{}", faith)));
        loan.insert("kind".into(), json!("loan"));
        loan.insert("learned".into(), json!(true));
        loan.insert("strength".into(), json!(share));
        loan.insert("year".into(), year.clone());
        loan.insert("label".into(), json!(if share < 1.0 { format!("the {} scriptures, through its traders", faith) } else { format!("the {} scriptures", faith) }));
        loan.insert("donorForm".into(), json!(w.ipa));
        loan.insert("adapted".into(), json!(word_to_ipa(&form) != w.ipa));
        loan.insert("displaces".into(), json!(true));
        let mut rest = Rest::new();
        rest.insert("loan".into(), Value::Object(loan));
        rest.insert("faith".into(), json!({"name": faith, "year": year, "sacred": s.lang}));
        rest.insert("enteredAt".into(), year.clone());
        rest.insert("wider".into(), json!(true));
        let syl = syllabify(&form, &state.pt).len() as f64;
        let class = Some(class_of(&form, pos));
        out.push(new_entry(format!("faith:{}:{}|{}", faith, gloss, pos), form, gloss.into(), pos.into(), "religion".into(), w.rank, class, syl, rest));
    }
    out
}
