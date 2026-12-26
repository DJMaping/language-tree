//! Object key order for serde_json in this workspace.
//!
//! The sim is one member of a Cargo workspace with the engine and the translator, which need JavaScript's key order and
//! turn on serde_json's `preserve_order` (Cargo unifies a dependency's features across the workspace). The sim was
//! written against serde_json's sorted maps: where it walks an object or writes one, it goes through here, so its
//! results and its files are what they were with sorted maps.
use serde_json::{Map, Value};

/// An object's entries in sorted key order (as serde_json's BTreeMap gave them).
pub fn sorted(m: &Map<String, Value>) -> Vec<(&String, &Value)> {
    let mut v: Vec<(&String, &Value)> = m.iter().collect();
    v.sort_by(|a, b| a.0.cmp(b.0));
    v
}

/// The value with every object's keys sorted, at every depth.
pub fn canon(v: Value) -> Value {
    match v {
        Value::Object(m) => {
            let mut e: Vec<(String, Value)> = m.into_iter().collect();
            e.sort_by(|a, b| a.0.cmp(&b.0));
            Value::Object(e.into_iter().map(|(k, v)| (k, canon(v))).collect())
        }
        Value::Array(a) => Value::Array(a.into_iter().map(canon).collect()),
        x => x,
    }
}

pub fn to_string(v: &Value) -> serde_json::Result<String> { serde_json::to_string(&canon(v.clone())) }
pub fn to_string_pretty(v: &Value) -> serde_json::Result<String> { serde_json::to_string_pretty(&canon(v.clone())) }
