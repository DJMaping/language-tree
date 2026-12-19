//! Parity for js/engine/text/phrasebook.js (scripts/engine-parity/export-phrasebook.mjs).
use crate::text::phrasebook::*;
use serde_json::{json, Value};

pub fn eval(f: &str, _a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "PHRASEBOOK" => Value::Array(PHRASEBOOK.iter().map(|s| json!({"id": s.id, "title": s.title, "phrases": s.phrases})).collect()),
        "CONVERSATIONS" => Value::Array(CONVERSATIONS.iter().map(|c| json!({
            "id": c.id, "title": c.title, "who": c.who,
            "lines": c.lines.iter().map(|(w, t)| json!([*w as f64, t])).collect::<Vec<_>>(),
        })).collect()),
        "PHRASEBOOK_NUMBERS" => json!(PHRASEBOOK_NUMBERS),
        _ => panic!("phrasebook has no {}", f),
    })
}
