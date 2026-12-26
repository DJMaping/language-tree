//! js/engine/lexicon/modern.js: words for the things of the last two centuries, calqued, extended from an old word,
//! or borrowed from Lastnu, the world language. The table is generated (`modern_data.rs`,
//! scripts/engine-parity/gen-contact-data.mjs).
use crate::contact::{adapt, CState};
use crate::features::{parse_word, word_to_ipa};
use crate::js::KeyOrder;
use crate::jsmath;
use crate::lexicon::roots::class_of;
use crate::phonology::phonotactics::{repair_hiatus, syllabify};
use crate::rng::Rng;
use crate::types::{truthy, Entry, Ph, Rest};
use crate::fx::IndexSet;
use serde_json::{json, Map, Value};
use std::sync::Arc;

pub use super::modern_data::MODERN;

/// `LASTNU_FROM`.
pub const LASTNU_FROM: f64 = 1700.0;

/// One row of `MODERN`.
#[derive(Clone, Copy, Debug)]
pub struct Modern {
    pub gloss: &'static str,
    pub year: f64,
    /// modifier, head
    pub calque: [&'static str; 2],
    pub extend: Option<&'static str>,
    pub analogue: &'static str,
}

impl Modern {
    pub fn to_value(&self) -> Value {
        let mut m = Map::new();
        m.insert("gloss".into(), json!(self.gloss));
        m.insert("year".into(), json!(self.year));
        m.insert("calque".into(), json!(self.calque));
        if let Some(e) = self.extend { m.insert("extend".into(), json!(e)); }
        m.insert("analogue".into(), json!(self.analogue));
        Value::Object(m)
    }
}

/// `MODERN_PARTS`: every gloss a modern word is built from, first occurrence first.
pub fn modern_parts() -> Vec<&'static str> {
    let mut s: IndexSet<&'static str> = IndexSet::default();
    for m in MODERN { for g in m.calque { s.insert(g); } }
    s.into_iter().collect()
}

/// `coinModern`'s options. `lastnu` is data/lastnu.json (its `words`: gloss -> {ipa, from}); `year` defaults to
/// the thing's own.
pub struct CoinOpts<'a> {
    pub open: f64,
    pub lastnu: Option<&'a Value>,
    pub year: Option<f64>,
    pub is_origin: bool,
}

fn lastnu_word<'a>(lastnu: Option<&'a Value>, gloss: &str) -> Option<&'a Value> {
    lastnu?.get("words")?.get(gloss).filter(|w| truthy(Some(w)))
}

fn order(keys: &[&str]) -> KeyOrder { KeyOrder(Some(keys.iter().map(|k| k.to_string()).collect::<Vec<_>>().into())) }

/// `base(form, extra)` of coinModern: the fixed keys, then `extra`'s (`id` among them, so written after `wider`).
#[allow(clippy::too_many_arguments)]
fn base(m: &Modern, form: Vec<Ph>, pt: &crate::phonology::phonotactics::PtView, rng: &mut Rng, id: String, extra: Rest) -> Entry {
    let rank = 260.0 + jsmath::round(rng.float(0.0, 120.0));
    let syl = syllabify(&form, pt).len() as f64;
    let mut keys: Vec<&str> = vec!["form", "ipa", "gloss", "pos", "domain", "core", "rank", "zipf", "class", "syllables", "irregular", "derivedFrom", "wider", "id"];
    let extra_keys: Vec<String> = extra.keys().cloned().collect();
    let mut rest = Rest::new();
    rest.insert("wider".into(), json!(true));
    for (k, v) in extra { rest.insert(k, v); }
    let ko: Vec<&str> = extra_keys.iter().map(|s| s.as_str()).collect();
    keys.extend(ko);
    Entry::new(crate::types::EntryData {
        id, ipa: word_to_ipa(&form), class: Some(class_of(&form, "n")), form, gloss: m.gloss.into(), pos: "n".into(), domain: "modern".into(), core: false, rank,
        zipf: Some(0.0), syllables: Some(syl), shape: None, stress_index: None, irregular: false, derived_from: None, rest, key_order: order(&keys),
    })
}

fn parse(ipa: &Value) -> Result<Vec<Ph>, String> {
    Ok(parse_word(&crate::js::JsStr::js_str(ipa))?.into_iter().map(Arc::new).collect())
}

/// `coinModern(m, state, node, opts)`: one language's word for one modern thing, or None if it cannot make one.
/// `node_born` is the chart node's `born` (None for undefined). Err is the JS's throw (an unreadable Lastnu form).
pub fn coin_modern(m: &Modern, state: &CState, node_born: Option<&Value>, rng: &mut Rng, o: &CoinOpts) -> Result<Option<Entry>, String> {
    let year = o.year.unwrap_or(m.year);
    let pt = &state.pt;
    // the first live word for a meaning: one pass over the lexicon for the four meanings asked about
    let ask = [Some(m.gloss), m.extend, Some(m.calque[0]), Some(m.calque[1])];
    let mut got: [Option<&Entry>; 4] = [None; 4];
    for e in &state.entries {
        for (g, slot) in ask.iter().zip(got.iter_mut()) {
            if slot.is_none() && *g == Some(e.gloss.as_str()) && !e.retired() && !truthy(e.get("paradigm")) { *slot = Some(e); }
        }
    }
    if got[0].is_some() { return Ok(None); }

    let from_lastnu = lastnu_word(o.lastnu, m.gloss);
    if year >= LASTNU_FROM && from_lastnu.is_some() && !o.is_origin && rng.bool(jsmath::sqrt(o.open)) {
        let fl = from_lastnu.unwrap();
        let donor = fl.get("ipa").cloned().unwrap_or(Value::Null);
        let form = adapt(&parse(&donor)?, state, None);
        let mut extra = Rest::new();
        let ipa = word_to_ipa(&form);
        let mut loan = Map::new();
        loan.insert("from".into(), json!("lastnu"));
        loan.insert("borrowingId".into(), json!("modern"));
        loan.insert("kind".into(), json!("loan"));
        loan.insert("strength".into(), json!(1));
        loan.insert("year".into(), json!(year));
        loan.insert("label".into(), json!("the world language"));
        loan.insert("donorForm".into(), donor.clone());
        loan.insert("adapted".into(), json!(Value::String(ipa) != donor));
        extra.insert("loan".into(), Value::Object(loan));
        let mut md = Map::new();
        md.insert("year".into(), json!(year));
        md.insert("strategy".into(), json!("loan"));
        md.insert("analogue".into(), json!(m.analogue));
        if let Some(from) = fl.get("from").filter(|f| truthy(Some(f)) && f.as_str() != Some("lastnu")) { md.insert("born".into(), from.clone()); }
        extra.insert("modern".into(), Value::Object(md));
        extra.insert("enteredAt".into(), json!(year));
        return Ok(Some(base(m, form, pt, rng, format!("modern:{}:lastnu", m.gloss), extra)));
    }

    let [_, old, a, b] = got;
    if let Some(old) = old {
        if a.is_none() || b.is_none() || rng.bool(0.25) {
            let mut extra = Rest::new();
            extra.insert("compoundOf".into(), Value::Null);
            let mut md = Map::new();
            md.insert("year".into(), json!(year));
            md.insert("strategy".into(), json!("extension"));
            md.insert("from".into(), json!(old.id));
            md.insert("fromGloss".into(), json!(old.gloss));
            md.insert("analogue".into(), json!(m.analogue));
            if o.is_origin { md.insert("birthplace".into(), json!(true)); }
            extra.insert("modern".into(), Value::Object(md));
            if let Some(b) = node_born { extra.insert("enteredAt".into(), b.clone()); }
            return Ok(Some(base(m, old.form.clone(), pt, rng, format!("modern:{}:extended", m.gloss), extra)));
        }
    }
    let (Some(a), Some(b)) = (a, b) else { return Ok(None) };
    let syl = syllabify(&a.form, pt);
    let first: Vec<Ph> = if syl.len() > 2 { syl[..2].iter().flat_map(|x| x.onset.iter().chain(&x.nucleus).chain(&x.coda).cloned()).collect() } else { a.form.clone() };
    let joined: Vec<Ph> = first.into_iter().chain(b.form.iter().cloned()).collect();
    let form = repair_hiatus(&joined, Some(pt));
    let mut extra = Rest::new();
    extra.insert("compoundOf".into(), json!({"head": b.id, "headGloss": b.gloss, "modifier": a.id, "modifierGloss": a.gloss, "year": year}));
    let mut md = Map::new();
    md.insert("year".into(), json!(year));
    md.insert("strategy".into(), json!("calque"));
    md.insert("analogue".into(), json!(m.analogue));
    if o.is_origin { md.insert("birthplace".into(), json!(true)); }
    extra.insert("modern".into(), Value::Object(md));
    if let Some(b) = node_born { extra.insert("enteredAt".into(), b.clone()); }
    Ok(Some(base(m, form, pt, rng, format!("modern:{}:calque", m.gloss), extra)))
}

/// `+x` for a node's `born` (undefined is NaN, null 0).
fn born_num(b: Option<&Value>) -> f64 {
    match b { None => f64::NAN, Some(Value::Null) => 0.0, Some(Value::Number(n)) => n.as_f64().unwrap(), Some(Value::Bool(x)) => if *x { 1.0 } else { 0.0 },
        Some(Value::String(s)) => crate::js::str_to_num(s), Some(_) => f64::NAN }
}

/// `internationalism(m, state, node, {open, lastnu, rng, end})`: Lastnu's word for an older thing, beside the
/// language's own. `end` is the lifetime's end (NaN for a language still spoken: JSON null).
pub fn internationalism(m: &Modern, state: &CState, node_born: Option<&Value>, rng: &mut Rng, open: f64, lastnu: Option<&Value>, end: f64) -> Result<Option<Entry>, String> {
    let Some(fl) = lastnu_word(lastnu, m.gloss) else { return Ok(None) };
    if m.year >= LASTNU_FROM || end <= LASTNU_FROM { return Ok(None); }
    if !state.entries.iter().any(|e| e.gloss == m.gloss && !e.retired()) { return Ok(None); }
    let id = format!("modern:{}:lastnu", m.gloss);
    if state.entries.iter().any(|e| e.id == id) { return Ok(None); }
    if !rng.bool(open * 0.5) { return Ok(None); }
    let born = born_num(node_born);
    let start = jsmath::max(LASTNU_FROM, born);
    let year = jsmath::round(start + rng.float(0.0, jsmath::max(1.0, jsmath::min(end, 1765.0) - start)));
    let donor = fl.get("ipa").cloned().unwrap_or(Value::Null);
    let form = adapt(&parse(&donor)?, state, None);
    let rank = 300.0 + jsmath::round(rng.float(0.0, 120.0));
    let ipa = word_to_ipa(&form);
    let mut rest = Rest::new();
    let mut loan = Map::new();
    loan.insert("from".into(), json!("lastnu"));
    loan.insert("borrowingId".into(), json!("modern"));
    loan.insert("kind".into(), json!("loan"));
    loan.insert("strength".into(), json!(1));
    loan.insert("year".into(), json!(year));
    loan.insert("label".into(), json!("the world language"));
    loan.insert("donorForm".into(), donor.clone());
    loan.insert("adapted".into(), json!(Value::String(ipa) != donor));
    rest.insert("loan".into(), Value::Object(loan));
    rest.insert("modern".into(), json!({"year": year, "strategy": "internationalism", "analogue": m.analogue}));
    rest.insert("enteredAt".into(), json!(year));
    rest.insert("wider".into(), json!(true));
    let syl = syllabify(&form, &state.pt).len() as f64;
    Ok(Some(Entry::new(crate::types::EntryData {
        id, ipa: word_to_ipa(&form), class: Some(class_of(&form, "n")), form, gloss: m.gloss.into(), pos: "n".into(), domain: "modern".into(), core: false, rank,
        zipf: Some(0.0), syllables: Some(syl), shape: None, stress_index: None, irregular: false, derived_from: None, rest, key_order: Default::default(),
    })))
}

