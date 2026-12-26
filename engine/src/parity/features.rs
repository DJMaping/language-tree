//! Parity for js/engine/features.js (scripts/engine-parity/export-features.mjs).
use crate::features::*;
use crate::types::{ConsF, Phoneme, VowF};
use serde_json::{json, Value};
use std::sync::Arc;

fn ph(v: &Value) -> Option<Phoneme> { if v.is_null() { None } else { Some(serde_json::from_value(v.clone()).expect("phoneme")) } }
fn out(p: &Phoneme) -> Value { serde_json::to_value(p).unwrap() }

/// `{...DEFAULT, ...spec}` then read into the typed features.
fn merged<T: serde::Serialize + serde::de::DeserializeOwned + Default>(spec: &Value) -> T {
    let mut base = serde_json::to_value(T::default()).unwrap();
    for (k, v) in spec.as_object().unwrap() { base[k] = v.clone(); }
    serde_json::from_value(base).expect("spec")
}

pub fn eval(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "consonant" => out(&consonant(merged::<ConsF>(&a[0]))),
        "vowel" => out(&vowel(merged::<VowF>(&a[0]))),
        "fromIpa" => from_ipa(a[0].as_str().unwrap()).map_or(Value::Null, |p| out(&p)),
        "parseWord" => Value::Array(parse_word(a[0].as_str().unwrap())?.iter().map(out).collect()),
        "wordToIpaStressed" | "wordToIpa" => {
            let w: Vec<_> = a[0].as_array().unwrap().iter().map(|x| Arc::new(ph(x).unwrap())).collect();
            json!(if f == "wordToIpa" { word_to_ipa(&w) } else { word_to_ipa_stressed(&w) })
        }
        "describe" => json!(describe(ph(&a[0]).as_ref())),
        "sonorityOf" => json!(sonority_of(ph(&a[0]).as_ref())),
        "matches" => json!(matches(ph(&a[0]).as_ref(), &a[1])),
        "inClass" => json!(in_class(&ph(&a[0]).unwrap(), a[1].as_str().unwrap())?),
        "applyDelta" => out(&apply_delta(&ph(&a[0]).unwrap(), Some(&a[1]))),
        _ => panic!("features has no {}", f),
    })
}
