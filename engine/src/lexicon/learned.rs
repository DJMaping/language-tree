//! js/engine/lexicon/learned.js: the classical source, a language's own written ancestor borrowed from again in
//! waves (French fragile beside frêle), at known dates and so at known depths of sound change.
use super::doublets::source_root_of;
use crate::js::{num_to_string, ord, JsStr};
use crate::jsmath;
use crate::types::{truthy, Entry};
use crate::fx::IndexSet;
use serde_json::{json, Map, Value};
use crate::fx::{HashMap, HashSet};

/// `x ?? y` over JSON (null and absent both give way).
fn nn<'a>(v: Option<&'a Value>) -> Option<&'a Value> { v.filter(|v| !v.is_null()) }
fn num(v: Option<&Value>) -> f64 { v.and_then(|v| v.as_f64()).unwrap_or(f64::NAN) }

/// The learned-borrowing events a family's classical source makes (`cfg.classical`), one wave per `everyYears` in
/// every descendant of the source while it lives. `tree` is the doc's languages.
pub fn expand_classical_source(cfg: &Value, tree: &[Value], present_year: f64) -> Vec<Value> {
    let Some(spec) = nn(cfg.get("classical")) else { return Vec::new() };
    let Some(source_id) = spec.get("sourceId").filter(|v| truthy(Some(v))) else { return Vec::new() };
    let by_id = |id: &Value| tree.iter().rev().find(|l| l.get("id") == Some(id));
    let Some(source) = by_id(source_id) else { return Vec::new() };
    let from = num(nn(spec.get("from")).or(nn(source.get("died"))).or(source.get("born")));
    let to = nn(spec.get("to")).map_or(present_year, |v| num(Some(v)));
    let every = jsmath::max(100.0, nn(spec.get("everyYears")).map_or(500.0, |v| num(Some(v))));
    let strength = nn(spec.get("strength")).cloned().unwrap_or(json!(1));
    let mut descendants: IndexSet<String> = IndexSet::default();
    let mut stack: Vec<Value> = vec![source_id.clone()];
    while let Some(id) = stack.pop() {
        for l in tree {
            if l.get("parentId") != Some(&id) && l.get("secondaryParentId") != Some(&id) { continue; }
            let lid = l.get("id").map_or(String::new(), |v| v.js_str());
            if descendants.contains(&lid) { continue; }
            descendants.insert(lid);
            stack.push(l.get("id").cloned().unwrap_or(Value::Null));
        }
    }
    let name = source.get("name").map_or("undefined".into(), |v| v.js_str());
    let mut out: Vec<(f64, Value)> = Vec::new();
    for id in &descendants {
        let Some(node) = tree.iter().rev().find(|l| l.get("id").and_then(|v| v.as_str()) == Some(id)) else { continue };
        let a0 = jsmath::max(num(node.get("born")), from);
        let a1 = jsmath::min(nn(node.get("died")).map_or(present_year, |v| num(Some(v))), to);
        if !(a1 > a0) { continue; }
        let mut y = a0 + jsmath::round(every / 2.0);
        while y < a1 {
            let mut o = Map::new();
            o.insert("id".into(), json!(format!("learned:{}:{}", id, num_to_string(y))));
            o.insert("fromId".into(), source_id.clone());
            o.insert("toId".into(), json!(id));
            o.insert("year".into(), json!(jsmath::round(y)));
            o.insert("kind".into(), json!("superstrate"));
            o.insert("strength".into(), strength.clone());
            o.insert("label".into(), json!(format!("learned borrowing from {}", name)));
            o.insert("learned".into(), json!(true));
            out.push((jsmath::round(y), Value::Object(o)));
            y += every;
        }
    }
    out.sort_by(|a, b| ord(a.0 - b.0));
    out.into_iter().map(|x| x.1).collect()
}

/// Mark a learned borrowing's loans: formal register, `loan.learned`, `loan.classicalSource`.
pub fn mark_learned(loans: &[Entry], borrowing: &Value) -> Vec<Entry> {
    if !truthy(borrowing.get("learned")) { return loans.to_vec(); }
    loans.iter().map(|e| {
        let mut e = e.clone();
        e.rest.insert("register".into(), json!("formal"));
        let mut l: Map<String, Value> = match e.rest.get("loan") { Some(Value::Object(m)) => m.clone(), _ => Map::new() };
        l.insert("learned".into(), json!(true));
        match borrowing.get("fromId") { Some(f) => { l.insert("classicalSource".into(), f.clone()); } None => { l.shift_remove("classicalSource"); } }
        e.rest.insert("loan".into(), Value::Object(l));
        e
    }).collect()
}

/// A learned wave does not bring back a word the language already took learnedly, nor one it still has unchanged.
pub fn drop_already_borrowed(loans: &[Entry], existing: &[Entry], borrowing: &Value) -> Vec<Entry> {
    // (nor does a contact that goes on into the next stage bring again what its earlier part brought)
    let mut brought: HashSet<String> = HashSet::default();
    if truthy(borrowing.get("wordsOnly")) {
        let from = borrowing.get("fromId").and_then(|v| v.as_str());
        for e in existing.iter().filter(|e| e.loan().is_some_and(|l| from.is_some() && l.get("from").and_then(|v| v.as_str()) == from)) {
            if let Some(k) = source_root_of(e) { brought.insert(k); }
        }
    }
    let loans: Vec<Entry> = loans.iter().filter(|e| source_root_of(e).map_or(true, |k| !brought.contains(&k))).cloned().collect();
    if !truthy(borrowing.get("learned")) || loans.is_empty() { return loans; }
    let mut held: HashSet<String> = HashSet::default();
    let mut native: HashMap<&str, &str> = HashMap::default();
    for e in existing {
        let loan = e.loan().filter(|l| truthy(Some(l)));
        if loan.is_none() { native.insert(&e.id, &e.ipa); }
        if !loan.is_some_and(|l| truthy(l.get("learned"))) { continue; }
        if let Some(k) = source_root_of(e) { held.insert(k); }
    }
    loans.iter().filter(|e| match source_root_of(e) {
        None => true,
        Some(k) => !held.contains(&k) && native.get(k.as_str()).map_or(true, |f| *f != e.ipa),
    }).cloned().collect()
}
