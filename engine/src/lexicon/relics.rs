//! js/engine/lexicon/relics.js: the words a dead dialect (or a lost people) leaves in the standard that took its land,
//! and the win of a dialect's form over the standard's word, laid on the finished language.
use crate::contact::{adapt, new_entry, CState};
use crate::features::word_to_ipa;
use crate::js::{self, JsStr};
use crate::jsmath;
use crate::lexicon::doublets::source_root_of;
use crate::lexicon::roots::class_of;
use crate::morphology::paradigm::is_irregular_class;
use crate::phonology::phonotactics::syllabify;
use crate::rng::derive_js;
use crate::types::{truthy, Entry, Rest};
use crate::fx::IndexSet;
use serde_json::{json, Map, Value};
use crate::fx::HashMap;

/// `RELIC_SHARE`, `RELIC_CAP`, `LOST_SHARE`, `RELIC_WIN`.
pub const RELIC_SHARE: f64 = 0.004;
pub const RELIC_CAP: f64 = 0.012;
pub const LOST_SHARE: f64 = 0.002;
pub const RELIC_WIN: f64 = 0.15;

/// `RELIC_FIELDS`.
pub const RELIC_FIELDS: &[(&str, f64)] = &[
    ("plant", 1.0), ("animal", 1.0), ("agriculture", 1.0), ("weather", 1.0), ("nature", 1.0),
    ("food", 0.5), ("dwelling", 0.5), ("tool", 0.5), ("craft", 0.5),
];
const OTHER_FIELD: f64 = 0.06;
const BORROW: &[(&str, f64)] = &[("n", 1.0), ("v", 0.35), ("adj", 0.3), ("adv", 0.1)];

fn borrow(pos: &str) -> Option<f64> { BORROW.iter().find(|(p, _)| *p == pos).map(|x| x.1) }
fn field(domain: &str) -> f64 { RELIC_FIELDS.iter().find(|(d, _)| *d == domain).map_or(OTHER_FIELD, |x| x.1) }

/// One relic event (relicEvents).
#[derive(Clone, Debug)]
pub struct RelicEvent {
    pub id: String,
    pub from_id: String,
    pub to_id: String,
    pub year: f64,
    pub kind: &'static str,
    pub share: f64,
    pub kind_of: &'static str, // `type`: dialect | lost
    pub lost_people: Option<Value>,
    pub label: String,
}

fn numv(v: Option<&Value>) -> Option<f64> { v.filter(|x| !x.is_null()).and_then(|x| x.as_f64()) }

/// `relicEvents(tree, dialects, contact, { presentYear })`.
pub fn relic_events(tree: &[Value], dialects: Option<&Value>, contact: Option<&Value>, present_year: Option<f64>) -> Vec<RelicEvent> {
    let present_year = present_year.unwrap_or(1765.0);
    let by_id: HashMap<String, &Value> = {
        let mut m = HashMap::default();
        for l in tree { m.insert(l.get("id").map(|v| v.js_str()).unwrap_or_else(|| "undefined".into()), l); }
        m
    };
    let born = |n: &Value| numv(n.get("born")).unwrap_or(f64::NAN);
    let died = |n: &Value| n.get("died").filter(|v| !v.is_null()).map(|v| v.as_f64().unwrap_or(f64::NAN));
    let line_at = |id: &str, year: f64| -> Option<&Value> {
        let n = *by_id.get(id)?;
        if born(n) <= year && died(n).map_or(true, |d| d >= year) { Some(n) } else { None }
    };
    let mut out = vec![];
    if let Some(langs) = dialects.and_then(|d| d.get("languages")).and_then(|l| l.as_object()) {
        for k in js::object_key_order(langs.keys().map(|k| k.as_str())) {
            let e = &langs[k];
            let std_id = e.get("standard").map(|v| v.js_str()).unwrap_or_else(|| "undefined".into());
            if !by_id.contains_key(&std_id) { continue; }
            let dead: Vec<&Value> = e.get("dialects").and_then(|d| d.as_array()).into_iter().flatten()
                .filter(|d| truthy(d.get("id")) && by_id.get(&d["id"].js_str()).is_some_and(|n| died(n).is_some())).collect();
            if dead.is_empty() { continue; }
            let share = jsmath::min(RELIC_SHARE, RELIC_CAP / dead.len() as f64);
            for d in dead {
                let node = by_id[&d["id"].js_str()];
                let year = jsmath::min(died(node).unwrap(), present_year);
                let Some(to) = line_at(&std_id, year) else { continue };
                let nid = node["id"].js_str();
                if to["id"].js_str() == nid { continue; }
                out.push(RelicEvent { id: format!("dialect:{}", nid), from_id: nid, to_id: to["id"].js_str(), year, kind: "dialect", share, kind_of: "dialect",
                    lost_people: None, label: format!("the {} dialect, as the standard took its land", node.get("name").map(|v| v.js_str()).unwrap_or_else(|| "undefined".into())) });
            }
        }
    }
    if let Some(c) = contact {
        let veto: Vec<&Value> = c.get("veto").and_then(|v| v.as_array()).map(|a| a.iter().collect()).unwrap_or_default();
        for m in c.get("lost").and_then(|v| v.as_array()).into_iter().flatten() {
            if truthy(m.get("vetoed")) || veto.iter().any(|v| Some(*v) == m.get("id")) || !truthy(m.get("like")) { continue; }
            let year = numv(m.get("year")).unwrap_or(f64::NAN);
            let Some(to) = line_at(&m.get("toId").map(|v| v.js_str()).unwrap_or_default(), year) else { continue };
            let sh = match m.get("share") { None | Some(Value::Null) => 1.0, Some(v) => v.as_f64().unwrap_or(f64::NAN) };
            let fid = m.get("fromId").map(|v| v.js_str()).unwrap_or_else(|| "undefined".into());
            out.push(RelicEvent { id: format!("relic:{}", m.get("id").map(|v| v.js_str()).unwrap_or_else(|| "undefined".into())), from_id: m["like"].js_str(), to_id: to["id"].js_str(),
                year, kind: "substrate", share: LOST_SHARE * jsmath::max(0.0, jsmath::min(1.0, sh)), kind_of: "lost",
                lost_people: m.get("fromId").cloned(), label: format!("the lost people of {}, as they took up the language", fid) });
        }
    }
    out.sort_by(|a, b| {
        let d = a.year - b.year;
        if d != 0.0 && !d.is_nan() { return js::ord(d); }
        if js::cmp16(&a.id, &b.id) == std::cmp::Ordering::Less { std::cmp::Ordering::Less } else { std::cmp::Ordering::Greater }
    });
    out
}

fn rt(e: &Entry, k: &str) -> bool { truthy(e.get(k)) }

/// `relicLoans(donorState, recipientState, ev, seed, already)`. `donor` is the dialect's entries; `rec` the standard's
/// state (its sounds and shape that year).
pub fn relic_loans(donor: &[Entry], rec: &CState, ev: &RelicEvent, seed: &str, already: &IndexSet<String>) -> Vec<Entry> {
    if donor.is_empty() || rec.entries.is_empty() { return vec![]; }
    let mut own: HashMap<String, &Entry> = HashMap::default();
    for e in &rec.entries {
        if e.retired() || rt(e, "paradigm") { continue; }
        own.entry(format!("{}|{}", e.gloss, e.pos)).or_insert(*e);
    }
    let own_size = rec.entries.iter().filter(|e| !e.retired() && !rt(e, "paradigm")).count() as f64;
    let pool: Vec<&Entry> = donor.iter().filter(|e| !e.retired() && !rt(e, "restricted") && !rt(e, "paradigm") && !rt(e, "classifier")
        && !(e.id.starts_with("para:") || e.id.starts_with("clf:")) && !e.form.is_empty() && borrow(&e.pos).is_some_and(|b| b != 0.0)
        && !(e.core && e.rank < 120.0) && !e.gloss.contains("(archaic)")).collect();
    let weight = |e: &Entry| field(&e.domain) * borrow(&e.pos).unwrap() * (if e.derived_from.is_some() { 0.25 } else { 1.0 });
    let candidates: Vec<&Entry> = pool.into_iter().filter(|d| own.get(&format!("{}|{}", d.gloss, d.pos)).map(|m| &m.ipa) != Some(&d.ipa)).collect();
    if candidates.is_empty() { return vec![]; }
    let want = ev.share * own_size;
    let mut total = 0.0;
    for d in &candidates { total += weight(d); }
    let mut out = vec![];
    let mut taken: IndexSet<String> = already.clone();
    for d in candidates {
        let p = jsmath::min(0.9, (want * weight(d)) / total);
        if derive_js(&[&seed as &dyn JsStr, &ev.id, &"relic", &d.gloss, &d.pos]).float(0.0, 1.0) >= p { continue; }
        let key = format!("{}|{}", d.gloss, d.pos);
        if taken.contains(&key) { continue; }
        let mine = own.get(&key).copied();
        let adapted = adapt(&d.form, rec, None);
        if adapted.is_empty() { continue; }
        let ipa = word_to_ipa(&adapted);
        if mine.is_some_and(|m| m.ipa == ipa) { continue; }
        taken.insert(key);
        let cognate = mine.is_some_and(|m| { let s = source_root_of(m); s.is_some() && s == source_root_of(d) });
        let kind = if mine.is_some() { if cognate { "doublet" } else { "own-word" } } else { "new-word" };
        let wins = ev.kind_of == "dialect" && mine.is_some_and(|m| !m.core)
            && derive_js(&[&seed as &dyn JsStr, &ev.id, &"relic-win", &d.gloss, &d.pos]).bool(RELIC_WIN);
        let w = d;
        let class = match &w.class {
            Some(Some(c)) if !c.is_empty() && !is_irregular_class(c) => Some(c.clone()),
            _ => match w.get("baseClass").and_then(|b| b.as_str()) {
                Some(b) if !b.is_empty() && !is_irregular_class(b) => Some(b.to_string()),
                _ => class_of(&adapted, &w.pos),
            },
        };
        let syl = syllabify(&adapted, &rec.pt).len() as f64;
        let mut loan = Map::new();
        loan.insert("from".into(), json!(ev.from_id));
        loan.insert("borrowingId".into(), json!(ev.id));
        loan.insert("kind".into(), json!(ev.kind));
        loan.insert("strength".into(), json!(0.2));
        loan.insert("year".into(), crate::project::state::num(ev.year));
        loan.insert("label".into(), json!(ev.label));
        loan.insert("donorForm".into(), json!(w.ipa));
        loan.insert("adapted".into(), json!(ipa != w.ipa));
        if wins { loan.insert("displaces".into(), json!(true)); }
        let mut relic = Map::new();
        relic.insert("type".into(), json!(ev.kind_of));
        relic.insert("kind".into(), json!(kind));
        relic.insert("standardWord".into(), mine.map_or(Value::Null, |m| json!(m.id)));
        if let Some(p) = &ev.lost_people { if truthy(Some(p)) { relic.insert("people".into(), p.clone()); } }
        if w.domain == "nature" { relic.insert("placeName".into(), json!(true)); }
        loan.insert("relic".into(), Value::Object(relic));
        let mut rest = Rest::new();
        rest.insert("wider".into(), json!(true));
        rest.insert("loan".into(), Value::Object(loan));
        rest.insert("enteredAt".into(), crate::project::state::num(ev.year));
        let rank = jsmath::max(150.0, w.rank);
        out.push(new_entry(format!("loan:{}:{}", ev.id, w.id), adapted, w.gloss.clone(), w.pos.clone(), w.domain.clone(), rank, Some(class), syl, rest));
    }
    out
}

fn entered_at(e: &Entry) -> f64 { match e.get("enteredAt") { None | Some(Value::Null) => f64::NEG_INFINITY, Some(v) => v.as_f64().unwrap_or(f64::NAN) } }

/// `relicWins(state, year)` on a state's entries: None where nothing won (the state itself).
pub fn relic_wins(entries: &[Entry], year: f64) -> Option<Vec<Entry>> {
    let mut wins: HashMap<String, &Entry> = HashMap::default();
    for e in entries {
        let Some(l) = e.loan() else { continue };
        if !truthy(l.get("relic")) || !truthy(l.get("displaces")) || e.retired() || !truthy(l["relic"].get("standardWord")) { continue; }
        if entered_at(e) > year { continue; }
        wins.insert(l["relic"]["standardWord"].js_str(), e);
    }
    if wins.is_empty() { return None; }
    let mut any = false;
    let out: Vec<Entry> = entries.iter().map(|e| {
        let Some(r) = wins.get(&e.id) else { return e.clone() };
        if e.retired() || e.gloss != r.gloss || e.pos != r.pos { return e.clone(); }
        any = true;
        let mut n = e.clone();
        let (gloss, rank) = (e.gloss.clone(), e.rank);
        n.gloss = format!("{} (archaic)", gloss);
        n.rest.insert("retired".into(), json!(true));
        n.rest.insert("retiredGloss".into(), json!(gloss));
        n.rest.insert("replacedBy".into(), json!(r.id));
        n.rank = jsmath::max(rank, 400.0);
        n.rest.insert("beforeRelic".into(), json!({ "gloss": gloss, "rank": crate::project::state::num(rank) }));
        n
    }).collect();
    if any { Some(out) } else { None }
}

/// A word a relic displaced, given back (unwinRelics, contact.js asNeighboursKnow).
pub fn unwin(e: &Entry) -> Entry {
    let mut n = e.clone();
    let before = n.rest.shift_remove("beforeRelic").unwrap_or(Value::Null);
    n.rest.shift_remove("retiredGloss");
    n.rest.shift_remove("replacedBy");
    n.rest.insert("retired".into(), json!(false));
    n.gloss = before.get("gloss").map(|g| g.js_str()).unwrap_or_else(|| "undefined".into());
    n.rank = before.get("rank").and_then(|r| r.as_f64()).unwrap_or(f64::NAN);
    n
}

/// `unwinRelics(entries)`: None where no word was displaced (the entries themselves).
pub fn unwin_relics(entries: &[Entry]) -> Option<Vec<Entry>> {
    if !entries.iter().any(|e| truthy(e.get("beforeRelic"))) { return None; }
    Some(entries.iter().map(|e| if truthy(e.get("beforeRelic")) { unwin(e) } else { e.clone() }).collect())
}
