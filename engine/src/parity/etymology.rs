//! Parity for js/engine/lexicon/etymology.js (scripts/engine-parity/export-etymology.mjs).
use super::lexutil::*;
use crate::lexicon::etymology::*;
use crate::types::History;
use crate::fx::IndexMap;
use serde_json::{json, Value};

fn hist(v: &Value) -> History { serde_json::from_value(v.clone()).expect("history") }
fn names(v: Option<&Value>) -> IndexMap<String, String> {
    v.and_then(|v| v.get("stageNames")).and_then(|o| o.as_object())
        .map(|o| o.iter().map(|(k, v)| (k.clone(), v.as_str().unwrap_or("").to_string())).collect()).unwrap_or_default()
}

pub fn eval(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "newHistory" => to_value(&new_history(a[0].as_str().unwrap(), &word(&a[1]), a[2].as_str().unwrap())),
        "pushStep" => {
            let mut h = hist(&a[0]);
            let r = &a[1];
            let s = |k: &str| r.get(k).and_then(|v| v.as_str()).map(|s| s.to_string());
            let rule = StepRule {
                id: s("id").unwrap().into(), stage_id: s("stageId").unwrap().into(),
                year: r.get("year").and_then(|v| v.as_f64()).unwrap_or(f64::NAN),
                label: s("label").map(Into::into), template: s("template").map(Into::into), category: s("category").map(Into::into),
            };
            push_step(&mut h, &rule, &word(&a[2]), &word(&a[3]), a[4].as_bool().unwrap());
            to_value(&h)
        }
        "forkHistory" => to_value(&fork_history(&hist(&a[0]))),
        "currentForm" => json!(current_form(&hist(&a[0]))),
        "byStage" => Value::Array(by_stage(&hist(&a[0])).into_iter().map(|s| json!({"stageId": s.stage_id, "form": s.form})).collect()),
        "formatChain" => {
            let arrow = a.get(1).and_then(|o| o.get("arrow")).and_then(|v| v.as_str()).unwrap_or(" → ");
            json!(format_chain(&hist(&a[0]), &names(a.get(1)), arrow))
        }
        "formatDerivation" => json!(format_derivation(&hist(&a[0]), &names(a.get(1)))),
        "cognateRow" => cognate_row(&a[0], &a[1], &a[2], a[3].as_array().unwrap()),
        "falseFriends" => Value::Array(false_friends(a[0].as_array().unwrap(), a[1].as_array().unwrap())),
        _ => panic!("etymology has no {}", f),
    })
}
