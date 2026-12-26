//! The tables of court speech, old months, set phrases of the land and lessons, from their JS modules
//! (scripts/engine-parity/gen-living-data.mjs).
use serde_json::Value;
use std::sync::OnceLock;

pub fn data() -> &'static Value {
    static D: OnceLock<Value> = OnceLock::new();
    D.get_or_init(|| serde_json::from_str(include_str!("living_data.json")).expect("living_data.json"))
}
