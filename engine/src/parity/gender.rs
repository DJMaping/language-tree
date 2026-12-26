//! Parity for js/engine/morphology/gender.js (scripts/engine-parity/export-gender.mjs).
use super::pack::unpack;
use crate::morphology::gender::*;
use crate::types::Entry;
use serde_json::{json, Map, Value};
use std::borrow::Cow;

fn strs(v: &Value) -> Option<Vec<String>> { v.as_array().map(|a| a.iter().map(|x| x.as_str().unwrap().to_string()).collect()) }

/// The exporter's `tail(e)`: key count, last three keys, and gender and class.
fn tail(e: &Entry) -> Map<String, Value> {
    let v = serde_json::to_value(e).unwrap();
    let keys: Vec<&String> = v.as_object().unwrap().keys().collect();
    let mut o = Map::new();
    o.insert("n".into(), json!(keys.len()));
    o.insert("last".into(), json!(keys[keys.len().saturating_sub(3)..].iter().map(|k| k.as_str()).collect::<Vec<_>>().join(",")));
    if let Some(g) = e.get("gender") { o.insert("gender".into(), g.clone()); }
    if let Some(c) = &e.class { o.insert("class".into(), json!(c)); }
    o
}

fn changed<'a>(out: &[Cow<'a, Entry>], f: impl Fn(&Entry) -> Value) -> Value {
    Value::Array(out.iter().enumerate().filter_map(|(i, e)| match e { Cow::Borrowed(_) => None, Cow::Owned(n) => Some(json!([i, f(n)])) }).collect())
}

pub fn eval(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "GENDER_SYSTEMS" => Value::Array(GENDER_SYSTEMS.iter().map(|(k, s)| json!([k, {"label": s.label, "values": s.values}])).collect()),
        "GENDER_LABELS" => Value::Array(GENDER_LABELS.iter().map(|(k, v)| json!([k, v])).collect()),
        "GENDER_RATES" => Value::Array(GENDER_RATES.iter().map(|(k, v)| json!([k, v.iter().map(|(s, p)| json!([s, p])).collect::<Vec<_>>()])).collect()),
        "ANIMATE_GLOSSES" => json!(ANIMATE_GLOSSES),
        "genderValues" => json!(gender_values(a[0].as_str().unwrap(), a[1].as_f64())),
        "nounClassOf" => json!(noun_class_of(a[0].as_str())),
        "genderOfClass" => json!(gender_of_class(a[0].as_str())),
        "genderOfAll" => {
            let es = unpack(&a[0]);
            let by = by_id(&es);
            Value::Array(a[1].as_array().unwrap().iter().map(|c| {
                let (s, v, use_by) = (c[0].as_str().unwrap(), strs(&c[1]), c[2].as_bool().unwrap());
                Value::Array(es.iter().map(|e| json!(gender_of(e, s, if use_by { Some(&by) } else { None }, v.as_deref()))).collect())
            }).collect())
        }
        "assignGenders" => {
            let es = unpack(&a[0]);
            Value::Array(a[1].as_array().unwrap().iter().map(|c| {
                let (s, v, cp) = (c[0].as_str().unwrap(), strs(&c[1]), c[2].as_bool().unwrap());
                match assign_genders(&es, s, v.as_deref(), cp) {
                    None => json!("same"),
                    Some(out) => changed(&out, |n| Value::Object(tail(n))),
                }
            }).collect())
        }
        "pronounGender" => {
            let es = unpack(&a[0]);
            Value::Array(a[1].as_array().unwrap().iter().map(|c| {
                let s = c[0].as_str().unwrap();
                let parts: Vec<&str> = c[1].as_array().unwrap().iter().map(|p| p.as_str().unwrap()).collect();
                let mut rng = crate::rng::derive(&parts);
                let out = pronoun_gender(&es, s, &mut rng);
                let ch = changed(&out, |n| {
                    let mut o = tail(n);
                    o.insert("form".into(), json!(n.form.iter().map(|p| p.ipa.as_str()).collect::<Vec<_>>().join("|")));
                    o.insert("ipa".into(), json!(n.ipa));
                    o.insert("syllables".into(), json!(n.syllables));
                    if let Some(w) = n.get("sameWordAs") { o.insert("sameWordAs".into(), w.clone()); }
                    Value::Object(o)
                });
                json!({"changed": ch, "after": rng.next()})
            }).collect())
        }
        _ => panic!("gender has no {}", f),
    })
}
