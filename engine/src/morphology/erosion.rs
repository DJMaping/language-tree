//! js/engine/morphology/erosion.js: watching a paradigm collapse, and naming what did it. Observes the lexicon after
//! the sound changes have run: which cells fell together in each class, the change (or the levelling) that did it,
//! and how much inflection is left.
use crate::js::{self, JsStr};
use crate::morphology::paradigm::{class_is, is_mood_cell, is_paradigm_entry};
use crate::types::{truthy, Entry, History, HistoryStep, Paradigm};
use indexmap::{IndexMap, IndexSet};
use serde_json::{json, Map, Value};

/// A merger: `{cls, ipa, cells}`, and in a report the cause's fields and `isNew` after them (an ordered object).
pub type Merger = Map<String, Value>;

/// `findSyncretism(paradigm)`: the cells that have fallen together, in each class.
pub fn find_syncretism(paradigm: Option<&Paradigm>) -> Vec<Merger> {
    let Some(p) = paradigm else { return vec![] };
    let mut out = vec![];
    for (cls, c) in &p.classes {
        let mut by_form: IndexMap<&str, Vec<String>> = IndexMap::new();
        for (cell, v) in &c.cells {
            let k = v.key.as_deref().unwrap_or(&v.ipa);
            by_form.entry(k).or_default().push(cell.clone());
        }
        for (key, cells) in by_form {
            if cells.len() > 1 {
                let mut sorted = cells.clone();
                js::sort_default(&mut sorted);
                let mut m = Map::new();
                m.insert("cls".into(), json!(cls));
                m.insert("ipa".into(), json!(key));
                m.insert("cells".into(), json!(sorted));
                out.push(m);
            }
        }
    }
    out
}

/// `year ?? x`. A step's year is never nullish in a live state: one the engine could not date is NaN, which `??` keeps
/// (and every comparison with it is false), and NaN is what a null year reads as here (types.rs nan_null).
fn year_or(s: &HistoryStep, _d: f64) -> f64 { s.year }

fn pick_later<'a>(a: Option<&'a HistoryStep>, b: Option<&'a HistoryStep>) -> Option<&'a HistoryStep> {
    match (a, b) {
        (None, b) => b,
        (a, None) => a,
        (Some(a), Some(b)) => if year_or(a, f64::NEG_INFINITY) >= year_or(b, f64::NEG_INFINITY) { Some(a) } else { Some(b) },
    }
}

/// `attributeMerger(histories, cellIdA, cellIdB)`: the change that made two cells homophonous (None: no history).
pub fn attribute_merger(histories: &IndexMap<String, History>, a: &str, b: &str) -> Option<Map<String, Value>> {
    let (a, b) = (histories.get(a)?, histories.get(b)?);
    let obj = |v: Value| v.as_object().unwrap().clone();
    if a.proto_form == b.proto_form {
        return Some(obj(json!({"cause": "never-distinct", "note": "these cells were identical in the proto-language \u{2014} the distinction was never made"})));
    }
    let steps_a: Vec<&HistoryStep> = a.steps.iter().map(|s| &**s).filter(|s| s.applied).collect();
    let steps_b: Vec<&HistoryStep> = b.steps.iter().map(|s| &**s).filter(|s| s.applied).collect();
    let seq_a: Vec<&str> = std::iter::once(a.proto_form.as_str()).chain(steps_a.iter().map(|s| s.to.as_str())).collect();
    let seq_b: Vec<&str> = std::iter::once(b.proto_form.as_str()).chain(steps_b.iter().map(|s| s.to.as_str())).collect();
    let (mut i, mut j) = (0usize, 0usize);
    while i < seq_a.len() && j < seq_b.len() {
        if seq_a[i] == seq_b[j] {
            let last_a = if i > 0 { Some(steps_a[i - 1]) } else { None };
            let last_b = if j > 0 { Some(steps_b[j - 1]) } else { None };
            let Some(c) = pick_later(last_a, last_b) else {
                return Some(obj(json!({"cause": "never-distinct", "note": "identical from the start"})));
            };
            let analogical = c.category.as_deref() == Some("analogy");
            let note = if analogical { format!("{} \u{2014} speakers levelled the distinction away, not a sound change", c.label) } else { format!("{} made them homophonous", c.label) };
            return Some(obj(json!({"cause": if analogical { "analogy" } else { "sound-change" }, "ruleId": c.rule_id, "label": c.label,
                "year": if c.year.is_nan() { Value::Null } else { json!(c.year) }, "stageId": c.stage_id, "note": note})));
        }
        let ya = if i < steps_a.len() { year_or(steps_a[i], f64::INFINITY) } else { f64::INFINITY };
        let yb = if j < steps_b.len() { year_or(steps_b[j], f64::INFINITY) } else { f64::INFINITY };
        if ya <= yb { i += 1; } else { j += 1; }
        if ya == f64::INFINITY && yb == f64::INFINITY { break; }
    }
    Some(obj(json!({"cause": "unknown", "note": "the two forms coincide but no single change accounts for it"})))
}

/// What confirmAcrossClass returns: `{confirmed, checked, held?}`.
pub fn confirm_across_class(merger: &Value, entries: &[Entry], inflect: Option<&dyn Fn(&Entry, &str, &str) -> Option<String>>, sample_size: usize) -> Value {
    let Some(inflect) = inflect else { return json!({"confirmed": null, "checked": 0}) };
    let cls = merger.get("cls").map(|c| c.js_str()).unwrap_or_default();
    let members: Vec<&Entry> = entries.iter().filter(|e| class_is(e, &cls) && !is_paradigm_entry(e) && e.derived_from.is_none() && !truthy(e.get("wider"))).collect();
    if members.len() <= 1 { return json!({"confirmed": true, "checked": members.len()}); }
    let step = std::cmp::max(1, members.len() / sample_size);
    let cells: Vec<String> = merger.get("cells").and_then(|c| c.as_array()).map(|a| a.iter().map(|x| x.js_str()).collect()).unwrap_or_default();
    let (mut checked, mut held) = (0usize, 0usize);
    let mut i = 0;
    while i < members.len() && checked < sample_size {
        let forms: Vec<Option<String>> = cells.iter().map(|cell| inflect(members[i], &cls, cell)).collect();
        if !forms.iter().any(|f| f.is_none()) {
            checked += 1;
            let set: IndexSet<&String> = forms.iter().map(|f| f.as_ref().unwrap()).collect();
            if set.len() == 1 { held += 1; }
        }
        i += step;
    }
    json!({"confirmed": checked > 0 && held == checked, "checked": checked, "held": held})
}

/// `inflectionalSurvival(paradigm)`: `{survival, cells, distinct, classes, dropped}` (`{survival: null, classes: 0}`
/// with no paradigm).
pub fn inflectional_survival(paradigm: Option<&Paradigm>) -> Map<String, Value> {
    let Some(p) = paradigm else { return json!({"survival": null, "classes": 0}).as_object().unwrap().clone() };
    let (mut cells, mut distinct, mut classes, mut dropped) = (0.0, 0.0, 0.0, 0.0);
    for c in p.classes.values() {
        let names: Vec<&String> = c.cells.keys().filter(|n| !is_mood_cell(n)).collect();
        let base_truthy = c.base_cells.is_some_and(|b| b != 0.0 && !b.is_nan());
        if names.is_empty() && !base_truthy { continue; }
        classes += 1.0;
        let base = c.base_cells.unwrap_or(names.len() as f64);
        cells += base;
        dropped += crate::jsmath::max(0.0, base - names.len() as f64);
        let set: IndexSet<&str> = names.iter().map(|n| { let x = &c.cells[*n]; x.key.as_deref().unwrap_or(&x.ipa) }).collect();
        distinct += set.len() as f64;
    }
    let survival = if cells != 0.0 && !f64::is_nan(cells) { json!(distinct / cells) } else { Value::Null };
    json!({"survival": survival, "cells": cells, "distinct": distinct, "classes": classes, "dropped": dropped}).as_object().unwrap().clone()
}

fn merger_key(m: &Merger) -> String {
    let cells: Vec<String> = m["cells"].as_array().unwrap().iter().map(|x| x.js_str()).collect();
    format!("{}|{}", m["cls"].js_str(), cells.join("+"))
}

/// `erosionReport(paradigm, histories, parentParadigm)`.
pub fn erosion_report(paradigm: Option<&Paradigm>, histories: &IndexMap<String, History>, parent: Option<&Paradigm>) -> Value {
    let mut mergers: Vec<Merger> = find_syncretism(paradigm).into_iter().map(|mut m| {
        let cls = m["cls"].js_str();
        let cells = m["cells"].as_array().unwrap();
        let a = cells.first().map(|x| x.js_str()).unwrap_or_else(|| "undefined".into());
        let b = cells.get(1).map(|x| x.js_str()).unwrap_or_else(|| "undefined".into());
        if let Some(cause) = attribute_merger(histories, &format!("para:{}:{}", cls, a), &format!("para:{}:{}", cls, b)) {
            for (k, v) in cause { m.insert(k, v); }
        }
        m
    }).collect();
    let before: IndexSet<String> = match parent { Some(pp) => find_syncretism(Some(pp)).iter().map(merger_key).collect(), None => IndexSet::new() };
    for m in mergers.iter_mut() {
        let is_new = !before.contains(&merger_key(m)) && parent.is_some_and(|pp| pp.classes.contains_key(&m["cls"].js_str()));
        m.insert("isNew".into(), json!(is_new));
    }
    let survival = inflectional_survival(paradigm);
    let parent_survival = parent.map(|pp| inflectional_survival(Some(pp)));
    let mut out = Map::new();
    out.insert("mergers".into(), json!(mergers));
    let new_mergers: Vec<&Merger> = mergers.iter().filter(|m| m["isNew"] == json!(true)).collect();
    out.insert("newMergers".into(), json!(new_mergers));
    let s_val = survival.get("survival").cloned().unwrap_or(Value::Null);
    for (k, v) in survival { out.insert(k, v); }
    let lost = match &parent_survival {
        Some(ps) if !s_val.is_null() && !ps["survival"].is_null() => json!(js::str_to_num(&js::to_fixed(ps["survival"].as_f64().unwrap() - s_val.as_f64().unwrap(), 3))),
        _ => Value::Null,
    };
    out.insert("lostSinceParent".into(), lost);
    Value::Object(out)
}

/// `String(x)` for a key that may be absent.
fn tpl(v: Option<&Value>) -> String { v.map_or("undefined".into(), |x| x.js_str()) }
fn num(v: Option<&Value>) -> f64 { v.and_then(|x| x.as_f64()).unwrap_or(f64::NAN) }

/// `formatErosion(report)`: the summary for the CLI.
pub fn format_erosion(report: &Value) -> String {
    let mut l: Vec<String> = vec![];
    if report.get("survival").map_or(true, |s| s.is_null()) { return "(no inflectional morphology)".into(); }
    l.push(format!("Inflection retained: {}%  ({}/{} cells distinct across {} classes)", js::to_fixed(num(report.get("survival")) * 100.0, 0),
        tpl(report.get("distinct")), tpl(report.get("cells")), tpl(report.get("classes"))));
    if truthy(report.get("lostSinceParent")) { l.push(format!("Lost since the parent stage: {} percentage points", js::to_fixed(num(report.get("lostSinceParent")) * 100.0, 0))); }
    let mergers: Vec<Value> = report.get("mergers").and_then(|m| m.as_array()).cloned().unwrap_or_default();
    if mergers.is_empty() { l.push("No syncretism yet \u{2014} every cell is still distinct.".into()); return l.join("\n"); }
    l.push(String::new());
    l.push("Syncretism:".into());
    for m in mergers.iter().take(14) {
        let cells: Vec<String> = m.get("cells").and_then(|c| c.as_array()).map(|a| a.iter().map(|x| x.js_str()).collect()).unwrap_or_default();
        l.push(format!("  {}  {}   /{}/{}", tpl(m.get("cls")), cells.join(" = "), tpl(m.get("ipa")), if truthy(m.get("isNew")) { "   \u{2190} new here" } else { "" }));
        let year = match m.get("year") { Some(y) if !y.is_null() => format!(" (c. {})", y.js_str()), _ => String::new() };
        let cause = m.get("cause").and_then(|c| c.as_str());
        if cause == Some("sound-change") { l.push(format!("      caused by: {}{}", tpl(m.get("label")), year)); }
        else if cause == Some("analogy") { l.push(format!("      levelled by speakers: {}{}", tpl(m.get("label")), year)); }
        else if truthy(m.get("note")) { l.push(format!("      {}", tpl(m.get("note")))); }
    }
    let by_analogy = mergers.iter().filter(|m| m.get("cause").and_then(|c| c.as_str()) == Some("analogy")).count();
    if by_analogy > 0 { l.push(format!("\n  {} of {} mergers are analogical rather than phonological.", by_analogy, mergers.len())); }
    if mergers.len() > 14 { l.push(format!("  \u{2026}and {} more", mergers.len() - 14)); }
    l.join("\n")
}
