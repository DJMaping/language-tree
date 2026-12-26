//! Parity for js/engine/lexicon/semantics.js (scripts/engine-parity/export-semantics.mjs).
use super::lexutil::*;
use crate::derive;
use crate::lexicon::semantics::*;
use crate::lexicon::wider::WIDER_SHIFTS;
use crate::types::Entry;
use serde_json::{json, Value};

fn opts(o: &Value) -> ShiftOpts {
    ShiftOpts {
        from: o.get("from").and_then(|v| v.as_f64()).unwrap_or(f64::NAN),
        to: o.get("to").and_then(|v| v.as_f64()),
        rate: o.get("rate").and_then(|v| v.as_f64()).unwrap_or(1.0),
        count: o.get("count").and_then(|v| v.as_f64()),
    }
}
fn events(v: &Value) -> Vec<ShiftEvent> { if v.is_null() { Vec::new() } else { serde_json::from_value(v.clone()).expect("events") } }
fn paths_json(p: &[Path]) -> Value { to_value(&p) }
fn ents(v: &Value) -> Vec<Entry> { entries(&v["entries"]) }

pub fn eval(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "table:SHIFT_TYPES" => Value::Object(SHIFT_TYPES.iter().map(|(k, t)| (k.to_string(), to_value(t))).collect()),
        "table:SHIFT_PATHS" => to_value(&SHIFT_PATHS.iter().map(|(a, b, c, d)| [a, b, c, d]).collect::<Vec<_>>()),
        "table:CATEGORY_CHANGING_PATHS" => to_value(&CATEGORY_CHANGING_PATHS.iter().map(|(a, b, c, d, e)| [a, b, c, d, e]).collect::<Vec<_>>()),
        "table:ALL_PATHS" => paths_json(all_paths()),
        "table:PATH_GLOSSES" => to_value(&path_glosses().iter().collect::<Vec<_>>()),
        "shiftsFrom" => paths_json(shifts_from(a[0].as_str().unwrap())),
        "shiftsInto" => paths_json(shifts_into(a[0].as_str().unwrap())),
        "shiftBetween" => to_value(&shift_between(a[0].as_str().unwrap(), a[1].as_str().unwrap())),
        "validatePaths" => {
            let c: Vec<(String, String)> = a[0].as_array().unwrap().iter().map(|c| (c["gloss"].as_str().unwrap().to_string(), c["pos"].as_str().unwrap().to_string())).collect();
            let (problems, unreachable) = validate_paths(&c);
            json!({ "problems": problems, "unreachable": unreachable })
        }
        "driftCount" => json!(drift_count(a[0].as_f64().unwrap(), a[1].as_f64().unwrap(), a.get(2).and_then(|v| v.as_f64()).unwrap_or(1.0))),
        "planShifts" => {
            let id = a[0].as_str().unwrap();
            let e = entries(&a[1]);
            Value::Array(a[2].as_array().unwrap().iter().enumerate().map(|(k, o)| {
                let mut rng = derive!("parity", "semantics", id, k as f64);
                let ev = plan_shifts(&e, &mut rng, opts(o));
                json!({ "events": to_value(&ev), "next": rng.next() })
            }).collect())
        }
        "planWiderShifts" => {
            let id = a[0].as_str().unwrap();
            let e = entries(&a[1]);
            Value::Array(a[2].as_array().unwrap().iter().enumerate().map(|(k, o)| {
                let paths: Vec<(String, String, String, String)> = o["paths"].as_array().unwrap().iter()
                    .map(|p| (p[0].as_str().unwrap().into(), p[1].as_str().unwrap().into(), p[2].as_str().unwrap().into(), p[3].as_str().unwrap().into())).collect();
                let refs: Vec<(&str, &str, &str, &str)> = paths.iter().map(|(a, b, c, d)| (a.as_str(), b.as_str(), c.as_str(), d.as_str())).collect();
                let _ = WIDER_SHIFTS;
                to_value(&plan_wider_shifts(&e, |key| derive!("parity", "wider-shift", id, k as f64, key), &refs, opts(o)))
            }).collect())
        }
        "applyShifts" => {
            let e = entries(&a[0]);
            Value::Array(a[1].as_array().unwrap().iter().map(|evs| {
                let out = apply_shifts(&e, &events(evs));
                let changed: Vec<Value> = out.iter().enumerate().filter(|(i, x)| *i >= e.len() || **x != e[*i]).map(|(i, x)| json!([i, to_value(x)])).collect();
                json!({ "len": out.len(), "changed": changed })
            }).collect())
        }
        "formatShifts" => json!(format_shifts(&events(&a[0]))),
        "falseFriends" => {
            let limit = a.get(2).and_then(|o| o.get("limit")).and_then(|v| v.as_f64()).unwrap_or(40.0);
            Value::Array(false_friends(&ents(&a[0]), &ents(&a[1]), limit))
        }
        _ => panic!("semantics has no {}", f),
    })
}
