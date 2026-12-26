//! js/engine/lexicon/therapy.js: therapeutic change, the repair of homonymic clash (Gilliéron's gat/cattus).
//! Which collisions a language will not tolerate (closed classes above all), and the rarer member rebuilt as a
//! compound. Not every clash is repaired, and modelling that is the point.
use crate::js::or_cmp;
use crate::jsmath;
use crate::rng::Rng;
use crate::types::{truthy, Entry};
use crate::fx::IndexMap;
use serde_json::{json, Map, Value};
use crate::fx::HashSet;

/// Word classes whose members cannot be disambiguated by context.
pub const CLOSED_POS: [&str; 5] = ["pron", "num", "dem", "interrog", "quant"];
/// Above this, a clash is intolerable and something gives way.
pub const REPAIR_THRESHOLD: f64 = 6.0;
/// Share of the lexicon that may be repaired on one edge.
pub const REPAIR_BUDGET: f64 = 0.12;
/// A form carrying more than this many words gives way beyond its commonest (with `pileup`).
const PILEUP: usize = 3;

fn closed(pos: &str) -> bool { CLOSED_POS.contains(&pos) }
fn paradigm(e: &Entry) -> bool { truthy(e.get("paradigm")) }
fn word_of(e: &Entry) -> &str { match e.get("sameWordAs") { Some(Value::String(s)) => s, _ => &e.id } }

/// How badly does this pair of meanings need separating?
fn intolerability(a: &Entry, b: &Entry) -> f64 {
    let both_closed = closed(&a.pos) && closed(&b.pos);
    if a.pos != b.pos && !both_closed { return 0.0; }
    let mut score = 0.0;
    if closed(&a.pos) || closed(&b.pos) { score += 10.0; }
    if a.core && b.core { score += 3.0; }
    if !a.domain.is_empty() && a.domain == b.domain { score += 2.0; }
    let worst = jsmath::max(a.rank, b.rank);
    if worst < 100.0 { score += 4.0; } else if worst < 250.0 { score += 2.0; } else if worst < 500.0 { score += 1.0; }
    score
}

/// A modifier to build the compound from: same domain first, then any common word, then any usable one.
fn pick_modifier<'a>(victim: &Entry, partner: &Entry, pool: &[&'a Entry], rng: &mut Rng) -> Option<&'a Entry> {
    let usable = |e: &Entry| !e.retired() && e.id != victim.id && e.id != partner.id && !e.form.is_empty() && e.form.len() <= 4 && e.rank < 300.0;
    let same: Vec<&Entry> = pool.iter().copied().filter(|e| usable(e) && !e.domain.is_empty() && e.domain == victim.domain).collect();
    if !same.is_empty() { return rng.pick(&same).copied(); }
    let common: Vec<&Entry> = pool.iter().copied().filter(|e| usable(e) && e.rank < 150.0).collect();
    if !common.is_empty() { return rng.pick(&common).copied(); }
    let any: Vec<&Entry> = pool.iter().copied().filter(|e| usable(e)).collect();
    if any.is_empty() { None } else { rng.pick(&any).copied() }
}

/// `{ year, budget = REPAIR_BUDGET, thorough = false, wider = [], pileup = false }`
#[derive(Clone, Copy, Debug)]
pub struct TherapyOpts<'a> { pub year: Option<f64>, pub budget: f64, pub thorough: bool, pub wider: &'a [Entry], pub pileup: bool }
impl Default for TherapyOpts<'_> { fn default() -> Self { TherapyOpts { year: None, budget: REPAIR_BUDGET, thorough: false, wider: &[], pileup: false } } }

/// Plan the repairs for one edge: events in applyReplacements' shape
/// `{from, meaning, strategy: 'compound', year?, compound: {head, modifier}, therapeutic: {clashedWith, form}}`.
pub fn plan_therapy(entries: &[Entry], rng: &mut Rng, o: TherapyOpts) -> Vec<Value> {
    let live: Vec<&Entry> = entries.iter().filter(|e| !e.retired() && !e.form.is_empty()).collect();
    if live.len() < 2 { return Vec::new(); }
    let lexemes: Vec<&Entry> = live.iter().copied().filter(|e| !paradigm(e)).collect();
    let mut groups: IndexMap<String, Vec<&Entry>> = IndexMap::default();
    let counted: Vec<&Entry> = if o.pileup { live.iter().copied().chain(o.wider.iter().filter(|e| !e.retired() && !e.form.is_empty())).collect() } else { live.clone() };
    for e in counted {
        let key: String = e.form.iter().map(|p| p.ipa.as_str()).collect();
        groups.entry(key).or_default().push(e);
    }
    let cap = jsmath::max(1.0, jsmath::round(live.len() as f64 * o.budget));
    let mut candidates: Vec<(&Entry, &Entry, f64)> = Vec::new();
    for (_, members) in &groups {
        if members.len() < 2 { continue; }
        let mut ordered = members.clone();
        ordered.sort_by(|x, y| crate::js::ord(x.rank - y.rank));
        let crowd = jsmath::min(4.0, members.iter().filter(|e| !paradigm(e)).count() as f64 - 2.0);
        for k in 1..ordered.len() {
            let loser = ordered[k];
            if paradigm(loser) { continue; }
            let mut worst: Option<&Entry> = None;
            let mut score = -1.0;
            let keepers = if o.thorough { &ordered[..k] } else { &ordered[..1] };
            for keeper in keepers {
                if word_of(loser) == word_of(keeper) { continue; }
                let s = intolerability(keeper, loser);
                let pressed = if s > 0.0 && o.thorough { s + jsmath::max(0.0, crowd) } else { s };
                if pressed > score { score = pressed; worst = Some(keeper); }
            }
            if o.pileup && k >= PILEUP && (worst.is_none() || score < REPAIR_THRESHOLD) {
                if let Some(keeper) = ordered.iter().find(|x| !paradigm(x) && word_of(x) != word_of(loser)) {
                    candidates.push((loser, keeper, REPAIR_THRESHOLD));
                    continue;
                }
            }
            if let Some(w) = worst { if score >= REPAIR_THRESHOLD { candidates.push((loser, w, score)); } }
        }
    }
    if candidates.is_empty() { return Vec::new(); }
    candidates.sort_by(|x, y| crate::js::ord(or_cmp(y.2 - x.2, || x.0.rank - y.0.rank)));
    let mut events: Vec<Value> = Vec::new();
    let mut spent: HashSet<&str> = HashSet::default();
    for (loser, keeper, _) in candidates {
        if events.len() as f64 >= cap { break; }
        if spent.contains(loser.id.as_str()) { continue; }
        let Some(modifier) = pick_modifier(loser, keeper, &lexemes, rng) else { continue };
        spent.insert(&loser.id);
        let meaning = match loser.get("retiredGloss") { Some(Value::String(s)) if !s.is_empty() => s.clone(), _ => loser.gloss.clone() };
        let mut ev = Map::new();
        ev.insert("from".into(), json!(loser.id));
        ev.insert("meaning".into(), json!(meaning));
        ev.insert("strategy".into(), json!("compound"));
        if let Some(y) = o.year { ev.insert("year".into(), json!(y)); }
        ev.insert("compound".into(), json!({ "head": loser.id, "modifier": modifier.id }));
        ev.insert("therapeutic".into(), json!({ "clashedWith": keeper.gloss, "form": loser.ipa }));
        events.push(Value::Object(ev));
    }
    events
}

/// The wider vocabulary's clashes (19 Dec 2026): a wider word gives way to any basic word it shares a form with, and
/// to an older or commoner word of its own part of speech; only wider words are rebuilt, as wider words.
const WIDER_BUDGET: f64 = 0.12;
/// `planWiderTherapy(entries, rng, {year, budget = WIDER_BUDGET})`: events in planTherapy's shape.
pub fn plan_wider_therapy(entries: &[Entry], rng: &mut Rng, year: Option<f64>, budget: Option<f64>) -> Vec<Value> {
    let budget = budget.unwrap_or(WIDER_BUDGET);
    let live: Vec<&Entry> = entries.iter().filter(|e| !e.retired() && !e.form.is_empty() && !paradigm(e)).collect();
    let wider = |e: &Entry| truthy(e.get("wider"));
    let n_wider = live.iter().filter(|e| wider(e)).count();
    if n_wider == 0 { return Vec::new(); }
    let mut groups: IndexMap<String, Vec<&Entry>> = IndexMap::default();
    for e in &live { groups.entry(e.form.iter().map(|p| p.ipa.as_str()).collect::<String>()).or_default().push(e); }
    let older: Vec<&Entry> = live.iter().copied().filter(|e| !wider(e)).collect();
    let word = |e: &Entry| -> String { e.get("sameWordAs").filter(|v| !v.is_null()).map_or_else(|| e.id.clone(), |v| crate::js::JsStr::js_str(v)) };
    let mut candidates: Vec<(&Entry, &Entry, bool)> = Vec::new();
    for members in groups.values() {
        if members.len() < 2 || !members.iter().any(|e| wider(e)) { continue; }
        let mut ordered = members.clone();
        ordered.sort_by(|x, y| crate::js::ord(or_cmp((wider(x) as i32 - wider(y) as i32) as f64, || x.rank - y.rank)));
        for k in 1..ordered.len() {
            let loser = ordered[k];
            if !wider(loser) || truthy(loser.get("loan")) { continue; }
            let keeper = ordered[..k].iter().find(|x| word(x) != word(loser) && (x.pos == loser.pos || (x.core && !wider(x))));
            if let Some(keeper) = keeper { candidates.push((loser, keeper, keeper.core && !wider(keeper))); }
        }
    }
    if candidates.is_empty() { return Vec::new(); }
    candidates.sort_by(|x, y| crate::js::ord(or_cmp((y.2 as i32 - x.2 as i32) as f64, || x.0.rank - y.0.rank)));
    let cap = jsmath::max(1.0, jsmath::round(n_wider as f64 * budget));
    let mut events: Vec<Value> = Vec::new();
    let mut spent: HashSet<&str> = HashSet::default();
    for (loser, keeper, _) in candidates {
        if events.len() as f64 >= cap { break; }
        if spent.contains(loser.id.as_str()) { continue; }
        let Some(modifier) = pick_modifier(loser, keeper, &older, rng) else { continue };
        spent.insert(&loser.id);
        let mut ev = Map::new();
        ev.insert("from".into(), json!(loser.id));
        let rg = loser.get("retiredGloss").filter(|v| truthy(Some(v)));
        ev.insert("meaning".into(), rg.cloned().unwrap_or_else(|| json!(loser.gloss)));
        ev.insert("strategy".into(), json!("compound"));
        if let Some(y) = year { ev.insert("year".into(), json!(y)); }
        ev.insert("compound".into(), json!({"head": loser.id, "modifier": modifier.id}));
        ev.insert("therapeutic".into(), json!({"clashedWith": keeper.gloss, "form": loser.ipa}));
        events.push(Value::Object(ev));
    }
    events
}

/// A human-readable account of what was repaired, for the change log.
pub fn format_therapy(events: &[Value]) -> Vec<String> {
    events.iter().filter(|e| truthy(e.get("therapeutic"))).map(|e| {
        let t = &e["therapeutic"];
        format!("/{}/ \"{}\" rebuilt — clashed with \"{}\"", js_s(&t["form"]), js_s(&e["meaning"]), js_s(&t["clashedWith"]))
    }).collect()
}
fn js_s(v: &Value) -> String { if v.is_null() { "null".into() } else { crate::js::JsStr::js_str(v) } }
