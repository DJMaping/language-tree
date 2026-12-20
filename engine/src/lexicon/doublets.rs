//! js/engine/lexicon/doublets.js: the same word arriving twice, wearing different amounts of wear (chief and
//! chef). Found for free: within one family a donor and a recipient descend from one proto, so they use the same
//! entry ids; two entries reducing to one key are two arrivals of one word.
use crate::js::{locale_compare, num_to_string, or_cmp, ord, JsStr};
use crate::types::{truthy, Entry, History};
use indexmap::{IndexMap, IndexSet};
use serde_json::{json, Map, Value};
use std::collections::HashSet;

/// `/^(?:cmp:|para:)|^r\d{4}/`
fn entry_id(s: &str) -> bool {
    if s.starts_with("cmp:") || s.starts_with("para:") { return true; }
    let b = s.as_bytes();
    b.len() >= 5 && b[0] == b'r' && b[1..5].iter().all(|c| c.is_ascii_digit())
}

/// A value as a template literal writes it (undefined for an absent key).
fn tmpl(v: Option<&Value>) -> String { v.map_or("undefined".into(), |v| v.js_str()) }
fn loan(e: &Entry) -> Option<&Value> { e.loan().filter(|l| truthy(Some(l))) }

/// The entry this one is a second arrival OF: its own id, or for a loan the donor's entry id the loan id embeds.
pub fn source_root_of(entry: &Entry) -> Option<String> {
    let id = entry.id.as_str();
    if id.is_empty() { return None; }
    if let Some(b) = entry.loan().and_then(|l| l.get("borrowingId")).filter(|b| truthy(Some(b))) {
        let prefix = format!("loan:{}:", b.js_str());
        if let Some(rest) = id.strip_prefix(&prefix) { return if rest.is_empty() { None } else { Some(rest.to_string()) }; }
    }
    if id.starts_with("loan:") {
        let parts: Vec<&str> = id.split(':').collect();
        for i in 1..parts.len() {
            let rest = parts[i..].join(":");
            if entry_id(&rest) { return Some(rest); }
        }
        return None;
    }
    if entry_id(id) { Some(id.to_string()) } else { None }
}

/// The route by which an entry reached this language: `{kind, year, from?, label}` (year and from as the loan
/// has them, absent when it has not).
pub fn route_of(entry: &Entry) -> Value {
    let Some(l) = loan(entry) else { return json!({ "kind": "inherited", "year": null, "label": "inherited" }) };
    let mut o = Map::new();
    let learned = truthy(l.get("learned"));
    o.insert("kind".into(), json!(if learned { "learned" } else { "borrowed" }));
    if let Some(y) = l.get("year") { o.insert("year".into(), y.clone()); }
    if let Some(f) = l.get("from") { o.insert("from".into(), f.clone()); }
    let label = if learned {
        let src = l.get("classicalSource").filter(|v| truthy(Some(v))).or(l.get("from"));
        format!("learned, from {}", tmpl(src))
    } else { format!("borrowed from {}", tmpl(l.get("from"))) };
    o.insert("label".into(), json!(label));
    Value::Object(o)
}

/// `bornOf`: a language id (`loan.from`) to its birth year, or None.
pub type BornOf<'a> = &'a dyn Fn(&Value) -> Option<f64>;

/// Every doublet set in one stage (`state.entries`, `state.histories`).
pub fn find_doublets(entries: &[Entry], histories: Option<&IndexMap<String, History>>, born_of: Option<BornOf>) -> Vec<Value> {
    let mut groups: IndexMap<String, Vec<&Entry>> = IndexMap::new();
    for e in entries {
        if truthy(e.get("paradigm")) { continue; }
        let Some(key) = source_root_of(e) else { continue };
        groups.entry(key).or_default().push(e);
    }
    let mut out: Vec<(String, usize, Value)> = Vec::new();
    for (root_id, members) in groups {
        if members.len() < 2 { continue; }
        let routes: HashSet<String> = members.iter().map(|m| {
            let b = m.loan().and_then(|l| l.get("borrowingId")).filter(|v| !v.is_null()).map_or(String::new(), |v| v.js_str());
            format!("{}:{}", route_of(m)["kind"].as_str().unwrap(), b)
        }).collect();
        if routes.len() < 2 { continue; }
        let forms: HashSet<&str> = members.iter().map(|m| m.ipa.as_str()).collect();
        if forms.len() < 2 { continue; }
        let year = |e: &Entry| e.loan().and_then(|l| l.get("year")).and_then(|v| v.as_f64()).unwrap_or(f64::NEG_INFINITY);
        let mut sorted = members.clone();
        sorted.sort_by(|a, b| ord(year(a) - year(b)));
        let ms: Vec<Value> = sorted.iter().map(|m| {
            let register = match m.get("register") {
                Some(r) if truthy(Some(r)) => r.clone(),
                _ => if loan(m).is_some_and(|l| truthy(l.get("learned"))) { json!("formal") } else { Value::Null },
            };
            json!({ "id": m.id, "ipa": m.ipa, "gloss": m.gloss, "route": route_of(m), "register": register })
        }).collect();
        let n = ms.len();
        let escaped = escaped_changes(histories, &sorted, born_of);
        out.push((root_id.clone(), n, json!({ "rootId": root_id, "members": ms, "escaped": escaped })));
    }
    out.sort_by(|a, b| ord(or_cmp(b.1 as f64 - a.1 as f64, || locale_compare(&a.0, &b.0))));
    out.into_iter().map(|x| x.2).collect()
}

/// Which sound changes separate the members of a doublet set: after the donor stage existed and before the
/// borrowing arrived.
fn escaped_changes(histories: Option<&IndexMap<String, History>>, sorted: &[&Entry], born_of: Option<BornOf>) -> Vec<Value> {
    let Some(histories) = histories else { return Vec::new() };
    let (first, last) = (sorted[0], sorted[sorted.len() - 1]);
    let Some(l) = loan(last) else { return Vec::new() };
    let arrived = l.get("year").and_then(|v| v.as_f64());
    let donor_born = born_of.and_then(|f| f(l.get("from").unwrap_or(&Value::Null)));
    let (Some(arrived), Some(donor_born)) = (arrived, donor_born) else { return Vec::new() };
    let steps_of = |e: &Entry| histories.get(&e.id).map(|h| h.steps.iter().filter(|s| s.applied).collect::<Vec<_>>()).unwrap_or_default();
    let late: HashSet<&str> = steps_of(last).iter().map(|s| s.rule_id.as_str()).collect();
    let mut seen: IndexSet<&str> = IndexSet::new();
    let mut out: Vec<(f64, Value)> = Vec::new();
    for s in steps_of(first) {
        if late.contains(s.rule_id.as_str()) || seen.contains(s.rule_id.as_str()) { continue; }
        if s.year < donor_born || s.year > arrived { continue; } // (a live undated step is NaN, which `s.year == null` does not catch: it passes both comparisons)
        seen.insert(&s.rule_id);
        out.push((s.year, json!({ "ruleId": s.rule_id, "label": s.label, "year": s.year, "from": s.from, "to": s.to })));
    }
    out.sort_by(|a, b| ord(a.0 - b.0));
    out.into_iter().map(|x| x.1).collect()
}

/// `${x}` of a year (number, null...).
fn year_str(v: &Value) -> String { v.js_str() }

/// One doublet set as a sentence a reader can use.
pub fn describe_doublet(set: &Value) -> String {
    let forms: Vec<String> = set["members"].as_array().unwrap().iter().map(|m| {
        let r = &m["route"];
        let y = match r.get("year") { Some(v) if !v.is_null() => format!(" c.{}", year_str(v)), _ => String::new() };
        format!("{} ({}{})", tmpl(m.get("ipa")), tmpl(r.get("label")), y)
    }).collect();
    let head = format!("{} — the same word twice", forms.join("  /  "));
    let esc = set["escaped"].as_array().unwrap();
    if esc.is_empty() { return head + "."; }
    let named: Vec<String> = esc.iter().take(3).map(|s| {
        let y = match s.get("year") { Some(v) if !v.is_null() => format!(" (c.{})", year_str(v)), _ => String::new() };
        format!("{}{}", tmpl(s.get("label")), y)
    }).collect();
    let more = if esc.len() > 3 { format!(", and {} more", esc.len() - 3) } else { String::new() };
    format!("{}; the later arrival escaped {}{}.", head, named.join(", "), more)
}

/// Summary line for the CLI and the earth report.
pub fn format_doublets(sets: &[Value], limit: f64) -> String {
    if sets.is_empty() { return "No doublets — nothing has entered this language twice.".into(); }
    let mut l = vec![format!("{} doublet set{}:", sets.len(), if sets.len() == 1 { "" } else { "s" })];
    let n = if limit.is_nan() { 0 } else { crate::jsmath::max(0.0, limit) as usize };
    for s in sets.iter().take(n) { l.push(format!("  \"{}\"  {}", tmpl(s["members"][0].get("gloss")), describe_doublet(s))); }
    if sets.len() as f64 > limit { l.push(format!("  …and {} more", num_to_string(sets.len() as f64 - limit))); }
    l.join("\n")
}
