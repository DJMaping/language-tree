//! A manual alphabet from the national script.
//!
//! Fingerspelling: a manual alphabet taken from the national script (DJ,
//! 19 Dec 2026).
//!
//! Fingerspelling is the one place a sign language leans on the written form of
//! the language around it. ASL and French Sign Language spell with one hand,
//! one shape for each letter of the Latin alphabet; BSL, Auslan and New Zealand
//! Sign Language spell with two, the signing hand touching the other; Japanese
//! Sign Language has a manual kana syllabary, and signers of both Japanese and
//! Chinese also trace characters in the air or on the palm, since a logography
//! has no letters to spell with. The manual alphabet copies the writing system:
//! an alphabet gets a shape per letter, an abjad (Hebrew, Arabic) per consonant,
//! an abugida a shape per consonant with the vowel shown by a change of the
//! hand, and so on.
//!
//! Andah's national scripts (data/scripts.json, as the script history puts
//! them in 1765) include every one of these kinds, so each language here is
//! spelled from its own script:
//!
//!   alphabet      a manual letter for every sign of the script
//!   abjad         a manual letter for every consonant; the script writes no vowels
//!   abugida       a manual letter per consonant sign, vowels by the palm's turn
//!   hieroglyphic  the uniliteral consonant signs (as in Egyptian) are spelled
//!   logographic   no letters: the character is traced in the air; names are
//!                 spelled on a small manual set of the spoken language's sounds
//!
//! Whether the alphabet uses one hand or two is a matter of descent, passed
//! down the school lineage with the first teachers (ASL and LSF share it, as do
//! BSL and Auslan), so the builder gives it as `handed`. Letters are shared out
//! by frequency: the commonest letters get the commonest, easiest handshapes.
use super::params::{blank_form, handshapes, repair_battison};
use super::{is, js_eq, key_of, nv};
use crate::js::JsStr;
use crate::jsmath;
use crate::rng::Rng;
use crate::fx::IndexMap;
use serde_json::{json, Map, Value};

fn hand_order(rng: &mut Rng) -> Vec<String> {
    let mut pool: Vec<String> = handshapes().keys().cloned().collect();
    let mut out = vec![];
    while !pool.is_empty() {
        let pick = rng.pick_weighted(&pool, |id| jsmath::pow(nv(&handshapes()[id.as_str()], "w"), 1.4)).unwrap().clone();
        let i = pool.iter().position(|x| *x == pick).unwrap();
        pool.remove(i);
        out.push(pick);
    }
    out
}

/// `buildFingerspelling({lang, seed, script, handed = 'one', freq = {}})`. `handed` None is undefined (the default).
pub fn build_fingerspelling(lang: &str, seed: &dyn JsStr, script: &Value, handed: Option<&Value>, freq: Option<&Value>) -> Value {
    let one = json!("one");
    let handed = handed.unwrap_or(&one);
    let empty = json!({});
    let freq = freq.unwrap_or(&empty);
    let mut rng = crate::derive!(seed.js_str(), "sign", lang, "fingerspell");
    let ty = script.get("type");
    let ty_is = |s: &str| ty.and_then(|t| t.as_str()) == Some(s);
    let mut letters: Vec<Value> = script["letters"].as_array().expect("script.letters").clone();
    let mut notes: Vec<&str> = vec![];
    if ty_is("logographic") { notes.push("The script has no letters. Signers trace the character in the air or on the palm; names and new words are spelled on a small manual set of the spoken language\u{2019}s consonants."); }
    if ty_is("abjad") { notes.push("The script writes consonants only, so the manual alphabet does too; a vowel is not spelled unless a word needs it for sense."); }
    if ty_is("hieroglyphic") { notes.push("Only the uniliteral consonant signs of the script are spelled; every other sign is signed as a whole word (the script\u{2019}s determinatives become the sign\u{2019}s classifier)."); }
    if ty_is("abugida") { notes.push("Each consonant is spelled with its own handshape; the vowel after it is shown by turning the palm, the inherent vowel being the unturned hand."); }
    let fq = |l: &Value| {
        let v = l.get("key").map(key_of).and_then(|k| freq.get(&k).cloned());
        if crate::types::truthy(v.as_ref()) { v.unwrap().as_f64().unwrap_or(f64::NAN) } else { 0.0 }
    };
    letters.sort_by(|a, b| crate::js::ord(fq(b) - fq(a)));
    let order = hand_order(&mut rng);
    let mut forms: IndexMap<String, Value> = IndexMap::default();
    let fkey = |l: &Value| l.get("key").map_or("\u{0}undefined".to_string(), crate::js::stringify);
    if handed.as_str() == Some("two") && !ty_is("logographic") {
        let (mut vi, mut ci) = (0usize, 0usize);
        for l in &letters {
            let mut f = blank_form();
            f["two"] = json!("base"); f["ndhs"] = json!("B"); f["pr"] = json!("b"); f["fg"] = json!("f");
            if is(l, "kind", "V") && vi < 5 {
                vi += 1;
                f["hs"] = json!("1"); f["ndhs"] = json!("5"); f["loc"] = json!(format!("Ft{}", vi)); f["con"] = json!("touch"); f["fg"] = json!("f");
            } else {
                f["hs"] = json!(order[ci % order.len()]); f["loc"] = json!("Hp");
                f["con"] = json!(if ci % 3 == 0 { "touch" } else if ci % 3 == 1 { "tap" } else { "brush" });
                f["mov"] = json!(if ci % 3 == 2 { "across" } else { "hold" }); f["size"] = json!("s");
                ci += 1;
            }
            repair_battison(&mut f);
            forms.insert(fkey(l), f);
        }
    } else {
        let rounds = super::data()["ROUNDS"].as_array().unwrap();
        for (i, l) in letters.iter().enumerate() {
            let mut f = blank_form();
            let r = &rounds[jsmath::min((rounds.len() - 1) as f64, (i as f64 / order.len() as f64).floor()) as usize];
            f["hs"] = json!(order[i % order.len()]); f["pr"] = r["pr"].clone(); f["fg"] = r["fg"].clone(); f["loc"] = json!("N"); f["mov"] = json!("hold");
            forms.insert(fkey(l), f);
        }
    }
    let out: Vec<Value> = letters.iter().map(|l| {
        let mut o = Map::new();
        if let Some(k) = l.get("key") { o.insert("key".into(), k.clone()); }
        if let Some(k) = l.get("kind") { o.insert("kind".into(), k.clone()); }
        o.insert("glyph".into(), l.get("glyph").cloned().unwrap_or(Value::Null));
        o.insert("form".into(), forms[&fkey(l)].clone());
        Value::Object(o)
    }).collect();
    let mut result = Map::new();
    if let Some(t) = ty { result.insert("type".into(), t.clone()); }
    result.insert("handed".into(), if ty_is("logographic") { json!("one") } else { handed.clone() });
    result.insert("letters".into(), Value::Array(out));
    result.insert("tracing".into(), json!(ty_is("logographic")));
    result.insert("notes".into(), json!(notes));
    let marks = script.get("vowelMarks").and_then(|m| m.as_array()).filter(|m| !m.is_empty());
    if let (true, Some(marks)) = (ty_is("abugida"), marks) {
        let dirs = super::data()["VOWEL_MOD_DIRS"].as_array().unwrap();
        result.insert("vowelMods".into(), Value::Array(marks.iter().enumerate().map(|(i, m)| {
            let mut o = Map::new();
            if let Some(k) = m.get("key") { o.insert("key".into(), k.clone()); }
            o.insert("palm".into(), dirs[(i + 1) % dirs.len()].clone());
            Value::Object(o)
        }).collect()));
        result.insert("inherent".into(), script.get("inherent").cloned().unwrap_or(Value::Null));
    }
    Value::Object(result)
}

/// `letterHand(fs, key)`
pub fn letter_hand(fs: Option<&Value>, key: &Value) -> Option<Value> {
    let l = fs?["letters"].as_array()?.iter().find(|x| js_eq(x.get("key"), Some(key)))?;
    Some(l["form"].get("hs").cloned().unwrap_or(Value::Null))
}
