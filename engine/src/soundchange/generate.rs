//! js/engine/soundchange/generate.js: choosing an ordered ruleset (and the rest of the changes) for one edge.
//!
//! The JS takes the whole parent state; here it is [`GenState`], the part of it generate.js and its planners read.
//! The changeset comes back as [`GenChangeSet`], whose fields are in the order generateChangeSet writes them (a
//! stored changeset read from a state is a `types::ChangeSet` or a `Value`).
use crate::features::{apply_delta, parse_word};
use crate::js::{num_to_string, ord, JsStr};
use crate::jsmath;
use crate::lexicon::{colexify, colour, numbase, replacement, semantics};
use crate::lexicon::wider::WIDER_SHIFTS;
use crate::morphology::grammaticalisation::GState;
use crate::morphology::{analogy, articles, classifiers, evidentials, grammaticalisation, irregular, moods, pronouns};
use crate::morphology::paradigm::{is_mood_cell_entry, is_mood_word};
use crate::phonology::phonemes::phonemic_consonants_of;
use crate::phonology::phonotactics::{mark_stress, PtView};
use crate::rng::{derive, Rng};
use crate::soundchange::catalogue::{applicable, by_id, consonant_effect, pair_chance, paired, CatCtx, PairChance};
use crate::soundchange::rule::{apply_compiled, make_rule, Applied, CompiledRule, RuleCtx, SegMatcher};
use crate::types::{truthy, Entry, Inventory, Paradigm, Ph, PhType, Phonotactics, Rest, Rule, Word};
use indexmap::{IndexMap, IndexSet};
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// How many candidate rules to generate per edge, regardless of duration.
const CANDIDATE_DEPTH: usize = 64;
/// How many words to test-fire a candidate rule against.
const PROBE_SIZE: usize = 530;
const FUNCTIONAL_LOAD_SCALE: f64 = 0.003;
/// WALS 1A/2A vowel-quality counts (`EARTH_VOWELS`), keys 2..14.
pub const EARTH_VOWELS: &[(i32, f64)] = &[(2, 1.0), (3, 4.0), (4, 11.0), (5, 30.0), (6, 21.0), (7, 12.0), (8, 7.0), (9, 5.0), (10, 4.0), (11, 2.5),
    (12, 1.5), (13, 1.0), (14, 0.6)];
const TYPOLOGY_PULL: f64 = 2.0;
const SIZE_LEAN: f64 = 1.6;
const SIZE_SHARE: f64 = 0.5;
const OPEN_GATE: f64 = 150.0;
const TOP_SHARE: f64 = 0.2;
const TOP_GATE: f64 = 40.0;
const UNIVERSAL: &[(&str, &[&str])] = &[("t", &["t", "t̪"]), ("k", &["k"]), ("p", &["p"]), ("m", &["m"]), ("n", &["n", "n̪"]), ("i", &["i"]), ("u", &["u"]), ("a", &["a"])];
const UNIVERSAL_KEEP: f64 = 0.1;
const REMAKES: &[(&str, &[&str])] = &[
    ("t", &["initial-fortition", "postnasal-hardening", "final-devoicing", "voicing-merger", "deaspiration", "deaffrication", "fricative-devoicing", "excrescent-stop"]),
    ("k", &["initial-fortition", "postnasal-hardening", "final-devoicing", "voicing-merger", "deaspiration", "fricative-devoicing"]),
    ("p", &["initial-fortition", "postnasal-hardening", "final-devoicing", "voicing-merger", "deaspiration"]),
    ("i", &["raising", "monophthongisation", "unrounding"]),
    ("u", &["raising", "monophthongisation", "schwa-colouring"]),
];
const REMAKE_PULL: f64 = 3.0;
const OPEN_REPAIRS: &[&str] = &["anaptyxis", "cluster-simplification", "cluster-assimilation", "glide-coalescence", "glide-loss", "paragoge", "final-consonant-loss", "degemination"];
const GLIDES: &[&str] = &["j", "w", "ɥ", "ɰ"];
const CLOSING: &[&str] = &["syncope", "apocope", "schwa-syncope", "reduction-to-schwa", "pretonic-syncope"];

/// `EARTH_VOWELS` as the JS object.
pub fn earth_vowels_value() -> Value {
    Value::Object(EARTH_VOWELS.iter().map(|(k, v)| (k.to_string(), json!(v))).collect())
}
fn earth_vowels(n: f64) -> Option<f64> { EARTH_VOWELS.iter().find(|(k, _)| *k as f64 == n).map(|x| x.1) }
fn earth_consonants(n: f64) -> f64 {
    if n < 6.0 { 0.2 } else if n <= 14.0 { 1.8 } else if n <= 18.0 { 5.5 } else if n <= 25.0 { 5.1 } else if n <= 33.0 { 2.1 } else if n <= 40.0 { 1.2 } else { 0.4 }
}
fn closes_through_partner(id: &str) -> bool { paired(id).unwrap_or(&[]).iter().any(|p| *p == "apocope" || *p == "syncope") }

/// What generate.js reads of a parent state.
#[derive(Clone, Copy)]
pub struct GenState<'a> {
    pub lang_id: &'a str,
    pub inventory: &'a Inventory,
    pub phonotactics: Option<&'a Phonotactics>,
    /// The same phonotactics, as the phonotactics functions read it.
    pub pt: &'a PtView,
    /// `parentState.entries || []`
    pub entries: &'a [Entry],
    pub paradigm: Option<&'a Paradigm>,
    /// `paradigm.categories` as the JS object.
    pub categories: Option<&'a Value>,
    pub syntax: Option<&'a Value>,
    /// `parentState.changeSet?.rules || []`
    pub prev_rules: &'a [Rule],
}

impl<'a> GenState<'a> {
    fn g(&self, entries: &'a [Entry]) -> GState<'a> {
        GState { lang_id: self.lang_id, entries, paradigm: self.paradigm, categories: self.categories, phonotactics: Some(self.pt), syntax: self.syntax }
    }
    fn morphology(&self) -> Option<&'a str> { self.categories.and_then(|c| c.get("type")).and_then(|t| t.as_str()) }
}

/// `candidateSequence`'s options.
#[derive(Clone, Debug, Default)]
pub struct SeqOpts {
    pub id_prefix: Option<String>,
    pub edge_from: Option<f64>,
    /// template id -> weight factor (`opts.drift`)
    pub drift: Option<IndexMap<String, Value>>,
    pub consonant_target: Option<f64>,
    pub vowel_target: Option<f64>,
    pub open_syllables: bool,
    pub closed_syllables: bool,
    pub typology_pull: Option<f64>,
}

fn entered_at(e: &Entry) -> Option<f64> { e.get("enteredAt").filter(|v| !v.is_null()).map(|v| v.as_f64().unwrap_or(f64::NAN)) }

/// A deterministic spread across the lexicon (words present at the start of the edge).
fn probe_set(all: &[Entry], edge_from: Option<f64>) -> Vec<&Entry> {
    let entries: Vec<&Entry> = all.iter().filter(|e| !is_mood_cell_entry(e) && !is_mood_word(e) && !truthy(e.get("wider"))).collect();
    let eligible: Vec<&Entry> = match edge_from {
        None => entries.clone(),
        Some(f) => entries.iter().copied().filter(|e| entered_at(e).map_or(true, |x| x <= f)).collect(),
    };
    let pool = if eligible.len() >= 20 { eligible } else { entries };
    if pool.len() <= PROBE_SIZE { return pool; }
    let step = pool.len() as f64 / PROBE_SIZE as f64;
    (0..PROBE_SIZE).map(|i| pool[jsmath::floor(i as f64 * step) as usize]).collect()
}

fn ctx_of(e: &Entry) -> RuleCtx<'_> {
    RuleCtx { root_id: Some(&e.id), rank: e.rank, domain: Some(&e.domain), pos: Some(&e.pos), diffusion_key: None }
}

/// The rule on every probe word (None: it did not apply), stopping at the first error as the JS does.
fn probe_results(rule: &Rule, probe: &[Entry]) -> Result<Vec<Option<Vec<Ph>>>, String> {
    let cr = CompiledRule::of(rule);
    probe.iter().map(|e| Ok(match apply_compiled(&e.form, &cr, &ctx_of(e))? { Applied::Yes { segments, .. } => Some(segments), Applied::No(_) => None })).collect()
}

/// `wordToIpa(a) === wordToIpa(b)`, without building the strings.
fn same_ipa(a: &[Ph], b: &[Ph]) -> bool {
    if a.len() == b.len() && a.iter().zip(b).all(|(x, y)| Arc::ptr_eq(x, y)) { return true; }
    a.iter().flat_map(|p| p.ipa.bytes()).eq(b.iter().flat_map(|p| p.ipa.bytes()))
}

/// Does this rule actually CHANGE anything in this language? (the probe's forms are already stressed)
fn has_effect_of(probe: &[Entry], results: &[Option<Vec<Ph>>]) -> bool {
    probe.iter().zip(results).any(|(e, r)| r.as_ref().is_some_and(|s| !same_ipa(s, &e.form)))
}

struct Counts { v: f64, fr: bool }
fn system_counts(consonants: &[Ph], vowels: &[Ph]) -> Counts {
    let mut q: IndexSet<String> = IndexSet::new();
    for v in vowels {
        let f = v.vow().expect("a vowel");
        q.insert(format!("{}|{}|{}", num_to_string(f.height), num_to_string(f.back), f.round));
    }
    let fr = vowels.iter().any(|v| { let f = v.vow().unwrap(); f.round && f.back == 1.0 });
    let _ = consonants;
    Counts { v: q.len() as f64, fr }
}

/// The inventory plus the segments a change creates in the sample words.
fn with_probe_delta(inv: &Inv, before: &[&[Ph]], after: &[&[Ph]], rule: &Rule) -> Inv {
    // (a Map by ipa: the last phoneme seen of each sound, in first-seen order)
    fn seg<'p>(list: &[&'p [Ph]]) -> IndexMap<&'p str, &'p Ph> {
        let mut m: IndexMap<&str, &Ph> = IndexMap::new();
        for f in list { for ph in f.iter() { match m.get_mut(ph.ipa.as_str()) { Some(v) => *v = ph, None => { m.insert(ph.ipa.as_str(), ph); } } } }
        m
    }
    let (b, a) = (seg(before), seg(after));
    let unconditioned = unconditioned(rule);
    let drop: HashSet<&str> = if unconditioned { b.keys().filter(|k| !a.contains_key(*k)).copied().collect() } else { HashSet::new() };
    let keep = |list: &[Ph]| -> Vec<Ph> { list.iter().filter(|p| !drop.contains(p.ipa.as_str())).cloned().collect() };
    let have: HashSet<&str> = inv.consonants.iter().chain(inv.vowels.iter()).map(|p| p.ipa.as_str()).collect();
    let add: Vec<&Ph> = a.values().copied().filter(|p| !b.contains_key(p.ipa.as_str()) && !have.contains(p.ipa.as_str())).collect();
    let mut consonants = keep(&inv.consonants);
    consonants.extend(add.iter().filter(|p| p.kind == PhType::C).map(|p| (*p).clone()));
    let mut vowels = keep(&inv.vowels);
    vowels.extend(add.iter().filter(|p| p.kind == PhType::V).map(|p| (*p).clone()));
    Inv { consonants, vowels }
}

fn typicality(c: &Counts, cons: f64, consonant_target: Option<f64>, vowel_target: Option<f64>) -> f64 {
    vowel_pull(c.v, vowel_target) * consonant_pull(cons, consonant_target) * if c.fr { 7.0 } else { 93.0 }
}
/// `!target`
fn no_target(t: Option<f64>) -> Option<f64> { t.filter(|x| *x != 0.0 && !x.is_nan()) }
fn vowel_pull(v: f64, target: Option<f64>) -> f64 {
    match no_target(target) {
        None => jsmath::pow(earth_vowels(jsmath::max(2.0, jsmath::min(14.0, v))).unwrap_or(0.5), 1.5),
        Some(t) => jsmath::exp(-jsmath::max(0.0, jsmath::abs(v - t) - 1.0) / 1.2),
    }
}
fn consonant_pull(c: f64, target: Option<f64>) -> f64 {
    match no_target(target) {
        None => earth_consonants(c),
        Some(t) => jsmath::exp(-jsmath::max(0.0, jsmath::abs(c - t) - 1.0) / 1.5),
    }
}
fn size_lean(n: f64, target: Option<f64>) -> f64 {
    match target { None => 0.0, Some(t) => SIZE_LEAN * jsmath::max(-1.0, jsmath::min(1.0, (t - n) / 6.0)) }
}

/// `plainSound(ipa)`: the base letter without diacritics or modifier letters.
fn plain_sound(ipa: &str) -> String {
    crate::unicode::nfd(ipa).chars().filter(|c| { let u = *c as u32; !((0x300..=0x36f).contains(&u) || (0x2b0..=0x2ff).contains(&u) || (0x1d2c..=0x1d6a).contains(&u)) }).collect()
}
/// Which near-universal sounds a list of words has, as a bit set over `UNIVERSAL`.
fn universals_in<'w>(forms: impl Iterator<Item = &'w [Ph]>, memo: &mut HashMap<String, u32>) -> u32 {
    let mut have = 0u32;
    for f in forms {
        for ph in f {
            let bits = match memo.get(ph.ipa.as_str()) {
                Some(b) => *b,
                None => {
                    let b = plain_sound(&ph.ipa);
                    let mut m = 0u32;
                    for (i, (_, set)) in UNIVERSAL.iter().enumerate() { if set.contains(&b.as_str()) { m |= 1 << i; } }
                    memo.insert(ph.ipa.clone(), m);
                    m
                }
            };
            have |= bits;
        }
    }
    have
}
fn top_share<'w>(forms: impl Iterator<Item = &'w [Ph]>) -> f64 {
    let mut n: HashMap<&str, f64> = HashMap::new();
    let mut all = 0.0;
    for f in forms { for ph in f { if ph.kind == PhType::C { *n.entry(ph.ipa.as_str()).or_insert(0.0) += 1.0; all += 1.0; } } }
    let mut top = 0.0;
    for k in n.values() { if *k > top { top = *k; } }
    if all != 0.0 { top / all } else { 0.0 }
}
fn closed_share<'w>(forms: impl Iterator<Item = &'w [Ph]>) -> f64 {
    let (mut words, mut closed) = (0.0, 0.0);
    for f in forms {
        if f.is_empty() || !f.iter().any(|p| p.kind == PhType::V) { continue; }
        words += 1.0;
        let (mut run, mut last, mut seen_v, mut hit): (u32, Option<&Ph>, bool, bool) = (0, None, false, false);
        for ph in f {
            if ph.kind == PhType::V { if run >= 2 { hit = true; } run = 0; last = Some(ph); seen_v = true; continue; }
            if let Some(l) = last { if l.kind == PhType::C && l.ipa == ph.ipa { continue; } }
            if run == 0 && seen_v && GLIDES.contains(&ph.ipa.as_str()) { last = Some(ph); continue; }
            run += 1;
            last = Some(ph);
        }
        if hit || run >= 1 { closed += 1.0; }
    }
    if words != 0.0 { closed / words } else { 0.0 }
}
fn surf<'w>(forms: impl Iterator<Item = &'w [Ph]>) -> f64 {
    let mut s: HashSet<&str> = HashSet::new();
    for f in forms { for ph in f { if ph.kind == PhType::C { s.insert(ph.ipa.as_str()); } } }
    s.len() as f64
}


fn contrast_loss(probe: &[Entry], results: &[Option<Vec<Ph>>]) -> f64 {
    let words: Vec<usize> = (0..probe.len()).filter(|i| !truthy(probe[*i].get("paradigm"))).collect();
    if words.len() < 20 { return 0.0; }
    let before = distinct_plain(words.iter().map(|i| &probe[*i].form[..]));
    let after = distinct_plain(words.iter().map(|i| match &results[*i] { Some(s) if !s.is_empty() => &s[..], _ => &probe[*i].form[..] }));
    jsmath::max(0.0, before as f64 - after as f64) / before as f64
}

/// How many different `plainIpa` strings the forms have (built in one buffer).
fn distinct_plain<'w>(forms: impl Iterator<Item = &'w [Ph]>) -> usize {
    let mut buf = String::new();
    let mut spans: Vec<(usize, usize)> = Vec::new();
    for f in forms {
        let s = buf.len();
        for p in f { for c in p.ipa.chars() { if c != 'ˈ' && c != 'ˌ' { buf.push(c); } } }
        spans.push((s, buf.len()));
    }
    spans.iter().map(|(a, b)| &buf[*a..*b]).collect::<HashSet<&str>>().len()
}

/// Years per significant change, drawn once per edge.
fn interval_for(rng: &mut Rng, rate: f64) -> f64 { rng.float(40.0, 110.0) / jsmath::max(0.1, rate) }

/// The inventory the generator moves forward (`{consonants, vowels}`).
#[derive(Clone)]
struct Inv { consonants: Vec<Ph>, vowels: Vec<Ph> }
impl Inv {
    fn inventory(&self) -> Inventory { Inventory { consonants: self.consonants.clone(), vowels: self.vowels.clone(), counts: None, rest: Rest::new() } }
}

fn env_len(rule: &Rule, k: &str) -> bool { rule.env.get(k).and_then(|v| v.as_array()).map_or(false, |a| !a.is_empty()) || rule.env.get(k).and_then(|v| v.as_str()).map_or(false, |s| !s.is_empty()) }
fn unconditioned(rule: &Rule) -> bool { !truthy(Some(&rule.env)) || (!env_len(rule, "before") && !env_len(rule, "after")) }

/// Project an inventory forward through a rule, approximately.
fn project_inventory(inv: &Inv, rule: &Rule) -> Inv {
    let target = match rule.a.get("match").filter(|m| truthy(Some(m))) { Some(m) => m, None => &rule.a };
    if !truthy(Some(target)) || truthy(target.get("seq")) || truthy(target.get("empty")) { return inv.clone(); }
    let unconditioned = unconditioned(rule);
    let delta = rule.b.get("delta").filter(|d| truthy(Some(d)));
    let set = rule.b.get("set").filter(|d| truthy(Some(d)));
    let target = SegMatcher::of(target);
    let step = |list: &[Ph]| -> Vec<Ph> {
        let mut out: Vec<Ph> = Vec::new();
        for ph in list {
            let hit = target.test_ph(ph).unwrap_or(false);
            if !hit { out.push(ph.clone()); continue; }
            if !unconditioned { out.push(ph.clone()); }
            if let Some(d) = delta {
                out.push(Arc::new(apply_delta(ph, Some(d))));
            } else if let Some(s) = set {
                // an array is returned as it is (strings, dropped below); anything else but a string throws
                if let Some(s) = s.as_str() { if let Ok(list) = parse_word(s) { for p in list { out.push(Arc::new(p)); } } }
            }
        }
        let mut seen: IndexMap<String, Ph> = IndexMap::new();
        for ph in out { if !seen.contains_key(&ph.ipa) { seen.insert(ph.ipa.clone(), ph); } }
        seen.into_values().collect()
    };
    Inv {
        consonants: step(&inv.consonants).into_iter().filter(|p| p.kind == PhType::C).collect(),
        vowels: step(&inv.vowels).into_iter().filter(|p| p.kind == PhType::V).collect(),
    }
}

/// The one sound a change moves everywhere and where to, as "from>to".
fn move_of(rule: &Rule) -> Option<String> {
    let a = &rule.a;
    if !truthy(Some(a)) || truthy(a.get("seq")) || !truthy(Some(&rule.b)) || truthy(a.get("stress")) { return None; }
    let is = a.get("is")?.as_str()?;
    if env_len(rule, "before") || env_len(rule, "after") { return None; }
    let b = &rule.b;
    let to: Option<String> = if let Some(set) = b.get("set") {
        match set {
            Value::Array(xs) => Some(xs.iter().map(|x| if x.is_null() { String::new() } else { x.js_str() }).collect()),
            Value::Null => None,
            v => if truthy(Some(v)) { Some(v.js_str()) } else { None },
        }
    } else if let Some(d) = b.get("delta").filter(|d| truthy(Some(d))) {
        let w = parse_word(is).ok()?;
        let p = w.first()?;
        Some(apply_delta(p, Some(d)).ipa)
    } else { None };
    match to { Some(t) if !t.is_empty() && t != is => Some(format!("{}>{}", is, t)), _ => None }
}

/// A rule spec from a template's build, as makeRule reads it.
fn spec_rule(id: &str, category: &str, template: &str, spec: &Value, with_conditions: bool) -> Rule {
    let mut o = serde_json::Map::new();
    let g = |k: &str| spec.get(k).cloned();
    o.insert("id".into(), json!(id));
    o.insert("category".into(), json!(category));
    o.insert("template".into(), json!(template));
    if let Some(v) = g("label") { o.insert("label".into(), v); }
    if let Some(v) = g("a") { o.insert("a".into(), v); }
    if let Some(v) = g("b") { o.insert("b".into(), v); }
    if let Some(v) = g("env") { o.insert("env".into(), v); }
    o.insert("probability".into(), g("probability").filter(|v| !v.is_null()).unwrap_or(json!(1)));
    if with_conditions { o.insert("conditions".into(), g("conditions").unwrap_or(Value::Null)); }
    o.insert("analogue".into(), g("analogue").unwrap_or(Value::Null));
    o.insert("note".into(), g("note").unwrap_or(Value::Null));
    make_rule(&Value::Object(o))
}

fn rule_id(prefix: &str, n: usize) -> String { format!("{}-{:0>2}", prefix, n) }

/// Build the candidate sequence for an edge. Depends ONLY on the seed and the edge identity. Err is what the JS
/// throws (a rule that cannot be applied).
pub fn candidate_sequence(parent: &GenState, rng: &mut Rng, opts: &SeqOpts) -> Result<Vec<Rule>, String> {
    let mut inv = Inv { consonants: parent.inventory.consonants.clone(), vowels: parent.inventory.vowels.clone() };
    let pt = parent.phonotactics;
    let morphology = parent.morphology();
    let mut out: Vec<Rule> = Vec::new();
    let mut used_counts: HashMap<&'static str, usize> = HashMap::new();
    let mut guard = 0usize;

    let mut probe: Vec<Entry> = probe_set(parent.entries, opts.edge_from).into_iter().map(|e| {
        let mut e = e.clone();
        e.form = mark_stress(&e.form, parent.pt, false);
        e
    }).collect();

    let mut moves: IndexSet<String> = parent.prev_rules.iter().filter_map(move_of).collect();
    let undoes = |moves: &IndexSet<String>, mv: &Option<String>| -> bool {
        match mv {
            None => false,
            Some(mv) => moves.contains(mv) || moves.contains(&mv.split('>').rev().collect::<Vec<_>>().join(">")),
        }
    };

    let open = opts.open_syllables;
    let heavy = !open && opts.closed_syllables;
    let forms = |p: &[Entry]| -> Vec<Word> { p.iter().map(|e| e.form.clone()).collect() };
    let mut closed_now = if open { closed_share(probe.iter().map(|e| &e.form[..])) } else { 0.0 };
    let phonemic = phonemic_consonants_of(parent.entries.iter().filter(|e| !truthy(e.get("wider"))).map(|e| (e.retired(), e.form.as_slice()))).0.len() as f64;
    let offset = phonemic - surf(probe.iter().map(|e| &e.form[..]));
    let mut c_now = surf(probe.iter().map(|e| &e.form[..])) + offset;
    let mut top_now = top_share(probe.iter().map(|e| &e.form[..]));
    let mut memo: HashMap<String, u32> = HashMap::new();
    let mut uni_now = universals_in(probe.iter().map(|e| &e.form[..]), &mut memo);
    let prefix = opts.id_prefix.clone().filter(|p| !p.is_empty()).unwrap_or_else(|| "r".into());
    let drift_of = |id: &str| -> f64 { opts.drift.as_ref().and_then(|d| d.get(id)).filter(|v| !v.is_null()).map_or(1.0, |v| v.as_f64().unwrap_or(f64::NAN)) };

    while out.len() < CANDIDATE_DEPTH && { guard += 1; guard - 1 } < CANDIDATE_DEPTH * 8 {
        let mut lap = crate::project::evolve::Lap::new();
        let cap = 2 + out.len() / 16;
        let inventory = inv.inventory();
        let ctx = CatCtx { probe: Some(&probe), morphology, ..Default::default() };
        let last_t = out.last().and_then(|r| r.rest.get("templateId")).and_then(|v| v.as_str()).map(|s| s.to_string());
        let pool: Vec<_> = applicable(&inventory, pt, &ctx).into_iter().filter(|t| {
            let n = used_counts.get(t.id).copied().unwrap_or(0);
            n < cap && last_t.as_deref() != Some(t.id) && !(open && closes_through_partner(t.id))
        }).collect();
        if pool.is_empty() { break; }

        let lean = size_lean(c_now, opts.consonant_target);
        let base: Vec<f64> = pool.iter().map(|t| {
            let mut w = t.weight * drift_of(t.id) * (if open && OPEN_REPAIRS.contains(&t.id) { 3.0 * (1.0 + 4.0 * closed_now) } else { 1.0 })
                * (if heavy { if CLOSING.contains(&t.id) { 3.0 } else if OPEN_REPAIRS.contains(&t.id) { 0.25 } else { 1.0 } } else { 1.0 });
            if !probe.is_empty() && REMAKES.iter().any(|(k, ids)| (uni_now & (1 << UNIVERSAL.iter().position(|u| u.0 == *k).unwrap())) == 0 && ids.contains(&t.id)) { w *= REMAKE_PULL; }
            if let Some(dw) = t.dynamic_weight {
                let c = CatCtx { probe: Some(&probe), morphology, open, consonant_target: opts.consonant_target, consonant_count: Some(c_now) };
                w *= dw(&inventory, pt, &c);
            }
            w
        }).collect();
        let (mut before, mut after) = (0.0, 0.0);
        for (i, t) in pool.iter().enumerate() {
            if let Some(e) = consonant_effect(t.id).filter(|e| *e != 0.0 && !e.is_nan()) { before += base[i]; after += base[i] * jsmath::exp(lean * e); }
        }
        let norm = if after > 0.0 { (before / after) * (1.0 + SIZE_SHARE * jsmath::abs(lean) / SIZE_LEAN) } else { 1.0 };
        let ti = rng.pick_weighted_index(pool.len(), |i| {
            match consonant_effect(pool[i].id).filter(|e| *e != 0.0 && !e.is_nan()) { Some(e) => base[i] * jsmath::exp(lean * e) * norm, None => base[i] }
        }).expect("a template");
        let template = pool[ti];
        lap.at("cand: pool");
        let bctx = CatCtx { probe: Some(&probe), morphology, open, ..Default::default() };
        let spec = (template.build)(&inventory, rng, pt, &bctx).unwrap_or(None);
        let Some(spec) = spec else { *used_counts.entry(template.id).or_insert(0) += 1; continue };

        let mut rule = spec_rule(&rule_id(&prefix, out.len() + 1), template.category, template.id, &spec, true);
        rule.rest.insert("templateId".into(), json!(template.id));
        *used_counts.entry(template.id).or_insert(0) += 1;
        let mv = move_of(&rule);
        if undoes(&moves, &mv) { continue; }

        lap.at("cand: build");
        // every probe word through the rule once (the JS asks hasEffect, then applies again: the same answers and
        // the same first error); None: not applied
        let results: Vec<Option<Vec<Ph>>> = probe_results(&rule, &probe)?;
        if !probe.is_empty() && !has_effect_of(&probe, &results) { lap.at("cand: effect"); continue; }
        lap.at("cand: results");

        let loss = if !probe.is_empty() { contrast_loss(&probe, &results) } else { 0.0 };
        let tolerance = if consonant_effect(template.id) == Some(-1.0) { 1.0 + 2.0 * jsmath::max(0.0, -lean) } else { 1.0 };
        if loss > 0.0 && rng.float(0.0, 1.0) > jsmath::exp(-loss / (FUNCTIONAL_LOAD_SCALE * tolerance)) { continue; }

        let next_forms: Vec<&[Ph]> = probe.iter().zip(&results).map(|(e, r)| r.as_deref().unwrap_or(&e.form[..])).collect();
        let mut top_next: Option<f64> = None;
        if !probe.is_empty() {
            let tn = top_share(next_forms.iter().copied());
            top_next = Some(tn);
            if tn > TOP_SHARE && tn > top_now
                && rng.float(0.0, 1.0) > jsmath::exp(-(tn - jsmath::max(top_now, TOP_SHARE)) * TOP_GATE) { continue; }
        }
        let mut closed_next = closed_now;
        if open && !probe.is_empty() {
            closed_next = closed_share(next_forms.iter().copied());
            if closed_next > closed_now && rng.float(0.0, 1.0) > jsmath::exp(-(closed_next - closed_now) * OPEN_GATE) { continue; }
        }
        let mut next = project_inventory(&inv, &rule);
        let c_next = surf(next_forms.iter().copied()) + offset;
        let pull = opts.typology_pull.unwrap_or(TYPOLOGY_PULL);
        if pull > 0.0 && !probe.is_empty() {
            let before_forms: Vec<&[Ph]> = probe.iter().map(|e| &e.form[..]).collect();
            next = with_probe_delta(&next, &before_forms, &next_forms, &rule);
            let ratio = typicality(&system_counts(&next.consonants, &next.vowels), c_next, opts.consonant_target, opts.vowel_target)
                / jsmath::max(1e-9, typicality(&system_counts(&inv.consonants, &inv.vowels), c_now, opts.consonant_target, opts.vowel_target));
            if ratio < 1.0 && rng.float(0.0, 1.0) > jsmath::pow(ratio, pull) { continue; }
        }
        let mut uni_next = uni_now;
        if !probe.is_empty() {
            uni_next = universals_in(next_forms.iter().copied(), &mut memo);
            if (uni_now & !uni_next) != 0 && rng.float(0.0, 1.0) > UNIVERSAL_KEEP { continue; }
        }

        lap.at("cand: gates");
        let top_after = match top_next { Some(t) => t, None => top_share(next_forms.iter().copied()) };
        drop(next_forms);
        let rule_id_now = rule.id.clone();
        out.push(rule);
        top_now = top_after;
        uni_now = uni_next;
        if let Some(m) = mv { moves.insert(m); }
        inv = next;
        for (e, r) in probe.iter_mut().zip(results) { if let Some(s) = r { e.form = s; } }
        c_now = c_next;
        closed_now = closed_next;

        // Paired changes must follow immediately.
        for partner_id in paired(template.id).unwrap_or(&[]) {
            let Some(partner) = by_id(partner_id) else { continue };
            if out.len() >= CANDIDATE_DEPTH { continue; }
            let inventory = inv.inventory();
            let pctx = CatCtx { probe: Some(&probe), morphology, ..Default::default() };
            let chance = match pair_chance(partner_id) { None => None, Some(PairChance::Num(x)) => Some(x), Some(PairChance::Fn(f)) => Some(f(&inventory, pt, &pctx)) };
            if let Some(ch) = chance { if !rng.bool(ch) { continue; } }
            let p_spec = (partner.build)(&inventory, rng, pt, &pctx).unwrap_or(None);
            let Some(p_spec) = p_spec else { continue };
            let mut p_rule = spec_rule(&rule_id(&prefix, out.len() + 1), partner.category, partner.id, &p_spec, false);
            p_rule.rest.insert("templateId".into(), json!(partner.id));
            p_rule.rest.insert("pairedWith".into(), json!(rule_id_now));
            let p_results = probe_results(&p_rule, &probe)?;
            if !probe.is_empty() && !has_effect_of(&probe, &p_results) { continue; }
            if let Some(m) = move_of(&p_rule) { moves.insert(m); }
            inv = project_inventory(&inv, &p_rule);
            for (e, r) in probe.iter_mut().zip(p_results) { if let Some(s) = r { e.form = s; } }
            out.push(p_rule);
            c_now = surf(probe.iter().map(|e| &e.form[..])) + offset;
            top_now = top_share(probe.iter().map(|e| &e.form[..]));
            uni_now = universals_in(probe.iter().map(|e| &e.form[..]), &mut memo);
            if open { closed_now = closed_share(probe.iter().map(|e| &e.form[..])); }
        }
    }
    let _ = forms;
    Ok(out)
}

/// The edge generateChangeSet is given (project.js lifeCsOf).
#[derive(Clone, Debug, Default)]
pub struct Edge {
    pub child_id: String,
    /// absent, null, or the parent
    pub parent_id: Option<Option<String>>,
    pub from: f64,
    pub to: Option<f64>,
    pub rate: Option<f64>,
    pub drift: Option<IndexMap<String, Value>>,
    pub rule_key: Option<String>,
    pub keep_isolating: bool,
    /// `{tone, classifiers, wear, sounds, lacks}` or null
    pub contact: Option<Value>,
    pub consonant_target: Option<f64>,
    pub vowel_target: Option<f64>,
    pub open_syllables: bool,
    pub closed_syllables: bool,
}

impl Edge {
    /// From the JS object (an absent or null key is None; booleans by truthiness).
    pub fn from_value(v: &Value) -> Edge {
        let nn = |k: &str| v.get(k).filter(|x| !x.is_null());
        let num = |k: &str| nn(k).map(|x| x.as_f64().unwrap_or(f64::NAN));
        Edge {
            child_id: nn("childId").map(|x| x.js_str()).unwrap_or_else(|| "undefined".into()),
            parent_id: v.get("parentId").map(|x| if x.is_null() { None } else { Some(x.js_str()) }),
            from: num("from").unwrap_or(f64::NAN),
            to: num("to"),
            rate: num("rate"),
            drift: nn("drift").and_then(|d| d.as_object()).map(|o| o.iter().map(|(k, x)| (k.clone(), x.clone())).collect()),
            rule_key: nn("ruleKey").map(|x| x.js_str()),
            keep_isolating: truthy(v.get("keepIsolating")),
            contact: nn("contact").cloned(),
            consonant_target: num("consonantTarget"),
            vowel_target: num("vowelTarget"),
            open_syllables: truthy(v.get("openSyllables")),
            closed_syllables: truthy(v.get("closedSyllables")),
        }
    }
}

/// The ChangeSet generateChangeSet writes, in its key order.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GenChangeSet {
    pub child_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<Option<String>>,
    pub seed: String,
    pub from: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<f64>,
    pub rate: f64,
    pub replacements: Vec<Value>,
    pub shifts: Vec<Value>,
    pub levellings: Vec<Value>,
    pub grammaticalisations: Vec<Value>,
    pub classifiers: Vec<Value>,
    pub pronouns: Vec<Value>,
    pub suppletions: Vec<Value>,
    pub articles: Vec<Value>,
    pub moods: Vec<Value>,
    pub evidentials: Vec<Value>,
    pub interval: f64,
    pub generated: bool,
    pub rules: Vec<Rule>,
    pub candidate_depth: f64,
}

fn ev_num(v: &Value, k: &str) -> f64 { v.get(k).and_then(|x| x.as_f64()).unwrap_or(f64::NAN) }
fn sort_by_year(list: &mut [Value]) { list.sort_by(|x, y| ord(ev_num(x, "year") - ev_num(y, "year"))); }
/// `list.flatMap((r) => [r.from, r.to]).filter(Boolean)` as a set.
fn ends_of(list: &[Value], a: &str, b: &str) -> IndexSet<String> {
    let mut s = IndexSet::new();
    for r in list { for k in [a, b] { if let Some(v) = r.get(k).filter(|v| truthy(Some(v))) { s.insert(v.js_str()); } } }
    s
}
fn entered_by(e: &Entry, end: f64) -> bool { entered_at(e).map_or(true, |x| x <= end) }

/// Generate the ChangeSet for an edge. `rng` is a stream derived from (familySeed, childId, 'lifetime'); the
/// planners on streams of their own derive them from its label.
pub fn generate_change_set(edge: &Edge, parent: &GenState, rng: &mut Rng) -> Result<GenChangeSet, String> {
    let end = edge.to.unwrap_or(edge.from);
    let duration = jsmath::max(0.0, end - edge.from);
    let all = parent.entries;
    let inherited: Vec<Entry>;
    let planning: &[Entry] = {
        let keep: Vec<bool> = all.iter().map(|e| !truthy(e.get("wider")) && entered_by(e, end)).collect();
        if keep.iter().all(|k| *k) { all } else {
            inherited = all.iter().zip(&keep).filter(|(_, k)| **k).map(|(e, _)| e.clone()).collect();
            &inherited
        }
    };
    let rate = edge.rate.unwrap_or(1.0);
    let interval = interval_for(rng, rate);
    let key = edge.rule_key.clone().unwrap_or_else(|| edge.child_id.clone());

    let mut lap = crate::project::evolve::Lap::new();
    let candidates = candidate_sequence(parent, rng, &SeqOpts {
        id_prefix: Some(key.clone()), edge_from: Some(edge.from), drift: edge.drift.clone(), consonant_target: edge.consonant_target,
        vowel_target: edge.vowel_target, open_syllables: edge.open_syllables, closed_syllables: edge.closed_syllables, typology_pull: None,
    })?;
    lap.at("gen: candidates");
    let clen = candidates.len() as f64;
    let wanted = jsmath::max(1.0, jsmath::min(clen, jsmath::round(duration / interval)));
    // slice(0, n) with n possibly NaN (0) or fractional (truncated)
    let to_index = |n: f64| -> usize { if n.is_nan() { 0 } else { (n.trunc().max(0.0) as usize).min(candidates.len()) } };
    let mut n = wanted;
    while n < clen {
        let c = &candidates[n as usize];
        let Some(pw) = c.rest.get("pairedWith").filter(|v| truthy(Some(v))) else { break };
        if !candidates[..to_index(n)].iter().any(|r| Some(r.id.as_str()) == pw.as_str()) { break; }
        n += 1.0;
    }
    let mut rules: Vec<Rule> = candidates[..to_index(n)].to_vec();
    let span = if duration != 0.0 && !duration.is_nan() { duration } else { 1.0 };
    let rl = rules.len() as f64;
    for (i, r) in rules.iter_mut().enumerate() {
        let t = (i as f64 + 0.5) / rl;
        r.year = jsmath::round(edge.from + t * span);
        r.rest.insert("stageId".into(), json!(edge.child_id));
    }

    let label = rng.label.clone();
    let mut replacements: Vec<Value> = replacement::plan_replacements(planning, rng, &replacement::PlanOpts { from: edge.from, to: edge.to, rate, count: None });
    let mut colex_rng = derive(&[&label, "colexify"]);
    let ex = ends_of(&replacements, "from", "to");
    replacements.extend(colexify::plan_colexification(planning, Some(&mut colex_rng), &colexify::PlanOpts {
        from: edge.from, to: edge.to, rate, exclude: ex, wider: false, rng_for: None,
    }));
    let every_word: Vec<Entry> = all.iter().filter(|e| entered_by(e, end)).cloned().collect();
    let wider_for = |key: &str| derive(&[&label, "colexify-wider", key]);
    let ex = ends_of(&replacements, "from", "to");
    replacements.extend(colexify::plan_colexification(&every_word, None, &colexify::PlanOpts {
        from: edge.from, to: edge.to, rate, exclude: ex, wider: true, rng_for: Some(&wider_for),
    }));
    let planned = ends_of(&replacements, "from", "to");
    let colour_for = |key: &str| derive(&[&label, "colour-stage", key]);
    replacements.extend(colour::plan_colour_growth(&every_word, &colour_for, &colour::GrowthOpts { from: edge.from, to: edge.to, rate, exclude: planned.clone() }));
    let wear = edge.contact.as_ref().and_then(|c| c.get("wear")).filter(|v| !v.is_null()).map_or(0.0, |v| v.as_f64().unwrap_or(f64::NAN));
    let mut base_rng = derive(&[&label, "number-base"]);
    replacements.extend(numbase::plan_base_shift(&every_word, &mut base_rng, &numbase::ShiftOpts { from: edge.from, to: edge.to, rate, wear, exclude: planned }));
    let mut replacements = colour::keep_colours_on_stage(&replacements, &every_word);
    sort_by_year(&mut replacements);
    lap.at("gen: replacements");

    let sopts = semantics::ShiftOpts { from: edge.from, to: edge.to, rate, count: None };
    let mut shifts: Vec<Value> = semantics::plan_shifts(planning, rng, sopts).iter().map(|x| serde_json::to_value(x).expect("shift")).collect();
    let taken = ends_of(&shifts, "id", "displaced");
    let wider = semantics::plan_wider_shifts(&every_word, |key: &str| derive(&[&label, "wider-shift", key]), WIDER_SHIFTS, sopts);
    for x in wider {
        if taken.contains(&x.id) || x.displaced.as_ref().is_some_and(|d| taken.contains(d)) { continue; }
        shifts.push(serde_json::to_value(&x).expect("shift"));
    }
    sort_by_year(&mut shifts);
    lap.at("gen: shifts");

    let gp = parent.g(planning);
    let levellings = analogy::plan_levellings(&gp, &rules, rng, edge.from, edge.to, rate)?;
    let mut grammaticalisations = grammaticalisation::plan_grammaticalisation(&gp, rng, edge.from, edge.to, rate);
    grammaticalisations.extend(grammaticalisation::plan_category_loss(&parent.g(all), &rules, rng, edge.from, edge.to, rate, wear)?);

    let pressure = edge.contact.as_ref().and_then(|c| c.get("classifiers")).filter(|v| !v.is_null()).map_or(0.0, |v| v.as_f64().unwrap_or(f64::NAN));
    let classifiers = classifiers::plan_classifiers(parent.categories, planning, rng, edge.from, edge.to, rate, &key, pressure);
    let pronouns = pronouns::plan_pronouns(&gp, rng, edge.from, edge.to, rate);
    let suppletions = irregular::plan_suppletion(planning, parent.paradigm, rng, &irregular::PlanOpts { from: edge.from, to: edge.to, rate });
    let articles = articles::plan_articles(parent.categories, planning, rng, edge.from, edge.to, rate);
    let moods = moods::plan_moods(&gp, &mut derive(&[&label, "moods"]), edge.from, edge.to, rate, &replacements);
    let evidentials = evidentials::plan_evidentials(&gp, &mut derive(&[&label, "evidentials"]), edge.from, edge.to, rate, &grammaticalisations);

    lap.at("gen: grammar plans");
    let candidate_depth = clen;
    Ok(GenChangeSet {
        child_id: edge.child_id.clone(),
        parent_id: edge.parent_id.clone(),
        seed: key,
        from: edge.from,
        to: edge.to,
        rate,
        replacements,
        shifts,
        levellings,
        grammaticalisations: if edge.keep_isolating { grammaticalisations.into_iter().filter(|g| !truthy(g.get("first"))).collect() } else { grammaticalisations },
        classifiers,
        pronouns: if edge.keep_isolating { pronouns.into_iter().filter(|p| p.get("step").and_then(|s| s.as_str()) != Some("subject-affix")).collect() } else { pronouns },
        suppletions,
        articles,
        moods,
        evidentials,
        interval: jsmath::round(interval),
        generated: true,
        rules,
        candidate_depth,
    })
}

/// `retime(changeSet, from, to)` on a changeset as the JS object it is: the rules and events re-dated, nothing
/// rerolled. `to` None is undefined (the key is dropped).
pub fn retime(cs: &Value, from: f64, to: Option<f64>) -> Value {
    let span = jsmath::max(1.0, to.unwrap_or(from) - from);
    let num = |v: Option<&Value>| v.and_then(|x| x.as_f64()).unwrap_or(f64::NAN);
    let year_of = |ev: &Value, y: f64| -> Value {
        let mut o = match ev { Value::Object(o) => o.clone(), _ => serde_json::Map::new() };
        o.insert("year".into(), json!(y));
        Value::Object(o)
    };
    let list = |k: &str| -> Vec<Value> { cs.get(k).and_then(|v| v.as_array()).cloned().unwrap_or_default() };
    let rules = list("rules");
    let rl = rules.len() as f64;
    let rules: Vec<Value> = rules.iter().enumerate().map(|(i, r)| year_of(r, jsmath::round(from + ((i as f64 + 0.5) / rl) * span))).collect();
    let cs_from = num(cs.get("from"));
    // a NaN the changeset held (a language still spoken) is null in JSON: `to ?? from` keeps it NaN
    let cs_to = cs.get("to").map_or(cs_from, |v| v.as_f64().unwrap_or(f64::NAN));
    let rescale = |k: &str| -> Value {
        Value::Array(list(k).iter().map(|ev| {
            let y = num(ev.get("year"));
            year_of(ev, jsmath::round(from + ((y - cs_from) / jsmath::max(1.0, cs_to - cs_from)) * span))
        }).collect())
    };
    let respread = |k: &str| -> Value {
        let l = list(k);
        let n = l.len() as f64;
        Value::Array(l.iter().enumerate().map(|(i, r)| year_of(r, jsmath::round(from + ((i as f64 + 0.5) / jsmath::max(1.0, n)) * span))).collect())
    };
    let mut o = cs.as_object().cloned().unwrap_or_default();
    o.insert("from".into(), json!(from));
    match to { Some(t) => { o.insert("to".into(), json!(t)); } None => { o.shift_remove("to"); } }
    o.insert("rules".into(), Value::Array(rules));
    for k in ["replacements", "shifts", "levellings", "grammaticalisations"] { let v = respread(k); o.insert(k.into(), v); }
    for k in ["classifiers", "pronouns", "suppletions", "articles", "moods", "evidentials"] { let v = rescale(k); o.insert(k.into(), v); }
    Value::Object(o)
}

/// `rateWarning(changeSet)`: a note when the changeset no longer suits its edge's duration.
pub fn rate_warning(cs: &Value) -> Option<String> {
    let from = cs.get("from").and_then(|v| v.as_f64()).unwrap_or(f64::NAN);
    let to = cs.get("to").map_or(from, |v| v.as_f64().unwrap_or(f64::NAN));
    let duration = jsmath::max(0.0, to - from);
    let interval = cs.get("interval").and_then(|v| v.as_f64()).filter(|x| *x != 0.0 && !x.is_nan()).unwrap_or(100.0);
    let expected = duration / interval;
    let actual = cs.get("rules").and_then(|v| v.as_array()).map_or(0.0, |a| a.len() as f64);
    if duration == 0.0 || duration.is_nan() || actual == 0.0 { return None; }
    let ratio = actual / jsmath::max(1.0, expected);
    if ratio < 0.5 {
        return Some(format!("{} changes over {} years is slow for this branch (about {} expected) — regenerate to add more.", num_to_string(actual), num_to_string(duration), num_to_string(jsmath::round(expected))));
    }
    if ratio > 2.0 {
        return Some(format!("{} changes over {} years is fast for this branch (about {} expected).", num_to_string(actual), num_to_string(duration), num_to_string(jsmath::round(expected))));
    }
    None
}
