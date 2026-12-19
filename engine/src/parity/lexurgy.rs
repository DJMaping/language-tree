//! Parity for js/engine/export/lexurgy.js (scripts/engine-parity/export-lexurgy.mjs).
use crate::export::lexurgy::*;
use crate::types::{Inventory, Rule};
use serde_json::{json, Value};

fn inv(v: &Value) -> Inventory { serde_json::from_value(v.clone()).expect("inventory") }
fn rule(v: &Value) -> Rule { serde_json::from_value(v.clone()).expect("rule") }

pub fn eval(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "ruleToLexurgy" => rule_to_lexurgy(&rule(&a[0]), &inv(&a[1])).map_or(Value::Null, |s| json!(s)),
        "changeSetToLexurgy" => {
            let rules: Vec<Rule> = a[0]["rules"].as_array().unwrap().iter().map(rule).collect();
            json!(change_set_to_lexurgy(&a[0], &rules, &inv(&a[1]["inventory"]), a[2].get("name").and_then(|n| n.as_str())))
        }
        _ => panic!("lexurgy has no {}", f),
    })
}
