//! Parity for js/engine/lexicon/therapy.js (scripts/engine-parity/export-therapy.mjs).
use super::lexutil::*;
use crate::derive;
use crate::lexicon::therapy::*;
use serde_json::{json, Value};

pub fn eval(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "table:constants" => json!({ "CLOSED_POS": CLOSED_POS, "REPAIR_THRESHOLD": REPAIR_THRESHOLD }),
        "planTherapy" => {
            let (id, name) = (a[0].as_str().unwrap(), a[1].as_str().unwrap());
            let older = entries(&a[2]);
            let wider = entries(&a[3]);
            Value::Array(a[4].as_array().unwrap().iter().enumerate().map(|(k, o)| {
                let mut rng = derive!("parity", "therapy", id, name, k as f64);
                let opts = TherapyOpts {
                    year: o.get("year").and_then(|v| v.as_f64()),
                    budget: o.get("budget").and_then(|v| v.as_f64()).unwrap_or(REPAIR_BUDGET),
                    thorough: o.get("thorough").and_then(|v| v.as_bool()).unwrap_or(false),
                    wider: if o["wider"].as_bool() == Some(true) { &wider } else { &[] },
                    pileup: o.get("pileup").and_then(|v| v.as_bool()).unwrap_or(false),
                };
                let ev = plan_therapy(&older, &mut rng, opts);
                json!({ "events": ev, "next": rng.next(), "log": format_therapy(&ev) })
            }).collect())
        }
        "planWiderTherapy" => {
            let (id, name) = (a[0].as_str().unwrap(), a[1].as_str().unwrap());
            let all = entries(&a[2]);
            Value::Array(a[3].as_array().unwrap().iter().enumerate().map(|(k, o)| {
                let mut rng = derive!("parity", "therapy-wider", id, name, k as f64);
                let ev = plan_wider_therapy(&all, &mut rng, o.get("year").and_then(|v| v.as_f64()), o.get("budget").and_then(|v| v.as_f64()));
                json!({ "events": ev, "next": rng.next() })
            }).collect())
        }
        _ => panic!("therapy has no {}", f),
    })
}
