//! js/engine/lexicon/etymology.js: the derivation history (the etymology chain), append-only.
use crate::features::word_to_ipa;
use crate::js::num_to_string;
use crate::types::{History, HistoryStep, Ph, Rest};
use indexmap::IndexMap;
use serde_json::{json, Map, Value};

/// The rule-like object `pushStep` reads: a sound-change rule, or the ad hoc `{id, stageId, year, label}` that
/// project.js and analogy.js pass. `year` NaN is `undefined`/null; a None label/template/category is absent.
#[derive(Clone, Debug, Default)]
pub struct StepRule {
    pub id: String,
    /// `rule.stageId ?? null`: every caller passes one (HistoryStep.stageId is a string in every state).
    pub stage_id: String,
    pub year: f64,
    pub label: Option<String>,
    pub template: Option<String>,
    pub category: Option<String>,
}

impl StepRule {
    /// From a sound-change rule (types::Rule) and the stage it applied in (apply.js: `rule.stageId ?? ctx.stageId`).
    pub fn of_rule(rule: &crate::types::Rule, stage_id: &str) -> StepRule {
        let sid = rule.rest.get("stageId").and_then(|v| v.as_str()).map(|s| s.to_string()).unwrap_or_else(|| stage_id.to_string());
        StepRule { id: rule.id.clone(), stage_id: sid, year: rule.year, label: Some(rule.label.clone()), template: rule.template.clone(), category: rule.category.clone() }
    }
}

/// `newHistory(rootId, form, stageId)`.
pub fn new_history(root_id: &str, form: &[Ph], stage_id: &str) -> History {
    History { root_id: root_id.to_string(), proto_form: word_to_ipa(form), proto_stage: stage_id.to_string(), steps: Vec::new(), rest: Rest::new() }
}

/// `pushStep(history, rule, before, after, applied = true)`.
pub fn push_step<'a>(history: &'a mut History, rule: &StepRule, before: &[Ph], after: &[Ph], applied: bool) -> &'a mut History {
    let from = word_to_ipa(before);
    let to = word_to_ipa(after);
    if applied && from == to { return history; }
    history.steps.push(std::sync::Arc::new(HistoryStep {
        rule_id: rule.id.clone(),
        stage_id: rule.stage_id.clone(),
        year: rule.year,
        label: rule.label.clone().or_else(|| rule.template.clone()).or_else(|| rule.category.clone()).unwrap_or_else(|| rule.id.clone()),
        category: rule.category.clone(),
        from,
        to,
        applied,
        rest: Rest::new(),
    }));
    history
}

/// `forkHistory(history)`: daughters must not share step arrays.
pub fn fork_history(history: &History) -> History { history.clone() }

/// `currentForm(history)`.
pub fn current_form(history: &History) -> String {
    for s in history.steps.iter().rev() { if s.applied { return s.to.clone(); } }
    history.proto_form.clone()
}

/// One line of `byStage`.
#[derive(Clone, Debug, PartialEq)]
pub struct StageForm { pub stage_id: String, pub form: String }

/// `byStage(history)`: one line per stage rather than per rule.
pub fn by_stage(history: &History) -> Vec<StageForm> {
    let mut out = Vec::new();
    let mut current = history.proto_form.clone();
    let mut stage = history.proto_stage.clone();
    for step in &history.steps {
        if !step.applied { continue; }
        if step.stage_id != stage {
            out.push(StageForm { stage_id: stage.clone(), form: current.clone() });
            stage = step.stage_id.clone();
        }
        current = step.to.clone();
    }
    out.push(StageForm { stage_id: stage, form: current });
    out
}

fn stage_name<'a>(names: &'a IndexMap<String, String>, id: &str) -> Option<&'a str> {
    names.get(id).map(|s| s.as_str()).filter(|s| !s.is_empty())
}

/// `formatChain(history, {stageNames, arrow})`.
pub fn format_chain(history: &History, stage_names: &IndexMap<String, String>, arrow: &str) -> String {
    by_stage(history).iter().enumerate().map(|(i, s)| {
        let mut t = if i == 0 { "*".to_string() } else { String::new() };
        t.push_str(&s.form);
        if let Some(n) = stage_name(stage_names, &s.stage_id) { t.push_str(&format!(" ({})", n)); }
        t
    }).collect::<Vec<_>>().join(arrow)
}

/// `formatDerivation(history, {stageNames})`.
pub fn format_derivation(history: &History, stage_names: &IndexMap<String, String>) -> String {
    let mut l = vec![format!("*{}", history.proto_form)];
    for step in &history.steps {
        let wh = stage_name(stage_names, &step.stage_id).unwrap_or(&step.stage_id);
        // `step.year != null`: an undated step in a live state is NaN, which prints (a step read from JSON reads its null as that NaN)
        let when = format!("c. {}", num_to_string(step.year));
        if step.applied {
            let tail = if !wh.is_empty() { format!("  [{}{}]", wh, if !when.is_empty() { format!(", {}", when) } else { String::new() }) } else { String::new() };
            l.push(format!("  {} > {}   {}{}", step.from, step.to, step.label, tail));
        } else {
            let tail = if !wh.is_empty() { format!("  [{}]", wh) } else { String::new() };
            l.push(format!("  {} —      {} did not apply (lexical diffusion){}", step.from, step.label, tail));
        }
    }
    l.join("\n")
}

/// `cognateRow(rootId, gloss, protoForm, reflexes)`: reflexes are `{stageId, form?, laws?}`.
pub fn cognate_row(root_id: &Value, gloss: &Value, proto_form: &Value, reflexes: &[Value]) -> Value {
    let cells: Vec<Value> = reflexes.iter().map(|r| {
        let form = r.get("form").filter(|v| !v.is_null());
        let laws = r.get("laws").filter(|v| crate::types::truthy(Some(v))).cloned().unwrap_or(json!([]));
        let mut c = Map::new();
        if let Some(s) = r.get("stageId") { c.insert("stageId".into(), s.clone()); }
        c.insert("form".into(), form.cloned().unwrap_or(Value::Null));
        c.insert("lost".into(), Value::Bool(form.is_none()));
        c.insert("laws".into(), laws);
        Value::Object(c)
    }).collect();
    let mut o = Map::new();
    o.insert("rootId".into(), root_id.clone());
    o.insert("gloss".into(), gloss.clone());
    o.insert("proto".into(), proto_form.clone());
    o.insert("cells".into(), Value::Array(cells));
    Value::Object(o)
}

/// Map key for a JS value under SameValueZero (JSON text distinguishes "1" from 1).
fn key_of(v: Option<&Value>) -> String { v.map_or("undefined".to_string(), crate::js::stringify) }

/// `falseFriends(rowsA, rowsB)`: rows `{rootId, form, gloss}` with the same root and different glosses.
pub fn false_friends(rows_a: &[Value], rows_b: &[Value]) -> Vec<Value> {
    let mut by_root: IndexMap<String, &Value> = IndexMap::new();
    for r in rows_b { by_root.insert(key_of(r.get("rootId")), r); }
    let mut out = Vec::new();
    let t = |v: Option<&Value>| crate::types::truthy(v);
    for a in rows_a {
        let Some(b) = by_root.get(&key_of(a.get("rootId"))) else { continue };
        if !t(a.get("form")) || !t(b.get("form")) { continue; }
        if a.get("gloss") != b.get("gloss") {
            let side = |x: &Value| {
                let mut o = Map::new();
                if let Some(f) = x.get("form") { o.insert("form".into(), f.clone()); }
                if let Some(g) = x.get("gloss") { o.insert("gloss".into(), g.clone()); }
                Value::Object(o)
            };
            let mut o = Map::new();
            if let Some(r) = a.get("rootId") { o.insert("rootId".into(), r.clone()); }
            o.insert("a".into(), side(a));
            o.insert("b".into(), side(b));
            out.push(Value::Object(o));
        }
    }
    out
}
