//! js/engine/soundchange/rule.js: the sound change rule `A > B / X _ Y`, its matching and its application.
//!
//! Rules apply SIMULTANEOUSLY within themselves (every site is found on the word as it was before the rule ran) and
//! SEQUENTIALLY to each other. Word edges are real positions: the word is padded with boundary sentinels.
use crate::features::{apply_delta, consonant, feature, matches, parse_word, vowel, FVal};
use crate::js::{is_js_space, num_to_string, JsStr};
use crate::jsmath;
use crate::rng::hash_string;
use crate::types::{truthy, ConsF, Ph, PhType, Rest, Rule, VowF};
use serde_json::{json, Map, Value};
use std::sync::Arc;

/// A position in the padded word: the boundary sentinel `#` or a phoneme. Past either end is `None`
/// (JS `undefined`), which the matchers treat differently from the boundary.
#[derive(Clone, Debug)]
pub enum Seg { B, P(Ph) }

impl Seg {
    fn ph(&self) -> Option<&Ph> { if let Seg::P(p) = self { Some(p) } else { None } }
    fn is_b(&self) -> bool { matches!(self, Seg::B) }
}

const UNDEF_TYPE: &str = "Cannot read properties of undefined (reading 'type')";

/// `isEmpty(x)`: null/undefined, '∅', '0', '', or `{empty: true}`.
pub fn is_empty(x: Option<&Value>) -> bool {
    match x {
        None | Some(Value::Null) => true,
        Some(Value::String(s)) => s == "∅" || s == "0" || s.is_empty(),
        Some(v) => v.get("empty") == Some(&Value::Bool(true)),
    }
}

fn t(v: Option<&Value>) -> bool { truthy(v) }

// ---------------------------------------------------------------------------------------------------------------
// Matching
// ---------------------------------------------------------------------------------------------------------------

/// `segmentMatches(seg, m)`. `seg` None is a position past the padded word (JS undefined); Err is the JS TypeError
/// when a stress condition reads it.
pub fn segment_matches(seg: Option<&Seg>, m: &Value) -> Result<bool, String> {
    if !t(Some(m)) { return Ok(true); }
    // negation and disjunction come before the boundary guard (the spirant law must hold word-initially)
    if let Some(n) = m.get("not") { return Ok(!segment_matches(seg, n)?); }
    if t(m.get("any")) {
        let Some(list) = m.get("any").and_then(|a| a.as_array()) else { return Err("m.any.some is not a function".into()) };
        for sub in list { if segment_matches(seg, sub)? { return Ok(true); } }
        return Ok(false);
    }
    if m.get("boundary").and_then(|b| b.as_str()) == Some("#") { return Ok(matches!(seg, Some(Seg::B))); }
    if matches!(seg, Some(Seg::B)) { return Ok(false); }
    if let Some(st) = m.get("stress") {
        let Some(seg) = seg else { return Err(UNDEF_TYPE.into()) };
        let p = seg.ph().unwrap();
        let s = match p.vow() { Some(v) => if v.stress == 0.0 || v.stress.is_nan() { 0.0 } else { v.stress }, None => -1.0 };
        if st.as_str() == Some("stressed") && s != 1.0 { return Ok(false); }
        if st.as_str() == Some("unstressed") && s != 0.0 { return Ok(false); }
        if let Some(n) = st.as_f64() { if s != n { return Ok(false); } }
    }
    // the feature part: the matcher without boundary, stress and optional (null when nothing is left)
    let obj = match m.as_object() { Some(o) => o, None => return Ok(true) };
    let strip = obj.contains_key("boundary") || obj.contains_key("stress") || obj.contains_key("optional");
    let ph = seg.and_then(|s| s.ph()).map(|p| &**p);
    if !strip { return Ok(if obj.is_empty() { true } else { matches(ph, m) }); }
    let mut rest = obj.clone();
    rest.shift_remove("boundary"); rest.shift_remove("stress"); rest.shift_remove("optional");
    if rest.is_empty() { return Ok(true); }
    Ok(matches(ph, &Value::Object(rest)))
}

fn at(padded: &[Seg], i: isize) -> Option<&Seg> { if i < 0 { None } else { padded.get(i as usize) } }

/// `matchTarget(padded, i, a)`: segments consumed, or -1.
fn match_target(padded: &[Seg], i: isize, a: &Value) -> Result<isize, String> {
    if is_empty(Some(a)) { return Ok(0); }
    let one;
    let seq: &[Value] = if t(a.get("seq")) {
        a["seq"].as_array().map(|v| v.as_slice()).unwrap_or(&[])
    } else {
        one = [if t(a.get("match")) { a["match"].clone() } else { a.clone() }];
        &one
    };
    for (k, m) in seq.iter().enumerate() {
        if !segment_matches(at(padded, i + k as isize), m)? { return Ok(-1); }
    }
    Ok(seq.len() as isize)
}

/// `matchBefore`: env.before[last] is adjacent to the target.
fn match_before(padded: &[Seg], i: isize, before: Option<&Value>) -> Result<bool, String> {
    let Some(list) = before.and_then(|b| b.as_array()) else { return Ok(true) };
    if list.is_empty() { return Ok(true); }
    let n = list.len() as isize;
    for (k, m) in list.iter().enumerate() {
        let idx = i - n + k as isize;
        if idx < 0 { return Ok(false); }
        if !segment_matches(at(padded, idx), m)? { return Ok(false); }
    }
    Ok(true)
}

/// `matchAfter`: env.after[0] is adjacent to the target.
fn match_after(padded: &[Seg], i: isize, after: Option<&Value>) -> Result<bool, String> {
    let Some(list) = after.and_then(|b| b.as_array()) else { return Ok(true) };
    for (k, m) in list.iter().enumerate() {
        let Some(seg) = at(padded, i + k as isize) else { return Ok(false) };
        if !segment_matches(Some(seg), m)? { return Ok(false); }
    }
    Ok(true)
}

// ---------------------------------------------------------------------------------------------------------------
// Transformation
// ---------------------------------------------------------------------------------------------------------------

fn fval_value(v: FVal) -> Option<Value> {
    match v {
        FVal::Undefined => None,
        FVal::Null => Some(Value::Null),
        FVal::Bool(b) => Some(Value::Bool(b)),
        FVal::Num(n) => Some(num(n)),
        FVal::Str(s) => Some(Value::String(s)),
    }
}

fn num(x: f64) -> Value { serde_json::Number::from_f64(x).map_or(Value::Null, Value::Number) }

/// `applyDelta(seg, delta)` on a padded position: a phoneme, or the boundary sentinel (`{type: 'B', f: {}}`), which
/// the JS rebuilds into a real segment from the delta alone.
fn apply_delta_seg(seg: &Seg, delta: &Value) -> Seg {
    match seg {
        Seg::P(p) => Seg::P(Arc::new(apply_delta(p, Some(delta)))),
        Seg::B => {
            if !t(Some(delta)) { return Seg::B; }
            let mut f = Map::new();
            if let Some(d) = delta.as_object() {
                for (k, v) in d {
                    let rel = v.as_str().filter(|s| is_relative(s));
                    f.insert(k.clone(), match rel { Some(s) => num(crate::js::str_to_num(s)), None => v.clone() });
                }
            }
            let g = |k: &str| f.get(k).filter(|v| !v.is_null());
            let n = |k: &str, d: f64| g(k).map_or(d, |v| v.as_f64().unwrap_or_else(|| crate::js::str_to_num(&v.js_str())));
            let b = |k: &str| g(k).map_or(false, |v| truthy(Some(v)));
            let want = delta.get("type").filter(|v| truthy(Some(v))).map(|v| v.js_str()).unwrap_or_else(|| "B".into());
            if want == "V" {
                return Seg::P(Arc::new(vowel(VowF { height: n("height", 5.0), back: n("back", 2.0), round: b("round"), nasal: b("nasal"), long: b("long"),
                    tone: g("tone").map(|v| v.as_f64().unwrap_or(f64::NAN)), stress: n("stress", 0.0), extra: Default::default() })));
            }
            let s = |k: &str, d: &str| g(k).map_or(d.to_string(), |v| v.js_str());
            Seg::P(Arc::new(consonant(ConsF { place: s("place", "alveolar"), manner: s("manner", "stop"), voice: b("voice"), lateral: b("lateral"),
                aspirated: b("aspirated"), glottalised: b("glottalised"), palatalised: b("palatalised"), labialised: b("labialised"), long: b("long"),
                extra: Default::default() })))
        }
    }
}

/// `/^[+-]\d+(\.\d+)?$/`
fn is_relative(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() < 2 || !(b[0] == b'+' || b[0] == b'-') { return false; }
    let r = &s[1..];
    let (i, f) = match r.split_once('.') { Some((i, f)) => (i, Some(f)), None => (r, None) };
    !i.is_empty() && i.bytes().all(|c| c.is_ascii_digit()) && f.map_or(true, |f| !f.is_empty() && f.bytes().all(|c| c.is_ascii_digit()))
}

/// The JS `padded.slice(i, i + len)`.
fn slice(padded: &[Seg], i: isize, len: isize) -> Vec<Seg> {
    let n = padded.len() as isize;
    let s = i.clamp(0, n) as usize;
    let e = (i + len).clamp(0, n) as usize;
    if e <= s { Vec::new() } else { padded[s..e].to_vec() }
}

/// `transform(padded, i, len, b)`: the replacement segments for one match.
fn transform(padded: &[Seg], i: isize, len: isize, b: &Value) -> Result<Vec<Seg>, String> {
    let matched = slice(padded, i, len);
    if is_empty(Some(b)) { return Ok(Vec::new()); }
    if t(b.get("swap")) { let mut m = matched; m.reverse(); return Ok(m); }
    if let Some(set) = b.get("set") {
        let spec = match set { Value::Array(a) => a.iter().map(|v| if v.is_null() { String::new() } else { v.js_str() }).collect::<String>(), v => v.js_str() };
        let segs = parse_word(&spec)?;
        // vowels inherit the suprasegmentals (stress, tone) of what they replace; length and nasality do not
        let donor = matched.iter().filter_map(|s| s.ph()).find(|p| p.kind == PhType::V).cloned();
        return Ok(segs.into_iter().map(|s| {
            match (&s.f, &donor) {
                (crate::types::Features::V(sf), Some(d)) => {
                    let df = d.vow().unwrap();
                    Seg::P(Arc::new(vowel(VowF { stress: df.stress, tone: sf.tone.or(df.tone), ..sf.clone() })))
                }
                _ => Seg::P(Arc::new(s)),
            }
        }).collect());
    }
    if t(b.get("assimilate")) {
        let asm = &b["assimilate"];
        let from: Option<&Value> = asm.get("from");
        let from_after = match from { None => true, Some(v) => v.as_str() == Some("after") };
        let features: Vec<String> = match asm.get("features") {
            None => vec!["place".into()],
            Some(Value::Array(a)) => a.iter().map(|v| v.js_str()).collect(),
            Some(_) => return Err("features is not iterable".into()),
        };
        let nearest = asm.get("nearest").filter(|v| t(Some(v)));
        let mut donor: Option<&Seg> = if from_after { at(padded, i + len) } else { at(padded, i - 1) };
        if let Some(nr) = nearest {
            let step: isize = if from_after { 1 } else { -1 };
            let mut j: isize = if from_after { i + len } else { i - 1 };
            let want = nr.js_str();
            while j >= 0 && (j as usize) < padded.len() && !padded[j as usize].is_b() {
                let ty = match padded[j as usize].ph().unwrap().kind { PhType::C => "C", PhType::V => "V" };
                if ty == want { break; }
                j += step;
            }
            donor = at(padded, j);
        }
        let Some(Seg::P(d)) = donor else { return Ok(matched) };
        let mut delta = Map::new();
        for f in &features { if let Some(v) = fval_value(feature(d, f)) { delta.insert(f.clone(), v); } }
        let delta = Value::Object(delta);
        let target: isize = if from_after { len - 1 } else { 0 };
        return Ok(matched.iter().enumerate().map(|(k, s)| if k as isize == target { apply_delta_seg(s, &delta) } else { s.clone() }).collect());
    }
    if let Some(keep) = b.get("keep") {
        let idx = match keep { Value::Number(n) => n.as_f64().filter(|x| *x >= 0.0 && x.fract() == 0.0).map(|x| x as usize),
            Value::String(s) => s.parse::<usize>().ok().filter(|_| s == &s.parse::<usize>().unwrap().to_string()), _ => None };
        let Some(Seg::P(survivor)) = idx.and_then(|k| matched.get(k)) else { return Ok(matched) };
        let survivor = Seg::P(survivor.clone());
        return Ok(vec![if t(b.get("delta")) { apply_delta_seg(&survivor, &b["delta"]) } else { survivor }]);
    }
    if t(b.get("delta")) {
        return Ok(matched.iter().map(|s| if s.is_b() { Seg::B } else { apply_delta_seg(s, &b["delta"]) }).collect());
    }
    Ok(matched)
}

// ---------------------------------------------------------------------------------------------------------------
// Applying one rule to one word
// ---------------------------------------------------------------------------------------------------------------

/// `ctx` of `applyRule`: `{rootId, rank, domain, pos, diffusionKey}`. `rank` NaN is undefined.
#[derive(Clone, Debug)]
pub struct RuleCtx<'a> {
    pub root_id: Option<&'a str>,
    pub rank: f64,
    pub domain: Option<&'a str>,
    pub pos: Option<&'a str>,
    pub diffusion_key: Option<&'a str>,
}

impl Default for RuleCtx<'_> {
    fn default() -> Self { RuleCtx { root_id: None, rank: f64::NAN, domain: None, pos: None, diffusion_key: None } }
}

/// `{segments, applied, sites, skipped?}`. When nothing applied, `segments` is the input word.
#[derive(Clone, Debug)]
pub struct ApplyResult {
    pub segments: Vec<Ph>,
    pub applied: bool,
    pub sites: f64,
    /// 'conditions' or 'diffusion'
    pub skipped: Option<&'static str>,
}

/// `applyRule(segments, rule, ctx)`. Err is what the JS would throw (an unparsable `set`, a stress test past the word).
pub fn apply_rule(segments: &[Ph], rule: &Rule, ctx: &RuleCtx) -> Result<ApplyResult, String> {
    if !passes_conditions(rule, ctx) { return Ok(ApplyResult { segments: segments.to_vec(), applied: false, sites: 0.0, skipped: Some("conditions") }); }
    // the diffusion draw comes after the match: a word can only escape a change it was eligible for
    let result = match_and_transform(segments, rule)?;
    if result.applied && !passes_probability(rule, ctx) {
        return Ok(ApplyResult { segments: segments.to_vec(), applied: false, sites: 0.0, skipped: Some("diffusion") });
    }
    Ok(result)
}

fn env_side<'a>(rule: &'a Rule, k: &str) -> Option<&'a Value> { rule.env.get(k) }

/// `anySite(padded, rule)`: whether the rule has anywhere to apply, without building anything.
fn any_site(padded: &[Seg], rule: &Rule) -> Result<bool, String> {
    let insertion = is_empty(Some(&rule.a));
    let (before, after) = (env_side(rule, "before"), env_side(rule, "after"));
    for i in 0..padded.len() as isize {
        if padded[i as usize].is_b() {
            if insertion && match_before(padded, i, before)? && match_after(padded, i, after)? { return Ok(true); }
            continue;
        }
        let len = match_target(padded, i, &rule.a)?;
        if len >= 0 && (insertion || len > 0) && match_before(padded, i, before)? && match_after(padded, i + len.max(0), after)? { return Ok(true); }
    }
    Ok(false)
}

fn match_and_transform(segments: &[Ph], rule: &Rule) -> Result<ApplyResult, String> {
    let mut padded = Vec::with_capacity(segments.len() + 2);
    padded.push(Seg::B);
    padded.extend(segments.iter().map(|p| Seg::P(p.clone())));
    padded.push(Seg::B);
    if !any_site(&padded, rule)? { return Ok(ApplyResult { segments: segments.to_vec(), applied: false, sites: 0.0, skipped: None }); }
    let insertion = is_empty(Some(&rule.a));
    let (before, after) = (env_side(rule, "before"), env_side(rule, "after"));
    let mut out: Vec<Seg> = Vec::new();
    let mut sites = 0.0;
    let n = padded.len() as isize;
    let mut i: isize = 0;
    while i < n {
        if padded[i as usize].is_b() {
            // boundaries are positions, never emitted; a zero-width insertion may be anchored at one
            if insertion && match_before(&padded, i, before)? && match_after(&padded, i, after)? {
                out.extend(transform(&padded, i, 0, &rule.b)?);
                sites += 1.0;
            }
            i += 1;
            continue;
        }
        let len = match_target(&padded, i, &rule.a)?;
        let env_ok = len >= 0 && match_before(&padded, i, before)? && match_after(&padded, i + len.max(0), after)?;
        if env_ok && insertion {
            out.extend(transform(&padded, i, 0, &rule.b)?);
            sites += 1.0;
            out.push(padded[i as usize].clone());
            i += 1;
            continue;
        }
        if env_ok && len > 0 {
            out.extend(transform(&padded, i, len, &rule.b)?);
            sites += 1.0;
            i += len;
            continue;
        }
        out.push(padded[i as usize].clone());
        i += 1;
    }
    let result: Vec<Ph> = out.into_iter().filter_map(|s| if let Seg::P(p) = s { Some(p) } else { None }).collect();
    Ok(ApplyResult { segments: result, applied: sites > 0.0, sites, skipped: None })
}

/// Frequency and domain gates.
fn passes_conditions(rule: &Rule, ctx: &RuleCtx) -> bool {
    let c = &rule.conditions;
    if !t(Some(c)) { return true; }
    let numv = |v: &Value| v.as_f64().unwrap_or_else(|| crate::js::str_to_num(&v.js_str()));
    if let Some(m) = c.get("maxRank").filter(|v| !v.is_null()) { if !(ctx.rank <= numv(m)) { return false; } }
    if let Some(m) = c.get("minRank").filter(|v| !v.is_null()) { if !(ctx.rank >= numv(m)) { return false; } }
    let includes = |list: &Value, x: Option<&str>| -> bool {
        match (list, x) { (Value::Array(a), Some(x)) => a.iter().any(|v| v.as_str() == Some(x)), (Value::String(s), Some(x)) => s.contains(x), _ => false }
    };
    if t(c.get("domains")) && !includes(&c["domains"], ctx.domain) { return false; }
    if t(c.get("pos")) && !includes(&c["pos"], ctx.pos) { return false; }
    true
}

/// Lexical diffusion: a per-LEXEME draw from the rule id and the word's key, never from a running stream.
fn passes_probability(rule: &Rule, ctx: &RuleCtx) -> bool {
    let p = rule.probability;
    if p >= 1.0 { return true; }
    if p <= 0.0 { return false; }
    let key = ctx.diffusion_key.or(ctx.root_id).unwrap_or("");
    let h = hash_string(&format!("{}|{}", rule.id, key));
    ((h % 100000) as f64) / 100000.0 < p
}

// ---------------------------------------------------------------------------------------------------------------
// Authoring helpers
// ---------------------------------------------------------------------------------------------------------------

/// `makeRule(spec)`: every key present, null when unset (`stageId` lands in `rest`).
pub fn make_rule(spec: &Value) -> Rule {
    let s = |k: &str| spec.get(k).filter(|v| !v.is_null());
    let str_of = |k: &str| s(k).map(|v| v.js_str());
    let id = str_of("id").unwrap_or_default();
    let mut rest = Rest::new();
    rest.insert("stageId".into(), s("stageId").cloned().unwrap_or(Value::Null));
    Rule {
        id: id.clone(),
        year: s("year").and_then(|v| v.as_f64()).unwrap_or(f64::NAN),
        category: Some(str_of("category").unwrap_or_else(|| "other".into())),
        template: str_of("template"),
        label: str_of("label").unwrap_or(id),
        a: spec.get("a").cloned().unwrap_or(Value::Null),
        b: spec.get("b").cloned().unwrap_or(Value::Null),
        env: s("env").cloned().unwrap_or_else(|| json!({})),
        probability: s("probability").and_then(|v| v.as_f64()).unwrap_or(1.0),
        conditions: s("conditions").cloned().unwrap_or(Value::Null),
        analogue: str_of("analogue"),
        note: str_of("note"),
        rest,
    }
}

/// `lit(ipa)`: a literal IPA string as a target `{seq: [{is}...]}`.
pub fn lit(ipa: &str) -> Result<Value, String> {
    Ok(json!({ "seq": parse_word(ipa)?.iter().map(|p| json!({ "is": p.ipa })).collect::<Vec<_>>() }))
}
/// `to(ipa)`: `{set: ipa}`.
pub fn to(ipa: &str) -> Value { json!({ "set": ipa }) }
/// `del`: `{empty: true}`.
pub fn del() -> Value { json!({ "empty": true }) }

/// `formatRule(rule)`: human-readable `A > B / X _ Y`. Err is the JS TypeError for an assimilation without `features`.
pub fn format_rule(rule: &Rule) -> Result<String, String> {
    let side = |x: &Value| -> Result<String, String> {
        if is_empty(Some(x)) { return Ok("∅".into()); }
        if let Some(set) = x.get("set") {
            return Ok(match set { Value::Array(a) => join_vals(a, ""), v => v.js_str() });
        }
        if t(x.get("swap")) { return Ok("(metathesis)".into()); }
        if t(x.get("assimilate")) {
            let f = match x["assimilate"].get("features") {
                Some(Value::Array(a)) => join_vals(a, " α"),
                None => return Err("Cannot read properties of undefined (reading 'join')".into()),
                Some(Value::Null) => return Err("Cannot read properties of null (reading 'join')".into()),
                Some(_) => return Err("x.assimilate.features.join is not a function".into()),
            };
            return Ok(format!("[α{}]", f));
        }
        if t(x.get("delta")) {
            let d = x["delta"].as_object().map(|o| o.iter().map(|(k, v)| format!("{}{}", fmt_val(v), k)).collect::<Vec<_>>().join(", ")).unwrap_or_default();
            return Ok(format!("[{}]", d));
        }
        Ok(describe_matcher(Some(x)))
    };
    let (sa, sb) = (side(&rule.a)?, side(&rule.b)?);
    let empty = json!({});
    let env = if t(Some(&rule.env)) { &rule.env } else { &empty };
    let list = |k: &str| env.get(k).and_then(|v| v.as_array()).map(|a| a.iter().map(|m| describe_matcher(Some(m))).collect::<Vec<_>>().join(" ")).unwrap_or_default();
    let (l, r) = (list("before"), list("after"));
    let env_str = if !l.is_empty() || !r.is_empty() { collapse_ws(&format!(" / {} _ {}", l, r)) } else { String::new() };
    let prob = if rule.probability < 1.0 { format!("  ({}% of words)", num_to_string(jsmath::round(rule.probability * 100.0))) } else { String::new() };
    Ok(format!("{} > {}{}{}", sa, sb, env_str, prob))
}

/// `.replace(/\s+/g, ' ')`
fn collapse_ws(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_ws = false;
    for c in s.chars() {
        if is_js_space(c) { if !in_ws { out.push(' '); } in_ws = true; } else { out.push(c); in_ws = false; }
    }
    out
}

fn fmt_val(v: &Value) -> String {
    match v {
        Value::Bool(true) => "+".into(),
        Value::Bool(false) => "−".into(),
        Value::String(s) if s.starts_with('+') || s.starts_with('-') => s.clone(),
        _ => String::new(),
    }
}

/// `ruleLine(rule)`: the rule's own label with the formal notation alongside.
pub fn rule_line(rule: &Rule) -> Result<String, String> {
    let formal = format_rule(rule)?;
    if rule.label.is_empty() || rule.label == rule.id { return Ok(formal); }
    Ok(if rule.label == formal { formal } else { format!("{}   ·   {}", rule.label, formal) })
}

fn join_vals(a: &[Value], sep: &str) -> String { a.iter().map(|v| if v.is_null() { String::new() } else { v.js_str() }).collect::<Vec<_>>().join(sep) }

fn describe_matcher(m: Option<&Value>) -> String {
    let Some(m) = m.filter(|m| t(Some(m))) else { return String::new() };
    if let Some(n) = m.get("not") { return format!("¬{}", describe_matcher(Some(n))); }
    if m.get("boundary").and_then(|v| v.as_str()) == Some("#") { return "#".into(); }
    if t(m.get("any")) { return format!("{{{}}}", m["any"].as_array().map(|a| a.iter().map(|x| describe_matcher(Some(x))).collect::<Vec<_>>().join("|")).unwrap_or_default()); }
    if t(m.get("seq")) { return m["seq"].as_array().map(|a| a.iter().map(|x| describe_matcher(Some(x))).collect::<String>()).unwrap_or_default(); }
    if t(m.get("match")) { return describe_matcher(m.get("match")); }
    if let Some(is) = m.get("is") { return match is { Value::Array(a) => format!("{{{}}}", join_vals(a, ",")), v => v.js_str() }; }
    if let Some(c) = m.get("class") { return format!("[{}]", match c { Value::Array(a) => join_vals(a, "/"), v => v.js_str() }); }
    let mut bits: Vec<String> = Vec::new();
    if t(m.get("stress")) { bits.push(if m["stress"].as_str() == Some("stressed") { "V́".into() } else { "V̀".into() }); }
    if let Some(o) = m.as_object() {
        for (k, v) in o {
            if ["stress", "boundary", "optional", "not", "any"].contains(&k.as_str()) { continue; }
            if k == "type" { bits.push(if v.as_str() == Some("V") { "V".into() } else { "C".into() }); continue; }
            bits.push(describe_feature(k, v));
        }
    }
    if bits.is_empty() { "?".into() } else { format!("[{}]", bits.join(",")) }
}

/// One feature constraint, in the notation a phonologist would write.
fn describe_feature(key: &str, v: &Value) -> String {
    match v {
        Value::Bool(true) => return format!("+{}", key),
        Value::Bool(false) => return format!("−{}", key),
        Value::Object(o) => {
            if let Some(n) = o.get("not") { return format!("−{}={}", key, n.js_str()); }
            if o.contains_key("min") || o.contains_key("max") {
                let s = |k: &str| o.get(k).filter(|v| !v.is_null()).map(|v| v.js_str()).unwrap_or_default();
                return format!("{}∈{}..{}", key, s("min"), s("max"));
            }
        }
        _ => {}
    }
    if let Value::Array(a) = v { return format!("{}∈{{{}}}", key, join_vals(a, ",")); }
    if let Value::String(s) = v { if s.starts_with('+') || s.starts_with('-') { return format!("{}{}", s, key); } }
    format!("{}={}", key, v.js_str())
}

/// The phonemes of a word as `Seg`s (for callers that build padded words themselves).
pub fn segs_of(word: &[Ph]) -> Vec<Seg> { word.iter().map(|p| Seg::P(p.clone())).collect() }

