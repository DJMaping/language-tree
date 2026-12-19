//! Parity for js/engine/syntax/parameters.js (scripts/engine-parity/export-parameters.mjs).
use crate::syntax::parameters::*;
use crate::types::Syntax;
use serde_json::{json, Value};

fn syn(v: &Value) -> Option<Syntax> { if v.is_null() { None } else { Some(serde_json::from_value(v.clone()).expect("syntax")) } }

fn strategy(s: &Strategy) -> Value { json!({"label": s.label, "weight": s.weight, "note": s.note}) }

pub fn eval(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "BASIC_ORDERS" => Value::Array(BASIC_ORDERS.iter().map(|(k, o)| json!([k, {"weight": o.weight, "label": o.label, "headFinal": o.head_final, "note": o.note}])).collect()),
        "CORRELATES" => Value::Array(CORRELATES.iter().map(|(k, c)| {
            let mut o = serde_json::Map::new();
            o.insert("ov".into(), json!(c.ov));
            o.insert("vo".into(), json!(c.vo));
            o.insert("strength".into(), json!(c.strength));
            if let Some((ov, vo)) = c.p { o.insert("p".into(), json!({"ov": ov, "vo": vo})); }
            if let Some(m) = c.mixed { o.insert("mixed".into(), json!(m)); }
            o.insert("label".into(), json!(c.label));
            o.insert("note".into(), json!(c.note));
            json!([k, o])
        }).collect()),
        "FREEDOM" => Value::Array(FREEDOM.iter().map(|(k, x)| json!([k, {"label": x.label, "note": x.note}])).collect()),
        "AFFIXAL" => json!(AFFIXAL),
        "NEGATION" => Value::Array(NEGATION.iter().map(|(k, s)| json!([k, strategy(s)])).collect()),
        "QUESTION" => Value::Array(QUESTION.iter().map(|(k, s)| json!([k, strategy(s)])).collect()),
        "PRAGMATIC_ALTERNATIVES" => Value::Array(PRAGMATIC_ALTERNATIVES.iter().map(|(k, v)| json!([k, v])).collect()),
        "harmonicP" => json!(harmonic_p(correlate(a[0].as_str().unwrap()).unwrap(), a[1].as_bool().unwrap())),
        "generateSyntax" => {
            let parts: Vec<&str> = a[0].as_array().unwrap().iter().map(|p| p.as_str().unwrap()).collect();
            let mut rng = crate::rng::derive(&parts);
            let s = generate_syntax(&mut rng, a[1].as_f64().unwrap(), &a[2]);
            json!({"syntax": serde_json::to_value(&s).unwrap(), "after": rng.next()})
        }
        "coherence" => {
            let c = coherence(syn(&a[0]).as_ref());
            json!({
                "score": c.score, "aligned": c.aligned,
                "misaligned": c.misaligned.iter().map(|m| {
                    let mut o = serde_json::Map::new();
                    o.insert("parameter".into(), json!(m.parameter));
                    if let Some(h) = &m.has { o.insert("has".into(), json!(h)); }
                    o.insert("expected".into(), json!(m.expected));
                    o.insert("strength".into(), json!(m.strength));
                    o.insert("label".into(), json!(m.label));
                    o.insert("note".into(), json!(m.note));
                    Value::Object(o)
                }).collect::<Vec<_>>(),
            })
        }
        "describeSyntax" => json!(describe_syntax(syn(&a[0]).as_ref())),
        "formatSyntax" => json!(format_syntax(syn(&a[0]).as_ref())),
        "orderOf" => {
            let s = syn(&a[0]);
            Value::Array(a[1].as_array().unwrap().iter().map(|k| json!(order_of(s.as_ref(), k.as_str().unwrap()))).collect())
        }
        "stiffen" => json!(stiffen(a[0].as_str().unwrap(), a[1].as_f64().unwrap_or(1.0))),
        _ => panic!("parameters has no {}", f),
    })
}
