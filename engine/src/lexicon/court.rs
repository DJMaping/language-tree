//! js/engine/lexicon/court.js: how a ruler is spoken to and of, and the court's words beside the street's, all from
//! words the language has or had. Tables in text/living_data.json (scripts/engine-parity/gen-living-data.mjs).
use super::calendar::words_by;
use crate::features::parse_word;
use crate::phonology::romanise::{spell_entry, Romanisation};
use crate::rng::Rng;
use crate::text::living::data;
use crate::types::{truthy, Entry, History, Ph};
use crate::fx::IndexMap;
use serde_json::{json, Map, Value};
use std::collections::HashMap;

/// What the live word-books (court speech, lessons) read of a language.
pub struct Spoken<'a> {
    pub entries: &'a [Entry],
    pub romanisation: &'a Romanisation,
    pub spellings: Option<&'a IndexMap<String, String>>,
    pub histories: &'a HashMap<String, History>,
    pub syntax: &'a Value,
}

impl Spoken<'_> {
    /// The word as the language writes it: its frozen spelling, else its letters' own.
    pub fn spell(&self, e: &Entry) -> String {
        let s = spell_entry(self.spellings, self.romanisation, &e.id, &e.form);
        if s.is_empty() { self.romanisation.spell(&e.form) } else { s }
    }
    fn set(&self, k: &str) -> &str { self.syntax.get(k).and_then(|v| v.as_str()).unwrap_or("") }
}

fn draw(r: &mut Rng) -> &'static Value {
    let courts = data()["COURTS"].as_array().unwrap();
    let mut x = r.float(0.0, 1.0);
    for c in courts { x -= c["share"].as_f64().unwrap(); if x < 0.0 { return c; } }
    courts.last().unwrap()
}

/// `courtOf(familySeed, langKey)`: the family's kind of court, or the language's own (then true).
pub fn court_of(family_seed: &str, lang: &str) -> (&'static Value, bool) {
    let family = draw(&mut crate::derive!(family_seed, "court"));
    let mut r = crate::derive!(family_seed, lang, "court-own");
    let court = if r.bool(0.25) { draw(&mut r) } else { family };
    (court, court["id"] != family["id"])
}

/// A word as it was said in a year: its derivation run only so far.
fn older_form(st: &Spoken, e: &Entry, year: f64) -> Option<String> {
    let h = st.histories.get(&e.id)?;
    if h.steps.is_empty() { return None; }
    let last = h.steps.iter().filter(|s| s.applied && s.year <= year).last().map_or(&h.proto_form, |s| &s.to);
    (!last.is_empty() && last[..] != e.ipa[..]).then(|| last.to_string())
}

/// `courtSpeech(state, familySeed, langKey, year, {lag})`.
pub fn court_speech(st: &Spoken, family_seed: &str, lang: &str, year: f64, lag: f64) -> Value {
    let by = words_by(st.entries);
    let (court, own) = court_of(family_seed, lang);
    let kind = court["id"].as_str().unwrap();
    let said = |e: &Entry| json!({"ipa": e.ipa, "spelling": st.spell(e), "gloss": e.gloss});
    let plain = |g: &str| by.get(g).map(|e| said(e));
    let phrase = |glosses: &[&str]| -> Option<Value> {
        let es: Vec<&Entry> = glosses.iter().map(|g| by.get(g).copied()).collect::<Option<_>>()?;
        // a describing word or an owner before its noun or after it, as the language sets them; a verb by its clause order
        let first = if es[0].pos == "adj" { st.set("adjective") == "AdjN" }
            else if es.get(1).is_some_and(|e| e.pos == "v") { !st.set("order").starts_with('V') }
            else { st.set("genitive") == "GenN" };
        let seq: Vec<&Entry> = if es.len() < 2 || first { es } else { vec![es[1], es[0]] };
        let join = |f: &dyn Fn(&Entry) -> String| seq.iter().map(|e| f(e)).collect::<Vec<_>>().join(" ");
        Some(json!({"ipa": join(&|e| e.ipa.clone()), "spelling": join(&|e| st.spell(e)), "gloss": join(&|e| e.gloss.clone())}))
    };
    let picture = |key: &str| -> Option<Value> {
        let mut able: Vec<Value> = data()["PICTURES"][key].as_array().unwrap().iter().filter_map(|p| {
            let g: Vec<&str> = p[0].as_array().unwrap().iter().filter_map(|x| x.as_str()).collect();
            Some(json!({"said": phrase(&g)?, "literal": p[1], "earth": p[2]}))
        }).collect();
        if able.is_empty() { return None; }
        let i = crate::derive!(family_seed, lang, "court", "picture", key).int(0, able.len() as i64 - 1);
        Some(able.swap_remove(i as usize))
    };

    let mut address = vec![];
    for (label, key, g) in [("The ruler, spoken of", "ruler", "king"), ("\u{201c}You\u{201d}, to the ruler", "you", "you (polite)"), ("\u{201c}I\u{201d}, to the ruler", "I", "I")] {
        let Some(Value::Object(p)) = picture(key) else { continue };
        let mut o = Map::new();
        o.insert("label".into(), json!(label));
        o.insert("plain".into(), json!(plain(g).or_else(|| if key == "you" { plain("you (sg)") } else { None })));
        o.extend(p);
        address.push(Value::Object(o));
    }
    let mut words = vec![];
    if let Some(d) = picture("die").filter(|_| kind != "titles") {
        words.push(json!({"meaning": "die", "plain": plain("die"), "court": d["said"], "how": format!("a picture: \u{201c}{}\u{201d}", d["literal"].as_str().unwrap()), "earth": d["earth"]}));
    }

    let loan = |g: &str, finer: &[&str]| finer.iter().find_map(|f| {
        let e = *by.get(f)?;
        let l = e.loan()?;
        if truthy(l.get("relic")) || by.get(g).is_some_and(|x| x.id == e.id) { return None; }
        Some(vec![("court", said(e)), ("how", json!(format!("a borrowed word; in the street it means \u{201c}{f}\u{201d}"))), ("from", l.get("from").cloned().unwrap_or(Value::Null))])
    });
    let lost = |g: &str| {
        let now = by.get(g).map(|e| e.ipa.as_str());
        let e = st.entries.iter().filter(|x| x.retired() && x.get("retiredGloss").and_then(|r| r.as_str()) == Some(g) && !x.form.is_empty() && Some(x.ipa.as_str()) != now).last()?;
        Some(vec![("court", json!({"ipa": e.ipa, "spelling": st.spell(e), "gloss": g})), ("how", json!("the old word, which the street has replaced"))])
    };
    let old = |g: &str| {
        let ipa = older_form(st, by.get(g)?, year - lag)?;
        let form: Vec<Ph> = parse_word(&ipa).ok()?.into_iter().map(std::sync::Arc::new).collect();
        Some(vec![("court", json!({"ipa": ipa, "spelling": st.romanisation.spell(&form), "gloss": g})), ("how", json!(format!("the same word as it was said {lag} years before")))])
    };
    for d in data()["DOINGS"].as_array().unwrap() {
        let g = d[0].as_str().unwrap();
        if !by.contains_key(g) { continue; }
        let finer: Vec<&str> = d[1].as_array().unwrap().iter().filter_map(|x| x.as_str()).collect();
        let w = match kind {
            "whole" => loan(g, &finer).or_else(|| lost(g)).or_else(|| old(g)),
            "foreign" => loan(g, &finer).or_else(|| lost(g)),
            "old" => lost(g).or_else(|| old(g)),
            _ => None,
        };
        if let Some(w) = w {
            let mut o = Map::new();
            o.insert("meaning".into(), json!(g));
            o.insert("plain".into(), json!(plain(g)));
            for (k, v) in w { if !(k == "from" && v.is_null()) { o.insert(k.into(), v); } }
            words.push(Value::Object(o));
        }
    }
    if kind == "whole" {
        let mark = ["holy", "high", "big"].into_iter().find(|g| by.contains_key(g));
        for g in data()["BODY"].as_array().unwrap().iter().filter_map(|g| g.as_str()).filter(|g| by.contains_key(g)) {
            let pic = if g == "face" { picture("face") } else { None };
            let how = match (&pic, mark) { (Some(p), _) => format!("a picture: \u{201c}{}\u{201d}", p["literal"].as_str().unwrap()), (None, m) => format!("marked \u{201c}{}\u{201d}", m.unwrap_or("undefined")) };
            let Some(p) = pic.as_ref().map(|p| p["said"].clone()).or_else(|| phrase(&[mark?, g])) else { continue };
            let earth = pic.map_or(json!("Thai phra- before the king\u{2019}s hand, foot and eye"), |p| p["earth"].clone());
            words.push(json!({"meaning": format!("{g} (the ruler\u{2019}s)"), "plain": plain(g), "court": p, "how": how, "earth": earth}));
        }
    }
    json!({"court": court, "own": own, "address": address, "words": words})
}
