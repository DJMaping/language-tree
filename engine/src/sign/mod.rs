//! js/engine/sign/*: Andah's sign languages (params, concepts, lexicon, change, fingerspell, grammar, generate,
//! languages, draw). Forms, signs, lexicons and grammars are JSON objects (`Value`), as the JS builds, spreads and
//! deletes their keys; `data.json` is the JS's own tables (scripts/engine-parity/gen-sign-data.mjs).
use crate::js::num_to_string;
use serde_json::{Map, Value};
use std::sync::OnceLock;

pub mod params;
pub mod concepts;
pub mod lexicon;
pub mod change;
pub mod fingerspell;
pub mod grammar;
pub mod generate;
pub mod languages;
pub mod draw;

/// The tables of the sign modules, as the JS holds them (key order included).
pub fn data() -> &'static Value {
    static D: OnceLock<Value> = OnceLock::new();
    D.get_or_init(|| serde_json::from_str(include_str!("data.json")).expect("sign/data.json"))
}
/// `data()[name]` as an object.
pub(crate) fn table(name: &str) -> &'static Map<String, Value> { data()[name].as_object().expect(name) }

/// `${v}` for a value read off a JS object: `undefined` where absent.
pub(crate) fn tpl(v: Option<&Value>) -> String {
    match v {
        None => "undefined".into(),
        Some(Value::Null) => "null".into(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => num_to_string(n.as_f64().unwrap()),
        Some(Value::Bool(b)) => b.to_string(),
        Some(Value::Array(a)) => a.iter().map(|x| match x { Value::Null => String::new(), _ => tpl(Some(x)) }).collect::<Vec<_>>().join(","),
        Some(Value::Object(_)) => "[object Object]".into(),
    }
}

/// `a === b` for primitives read off JS objects (`None` is undefined; numbers compared as numbers).
pub(crate) fn js_eq(a: Option<&Value>, b: Option<&Value>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(Value::Number(x)), Some(Value::Number(y))) => x.as_f64() == y.as_f64(),
        (Some(Value::String(x)), Some(Value::String(y))) => x == y,
        (Some(Value::Bool(x)), Some(Value::Bool(y))) => x == y,
        (Some(Value::Null), Some(Value::Null)) => true,
        _ => false,
    }
}
/// `o[k] === s`
pub(crate) fn is(o: &Value, k: &str, s: &str) -> bool { o.get(k).and_then(|v| v.as_str()) == Some(s) }
/// `o[k]` as a string ("" when not one).
pub(crate) fn sv<'a>(o: &'a Value, k: &str) -> &'a str { o.get(k).and_then(|v| v.as_str()).unwrap_or("") }
/// `+o[k]` for a number field (NaN when absent or not a number).
pub(crate) fn nv(o: &Value, k: &str) -> f64 { o.get(k).and_then(|v| v.as_f64()).unwrap_or(f64::NAN) }
/// `!!o[k]`
pub(crate) fn tv(o: &Value, k: &str) -> bool { crate::types::truthy(o.get(k)) }
/// A JS number as a JSON value (NaN and the infinities as null, as JSON.stringify writes them).
pub(crate) fn num(x: f64) -> Value { serde_json::Number::from_f64(x).map(Value::Number).unwrap_or(Value::Null) }
/// `+x.toFixed(n)`
pub(crate) fn fixed(x: f64, n: usize) -> f64 { crate::js::str_to_num(&crate::js::to_fixed(x, n)) }
/// `delete o[k]` (the other keys keep their order).
pub(crate) fn delete(o: &mut Value, k: &str) { if let Some(m) = o.as_object_mut() { m.shift_remove(k); } }
/// The key a JS object would file `v` under (`String(v)`).
pub(crate) fn key_of(v: &Value) -> String { tpl(Some(v)) }
