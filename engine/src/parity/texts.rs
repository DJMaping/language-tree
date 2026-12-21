//! Parity for js/engine/text/texts.js (scripts/engine-parity/export-texts.mjs).
use crate::js::JsStr;
use crate::text::texts::*;
use crate::fx::IndexMap;
use serde_json::{json, Value};

pub fn eval(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "TEXTS" => Value::Array(TEXTS.iter().map(|t| json!({"id": t.id, "name": t.name, "title": t.title, "paragraphs": t.paragraphs})).collect()),
        "fillText" => {
            let t = &a[0];
            let s = |k: &str| t[k].as_str().unwrap().to_string();
            let paras: Vec<String> = t["paragraphs"].as_array().unwrap().iter().map(|p| p.as_str().unwrap().to_string()).collect();
            // `names[k] ?? m`: null keeps the placeholder; anything else is String(value)
            let names: IndexMap<String, Option<String>> = a[1].as_object().unwrap().iter()
                .map(|(k, v)| (k.clone(), if v.is_null() { None } else { Some(v.js_str()) })).collect();
            let r = fill_text_of(&s("name"), &s("title"), &paras, &names);
            json!({"title": r.title, "paragraphs": r.paragraphs})
        }
        _ => panic!("texts has no {}", f),
    })
}
