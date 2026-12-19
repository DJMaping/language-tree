//! Parity for js/engine/lexicon/idioms.js (scripts/engine-parity/export-idioms.mjs).
use super::lexutil::*;
use crate::lexicon::idioms::*;
use serde_json::{json, Value};

pub fn eval(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "table:SEATS" => json!(SEATS),
        "table:SAYINGS" => Value::Array(SAYINGS.iter().map(|(m, pics)| {
            let mut row = vec![json!(m)];
            row.extend(pics.iter().map(|p| json!(p)));
            Value::Array(row)
        }).collect()),
        "sayingsOf" => {
            let e = entries(&a[0]);
            Value::Array(a[1].as_array().unwrap().iter().map(|r| {
                let s = &r["syntax"];
                let (seat, sayings) = sayings_of(&e, s.get("adjective").and_then(|v| v.as_str()), s.get("order").and_then(|v| v.as_str()),
                    r["familyKey"].as_str().unwrap(), r["langKey"].as_str().unwrap());
                let idx = |w: &crate::types::Entry| e.iter().position(|x| std::ptr::eq(x, w)).unwrap();
                json!({ "seat": seat, "sayings": sayings.iter().map(|s| json!({ "meaning": s.meaning, "literal": s.literal, "words": [idx(s.words[0]), idx(s.words[1])], "seat": s.seat })).collect::<Vec<_>>() })
            }).collect())
        }
        _ => panic!("idioms has no {}", f),
    })
}
