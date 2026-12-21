//! js/engine/lexicon/semantics.js: attested semantic-shift paths, free drift, wider shifts, and false friends.
//!
//! Every path carries a real example: an unattested path is a fabrication and does not belong in the table. The
//! tables are generated from the JS (semantics_data.rs, scripts/engine-parity/gen-tables.mjs).
pub use super::semantics_data::{CATEGORY_CHANGING_PATHS, SHIFT_PATHS, SHIFT_TYPES};
use super::semantics_data::{TAXONOMY, TAXONOMY_NOTE_BROADENING, TAXONOMY_NOTE_NARROWING};
use crate::jsmath;
use crate::js::{len16, num_to_string};
use crate::rng::{zipf_weight, Rng};
use crate::types::{truthy, Entry};
use crate::fx::{IndexMap, IndexSet};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use crate::fx::{HashMap, HashSet};
use std::sync::OnceLock;

/// One of SHIFT_TYPES' entries.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct ShiftType { pub label: &'static str, pub note: &'static str, pub example: &'static str }

/// A licensed path `{from, to, type, attested}`.
#[derive(Clone, Copy, Debug, Serialize, PartialEq)]
pub struct Path {
    pub from: &'static str,
    pub to: &'static str,
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub attested: &'static str,
}

struct Indices {
    all: Vec<Path>,
    glosses: IndexSet<&'static str>,
    from: HashMap<&'static str, Vec<Path>>,
    to: HashMap<&'static str, Vec<Path>>,
}

fn build_paths() -> Vec<Path> {
    let mut all: Vec<Path> = SHIFT_PATHS.iter().map(|&(from, to, kind, attested)| Path { from, to, kind, attested }).collect();
    let mut explicit: HashSet<String> = all.iter().map(|p| format!("{}→{}", p.from, p.to)).collect();
    let mut add = |all: &mut Vec<Path>, from: &'static str, to: &'static str, kind: &'static str, attested: &'static str| {
        if !explicit.insert(format!("{}→{}", from, to)) { return; }
        all.push(Path { from, to, kind, attested });
    };
    for (general, members) in TAXONOMY {
        for m in *members {
            add(&mut all, m, general, "broadening", TAXONOMY_NOTE_BROADENING);
            add(&mut all, general, m, "narrowing", TAXONOMY_NOTE_NARROWING);
        }
    }
    all
}

fn idx() -> &'static Indices {
    static I: OnceLock<Indices> = OnceLock::new();
    I.get_or_init(|| {
        let all = build_paths();
        let mut glosses = IndexSet::default();
        for p in &all { glosses.insert(p.from); glosses.insert(p.to); }
        for (from, _, to, _, _) in CATEGORY_CHANGING_PATHS { glosses.insert(*from); glosses.insert(*to); }
        let (mut from, mut to): (HashMap<_, Vec<Path>>, HashMap<_, Vec<Path>>) = (HashMap::default(), HashMap::default());
        for p in &all { from.entry(p.from).or_default().push(*p); to.entry(p.to).or_default().push(*p); }
        Indices { all, glosses, from, to }
    })
}

/// `ALL_PATHS`.
pub fn all_paths() -> &'static [Path] { &idx().all }
/// `PATH_GLOSSES`, in the Set's order.
pub fn path_glosses() -> &'static IndexSet<&'static str> { &idx().glosses }
/// The shifts this meaning can undergo.
pub fn shifts_from(gloss: &str) -> &'static [Path] { idx().from.get(gloss).map_or(&[], |v| v.as_slice()) }
/// The shifts that could deliver a word INTO this meaning.
pub fn shifts_into(gloss: &str) -> &'static [Path] { idx().to.get(gloss).map_or(&[], |v| v.as_slice()) }
/// Is this specific move licensed? The path, or None.
pub fn shift_between(from_gloss: &str, to_gloss: &str) -> Option<Path> { shifts_from(from_gloss).iter().find(|p| p.to == to_gloss).copied() }

/// `validatePaths(concepts)`: `concepts` as (gloss, pos).
pub fn validate_paths(concepts: &[(String, String)]) -> (Vec<String>, Vec<String>) {
    let mut pos_of: HashMap<&str, &str> = HashMap::default();
    for (g, p) in concepts { pos_of.insert(g, p); }
    let mut problems = Vec::new();
    let mut unreachable = Vec::new();
    let mut seen = HashSet::default();
    for p in all_paths() {
        let key = format!("{}→{}", p.from, p.to);
        if seen.contains(&key) { problems.push(format!("duplicate path {}", key)); }
        seen.insert(key.clone());
        if p.attested.is_empty() { problems.push(format!("{} has no attested example", key)); }
        if p.from == p.to { problems.push(format!("{} is a no-op", key)); }
        let (Some(fp), Some(tp)) = (pos_of.get(p.from), pos_of.get(p.to)) else { unreachable.push(key); continue };
        if fp != tp {
            problems.push(format!("\"{}\" ({}) → \"{}\" ({}) crosses part of speech — category-changing shifts belong in grammaticalisation.js", p.from, fp, p.to, tp));
        }
    }
    for (from, from_pos, to, to_pos, _) in CATEGORY_CHANGING_PATHS {
        if let Some(p) = pos_of.get(from) { if p != from_pos { problems.push(format!("\"{}\" is {}, declared {}", from, p, from_pos)); } }
        if let Some(p) = pos_of.get(to) { if p != to_pos { problems.push(format!("\"{}\" is {}, declared {}", to, p, to_pos)); } }
        if !pos_of.contains_key(from) || !pos_of.contains_key(to) { unreachable.push(format!("{}→{}", from, to)); }
    }
    (problems, unreachable)
}

/// How much free drift a stretch of time produces (left to right: `eligible * 0.03 * (years / 1000) * rate`).
pub fn drift_count(eligible: f64, years: f64, rate: f64) -> f64 {
    jsmath::max(0.0, jsmath::round(eligible * 0.03 * (years / 1000.0) * rate))
}

/// A planned meaning shift (a ChangeSet's `shifts`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShiftEvent {
    pub year: f64,
    pub id: String,
    pub from_gloss: String,
    pub to_gloss: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub attested: String,
    pub displaced: Option<String>,
    /// planWiderShifts' events only
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub wider: bool,
}

/// `{ from, to, rate = 1, count }`
#[derive(Clone, Copy, Debug)]
pub struct ShiftOpts { pub from: f64, pub to: Option<f64>, pub rate: f64, pub count: Option<f64> }
impl Default for ShiftOpts { fn default() -> Self { ShiftOpts { from: f64::NAN, to: None, rate: 1.0, count: None } } }

fn live(entries: &[Entry]) -> Vec<&Entry> { entries.iter().filter(|e| !e.retired() && !truthy(e.get("paradigm"))).collect() }
fn by_gloss<'a>(live: &[&'a Entry]) -> HashMap<&'a str, &'a Entry> {
    let mut m = HashMap::default();
    for e in live { m.entry(e.gloss.as_str()).or_insert(*e); }
    m
}

/// Plan the free semantic drifts for one edge (`parentState.entries`).
pub fn plan_shifts(entries: &[Entry], rng: &mut Rng, o: ShiftOpts) -> Vec<ShiftEvent> {
    let live = live(entries);
    let eligible: Vec<&Entry> = live.iter().copied().filter(|e| !e.core && e.derived_from.is_none() && !shifts_from(&e.gloss).is_empty()).collect();
    if eligible.is_empty() { return Vec::new(); }
    let to = o.to.unwrap_or(o.from);
    let n = o.count.unwrap_or_else(|| drift_count(eligible.len() as f64, jsmath::max(0.0, to - o.from), o.rate));
    if !(n > 0.0) { return Vec::new(); }
    let by_gloss = by_gloss(&live);
    let mut events: Vec<ShiftEvent> = Vec::new();
    let mut used: HashSet<&str> = HashSet::default();
    let span = jsmath::max(1.0, to - o.from);
    let mut i = 0.0;
    while i < n * 8.0 && (events.len() as f64) < n {
        i += 1.0;
        let Some(entry) = rng.pick_weighted(&eligible, |e| if used.contains(e.id.as_str()) { 0.0 } else { jsmath::max(0.0, 1.0 - zipf_weight(e.rank, 1.0, 2.7) * 2.2) }).copied() else { continue };
        if used.contains(entry.id.as_str()) { continue; }
        let options: Vec<Path> = shifts_from(&entry.gloss).iter().copied().filter(|p| match by_gloss.get(p.to) {
            None => true,
            Some(h) => !h.core && h.id != entry.id && !used.contains(h.id.as_str()),
        }).collect();
        if options.is_empty() { continue; }
        let path = *rng.pick(&options).unwrap();
        used.insert(&entry.id);
        let displaced = by_gloss.get(path.to).copied();
        if let Some(d) = displaced { used.insert(&d.id); }
        events.push(ShiftEvent {
            year: jsmath::round(o.from + ((events.len() as f64 + 0.5) / n) * span),
            id: entry.id.clone(),
            from_gloss: entry.gloss.clone(),
            to_gloss: path.to.to_string(),
            kind: path.kind.to_string(),
            attested: path.attested.to_string(),
            displaced: displaced.map(|d| d.id.clone()),
            wider: false,
        });
    }
    events
}

/// Meaning shifts into the wider vocabulary: each path on a stream of its own, `rng_for("a>b")`.
pub fn plan_wider_shifts(entries: &[Entry], mut rng_for: impl FnMut(&str) -> Rng, paths: &[(&str, &str, &str, &str)], o: ShiftOpts) -> Vec<ShiftEvent> {
    let live = live(entries);
    let by_gloss = by_gloss(&live);
    let years = jsmath::max(0.0, o.to.unwrap_or(o.from) - o.from);
    let mut events: Vec<ShiftEvent> = Vec::new();
    let mut used: HashSet<&str> = HashSet::default();
    for &(a, b, kind, attested) in paths {
        let (Some(ea), Some(eb)) = (by_gloss.get(a).copied(), by_gloss.get(b).copied()) else { continue };
        if ea.core || !truthy(eb.get("wider")) || used.contains(ea.id.as_str()) || used.contains(eb.id.as_str()) || ea.derived_from.is_some() { continue; }
        let mut rng = rng_for(&format!("{}>{}", a, b));
        if !rng.bool(1.0 - jsmath::exp(-0.09 * o.rate * (years / 1000.0))) { continue; }
        used.insert(&ea.id);
        used.insert(&eb.id);
        events.push(ShiftEvent {
            year: jsmath::round(o.from + years * rng.float(0.15, 0.85)),
            id: ea.id.clone(), from_gloss: a.to_string(), to_gloss: b.to_string(), kind: kind.to_string(), attested: attested.to_string(),
            displaced: Some(eb.id.clone()), wider: true,
        });
    }
    events.sort_by(|x, y| crate::js::ord(x.year - y.year));
    events
}

/// Apply the drifts to a lexicon: polysemy first (a second sense `id~gloss` where nothing else carries the old
/// one), and the displaced word retired.
pub fn apply_shifts(entries: &[Entry], events: &[ShiftEvent]) -> Vec<Entry> {
    let mut out: Vec<Entry> = entries.to_vec();
    if events.is_empty() { return out; }
    let mut index: IndexMap<String, usize> = IndexMap::default();
    for (i, e) in entries.iter().enumerate() { index.insert(e.id.clone(), i); }
    for ev in events {
        let Some(&i) = index.get(&ev.id) else { continue };
        let e = &out[i];
        if e.gloss != ev.from_gloss { continue; }
        let mut moved = e.clone();
        moved.gloss = ev.to_gloss.clone();
        let mut gh: Vec<Value> = match e.get("glossHistory") { Some(Value::Array(a)) => a.clone(), _ => Vec::new() };
        gh.push(json!({ "gloss": ev.from_gloss, "until": ev.year, "type": ev.kind, "attested": ev.attested }));
        moved.rest.insert("glossHistory".into(), Value::Array(gh));
        moved.rest.insert("shifted".into(), json!({ "from": ev.from_gloss, "type": ev.kind, "year": ev.year, "attested": ev.attested }));
        let mut landed = ev.id.clone();
        let other_carrier = out.iter().enumerate().any(|(k, x)| k != i && !x.retired() && !truthy(x.get("paradigm")) && x.gloss == ev.from_gloss
            && !(x.loan().is_some_and(|l| truthy(Some(l))) && !truthy(x.loan().and_then(|l| l.get("displaces"))))
            // (a dead dialect's form is no other carrier: lexicon/relics.js relicWins)
            && !truthy(x.loan().and_then(|l| l.get("relic"))));
        if other_carrier { out[i] = moved; } else {
            let id = format!("{}~{}", e.id, ev.to_gloss);
            if index.contains_key(&id) { continue; }
            let same = e.id.clone();
            moved.id = id.clone();
            moved.rest.insert("sameWordAs".into(), json!(same));
            moved.core = false;
            if ev.wider { moved.rest.insert("wider".into(), json!(true)); }
            out.push(moved);
            index.insert(id.clone(), out.len() - 1);
            landed = id;
        }
        if let Some(d) = &ev.displaced {
            if let Some(&j) = index.get(d) {
                if !out[j].retired() {
                    let r = &mut out[j];
                    r.gloss = format!("{} (archaic)", ev.to_gloss);
                    r.rest.insert("retired".into(), json!(true));
                    r.rest.insert("retiredGloss".into(), json!(ev.to_gloss));
                    r.rest.insert("replacedBy".into(), json!(landed));
                }
            }
        }
    }
    out
}

/// Cognate pairs whose meanings have diverged (by WORD: a second sense, `sameWordAs`, is the same word).
pub fn false_friends(a: &[Entry], b: &[Entry], limit: f64) -> Vec<Value> {
    let word_of = |e: &Entry| -> String { match e.get("sameWordAs") { Some(Value::String(s)) => s.clone(), Some(v) if !v.is_null() => crate::js::JsStr::js_str(v), _ => e.id.clone() } };
    let mut bm: HashMap<String, Vec<&Entry>> = HashMap::default();
    for e in b {
        if e.retired() || truthy(e.get("paradigm")) { continue; }
        bm.entry(word_of(e)).or_default().push(e);
    }
    let shifted = |e: &Entry| -> Value { match e.get("shifted") { Some(v) if truthy(Some(v)) => v.clone(), _ => Value::Null } };
    let mut out: Vec<(bool, Value)> = Vec::new();
    for ea in a {
        if ea.retired() || truthy(ea.get("paradigm")) { continue; }
        let key = word_of(ea);
        let Some(senses) = bm.get(&key) else { continue };
        if senses.iter().any(|x| x.gloss == ea.gloss) { continue; }
        let eb = senses[0];
        let m = ea.ipa == eb.ipa;
        out.push((m, json!({
            "id": key,
            "a": { "ipa": ea.ipa, "gloss": ea.gloss, "shifted": shifted(ea) },
            "b": { "ipa": eb.ipa, "gloss": eb.gloss, "shifted": shifted(eb) },
            "formsMatch": m,
        })));
    }
    out.sort_by(|x, y| y.0.cmp(&x.0));
    let n = if limit.is_nan() { 0 } else { jsmath::max(0.0, limit) as usize };
    out.into_iter().take(n).map(|x| x.1).collect()
}

/// Readable log for the panel and the CLI.
pub fn format_shifts(events: &[ShiftEvent]) -> String {
    events.iter().map(|ev| {
        let y = num_to_string(ev.year);
        let pad = " ".repeat(5usize.saturating_sub(len16(&y)));
        format!("  c.{}{}  \"{}\" → \"{}\"   ({})", pad, y, ev.from_gloss, ev.to_gloss, ev.kind)
    }).collect::<Vec<_>>().join("\n")
}
