//! Parity for js/engine/lexicon/{swadesh,wider,relabel}.js (scripts/engine-parity/export-swadesh.mjs).
use super::lexutil::to_value;
use crate::lexicon::relabel::*;
use crate::lexicon::swadesh::*;
use crate::lexicon::wider::*;
use serde_json::{json, Map, Value};

pub fn swadesh(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "table:POS" => Value::Object(POS.iter().map(|(k, v)| (k.to_string(), json!(v))).collect()),
        "table:SWADESH_207" => to_value(&SWADESH_207.iter().map(|(a, b, c)| [a, b, c]).collect::<Vec<_>>()),
        "table:EXTENDED" => to_value(&EXTENDED.iter().map(|(a, b, c)| [a, b, c]).collect::<Vec<_>>()),
        "table:EVERYDAY" => Value::Array(EVERYDAY.iter().map(|(a, b, c, x)| match x {
            Some(r) => json!([a, b, c, { "rankAs": r }]),
            None => json!([a, b, c]),
        }).collect()),
        "table:counts" => json!([SWADESH_COUNT, extended_count()]),
        "conceptList" => to_value(&concept_list(a.first().and_then(|v| v.as_f64()).unwrap_or(600.0))),
        _ => panic!("swadesh has no {}", f),
    })
}

pub fn wider(f: &str, _a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "table:WIDER" => to_value(&WIDER.iter().map(|(a, b, c)| [a, b, c]).collect::<Vec<_>>()),
        "table:WIDER_COLEX" => to_value(&WIDER_COLEX),
        "table:WIDER_SHIFTS" => to_value(&WIDER_SHIFTS.iter().map(|(a, b, c, d)| [a, b, c, d]).collect::<Vec<_>>()),
        _ => panic!("wider has no {}", f),
    })
}

pub fn relabel(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "table:RELABEL" => Value::Object(RELABEL.iter().map(|(k, v)| (k.to_string(), json!(v))).collect::<Map<_, _>>()),
        "table:RELABELLED" => json!(relabelled()),
        "shownGloss" => json!(shown_gloss(a[0].as_str().unwrap())),
        "readGloss" => json!(read_gloss(a[0].as_str().unwrap())),
        _ => panic!("relabel has no {}", f),
    })
}
