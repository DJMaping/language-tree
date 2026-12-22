//! js/engine/morphology/irregular.js: irregular paradigms (a class of one for the commonest verbs and nouns),
//! suppletion (a slot taking another verb's forms: went, was, people) and the renewal of irregular classes whose
//! owner was replaced.
use crate::features::word_to_ipa;
use crate::jsmath;
use crate::lexicon::roots::{class_of, SUPPLETION_CANDIDATES};
use crate::morphology::paradigm::{cell_id_of, is_irregular_class, is_paradigm_entry, parse_cell_id};
use crate::phonology::phonotactics::{syllabify, PtView};
use crate::phonology::romanise::Romanisation;
use crate::rng::Rng;
use crate::text::sentence::{inflect, SState};
use crate::types::{truthy, Cell, Entry, Paradigm, Word};
use crate::fx::{IndexMap, IndexSet};
use serde_json::{json, Map, Value};
use crate::fx::HashMap;

pub const IRREGULAR_VERBS: &[&str] = SUPPLETION_CANDIDATES;
pub const IRREGULAR_NOUNS: &[&str] = &["man (human)", "woman", "child", "person", "eye", "tooth", "foot"];

/// One of SUPPLETION_SOURCES: `{from, number?, attested}`.
pub struct Source { pub from: &'static [&'static str], pub number: bool, pub attested: &'static str }
pub const SUPPLETION_SOURCES: &[(&str, Source)] = &[
    ("go", Source { from: &["walk", "leave", "travel", "be"], number: false, attested: "English went, once the past of wend; French vais from Latin vadere \"hurry\", irai from ire; Spanish fue, the past of ser \"be\"" }),
    ("be", Source { from: &["stand", "stay", "live", "sit", "become"], number: false, attested: "Spanish estar from Latin stare \"stand\"; English was from wesan \"dwell, remain\"; Latin fui from *bʰuH- \"grow, become\"" }),
    ("come", Source { from: &["arrive", "go"], number: false, attested: "the verbs of coming and going lend each other forms (Veselinova): Old Irish tic \"comes\", tānic \"came\"" }),
    ("say", Source { from: &["speak", "tell", "talk"], number: false, attested: "Russian govorit' \"say\" with its perfective skazat'; Greek légō \"I say\", eîpon \"I said\"" }),
    ("see", Source { from: &["know"], number: false, attested: "Greek horáō \"I see\", eîdon \"I saw\", the root of oîda \"I know\"" }),
    ("eat", Source { from: &["bite"], number: false, attested: "Greek esthíō \"I eat\", éphagon \"I ate\", from another root; verbs of eating change root more than most (Veselinova)" }),
    ("give", Source { from: &["bring"], number: false, attested: "Georgian adzlevs \"gives\" but mistsa \"gave\": a different root in the past" }),
    ("do", Source { from: &["make"], number: false, attested: "Latin facio \"make, do\" supplied the forms of fio \"become, be done\"" }),
    ("have", Source { from: &["hold"], number: false, attested: "Spanish tener \"have\" from Latin tenere \"hold\", beside haber" }),
    ("person", Source { from: &["people"], number: true, attested: "English person/people, Russian čelovek/ljudi, Polish człowiek/ludzie" }),
    ("man (human)", Source { from: &["people"], number: true, attested: "Russian čelovek \"man, person\" with ljudi \"people\"" }),
];
fn source(g: &str) -> Option<&'static Source> { SUPPLETION_SOURCES.iter().find(|(k, _)| *k == g).map(|(_, s)| s) }
/// SUPPLETION_SOURCES as the JS writes it.
pub fn sources_value() -> Value {
    Value::Object(SUPPLETION_SOURCES.iter().map(|(k, s)| {
        let mut o = Map::new();
        o.insert("from".into(), json!(s.from));
        if s.number { o.insert("number".into(), json!(true)); }
        o.insert("attested".into(), json!(s.attested));
        (k.to_string(), Value::Object(o))
    }).collect())
}

const TENSE_SUPPLETION: f64 = 0.14;
const NUMBER_SUPPLETION: f64 = 0.03;

fn cls_str(e: &Entry) -> Option<&str> { match &e.class { Some(Some(c)) => Some(c.as_str()), _ => None } }
/// `isIrregularClass(e.class)`: null and undefined are tested as "null" and "undefined".
fn irregular_cls(e: &Entry) -> bool { cls_str(e).map_or(false, is_irregular_class) }
fn paradigm_key(e: &Entry) -> bool { truthy(e.get("paradigm")) }

/// `markIrregulars(entries)`.
pub fn mark_irregulars(entries: &[Entry]) -> Vec<Entry> {
    let mut taken: IndexSet<String> = IndexSet::default();
    let mut own: IndexMap<String, String> = IndexMap::default();
    for (glosses, pos, prefix) in [(IRREGULAR_VERBS, "v", "v"), (IRREGULAR_NOUNS, "n", "n")] {
        let mut n = 0;
        for g in glosses {
            let Some(e) = entries.iter().find(|x| x.gloss == *g && x.pos == pos && !x.retired() && !paradigm_key(x) && cls_str(x).map_or(false, |c| !c.is_empty())
                && x.derived_from.is_none() && !taken.contains(&x.id)) else { continue };
            taken.insert(e.id.clone());
            n += 1;
            own.insert(e.id.clone(), format!("{}x{}", prefix, n));
        }
    }
    if own.is_empty() { return entries.to_vec(); }
    entries.iter().map(|e| match own.get(&e.id) {
        Some(c) => {
            let mut n = e.clone();
            n.rest.insert("baseClass".into(), match &e.class { Some(Some(c)) => json!(c), _ => Value::Null });
            n.class = Some(Some(c.clone()));
            n.irregular = true;
            n
        }
        None => e.clone(),
    }).collect()
}

/// planSuppletion's options.
pub struct PlanOpts { pub from: f64, pub to: Option<f64>, pub rate: f64 }

/// `planSuppletion(state, rng, {from, to, rate})`.
pub fn plan_suppletion(entries: &[Entry], paradigm: Option<&Paradigm>, rng: &mut Rng, o: &PlanOpts) -> Vec<Value> {
    let Some(p) = paradigm else { return vec![] };
    let cats = &p.categories;
    let classes = &p.classes;
    if !classes.keys().any(|k| is_irregular_class(k)) { return vec![]; }
    let years = jsmath::max(0.0, o.to.unwrap_or(o.from) - o.from);
    let k = (years / 1000.0) * o.rate;
    let live: Vec<&Entry> = entries.iter().filter(|e| !e.retired() && !paradigm_key(e)).collect();
    let mut by_gloss: HashMap<String, &Entry> = HashMap::default();
    for e in &live { by_gloss.entry(format!("{}|{}", e.gloss, e.pos)).or_insert(e); }
    let mut events = vec![];
    let slot_of = |e: &Entry| -> String {
        match e.get("suppletive").and_then(|s| s.get("slot")).filter(|s| !s.is_null()) {
            Some(s) => crate::js::JsStr::js_str(s),
            None => { let cell = parse_cell_id(&e.id).1.unwrap_or(""); if e.pos == "n" { cell.split('.').last().unwrap().to_string() } else { cell.split('.').next().unwrap().to_string() } }
        }
    };
    let done: IndexSet<String> = entries.iter().filter(|e| truthy(e.get("suppletive")) && is_paradigm_entry(e))
        .map(|e| format!("{}|{}", parse_cell_id(&e.id).0.unwrap_or("undefined"), slot_of(e))).collect();
    let tenses: Vec<String> = cats.tenses.iter().skip(1).cloned().collect();
    if !tenses.is_empty() && rng.bool(jsmath::min(0.6, TENSE_SUPPLETION * k)) {
        let verbs: Vec<&Entry> = live.iter().copied().filter(|e| e.pos == "v" && irregular_cls(e) && classes.contains_key(cls_str(e).unwrap()) && source(&e.gloss).is_some()).collect();
        if !verbs.is_empty() {
            let a = *rng.pick_weighted(&verbs, |e| if e.gloss == "be" || e.gloss == "go" { 3.0 } else { 1.0 }).unwrap();
            let tense = rng.pick(&tenses).unwrap().clone();
            let src = source(&a.gloss).unwrap();
            let donors: Vec<&Entry> = src.from.iter().filter_map(|g| by_gloss.get(&format!("{}|v", g)).copied()).filter(|e| e.id != a.id && !e.form.is_empty()).collect();
            let acls = cls_str(a).unwrap();
            if !donors.is_empty() && !done.contains(&format!("{}|{}", acls, tense)) {
                let b = donors[rng.pick_weighted_index(donors.len(), |i| 1.0 / (1.0 + i as f64)).unwrap()];
                events.push(json!({
                    "kind": "suppletion", "year": jsmath::round(o.from + years * rng.float(0.2, 0.8)), "cls": acls, "slot": tense, "lexeme": a.id, "gloss": a.gloss,
                    "donor": b.id, "donorGloss": b.gloss, "note": format!("\"{}\" took its {} forms from \"{}\"", a.gloss, tense, b.gloss), "attested": src.attested,
                }));
            }
        }
    }
    if cats.numbers.iter().any(|n| n == "PL") && rng.bool(jsmath::min(0.4, NUMBER_SUPPLETION * k)) {
        let nouns: Vec<&Entry> = live.iter().copied().filter(|e| e.pos == "n" && irregular_cls(e) && classes.contains_key(cls_str(e).unwrap()) && source(&e.gloss).map_or(false, |s| s.number)).collect();
        let a = if nouns.is_empty() { None } else { rng.pick(&nouns).copied() };
        let b = a.and_then(|a| by_gloss.get(&format!("{}|n", source(&a.gloss).unwrap().from[0])).copied());
        if let (Some(a), Some(b)) = (a, b) {
            let acls = cls_str(a).unwrap();
            if b.id != a.id && !done.contains(&format!("{}|PL", acls)) {
                events.push(json!({
                    "kind": "suppletion", "year": jsmath::round(o.from + years * rng.float(0.2, 0.8)), "cls": acls, "slot": "PL", "lexeme": a.id, "gloss": a.gloss,
                    "donor": b.id, "donorGloss": b.gloss, "note": format!("\"{}\" took \"{}\" as its plural", a.gloss, b.gloss), "attested": source(&a.gloss).unwrap().attested,
                }));
            }
        }
    }
    events
}

/// `formIn(entries, paradigm, entry, cell, phonotactics)`: the entry's form in a cell of its own class, built
/// from the class's cells as they now stand (a paradigm of that one class, without categories).
fn form_in(entries: &[Entry], paradigm: Option<&Paradigm>, entry: &Entry, cell: &str, pt: Option<&PtView>) -> Option<Word> {
    let ecls = cls_str(entry)?;
    let p = paradigm?;
    let cls = p.classes.get(ecls)?;
    let mut cells: IndexMap<String, Cell> = IndexMap::default();
    for e in entries {
        if !is_paradigm_entry(e) { continue; }
        let (c, cl) = parse_cell_id(&e.id);
        if c == Some(ecls) {
            let key = cl.map_or("undefined".to_string(), |x| x.to_string());
            cells.insert(key, Cell { form: e.form.clone(), ipa: String::new(), key: None, rest: Default::default(), key_order: Default::default() });
        }
    }
    if !cells.contains_key(cell) { return None; }
    let mut one = cls.clone();
    one.cells = cells;
    // no categories: neither prefixing test of inflect holds
    let mut cats = p.categories.clone();
    cats.person_position = String::new();
    cats.noun_class_prefix = false;
    let mut classes = IndexMap::default();
    classes.insert(ecls.to_string(), one);
    let para = Paradigm { categories: cats, classes, rest: Default::default() };
    let rom = Romanisation { map: IndexMap::default(), tone_mark: vec![], scheme: "default".into() };
    inflect(Some(entry), Some(cell), &SState { paradigm: Some(&para), entries, phonotactics: pt, romanisation: &rom, syntax: None })
}

/// applySuppletion's result.
pub struct Applied { pub entries: Vec<Entry>, pub applied: Vec<Value>, pub changed: Vec<Value> }

/// `applySuppletion(entries, events, {phonotactics, paradigm})`.
pub fn apply_suppletion(entries: &[Entry], events: &[Value], pt: Option<&PtView>, paradigm: Option<&Paradigm>) -> Applied {
    let mut out: Vec<Entry> = entries.to_vec();
    let mut applied = vec![];
    let mut changed = vec![];
    if events.is_empty() { return Applied { entries: out, applied, changed }; }
    for ev in events {
        let Some(donor) = out.iter().find(|e| Some(e.id.as_str()) == ev.get("donor").and_then(|d| d.as_str())).cloned() else { continue };
        if donor.form.is_empty() { continue; }
        let slot = ev.get("slot").and_then(|s| s.as_str());
        let ev_cls = ev.get("cls").and_then(|s| s.as_str());
        let mut n = 0;
        let next: Vec<Entry> = out.iter().map(|e| {
            if !is_paradigm_entry(e) { return e.clone(); }
            let (cls, cell) = parse_cell_id(&e.id);
            if cls != ev_cls || cls.is_none() { return e.clone(); }
            let cell = cell.unwrap_or("");
            let parts: Vec<&str> = cell.split('.').collect();
            let in_slot = if slot == Some("PL") { parts[parts.len() - 1] == "PL" } else { Some(parts[0]) == slot };
            if !in_slot { return e.clone(); }
            let donor_cell = if slot == Some("PL") { let mut p: Vec<&str> = parts[..parts.len() - 1].to_vec(); p.push("SG"); p.join(".") } else { cell.to_string() };
            let Some(form) = form_in(&out, paradigm, &donor, &donor_cell, pt).filter(|f| !f.is_empty()) else { return e.clone() };
            n += 1;
            let mut c = Map::new();
            c.insert("id".into(), json!(e.id));
            c.insert("before".into(), serde_json::to_value(&e.form).unwrap());
            c.insert("after".into(), serde_json::to_value(&form).unwrap());
            c.insert("label".into(), json!(format!("suppletion: the form of \"{}\"", ev.get("donorGloss").map_or("undefined".into(), crate::js::JsStr::js_str))));
            if let Some(y) = ev.get("year") { c.insert("year".into(), y.clone()); }
            changed.push(Value::Object(c));
            let mut x = e.clone();
            x.ipa = word_to_ipa(&form);
            x.form = form;
            let mut s = Map::new();
            if let Some(v) = ev.get("donorGloss") { s.insert("from".into(), v.clone()); }
            if let Some(v) = ev.get("year") { s.insert("year".into(), v.clone()); }
            if let Some(v) = ev.get("slot") { s.insert("slot".into(), v.clone()); }
            x.rest.insert("suppletive".into(), Value::Object(s));
            x
        }).collect();
        out = next;
        if n > 0 {
            let mut a = ev.as_object().cloned().unwrap_or_default();
            a.insert("cells".into(), json!(n));
            applied.push(Value::Object(a));
        }
    }
    Applied { entries: out, applied, changed }
}

/// renewIrregulars' result.
pub struct Renewed { pub entries: Vec<Entry>, pub made: Vec<Value>, pub dropped: Vec<String> }

/// `renewIrregulars(entries, {paradigm, phonotactics})`. Err: a cell made without phonotactics (the JS throws).
pub fn renew_irregulars(entries: &[Entry], paradigm: Option<&Paradigm>, pt: Option<&PtView>) -> Result<Renewed, String> {
    let Some(p) = paradigm else { return Ok(Renewed { entries: entries.to_vec(), made: vec![], dropped: vec![] }) };
    let mut out: Vec<Entry> = entries.to_vec();
    let mut by_id: HashMap<&str, &Entry> = HashMap::default();
    for e in entries { by_id.insert(e.id.as_str(), e); }
    let mut owned: IndexSet<String> = IndexSet::default();
    let mut seen: IndexSet<String> = IndexSet::default();
    for e in entries {
        if !is_paradigm_entry(e) { continue; }
        let cls = parse_cell_id(&e.id).0.unwrap_or("undefined");
        if !is_irregular_class(cls) { continue; }
        seen.insert(cls.to_string());
        let stem = e.get("paradigm").and_then(|p| p.get("stem")).and_then(|s| s.as_str());
        if let Some(owner) = stem.and_then(|s| by_id.get(s)) {
            if !owner.retired() && cls_str(owner) == Some(cls) { owned.insert(cls.to_string()); }
        }
    }
    let stale: Vec<String> = seen.iter().filter(|c| !owned.contains(*c)).cloned().collect();
    if !stale.is_empty() { out.retain(|e| !(is_paradigm_entry(e) && stale.iter().any(|s| Some(s.as_str()) == parse_cell_id(&e.id).0))); }
    for e in out.iter_mut() {
        if !paradigm_key(e) && irregular_cls(e) && !owned.contains(cls_str(e).unwrap()) {
            let base = e.get("baseClass").and_then(|b| b.as_str()).filter(|b| !b.is_empty() && !is_irregular_class(b)).map(|b| b.to_string());
            e.class = Some(match base { Some(b) => Some(b), None => class_of(&e.form, &e.pos) });
        }
    }
    let mut used: IndexSet<String> = out.iter().filter_map(|e| cls_str(e).filter(|c| !c.is_empty()).map(|c| c.to_string())).collect();
    for k in p.classes.keys() { if !k.is_empty() { used.insert(k.clone()); } }
    let mut next_id = |pos: &str| { let mut n = 1; while used.contains(&format!("{}x{}", pos, n)) { n += 1; } let id = format!("{}x{}", pos, n); used.insert(id.clone()); id };
    let mut made = vec![];
    for (glosses, pos) in [(IRREGULAR_VERBS, "v"), (IRREGULAR_NOUNS, "n")] {
        for g in glosses {
            let Some(ci) = out.iter().position(|e| e.gloss == *g && e.pos == pos && !e.retired() && !paradigm_key(e)) else { continue };
            let carrier = out[ci].clone();
            let Some(base) = cls_str(&carrier).filter(|c| !c.is_empty()).map(|c| c.to_string()) else { continue };
            if is_irregular_class(&base) || carrier.form.is_empty() { continue; }
            let cells: Vec<String> = out.iter().filter(|e| is_paradigm_entry(e) && parse_cell_id(&e.id).0 == Some(base.as_str())).map(|e| parse_cell_id(&e.id).1.unwrap_or("undefined").to_string()).collect();
            if cells.is_empty() || !p.classes.contains_key(&base) { continue; }
            let cls = next_id(pos);
            let mut fresh: Vec<Entry> = vec![];
            for cell in &cells {
                let Some(form) = form_in(&out, paradigm, &carrier, cell, pt).filter(|f| !f.is_empty()) else { continue };
                let Some(pt) = pt else { return Err("Cannot read properties of undefined".into()) };
                let mut e = Entry::new(crate::types::EntryData {
                    id: cell_id_of(&cls, cell), ipa: word_to_ipa(&form), gloss: format!("{}.{}", carrier.gloss, cell), pos: pos.into(), domain: "grammar".into(), core: true,
                    rank: jsmath::max(1.0, carrier.rank), zipf: Some(0.0), class: Some(Some(cls.clone())), syllables: Some(syllabify(&form, pt).len() as f64),
                    shape: None, stress_index: None, irregular: true, derived_from: None, rest: Default::default(), key_order: Default::default(), form,
                });
                e.rest.insert("paradigm".into(), json!({"cls": cls, "cell": cell, "stem": carrier.id, "stemGloss": carrier.gloss}));
                fresh.push(e);
            }
            if fresh.is_empty() { continue; }
            let c = &mut out[ci];
            c.class = Some(Some(cls.clone()));
            c.rest.insert("baseClass".into(), json!(base));
            c.irregular = true;
            let n = fresh.len();
            out.extend(fresh);
            made.push(json!({"cls": cls, "gloss": g, "lexeme": carrier.id, "cells": n}));
        }
    }
    Ok(Renewed { entries: out, made, dropped: stale })
}

/// `hasSuppletion(entries, kind)`.
pub fn has_suppletion(entries: &[Entry], kind: Option<&str>) -> bool {
    entries.iter().any(|e| truthy(e.get("suppletive")) && is_paradigm_entry(e)
        && (kind != Some("tense") || e.get("suppletive").and_then(|s| s.get("slot")).filter(|s| !s.is_null()).map_or(String::new(), crate::js::JsStr::js_str) != "PL")
        && (kind != Some("tense") || e.pos == "v"))
}
