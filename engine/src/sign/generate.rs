//! Every sign language of a lineage as it stood in a year (`buildSignLanguages`),
//! with `statsOf` and `compare`.
//!
//! A sign language from its lineage (DJ, 19 Dec 2026): lexicon, fingerspelling,
//! grammar and a measure of how far it has worn.
//!
//! `buildSignLanguages(input)` takes the lineage spec (languages.js), the
//! spoken-language words for mouthings (only mouthings and initialised signs
//! ever read speech), each national script in outline, and returns every
//! language's signs as they stood in `year`, each with its notation, plain
//! description, motivation, measured iconicity, age, cognate id and history.
//!
//! Everything is a pure function of the input and one seed; a language's
//! streams are derived from its own id (rng.js derive), so editing one
//! language's dials never moves another's signs.
use super::change::{borrow_signs, default_dials, evolve_lexicon, initialise_signs, Ctx};
use super::concepts::{concept_keys, concepts};
use super::fingerspell::{build_fingerspelling, letter_hand};
use super::grammar::{classifier_table, example_clauses, fresh_grammar, inherit_grammar};
use super::lexicon::{coin_sign, found_lexicon, iconicity, inherit};
use super::params::{battison_faults, describe, form_difference, ham, hand_distance, stokoe, unmarked};
use super::{fixed, js_eq, key_of, num, nv, sv, tv};
use crate::js::{len16, JsStr};
use crate::jsmath;
use serde_json::{json, Map, Value};
use std::cell::RefCell;
use crate::fx::HashMap;

/// `SIGN_SOURCES`
pub fn sign_sources() -> &'static Value { &super::data()["SIGN_SOURCES"] }

fn strip(s: &str, chars: &[(char, char)], single: &[char]) -> String {
    s.chars().filter(|c| !chars.iter().any(|(a, b)| c >= a && c <= b) && !single.contains(c)).collect()
}

/// mouthShape(ipa, old): tones and length stripped, the first 3 (old) or 7 letters.
pub fn mouth_shape(ipa: &Value, old: bool) -> String {
    let s = if crate::types::truthy(Some(ipa)) { super::tpl(Some(ipa)) } else { String::new() };
    let s = strip(&s, &[('\u{02e5}', '\u{02e9}')], &['\u{02d0}', '\u{02d1}', '\u{0361}', '\u{035c}']);
    let s = strip(&s, &[], &['\u{02c8}', '\u{02cc}', '.', '\u{02bc}', '\u{02b7}']);
    s.chars().take(if old { 3 } else { 7 }).collect()
}

/// `obj[k]` the JS way: a key that is `String(k)`; None where the object lacks it (or is not one).
fn at<'a>(o: Option<&'a Value>, k: &Value) -> Option<&'a Value> { o?.as_object()?.get(&key_of(k)) }
/// `o[k] = v`, where an undefined `v` (None) is a key JSON leaves out.
fn put(o: &mut Map<String, Value>, k: &str, v: Option<Value>) {
    match v { Some(v) => { o.insert(k.into(), v); } None => { o.shift_remove(k); } }
}

struct Build<'a> {
    spec: &'a Map<String, Value>,
    by_id: HashMap<String, &'a Value>,
    seed: &'a Value,
    year: f64,
    spoken: &'a Value,
    fingerspelling: Map<String, Value>,
    raw: RefCell<HashMap<String, Map<String, Value>>>,
    fin: RefCell<HashMap<String, Map<String, Value>>>,
    grammars: RefCell<HashMap<String, Value>>,
}

fn freq_of(k: &str) -> f64 { nv(concepts().iter().find(|c| c["key"].as_str() == Some(k)).expect("concept"), "freq") }

impl<'a> Build<'a> {
    fn spec_of(&self, id: &str) -> &'a Value { self.spec.get(id).unwrap_or_else(|| panic!("SPEC[{}]", id)) }
    fn dials_of(&self, id: &str) -> Value {
        let mut d = default_dials().clone();
        if let Some(o) = self.spec_of(id).get("dials").filter(|v| crate::types::truthy(Some(v))).and_then(|v| v.as_object()) {
            for (k, v) in o { d.insert(k.clone(), v.clone()); }
        }
        Value::Object(d)
    }
    fn inventory_of(&self, id: &str) -> Option<Vec<String>> {
        let v = self.spec_of(id).get("village")?.get("inventory")?;
        if v.is_null() { return None; }
        Some(v.as_array()?.iter().map(|x| key_of(x)).collect())
    }
    fn spoken_word(&self, n: &Value, k: &str) -> Option<&'a Value> {
        at(at(Some(self.spoken), n.get("spoken").unwrap_or(&Value::Null)), &json!(k)).filter(|v| !v.is_null())
    }
    fn first_letter_key(&self, n_id: &str, k: &str) -> Option<String> {
        let n = self.by_id.get(n_id)?;
        let w = self.spoken_word(n, k).filter(|w| crate::types::truthy(Some(w)))?;
        let fs = self.fingerspelling.get(n_id)?;
        let stripped = strip(&super::tpl(Some(w)), &[('\u{02e5}', '\u{02e9}')], &['\u{02d0}', '\u{02d1}', '\u{02c8}', '\u{02cc}', '.']);
        let mut keys: Vec<String> = fs["letters"].as_array().unwrap().iter().map(|l| super::tpl(l.get("key"))).collect();
        keys.sort_by(|a, b| crate::js::ord(len16(b) as f64 - len16(a) as f64));
        keys.into_iter().find(|key| stripped.starts_with(key.as_str()))
    }

    fn raw_lexicon(&self, id: &str, y: f64) -> Map<String, Value> {
        let key = format!("{}@{}", id, y.js_str());
        if let Some(l) = self.raw.borrow().get(&key) { return l.clone(); }
        let o = &self.spec_of(id)["origin"];
        let concepts = concept_keys();
        let oy = nv(o, "year");
        let seed = self.seed.js_str();
        let (lex, from) = match sv(o, "type") {
            "founded" => (found_lexicon(&concepts, &seed, id, oy, self.inventory_of(id).as_deref()), oy),
            "descends" => {
                let pfrom = sv(o, "from").to_string();
                let parent = self.raw_lexicon(&pfrom, oy);
                let mut lex = Map::new();
                for k in &concepts {
                    let mut r = crate::derive!(seed, "sign", id, "split", *k);
                    let s = if r.bool(nv(o, "local")) {
                        let mut r2 = crate::derive!(seed, "sign", id, "split-coin", *k);
                        coin_sign(k, &mut r2, oy, id, None, parent[*k]["motive"]["idx"].as_f64(), None)
                    } else { inherit(&parent[*k], Some(&pfrom)) };
                    lex.insert(k.to_string(), s);
                }
                (lex, oy)
            }
            _ => {
                let parts: Vec<(Value, Map<String, Value>)> = o["from"].as_array().unwrap().iter().map(|s| (s.clone(), self.raw_lexicon(sv(s, "id"), oy))).collect();
                let mut lex = Map::new();
                for k in &concepts {
                    let mut r = crate::derive!(seed, "sign", id, "merge", *k);
                    if r.bool(nv(o, "local")) {
                        let mut r2 = crate::derive!(seed, "sign", id, "merge-coin", *k);
                        lex.insert(k.to_string(), coin_sign(k, &mut r2, oy, id, None, None, None));
                        continue;
                    }
                    let koine = tv(o, "koine");
                    let pick = r.pick_weighted(&parts, |(p, l)| nv(p, "weight") * if koine { jsmath::pow(0.15 + iconicity(&l[*k]), 3.0) } else { 1.0 }).unwrap();
                    let pid = sv(&pick.0, "id");
                    let mut s = inherit(&pick.1[*k], Some(pid));
                    s["from"] = json!(pid);
                    lex.insert(k.to_string(), s);
                }
                (lex, oy)
            }
        };
        let out = if y > from {
            let dials = self.dials_of(id);
            let inv = self.inventory_of(id);
            let ctx = Ctx { lang: id, seed: &seed, dials: &dials, freq_of: &freq_of, inventory: inv.as_deref() };
            evolve_lexicon(&lex, from, y, &ctx)
        } else { lex };
        self.raw.borrow_mut().insert(key, out.clone());
        out
    }

    fn lexicon_of(&self, id: &str) -> Map<String, Value> {
        if let Some(l) = self.fin.borrow().get(id) { return l.clone(); }
        let sp = self.spec_of(id);
        let n = self.by_id.get(id).copied();
        let seed = self.seed.js_str();
        let mut lex = self.raw_lexicon(id, self.year);
        if nv(sp, "initialise") > 0.0 && self.fingerspelling.contains_key(id) {
            let fs = self.fingerspelling.get(id);
            let lh = |k: &str| -> Option<String> {
                let key = self.first_letter_key(id, k)?;
                letter_hand(fs, &json!(key)).map(|v| super::tpl(Some(&v)))
            };
            lex = initialise_signs(&lex, nv(sp, "initialise"), self.year - 30.0, &seed, id, &lh);
        }
        if nv(sp, "lastnuInfluence") > 0.0 && id != "lastnu-sl" {
            let donor = self.lexicon_of("lastnu-sl");
            lex = borrow_signs(&lex, &donor, nv(sp, "lastnuInfluence"), "lastnu-sl", &seed, id);
        }
        let n = n.expect("nation");
        if tv(n, "spoken") && nv(sp, "mouthing") > 0.0 {
            let keys: Vec<String> = lex.keys().cloned().collect();
            for k in keys {
                let w = match self.spoken_word(n, &k) { Some(w) if crate::types::truthy(Some(w)) => w, _ => continue };
                let s = &lex[&k];
                if tv(&s["form"]["nm"], "mouthing") || !super::is(&s["form"]["nm"], "mouth", "none") { continue; }
                let mut rr = crate::derive!(seed, "sign", id, "mouthing", k.as_str());
                let age = self.year - nv(s, "coinedYear");
                if rr.bool(nv(sp, "mouthing") * if age > 150.0 { 0.6 } else { 1.0 }) {
                    let s = &mut lex[&k];
                    s["form"]["nm"]["mouthing"] = json!(mouth_shape(w, age > 150.0));
                    s["mouthingFrom"] = w.clone();
                }
            }
        }
        if let Some(inv) = self.inventory_of(id) {
            let keys: Vec<String> = lex.keys().cloned().collect();
            for k in keys {
                let mut rr = crate::derive!(seed, "sign", id, "variants", k.as_str());
                let hs = super::tpl(lex[&k]["form"].get("hs"));
                let near: Vec<String> = inv.iter().filter(|h| **h != hs && hand_distance(h, &hs) <= 3.0).cloned().collect();
                let v = if near.is_empty() { vec![] } else {
                    let n = rr.int(0, 2);
                    rr.sample(&near, n as f64).into_iter().map(|h| json!({"hs": h})).collect()
                };
                lex[&k]["variants"] = Value::Array(v);
            }
        }
        self.fin.borrow_mut().insert(id.to_string(), lex.clone());
        lex
    }

    fn grammar_of(&self, id: &str) -> Value {
        if let Some(g) = self.grammars.borrow().get(id) { return g.clone(); }
        let sp = self.spec_of(id);
        let o = &sp["origin"];
        let seed = self.seed.js_str();
        let g = if sv(o, "type") == "founded" {
            fresh_grammar(id, &seed, sp.get("village").map_or(false, |v| !v.is_null()))
        } else {
            let main = if sv(o, "type") == "descends" { sv(o, "from").to_string() } else {
                let from = o["from"].as_array().unwrap();
                let mut a = &from[0];
                for b in &from[1..] { if nv(b, "weight") > nv(a, "weight") { a = b; } }
                sv(a, "id").to_string()
            };
            let parent = self.grammar_of(&main);
            inherit_grammar(&parent, id, &seed, self.year - nv(o, "year"))
        };
        self.grammars.borrow_mut().insert(id.to_string(), g.clone());
        g
    }
}

/// `buildSignLanguages(input)`: `{spec, nations, seed, year, spoken, scripts, freq, facts}`.
pub fn build_sign_languages(input: &Value) -> Value {
    let empty = json!({});
    let or_empty = |k: &str| input.get(k).unwrap_or(&empty);
    let spec = input["spec"].as_object().expect("spec");
    let nations = input["nations"].as_array().expect("nations");
    let seed = &input["seed"];
    let year = nv(input, "year");
    let (spoken, scripts, freq, facts) = (or_empty("spoken"), or_empty("scripts"), or_empty("freq"), or_empty("facts"));
    let concepts_k = concept_keys();
    let mut b = Build {
        spec, by_id: nations.iter().map(|n| (key_of(&n["id"]), n)).collect(), seed, year, spoken,
        fingerspelling: Map::new(), raw: RefCell::new(HashMap::default()), fin: RefCell::new(HashMap::default()), grammars: RefCell::new(HashMap::default()),
    };
    for n in nations {
        let id = key_of(&n["id"]);
        let sp = b.spec_of(&id);
        let spoken_k = n.get("spoken").unwrap_or(&Value::Null);
        let script = at(Some(scripts), spoken_k).filter(|s| crate::types::truthy(Some(s)));
        if super::is(n, "kind", "village") || script.is_none() { continue; }
        let fq = at(Some(freq), spoken_k).filter(|f| crate::types::truthy(Some(f)));
        let fs = build_fingerspelling(&id, &seed.js_str(), script.unwrap(), sp.get("handed"), Some(fq.unwrap_or(&empty)));
        b.fingerspelling.insert(id, fs);
    }

    let gloss: Map<String, Value> = concepts().iter().map(|c| (key_of(&c["key"]), c["gloss"].clone())).collect();
    let mut languages = Map::new();
    for n in nations {
        let id = key_of(&n["id"]);
        if tv(b.spec_of(&id), "hidden") { continue; }
        let sp = b.spec_of(&id);
        let lex = b.lexicon_of(&id);
        let mut signs = Map::new();
        for k in &concepts_k {
            let s = &lex[*k];
            let mut o = Map::new();
            o.insert("concept".into(), json!(k));
            o.insert("gloss".into(), gloss[*k].clone());
            o.insert("form".into(), s["form"].clone());
            o.insert("ham".into(), json!(ham(&s["form"])));
            o.insert("stokoe".into(), json!(stokoe(&s["form"])));
            o.insert("description".into(), json!(describe(&s["form"])));
            put(&mut o, "motive", s.get("motive").cloned());
            o.insert("iconicity".into(), num(iconicity(s)));
            put(&mut o, "ideal", s.get("ideal").cloned());
            o.insert("idealHam".into(), json!(ham(&s["ideal"])));
            put(&mut o, "coinedYear", s.get("coinedYear").cloned());
            o.insert("age".into(), num(year - nv(s, "coinedYear")));
            put(&mut o, "cog", s.get("cog").cloned());
            put(&mut o, "origin", s.get("origin").cloned());
            put(&mut o, "from", s.get("from").cloned());
            o.insert("via".into(), s.get("via").cloned().unwrap_or(Value::Null));
            o.insert("replaced".into(), s.get("replaced").cloned().unwrap_or(Value::Null));
            o.insert("initialised".into(), json!(tv(s, "initialised")));
            put(&mut o, "history", s.get("history").cloned());
            let sw = if tv(n, "spoken") { b.spoken_word(n, k).cloned().unwrap_or(Value::Null) } else { Value::Null };
            o.insert("spoken".into(), sw);
            put(&mut o, "variants", s.get("variants").filter(|v| !v.is_null()).cloned());
            o.insert("faults".into(), json!(battison_faults(&s["form"])));
            signs.insert(k.to_string(), Value::Object(o));
        }
        let g = b.grammar_of(&id);
        let mut l = Map::new();
        put(&mut l, "id", n.get("id").cloned());
        put(&mut l, "name", n.get("name").cloned());
        put(&mut l, "kind", n.get("kind").cloned());
        put(&mut l, "nation", n.get("nation").cloned());
        put(&mut l, "spokenLanguage", n.get("spoken").cloned());
        if let Some(f) = facts.get(&id).and_then(|f| f.as_object()) { for (k, v) in f { l.insert(k.clone(), v.clone()); } }
        put(&mut l, "origin", sp.get("origin").cloned());
        l.insert("schools".into(), sp.get("schools").filter(|v| crate::types::truthy(Some(v))).cloned().unwrap_or(json!([])));
        l.insert("events".into(), sp.get("events").filter(|v| crate::types::truthy(Some(v))).cloned().unwrap_or(json!([])));
        put(&mut l, "handed", sp.get("handed").cloned());
        l.insert("dials".into(), b.dials_of(&id));
        l.insert("village".into(), sp.get("village").cloned().unwrap_or(Value::Null));
        put(&mut l, "mouthingRate", sp.get("mouthing").cloned());
        l.insert("lastnuInfluence".into(), sp.get("lastnuInfluence").filter(|v| !v.is_null()).cloned().unwrap_or(json!(0)));
        let signs_v: Vec<Value> = signs.values().cloned().collect();
        l.insert("lexicon".into(), Value::Object(signs));
        l.insert("fingerspelling".into(), b.fingerspelling.get(&id).cloned().unwrap_or(Value::Null));
        l.insert("grammar".into(), g.clone());
        l.insert("classifiers".into(), Value::Array(classifier_table(&g)));
        l.insert("examples".into(), Value::Array(example_clauses(&g, &gloss)));
        l.insert("stats".into(), stats_of(&signs_v));
        languages.insert(id, Value::Object(l));
    }
    let comparison = compare(&languages, nations, &concepts_k);
    b.fingerspelling = Map::new();
    let mut out = Map::new();
    out.insert("year".into(), input.get("year").cloned().unwrap_or(Value::Null));
    out.insert("seed".into(), seed.clone());
    out.insert("languages".into(), Value::Object(languages));
    out.insert("comparison".into(), comparison);
    out.insert("sources".into(), sign_sources().clone());
    Value::Object(out)
}

fn loc_face_or_neutral() -> Vec<&'static str> { super::data()["LOC_FACE_OR_NEUTRAL"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect() }

/// `statsOf(signs)`
pub fn stats_of(signs: &[Value]) -> Value {
    let n = signs.len() as f64;
    let forms: Vec<&Value> = signs.iter().map(|s| &s["form"]).collect();
    let mean = |xs: Vec<f64>| if xs.is_empty() { 0.0 } else { fixed(xs.iter().fold(0.0, |a, b| a + b) / xs.len() as f64, 3) };
    let share = |c: usize| fixed(c as f64 / n, 3);
    let um = unmarked();
    let face = loc_face_or_neutral();
    json!({
        "signs": signs.len(),
        "iconicity": num(mean(signs.iter().map(|s| nv(s, "iconicity")).collect())),
        "twoHanded": num(share(forms.iter().filter(|f| tv(f, "two")).count())),
        "unmarkedHandshapes": num(share(forms.iter().filter(|f| f["hs"].as_str().map_or(false, |h| um.contains(&h))).count())),
        "faceOrNeutral": num(share(forms.iter().filter(|f| f["loc"].as_str().map_or(false, |l| face.contains(&l))).count())),
        "compounds": forms.iter().filter(|f| tv(f, "then")).count(),
        "mouthed": signs.iter().filter(|s| tv(&s["form"]["nm"], "mouthing")).count(),
        "borrowed": signs.iter().filter(|s| super::is(s, "origin", "borrowed")).count(),
        "initialised": signs.iter().filter(|s| tv(s, "initialised")).count(),
        "battisonFaults": signs.iter().filter(|s| s["faults"].as_array().map_or(false, |f| !f.is_empty())).count(),
        "meanAge": num(jsmath::round(mean(signs.iter().map(|s| nv(s, "age")).collect()))),
    })
}

/// `compare(languages, nations, concepts)`
pub fn compare(languages: &Map<String, Value>, nations: &[Value], concepts_k: &[&str]) -> Value {
    let ids: Vec<String> = nations.iter().map(|n| key_of(&n["id"])).filter(|id| languages.get(id).map_or(false, |l| crate::types::truthy(Some(l)))).collect();
    let len = concepts_k.len() as f64;
    let (mut cognate, mut similar) = (Map::new(), Map::new());
    for a in &ids {
        let (mut ca, mut sa) = (Map::new(), Map::new());
        for b in &ids {
            let (mut c, mut sim) = (0.0, 0.0);
            for k in concepts_k {
                let (x, y) = (&languages[a]["lexicon"][*k], &languages[b]["lexicon"][*k]);
                if js_eq(x.get("cog"), y.get("cog")) { c += 1.0; }
                let diff = form_difference(&x["form"], &y["form"]).into_iter().filter(|d| *d != "non-manual").count();
                if diff <= 1 { sim += 1.0; }
            }
            ca.insert(b.clone(), num(fixed(c / len, 3)));
            sa.insert(b.clone(), num(fixed(sim / len, 3)));
        }
        cognate.insert(a.clone(), Value::Object(ca));
        similar.insert(a.clone(), Value::Object(sa));
    }
    let bins = [(0.0, 50.0), (50.0, 100.0), (100.0, 200.0), (200.0, 300.0), (300.0, 1e9)];
    let by_age: Vec<Value> = bins.iter().map(|&(lo, hi)| {
        let mut xs = vec![];
        for id in &ids { for k in concepts_k { let s = &languages[id]["lexicon"][*k]; let age = nv(s, "age"); if age >= lo && age < hi { xs.push(nv(s, "iconicity")); } } }
        let ic = if xs.is_empty() { Value::Null } else { num(fixed(xs.iter().fold(0.0, |a, b| a + b) / xs.len() as f64, 3)) };
        json!({"from": num(lo), "to": if hi > 1e8 { Value::Null } else { num(hi) }, "n": xs.len(), "iconicity": ic})
    }).collect();
    let rows: Vec<Value> = concepts_k.iter().map(|k| {
        let gloss = concepts().iter().find(|c| c["key"].as_str() == Some(*k)).unwrap()["gloss"].clone();
        let cells: Map<String, Value> = ids.iter().map(|id| {
            let s = &languages[id]["lexicon"][*k];
            let mut o = Map::new();
            for f in ["ham", "stokoe", "cog", "iconicity", "spoken", "origin"] { if let Some(v) = s.get(f) { o.insert(f.into(), v.clone()); } }
            (id.clone(), Value::Object(o))
        }).collect();
        json!({"concept": k, "gloss": gloss, "cells": cells})
    }).collect();
    json!({"ids": ids, "concepts": concepts_k, "cognate": cognate, "similar": similar, "byAge": by_age, "rows": rows})
}
