//! Parity for js/engine/contact/pidgin.js (scripts/engine-parity/export-pidgin.mjs).
use crate::contact::pidgin::*;
use serde_json::{json, Value};

pub fn eval(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "table:CONCEPTS" => json!(CONCEPTS),
        "table:GROUPS" => Value::Array(GROUPS.iter().map(|g| json!({"id": g.id, "senses": g.senses, "note": g.note})).collect()),
        "quality" => Value::Array(a[0].as_array().unwrap().iter().map(|x| json!(quality(x.as_str().unwrap()))).collect()),
        "romanise" => Value::Array(a[0].as_array().unwrap().iter().map(|x| {
            let segs: Vec<String> = x.as_array().unwrap().iter().map(|s| s.as_str().unwrap().to_string()).collect();
            json!(romanise(&segs))
        }).collect()),
        "makePidgin" => make_pidgin(&a[0]),
        _ => panic!("pidgin has no {}", f),
    })
}
