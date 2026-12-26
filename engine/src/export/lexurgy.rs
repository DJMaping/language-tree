//! A ruleset as a Lexurgy .lsc file, every feature matcher expanded against the
//! stage's own inventory into an explicit segment set.
//!
//! Lexurgy .lsc export.
//!
//! Lexurgy is the sound-change applier DJ already uses, so a ruleset that leaves
//! this engine should arrive there runnable rather than as something to retype.
//!
//! ## Features are expanded to explicit segments, deliberately
//!
//! This engine's rules match on FEATURE BUNDLES: "any voiceless stop", "any
//! front vowel". Lexurgy has its own feature system, and translating one into
//! the other is a lossy guess — its features are declared per-project and mine
//! are built into the phoneme model, so a bundle that means one thing here can
//! mean something subtly different there.
//!
//! So every matcher is expanded against the stage's actual inventory into an
//! explicit segment set. `[C,stop,-voice] > [+voice] / V _ V` becomes
//!
//! ```text
//!     {p, t, k} => {b, d, ɡ} / {a, e, i, o, u} _ {a, e, i, o, u}
//! ```
//!
//! which is always valid Lexurgy, is unambiguous, and says exactly what the rule
//! did in this language. It is more verbose and it cannot be wrong.
use crate::features::apply_delta;
use crate::js::{is_js_space, num_to_string, JsStr};
use crate::soundchange::rule::{segment_matches, Seg};
use crate::types::{truthy, Inventory, Ph, Rule};
use crate::fx::IndexMap;
use serde_json::Value;
use std::sync::Arc;

fn t(v: Option<&Value>) -> bool { truthy(v) }

/// `expand(matcher, inventory)`: every inventory segment the matcher accepts. None is the JS `null` (a sequence).
fn expand(matcher: Option<&Value>, inv: &Inventory) -> Option<Vec<Ph>> {
    let Some(m0) = matcher.filter(|m| t(Some(m))) else { return Some(Vec::new()) };
    if t(m0.get("seq")) { return None; }
    let m = if t(m0.get("match")) { &m0["match"] } else { m0 };
    Some(inv.consonants.iter().chain(inv.vowels.iter())
        .filter(|ph| segment_matches(Some(&Seg::P((*ph).clone())), m).unwrap_or(false)).cloned().collect())
}

/// `setOf(segments)`: a bare symbol for one, braces for more, None for none.
fn set_of(segs: Option<&[Ph]>) -> Option<String> {
    let segs = segs?;
    match segs.len() {
        0 => None,
        1 => Some(segs[0].ipa.clone()),
        _ => Some(format!("{{{}}}", segs.iter().map(|s| s.ipa.as_str()).collect::<Vec<_>>().join(", "))),
    }
}

fn join_vals(a: &[Value], sep: &str) -> String { a.iter().map(|v| if v.is_null() { String::new() } else { v.js_str() }).collect::<Vec<_>>().join(sep) }

/// A side's value as a JS template literal prints it.
fn tmpl(v: &Value) -> String { v.js_str() }

/// `side(spec, inventory)`: None is the JS `null` (the caller returns null).
fn side(spec: Option<&Value>, inv: &Inventory) -> Option<String> {
    let Some(spec) = spec.filter(|s| t(Some(s))) else { return Some("*".into()) };
    if spec.get("empty") == Some(&Value::Bool(true)) { return Some("*".into()); }
    if let Some(set) = spec.get("set") {
        return match set { Value::Array(a) => Some(join_vals(a, "")), Value::Null => None, v => Some(tmpl(v)) };
    }
    if t(spec.get("seq")) {
        return Some(spec["seq"].as_array().map(|a| a.iter().map(|m| set_of(expand(Some(m), inv).as_deref()).unwrap_or_else(|| "?".into())).collect::<Vec<_>>().join(" ")).unwrap_or_default());
    }
    if t(spec.get("swap")) { return None; }
    if spec.get("keep").is_some() { return None; }
    if t(spec.get("assimilate")) { return None; }
    if t(spec.get("delta")) { return None; }
    set_of(expand(Some(spec), inv).as_deref())
}

/// `.replace(/\s+/g, ' ').replace(/ $/, '')`
fn squeeze(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut ws = false;
    for c in s.chars() {
        if is_js_space(c) { if !ws { out.push(' '); } ws = true; } else { out.push(c); ws = false; }
    }
    if out.ends_with(' ') { out.pop(); }
    out
}

/// `environment(env, inventory)`: `/ before _ after`, `$` for a word edge; None where a negation is in it.
fn environment(env: &Value, inv: &Inventory) -> Option<String> {
    let part = |k: &str| -> Vec<Option<String>> {
        let list = env.get(k).filter(|l| t(Some(l))).and_then(|l| l.as_array()).cloned().unwrap_or_default();
        list.iter().map(|m| {
            if m.get("boundary").and_then(|b| b.as_str()) == Some("#") { return Some("$".into()); }
            if t(m.get("not")) { return None; }
            if t(m.get("any")) {
                let subs = m["any"].as_array().cloned().unwrap_or_default();
                let is_b = |s: &Value| s.get("boundary").and_then(|b| b.as_str()) == Some("#");
                let segs: Vec<Ph> = subs.iter().flat_map(|sub| if is_b(sub) { Vec::new() } else { expand(Some(sub), inv).unwrap_or_default() }).collect();
                let s = set_of(Some(&segs));
                if subs.iter().any(is_b) {
                    let inner = s.map(|s| {
                        let s = s.strip_prefix('{').map(|x| x.to_string()).unwrap_or(s);
                        s.strip_suffix('}').map(|x| x.to_string()).unwrap_or(s)
                    }).unwrap_or_default();
                    return Some(format!("{{{}, $}}", inner));
                }
                return s;
            }
            set_of(expand(Some(m), inv).as_deref())
        }).collect()
    };
    let (before, after) = (part("before"), part("after"));
    if before.iter().any(|x| x.is_none()) || after.iter().any(|x| x.is_none()) { return None; }
    if before.is_empty() && after.is_empty() { return Some(String::new()); }
    let j = |v: &[Option<String>]| v.iter().map(|x| x.clone().unwrap()).collect::<Vec<_>>().join(" ");
    Some(squeeze(&format!(" / {} _ {}", j(&before), j(&after))))
}

/// `ruleToLexurgy(rule, inventory)`: None for what Lexurgy's plain substitution cannot state.
pub fn rule_to_lexurgy(rule: &Rule, inv: &Inventory) -> Option<String> {
    let from = Some(&rule.a).filter(|v| !v.is_null());
    let to = Some(&rule.b).filter(|v| !v.is_null());
    if let Some(d) = to.and_then(|b| b.get("delta")).filter(|d| t(Some(d))) {
        let sources = expand(from, inv)?;
        if sources.is_empty() { return None; }
        let images: Vec<Ph> = sources.iter().map(|ph| Arc::new(apply_delta(ph, Some(d)))).collect();
        let env = environment(&rule.env, inv)?;
        return Some(format!("{} => {}{}", set_of(Some(&sources)).unwrap(), set_of(Some(&images)).unwrap(), env));
    }
    if let Some(b) = to { if t(b.get("swap")) || t(b.get("assimilate")) || b.get("keep").is_some() { return None; } }
    let lhs = match from {
        Some(f) if t(f.get("seq")) => Some(f["seq"].as_array().map(|a| a.iter().map(|m| set_of(expand(Some(m), inv).as_deref()).unwrap_or_else(|| "?".into())).collect::<Vec<_>>().join(" ")).unwrap_or_default()),
        Some(f) if f.get("empty") == Some(&Value::Bool(true)) => Some("*".into()),
        _ => set_of(expand(from, inv).as_deref()),
    };
    let rhs = side(to, inv)?;
    let lhs = lhs.filter(|l| !l.is_empty())?;
    let env = environment(&rule.env, inv)?;
    Some(format!("{} => {}{}", lhs, rhs, env))
}

/// `String(x).replace(/[^a-z0-9]+/gi, '-').toLowerCase()`
fn slug(s: &str) -> String {
    let mut out = String::new();
    let mut run = false;
    for c in s.chars() {
        if c.is_ascii_alphanumeric() { out.push(c); run = false; } else { if !run { out.push('-'); } run = true; }
    }
    out.to_lowercase()
}

fn describe_untranslatable(rule: &Rule) -> &'static str {
    let b = &rule.b;
    if t(b.get("swap")) { return "metathesis"; }
    if t(b.get("assimilate")) { return "feature copying from a neighbour"; }
    if b.get("keep").is_some() { return "a two-segment collapse (compensatory lengthening or tonogenesis)"; }
    let neg = |k: &str| rule.env.get(k).and_then(|l| l.as_array()).map_or(false, |a| a.iter().any(|m| t(m.get("not"))));
    if neg("before") || neg("after") { return "a negative environment"; }
    "a construct outside simple substitution"
}

/// A number field of the changeset as a template literal prints it (`undefined` when absent).
fn field(cs: &Value, k: &str) -> String {
    match cs.get(k) { None => "undefined".into(), Some(Value::Number(n)) => num_to_string(n.as_f64().unwrap()), Some(v) => v.js_str() }
}

/// `changeSetToLexurgy(changeSet, parentState, {name})`: the changeset as a `Value` (its `from`, `to` and
/// `interval` are printed as the JS prints them), the rules read out of it.
pub fn change_set_to_lexurgy(change_set: &Value, rules: &[Rule], inv: &Inventory, name: Option<&str>) -> String {
    let mut l: Vec<String> = Vec::new();
    let name = name.filter(|n| !n.is_empty()).map(|s| s.to_string()).unwrap_or_else(|| field(change_set, "childId"));
    l.push(format!("# {}", name));
    l.push("# Generated from the Andah language tree.".into());
    l.push(format!("# {} to {}, {} changes,", field(change_set, "from"), field(change_set, "to"), rules.len()));
    l.push(format!("# about one per {} years.", field(change_set, "interval")));
    l.push(String::new());
    l.push("# Feature matchers from the source engine are expanded into explicit".into());
    l.push("# segment sets against this stage's own inventory, so nothing depends".into());
    l.push("# on the two feature systems agreeing.".into());
    l.push(String::new());
    let vowels: Vec<&str> = inv.vowels.iter().map(|v| v.ipa.as_str()).collect();
    let consonants: Vec<&str> = inv.consonants.iter().map(|c| c.ipa.as_str()).collect();
    if !vowels.is_empty() { l.push(format!("Class vowel {{{}}}", vowels.join(", "))); }
    if !consonants.is_empty() { l.push(format!("Class consonant {{{}}}", consonants.join(", "))); }
    l.push(String::new());
    let (mut translated, mut skipped) = (0, 0);
    let mut used: IndexMap<String, usize> = IndexMap::default();
    for rule in rules {
        let body = rule_to_lexurgy(rule, inv);
        let base = slug(rule.template.as_deref().filter(|s| !s.is_empty()).unwrap_or(&rule.id));
        let seen = used.get(&base).copied().unwrap_or(0) + 1;
        used.insert(base.clone(), seen);
        let s = if seen == 1 { base } else { format!("{}-{}", base, seen) };
        match rule.analogue.as_deref().filter(|a| !a.is_empty()) {
            Some(a) => l.push(format!("# {}  --  cf. {}", rule.label, a)),
            None => l.push(format!("# {}", rule.label)),
        }
        if let Some(body) = body {
            l.push(format!("{}:", s));
            l.push(format!("    {}", body));
            translated += 1;
        } else {
            l.push(format!("# NOT TRANSLATED: this engine expresses it as {},", describe_untranslatable(rule)));
            l.push("# which Lexurgy's basic substitution syntax cannot state directly.".into());
            skipped += 1;
        }
        l.push(String::new());
    }
    l.push(format!("# {} of {} rules translated; {} left as comments.", translated, rules.len(), skipped));
    l.join("\n")
}
