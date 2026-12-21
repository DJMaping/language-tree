//! A language state as project.js builds it: a JS object whose keys come in the order the spreads and assignments
//! made them, the heavy parts shared (`Rc`) as the JS shares them between a state, its copies and its founding.
use crate::js::stringify;
use crate::phonology::phonotactics::PtView;
use crate::phonology::romanise::Romanisation;
use crate::types::{Entry, History, Inventory, Paradigm, Phonotactics};
use crate::fx::IndexMap;
use serde_json::{Map, Value};
use std::rc::Rc;

pub type Histories = IndexMap<String, History>;

/// One value of a state's key.
#[derive(Clone)]
pub enum F {
    /// a key set to `undefined`: it keeps its place, and JSON leaves it out
    Undef,
    J(Rc<Value>),
    Entries(Rc<Vec<Entry>>),
    Hist(Rc<Histories>),
    Inv(Rc<Inventory>),
    Pt(Rc<Phonotactics>),
    Par(Rc<Paradigm>),
    Rom(Rc<Romanisation>),
    /// entry id -> spelling (a Map)
    Spell(Rc<IndexMap<String, String>>),
    State(Rc<PState>),
}

impl F {
    pub fn j(v: Value) -> F { F::J(Rc::new(v)) }
    pub fn num(x: f64) -> F { F::j(num(x)) }
    pub fn str(s: &str) -> F { F::j(Value::String(s.to_string())) }
    pub fn bool(b: bool) -> F { F::j(Value::Bool(b)) }
    pub fn null() -> F { F::j(Value::Null) }
    pub fn to_value(&self) -> Option<Value> {
        Some(match self {
            F::Undef => return None,
            F::J(v) => (**v).clone(),
            F::Entries(e) => serde_json::to_value(&**e).expect("entries"),
            F::Hist(h) => Value::Array(h.iter().map(|(k, v)| Value::Array(vec![Value::String(k.clone()), serde_json::to_value(v).expect("history")])).collect()),
            F::Inv(i) => serde_json::to_value(&**i).expect("inventory"),
            F::Pt(p) => serde_json::to_value(&**p).expect("phonotactics"),
            F::Par(p) => serde_json::to_value(&**p).expect("paradigm"),
            F::Rom(r) => serde_json::to_value(&**r).expect("romanisation"),
            F::Spell(s) => Value::Array(s.iter().map(|(k, v)| Value::Array(vec![Value::String(k.clone()), Value::String(v.clone())])).collect()),
            F::State(s) => s.to_value(),
        })
    }
}

/// A number as JSON (NaN and the infinities are null, as JSON.stringify writes them).
pub fn num(x: f64) -> Value {
    if x.is_finite() && x == x.trunc() && x.abs() < 9.0e15 { Value::from(x as i64) } else { serde_json::Number::from_f64(x).map(Value::Number).unwrap_or(Value::Null) }
}

/// A language state: its keys in the JS object's order.
#[derive(Clone, Default)]
pub struct PState { pub keys: IndexMap<String, F> }

impl PState {
    pub fn new() -> PState { PState::default() }
    /// `st.k = v` (or a key in an object literal / spread): an existing key keeps its place.
    pub fn set(&mut self, k: &str, v: F) { self.keys.insert(k.to_string(), v); }
    pub fn with(mut self, k: &str, v: F) -> PState { self.set(k, v); self }
    pub fn get(&self, k: &str) -> Option<&F> { self.keys.get(k).filter(|f| !matches!(f, F::Undef)) }
    /// The key as JSON (None: absent or undefined).
    pub fn json(&self, k: &str) -> Option<Value> { self.get(k).and_then(|f| f.to_value()) }
    /// A JSON-valued key (None: absent, undefined or not plain JSON).
    pub fn jv(&self, k: &str) -> Option<&Value> { match self.get(k) { Some(F::J(v)) => Some(v), _ => None } }
    pub fn str_of(&self, k: &str) -> Option<String> { self.jv(k).and_then(|v| v.as_str()).map(|s| s.to_string()) }
    pub fn num_of(&self, k: &str) -> Option<f64> { self.jv(k).filter(|v| !v.is_null()).map(|v| v.as_f64().unwrap_or(f64::NAN)) }
    pub fn truthy(&self, k: &str) -> bool {
        match self.get(k) { None => false, Some(F::J(v)) => crate::types::truthy(Some(v)), Some(_) => true }
    }
    pub fn entries(&self) -> Rc<Vec<Entry>> {
        match self.get("entries") { Some(F::Entries(e)) => e.clone(), _ => Rc::new(vec![]) }
    }
    pub fn histories(&self) -> Option<Rc<Histories>> { match self.get("histories") { Some(F::Hist(h)) => Some(h.clone()), _ => None } }
    pub fn inventory(&self) -> Rc<Inventory> {
        match self.get("inventory") { Some(F::Inv(i)) => i.clone(), _ => Rc::new(Inventory { consonants: vec![], vowels: vec![], counts: None, rest: Default::default() }) }
    }
    pub fn phonotactics(&self) -> Option<Rc<Phonotactics>> { match self.get("phonotactics") { Some(F::Pt(p)) => Some(p.clone()), _ => None } }
    pub fn pt(&self) -> PtView {
        match self.get("phonotactics") { Some(F::Pt(p)) => PtView::from(&**p), Some(F::J(v)) => PtView::from_value(v), _ => PtView::from_value(&Value::Null) }
    }
    pub fn paradigm(&self) -> Option<Rc<Paradigm>> { match self.get("paradigm") { Some(F::Par(p)) => Some(p.clone()), _ => None } }
    /// `paradigm.categories` as the JS object.
    pub fn categories(&self) -> Option<Value> { self.paradigm().map(|p| serde_json::to_value(&p.categories).expect("categories")) }
    pub fn syntax(&self) -> Option<Value> { self.jv("syntax").filter(|v| !v.is_null()).cloned() }
    pub fn romanisation(&self) -> Option<Rc<Romanisation>> { match self.get("romanisation") { Some(F::Rom(r)) => Some(r.clone()), _ => None } }
    pub fn spellings(&self) -> Option<Rc<IndexMap<String, String>>> { match self.get("spellings") { Some(F::Spell(s)) => Some(s.clone()), _ => None } }
    pub fn profile(&self) -> Value { self.jv("profile").cloned().unwrap_or(Value::Null) }
    pub fn change_set(&self) -> Option<Rc<Value>> { match self.get("changeSet") { Some(F::J(v)) if !v.is_null() => Some(v.clone()), _ => None } }

    pub fn to_value(&self) -> Value {
        let mut m = Map::new();
        for (k, f) in &self.keys { if let Some(v) = f.to_value() { m.insert(k.clone(), v); } }
        Value::Object(m)
    }
    /// The JSON text, and each top-level key's text (JSON.stringify(plain(state))).
    pub fn texts(&self) -> (String, Vec<(String, String)>) {
        let mut parts = vec![];
        let mut whole = String::from("{");
        for (k, f) in &self.keys {
            let Some(v) = f.to_value() else { continue };
            let t = stringify(&v);
            if whole.len() > 1 { whole.push(','); }
            crate::js::quote(&mut whole, k);
            whole.push(':');
            whole.push_str(&t);
            parts.push((k.clone(), t));
        }
        whole.push('}');
        (whole, parts)
    }
}

/// The exporters' hash: two FNV-1a words over the UTF-16 units (export-project.mjs).
pub fn hash16(text: &str) -> (String, usize) {
    let (mut h1, mut h2): (u32, u32) = (0x811c9dc5, 0x01000193);
    let mut n = 0usize;
    for c in text.encode_utf16() {
        h1 = (h1 ^ c as u32).wrapping_mul(16777619);
        h2 = (h2 ^ c as u32).wrapping_mul(2246822519);
        n += 1;
    }
    (format!("{}.{}", radix36(h1), radix36(h2)), n)
}

fn radix36(mut x: u32) -> String {
    if x == 0 { return "0".into(); }
    let d = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let mut s = vec![];
    while x > 0 { s.push(d[(x % 36) as usize]); x /= 36; }
    s.reverse();
    String::from_utf8(s).unwrap()
}
