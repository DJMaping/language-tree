//! Parity for js/engine/phonology/phonemes.js (scripts/engine-parity/export-phonemes.mjs).
use crate::phonology::phonemes::*;
use crate::types::{Ph, Phoneme};
use serde_json::{json, Value};
use std::sync::Arc;

fn ph(v: &Value) -> Phoneme { serde_json::from_value(v.clone()).expect("phoneme") }

pub fn eval(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "alike" => json!(alike(&ph(&a[0]), &ph(&a[1]))),
        "phonemicConsonants" => {
            // entries as {retired?, form}
            let es: Vec<(bool, Vec<Ph>)> = a[0].as_array().unwrap().iter().map(|e| (
                crate::types::truthy(e.get("retired")),
                e["form"].as_array().unwrap().iter().map(|p| Arc::new(ph(p))).collect(),
            )).collect();
            let (cons, allo) = phonemic_consonants_of(es.iter().map(|(r, f)| (*r, f.as_slice())));
            json!({
                "consonants": cons.iter().map(|p| serde_json::to_value(&**p).unwrap()).collect::<Vec<_>>(),
                "allophones": allo.iter().map(|(k, v)| json!([k, {"of": v.of, "places": v.places}])).collect::<Vec<_>>(),
            })
        }
        _ => panic!("phonemes has no {}", f),
    })
}
