//! js/engine/soundchange/apply.js: running an ordered ruleset over one word (`evolveWord`) or a whole lexicon
//! (`evolveLexicon`, rule by rule so that inhibition can see the other words), the inventory a lexicon uses, and
//! the change log.
use crate::features::{word_to_ipa, word_to_ipa_stressed};
use crate::js::{len16, num_to_string};
use crate::lexicon::etymology::{fork_history, new_history, push_step, StepRule};
use crate::phonology::phonotactics::{mark_stress, PtView};
use crate::rng::hash_string;
use crate::soundchange::rule::{apply_compiled, apply_rule, rule_line, Applied, CompiledRule, RuleCtx};
use crate::types::{truthy, History, Inventory, Ph, PhType, Rest, Rule};
use indexmap::IndexMap;
use serde_json::{Map, Value};
use std::collections::HashMap;
use std::sync::Arc;

// ---------------------------------------------------------------------------------------------------------------
// One word
// ---------------------------------------------------------------------------------------------------------------

/// `ctx` of `evolveWord`: `{rootId, rank, domain, pos, phonotactics, history, stageId, enteredAt, diffusionKey}`.
/// `rank` NaN is undefined.
#[derive(Clone, Debug)]
pub struct WordCtx<'a> {
    pub root_id: Option<&'a str>,
    pub rank: f64,
    pub domain: Option<&'a str>,
    pub pos: Option<&'a str>,
    pub phonotactics: Option<&'a PtView>,
    pub history: Option<&'a History>,
    pub stage_id: Option<&'a str>,
    pub entered_at: Option<f64>,
    pub diffusion_key: Option<&'a str>,
}

impl Default for WordCtx<'_> {
    fn default() -> Self {
        WordCtx { root_id: None, rank: f64::NAN, domain: None, pos: None, phonotactics: None, history: None, stage_id: None, entered_at: None, diffusion_key: None }
    }
}

impl<'a> WordCtx<'a> {
    fn rule_ctx(&self) -> RuleCtx<'a> {
        RuleCtx { root_id: self.root_id, rank: self.rank, domain: self.domain, pos: self.pos, diffusion_key: self.diffusion_key }
    }
}

/// `{segments, history, ipa}`.
#[derive(Clone, Debug)]
pub struct EvolvedWord { pub segments: Vec<Ph>, pub history: History, pub ipa: String }

/// The step pushed for a rule: `{...rule, stageId: rule.stageId ?? stageId}`. A missing stage on both sides is
/// null in JS; `HistoryStep.stageId` is a string, so it is "" here (no caller leaves both unset).
fn step_of(rule: &Rule, stage_id: Option<&str>) -> StepRule { StepRule::of_rule(rule, stage_id.unwrap_or("")) }

/// `rule.year != null && rule.year < enteredAt`: a loan skips the changes from before it arrived.
fn before_arrival(rule: &Rule, entered_at: Option<f64>) -> bool {
    match entered_at { Some(e) => !rule.year.is_nan() && rule.year < e, None => false }
}

/// `evolveWord(segments, rules, ctx)`. Err is what the JS throws (a rule that cannot be applied).
pub fn evolve_word(segments: &[Ph], rules: &[Rule], ctx: &WordCtx) -> Result<EvolvedWord, String> {
    let mut current: Vec<Ph> = segments.to_vec();
    let mut history = match ctx.history {
        Some(h) => fork_history(h),
        None => new_history(ctx.root_id.unwrap_or(""), segments, ctx.stage_id.unwrap_or("")),
    };
    if let Some(pt) = ctx.phonotactics { current = mark_stress(&current, pt, false); }
    let rctx = ctx.rule_ctx();
    for rule in rules {
        if before_arrival(rule, ctx.entered_at) { continue; }
        match apply_compiled(&current, &CompiledRule::of(rule), &rctx)? {
            Applied::Yes { segments, .. } => {
                // the minimal word constraint: a change never empties a word
                if segments.is_empty() && !current.is_empty() { continue; }
                push_step(&mut history, &step_of(rule, ctx.stage_id), &current, &segments, true);
                current = segments;
            }
            Applied::No(Some("diffusion")) => { push_step(&mut history, &step_of(rule, ctx.stage_id), &current, &current, false); }
            Applied::No(_) => {}
        }
    }
    let ipa = word_to_ipa(&current);
    Ok(EvolvedWord { segments: current, history, ipa })
}

// ---------------------------------------------------------------------------------------------------------------
// A lexicon
// ---------------------------------------------------------------------------------------------------------------

/// What `evolveLexicon` reads off an entry, and the `{...entry, form, ipa}` it writes back. Implemented for the
/// typed [`crate::types::Entry`] and for [`ValEntry`], a JS object kept as it is (any key order, any keys).
pub trait LexEntry: Clone {
    fn id(&self) -> &str;
    fn form(&self) -> &[Ph];
    /// `entry.rank` for the rule's conditions: NaN for undefined, 0 for null (as `null <= n` reads it).
    fn rank(&self) -> f64;
    fn domain(&self) -> Option<&str>;
    fn pos(&self) -> Option<&str>;
    /// The key `entry.pos` has in a JS Map (a string, null and undefined are three keys).
    fn pos_key(&self) -> String;
    /// `!!entry.paradigm`
    fn has_paradigm(&self) -> bool;
    /// `entry.paradigm?.stem`
    fn paradigm_stem(&self) -> Option<&str>;
    /// `!!entry.retired`
    fn is_retired(&self) -> bool;
    /// `!!entry.wider`
    fn is_wider(&self) -> bool;
    /// `entry.enteredAt` when not null/undefined.
    fn entered_at(&self) -> Option<f64>;
    /// `{...entry, form, ipa}`
    fn with_form(&self, form: Vec<Ph>, ipa: String) -> Self;
}

fn rest_num(v: Option<&Value>) -> Option<f64> {
    match v { None | Some(Value::Null) => None, Some(v) => Some(v.as_f64().unwrap_or_else(|| crate::js::str_to_num(&crate::js::JsStr::js_str(v)))) }
}

impl LexEntry for crate::types::Entry {
    fn id(&self) -> &str { &self.id }
    fn form(&self) -> &[Ph] { &self.form }
    fn rank(&self) -> f64 { self.rank }
    fn domain(&self) -> Option<&str> { Some(&self.domain) }
    fn pos(&self) -> Option<&str> { Some(&self.pos) }
    fn pos_key(&self) -> String { format!("s:{}", self.pos) }
    fn has_paradigm(&self) -> bool { truthy(self.rest.get("paradigm")) }
    fn paradigm_stem(&self) -> Option<&str> { self.rest.get("paradigm").and_then(|p| p.get("stem")).and_then(|s| s.as_str()) }
    fn is_retired(&self) -> bool { truthy(self.rest.get("retired")) }
    fn is_wider(&self) -> bool { truthy(self.rest.get("wider")) }
    fn entered_at(&self) -> Option<f64> { rest_num(self.rest.get("enteredAt")) }
    fn with_form(&self, form: Vec<Ph>, ipa: String) -> Self { let mut e = self.clone(); e.form = form; e.ipa = ipa; e }
}

/// An entry as the JS object it is: its keys in their own order, the form read out as phonemes.
#[derive(Clone, Debug)]
pub struct ValEntry { pub obj: Map<String, Value>, pub form: Vec<Ph> }

impl ValEntry {
    pub fn from_value(v: &Value) -> ValEntry {
        let obj = v.as_object().cloned().unwrap_or_default();
        let form = obj.get("form").and_then(|f| f.as_array()).map(|a| a.iter().map(|p| Arc::new(serde_json::from_value(p.clone()).expect("phoneme"))).collect()).unwrap_or_default();
        ValEntry { obj, form }
    }
    pub fn to_value(&self) -> Value { Value::Object(self.obj.clone()) }
    fn s(&self, k: &str) -> Option<&str> { self.obj.get(k).and_then(|v| v.as_str()) }
}

impl LexEntry for ValEntry {
    fn id(&self) -> &str { self.s("id").unwrap_or("") }
    fn form(&self) -> &[Ph] { &self.form }
    fn rank(&self) -> f64 {
        match self.obj.get("rank") { None => f64::NAN, Some(Value::Null) => 0.0, Some(v) => v.as_f64().unwrap_or(f64::NAN) }
    }
    fn domain(&self) -> Option<&str> { self.s("domain") }
    fn pos(&self) -> Option<&str> { self.s("pos") }
    fn pos_key(&self) -> String {
        match self.obj.get("pos") { None => "u".into(), Some(Value::Null) => "n".into(), Some(Value::String(s)) => format!("s:{}", s), Some(v) => format!("v:{}", crate::js::stringify(v)) }
    }
    fn has_paradigm(&self) -> bool { truthy(self.obj.get("paradigm")) }
    fn paradigm_stem(&self) -> Option<&str> { self.obj.get("paradigm").and_then(|p| p.get("stem")).and_then(|s| s.as_str()) }
    fn is_retired(&self) -> bool { truthy(self.obj.get("retired")) }
    fn is_wider(&self) -> bool { truthy(self.obj.get("wider")) }
    fn entered_at(&self) -> Option<f64> { rest_num(self.obj.get("enteredAt")) }
    fn with_form(&self, form: Vec<Ph>, ipa: String) -> Self {
        let mut obj = self.obj.clone();
        obj.insert("form".into(), Value::Array(form.iter().map(|p| serde_json::to_value(&**p).expect("phoneme")).collect()));
        obj.insert("ipa".into(), Value::String(ipa));
        ValEntry { obj, form }
    }
}

/// Words of the same part of speech compete hardest for a slot in the sentence.
const INHIBIT_SAME_POS: f64 = 0.6;
const INHIBIT_OTHER_POS: f64 = 0.25;

/// A change everywhere (no environment, every word) is a merger and is never inhibited.
fn is_merger(rule: &Rule) -> bool {
    if rule.probability < 1.0 { return false; }
    let env = &rule.env;
    if !truthy(Some(env)) { return true; }
    let has_len = |k: &str| match env.get(k) {
        Some(Value::Array(a)) => !a.is_empty(),
        Some(Value::String(s)) => !s.is_empty(),
        _ => false,
    };
    !has_len("before") && !has_len("after")
}

/// `wordToIpa(form).replace(/[ˈˌ]/gu, '')`
fn plain_key(form: &[Ph]) -> String { word_to_ipa(form).chars().filter(|c| *c != 'ˈ' && *c != 'ˌ').collect() }

/// `opts` of `evolveLexicon`.
#[derive(Clone, Debug, Default)]
pub struct LexOpts<'a> {
    pub phonotactics: Option<&'a PtView>,
    pub stage_id: Option<&'a str>,
    pub histories: Option<&'a IndexMap<String, History>>,
}

/// `{changed, unchanged, sites, byRule}` (`sites` is never counted, as in the JS).
#[derive(Clone, Debug, Default)]
pub struct LexStats { pub changed: f64, pub unchanged: f64, pub sites: f64, pub by_rule: IndexMap<String, f64> }

#[derive(Clone, Debug)]
pub struct EvolvedLexicon<E> { pub entries: Vec<E>, pub histories: IndexMap<String, History>, pub stats: LexStats }

struct Word<'a, E> {
    entry: &'a E,
    competes: bool,
    form: Vec<Ph>,
    history: History,
    diffusion_key: &'a str,
    /// `plainKey(form)` of the current form (competing words only) and the entry's `pos` key
    key: String,
    pos_key: String,
    entered_at: Option<f64>,
}

/// `evolveLexicon(entries, rules, opts)`: rule by rule over the whole lexicon, carrying each word's history.
pub fn evolve_lexicon<E: LexEntry>(entries: &[E], rules: &[Rule], opts: &LexOpts) -> Result<EvolvedLexicon<E>, String> {
    let stage = opts.stage_id;
    let mut lap = crate::project::evolve::Lap::new();
    let mut words: Vec<Word<E>> = entries.iter().map(|entry| {
        let form = match opts.phonotactics { Some(pt) => mark_stress(entry.form(), pt, false), None => entry.form().to_vec() };
        let history = match opts.histories.and_then(|h| h.get(entry.id())) {
            Some(h) => fork_history(h),
            None => new_history(entry.id(), entry.form(), stage.unwrap_or("")),
        };
        let competes = !entry.has_paradigm() && !entry.is_retired();
        let key = if competes { plain_key(&form) } else { String::new() };
        Word { entry, competes, form, history, diffusion_key: entry.paradigm_stem().unwrap_or(entry.id()), key, pos_key: entry.pos_key(), entered_at: entry.entered_at() }
    }).collect();

    // which parts of speech own each form, among competing words
    let mut owners: HashMap<String, IndexMap<String, i64>> = HashMap::new();
    fn own(owners: &mut HashMap<String, IndexMap<String, i64>>, key: &str, pos: &str, d: i64) {
        let m = match owners.get_mut(key) { Some(m) => m, None => owners.entry(key.to_string()).or_default() };
        match m.get_mut(pos) { Some(n) => *n += d, None => { m.insert(pos.to_string(), d); } }
    }
    for w in &words { if w.competes && !w.entry.is_wider() { own(&mut owners, &w.key, &w.pos_key, 1); } }

    lap.at("lex: init");
    for rule in rules {
        let step = step_of(rule, stage);
        let merger = is_merger(rule);
        let cr = CompiledRule::of(rule);
        for w in words.iter_mut() {
            if before_arrival(rule, w.entered_at) { continue; }
            let rctx = RuleCtx { root_id: Some(w.entry.id()), rank: w.entry.rank(), domain: w.entry.domain(), pos: w.entry.pos(), diffusion_key: Some(w.diffusion_key) };
            match apply_compiled(&w.form, &cr, &rctx)? {
                Applied::Yes { segments, .. } => {
                    if segments.is_empty() && !w.form.is_empty() { continue; }
                    if w.competes {
                        let to = plain_key(&segments);
                        let rivals = if to != w.key && !merger { owners.get(&to) } else { None };
                        if let Some(rivals) = rivals {
                            let same_pos = rivals.get(&w.pos_key).copied().unwrap_or(0) > 0;
                            let any_pos = rivals.values().any(|n| *n > 0);
                            let p = if same_pos { INHIBIT_SAME_POS } else if any_pos { INHIBIT_OTHER_POS } else { 0.0 };
                            if p > 0.0 && ((hash_string(&format!("inhibit|{}|{}", rule.id, w.entry.id())) % 100000) as f64) / 100000.0 < p {
                                let mut blocked = step.clone();
                                blocked.label = Some(format!("{} (blocked: would merge with an existing word)", rule.label));
                                push_step(&mut w.history, &blocked, &w.form, &w.form, false);
                                continue;
                            }
                        }
                        if !w.entry.is_wider() {
                            own(&mut owners, &w.key, &w.pos_key, -1);
                            own(&mut owners, &to, &w.pos_key, 1);
                        }
                        w.key = to;
                    }
                    push_step(&mut w.history, &step, &w.form, &segments, true);
                    w.form = segments;
                }
                Applied::No(Some("diffusion")) => { push_step(&mut w.history, &step, &w.form, &w.form, false); }
                Applied::No(_) => {}
            }
        }
    }

    lap.at("lex: rules");
    let mut stats = LexStats::default();
    let mut out = Vec::with_capacity(words.len());
    let mut histories: IndexMap<String, History> = IndexMap::new();
    for w in words {
        let ipa = word_to_ipa(&w.form);
        if ipa != word_to_ipa(w.entry.form()) { stats.changed += 1.0; } else { stats.unchanged += 1.0; }
        histories.insert(w.entry.id().to_string(), w.history);
        out.push(w.entry.with_form(w.form, ipa));
    }
    // per-rule impact for the change log (inherited steps with the same rule id count too, as in the JS)
    let mut applied: HashMap<&str, usize> = HashMap::new();
    for h in histories.values() {
        for s in &h.steps { if s.applied { *applied.entry(s.rule_id.as_str()).or_insert(0) += 1; } }
    }
    for rule in rules {
        stats.by_rule.insert(rule.id.clone(), applied.get(rule.id.as_str()).copied().unwrap_or(0) as f64);
    }
    lap.at("lex: out");
    Ok(EvolvedLexicon { entries: out, histories, stats })
}

// ---------------------------------------------------------------------------------------------------------------
// Inventory bookkeeping
// ---------------------------------------------------------------------------------------------------------------

/// `inventoryFromLexicon(entries)`: the phonemes the words use, commonest first; `counts` in first-seen order.
pub fn inventory_from_lexicon<'a, I: IntoIterator<Item = &'a [Ph]>>(forms: I) -> Inventory {
    let mut seen: IndexMap<String, (Ph, f64)> = IndexMap::new();
    for form in forms {
        for ph in form {
            seen.entry(ph.ipa.clone()).or_insert_with(|| (ph.clone(), 0.0)).1 += 1.0;
        }
    }
    let mut list: Vec<&(Ph, f64)> = seen.values().collect();
    list.sort_by(|a, b| crate::js::ord(b.1 - a.1));
    Inventory {
        consonants: list.iter().filter(|x| x.0.kind == PhType::C).map(|x| x.0.clone()).collect(),
        vowels: list.iter().filter(|x| x.0.kind == PhType::V).map(|x| x.0.clone()).collect(),
        counts: Some(seen.iter().map(|(k, v)| (k.clone(), v.1)).collect()),
        rest: Rest::new(),
    }
}

/// `diffInventories(before, after)`: `{lost, gained, kept}`.
#[derive(Clone, Debug, PartialEq)]
pub struct InventoryDiff { pub lost: Vec<String>, pub gained: Vec<String>, pub kept: Vec<String> }

pub fn diff_inventories(before: &Inventory, after: &Inventory) -> InventoryDiff {
    let set = |inv: &Inventory| -> indexmap::IndexSet<String> { inv.consonants.iter().chain(inv.vowels.iter()).map(|p| p.ipa.clone()).collect() };
    let (b, a) = (set(before), set(after));
    InventoryDiff {
        lost: b.iter().filter(|x| !a.contains(*x)).cloned().collect(),
        gained: a.iter().filter(|x| !b.contains(*x)).cloned().collect(),
        kept: b.iter().filter(|x| a.contains(*x)).cloned().collect(),
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Reporting
// ---------------------------------------------------------------------------------------------------------------

/// `formatChangeLog(rules, stats, {from, to})`. `by_rule` is `stats?.byRule` (None for no stats).
pub fn format_change_log(rules: &[Rule], by_rule: Option<&IndexMap<String, f64>>, from: Option<f64>, to: Option<f64>) -> Result<String, String> {
    let mut l: Vec<String> = Vec::new();
    for rule in rules {
        let n = by_rule.and_then(|m| m.get(&rule.id)).copied();
        let when = if !rule.year.is_nan() { format!("c. {}", num_to_string(rule.year)) }
            else if let (Some(f), Some(t)) = (from, to) { format!("{}–{}", num_to_string(f), num_to_string(t)) } else { String::new() };
        let mut line = rule_line(rule)?;
        if !when.is_empty() { line += &format!("   ({})", when); }
        if let Some(n) = n { line += &format!("  — {} word{}", num_to_string(n), if n == 1.0 { "" } else { "s" }); }
        l.push(line);
        if let Some(a) = rule.analogue.as_ref().filter(|a| !a.is_empty()) { l.push(format!("      cf. {}", a)); }
        if n == Some(0.0) { l.push("      ⚠ no effect — its environment may have been destroyed by an earlier rule".into()); }
    }
    Ok(l.join("\n"))
}

/// `s.padEnd(n)` in UTF-16 units.
pub fn pad_end16(s: &str, n: usize) -> String {
    let len = len16(s);
    if len >= n { s.to_string() } else { format!("{}{}", s, " ".repeat(n - len)) }
}

/// `trace(segments, rules, ctx)`: one word through a ruleset, every step shown.
pub fn trace(segments: &[Ph], rules: &[Rule], ctx: &WordCtx) -> Result<String, String> {
    let mut current: Vec<Ph> = match ctx.phonotactics { Some(pt) => mark_stress(segments, pt, false), None => segments.to_vec() };
    let mut l = vec![format!("      {}", word_to_ipa_stressed(&current))];
    let rctx = ctx.rule_ctx();
    for rule in rules {
        let res = apply_rule(&current, rule, &rctx)?;
        if res.applied {
            l.push(format!("  {} → {}", pad_end16(&rule_line(rule)?, 52), word_to_ipa_stressed(&res.segments)));
            current = res.segments;
        }
    }
    Ok(l.join("\n"))
}
