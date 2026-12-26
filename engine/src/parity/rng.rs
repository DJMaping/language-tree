//! Parity for js/engine/rng.js (scripts/engine-parity/export-rng.mjs).
use crate::js::JsStr;
use crate::rng::{derive_js, hash_string, zipf_weight};
use serde_json::{json, Value};

fn n(v: &Value) -> f64 { v.as_f64().unwrap_or(f64::NAN) }
fn num(x: f64) -> Value { serde_json::Number::from_f64(x).map_or(Value::Null, Value::Number) }

pub fn eval(f: &str, args: &[Value]) -> Result<Value, String> {
    match f {
        "hashString" => Ok(json!(hash_string(args[0].as_str().unwrap()))),
        "zipfWeight" => Ok(num(zipf_weight(n(&args[0]), n(&args[1]), n(&args[2])))),
        "stream" => {
            let parts: Vec<&dyn JsStr> = args[0].as_array().unwrap().iter().map(|p| p as &dyn JsStr).collect();
            let mut r = derive_js(&parts);
            let mut out = vec![json!(r.label)];
            for op in args[1].as_array().unwrap() {
                let op = op.as_array().unwrap();
                let a = |i: usize| op.get(i).cloned().unwrap_or(Value::Null);
                let v = match op[0].as_str().unwrap() {
                    "next" => num(r.next()),
                    "float" => num(r.float(n(&a(1)), n(&a(2)))),
                    "int" => num(r.int_f(n(&a(1)), n(&a(2)))),
                    "bool" => json!(r.bool(if a(1).is_null() { 0.5 } else { n(&a(1)) })),
                    "pick" => r.pick(a(1).as_array().unwrap()).cloned().unwrap_or(Value::Null),
                    "pickWeighted" => { let arr: Vec<f64> = a(1).as_array().unwrap().iter().map(n).collect(); r.pick_weighted(&arr, |x| *x).map_or(Value::Null, |x| num(*x)) }
                    "shuffle" => Value::Array(r.shuffle(a(1).as_array().unwrap())),
                    "sample" => Value::Array(r.sample(a(1).as_array().unwrap(), n(&a(2)))),
                    "gaussian" => num(r.gaussian(n(&a(1)), n(&a(2)))),
                    "lognormal" => num(r.lognormal(n(&a(1)))),
                    "aboutInt" => num(r.about_int(n(&a(1)), n(&a(2)), if a(3).is_null() { f64::NEG_INFINITY } else { n(&a(3)) }, if a(4).is_null() { f64::INFINITY } else { n(&a(4)) })),
                    o => panic!("op {}", o),
                };
                out.push(v);
            }
            Ok(Value::Array(out))
        }
        _ => panic!("rng has no {}", f),
    }
}
