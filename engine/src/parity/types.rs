//! Round trip of engine/src/types.rs on real language states (scripts/engine-parity/export-types.mjs): the case's
//! own `out` is read into the Rust type and written back; the harness compares the text.
use crate::types::LangState;
use serde_json::Value;

pub fn eval_case(f: &str, want: &Value) -> Result<Value, String> {
    match f {
        "langState" => {
            let st: LangState = serde_json::from_value(want.clone()).map_err(|e| format!("read: {}", e))?;
            serde_json::to_value(&st).map_err(|e| format!("write: {}", e))
        }
        _ => panic!("types has no {}", f),
    }
}
