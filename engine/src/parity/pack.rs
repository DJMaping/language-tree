//! Entries as scripts/engine-parity/pack.mjs packs them: `{phonemes, entries}` with each form a list of indices into
//! `phonemes`. Put back and read as `Entry`.
use crate::types::Entry;
use serde_json::Value;

pub fn unpack(p: &Value) -> Vec<Entry> {
    let phs = p["phonemes"].as_array().expect("phonemes");
    p["entries"].as_array().expect("entries").iter().map(|e| {
        let mut e = e.clone();
        if let Some(f) = e.get("form").and_then(|f| f.as_array()).cloned() {
            e["form"] = Value::Array(f.iter().map(|i| phs[i.as_u64().unwrap() as usize].clone()).collect());
        }
        serde_json::from_value(e).expect("entry")
    }).collect()
}
