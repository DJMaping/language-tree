//! js/engine/lexicon/dialects.js: living dialects, a language as it is spoken across its country, city by city.
//!
//! A dialect is the standard plus some of the changes the language is already on its way to making (the
//! candidates for its next edge, soundchange/generate.rs `candidate_sequence`), each heard on one side of an
//! isogloss drawn across the country.
use crate::features::word_to_ipa;
use crate::jsmath;
use crate::phonology::phonotactics::mark_stress;
use crate::rng::derive;
use crate::soundchange::generate::{candidate_sequence, GenState, SeqOpts};
use crate::soundchange::rule::{apply_rule, RuleCtx};
use crate::types::{truthy, Ph, Rule, Word};
use serde::Serialize;

/// One change spreading through a language: `{rule, label, share}`.
#[derive(Clone, Debug, Serialize)]
pub struct DialectChange {
    pub rule: Rule,
    pub label: String,
    pub share: f64,
}

/// `dialectChanges(state, seed, count = 8)`: up to `count` of the next edge's candidates that touch between 3% and
/// 45% of the core vocabulary, one of each kind. Err is what the JS throws (a rule that cannot be applied).
pub fn dialect_changes(state: &GenState, seed: &str, count: f64) -> Result<Vec<DialectChange>, String> {
    let mut rng = derive(&[seed, "dialect-changes"]);
    let rules = match candidate_sequence(state, &mut rng, &SeqOpts::default()) { Ok(r) => r, Err(_) => return Ok(vec![]) };
    let sample: Vec<(&crate::types::Entry, Word)> = state.entries.iter()
        .filter(|e| e.core && !e.retired() && !truthy(e.get("paradigm")) && !e.form.is_empty())
        .map(|e| (e, mark_stress(&e.form, state.pt, false))).collect();
    let mut out: Vec<DialectChange> = Vec::new();
    for rule in rules {
        if out.len() as f64 >= count { break; }
        let mut hit = 0.0;
        for (e, form) in &sample {
            let ctx = RuleCtx { root_id: Some(&e.id), rank: e.rank, domain: Some(&e.domain), pos: Some(&e.pos), diffusion_key: None };
            if apply_rule(form, &rule, &ctx)?.applied { hit += 1.0; }
        }
        let share = if !sample.is_empty() { hit / sample.len() as f64 } else { 0.0 };
        let label = rule.label.clone();
        if share >= 0.03 && share <= 0.45 && !out.iter().any(|o| o.label == label) { out.push(DialectChange { rule, label, share }); }
    }
    Ok(out)
}

/// A place: `{name, lat, lon}` (and whatever else it carries, kept in `rest`).
#[derive(Clone, Debug, Serialize)]
pub struct Place {
    pub name: serde_json::Value,
    pub lat: f64,
    pub lon: f64,
}

/// An isogloss: the change and its line (`{...change, angle, cut, side, cx, cy}`).
#[derive(Clone, Debug, Serialize)]
pub struct Line {
    #[serde(flatten)]
    pub change: DialectChange,
    pub angle: f64,
    pub cut: f64,
    pub side: f64,
    pub cx: f64,
    pub cy: f64,
}

/// A place and the changes heard there (indices into the lines).
#[derive(Clone, Debug, Serialize)]
pub struct PlaceChanges {
    #[serde(flatten)]
    pub place: Place,
    pub changes: Vec<f64>,
}

/// `isoglosses(changes, places, seed)`: each change's line across the country, and which changes each place has.
pub fn isoglosses(changes: &[DialectChange], places: &[Place], seed: &str) -> (Vec<Line>, Vec<PlaceChanges>) {
    let xs: Vec<f64> = places.iter().map(|p| p.lon).collect();
    let ys: Vec<f64> = places.iter().map(|p| p.lat).collect();
    let cx = (jsmath::min_of(&xs) + jsmath::max_of(&xs)) / 2.0;
    let cy = (jsmath::min_of(&ys) + jsmath::max_of(&ys)) / 2.0;
    let lines: Vec<Line> = changes.iter().enumerate().map(|(i, c)| {
        let mut r = crate::derive!(seed, "isogloss", i as f64);
        let angle = r.float(0.0, std::f64::consts::PI);
        let mut along: Vec<f64> = places.iter().map(|p| (p.lon - cx) * jsmath::cos(angle) + (p.lat - cy) * jsmath::sin(angle)).collect();
        along.sort_by(|a, b| crate::js::ord(a - b));
        let q = r.float(0.125, 0.875) * (along.len() as f64 - 1.0);
        let k = jsmath::min(along.len() as f64 - 2.0, jsmath::max(0.0, jsmath::floor(q)));
        let cut = if along.len() > 1 { (along[k as usize] + along[k as usize + 1]) / 2.0 } else { 0.0 };
        let side = if r.bool(0.5) { 1.0 } else { -1.0 };
        Line { change: c.clone(), angle, cut, side, cx, cy }
    }).collect();
    let has = |p: &Place, l: &Line| jsmath::sign((p.lon - l.cx) * jsmath::cos(l.angle) + (p.lat - l.cy) * jsmath::sin(l.angle) - l.cut) == l.side;
    let out = places.iter().map(|p| PlaceChanges {
        place: p.clone(),
        changes: lines.iter().enumerate().filter(|(_, l)| has(p, l)).map(|(i, _)| i as f64).collect(),
    }).collect();
    (lines, out)
}

/// `localForm(form, lines, which, state, ctx)`: a word as a place says it, the standard with that place's changes
/// in order. Err is what the JS throws (a line that is not there, a rule that cannot be applied).
pub fn local_form(form: &[Ph], lines: &[Line], which: &[f64], state: &GenState, ctx: &RuleCtx) -> Result<(Word, String), String> {
    let mut f = mark_stress(form, state.pt, false);
    for &i in which {
        let Some(l) = (i >= 0.0 && i.fract() == 0.0).then(|| lines.get(i as usize)).flatten() else {
            return Err("Cannot read properties of undefined (reading 'rule')".into());
        };
        let res = apply_rule(&f, &l.change.rule, ctx)?;
        if res.applied && !res.segments.is_empty() { f = res.segments; }
    }
    let ipa = word_to_ipa(&f);
    Ok((f, ipa))
}
