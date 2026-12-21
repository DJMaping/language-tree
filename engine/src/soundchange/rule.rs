//! js/engine/soundchange/rule.js: the sound change rule `A > B / X _ Y`, its matching and its application.
//!
//! Rules apply SIMULTANEOUSLY within themselves (every site is found on the word as it was before the rule ran) and
//! SEQUENTIALLY to each other. Word edges are real positions: the word is padded with boundary sentinels.
use crate::features::{apply_delta, consonant, feature, parse_word, vowel, FVal, Matcher};
use crate::js::{is_js_space, num_to_string, JsStr};
use crate::fx::HashMap as FxMap;
use crate::jsmath;
use crate::rng::HashString;
use crate::types::{truthy, ConsF, Ph, PhType, Phoneme, Rest, Rule, VowF};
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

/// A padded position, borrowed: `None` is the boundary sentinel.
type PS<'a> = Option<&'a Ph>;

/// `segmentMatches(seg, m)`. `seg` None is a position past the padded word (JS undefined); Err is the JS TypeError
/// when a stress condition reads it.
pub fn segment_matches(seg: Option<&Seg>, m: &Value) -> Result<bool, String> {
    let ps: Option<PS> = seg.map(|s| match s { Seg::B => None, Seg::P(p) => Some(p) });
    SegMatcher::of(m).test(ps)
}

/// The stress a matcher asks for.
#[derive(Clone, Debug)]
pub struct StressReq { stressed: bool, unstressed: bool, num: Option<f64> }

/// A `segmentMatches` matcher read once: `SegMatcher::of(m).test(seg)` is `segmentMatches(seg, m)`, an `any` that
/// is not an array failing when it is reached, as in the JS.
#[derive(Clone, Debug)]
pub enum SegMatcher {
    /// `!m`
    True,
    Not(Box<SegMatcher>),
    Any(Vec<SegMatcher>),
    /// a truthy `any` that is not an array
    AnyErr,
    /// `boundary: '#'`
    Boundary,
    /// a segment (never the boundary); `stress` present (any value) needs one; `feat` None: no features left
    Seg { stress: Option<StressReq>, feat: Option<Matcher> },
}

impl SegMatcher {
    pub fn of(m: &Value) -> SegMatcher {
        if !t(Some(m)) { return SegMatcher::True; }
        if let Some(n) = m.get("not") { return SegMatcher::Not(Box::new(SegMatcher::of(n))); }
        if t(m.get("any")) {
            return match m.get("any").and_then(|a| a.as_array()) { Some(list) => SegMatcher::Any(list.iter().map(SegMatcher::of).collect()), None => SegMatcher::AnyErr };
        }
        if m.get("boundary").and_then(|b| b.as_str()) == Some("#") { return SegMatcher::Boundary; }
        let stress = m.get("stress").map(|st| StressReq { stressed: st.as_str() == Some("stressed"), unstressed: st.as_str() == Some("unstressed"), num: st.as_f64() });
        let feat = match m.as_object() {
            None => None,
            Some(obj) => {
                let strip = obj.contains_key("boundary") || obj.contains_key("stress") || obj.contains_key("optional");
                if !strip {
                    if obj.is_empty() { None } else { Some(Matcher::of(m)) }
                } else if obj.keys().all(|k| k == "boundary" || k == "stress" || k == "optional") { None } else {
                    Some(Matcher::of_obj(obj, &["boundary", "stress", "optional"]))
                }
            }
        };
        SegMatcher::Seg { stress, feat }
    }

    /// `segmentMatches(ph, m)` on a phoneme.
    pub fn test_ph(&self, ph: &Ph) -> Result<bool, String> { self.test(Some(Some(ph))) }

    /// `seg`: None past the word, `Some(None)` the boundary.
    fn test(&self, seg: Option<PS>) -> Result<bool, String> {
        match self {
            SegMatcher::True => Ok(true),
            SegMatcher::Not(n) => Ok(!n.test(seg)?),
            SegMatcher::Any(list) => { for sub in list { if sub.test(seg)? { return Ok(true); } } Ok(false) }
            SegMatcher::AnyErr => Err("m.any.some is not a function".into()),
            SegMatcher::Boundary => Ok(matches!(seg, Some(None))),
            SegMatcher::Seg { stress, feat } => {
                if matches!(seg, Some(None)) { return Ok(false); }
                if let Some(st) = stress {
                    let Some(Some(p)) = seg else { return Err(UNDEF_TYPE.into()) };
                    let s = match p.vow() { Some(v) => if v.stress == 0.0 || v.stress.is_nan() { 0.0 } else { v.stress }, None => -1.0 };
                    if st.stressed && s != 1.0 { return Ok(false); }
                    if st.unstressed && s != 0.0 { return Ok(false); }
                    if let Some(n) = st.num { if s != n { return Ok(false); } }
                }
                match feat {
                    None => Ok(true),
                    Some(f) => Ok(f.test(seg.flatten().map(|p| &**p))),
                }
            }
        }
    }
}

fn at<'p, 'a>(padded: &'p [PS<'a>], i: isize) -> Option<PS<'a>> { if i < 0 { None } else { padded.get(i as usize).copied() } }

/// `rule.a` read once: `isEmpty(a)`, or the sequence of matchers `matchTarget` walks.
#[derive(Clone, Debug)]
enum Target { Empty, Seq(Vec<SegMatcher>) }

impl Target {
    fn of(a: &Value) -> Target {
        if is_empty(Some(a)) { return Target::Empty; }
        if t(a.get("seq")) {
            return Target::Seq(a["seq"].as_array().map(|v| v.iter().map(SegMatcher::of).collect()).unwrap_or_default());
        }
        Target::Seq(vec![SegMatcher::of(if t(a.get("match")) { &a["match"] } else { a })])
    }
}

/// `matchTarget(padded, i, a)`: segments consumed, or -1.
fn match_target(padded: &[PS], i: isize, a: &Target) -> Result<isize, String> {
    let Target::Seq(seq) = a else { return Ok(0) };
    for (k, m) in seq.iter().enumerate() {
        if !m.test(at(padded, i + k as isize))? { return Ok(-1); }
    }
    Ok(seq.len() as isize)
}

/// `matchBefore`: env.before[last] is adjacent to the target. `before` None: not an array.
fn match_before(padded: &[PS], i: isize, before: Option<&[SegMatcher]>) -> Result<bool, String> {
    let Some(list) = before else { return Ok(true) };
    if list.is_empty() { return Ok(true); }
    let n = list.len() as isize;
    for (k, m) in list.iter().enumerate() {
        let idx = i - n + k as isize;
        if idx < 0 { return Ok(false); }
        if !m.test(at(padded, idx))? { return Ok(false); }
    }
    Ok(true)
}

/// `matchAfter`: env.after[0] is adjacent to the target.
fn match_after(padded: &[PS], i: isize, after: Option<&[SegMatcher]>) -> Result<bool, String> {
    let Some(list) = after else { return Ok(true) };
    for (k, m) in list.iter().enumerate() {
        let Some(seg) = at(padded, i + k as isize) else { return Ok(false) };
        if !m.test(Some(seg))? { return Ok(false); }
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
fn slice(padded: &[PS], i: isize, len: isize) -> Vec<Seg> {
    let n = padded.len() as isize;
    let s = i.clamp(0, n) as usize;
    let e = (i + len).clamp(0, n) as usize;
    if e <= s { Vec::new() } else { padded[s..e].iter().map(|p| match p { None => Seg::B, Some(p) => Seg::P((*p).clone()) }).collect() }
}

/// `transform(padded, i, len, b)`: the replacement segments for one match.
fn transform(padded: &[PS], i: isize, len: isize, b: &Value, memo: &Memo) -> Result<Vec<Seg>, String> {
    let matched = slice(padded, i, len);
    if is_empty(Some(b)) { return Ok(Vec::new()); }
    if t(b.get("swap")) { let mut m = matched; m.reverse(); return Ok(m); }
    if let Some(set) = b.get("set") {
        return Ok(memo.set_of(set, matched.iter().filter_map(|s| s.ph()).find(|p| p.kind == PhType::V))?.into_iter().map(Seg::P).collect());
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
        let mut donor: Option<PS> = if from_after { at(padded, i + len) } else { at(padded, i - 1) };
        if let Some(nr) = nearest {
            let step: isize = if from_after { 1 } else { -1 };
            let mut j: isize = if from_after { i + len } else { i - 1 };
            let want = nr.js_str();
            while j >= 0 && (j as usize) < padded.len() && padded[j as usize].is_some() {
                let ty = match padded[j as usize].unwrap().kind { PhType::C => "C", PhType::V => "V" };
                if ty == want { break; }
                j += step;
            }
            donor = at(padded, j);
        }
        let Some(Some(d)) = donor else { return Ok(matched) };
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
        return Ok(vec![if t(b.get("delta")) { memo.delta_seg(&survivor, &b["delta"]) } else { survivor }]);
    }
    if t(b.get("delta")) {
        return Ok(matched.iter().map(|s| if s.is_b() { Seg::B } else { memo.delta_seg(s, &b["delta"]) }).collect());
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

/// What [`apply_compiled`] found: the word changed, or not (and why, as `skipped`).
#[derive(Clone, Debug)]
pub enum Applied {
    Yes { segments: Vec<Ph>, sites: f64 },
    /// nothing applied: `skipped` is 'conditions', 'diffusion' or None
    No(Option<&'static str>),
}

/// The frequency and domain gates, read once.
#[derive(Clone, Debug)]
struct Conds { max_rank: Option<f64>, min_rank: Option<f64>, domains: Option<Value>, pos: Option<Value> }

/// A rule read once for applying to many words: `apply_compiled(w, &CompiledRule::of(rule), ctx)` is
/// `apply_rule(w, rule, ctx)`.
#[derive(Clone, Debug)]
pub struct CompiledRule<'r> {
    pub rule: &'r Rule,
    insertion: bool,
    target: Target,
    before: Option<Vec<SegMatcher>>,
    after: Option<Vec<SegMatcher>>,
    conds: Option<Conds>,
    makes: Makes<'r>,
    memo: Memo,
}

/// What a rule's `b` is, read once: the common kinds have a short way through [`match_and_transform`].
#[derive(Clone, Debug)]
enum Makes<'r> { Nothing, Set, Delta(&'r Value), Other }
impl<'r> Makes<'r> {
    /// In the order [`transform`] asks.
    fn of(b: &'r Value) -> Makes<'r> {
        if is_empty(Some(b)) { return Makes::Nothing; }
        if t(b.get("swap")) { return Makes::Other; }
        if b.get("set").is_some() { return Makes::Set; }
        if t(b.get("assimilate")) || b.get("keep").is_some() { return Makes::Other; }
        if t(b.get("delta")) { Makes::Delta(&b["delta"]) } else { Makes::Other }
    }
}

/// What a rule's `b` makes, kept between words: the parsed `set`, and `applyDelta` of each phoneme (by its features),
/// one phoneme shared by every word it lands in (phonemes are never changed).
#[derive(Clone, Debug, Default)]
struct Memo {
    set: std::cell::OnceCell<Result<Vec<Ph>, String>>,
    delta: std::cell::RefCell<crate::fx::HashMap<PhKey, Ph>>,
}

/// The features `applyDelta` reads of a phoneme (its kind and named features), as a key.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum PhKey { C(PhType, String, String, u8), V(PhType, u64, u64, u8, Option<u64>, u64) }

fn ph_key(p: &Phoneme) -> Option<PhKey> {
    match &p.f {
        crate::types::Features::C(c) => {
            if !c.extra.is_empty() { return None; }
            let bits = [c.voice, c.lateral, c.aspirated, c.glottalised, c.palatalised, c.labialised, c.long].iter().enumerate().fold(0u8, |m, (i, b)| m | ((*b as u8) << i));
            Some(PhKey::C(p.kind, c.place.clone(), c.manner.clone(), bits))
        }
        crate::types::Features::V(v) => {
            if !v.extra.is_empty() { return None; }
            let bits = (v.round as u8) | ((v.nasal as u8) << 1) | ((v.long as u8) << 2);
            Some(PhKey::V(p.kind, v.height.to_bits(), v.back.to_bits(), bits, v.tone.map(|t| t.to_bits()), v.stress.to_bits()))
        }
    }
}

impl Memo {
    /// A `set`'s segments, its vowels taking the suprasegmentals (stress, tone) of the first vowel they replace;
    /// length and nasality are not taken over.
    fn set_of(&self, set: &Value, donor: Option<&Ph>) -> Result<Vec<Ph>, String> {
        let segs = self.set.get_or_init(|| {
            let spec = match set { Value::Array(a) => a.iter().map(|v| if v.is_null() { String::new() } else { v.js_str() }).collect::<String>(), v => v.js_str() };
            parse_word(&spec).map(|w| w.into_iter().map(Arc::new).collect::<Vec<Ph>>())
        });
        let segs = match segs { Ok(s) => s, Err(e) => return Err(e.clone()) };
        Ok(segs.iter().map(|s| match (&s.f, donor.and_then(|d| d.vow())) {
            (crate::types::Features::V(sf), Some(df)) => Arc::new(vowel(VowF { stress: df.stress, tone: sf.tone.or(df.tone), ..sf.clone() })),
            _ => s.clone(),
        }).collect())
    }
    /// `applyDelta(seg, delta)` for the rule's own delta.
    fn delta_seg(&self, seg: &Seg, delta: &Value) -> Seg {
        match seg { Seg::P(p) => Seg::P(self.delta_ph(p, delta)), Seg::B => apply_delta_seg(seg, delta) }
    }
    fn delta_ph(&self, p: &Ph, delta: &Value) -> Ph {
        let Some(k) = ph_key(p) else { return Arc::new(apply_delta(p, Some(delta))) };
        if let Some(done) = self.delta.borrow().get(&k) { return done.clone(); }
        let made = Arc::new(apply_delta(p, Some(delta)));
        self.delta.borrow_mut().insert(k, made.clone());
        made
    }
}

impl<'r> CompiledRule<'r> {
    pub fn of(rule: &'r Rule) -> CompiledRule<'r> {
        let side = |k: &str| env_side(rule, k).and_then(|b| b.as_array()).map(|l| l.iter().map(SegMatcher::of).collect());
        let c = &rule.conditions;
        let numv = |v: &Value| v.as_f64().unwrap_or_else(|| crate::js::str_to_num(&v.js_str()));
        let conds = if !t(Some(c)) { None } else {
            Some(Conds {
                max_rank: c.get("maxRank").filter(|v| !v.is_null()).map(numv),
                min_rank: c.get("minRank").filter(|v| !v.is_null()).map(numv),
                domains: if t(c.get("domains")) { Some(c["domains"].clone()) } else { None },
                pos: if t(c.get("pos")) { Some(c["pos"].clone()) } else { None },
            })
        };
        CompiledRule { rule, insertion: is_empty(Some(&rule.a)), target: Target::of(&rule.a), before: side("before"), after: side("after"), conds, makes: Makes::of(&rule.b), memo: Memo::default() }
    }

    /// Frequency and domain gates.
    fn passes_conditions(&self, ctx: &RuleCtx) -> bool {
        let Some(c) = &self.conds else { return true };
        if let Some(m) = c.max_rank { if !(ctx.rank <= m) { return false; } }
        if let Some(m) = c.min_rank { if !(ctx.rank >= m) { return false; } }
        let includes = |list: &Value, x: Option<&str>| -> bool {
            match (list, x) { (Value::Array(a), Some(x)) => a.iter().any(|v| v.as_str() == Some(x)), (Value::String(s), Some(x)) => s.contains(x), _ => false }
        };
        if let Some(d) = &c.domains { if !includes(d, ctx.domain) { return false; } }
        if let Some(p) = &c.pos { if !includes(p, ctx.pos) { return false; } }
        true
    }
}

/// `applyRule(segments, rule, ctx)`. Err is what the JS would throw (an unparsable `set`, a stress test past the word).
pub fn apply_rule(segments: &[Ph], rule: &Rule, ctx: &RuleCtx) -> Result<ApplyResult, String> {
    Ok(match apply_compiled(segments, &CompiledRule::of(rule), ctx)? {
        Applied::Yes { segments, sites } => ApplyResult { segments, applied: true, sites, skipped: None },
        Applied::No(skipped) => ApplyResult { segments: segments.to_vec(), applied: false, sites: 0.0, skipped },
    })
}

/// [`apply_rule`] on a compiled rule, the unchanged word not copied.
pub fn apply_compiled(segments: &[Ph], rule: &CompiledRule, ctx: &RuleCtx) -> Result<Applied, String> { apply_sited(segments, rule, ctx, false) }

/// [`apply_compiled`]; `sited`: the word is known to have a site ([`SiteFinder::any_site`]), not looked for again.
pub fn apply_sited(segments: &[Ph], rule: &CompiledRule, ctx: &RuleCtx, sited: bool) -> Result<Applied, String> {
    if !rule.passes_conditions(ctx) { return Ok(Applied::No(Some("conditions"))); }
    // the diffusion draw comes after the match: a word can only escape a change it was eligible for
    let result = match_and_transform(segments, rule, sited)?;
    if let Applied::Yes { .. } = result {
        if !passes_probability(rule.rule, ctx) { return Ok(Applied::No(Some("diffusion"))); }
    }
    Ok(result)
}

fn env_side<'a>(rule: &'a Rule, k: &str) -> Option<&'a Value> { rule.env.get(k) }

/// `anySite(padded, rule)`: whether the rule has anywhere to apply, without building anything.
fn any_site(padded: &[PS], rule: &CompiledRule) -> Result<bool, String> {
    let insertion = rule.insertion;
    let (before, after) = (rule.before.as_deref(), rule.after.as_deref());
    for i in 0..padded.len() as isize {
        if padded[i as usize].is_none() {
            if insertion && match_before(padded, i, before)? && match_after(padded, i, after)? { return Ok(true); }
            continue;
        }
        let len = match_target(padded, i, &rule.target)?;
        if len >= 0 && (insertion || len > 0) && match_before(padded, i, before)? && match_after(padded, i + len.max(0), after)? { return Ok(true); }
    }
    Ok(false)
}

/// A lexicon's phonemes as small numbers, equal phonemes (sounds and features) one number: a rule asks each of its
/// matchers about each phoneme once ([`SiteFinder`]) instead of once for every place in every word. 0 is the boundary.
#[derive(Default)]
pub struct PhIds { by_ptr: FxMap<usize, u16>, by_ipa: FxMap<String, Vec<u16>>, phs: Vec<Ph>, held: Vec<Ph> }

impl PhIds {
    /// The word's numbers, a boundary at each end; empty (and false) with more phonemes than there are numbers.
    pub fn word(&mut self, form: &[Ph], out: &mut Vec<u16>) -> bool {
        out.clear();
        out.push(0);
        for ph in form { match self.id(ph) { Some(i) => out.push(i), None => { out.clear(); return false; } } }
        out.push(0);
        true
    }
    fn id(&mut self, ph: &Ph) -> Option<u16> {
        let ptr = Arc::as_ptr(ph) as usize;
        if let Some(i) = self.by_ptr.get(&ptr) { return Some(*i); }
        let same = self.by_ipa.get(ph.ipa.as_str()).and_then(|l| l.iter().copied().find(|i| *self.phs[*i as usize - 1] == **ph));
        let i = match same {
            Some(i) => i,
            None => {
                if self.phs.len() + 1 > u16::MAX as usize { return None; }
                self.phs.push(ph.clone());
                let i = self.phs.len() as u16;
                self.by_ipa.entry(ph.ipa.clone()).or_default().push(i);
                i
            }
        };
        // a phoneme known by its address is held on to, so the address is never another's later
        if self.by_ptr.len() < 100_000 { self.by_ptr.insert(ptr, i); self.held.push(ph.clone()); }
        Some(i)
    }
    fn ph(&self, i: u16) -> &Ph { &self.phs[i as usize - 1] }
}

/// `anySite` over numbered words: each matcher's answer for a phoneme is worked out once and kept.
pub struct SiteFinder<'c, 'r> {
    rule: &'c CompiledRule<'r>,
    n: usize,
    /// per matcher (target, then before, then after), per phoneme: 0 not asked, 1 no, 2 yes
    seen: Vec<Vec<u8>>,
    /// what the rule makes of a phoneme (a delta) or of the first vowel it replaces (a set; 0: no vowel), numbered
    made: FxMap<u16, Vec<(Ph, u16)>>,
    /// the draw's hash up to the word's key ([`passes_probability`])
    draw: HashString,
}

/// What [`SiteFinder::run`] made of a word.
pub enum Ran { Changed(Vec<Ph>), Diffusion, Nothing }

impl<'c, 'r> SiteFinder<'c, 'r> {
    pub fn of(rule: &'c CompiledRule<'r>) -> SiteFinder<'c, 'r> {
        let t = match &rule.target { Target::Empty => 0, Target::Seq(s) => s.len() };
        let n = t + rule.before.as_ref().map_or(0, |b| b.len()) + rule.after.as_ref().map_or(0, |a| a.len());
        SiteFinder { rule, n: t, seen: vec![Vec::new(); n], made: FxMap::default(), draw: HashString::new().push(&rule.rule.id).push("|") }
    }
    #[inline]
    fn ask(&mut self, slot: usize, m: &SegMatcher, w: &[u16], i: usize, ids: &PhIds) -> Result<bool, String> {
        let Some(&id) = w.get(i) else { return m.test(None) };
        let row = &mut self.seen[slot];
        if row.len() <= id as usize { row.resize(ids.phs.len() + 1, 0); }
        match row[id as usize] {
            1 => Ok(false),
            2 => Ok(true),
            _ => {
                let yes = m.test(Some(if id == 0 { None } else { Some(ids.ph(id)) }))?;
                row[id as usize] = if yes { 2 } else { 1 };
                Ok(yes)
            }
        }
    }
    fn env(&mut self, w: &[u16], i: usize, after_at: usize, ids: &PhIds) -> Result<bool, String> {
        let rule = self.rule;
        let b = rule.before.as_deref().unwrap_or(&[]);
        for (k, m) in b.iter().enumerate() {
            if i + k < b.len() { return Ok(false); }
            if !self.ask(self.n + k, m, w, i + k - b.len(), ids)? { return Ok(false); }
        }
        for (k, m) in rule.after.as_deref().unwrap_or(&[]).iter().enumerate() {
            if after_at + k >= w.len() { return Ok(false); }
            if !self.ask(self.n + b.len() + k, m, w, after_at + k, ids)? { return Ok(false); }
        }
        Ok(true)
    }
    /// The segments the rule's target takes at `i` (a phoneme), its surroundings fitting; None: no site there.
    fn site(&mut self, w: &[u16], i: usize, ids: &PhIds) -> Result<Option<usize>, String> {
        let rule = self.rule;
        let len = match &rule.target {
            Target::Empty => 0,
            Target::Seq(seq) => {
                for (k, m) in seq.iter().enumerate() { if !self.ask(k, m, w, i + k, ids)? { return Ok(None); } }
                seq.len()
            }
        };
        Ok(if (rule.insertion || len > 0) && self.env(w, i, i + len, ids)? { Some(len) } else { None })
    }
    /// `anySite(padded, rule)` for a word numbered by [`PhIds::word`].
    pub fn any_site(&mut self, w: &[u16], ids: &PhIds) -> Result<bool, String> {
        for i in 0..w.len() {
            if w[i] == 0 { if self.rule.insertion && self.env(w, i, i, ids)? { return Ok(true); } }
            else if self.site(w, i, ids)?.is_some() { return Ok(true); }
        }
        Ok(false)
    }
    /// The rule on a word with a site, as [`apply_compiled`] would have it, the new word numbered into `next`.
    pub fn run(&mut self, form: &[Ph], w: &[u16], ctx: &RuleCtx, ids: &mut PhIds, next: &mut Vec<u16>) -> Result<Ran, String> {
        let rule = self.rule;
        if !rule.passes_conditions(ctx) { return Ok(Ran::Nothing); }
        if rule.insertion || matches!(rule.makes, Makes::Other) {
            return Ok(match apply_sited(form, rule, ctx, true)? {
                Applied::Yes { segments, .. } => { ids.word(&segments, next); Ran::Changed(segments) }
                Applied::No(Some("diffusion")) => Ran::Diffusion,
                Applied::No(_) => Ran::Nothing,
            });
        }
        // (a set that cannot be read fails before the draw)
        if let Makes::Set = rule.makes { rule.memo.set_of(&rule.rule.b["set"], None)?; }
        let p = rule.rule.probability;
        if !(p >= 1.0 || (p > 0.0 && ((self.draw.push(ctx.diffusion_key.or(ctx.root_id).unwrap_or("")).done() % 100000) as f64) / 100000.0 < p)) { return Ok(Ran::Diffusion); }
        let mut out: Vec<Ph> = Vec::with_capacity(form.len());
        next.clear();
        next.push(0);
        let mut i = 0;
        while i < w.len() {
            if w[i] == 0 { i += 1; continue; }
            let Some(len) = self.site(w, i, ids)? else {
                out.push(form[i - 1].clone());
                next.push(w[i]);
                i += 1;
                continue;
            };
            let hit = &w[i..(i + len).min(w.len())];
            match &rule.makes {
                Makes::Delta(d) => for id in hit.iter().copied().filter(|x| *x != 0) {
                    if !self.made.contains_key(&id) {
                        let ph = Arc::new(apply_delta(ids.ph(id), Some(d)));
                        let Some(n) = ids.id(&ph) else { return self.long_way(form, ctx, next) };
                        self.made.insert(id, vec![(ph, n)]);
                    }
                    for (ph, n) in &self.made[&id] { out.push(ph.clone()); next.push(*n); }
                },
                Makes::Set => {
                    let donor = hit.iter().copied().find(|x| *x != 0 && ids.ph(*x).kind == PhType::V).unwrap_or(0);
                    if !self.made.contains_key(&donor) {
                        let segs = rule.memo.set_of(&rule.rule.b["set"], if donor == 0 { None } else { Some(ids.ph(donor)) })?;
                        let mut list = Vec::with_capacity(segs.len());
                        for ph in segs { let Some(n) = ids.id(&ph) else { return self.long_way(form, ctx, next) }; list.push((ph, n)); }
                        self.made.insert(donor, list);
                    }
                    for (ph, n) in &self.made[&donor] { out.push(ph.clone()); next.push(*n); }
                }
                _ => {}
            }
            i += len;
        }
        next.push(0);
        Ok(Ran::Changed(out))
    }
    /// More phonemes than there are numbers: the word unnumbered from here on.
    fn long_way(&self, form: &[Ph], ctx: &RuleCtx, next: &mut Vec<u16>) -> Result<Ran, String> {
        next.clear();
        Ok(match apply_sited(form, self.rule, ctx, true)? {
            Applied::Yes { segments, .. } => Ran::Changed(segments),
            Applied::No(Some("diffusion")) => Ran::Diffusion,
            Applied::No(_) => Ran::Nothing,
        })
    }
}

/// A replacement's segments, without the boundaries (positions, never emitted).
fn emit(out: &mut Vec<Ph>, segs: Vec<Seg>) { out.extend(segs.into_iter().filter_map(|s| if let Seg::P(p) = s { Some(p) } else { None })); }

fn match_and_transform(segments: &[Ph], rule: &CompiledRule, sited: bool) -> Result<Applied, String> {
    // the padded word: on the stack when it fits
    let mut stack: [PS; 32] = [None; 32];
    let mut heap: Vec<PS> = Vec::new();
    let padded: &[PS] = if segments.len() + 2 <= stack.len() {
        for (k, p) in segments.iter().enumerate() { stack[k + 1] = Some(p); }
        &stack[..segments.len() + 2]
    } else {
        heap.reserve(segments.len() + 2);
        heap.push(None);
        heap.extend(segments.iter().map(Some));
        heap.push(None);
        &heap
    };
    if !sited && !any_site(padded, rule)? { return Ok(Applied::No(None)); }
    let insertion = rule.insertion;
    let b = &rule.rule.b;
    let (before, after) = (rule.before.as_deref(), rule.after.as_deref());
    let mut out: Vec<Ph> = Vec::with_capacity(segments.len() + 1);
    let mut sites = 0.0;
    let n = padded.len() as isize;
    let mut i: isize = 0;
    while i < n {
        if padded[i as usize].is_none() {
            // boundaries are positions, never emitted; a zero-width insertion may be anchored at one
            if insertion && match_before(&padded, i, before)? && match_after(&padded, i, after)? {
                emit(&mut out, transform(padded, i, 0, b, &rule.memo)?);
                sites += 1.0;
            }
            i += 1;
            continue;
        }
        let len = match_target(&padded, i, &rule.target)?;
        let env_ok = len >= 0 && match_before(&padded, i, before)? && match_after(&padded, i + len.max(0), after)?;
        if env_ok && insertion {
            emit(&mut out, transform(padded, i, 0, b, &rule.memo)?);
            sites += 1.0;
            out.push(padded[i as usize].unwrap().clone());
            i += 1;
            continue;
        }
        if env_ok && len > 0 {
            let hit = &padded[i as usize..((i + len) as usize).min(padded.len())];
            match &rule.makes {
                Makes::Nothing => {}
                Makes::Set => out.extend(rule.memo.set_of(&b["set"], hit.iter().flatten().copied().find(|p| p.kind == PhType::V))?),
                // (the boundary stays a boundary, which is never emitted)
                Makes::Delta(d) => for p in hit.iter().flatten() { out.push(rule.memo.delta_ph(p, d)); },
                Makes::Other => emit(&mut out, transform(padded, i, len, b, &rule.memo)?),
            }
            sites += 1.0;
            i += len;
            continue;
        }
        out.push(padded[i as usize].unwrap().clone());
        i += 1;
    }
    Ok(if sites > 0.0 { Applied::Yes { segments: out, sites } } else { Applied::No(None) })
}

/// Lexical diffusion: a per-LEXEME draw from the rule id and the word's key, never from a running stream.
fn passes_probability(rule: &Rule, ctx: &RuleCtx) -> bool {
    let p = rule.probability;
    if p >= 1.0 { return true; }
    if p <= 0.0 { return false; }
    let key = ctx.diffusion_key.or(ctx.root_id).unwrap_or("");
    let h = HashString::new().push(&rule.id).push("|").push(key).done();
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

