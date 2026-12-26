//! js/engine/script/hiero.js: hieroglyphs, Egypt's road. A stage of pictures read three ways at once: as its
//! word, for its word's first consonant, and unspoken at a word's end for the kind of thing it is.
use super::logo::{base, LState, Stage, RADICAL};
use super::obj::{js_string, Keys, Sign};
use super::strokes::{glyph, Stroke};
use serde_json::{json, Map, Value};

fn rest_of(sid: &str) -> String { sid.split(':').skip(1).collect::<Vec<_>>().join(":") }

pub fn hiero_script(id: &str, name: Option<Value>, year: Option<Value>, donor: &Stage, state: &LState, ductus: Option<Value>, direction: Option<Value>) -> Stage {
    let put = |k: &mut Keys, key: &str, v: Option<Value>| match v { Some(v) => k.set(key, v), None => k.undef(key) };
    let mut signs: Vec<Sign> = donor.signs.iter().map(|s| {
        let concept = s.str("concept").unwrap_or("");
        let w = state.word_of(concept);
        let first_c = w.and_then(|w| w.form.iter().find(|p| !p.vowel));
        let sound = first_c.map(|p| base(&p.ipa));
        let word = match w { Some(w) => json!(w.ipa), None => s.get("word").cloned().unwrap_or(Value::Null) };
        let word_known = w.is_some() || s.get("word").is_some();
        let mut n = s.clone();
        n.set("id", json!(format!("{}:{}", id, rest_of(&js_string(s.get("id"))))));
        match s.get("id") { Some(x) => n.set("from", x.clone()), None => n.k.undef("from") }
        if word_known { n.set("word", word.clone()); } else { n.k.undef("word"); }
        let mut v = Map::new();
        v.insert("word".into(), s.get("concept").cloned().unwrap_or(Value::Null));
        v.insert("sound".into(), sound.clone().map_or(Value::Null, |x| json!(x)));
        n.set("value", Value::Object(v));
        let tail = match &sound { Some(x) if !x.is_empty() => format!(", read {} by the first consonant of {}", x, if word_known { js_string(Some(&word)) } else { "undefined".into() }), _ => String::new() };
        n.set("origin", json!(format!("a picture of {}{}", js_string(s.get("concept")), tail)));
        n
    }).collect();
    let mut consonant_signs = Map::new();
    let mut cons: Vec<String> = vec![];
    for c in &state.consonants { let b = base(c); if !cons.contains(&b) { cons.push(b); } }
    for c in &cons {
        let mut cands: Vec<&Sign> = signs.iter().filter(|s| s.value_of("sound").and_then(|x| x.as_str()) == Some(c.as_str())).collect();
        cands.sort_by_key(|s| s.strokes().len());
        if let Some(s) = cands.first() { consonant_signs.insert(c.clone(), s.get("id").cloned().unwrap_or(Value::Null)); }
    }
    let mut determinatives = Map::new();
    for (domain, concept) in RADICAL { if let Some(s) = signs.iter().find(|x| x.str("concept") == Some(concept)) { determinatives.insert(domain.into(), s.get("id").cloned().unwrap_or(Value::Null)); } }
    let mark_id = format!("{}:stroke", id);
    let mut k = Keys::new();
    k.set("id", json!(mark_id));
    k.set("concept", Value::Null);
    k.set("word", Value::Null);
    k.set("value", json!({"mark": "word"}));
    k.here("glyph");
    k.set("from", Value::Null);
    k.set("origin", json!("the stroke beneath a picture read as its own word"));
    signs.push(Sign { glyph: Some(glyph(&[Stroke::lit(vec![[0.5, 0.25], [0.5, 0.8]], &[])])), k });
    let (nc, nd) = (consonant_signs.len(), determinatives.len());
    let mut k = Keys::new();
    k.set("id", json!(id));
    put(&mut k, "name", name);
    put(&mut k, "year", year.clone());
    k.set("language", json!(state.lang_id));
    k.set("type", json!("hieroglyphic"));
    put(&mut k, "direction", direction);
    put(&mut k, "ductus", ductus);
    k.here("signs");
    k.set("consonantSigns", Value::Object(consonant_signs));
    k.set("determinatives", Value::Object(determinatives));
    k.set("logoMark", json!(mark_id));
    match donor.id() { Some(x) => k.set("parent", x.clone()), None => k.undef("parent") }
    k.set("invented", json!(false));
    let mut ch = Map::new();
    if let Some(y) = year { ch.insert("year".into(), y); }
    ch.insert("kind".into(), json!("writing"));
    ch.insert("note".into(), json!(format!("every picture read as its own word, {} of them for the first consonant of their word as well, and {} set unspoken at a word's end to say what kind of thing it is; the vowels unwritten", nc, nd)));
    ch.insert("analogue".into(), json!("the Egyptian hieroglyphs: logograms with their stroke, the uniliteral signs, the determinatives"));
    k.set("changes", Value::Array(vec![Value::Object(ch)]));
    Stage { k, signs }
}

/// The readings carried to the next stage, whose signs have new ids (the stage changed in place, and returned).
pub fn carry_readings(stage: &mut Map<String, Value>, parent: &Map<String, Value>) {
    let Some(cs) = parent.get("consonantSigns").filter(|v| crate::types::truthy(Some(v))) else { return };
    let sid = js_string(stage.get("id"));
    let re = |x: &Value| json!(format!("{}:{}", sid, rest_of(&js_string(Some(x)))));
    let remap = |v: Option<&Value>| Value::Object(v.and_then(|v| v.as_object()).map(|m| m.iter().map(|(k, x)| (k.clone(), re(x))).collect()).unwrap_or_default());
    stage.insert("consonantSigns".into(), remap(Some(cs)));
    stage.insert("determinatives".into(), remap(parent.get("determinatives").filter(|v| crate::types::truthy(Some(v)))));
    if let Some(m) = parent.get("logoMark").filter(|v| crate::types::truthy(Some(v))) { stage.insert("logoMark".into(), re(m)); }
}
