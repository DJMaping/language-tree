//! js/engine/contact-time.js: when a contact's words arrive, over generations and nouns first; how a contact is lived
//! through by a language and the stages after it; and the loans nobody notices, since they sound as the native word does.
use crate::jsmath;
use crate::phonology::phonotactics::PtView;
use crate::rng::derive;
use crate::soundchange::apply::{evolve_word, WordCtx};
use crate::types::{truthy, Entry, Ph, Rule};
use crate::fx::IndexMap;
use serde_json::{json, Value};

/// `SPAN`: years a contact goes on lending, where the maps do not say.
fn span_of(kind: &str) -> f64 { match kind { "superstrate" => 300.0, "substrate" => 120.0, "areal" => 200.0, _ => 250.0 } }
/// `TAIL`: years it goes on after the rule or the neighbourhood ends.
const TAIL: f64 = 100.0;
/// `PEAK`: where on the curve the most words come, nouns and the rest.
fn peak_of(kind: &str) -> (f64, f64) { match kind { "superstrate" => (0.45, 0.7), "substrate" => (0.2, 0.35), "areal" => (0.5, 0.6), _ => (0.45, 0.65) } }
/// `TWIN`: at this gap or under, a loan is taken for the native word.
const TWIN: f64 = 0.34;

fn n(v: Option<&Value>) -> Option<f64> { v.and_then(|v| v.as_f64()) }
fn kind_of(b: &Value) -> &str { b.get("kind").and_then(|k| k.as_str()).filter(|k| !k.is_empty()).unwrap_or("loan") }

/// `lendsUntil(borrowing)`.
pub fn lends_until(b: &Value) -> Option<f64> {
    let year = n(b.get("year"))?;
    Some(match n(b.get("until")) { Some(u) if u >= year => u + TAIL, _ => year + span_of(kind_of(b)) })
}

fn in_by(x: f64, m: f64) -> f64 { if x <= 0.0 { 0.0 } else if x >= 1.0 { 1.0 } else if x < m { (x * x) / m } else { 1.0 - ((1.0 - x) * (1.0 - x)) / (1.0 - m) } }
fn when_in(u: f64, m: f64) -> f64 { if u < m { (u * m).sqrt() } else { 1.0 - ((1.0 - u) * (1.0 - m)).sqrt() } }

/// `arrivalOf(borrowing, gloss, pos)`: the year one word arrives.
pub fn arrival_of(b: &Value, gloss: &str, pos: &str) -> Option<f64> {
    let year = n(b.get("year"))?;
    let Some(c) = b.get("curve").filter(|c| truthy(Some(c))) else { return Some(year) };
    let (start, end, to) = (n(c.get("start"))?, n(c.get("end"))?, n(c.get("to"))?);
    if !(to > year) { return Some(year); }
    let (nouns, rest) = peak_of(kind_of(b));
    let m = if pos == "n" { nouns } else { rest };
    let span = end - start;
    let (lo, hi) = (in_by((year - start) / span, m), in_by((to - start) / span, m));
    let id = b.get("id").map_or("undefined".to_string(), |v| crate::js::JsStr::js_str(v));
    let u = lo + (hi - lo) * derive(&[&id, "arrival", gloss, pos]).float(0.0, 1.0);
    Some(jsmath::max(year, jsmath::min(to, start + jsmath::round(span * when_in(u, m)))))
}

/// One stage of the borrower's line.
pub struct Stage { pub id: String, pub born: f64, pub end: f64 }

/// `acrossStages(borrowing, line)`: a contact as its borrower lives through it, one piece per stage.
pub fn across_stages(b: &Value, line: &[Stage]) -> Vec<Value> {
    let (Some(until), Some(first), Some(last)) = (lends_until(b), line.first(), line.last()) else { return vec![b.clone()] };
    let start = jsmath::max(n(b.get("year")).unwrap_or(f64::NAN), first.born);
    let end = jsmath::min(until, last.end);
    if !(end > start) { return vec![b.clone()]; }
    let nouns = peak_of(kind_of(b)).0;
    let by = |y: f64| in_by((y - start) / (end - start), nouns);
    let id = b.get("id").map_or("undefined".to_string(), |v| crate::js::JsStr::js_str(v));
    let mut out = vec![];
    for (i, l) in line.iter().enumerate() {
        let from = if i > 0 { l.born } else { start };
        let to = jsmath::min(end, l.end);
        if i > 0 && from >= end { break; }
        let share = jsmath::round((by(to) - by(from)) * 1000.0) / 1000.0;
        let mut m = b.as_object().cloned().unwrap_or_default();
        m.insert("curve".into(), json!({"start": crate::project::state::num(start), "end": crate::project::state::num(end), "to": crate::project::state::num(to)}));
        m.insert("share".into(), crate::project::state::num(share));
        if i > 0 {
            m.insert("id".into(), json!(format!("{}:on:{}", id, l.id)));
            m.insert("toId".into(), json!(l.id));
            m.insert("year".into(), crate::project::state::num(from));
            m.insert("wordsOnly".into(), json!(true));
        }
        out.push(Value::Object(m));
    }
    out
}

fn plain(p: &Ph) -> String { p.ipa.chars().filter(|c| !matches!(c, 'ˈ' | 'ˌ' | 'ː')).collect() }

/// `soundGap(a, b)`: the share of two words' sounds that differ.
pub fn sound_gap(a: &[Ph], b: &[Ph]) -> f64 {
    let x: Vec<String> = a.iter().map(plain).collect();
    let y: Vec<String> = b.iter().map(plain).collect();
    let len = x.len().max(y.len());
    if len == 0 { return 0.0; }
    let mut row: Vec<usize> = (0..=y.len()).collect();
    for i in 1..=x.len() {
        let mut next = vec![i];
        for j in 1..=y.len() { next.push((row[j] + 1).min(next[j - 1] + 1).min(row[j - 1] + usize::from(x[i - 1] != y[j - 1]))); }
        row = next;
    }
    row[y.len()] as f64 / len as f64
}

fn key(e: &Entry) -> String { format!("{}|{}", e.gloss, e.pos) }

/// `dropTwins(loans, state, rules, before)`: a contact's loans without those that sound as the borrower's own word does.
pub fn drop_twins(loans: Vec<Entry>, entries: &[Entry], pt: Option<&PtView>, rules: &[Rule], before: &[Entry]) -> Result<Vec<Entry>, String> {
    let mut own: IndexMap<String, Vec<&Entry>> = IndexMap::default();
    for e in entries { if !e.retired() && !truthy(e.get("paradigm")) && !truthy(e.get("classifier")) && !e.form.is_empty() { own.entry(key(e)).or_default().push(e); } }
    let mut earlier: IndexMap<String, Vec<&Entry>> = IndexMap::default();
    for e in before { earlier.entry(key(e)).or_default().push(e); }
    let mut out = vec![];
    'loans: for l in loans {
        let k = key(&l);
        for e in earlier.get(&k).into_iter().flatten() { if sound_gap(&e.form, &l.form) <= TWIN { continue 'loans; } }
        if let Some(mine) = own.get(&k) {
            let at = n(l.get("enteredAt")).unwrap_or(f64::NAN);
            let up_to: Vec<Rule> = rules.iter().filter(|r| r.year.is_nan() || r.year <= at).cloned().collect();
            for e in mine {
                let ctx = WordCtx { root_id: Some(&e.id), rank: e.rank, domain: Some(&e.domain), pos: Some(&e.pos), phonotactics: pt, entered_at: n(e.get("enteredAt")), ..Default::default() };
                if sound_gap(&evolve_word(&e.form, &up_to, &ctx)?.segments, &l.form) <= TWIN { continue 'loans; }
            }
        }
        out.push(l);
    }
    Ok(out)
}
