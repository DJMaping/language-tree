//! JS objects whose key order shows in the output: strokes and signs are spread and extended (`{...s, pts}`,
//! `{...s, glyph, rasm}`), so a key keeps its place when set again and a new one goes to the end, and a key set to
//! `undefined` keeps its place but is not written. `Keys` is that object; a typed field kept beside it (a stroke's
//! `pts`, a sign's `glyph`) has a `Slot::Here` marking where it sits.
use crate::js::num_to_string;
use crate::types::truthy;
use crate::fx::IndexMap;
use serde_json::{Map, Value};

#[derive(Clone, Debug, PartialEq)]
pub enum Slot {
    /// the typed field that lives beside the keys sits here
    Here,
    /// a key whose value is `undefined`: it holds its place, and JSON leaves it out
    Undef,
    Val(Value),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Keys(pub IndexMap<String, Slot>);

impl Keys {
    pub fn new() -> Keys { Keys(IndexMap::default()) }
    /// `o[k]` when it holds a value (not the typed slot, not undefined).
    pub fn get(&self, k: &str) -> Option<&Value> { match self.0.get(k) { Some(Slot::Val(v)) => Some(v), _ => None } }
    pub fn get_mut(&mut self, k: &str) -> Option<&mut Value> { match self.0.get_mut(k) { Some(Slot::Val(v)) => Some(v), _ => None } }
    /// `!!o[k]`
    pub fn truthy(&self, k: &str) -> bool { truthy(self.get(k)) }
    /// `o[k]` as a string, when it is one.
    pub fn str(&self, k: &str) -> Option<&str> { self.get(k).and_then(|v| v.as_str()) }
    /// `o[k] = v`: in place when the key is there, else at the end.
    pub fn set(&mut self, k: &str, v: Value) { self.put(k, Slot::Val(v)); }
    /// `o[k] = undefined`
    pub fn undef(&mut self, k: &str) { self.put(k, Slot::Undef); }
    /// the typed field's place: kept where it is, or at the end
    pub fn here(&mut self, k: &str) { self.put(k, Slot::Here); }
    pub fn put(&mut self, k: &str, s: Slot) {
        if let Some(x) = self.0.get_mut(k) { *x = s; } else { self.0.insert(k.to_string(), s); }
    }
    /// `delete o[k]`
    pub fn delete(&mut self, k: &str) { self.0.shift_remove(k); }
    /// `k in o` (undefined values included)
    pub fn has(&self, k: &str) -> bool { self.0.contains_key(k) }
    /// A plain object read in, every key a value; `here` names the keys a typed field takes (their values are
    /// returned for the caller to read).
    pub fn from_map(m: &Map<String, Value>, here: &[&str]) -> (Keys, Vec<(String, Value)>) {
        let mut k = Keys::new();
        let mut typed = vec![];
        for (key, v) in m {
            if here.contains(&key.as_str()) { k.0.insert(key.clone(), Slot::Here); typed.push((key.clone(), v.clone())); } else { k.0.insert(key.clone(), Slot::Val(v.clone())); }
        }
        (k, typed)
    }
    /// The object as JSON; `typed(k)` gives the typed field's value at its slot (None = leave it out).
    pub fn to_map(&self, mut typed: impl FnMut(&str) -> Option<Value>) -> Map<String, Value> {
        let mut m = Map::new();
        for (k, s) in &self.0 {
            match s {
                Slot::Val(v) => { m.insert(k.clone(), v.clone()); }
                Slot::Undef => {}
                Slot::Here => { if let Some(v) = typed(k) { m.insert(k.clone(), v); } }
            }
        }
        m
    }
}

/// `String(v)` / template interpolation of a JSON value (undefined for None).
pub fn js_string(v: Option<&Value>) -> String {
    match v {
        None => "undefined".into(),
        Some(Value::Null) => "null".into(),
        Some(Value::Bool(b)) => b.to_string(),
        Some(Value::Number(n)) => num_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(a)) => a.iter().map(|x| match x { Value::Null => String::new(), _ => js_string(Some(x)) }).collect::<Vec<_>>().join(","),
        Some(Value::Object(_)) => "[object Object]".into(),
    }
}

/// A JS number as JSON (NaN and ±Infinity are null, as JSON.stringify writes them).
pub fn num(x: f64) -> Value { serde_json::Number::from_f64(x).map(Value::Number).unwrap_or(Value::Null) }

/// A JSON number read back (null, as NaN was written, is NaN).
pub fn f(v: &Value) -> f64 { v.as_f64().unwrap_or(f64::NAN) }

/// `a || b` on numbers: b where a is 0 or NaN.
#[inline]
pub fn or_f(a: f64, b: f64) -> f64 { if a == 0.0 || a.is_nan() { b } else { a } }

/// A sign: `{id, value, glyph, ...}` in its JS key order, the glyph typed (it sits at the `glyph` key's
/// `Slot::Here`; a glyph that was null or not an object stays a plain value and `glyph` is None).
#[derive(Clone, Debug, PartialEq)]
pub struct Sign {
    pub glyph: Option<super::strokes::Glyph>,
    pub k: Keys,
}

impl Sign {
    pub fn from_value(v: &Value) -> Sign {
        let m = v.as_object().expect("sign is an object");
        let mut k = Keys::new();
        let mut glyph = None;
        for (key, x) in m {
            if key == "glyph" && x.is_object() { glyph = Some(super::strokes::Glyph::from_value(x)); k.0.insert(key.clone(), Slot::Here); } else { k.0.insert(key.clone(), Slot::Val(x.clone())); }
        }
        Sign { glyph, k }
    }
    pub fn to_value(&self) -> Value {
        Value::Object(self.k.to_map(|_| self.glyph.as_ref().map(|g| g.to_value())))
    }
    /// `s.glyph = g` (in place where the key is, else at the end)
    pub fn set_glyph(&mut self, g: super::strokes::Glyph) { self.glyph = Some(g); self.k.here("glyph"); }
    pub fn get(&self, k: &str) -> Option<&Value> { self.k.get(k) }
    pub fn str(&self, k: &str) -> Option<&str> { self.k.str(k) }
    pub fn truthy(&self, k: &str) -> bool { self.k.truthy(k) }
    pub fn set(&mut self, k: &str, v: Value) { self.k.set(k, v); }
    /// `s.value?.[k]`
    pub fn value_of(&self, k: &str) -> Option<&Value> { self.get("value").and_then(|v| v.get(k)) }
    /// the glyph's strokes, `[]` where there is no glyph
    pub fn strokes(&self) -> &[super::strokes::Stroke] { self.glyph.as_ref().map_or(&[], |g| &g.strokes) }
}
pub fn signs_of(v: &Value) -> Vec<Sign> { v.as_array().map(|a| a.iter().map(Sign::from_value).collect()).unwrap_or_default() }
pub fn signs_value(s: &[Sign]) -> Value { Value::Array(s.iter().map(|x| x.to_value()).collect()) }
