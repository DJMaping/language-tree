//! Parity for js/engine/lexicon/doublets.js and learned.js (scripts/engine-parity/export-doublets.mjs).
use super::lexutil::*;
use crate::lexicon::doublets::*;
use crate::lexicon::learned::*;
use crate::types::{Entry, History};
use crate::fx::IndexMap;
use serde_json::{json, Value};

fn entry(v: &Value) -> Entry { serde_json::from_value(v.clone()).expect("entry") }

pub fn doublets(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "findDoublets" => {
            let e = entries(&a[0]);
            let h: Option<IndexMap<String, History>> = a[1].as_array().map(|pairs| pairs.iter()
                .map(|p| (p[0].as_str().unwrap().to_string(), serde_json::from_value(p[1].clone()).expect("history"))).collect());
            let born = a[2].clone();
            let born_of = |id: &Value| -> Option<f64> { born.get(crate::js::JsStr::js_str(id)).and_then(|v| v.as_f64()) };
            Value::Array(find_doublets(&e, h.as_ref(), if a[2].is_null() { None } else { Some(&born_of) }))
        }
        "describeDoublet" => json!(describe_doublet(&a[0])),
        "formatDoublets" => {
            let limit = a.get(1).and_then(|o| o.get("limit")).and_then(|v| v.as_f64()).unwrap_or(12.0);
            json!(format_doublets(a[0].as_array().unwrap(), limit))
        }
        "sourceRootOf" => json!(source_root_of(&entry(&a[0]))),
        "routeOf" => route_of(&entry(&a[0])),
        _ => panic!("doublets has no {}", f),
    })
}

pub fn learned(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "expandClassicalSource" => {
            let py = a.get(2).and_then(|o| o.get("presentYear")).and_then(|v| v.as_f64()).unwrap_or(1765.0);
            Value::Array(expand_classical_source(&a[0], a[1].as_array().unwrap(), py))
        }
        "markLearned" => to_value(&mark_learned(&entries(&a[0]), &a[1])),
        "dropAlreadyBorrowed" => to_value(&drop_already_borrowed(&entries(&a[0]), &entries(&a[1]), &a[2])),
        _ => panic!("learned has no {}", f),
    })
}
