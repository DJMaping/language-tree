//! Parity for js/engine/soundchange/catalogue.js (scripts/engine-parity/export-catalogue.mjs).
use super::lexutil::*;
use crate::derive;
use crate::soundchange::catalogue::*;
use crate::types::{Entry, Inventory, Phonotactics};
use serde_json::{json, Map, Value};

pub fn eval(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "setup" => {
            let inv: Inventory = serde_json::from_value(a[0].clone()).expect("inventory");
            let pt: Option<Phonotactics> = if a[1].is_null() { None } else { Some(serde_json::from_value(a[1].clone()).expect("phonotactics")) };
            let probe: Option<Vec<Entry>> = a[2].get("probe").map(entries);
            let ctx = if a[3].as_bool() == Some(true) { CatCtx::default() } else {
                CatCtx {
                    probe: probe.as_deref(),
                    morphology: a[2].get("morphology").and_then(|v| v.as_str()),
                    open: crate::types::truthy(a[2].get("open")),
                    consonant_target: a[2].get("consonantTarget").and_then(|v| v.as_f64()),
                    consonant_count: a[2].get("consonantCount").and_then(|v| v.as_f64()),
                }
            };
            let pt = pt.as_ref();
            let per: Vec<Value> = CATALOGUE.iter().map(|t| {
                let mut o = Map::new();
                o.insert("id".into(), json!(t.id));
                o.insert("applies".into(), json!((t.applies)(&inv, pt, &ctx)));
                o.insert("dw".into(), match t.dynamic_weight { Some(w) => json!((w)(&inv, pt, &ctx)), None => Value::Null });
                let mut rng = derive!("parity", "catalogue", a[4].as_f64().unwrap(), t.id);
                o.insert("spec".into(), match (t.build)(&inv, &mut rng, pt, &ctx) { Ok(Some(s)) => s, Ok(None) => Value::Null, Err(e) => json!({ "$throw": e }) });
                o.insert("next".into(), json!(rng.next()));
                Value::Object(o)
            }).collect();
            let pc: Map<String, Value> = PAIR_CHANCE.iter().map(|(k, v)| (k.to_string(), match v { PairChance::Num(n) => json!(n), PairChance::Fn(f) => json!(f(&inv, pt, &ctx)) })).collect();
            json!({ "per": per, "applicable": applicable(&inv, pt, &ctx).iter().map(|t| t.id).collect::<Vec<_>>(), "pairChance": pc })
        }
        "table:CATALOGUE" => Value::Array(CATALOGUE.iter().map(|t| json!({ "id": t.id, "category": t.category, "weight": t.weight, "dynamic": t.dynamic_weight.is_some() })).collect()),
        "table:PAIRED" => Value::Object(PAIRED.iter().map(|(k, v)| (k.to_string(), json!(v))).collect()),
        "table:CONSONANT_EFFECT" => Value::Object(CONSONANT_EFFECT.iter().map(|(k, v)| (k.to_string(), json!(v))).collect()),
        "table:PAIR_CHANCE" => Value::Object(PAIR_CHANCE.iter().map(|(k, v)| (k.to_string(), match v { PairChance::Num(n) => json!(n), PairChance::Fn(_) => json!("fn") })).collect()),
        "byId" => match by_id(a[0].as_str().unwrap()) { Some(t) => json!({ "id": t.id, "category": t.category, "weight": t.weight }), None => Value::Null },
        _ => panic!("catalogue has no {}", f),
    })
}
