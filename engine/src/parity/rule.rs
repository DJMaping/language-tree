//! Parity for js/engine/soundchange/rule.js and its fixtures (scripts/engine-parity/export-rule.mjs).
use super::lexutil::*;
use crate::features::word_to_ipa_stressed;
use crate::soundchange::fixtures;
use crate::soundchange::rule::*;
use crate::types::{Ph, Rule};
use serde_json::{json, Map, Value};

fn rule(v: &Value) -> Rule { serde_json::from_value(v.clone()).expect("rule") }

fn ctx_of(c: &Value) -> RuleCtx<'_> {
    let s = |k: &str| c.get(k).and_then(|v| v.as_str());
    RuleCtx { root_id: s("rootId"), rank: c.get("rank").and_then(|v| v.as_f64()).unwrap_or(f64::NAN), domain: s("domain"), pos: s("pos"), diffusion_key: s("diffusionKey") }
}

fn result(r: &ApplyResult, full: bool) -> Value {
    let mut o = Map::new();
    if full { o.insert("segments".into(), to_value(&r.segments.iter().map(|p| (**p).clone()).collect::<Vec<_>>())); }
    else { o.insert("ipa".into(), json!(word_to_ipa_stressed(&r.segments))); }
    o.insert("applied".into(), json!(r.applied));
    o.insert("sites".into(), json!(r.sites));
    if let Some(s) = r.skipped { o.insert("skipped".into(), json!(s)); }
    Value::Object(o)
}

fn rules_json(rs: &[Rule]) -> Value { Value::Array(rs.iter().map(to_value).collect()) }

/// evolveWord's loop without its history: the minimal-word block, then the stressed form after every rule.
fn chain(start: Vec<Ph>, rules: &[Rule], ctx: &RuleCtx) -> Result<Value, String> {
    let mut cur = start;
    let mut steps = Vec::new();
    for r in rules {
        let before_len = cur.len();
        let res = apply_rule(&cur, r, ctx)?;
        if res.applied {
            if res.segments.is_empty() && before_len > 0 { steps.push(json!("blocked")); continue; }
            cur = res.segments;
        }
        steps.push(json!(word_to_ipa_stressed(&cur)));
    }
    Ok(json!({ "final": to_value(&cur.iter().map(|p| (**p).clone()).collect::<Vec<_>>()), "steps": steps }))
}

pub fn eval(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "applyRule" => {
            let r = rule(&a[0]);
            Value::Array(a[1].as_array().unwrap().iter().enumerate().map(|(i, w)| {
                let full = w[1].as_object().map_or(true, |o| o.is_empty()) || i < 12;
                match apply_rule(&word(&w[0]), &r, &ctx_of(&w[1])) { Ok(res) => result(&res, full), Err(e) => json!({ "$throw": e }) }
            }).collect())
        }
        "formatRule" => json!(format_rule(&rule(&a[0]))?),
        "ruleLine" => json!(rule_line(&rule(&a[0]))?),
        "makeRule" => to_value(&make_rule(&a[0])),
        "lit" => lit(a[0].as_str().unwrap())?,
        "to" => to(a[0].as_str().unwrap()),
        "del" => del(),
        "fixture:GRIMM_RULES" => rules_json(&fixtures::grimm_rules()),
        "fixture:VERNER_RULE" => to_value(&fixtures::verner_rule()),
        "fixture:GRIMM_VERNER" => rules_json(&fixtures::grimm_verner()),
        "fixture:GRIMM_CASES" => Value::Array(fixtures::grimm_cases()),
        "fixture:LATIN_SPANISH_RULES" => rules_json(&fixtures::latin_spanish_rules()),
        "fixture:LATIN_SPANISH_CASES" => Value::Array(fixtures::latin_spanish_cases()),
        "fixture:ORDERING_PAIRS" => Value::Array(fixtures::ordering_pairs()),
        "chain" => {
            let list: Vec<Rule> = match a[0].as_str().unwrap() {
                "grimm" => fixtures::grimm_verner(),
                "grimm-reversed" => { let mut v = fixtures::grimm_verner(); v.reverse(); v }
                _ => {
                    let all = fixtures::latin_spanish_rules();
                    match a[2].as_array() {
                        Some(ids) => ids.iter().filter_map(|id| all.iter().find(|r| Some(r.id.as_str()) == id.as_str()).cloned()).collect(),
                        None => all,
                    }
                }
            };
            chain(word(&a[1]), &list, &ctx_of(&a[3]))?
        }
        _ => panic!("rule has no {}", f),
    })
}
