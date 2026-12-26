//! Parity for js/engine/text/english.js (scripts/engine-parity/export-english.mjs).
use crate::text::english::*;
use serde_json::{json, Value};

fn table(t: &[(&str, &str)]) -> Value { Value::Array(t.iter().map(|(k, v)| json!([k, v])).collect()) }

pub fn eval(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "SENSES" => table(SENSES),
        "MORE_SYNONYMS" => table(MORE_SYNONYMS),
        "ADJ_SENSES" => table(ADJ_SENSES),
        "NOUN_SENSES" => table(NOUN_SENSES),
        "VERB_SENSES" => table(VERB_SENSES),
        "SUFFIXES" => Value::Array(SUFFIXES.iter().map(|r| {
            let mut o = json!({"source": r.source(), "flags": "", "affix": r.affix, "from": r.from, "to": r.to});
            if let Some(m) = r.min_stem { o["minStem"] = json!(m); }
            o
        }).collect()),
        "suffix" => {
            let rule = &SUFFIXES[a[0].as_f64().unwrap() as usize];
            Value::Array(a[1].as_array().unwrap().iter().map(|w| {
                let w = w.as_str().unwrap();
                let stem = rule.strip(w);
                json!([rule.test(w), stem, rule.bases(&stem), rule.bases(w)])
            }).collect())
        }
        _ => panic!("english has no {}", f),
    })
}
