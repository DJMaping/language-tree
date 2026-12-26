//! Parity for js/engine/lexicon/register.js (scripts/engine-parity/export-register.mjs), on recorded projects.
use super::projmock::{self, after, rng_of, Mock};
use crate::lexicon::register::*;
use serde_json::{json, Value};

fn colloquial_out(c: &Colloquial) -> Value {
    json!({ "id": c.id, "gloss": c.gloss, "careful": c.careful, "casual": c.casual, "carefulSpelling": c.careful_spelling,
        "casualSpelling": c.casual_spelling, "rank": c.rank, "processes": c.processes.iter().map(|(p, n)| json!({ "process": p, "note": n })).collect::<Vec<_>>() })
}
fn formal_out(p: &FormalPair) -> Value {
    json!({ "gloss": p.gloss, "formal": p.formal, "formalSpelling": p.formal_spelling, "everyday": p.everyday, "everydaySpelling": p.everyday_spelling,
        "source": p.source, "borrowedAt": p.borrowed_at })
}
fn limit(o: &Value, k: &str, d: usize) -> usize { o.get(k).and_then(|v| v.as_f64()).map_or(d, |x| x as usize) }

pub fn eval(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "$tables" => { projmock::load(a); Value::Null }
        "colloquialForms" => {
            let st = projmock::state(a[0].as_u64().unwrap() as usize);
            let mut rng = rng_of(&a[1]);
            let out = colloquial_forms(&st, &mut rng, limit(&a[2], "limit", 400));
            json!({ "forms": out.iter().map(colloquial_out).collect::<Vec<_>>(), "after": after(&mut rng) })
        }
        "formalRegister" => Value::Array(formal_register(&projmock::state(a[0].as_u64().unwrap() as usize)).iter().map(formal_out).collect()),
        "formatRegisters" => {
            if a[0].is_null() { return Ok(json!(format_registers(&[], &[], 8))); }
            let st = projmock::state(a[0].as_u64().unwrap() as usize);
            let formal = formal_register(&st);
            if a[2].get("limit").is_some() { json!(format_registers(&[], &formal[..formal.len().min(2)], 3)) }
            else { json!(format_registers(&colloquial_forms(&st, &mut rng_of(&a[1]), 400), &formal, 8)) }
        }
        "dialectVariants" => {
            let p = Mock { pid: a[0].as_u64().unwrap() as usize };
            match dialect_variants(&p, a[1].as_str().unwrap(), limit(&a[2], "held", 2), limit(&a[2], "limit", 300))? {
                None => Value::Null,
                Some(d) => json!({ "langId": d.lang_id,
                    "withheld": d.withheld.iter().map(|(id, l, y)| json!({ "id": id, "label": l, "year": if y.is_nan() { Value::Null } else { json!(y) } })).collect::<Vec<_>>(),
                    "variants": d.variants.iter().map(|v| json!({ "id": v.id, "gloss": v.gloss, "standard": v.standard, "conservative": v.conservative })).collect::<Vec<_>>(),
                    "share": d.share, "note": d.note }),
            }
        }
        _ => panic!("register has no {}", f),
    })
}
