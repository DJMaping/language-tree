//! The analysis's plain objects as JavaScript has them: a noun phrase, a clause, a relative clause are objects whose
//! keys come in the order the code set them, which are shared (a clause's `whNP` is its object; one subject stands
//! in two clauses) and changed through any reference, spread into copies, and given properties JSON never writes
//! (`Object.defineProperty(c, 'verbForm', { enumerable: false })`). So they are kept as JS keeps them: `V`.
use indexmap::IndexMap;
use serde_json::{json, Value};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Clone, Debug, Default)]
pub enum V {
    #[default]
    U,
    Null,
    B(bool),
    N(f64),
    S(Rc<str>),
    A(Arr),
    O(Obj),
}

#[derive(Clone, Debug, Default)]
pub struct Arr(pub Rc<RefCell<Vec<V>>>);
#[derive(Clone, Debug, Default)]
pub struct Obj(pub Rc<RefCell<OData>>);
#[derive(Debug, Default)]
pub struct OData { pub m: IndexMap<String, V>, pub hidden: HashMap<String, V> }

impl V {
    pub fn s(x: &str) -> V { V::S(Rc::from(x)) }
    pub fn truthy(&self) -> bool {
        match self { V::U | V::Null => false, V::B(b) => *b, V::N(n) => *n != 0.0 && !n.is_nan(), V::S(s) => !s.is_empty(), _ => true }
    }
    pub fn is_nullish(&self) -> bool { matches!(self, V::U | V::Null) }
    pub fn is_undef(&self) -> bool { matches!(self, V::U) }
    /// The string, where it is one.
    pub fn as_str(&self) -> Option<&str> { if let V::S(s) = self { Some(s) } else { None } }
    /// The string, "" where it is none (for tests that a missing value fails anyway).
    pub fn st(&self) -> &str { self.as_str().unwrap_or("") }
    pub fn obj(&self) -> Option<&Obj> { if let V::O(o) = self { Some(o) } else { None } }
    pub fn arr(&self) -> Option<&Arr> { if let V::A(a) = self { Some(a) } else { None } }
    pub fn num(&self) -> Option<f64> { if let V::N(n) = self { Some(*n) } else { None } }
    /// a?.k
    pub fn get(&self, k: &str) -> V { match self { V::O(o) => o.get(k), V::A(a) if k == "length" => V::N(a.len() as f64), V::S(s) if k == "length" => V::N(crate::js::len16(s) as f64), _ => V::U } }
    /// Identity (===) for objects and arrays, value for the rest.
    pub fn same(&self, b: &V) -> bool {
        match (self, b) {
            (V::O(x), V::O(y)) => Rc::ptr_eq(&x.0, &y.0),
            (V::A(x), V::A(y)) => Rc::ptr_eq(&x.0, &y.0),
            (V::U, V::U) | (V::Null, V::Null) => true,
            (V::B(x), V::B(y)) => x == y,
            (V::N(x), V::N(y)) => x == y,
            (V::S(x), V::S(y)) => x == y,
            _ => false,
        }
    }
    /// `a ?? b`
    pub fn or_else(self, b: impl FnOnce() -> V) -> V { if self.is_nullish() { b() } else { self } }
    /// `a || b`
    pub fn or(self, b: impl FnOnce() -> V) -> V { if self.truthy() { self } else { b() } }
    pub fn to_json(&self) -> Value {
        match self {
            V::U | V::Null => Value::Null,
            V::B(b) => json!(b),
            V::N(n) => num_json(*n),
            V::S(s) => json!(s.as_ref()),
            V::A(a) => Value::Array(a.0.borrow().iter().map(|x| match x { V::U => Value::Null, _ => x.to_json() }).collect()),
            V::O(o) => o.to_json(),
        }
    }
    /// A plain JSON value as a fresh JS value (objects and arrays new).
    pub fn from_json(v: &Value) -> V {
        match v {
            Value::Null => V::Null,
            Value::Bool(b) => V::B(*b),
            Value::Number(n) => V::N(n.as_f64().unwrap()),
            Value::String(s) => V::s(s),
            Value::Array(a) => V::A(Arr::from(a.iter().map(V::from_json).collect())),
            Value::Object(o) => { let r = Obj::new(); for (k, x) in o { r.set(k, V::from_json(x)); } V::O(r) }
        }
    }
}

pub fn num_json(n: f64) -> Value {
    if n.is_nan() || n.is_infinite() { return Value::Null; }
    if n.fract() == 0.0 && n.abs() < 9.007_199_254_740_992e15 { if n == 0.0 { return json!(0) } return json!(n as i64); }
    json!(n)
}

impl From<&str> for V { fn from(x: &str) -> V { V::s(x) } }
impl From<String> for V { fn from(x: String) -> V { V::S(Rc::from(x.as_str())) } }
impl From<&String> for V { fn from(x: &String) -> V { V::s(x) } }
impl From<bool> for V { fn from(x: bool) -> V { V::B(x) } }
impl From<f64> for V { fn from(x: f64) -> V { V::N(x) } }
impl From<Obj> for V { fn from(x: Obj) -> V { V::O(x) } }
impl From<&Obj> for V { fn from(x: &Obj) -> V { V::O(x.clone()) } }
impl From<Arr> for V { fn from(x: Arr) -> V { V::A(x) } }
/// None is null (the JS `?? null` most of the port's optional strings end in).
impl From<Option<String>> for V { fn from(x: Option<String>) -> V { match x { Some(s) => V::from(s), None => V::Null } } }
impl From<Option<&str>> for V { fn from(x: Option<&str>) -> V { match x { Some(s) => V::s(s), None => V::Null } } }
impl From<Option<Obj>> for V { fn from(x: Option<Obj>) -> V { match x { Some(s) => V::O(s), None => V::Null } } }

impl Obj {
    pub fn new() -> Obj { Obj(Rc::new(RefCell::new(OData::default()))) }
    pub fn get(&self, k: &str) -> V {
        let d = self.0.borrow();
        d.m.get(k).cloned().or_else(|| d.hidden.get(k).cloned()).unwrap_or(V::U)
    }
    pub fn gs(&self, k: &str) -> Option<String> { self.get(k).as_str().map(|s| s.to_string()) }
    pub fn t(&self, k: &str) -> bool { self.get(k).truthy() }
    /// `k in o`
    pub fn has(&self, k: &str) -> bool { let d = self.0.borrow(); d.m.contains_key(k) || d.hidden.contains_key(k) }
    /// `o.k = v` (strict mode: a read-only property throws, as JS's module code does)
    pub fn set(&self, k: &str, v: impl Into<V>) {
        let v = v.into();
        let mut d = self.0.borrow_mut();
        if d.hidden.contains_key(k) { panic!("{}", JsThrow(format!("Cannot assign to read only property '{}' of object '#<Object>'", k))); }
        if let Some(x) = d.m.get_mut(k) { *x = v; } else { d.m.insert(k.to_string(), v); }
    }
    /// `Object.defineProperty(o, k, { value, enumerable: false })`: read-only, not configurable.
    pub fn define_hidden(&self, k: &str, v: impl Into<V>) {
        let v = v.into();
        let mut d = self.0.borrow_mut();
        if let Some(x) = d.hidden.get(k) {
            if !x.same(&v) { panic!("{}", JsThrow(format!("Cannot redefine property: {}", k))); }
            return;
        }
        d.m.shift_remove(k);
        d.hidden.insert(k.to_string(), v);
    }
    /// `delete o.k`
    pub fn del(&self, k: &str) {
        let mut d = self.0.borrow_mut();
        if d.hidden.contains_key(k) { panic!("{}", JsThrow(format!("Cannot delete property '{}' of #<Object>", k))); }
        d.m.shift_remove(k);
    }
    /// `{ ...o }`
    pub fn spread(&self) -> Obj {
        let r = Obj::new();
        r.0.borrow_mut().m = self.0.borrow().m.clone();
        r
    }
    /// `Object.assign(o, src)` / `{ ...o, ...src }` onto o
    pub fn assign(&self, src: &Obj) {
        let kv: Vec<(String, V)> = src.0.borrow().m.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
        for (k, v) in kv { self.set(&k, v); }
    }
    pub fn keys(&self) -> Vec<String> { crate::js::object_key_order(self.0.borrow().m.keys().map(|k| k.as_str())).into_iter().map(|s| s.to_string()).collect() }
    pub fn same(&self, b: &Obj) -> bool { Rc::ptr_eq(&self.0, &b.0) }
    pub fn to_json(&self) -> Value {
        let d = self.0.borrow();
        let mut m = serde_json::Map::new();
        for (k, v) in &d.m { if !v.is_undef() { m.insert(k.clone(), v.to_json()); } }
        Value::Object(m)
    }
    pub fn arr(&self, k: &str) -> Arr { match self.get(k) { V::A(a) => a, _ => Arr::default() } }
    pub fn o(&self, k: &str) -> Option<Obj> { self.get(k).obj().cloned() }
}

impl Arr {
    pub fn new() -> Arr { Arr(Rc::new(RefCell::new(vec![]))) }
    pub fn from(v: Vec<V>) -> Arr { Arr(Rc::new(RefCell::new(v))) }
    pub fn len(&self) -> usize { self.0.borrow().len() }
    pub fn is_empty(&self) -> bool { self.len() == 0 }
    pub fn push(&self, v: impl Into<V>) { self.0.borrow_mut().push(v.into()); }
    pub fn at(&self, i: usize) -> V { self.0.borrow().get(i).cloned().unwrap_or(V::U) }
    pub fn items(&self) -> Vec<V> { self.0.borrow().clone() }
    pub fn strs(&self) -> Vec<String> { self.0.borrow().iter().map(|x| x.st().to_string()).collect() }
    pub fn objs(&self) -> Vec<Obj> { self.0.borrow().iter().filter_map(|x| x.obj().cloned()).collect() }
    pub fn of_strs<S: AsRef<str>>(v: &[S]) -> Arr { Arr::from(v.iter().map(|s| V::s(s.as_ref())).collect()) }
    pub fn same(&self, b: &Arr) -> bool { Rc::ptr_eq(&self.0, &b.0) }
}

/// A JS error thrown (TypeError, Error): the panic payload the port's entry points turn back into the message.
#[derive(Debug)]
pub struct JsThrow(pub String);
impl std::fmt::Display for JsThrow { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "\u{1}JS\u{1}{}", self.0) } }

/// Run `f`, a JS throw coming back as Err(message).
pub fn catching<T>(f: impl FnOnce() -> T) -> Result<T, String> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        Ok(v) => Ok(v),
        Err(p) => {
            let msg = p.downcast_ref::<String>().cloned().or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
            match msg.strip_prefix("\u{1}JS\u{1}") { Some(m) => Err(m.to_string()), None => std::panic::resume_unwind(Box::new(msg)) }
        }
    }
}
pub fn throw(msg: impl Into<String>) -> ! { panic!("{}", JsThrow(msg.into())) }

/// `{ k: v, ... }` in that key order.
#[macro_export]
macro_rules! jo {
    () => { $crate::text::translate::v::Obj::new() };
    ($($k:literal : $v:expr),+ $(,)?) => {{
        let o = $crate::text::translate::v::Obj::new();
        $( o.set($k, $crate::text::translate::v::V::from($v)); )+
        o
    }};
}
