//! js/engine/project.js: `createProject` and the fold that derives every language of a family (buildProto and
//! evolve are in evolve.rs, the state model in state.rs, the world scripts/world.js builds in world.rs).
//!
//! The JS's closures over one project become methods of `Project`; its Maps are RefCell caches holding `Rc`s, and
//! no borrow of one is held across a call that may come back into the project (a donor asks for a language of the
//! same family, and that one for its own donors).
pub mod cache;
pub mod cli;
pub mod evolve;
pub mod state;
pub mod world;

use crate::contact::{adapt, areal_features, make_loans, time, CState, Shape};
use crate::features::word_to_ipa;
use crate::js::{self, num_to_string, JsStr};
use crate::jsmath;
use crate::lexicon::{environment as env_words, faith, learned, modern, species};
use crate::lexicon::modern::{CoinOpts, Modern, LASTNU_FROM};
use crate::lexicon::modern::MODERN;
use crate::morphology::evidentials::evidential_state;
use crate::phonology::phonotactics::{stress_rule, syllabify};
use crate::phonology::profile::{mine_profile, ProfileOpts};
use crate::phonology::romanise::{build_romanisation, freeze_spellings};
use crate::rng::derive_js;
use crate::soundchange::catalogue::CATALOGUE;
use crate::soundchange::generate::{generate_change_set, rate_warning, retime, Edge, GenState};
use crate::soundchange::rule::{apply_rule, RuleCtx};
use crate::js::KeyOrder;
use crate::types::{truthy, Entry, Inventory, Ph, Rest};
use crate::lexicon::{holy_grammar, relics};
use evolve::{apply_locks, apply_overrides, build_proto, evolve, nn, numv, rules_of, sget, tn, truncate_change_set, Convention, EvOpts, Phon};
use crate::fx::{IndexMap, IndexSet};
use serde_json::{json, Map, Value};
use state::{num, PState, F};
use std::cell::RefCell;
use crate::fx::{HashMap, HashSet};
use std::rc::Rc;

macro_rules! rng { ($($p:expr),+ $(,)?) => { derive_js(&[$(&$p as &dyn JsStr),+]) }; }

const OPEN_RATE: f64 = 0.1;
const CLOSED_RATE: f64 = 0.1;
const REFORM_RATE: f64 = 1.5;
const MODERN_ERA: f64 = 1450.0;
const AREAL_PULL: f64 = 8.0;
const TRADE_REACH: f64 = 800.0;
const SHIFT_TO: &[(&str, f64)] = &[("moraicTrochee", 0.29), ("iambic", 0.15), ("penultimate", 0.22), ("initial", 0.18), ("final", 0.10), ("antepenultimate", 0.03)];
const SIMPLIFY: &[(&str, f64)] = &[("substrate", 1.0), ("loan", 0.6), ("superstrate", 0.4), ("areal", 0.2)];
const SOUND_TEMPLATES: &[(&str, &[&str])] = &[
    ("retroflex", &["retroflexion"]), ("uvular", &["uvularisation", "uvular-spirantisation"]), ("pharyngeal", &["pharyngealisation"]),
    ("ejective", &["glottalisation"]), ("implosive", &["implosivisation"]), ("labialVelar", &["labial-velarisation"]),
    ("lateralFricative", &["lateral-fricativisation"]), ("aspirated", &["aspiration-split"]), ("palatalised", &["secondary-palatalisation", "palatalisation"]),
    ("nasalVowels", &["vowel-nasalisation"]), ("frontRounded", &["umlaut"]),
];
const SOUND_LOSS: &[(&str, &[&str])] = &[("nasalVowels", &["denasalisation"]), ("frontRounded", &["unrounding"])];

thread_local! {
    /// Every edge generateChangeSet was asked for, in order, while RECORD_EDGES is set (the parity export's edges).
    pub static EDGE_LOG: RefCell<Vec<Value>> = const { RefCell::new(Vec::new()) };
    pub static RECORD_EDGES: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// How a family asks the world for a language of another family as it stood in a year.
pub type Resolver = Rc<dyn Fn(&str, f64) -> Result<Option<Rc<PState>>, String>>;

/// createProject's inputs (the data files' parsed JSON; None where the JS passes null).
#[derive(Clone, Default)]
pub struct Inputs {
    pub lastnu: Option<Rc<Value>>,
    pub contact: Option<Rc<Value>>,
    pub contact_typology: Option<Rc<Value>>,
    pub domestication: Option<Rc<Value>>,
    pub environment: Option<Rc<Value>>,
    pub faiths: Option<Rc<Value>>,
    /// data/history/dialects.json (lexicon/relics.js)
    pub dialects: Option<Rc<Value>>,
    /// the world's trade words, shared by its projects ([`TradeWords`])
    pub trade_words: Rc<TradeWords>,
}

/// A trade language's words for modern things as it stood in the year each arrived, once worked out: every borrower
/// in the world asks for the same few hundred, and the whole language behind each need not be kept for them.
/// `language@year` -> meaning -> its word (None: it had none).
#[derive(Default)]
pub struct TradeWords { kept: RefCell<HashMap<String, Rc<Lent>>>, fresh: RefCell<Vec<String>> }
/// Meaning -> the word's sounds and how it is said.
type Lent = HashMap<&'static str, Option<(crate::types::Word, String)>>;

impl TradeWords {
    fn get(&self, key: &str) -> Option<Rc<Lent>> { self.kept.borrow().get(key).cloned() }
    /// Read the words for everything that arrived in `year` off the lender as it then stood.
    fn put(&self, key: String, year: f64, donor: &PState) -> Rc<Lent> {
        let entries = donor.entries();
        let words: Rc<Lent> = Rc::new(MODERN.iter().filter(|m| m.year == year)
            .map(|m| (m.gloss, entries.iter().find(|e| e.gloss == m.gloss && !e.retired() && !truthy(e.get("paradigm"))).map(|e| (e.form.clone(), e.ipa.clone())))).collect());
        self.fresh.borrow_mut().push(key.clone());
        self.kept.borrow_mut().insert(key, Rc::clone(&words));
        words
    }
    /// Those worked out since last asked, for another world of the same chart ([`TradeWords::give`]):
    /// `{ language@year: { meaning: [sounds, ipa] or null } }`.
    pub fn take_fresh(&self) -> Value {
        let kept = self.kept.borrow();
        Value::Object(self.fresh.borrow_mut().drain(..).map(|k| {
            let words = kept[&k].iter().map(|(g, w)| (g.to_string(), match w { Some((f, ipa)) => json!([cache::compact(&serde_json::to_value(f).expect("form")), ipa]), None => Value::Null })).collect();
            (k, Value::Object(words))
        }).collect())
    }
    /// What another world of the same chart worked out.
    pub fn give(&self, all: &Value) -> Result<(), String> {
        for (k, words) in all.as_object().ok_or("trade words: an object")? {
            if self.kept.borrow().contains_key(k) { continue; }
            let mut lent = Lent::default();
            for (g, w) in words.as_object().ok_or("trade words: words")? {
                let m = MODERN.iter().find(|m| m.gloss == g).ok_or_else(|| format!("trade words: {:?}", g))?;
                lent.insert(m.gloss, if w.is_null() { None } else {
                    Some((serde_json::from_value(cache::revive(&w[0])).map_err(|e| e.to_string())?, w[1].js_str()))
                });
            }
            self.kept.borrow_mut().insert(k.clone(), Rc::new(lent));
        }
        Ok(())
    }
}

/// How many part-way states a project keeps ([`Project::lineage_at`]).
const AT_KEPT: usize = 24;
/// A kept state, now the last asked for.
fn lately(kept: &RefCell<IndexMap<String, Rc<PState>>>, key: &str) -> Option<Rc<PState>> {
    let mut kept = kept.borrow_mut();
    let i = kept.get_index_of(key)?;
    let last = kept.len() - 1;
    kept.move_index(i, last);
    Some(kept[last].clone())
}
fn keep_lately(kept: &RefCell<IndexMap<String, Rc<PState>>>, key: String, st: &Rc<PState>) {
    let mut kept = kept.borrow_mut();
    kept.insert(key, st.clone());
    while kept.len() > AT_KEPT { kept.shift_remove_index(0); }
}

/// A family's sound changes made by other worlds of the same chart: key -> `{ sig, cs }`, a donor's and a full one's.
pub type SharedEdges = Rc<RefCell<HashMap<String, Vec<Value>>>>;

/// One contact event's raw result (contactEvent).
pub struct Event { pub year: f64, pub loans: Vec<Entry>, pub areal: Vec<Value>, pub areal_syntax: Option<Value> }

/// A lifetime's contact up to a year (lifeLoansOf).
#[derive(Default)]
pub struct Loans { pub loans: Vec<Entry>, pub areal: Vec<Value>, pub areal_syntax: Vec<Value> }

/// A trade language (TRADE_LANGS).
#[derive(Clone, Copy)]
struct Trade { line: usize, from: f64, until: f64, late: Option<f64>, far: Option<f64> }
impl Trade {
    fn rate(&self, y: f64) -> f64 {
        match self.line { 0 => 1.0, 1 => 0.5, 2 => if y >= 1715.0 { 1.0 } else { 0.4 }, 3 => 0.8, _ => 1.0 }
    }
    fn test(&self, id: &str) -> bool { trade_line(self.line, id) }
}
fn trade_line(line: usize, id: &str) -> bool {
    match line {
        0 => id == "emaran",
        1 => id.ends_with("-emaran"),
        2 => id == "standard-dahen" || id == "atirhan-dahen",
        3 => matches!(id, "lycroan" | "middle-lycroan" | "ukhdari" | "estijan" | "arten" | "alqiran" | "ealdorii"),
        _ => false,
    }
}
const TRADE_LANGS: [Trade; 4] = [
    Trade { line: 0, from: 1350.0, until: 1766.0, late: None, far: None },
    Trade { line: 1, from: 1350.0, until: 1766.0, late: None, far: None },
    Trade { line: 2, from: 1680.0, until: 1766.0, late: Some(0.6), far: Some(2.0) },
    Trade { line: 3, from: 1350.0, until: 1766.0, late: None, far: None },
];
/// the line 99: a word's birthplace, lending from the thing's year
fn birth_trade(year: f64) -> Trade { Trade { line: 99, from: year, until: 1766.0, late: None, far: None } }

fn s(v: Option<&Value>) -> Option<String> { nn(v).map(|x| x.js_str()) }
fn yr(x: f64) -> String { num_to_string(x) }

/// The spelling options of one stretch (spellingOpts).
#[derive(Default)]
struct Spelling { frozen: bool, from: Option<Rc<Convention>>, reform: Option<f64> }

pub struct Project {
    pub tree: Vec<Value>,
    by_id: HashMap<String, usize>,
    children: HashMap<String, Vec<usize>>,
    pub cfg: Map<String, Value>,
    sidecar: Value,
    proto_names: Vec<String>,
    borrowings: Vec<Value>,
    lending_list: std::cell::OnceCell<Vec<Value>>,
    isolating_line: HashSet<String>,
    erosion_from_names: f64,
    standardised_at: Option<f64>,
    lost_shifts: HashMap<String, Vec<Value>>,
    births: Vec<String>,
    inputs: Inputs,
    resolve: Option<Resolver>,

    /// languages at the end of their lives, the last [`AT_KEPT`] asked for
    cache: RefCell<IndexMap<String, Rc<PState>>>,
    change_sets: RefCell<HashMap<String, Rc<Value>>>,
    founding_cache: RefCell<HashMap<String, Rc<PState>>>,
    life_cs_cache: RefCell<HashMap<String, Option<Rc<Value>>>>,
    life_loans_cache: RefCell<HashMap<String, Rc<Loans>>>,
    /// languages part-way through their lives, the last [`AT_KEPT`] asked for (each holds a whole lexicon)
    at_cache: RefCell<IndexMap<String, Rc<PState>>>,
    /// this project's own languages' trade words (a full project's differ from the world's: they have foreign contact)
    own_trade: TradeWords,
    rate_cache: RefCell<HashMap<String, f64>>,
    target_cache: RefCell<HashMap<String, Rc<Map<String, Value>>>>,
    drift_cache: RefCell<HashMap<String, Rc<IndexMap<String, f64>>>>,
    reformism_cache: RefCell<HashMap<String, f64>>,
    convention_cache: RefCell<HashMap<String, Rc<Convention>>>,
    event_cache: RefCell<HashMap<String, Rc<Event>>>,
    /// keyed by the state object, which it keeps alive (a Map keyed by an object), so an address is never reused
    shape_cache: RefCell<HashMap<*const PState, (Rc<PState>, Option<Shape>)>>,
    places_cache: RefCell<HashMap<usize, Rc<Vec<(String, Value)>>>>,
    line_cache: RefCell<HashMap<String, Rc<HashSet<String>>>>,
    resolving: RefCell<HashSet<String>>,
    /// The words dead dialects and lost peoples leave, by the language they land in (lexicon/relics.js).
    relics_to: HashMap<String, Vec<relics::RelicEvent>>,
    /// The written grammar each language took from a holy language itself (faithOf), by language.
    holy_cache: RefCell<HashMap<String, Vec<Value>>>,
    /// What a run before this one worked out (cachedEdges, cachedEvents: project/cache.rs), and what this one worked out afresh.
    stored: RefCell<Option<cache::Stored>>,
    generated_now: RefCell<IndexMap<String, Value>>,
    /// those made since last asked ([`Project::take_fresh_edges`]), and other worlds' ([`Project::share_edges`])
    fresh_edges: RefCell<Vec<(String, Value)>>,
    shared_edges: RefCell<Option<SharedEdges>>,
    events_now: RefCell<IndexMap<String, (String, EventOut)>>,
    /// Rust's own store (data/cache/rust/<family>.json): what this run worked out afresh, key -> value stored short
    own_now: RefCell<IndexMap<String, Value>>,
    /// the config's part of every signature (cache::signer_of)
    signer: std::cell::OnceCell<cache::Signer>,
}

/// A worked-out result kept to be stored: a contact event, or a lifetime's tamed species.
#[derive(Clone)]
pub enum EventOut { Contact(Rc<Event>), Species(Vec<Entry>) }

/// `quietKid`: a generated daughter (an old dialect, a colonial daughter), not one of the drafted `made-up` languages.
fn quiet_kid(k: &Value) -> bool { truthy(k.get("generated")) && k.get("generated").and_then(|g| g.as_str()) != Some("made-up") }

impl Project {
    // --- the tree -------------------------------------------------------------------------------------------------
    pub fn node(&self, id: &str) -> Option<&Value> { self.by_id.get(id).map(|&i| &self.tree[i]) }
    fn id<'a>(&self, n: &'a Value) -> &'a str { n.get("id").and_then(|v| v.as_str()).unwrap_or("") }
    fn parent_id(&self, n: &Value) -> Option<String> { tn(n.get("parentId")).map(|v| v.js_str()) }
    fn parent(&self, n: &Value) -> Option<&Value> { self.parent_id(n).and_then(|p| self.node(&p)) }
    fn born(&self, n: &Value) -> f64 { numv(n.get("born")).unwrap_or(f64::NAN) }
    fn key_of(&self, n: &Value) -> String { s(n.get("uid")).unwrap_or_else(|| self.id(n).to_string()) }
    fn roll_of(&self, n: &Value) -> String {
        match tn(n.get("reroll")) { Some(r) => format!("{}~r{}", self.key_of(n), r.js_str()), None => self.key_of(n) }
    }
    fn signer(&self) -> cache::Signer { *self.signer.get_or_init(|| cache::signer_of(&self.cfg)) }
    fn seed(&self) -> String { self.cfg.get("seed").map(|v| v.js_str()).unwrap_or_else(|| "undefined".into()) }
    fn present_year(&self) -> Option<f64> { numv(self.cfg.get("presentYear")) }
    fn kids(&self, id: &str) -> Vec<&Value> { self.children.get(id).map(|v| v.iter().map(|&i| &self.tree[i]).collect()).unwrap_or_default() }
    /// `ownKids`: the daughters that count for a language's own derivation (a generated daughter changes nothing of her
    /// mother's; the drafted `made-up` languages count as drawn ones).
    fn own_kids(&self, l: &Value) -> Vec<&Value> {
        let all = self.kids(self.id(l));
        if truthy(l.get("generated")) { all } else { all.into_iter().filter(|k| !quiet_kid(k)).collect() }
    }

    /// `createProject({...})`.
    #[allow(clippy::too_many_arguments)]
    pub fn new(tree: Vec<Value>, names: Vec<String>, config: &Map<String, Value>, sidecar: Value, chart_borrowings: &[Value], evidence_names: Vec<String>,
        resolve: Option<Resolver>, inputs: Inputs) -> Project {
        let root_node = tree.iter().find(|l| { let p = tn(l.get("parentId")); p.is_none() || !tree.iter().any(|x| x.get("id") == p) }).cloned();
        let root_id: Option<Value> = config.get("rootId").filter(|v| !v.is_null()).cloned().or_else(|| root_node.as_ref().and_then(|r| r.get("id").cloned()));
        let mut cfg = evolve::spread(&evolve::default_config(), config);
        cfg.insert("species".into(), species::species_of_family(inputs.domestication.as_deref(), root_id.as_ref(), root_node.as_ref().and_then(|r| r.get("uid"))).cloned().unwrap_or(Value::Null));
        let env = root_id.as_ref().and_then(|r| inputs.environment.as_ref().and_then(|e| e.get("languages")).and_then(|l| l.get(r.js_str()))).filter(|v| !v.is_null()).cloned();
        cfg.insert("environment".into(), env.unwrap_or(Value::Null));
        if let Some(r) = root_node.as_ref().and_then(|r| tn(r.get("reroll"))) {
            let sd = cfg.get("seed").map(|v| v.js_str()).unwrap_or_else(|| "undefined".into());
            cfg.insert("seed".into(), json!(format!("{}~r{}", sd, r.js_str())));
        }
        let evidence = sidecar.get("evidence").filter(|v| truthy(Some(v))).cloned();
        let cities: Vec<String> = if cfg.get("evidence").and_then(|v| v.as_str()) == Some("names") { vec![] } else { evidence_names };
        let made: HashSet<String> = tree.iter().filter(|l| truthy(l.get("generated"))).map(|l| l.get("name").map(|n| n.js_str()).unwrap_or_default()).collect();
        let ev_names: Option<Vec<String>> = evidence.as_ref().and_then(|e| e.get("names")).and_then(|n| n.as_array()).filter(|a| !a.is_empty()).map(|a| a.iter().map(|x| x.js_str()).collect());
        let proto_names = ev_names.unwrap_or_else(|| names.iter().filter(|n| !made.contains(*n)).cloned().chain(cities.iter().cloned()).collect());

        let contact = inputs.contact.clone();
        let arrows = contact.as_ref().and_then(|c| c.get("arrows"));
        let veto: Vec<Value> = contact.as_ref().and_then(|c| c.get("veto")).and_then(|v| v.as_array()).cloned().unwrap_or_default();
        let mut borrowings: Vec<Value> = chart_borrowings.iter().map(|b| {
            let a = arrows.and_then(|a| a.get(b.get("id").map(|i| i.js_str()).unwrap_or_else(|| "undefined".into()))).filter(|a| truthy(Some(a)));
            match (nn(b.get("strength")), a) {
                (None, Some(a)) => {
                    let mut m = b.as_object().cloned().unwrap_or_default();
                    m.insert("strength".into(), a.get("strength").cloned().unwrap_or(Value::Null));
                    m.insert("until".into(), a.get("to").cloned().unwrap_or(Value::Null));
                    // (undefined keys vanish from the JS object's JSON; kept as null they would not: drop them)
                    if a.get("strength").is_none() { m.shift_remove("strength"); }
                    if a.get("to").is_none() { m.shift_remove("until"); }
                    Value::Object(m)
                }
                _ => b.clone(),
            }
        }).collect();
        if let Some(c) = &contact {
            for k in ["map", "borders"] {
                for m in c.get(k).and_then(|v| v.as_array()).into_iter().flatten() {
                    if truthy(m.get("vetoed")) || veto.iter().any(|v| Some(v) == m.get("id")) { continue; }
                    let mut o = m.as_object().cloned().unwrap_or_default();
                    o.insert("source".into(), json!("map"));
                    borrowings.push(Value::Object(o));
                }
            }
        }
        let present = numv(cfg.get("presentYear")).unwrap_or(f64::NAN);
        borrowings.extend(learned::expand_classical_source(&Value::Object(cfg.clone()), &tree, present));

        let by_id: HashMap<String, usize> = tree.iter().enumerate().map(|(i, l)| (l.get("id").map(|v| v.js_str()).unwrap_or_default(), i)).collect();
        let mut isolating_line = HashSet::default();
        let mut cur = s(sget(cfg.get("morphology"), "isolatingLine")).filter(|x| !x.is_empty());
        while let Some(id) = cur.clone() {
            let Some(&i) = by_id.get(&id) else { break };
            isolating_line.insert(id);
            cur = s(tree[i].get("parentId")).filter(|x| !x.is_empty());
        }
        let mut children: HashMap<String, Vec<usize>> = HashMap::default();
        for (i, l) in tree.iter().enumerate() {
            let Some(p) = tn(l.get("parentId")) else { continue };
            children.entry(p.js_str()).or_default().push(i);
        }

        // erosionFromNames
        let living: Vec<&Value> = tree.iter().filter(|l| nn(l.get("died")).is_none() && !truthy(l.get("diverged")) && !truthy(l.get("generated"))
            && !children.get(l.get("id").and_then(|v| v.as_str()).unwrap_or("")).is_some_and(|ks| ks.iter().any(|&i| !quiet_kid(&tree[i])))).collect();
        let ev_living: Option<Vec<String>> = evidence.as_ref().and_then(|e| e.get("living")).and_then(|n| n.as_array()).filter(|a| !a.is_empty()).map(|a| a.iter().map(|x| x.js_str()).collect());
        let leaf_names = ev_living.unwrap_or_else(|| {
            let src: Vec<&Value> = if !living.is_empty() { living.clone() } else { tree.iter().filter(|l| !truthy(l.get("generated"))).collect() };
            src.iter().map(|l| l.get("name").map(|n| n.js_str()).unwrap_or_else(|| "undefined".into())).chain(cities.iter().cloned()).collect()
        });
        let prof = mine_profile(&leaf_names, &ProfileOpts { reading: tn(cfg.get("reading")).map(|r| r.js_str()), diphthong_cutoff: None });
        let syl = Some(prof.mean_syllables_per_word).filter(|x| *x != 0.0 && !x.is_nan()).unwrap_or(2.0);
        let erosion_from_names = jsmath::max(0.15, jsmath::min(2.5, jsmath::pow(2.0 / syl, 2.0)));

        let seed = cfg.get("seed").map(|v| v.js_str()).unwrap_or_else(|| "undefined".into());
        let standardised_at = match cfg.get("standardisedAt") {
            Some(v) => nn(Some(v)).map(|x| x.as_f64().unwrap_or(f64::NAN)),
            None => {
                let size = tree.iter().filter(|l| !truthy(l.get("generated"))).count();
                let mut r = rng!(seed, "writing");
                let (lo, hi) = if truthy(cfg.get("classical")) { (1050.0, 1350.0) } else if size >= 40 { (900.0, 1400.0) } else if size >= 10 { (1300.0, 1600.0) } else { (1500.0, 1720.0) };
                Some(jsmath::round(r.float(lo, hi) / 5.0) * 5.0)
            }
        };
        let mut lost_shifts: HashMap<String, Vec<Value>> = HashMap::default();
        if let Some(c) = &contact {
            for m in c.get("lost").and_then(|v| v.as_array()).into_iter().flatten() {
                if truthy(m.get("vetoed")) || veto.iter().any(|v| Some(v) == m.get("id")) { continue; }
                let year = numv(m.get("year")).unwrap_or(0.0);
                let mut n = m.get("toId").map(|v| v.js_str()).and_then(|t| by_id.get(&t).copied());
                while let Some(i) = n {
                    let l = &tree[i];
                    let born = numv(l.get("born")).unwrap_or(f64::NAN);
                    let p = tn(l.get("parentId")).map(|v| v.js_str()).and_then(|p| by_id.get(&p).copied());
                    if born > year && p.is_some() { n = p; } else { break; }
                }
                let Some(i) = n else { continue };
                let mut o = m.as_object().cloned().unwrap_or_default();
                match m.get("like") { Some(v) => { o.insert("fromId".into(), v.clone()); } None => { o.insert("fromId".into(), Value::Null); o.shift_remove("fromId"); } }
                lost_shifts.entry(tree[i].get("id").map(|v| v.js_str()).unwrap_or_default()).or_default().push(Value::Object(o));
            }
        }
        let mut relics_to: HashMap<String, Vec<relics::RelicEvent>> = HashMap::default();
        for ev in relics::relic_events(&tree, inputs.dialects.as_deref(), contact.as_deref(), numv(cfg.get("presentYear"))) {
            relics_to.entry(ev.to_id.clone()).or_default().push(ev);
        }
        let mut births: Vec<String> = {
            let mut set: IndexSet<String> = IndexSet::default();
            if let Some(w) = inputs.lastnu.as_ref().and_then(|l| l.get("words")).and_then(|w| w.as_object()) {
                for k in js::object_key_order(w.keys().map(|k| k.as_str())) {
                    let v = &w[k];
                    if let Some(f) = tn(v.get("from")) { let f = f.js_str(); if f != "lastnu" { set.insert(f); } }
                }
            }
            set.into_iter().collect()
        };
        births.sort_by(|a, b| js::cmp16(a, b));

        Project {
            tree, by_id, children, cfg, sidecar, proto_names, borrowings, lending_list: Default::default(), isolating_line, erosion_from_names, standardised_at, lost_shifts, births, inputs, resolve,
            cache: Default::default(), change_sets: Default::default(), founding_cache: Default::default(), life_cs_cache: Default::default(),
            life_loans_cache: Default::default(), at_cache: Default::default(), own_trade: Default::default(), rate_cache: Default::default(), target_cache: Default::default(),
            drift_cache: Default::default(), reformism_cache: Default::default(), convention_cache: Default::default(), event_cache: Default::default(),
            shape_cache: Default::default(), places_cache: Default::default(), line_cache: Default::default(), resolving: Default::default(),
            relics_to, holy_cache: Default::default(),
            stored: Default::default(), generated_now: Default::default(), fresh_edges: Default::default(), shared_edges: Default::default(), events_now: Default::default(), own_now: Default::default(), signer: Default::default(),
        }
    }

    // --- lifetimes ------------------------------------------------------------------------------------------------
    pub fn end_of(&self, l: &Value) -> f64 {
        if let Some(d) = numv(l.get("died")) { return d; }
        let kids = self.own_kids(l);
        if !kids.is_empty() { return jsmath::max_of(&kids.iter().map(|k| self.born(k)).collect::<Vec<_>>()); }
        self.present_year().unwrap_or(self.born(l))
    }
    fn life_end(&self, l: &Value) -> f64 {
        if let Some(d) = numv(l.get("died")) { return d; }
        let all = self.own_kids(l);
        let kids: Vec<&Value> = if all.iter().any(|k| !truthy(k.get("lost"))) { all.iter().copied().filter(|k| !truthy(k.get("lost"))).collect() } else { all };
        if truthy(l.get("diverged")) || kids.iter().any(|k| k.get("relation").and_then(|r| r.as_str()) == Some("stage")) {
            return if !kids.is_empty() { jsmath::max_of(&kids.iter().map(|k| self.born(k)).collect::<Vec<_>>()) } else { self.present_year().unwrap_or(self.born(l)) };
        }
        self.present_year().unwrap_or(self.born(l))
    }

    /// `[cfg.seed, rollOf(node)]` as the stream's labels (lexicon/settle.js).
    fn settle_key(&self, node: &Value) -> Option<[String; 2]> { Some([self.seed().js_str(), self.roll_of(node).js_str()]) }
    /// `lending()`: the contacts as each language lives through them; one that outlasts the language goes on lending
    /// to its next stage (contact-time.js acrossStages).
    fn lending(&self) -> &[Value] {
        self.lending_list.get_or_init(|| self.borrowings.iter().flat_map(|b| {
            let to = b.get("toId").and_then(|v| v.as_str()).unwrap_or("");
            if !self.by_id.contains_key(to) || truthy(b.get("grammarOnly")) || nn(b.get("year")).is_none() { return vec![b.clone()]; }
            let mut line = vec![];
            let mut n = self.node(to);
            while let Some(x) = n {
                let id = self.id(x).to_string();
                n = self.children.get(&id).and_then(|k| k.iter().map(|&i| &self.tree[i]).find(|k| k.get("relation").and_then(|r| r.as_str()) == Some("stage")));
                line.push(time::Stage { id, born: self.born(x), end: self.life_end(x) });
            }
            time::across_stages(b, &line)
        }).collect())
    }

    fn rate_of_node(&self, node: &Value) -> f64 {
        let id = self.id(node).to_string();
        if let Some(r) = self.rate_cache.borrow().get(&id) { return *r; }
        let rates = self.sidecar.get("rates");
        let explicit = nn(sget(rates, &self.key_of(node))).or_else(|| nn(sget(rates, &id))).map(|v| v.as_f64().unwrap_or(f64::NAN));
        let r = if let Some(x) = explicit { x } else if self.parent_id(node).is_none() { 1.0 } else {
            let p = self.rate_of_node(self.parent(node).expect("parent"));
            jsmath::max(0.4, jsmath::min(2.2, p * rng!(self.seed(), self.roll_of(node), "rate").lognormal(0.30)))
        };
        self.rate_cache.borrow_mut().insert(id, r);
        r
    }

    fn climate_of(&self, node: &Value) -> f64 {
        let Some(e) = self.inputs.environment.as_ref().and_then(|e| e.get("languages")).and_then(|l| l.get(self.id(node))).filter(|e| truthy(Some(e))) else { return 0.0 };
        if truthy(e.get("cold")) || truthy(e.get("polar")) || truthy(e.get("dry")) { return -1.0; }
        if truthy(e.get("tropical")) { 1.0 } else { 0.0 }
    }

    pub fn targets_of(&self, node: &Value) -> Result<Rc<Map<String, Value>>, String> {
        let _sp = evolve::span("self targets_of");
        let id = self.id(node).to_string();
        if let Some(t) = self.target_cache.borrow().get(&id) { return Ok(t.clone()); }
        let mut t = Map::new();
        let parent = self.parent(node);
        match parent {
            None => {
                let f = self.founding_of(node)?;
                let inv = f.inventory();
                let q: IndexSet<String> = inv.vowels.iter().map(|v| match v.vow() {
                    Some(f) => format!("{}|{}|{}", num_to_string(f.height), num_to_string(f.back), f.round),
                    None => "undefined|undefined|undefined".into(),
                }).collect();
                let qn = if q.is_empty() { Value::Null } else { num(q.len() as f64) };
                t.insert("c".into(), nn(self.cfg.get("consonantTarget")).cloned().unwrap_or(Value::Null));
                t.insert("v".into(), qn.clone());
                t.insert("vRaw".into(), qn);
                t.insert("open".into(), json!(false));
                t.insert("closed".into(), json!(false));
            }
            Some(pn) => {
                let p = self.targets_of(pn)?;
                t = (*p).clone();
                if node.get("relation").and_then(|r| r.as_str()) != Some("stage") {
                    let mut r = rng!(self.seed(), self.roll_of(node), "size-targets");
                    let clim = self.climate_of(node);
                    let life = jsmath::max(0.15, jsmath::min(4.0, (self.life_end(node) - self.born(node)) / 1000.0));
                    let pnum = |k: &str| numv(p.get(k));
                    if let Some(pc) = pnum("c") {
                        let s = 0.22 * jsmath::sqrt(life);
                        let base = pnum("cRaw").unwrap_or(pc);
                        let raw = jsmath::max(6.0, jsmath::min(80.0, base * jsmath::exp(r.gaussian(-s * s / 2.0 - 0.12 * clim * jsmath::sqrt(life), s))));
                        t.insert("cRaw".into(), num(raw));
                        t.insert("c".into(), num(jsmath::round(raw)));
                    }
                    if let Some(pv) = pnum("v") {
                        let s = 0.12 * jsmath::sqrt(life);
                        let base = pnum("vRaw").unwrap_or(pv);
                        let raw = jsmath::max(2.0, jsmath::min(14.0, base * jsmath::exp(r.gaussian(-s * s / 2.0, s))));
                        t.insert("vRaw".into(), num(raw));
                        t.insert("v".into(), num(jsmath::round(raw)));
                    }
                    let life_k = life;
                    let p_open = truthy(p.get("open"));
                    let open = if p_open { !r.bool(0.05) } else { r.bool(1.0 - jsmath::exp(-OPEN_RATE * jsmath::exp(0.8 * clim) * life_k)) };
                    let to_closed = r.bool(1.0 - jsmath::exp(-CLOSED_RATE * jsmath::exp(-0.8 * clim) * life_k));
                    let closed = if open { false } else if truthy(p.get("closed")) { !r.bool(0.05) } else { to_closed };
                    t.insert("open".into(), json!(open));
                    t.insert("closed".into(), json!(closed));
                }
            }
        }
        let t = Rc::new(t);
        self.target_cache.borrow_mut().insert(id, t.clone());
        Ok(t)
    }

    fn drift_of(&self, node: &Value) -> Rc<IndexMap<String, f64>> {
        let _sp = evolve::span("self drift_of");
        let id = self.id(node).to_string();
        if let Some(d) = self.drift_cache.borrow().get(&id) { return d.clone(); }
        let mut out: IndexMap<String, f64> = IndexMap::default();
        let seed = self.seed();
        let cfg_drift = self.cfg.get("drift");
        match self.parent(node) {
            None => {
                let mut by_category: HashMap<&str, f64> = HashMap::default();
                for t in CATALOGUE {
                    if !by_category.contains_key(t.category) { by_category.insert(t.category, rng!(seed, "drift-category", t.category).lognormal(0.6)); }
                    let eroding = t.category == "deletion" || t.id == "reduction-to-schwa";
                    let v = rng!(seed, "drift", t.id).lognormal(0.8) * by_category[t.category]
                        * (if eroding { self.erosion_from_names } else { 1.0 })
                        * numv(sget(cfg_drift, t.id)).unwrap_or(1.0)
                        * numv(sget(cfg_drift, &format!("category:{}", t.category))).unwrap_or(1.0);
                    out.insert(t.id.to_string(), v);
                }
            }
            Some(pn) => {
                let parent = self.drift_of(pn);
                for (k, m) in parent.iter() { out.insert(k.clone(), m * rng!(seed, self.roll_of(node), format!("drift:{}", k)).lognormal(0.25)); }
                let high = self.inputs.environment.as_ref().and_then(|e| e.get("ground")).and_then(|g| g.get(self.id(node))).and_then(|g| nn(g.get("highGround")))
                    .map(|v| v.as_f64().unwrap_or(f64::NAN));
                if let (Some(h), Some(g)) = (high, out.get("glottalisation").copied()) {
                    out.insert("glottalisation".into(), g * jsmath::exp(2.5 * jsmath::min(1.0, h / 0.3)));
                }
            }
        }
        let out = Rc::new(out);
        self.drift_cache.borrow_mut().insert(id, out.clone());
        out
    }

    // --- spelling -------------------------------------------------------------------------------------------------
    fn frozen_for(&self, node: &Value) -> bool {
        if nn(sget(sget(self.sidecar.get("nodes"), self.id(node)), "orthographyFrozenAt")).is_some() { return true; }
        matches!(self.standardised_at, Some(s) if self.life_end(node) > s)
    }
    fn written_from(&self, node: &Value) -> Option<f64> {
        let s = self.standardised_at?;
        if self.born(node) < s && self.life_end(node) > s { Some(s) } else { None }
    }
    fn convention_at(&self, node: &Value, year: f64) -> Result<Rc<Convention>, String> {
        let _sp = evolve::span("self convention_at");
        let key = format!("{}@{}", self.id(node), yr(year));
        if let Some(c) = self.convention_cache.borrow().get(&key) { return Ok(c.clone()); }
        let cs = self.life_cs_of(node)?;
        let founding = self.founding_of(node)?;
        let st: Rc<PState> = match &cs {
            Some(cs) if year > self.born(node) => {
                let l = self.life_loans_of(node, year)?;
                let loans: Vec<Entry> = l.loans.iter().filter(|e| entered(e).unwrap_or(f64::NEG_INFINITY) <= year).cloned().collect();
                Rc::new(evolve(&founding, &truncate_change_set(cs, year), EvOpts { ignore_frozen: true, loans, settle_key: self.settle_key(node), ..Default::default() })?)
            }
            _ => founding.clone(),
        };
        let inv = st.inventory();
        let romanisation = Rc::new(build_romanisation(&inv.consonants, &inv.vowels, None));
        let entries = st.entries();
        let spellings = Rc::new(freeze_spellings(entries.iter().map(|e| (e.id.as_str(), &e.form[..])), &romanisation));
        let out = Rc::new(Convention { year, romanisation, spellings });
        self.convention_cache.borrow_mut().insert(key, out.clone());
        Ok(out)
    }
    fn spelling_opts(&self, node: &Value, cs: &Value, year: f64) -> Result<Spelling, String> {
        let _sp = evolve::span("self spelling_opts");
        if !self.frozen_for(node) { return Ok(Spelling::default()); }
        let reform = self.reform_of(node, Some(cs));
        if let Some(r) = reform.filter(|r| *r <= year) { return Ok(Spelling { frozen: true, from: Some(self.convention_at(node, r)?), reform: Some(r) }); }
        if let Some(w) = self.written_from(node) {
            return Ok(if w <= year { Spelling { frozen: true, from: Some(self.convention_at(node, w)?), reform: None } } else { Spelling::default() });
        }
        Ok(Spelling { frozen: true, from: None, reform: None })
    }
    fn reformism_of(&self, node: &Value) -> f64 {
        let id = self.id(node).to_string();
        if let Some(v) = self.reformism_cache.borrow().get(&id) { return *v; }
        let v = match self.parent(node) {
            Some(p) => self.reformism_of(p) * rng!(self.seed(), self.roll_of(node), "reformism").lognormal(0.35),
            None => rng!(self.seed(), "reformism").lognormal(0.9),
        };
        self.reformism_cache.borrow_mut().insert(id, v);
        v
    }
    fn reform_of(&self, node: &Value, cs: Option<&Value>) -> Option<f64> {
        let cs = cs?;
        if !self.frozen_for(node) { return None; }
        // DJ's own settling year (project.js reformOf: Raledrian, 21 Dec 2026)
        if let Some(y) = node.get("spellingSettled").and_then(|v| v.as_i64()) { return Some(y as f64); }
        let born = self.born(node);
        let from = jsmath::max(born, self.standardised_at.unwrap_or(born));
        let to = numv(cs.get("to")).unwrap_or(f64::NAN);
        let years = to - from;
        if years <= 0.0 { return None; }
        let mut r = rng!(self.seed(), self.roll_of(node), "spelling-reform");
        let modern = jsmath::max(0.0, to - jsmath::max(from, MODERN_ERA));
        if !r.bool(1.0 - jsmath::exp(-REFORM_RATE * self.reformism_of(node) * (years + modern) / 1000.0)) { return None; }
        let u = r.float(0.0, years + modern);
        let old = years - modern;
        Some(jsmath::round(if u < old { from + u } else { jsmath::max(from, MODERN_ERA) + (u - old) / 2.0 }))
    }

    fn stress_shift_of(&self, node: &Value, from: Option<&str>) -> Option<Value> {
        let from = from.filter(|f| !f.is_empty())?;
        if self.cfg.get("stressShifts") == Some(&Value::Bool(false)) { return None; }
        let mut r = rng!(self.seed(), self.roll_of(node), "stress-shift");
        let stage = node.get("relation").and_then(|v| v.as_str()) == Some("stage");
        if !r.bool(if stage { 0.05 } else { 0.1 }) { return None; }
        let options: Vec<&(&str, f64)> = SHIFT_TO.iter().filter(|(k, _)| *k != from && stress_rule(k).is_some()).collect();
        if options.is_empty() { return None; }
        let to = r.pick_weighted(&options, |k| k.1)?.0;
        Some(json!({"from": from, "to": to, "year": node.get("born").cloned().unwrap_or(Value::Null)}))
    }

    /// The language as it stood the year it was named.
    pub fn founding_of(&self, node: &Value) -> Result<Rc<PState>, String> {
        let _sp = evolve::span("self founding_of");
        let id = self.id(node).to_string();
        if let Some(f) = self.founding_cache.borrow().get(&id) { return Ok(f.clone()); }
        let mut st: PState;
        match self.parent(node) {
            None => {
                let mut c = self.cfg.clone();
                c.insert("rootId".into(), json!(id));
                st = apply_locks(build_proto(&self.proto_names, &c)?, node.get("locks").and_then(|l| l.as_object()), &id, self.born(node));
            }
            Some(pn) => {
                let at = self.lineage_at(pn, self.born(node))?;
                st = (*at).clone();
                st.set("langId", F::str(&id));
                st.set("parentId", F::j(node.get("parentId").cloned().unwrap_or(Value::Null)));
                st.set("isProto", F::bool(false));
                st.set("founding", F::Undef);
                st.set("changeSet", F::null());
                // (founded on the mother as she was before any dead dialect's form won: lexicon/relics.js relicWins)
                if let Some(u) = relics::unwin_relics(&at.entries()) { st.set("entries", F::Entries(Rc::new(u))); }
                let pt = at.phonotactics();
                let rule = pt.as_ref().and_then(|p| p.stress.get("rule")).and_then(|r| r.as_str()).map(|s| s.to_string());
                if let Some(shift) = self.stress_shift_of(node, rule.as_deref()) {
                    let to = shift["to"].as_str().unwrap().to_string();
                    let (label, note) = stress_rule(&to).unwrap();
                    let mut p = (*pt.unwrap()).clone();
                    let mut stress = p.stress.as_object().cloned().unwrap_or_default();
                    stress.insert("rule".into(), json!(to));
                    stress.insert("label".into(), json!(label));
                    stress.insert("note".into(), json!(note));
                    p.stress = Value::Object(stress);
                    st.set("phonotactics", F::Pt(Rc::new(p)));
                    st.set("stressShift", F::j(shift));
                }
            }
        }
        st.set("rate", F::num(self.rate_of_node(node)));
        let st = Rc::new(st);
        self.founding_cache.borrow_mut().insert(id, st.clone());
        Ok(st)
    }

    // --- contact pressure -----------------------------------------------------------------------------------------
    fn contact_pressure_of(&self, node: &Value, end: f64) -> Option<Value> {
        let _sp = evolve::span("self contact_pressure_of");
        let typ = self.inputs.contact_typology.as_ref()?;
        let lo = match self.parent(node) { Some(p) => self.born(p), None => self.born(node) };
        let (mut tone, mut clf, mut wear) = (0.0, 0.0, 0.0);
        let mut sounds: IndexMap<String, f64> = IndexMap::default();
        let mut lacks: IndexMap<String, f64> = IndexMap::default();
        let mut summed: IndexMap<String, (String, String, f64)> = IndexMap::default();
        let nid = self.id(node);
        let lost = self.lost_shifts.get(nid).cloned().unwrap_or_default();
        for b in self.borrowings.iter().chain(lost.iter()) {
            let bid = b.get("id").and_then(|v| v.as_str()).unwrap_or("");
            if b.get("toId").and_then(|v| v.as_str()) != Some(nid) && !bid.starts_with("map:lost:") { continue; }
            if let Some(y) = numv(b.get("year")) { if y < lo || y > end { continue; } }
            let kind = tn(b.get("kind")).map(|k| k.js_str()).unwrap_or_else(|| "loan".into());
            if !SIMPLIFY.iter().any(|(k, _)| *k == kind) { continue; }
            let from = b.get("fromId").map(|v| v.js_str()).unwrap_or_else(|| "undefined".into());
            let key = format!("{}|{}", from, kind);
            let was = summed.get(&key).map(|x| x.2).unwrap_or(0.0);
            summed.insert(key, (from, kind, was + numv(b.get("strength")).unwrap_or(1.0)));
        }
        let mut list: Vec<&(String, String, f64)> = summed.values().collect();
        list.sort_by(|x, y| match js::cmp16(&x.0, &y.0) { std::cmp::Ordering::Equal => if js::cmp16(&x.1, &y.1) == std::cmp::Ordering::Less { std::cmp::Ordering::Less } else { std::cmp::Ordering::Greater }, o => o });
        for (from, kind, strength) in list {
            let w = crate::syntax::drift::contact_weight(&json!({"kind": kind, "strength": strength}), 1.0);
            let d = typ.get(from.as_str()).filter(|d| truthy(Some(d)));
            if truthy(sget(d, "tone")) { tone += w; }
            if let Some(c) = tn(sget(d, "classifiers")) { clf += w * if c.as_str() == Some("obligatory") { 1.0 } else { 0.5 }; }
            let ds: Vec<String> = sget(d, "sounds").and_then(|s| s.as_array()).map(|a| a.iter().map(|x| x.js_str()).collect()).unwrap_or_default();
            for k in &ds { *sounds.entry(k.clone()).or_insert(0.0) += w; }
            if d.is_some() { for (k, _) in SOUND_LOSS { if !ds.iter().any(|x| x == k) { *lacks.entry(k.to_string()).or_insert(0.0) += w; } } }
            wear += w * SIMPLIFY.iter().find(|(k, _)| k == kind).unwrap().1;
        }
        if tone == 0.0 && clf == 0.0 && wear == 0.0 && sounds.is_empty() && lacks.is_empty() { return None; }
        let r = |x: f64, k: f64| jsmath::round(100.0 * jsmath::min(1.0, x / k)) / 100.0;
        let rs = |o: &IndexMap<String, f64>| Value::Object(o.iter().map(|(k, x)| (k.clone(), num(r(*x, 2.0)))).collect());
        Some(json!({"tone": num(r(tone, 2.0)), "classifiers": num(r(clf, 2.0)), "wear": num(r(wear, 3.0)), "sounds": rs(&sounds), "lacks": rs(&lacks)}))
    }

    fn contact_drift(&self, drift: &IndexMap<String, f64>, pressure: Option<&Value>) -> IndexMap<String, f64> {
        let tone = numv(sget(pressure, "tone")).filter(|x| *x != 0.0 && !x.is_nan());
        let empty = |k: &str| sget(pressure, k).and_then(|o| o.as_object()).map_or(true, |o| o.is_empty());
        if tone.is_none() && empty("sounds") && empty("lacks") { return drift.clone(); }
        let mut out = drift.clone();
        let mut mul = |id: &str, f: &dyn Fn(f64) -> f64| { let v = out.get(id).copied().unwrap_or(1.0); out.insert(id.to_string(), f(v)); };
        if let Some(t) = tone {
            for id in ["tonogenesis-voicing", "tonogenesis-accent"] { mul(id, &|v| v * (1.0 + AREAL_PULL * t)); }
            mul("tone-loss", &|v| v / (1.0 + AREAL_PULL * 0.7 * t));
        }
        for (key, table) in [("sounds", SOUND_TEMPLATES), ("lacks", SOUND_LOSS)] {
            if let Some(o) = sget(pressure, key).and_then(|o| o.as_object()) {
                for k in js::object_key_order(o.keys().map(|k| k.as_str())) {
                    let x = o[k].as_f64().unwrap_or(f64::NAN);
                    for id in table.iter().find(|(n, _)| *n == k).map(|t| t.1).unwrap_or(&[]) { mul(id, &|v| v * (1.0 + AREAL_PULL * x)); }
                }
            }
        }
        out
    }

    /// The changes over the language's own lifetime.
    pub fn life_cs_of(&self, node: &Value) -> Result<Option<Rc<Value>>, String> {
        let _sp = evolve::span("self life_cs_of");
        let id = self.id(node).to_string();
        if let Some(c) = self.life_cs_cache.borrow().get(&id) { return Ok(c.clone()); }
        let end = self.life_end(node);
        let born = self.born(node);
        let mut cs: Option<Rc<Value>> = None;
        if end > born {
            let pressure = self.contact_pressure_of(node, end);
            let drift = self.contact_drift(&self.drift_of(node), pressure.as_ref());
            let t = self.targets_of(node)?;
            let mut edge = Map::new();
            edge.insert("childId".into(), json!(id));
            edge.insert("parentId".into(), nn(node.get("parentId")).cloned().unwrap_or(Value::Null));
            edge.insert("from".into(), node.get("born").cloned().unwrap_or(Value::Null));
            edge.insert("to".into(), num(end));
            edge.insert("rate".into(), num(self.rate_of_node(node)));
            edge.insert("drift".into(), Value::Object(drift.iter().map(|(k, v)| (k.clone(), num(*v))).collect()));
            edge.insert("ruleKey".into(), json!(self.roll_of(node)));
            edge.insert("keepIsolating".into(), json!(self.isolating_line.contains(&id)));
            edge.insert("contact".into(), pressure.unwrap_or(Value::Null));
            edge.insert("consonantTarget".into(), t.get("c").cloned().unwrap_or(Value::Null));
            edge.insert("vowelTarget".into(), t.get("v").cloned().unwrap_or(Value::Null));
            edge.insert("openSyllables".into(), t.get("open").cloned().unwrap_or(Value::Null));
            edge.insert("closedSyllables".into(), t.get("closed").cloned().unwrap_or(Value::Null));
            let edge = Value::Object(edge);
            let key = self.key_of(node);
            let pinned = self.change_sets.borrow().get(&key).cloned();
            cs = Some(match pinned {
                None => {
                    let founding = self.founding_of(node)?;
                    if RECORD_EDGES.with(|r| r.get()) { EDGE_LOG.with(|l| l.borrow_mut().push(edge.clone())); }
                    let inv = founding.inventory();
                    let ptt = founding.phonotactics();
                    let pt = founding.pt();
                    // (steeringOf: planned without the relics and the learned connectives, which steer no change)
                    let entries = {
                        let all = founding.entries();
                        let quiet = |e: &Entry| truthy(sget(e.get("loan"), "relic")) || truthy(sget(e.get("faith"), "grammar"));
                        if all.iter().any(quiet) { Rc::new(all.iter().filter(|e| !quiet(e)).cloned().collect::<Vec<_>>()) } else { all }
                    };
                    let par = founding.paradigm();
                    let cats = founding.categories();
                    let syn = founding.syntax();
                    // a stored one, made for this very edge (a key may hold a few variants: a donor's and a full one's)
                    let sig = cache::edge_signature(&edge, self.signer(), Some(cache::Founding { state: &founding, entries: &entries }));
                    let stored = self.stored.borrow().clone();
                    if let Some(k) = stored.as_ref().and_then(|f| cache::kept(&f(&key, "edge"), &sig).and_then(|x| x.get("cs")).cloned()) {
                        evolve::count("cache hit: edge");
                        let c = Rc::new(k);
                        self.change_sets.borrow_mut().insert(key, c.clone());
                        self.life_cs_cache.borrow_mut().insert(id, Some(c.clone()));
                        return Ok(Some(c));
                    }
                    let shared = self.shared_edges.borrow().as_ref().and_then(|s| s.borrow().get(&key).and_then(|l| l.iter().find(|x| x["sig"] == sig.as_str()).map(|x| x["cs"].clone())));
                    if let Some(k) = shared {
                        evolve::count("shared: edge");
                        let c = Rc::new(k);
                        self.change_sets.borrow_mut().insert(key, c.clone());
                        self.life_cs_cache.borrow_mut().insert(id, Some(c.clone()));
                        return Ok(Some(c));
                    }
                    evolve::count("cache miss: edge");
                    let prev = match founding.change_set() { Some(c) => rules_of(&c)?, None => vec![] };
                    let gs = GenState { lang_id: &founding.str_of("langId").unwrap_or_default(), inventory: &inv, phonotactics: ptt.as_deref(), pt: &pt, entries: &entries,
                        paradigm: par.as_deref(), categories: cats.as_ref(), syntax: syn.as_ref(), prev_rules: &prev };
                    let mut lap = evolve::Lap::new();
                    let gen = generate_change_set(&Edge::from_value(&edge), &gs, &mut rng!(self.seed(), self.roll_of(node), "lifetime"))?;
                    lap.at("generateChangeSet");
                    let c = Rc::new(serde_json::to_value(&gen).map_err(|e| e.to_string())?);
                    let made = json!({"sig": sig, "cs": cache::serialise_change_set(&c)});
                    if self.shared_edges.borrow().is_some() { self.fresh_edges.borrow_mut().push((key.clone(), made.clone())); }
                    self.generated_now.borrow_mut().insert(key.clone(), made);
                    self.change_sets.borrow_mut().insert(key, c.clone());
                    c
                }
                Some(c) => {
                    if numv(c.get("from")) != numv(edge.get("from")) || numv(c.get("to")) != Some(end) { Rc::new(retime(&c, born, Some(end))) } else { c }
                }
            });
        }
        self.life_cs_cache.borrow_mut().insert(id, cs.clone());
        Ok(cs)
    }

    // --- contact ----------------------------------------------------------------------------------------------------
    /// soundsAt: the borrower's inventory in the year of contact, and its word shape.
    fn sounds_at(&self, node: &Value, founding: &Rc<PState>, year: f64) -> Result<(Rc<Inventory>, Option<Shape>), String> {
        let _sp = evolve::span("self sounds_at");
        let cs = self.life_cs_of(node)?;
        let rules = match &cs { Some(c) => rules_of(c)?, None => vec![] };
        let moves: Vec<&crate::types::Rule> = rules.iter().filter(|r| {
            let y = r.year;
            let a = &r.a;
            y <= year && !truthy(a.get("stress")) && !truthy(a.get("seq"))
                && r.env.get("before").and_then(|b| b.as_array()).map_or(true, |b| b.is_empty())
                && r.env.get("after").and_then(|b| b.as_array()).map_or(true, |b| b.is_empty())
                && truthy(Some(&r.b)) && (r.b.get("set").is_some() || truthy(r.b.get("delta")))
        }).collect();
        let base = founding.inventory();
        let mut inv: Rc<Inventory> = base.clone();
        for r in &moves {
            let mut vowels: IndexMap<String, Ph> = IndexMap::default();
            let mut consonants: IndexMap<String, Ph> = IndexMap::default();
            for ph in inv.vowels.iter().chain(inv.consonants.iter()) {
                let out: Vec<Ph> = match apply_rule(std::slice::from_ref(ph), r, &RuleCtx::default()) { Ok(x) => x.segments, Err(_) => vec![ph.clone()] };
                for x in out { if x.is_vowel() { vowels.insert(x.ipa.clone(), x); } else { consonants.insert(x.ipa.clone(), x); } }
            }
            let mut n = (*inv).clone();
            n.vowels = vowels.into_values().collect();
            n.consonants = consonants.into_values().collect();
            inv = Rc::new(n);
        }
        Ok((inv, self.shape_of(founding)))
    }
    fn shape_of(&self, st: &Rc<PState>) -> Option<Shape> {
        let k = Rc::as_ptr(st);
        if let Some(s) = self.shape_cache.borrow().get(&k) { return s.1; }
        let pt = st.pt();
        let mut on: IndexMap<usize, f64> = IndexMap::default();
        let mut co: IndexMap<usize, f64> = IndexMap::default();
        let mut n = 0.0;
        for e in st.entries().iter() {
            if truthy(e.get("loan")) || truthy(e.get("paradigm")) || e.retired() || truthy(e.get("wider")) || e.form.is_empty() { continue; }
            n += 1.0;
            let (mut o, mut c) = (0, 0);
            for x in syllabify(&e.form, &pt) { o = o.max(x.onset.len()); c = c.max(x.coda.len()); }
            *on.entry(o).or_insert(0.0) += 1.0;
            *co.entry(c).or_insert(0.0) += 1.0;
        }
        let top = |m: &IndexMap<usize, f64>| { let mut k = 0; for (len, cnt) in m { if *cnt >= n / 20.0 && *len > k { k = *len; } } k as f64 };
        let out = if n > 0.0 { Some(Shape { onset: top(&on), coda: top(&co) }) } else { None };
        self.shape_cache.borrow_mut().insert(k, (st.clone(), out));
        out
    }

    fn contact_event(&self, node: &Value, b: &Value, founding: &Rc<PState>, year: f64) -> Result<Option<Rc<Event>>, String> {
        let _sp = evolve::span("self contact_event");
        let key = format!("{}|{}", self.id(node), b.get("id").map(|v| v.js_str()).unwrap_or_else(|| "undefined".into()));
        if let Some(e) = self.event_cache.borrow().get(&key) { return Ok(Some(e.clone())); }
        let bid = b.get("id").map(|v| v.js_str()).unwrap_or_else(|| "undefined".into());
        let store_key = format!("{}|{}", self.key_of(node), bid);
        let sig = {
            let mut edge = Map::new();
            edge.insert("contact".into(), b.clone());
            edge.insert("year".into(), num(year));
            edge.insert("roll".into(), json!(self.roll_of(node)));
            cache::edge_signature(&Value::Object(edge), self.signer(), Some(cache::Founding { state: founding, entries: &founding.entries() }))
        };
        let stored = self.stored.borrow().clone();
        if let Some(out) = stored.as_ref().and_then(|f| cache::kept(&f(&store_key, "event"), &sig).and_then(|x| x.get("out")).cloned()) {
            evolve::count("cache hit: event");
            let mut lap = evolve::Lap::new();
            let ev = Rc::new(event_from(&cache::revive(&out), year)?);
            lap.at("cache: revive event");
            self.event_cache.borrow_mut().insert(key, ev.clone());
            return Ok(Some(ev));
        }
        let own_key = format!("event|{}|{}", store_key, sig);
        if self.resolve.is_none() {
            if let Some(out) = self.own_kept::<Value>(&own_key) {
                evolve::count("own hit: donor event");
                let ev = Rc::new(event_from(&out, year)?);
                self.event_cache.borrow_mut().insert(key, ev.clone());
                return Ok(Some(ev));
            }
        }
        evolve::count("cache miss: event");
        if std::env::var("ANDAH_CACHE_DEBUG").is_ok() { eprintln!("event miss {} sig {} stored {:?}", store_key, sig, stored.as_ref().map(|f| f(&store_key, "event").map(|v| crate::js::stringify(&v).chars().take(120).collect::<String>()))); }
        let from = b.get("fromId").map(|v| v.js_str()).unwrap_or_else(|| "undefined".into());
        let want = format!("{}@{}", from, yr(year));
        if self.resolving.borrow().contains(&want) { return Ok(None); }
        self.resolving.borrow_mut().insert(want.clone());
        let donor: Option<Rc<PState>> = (|| -> Result<Option<Rc<PState>>, String> {
            if self.by_id.contains_key(&from) { self.lineage_at_year(&from, year) }
            else if let Some(r) = &self.resolve { r(&from, year) } else { Ok(None) }
        })().unwrap_or(None);
        self.resolving.borrow_mut().remove(&want);
        let mut out = Event { year, loans: vec![], areal: vec![], areal_syntax: None };
        if let Some(d) = &donor {
            let mut rng = rng!(self.seed(), self.roll_of(node), format!("contact:{}", b.get("id").map(|v| v.js_str()).unwrap_or_else(|| "undefined".into())));
            let mut dated = b.as_object().cloned().unwrap_or_default();
            dated.insert("year".into(), num(year));
            let dated = Value::Object(dated);
            let d_entries = d.entries();
            let d_inv = d.inventory();
            let dstate = CState::new(&d_entries, &d_inv, d.pt(), None);
            let f_entries = founding.entries();
            let f_inv = founding.inventory();
            let kind = tn(b.get("kind")).map(|k| k.js_str()).unwrap_or_else(|| "loan".into());
            if kind == "areal" && !truthy(b.get("wordsOnly")) {
                let fstate = CState::new(&f_entries, &f_inv, founding.pt(), None);
                out.areal = areal_features(&dstate, &fstate).into_iter().map(|f| {
                    let mut m = f.as_object().cloned().unwrap_or_default();
                    m.insert("from".into(), b.get("fromId").cloned().unwrap_or(Value::Null));
                    if b.get("fromId").is_none() { m.shift_remove("from"); }
                    m.insert("year".into(), num(year));
                    Value::Object(m)
                }).collect();
            }
            if let Some(sx) = d.syntax().filter(|_| !truthy(b.get("wordsOnly"))) {
                let dc = d.categories();
                let grammar = dc.as_ref().map(|dc| {
                    let arts = dc.get("articles");
                    let definite = nn(sget(arts, "definite")).cloned().unwrap_or(if truthy(dc.get("definite")) { json!("affix") } else { Value::Null });
                    let indefinite = nn(sget(arts, "indefinite")).cloned().unwrap_or(Value::Null);
                    json!({"definite": definite, "indefinite": indefinite, "evidential": evidential_state(dc.get("evidentials")),
                        "rep": truthy(sget(sget(dc.get("evidentials"), "terms"), "REP"))})
                }).unwrap_or(Value::Null);
                let mut m = Map::new();
                if let Some(f) = b.get("fromId") { m.insert("from".into(), f.clone()); }
                m.insert("year".into(), num(year));
                m.insert("donorSyntax".into(), sx);
                m.insert("strength".into(), nn(b.get("strength")).cloned().unwrap_or(json!(1)));
                m.insert("kind".into(), json!(kind));
                m.insert("donorGrammar".into(), grammar);
                out.areal_syntax = Some(Value::Object(m));
            }
            if !truthy(b.get("grammarOnly")) {
                let (inv, shape) = self.sounds_at(node, founding, year)?;
                let mut rec = CState::new(&f_entries, &inv, founding.pt(), shape);
                // the words arrive over generations (contact-time.js), each fitted to the sounds the borrower had by
                // then, and those that sound as its own word does are never noticed
                let to = b.get("curve").and_then(|c| numv(c.get("to"))).unwrap_or(year);
                let rules = match &self.life_cs_of(node)? { Some(c) => rules_of(c)?, None => vec![] };
                // (read again at every sound change: a word fitted to the sounds of a few years before brought back one just lost)
                let mut years: Vec<f64> = rules.iter().map(|r| r.year).filter(|&y| y > year && y <= to).collect();
                years.sort_by(|a, b| a.total_cmp(b));
                years.dedup();
                let mut later = vec![];
                for y in years { later.push((y, self.sounds_at(node, founding, y)?.0)); }
                rec.later = later.iter().map(|(y, i)| (*y, &**i)).collect();
                let loans = make_loans(&dstate, &rec, &dated, &mut rng);
                out.loans = learned::mark_learned(&time::drop_twins(loans, &f_entries, Some(&founding.pt()), &rules, &[])?, b);
            }
        }
        let had_donor = donor.is_some();
        let out = Rc::new(out);
        self.event_cache.borrow_mut().insert(key, out.clone());
        if had_donor { self.events_now.borrow_mut().insert(store_key, (sig, EventOut::Contact(out.clone()))); }
        if self.resolve.is_none() { self.own_put(own_key, &event_value(&out)); }
        Ok(Some(out))
    }

    /// Contact during a language's lifetime, up to a year (Infinity: all of it).
    pub fn life_loans_of(&self, node: &Value, up_to: f64) -> Result<Rc<Loans>, String> {
        let _sp = evolve::span("self life_loans_of");
        let id = self.id(node).to_string();
        let key = if up_to == f64::INFINITY { id.clone() } else { format!("{}@{}", id, yr(up_to)) };
        if let Some(l) = self.life_loans_cache.borrow().get(&key) { return Ok(l.clone()); }
        let cs = self.life_cs_of(node)?;
        let mut res = Loans::default();
        if let Some(cs) = &cs {
            let founding = self.founding_of(node)?;
            let lo = match self.parent(node) { Some(p) => self.born(p), None => self.born(node) };
            let (cfrom, cto) = (numv(cs.get("from")).unwrap_or(f64::NAN), numv(cs.get("to")).unwrap_or(f64::NAN));
            let midpoint = jsmath::round((cfrom + cto) / 2.0);
            let born = self.born(node);
            let year_of = |b: &Value| jsmath::max(born, numv(b.get("year")).unwrap_or(midpoint));
            let events: Vec<&Value> = self.lending().iter().filter(|b| b.get("toId").and_then(|v| v.as_str()) == Some(id.as_str())
                && numv(b.get("year")).map_or(true, |y| y >= lo && y <= cto) && year_of(b) <= up_to).collect();
            for b in events {
                let Some(ev) = self.contact_event(node, b, &founding, year_of(b))? else { continue };
                res.areal.extend(ev.areal.iter().cloned());
                if let Some(a) = &ev.areal_syntax { res.areal_syntax.push(a.clone()); }
                let existing: Vec<Entry> = founding.entries().iter().cloned().chain(res.loans.iter().cloned()).collect();
                let kept = learned::drop_already_borrowed(&ev.loans, &existing, b);
                // (and none the language took already from another contact in nearly the same shape)
                let kept = time::drop_twins(kept, &[], None, &[], &res.loans)?;
                res.loans.extend(kept);
            }
            let mut lap = evolve::Lap::new();
            let m = self.modern_of(node, cs, &founding, up_to)?;
            lap.at("modern words");
            res.loans.extend(m);
            let sp = self.species_of(node, cs, &founding, up_to, &res.loans)?;
            res.loans.extend(sp);
            lap.at("species");
            let fa = self.faith_of(node, cs, &founding, up_to)?;
            lap.at("faith");
            res.loans.extend(fa);
            let en = self.environment_of(node, &founding, &res.loans);
            res.loans.extend(en);
            let rl = self.relics_of(node, cs, up_to)?;
            res.loans.extend(rl);
        }
        let res = Rc::new(res);
        self.life_loans_cache.borrow_mut().insert(key, res.clone());
        Ok(res)
    }

    fn on_line_of(&self, lang_id: &str, id: &str) -> bool {
        if !self.by_id.contains_key(lang_id) { return false; }
        let line = {
            let c = self.line_cache.borrow().get(lang_id).cloned();
            match c {
                Some(l) => l,
                None => {
                    let mut line = HashSet::default();
                    let mut n = self.node(lang_id);
                    while let Some(x) = n {
                        let xid = self.id(x).to_string();
                        if line.contains(&xid) { break; }
                        line.insert(xid);
                        n = self.parent_id(x).and_then(|p| self.node(&p));
                    }
                    let l = Rc::new(line);
                    self.line_cache.borrow_mut().insert(lang_id.to_string(), l.clone());
                    l
                }
            }
        };
        line.contains(id)
    }

    fn pos_of(&self, id: &str) -> Option<Value> {
        let positions = self.inputs.environment.as_ref().and_then(|e| e.get("positions"))?;
        let mut x = Some(id.to_string());
        let mut n = 0;
        while let Some(cur) = x.filter(|c| !c.is_empty()) {
            if n >= 60 { break; }
            if let Some(p) = positions.get(&cur).filter(|p| truthy(Some(p))) { return Some(p.clone()); }
            x = self.node(&cur).and_then(|nd| s(nd.get("parentId")));
            n += 1;
        }
        None
    }
    fn trade_places(&self, t: &Trade) -> Rc<Vec<(String, Value)>> {
        if let Some(p) = self.places_cache.borrow().get(&t.line) { return p.clone(); }
        let mut list: Vec<(String, Value)> = self.inputs.environment.as_ref().and_then(|e| e.get("positions")).and_then(|p| p.as_object())
            .map(|o| js::object_key_order(o.keys().map(|k| k.as_str())).into_iter().filter(|id| t.test(id)).map(|k| (k.to_string(), o[k].clone())).collect()).unwrap_or_default();
        list.sort_by(|a, b| js::ord(js::locale_compare(&a.0, &b.0)));
        let l = Rc::new(list);
        self.places_cache.borrow_mut().insert(t.line, l.clone());
        l
    }
    fn is_lender(&self, id: &str) -> bool { TRADE_LANGS.iter().any(|t| t.test(id)) || self.births.iter().any(|b| self.on_line_of(b, id)) }

    fn trade_modern(&self, m: &Modern, now: &CState, node: &Value, open: f64) -> Result<Option<Entry>, String> {
        let _sp = evolve::span("self trade_modern");
        let nid = self.id(node);
        if self.is_lender(nid) { return Ok(None); }
        let mut r = rng!(self.seed(), self.roll_of(node), "modern-trade", m.gloss);
        let birth = self.inputs.lastnu.as_ref().and_then(|l| l.get("words")).and_then(|w| w.get(m.gloss)).and_then(|w| tn(w.get("from"))).map(|f| f.js_str());
        let trade_of = |id: &str| -> Option<Trade> {
            if let Some(b) = &birth { if id != "lastnu" && self.on_line_of(b, id) { return Some(birth_trade(m.year)); } }
            TRADE_LANGS.iter().find(|t| t.test(id) && m.year >= t.from && m.year < t.until).copied()
        };
        let since = |c: &Value| numv(c.get("from")).or_else(|| numv(c.get("year"))).unwrap_or(f64::INFINITY);
        let open_c = |c: &Value, y: f64| since(c) <= y && numv(c.get("until")).map_or(true, |u| u + 100.0 >= y);
        struct Ring { from: String, strength: f64, t: Trade, reach: f64, pull: f64 }
        let mut ring: Vec<Ring> = vec![];
        let str_of = |c: &Value| numv(c.get("strength")).unwrap_or(0.0);
        for c in self.borrowings.iter().filter(|c| c.get("toId").and_then(|v| v.as_str()) == Some(nid) && tn(c.get("fromId")).is_some() && open_c(c, m.year)) {
            let cf = c.get("fromId").unwrap().js_str();
            if let Some(t) = trade_of(&cf) { ring.push(Ring { from: cf.clone(), strength: str_of(c), t, reach: 1.0, pull: 0.0 }); }
            for c2 in &self.borrowings {
                let Some(f2) = tn(c2.get("fromId")).map(|v| v.js_str()) else { continue };
                if c2.get("toId").map(|v| v.js_str()).as_deref() == Some(cf.as_str()) && f2 != nid && open_c(c2, m.year) {
                    if let Some(t2) = trade_of(&f2) { ring.push(Ring { from: f2, strength: str_of(c2), t: t2, reach: 0.5, pull: 0.0 }); }
                }
            }
        }
        if let Some(here) = self.pos_of(nid) {
            let (hx, hy) = (numv(here.get("x")).unwrap_or(f64::NAN), numv(here.get("y")).unwrap_or(f64::NAN));
            for t in TRADE_LANGS.iter() {
                if m.year < t.from || m.year >= t.until { continue; }
                for (id, p) in self.trade_places(t).iter() {
                    let (px, py) = (numv(p.get("x")).unwrap_or(f64::NAN), numv(p.get("y")).unwrap_or(f64::NAN));
                    let reach = jsmath::exp(-jsmath::hypot2(px - hx, py - hy) / (TRADE_REACH * t.far.unwrap_or(1.0)));
                    if reach > 0.05 && id != nid && !self.on_line_of(id, nid) { ring.push(Ring { from: id.clone(), strength: 0.0, t: *t, reach: jsmath::min(1.0, reach), pull: 0.0 }); }
                }
            }
        }
        for x in ring.iter_mut() { x.pull = x.reach * x.t.rate(m.year) * (if m.year < LASTNU_FROM { 1.0 } else { x.t.late.unwrap_or(0.15) }); }
        ring.sort_by(|a, b| js::ord(js::or_cmp(b.pull - a.pull, || js::or_cmp(b.strength - a.strength, || js::locale_compare(&a.from, &b.from)))));
        let Some(met) = ring.first() else { return Ok(None) };
        if !r.bool(jsmath::sqrt(open) * met.pull) { return Ok(None); }
        let own = self.node(&met.from);
        // a donor is derived without its own foreign contact, whoever else in the world has asked for the word
        if own.is_none() && self.resolve.is_none() { return Ok(None); }
        let kept = if own.is_some() { &self.own_trade } else { &self.inputs.trade_words };
        let at = format!("{}@{}", met.from, yr(m.year));
        let words = match kept.get(&at) {
            Some(w) => w,
            None => {
                let donor: Option<Rc<PState>> = match own {
                    Some(dn) => Some(self.lineage_at(dn, m.year)?),
                    None => match &self.resolve { Some(rs) => rs(&met.from, m.year)?, None => None },
                };
                let Some(donor) = donor else { return Ok(None) };
                kept.put(at, m.year, &donor)
            }
        };
        let Some(Some(w)) = words.get(m.gloss) else { return Ok(None) };
        if now.entries.iter().any(|e| e.gloss == m.gloss && !e.retired()) { return Ok(None); }
        let form = adapt(&w.0, now, None);
        if form.is_empty() { return Ok(None); }
        let rank = 260.0 + jsmath::round(r.float(0.0, 120.0));
        let ipa = word_to_ipa(&form);
        let syl = syllabify(&form, &now.pt).len() as f64;
        let mut rest = Rest::new();
        rest.insert("wider".into(), json!(true));
        rest.insert("loan".into(), json!({"from": met.from, "borrowingId": "modern-trade", "kind": "loan", "strength": 1, "year": num(m.year), "label": "a trade language",
            "donorForm": w.1, "adapted": ipa != w.1}));
        rest.insert("modern".into(), json!({"year": num(m.year), "strategy": "loan", "analogue": m.analogue, "trade": met.from}));
        rest.insert("enteredAt".into(), num(m.year));
        let keys = ["form", "ipa", "gloss", "pos", "domain", "core", "rank", "zipf", "class", "syllables", "irregular", "derivedFrom", "wider", "id", "loan", "modern", "enteredAt"];
        Ok(Some(Entry::new(crate::types::EntryData {
            id: format!("modern:{}:trade", m.gloss), ipa, class: Some(crate::lexicon::roots::class_of(&form, "n")), form, gloss: m.gloss.into(), pos: "n".into(),
            domain: "modern".into(), core: false, rank, zipf: Some(0.0), syllables: Some(syl), shape: None, stress_index: None, irregular: false, derived_from: None,
            rest, key_order: KeyOrder(Some(keys.iter().map(|k| k.to_string()).collect::<Vec<_>>().into())),
        })))
    }

    /// The modern words (kept in Rust's own store: the trade languages lending them are derived for each).
    fn modern_of(&self, node: &Value, cs: &Value, founding: &Rc<PState>, up_to: f64) -> Result<Vec<Entry>, String> {
        let key = format!("modern|{}|{}", self.key_of(node), yr(up_to));
        if let Some(v) = self.own_kept(&key) { evolve::count("own hit: modern"); return Ok(v); }
        evolve::count("own miss: modern");
        let out = self.modern_fresh(node, cs, founding, up_to)?;
        self.own_put(key, &out);
        Ok(out)
    }

    fn modern_fresh(&self, node: &Value, cs: &Value, founding: &Rc<PState>, up_to: f64) -> Result<Vec<Entry>, String> {
        let _sp = evolve::span("self modern_of");
        let mut out: Vec<Entry> = vec![];
        let open = rng!(self.seed(), self.roll_of(node), "modern-openness").float(0.0, 1.0);
        let f_entries = founding.entries();
        let f_inv = founding.inventory();
        let pt = founding.pt();
        let born = self.born(node);
        let to = numv(cs.get("to")).unwrap_or(f64::NAN);
        let lastnu = self.inputs.lastnu.as_deref();
        for m in MODERN.iter() {
            let mut rng = rng!(self.seed(), self.roll_of(node), "modern", m.gloss);
            let now = CState { entries: f_entries.iter().chain(out.iter()).collect(), inventory: &f_inv, pt: pt.clone(), shape: None, later: vec![] };
            let origin = lastnu.and_then(|l| l.get("words")).and_then(|w| w.get(m.gloss)).and_then(|w| tn(w.get("from"))).map(|f| f.js_str());
            let is_origin = origin.as_deref().is_some_and(|o| self.on_line_of(o, self.id(node)));
            let mut push: Option<Entry> = None;
            if m.year > born && m.year <= to && m.year <= up_to {
                let t = if !is_origin { self.trade_modern(m, &now, node, open)? } else { None };
                if t.is_some() { push = t; }
                else { push = modern::coin_modern(m, &now, node.get("born"), &mut rng, &CoinOpts { open, lastnu, year: None, is_origin })?; }
            }
            if push.is_none() {
                let w = if is_origin { None } else { modern::internationalism(m, &now, node.get("born"), &mut rng, open, lastnu, to)? };
                if let Some(w) = w { if entered(&w).unwrap_or(f64::NAN) <= up_to { push = Some(w); } }
            }
            drop(now);
            if let Some(w) = push { out.push(w); }
        }
        Ok(out)
    }

    fn species_of(&self, node: &Value, cs: &Value, founding: &Rc<PState>, up_to: f64, already: &[Entry]) -> Result<Vec<Entry>, String> {
        let _sp = evolve::span("self species_of");
        // kept like contact (the lenders are other families, covered by the family's fingerprint); a full project's only
        let store_key = format!("species|{}|{}", self.key_of(node), yr(up_to));
        let sig = {
            let mut glosses: Vec<String> = already.iter().filter(|e| !e.retired() && !truthy(e.get("paradigm"))).map(|e| e.gloss.clone()).collect();
            glosses.sort_by(|a, b| js::cmp16(a, b));
            let mut edge = Map::new();
            edge.insert("species".into(), json!(true));
            edge.insert("upTo".into(), json!(yr(up_to)));
            if let Some(t) = cs.get("to") { edge.insert("to".into(), t.clone()); }
            if let Some(b) = node.get("born") { edge.insert("born".into(), b.clone()); }
            edge.insert("already".into(), json!(glosses));
            cache::edge_signature(&Value::Object(edge), self.signer(), Some(cache::Founding { state: founding, entries: &founding.entries() }))
        };
        if self.resolve.is_some() {
            let stored = self.stored.borrow().clone();
            if let Some(out) = stored.as_ref().and_then(|f| cache::kept(&f(&store_key, "event"), &sig).and_then(|x| x.get("out")).cloned()) {
                evolve::count("cache hit: species");
                return serde_json::from_value(cache::revive(&out)).map_err(|e| format!("stored species: {}", e));
            }
        }
        if self.resolve.is_some() { evolve::count("cache miss: species"); }
        let out = self.species_fresh(node, cs, founding, up_to, already)?;
        if self.resolve.is_some() { self.events_now.borrow_mut().insert(store_key, (sig, EventOut::Species(out.clone()))); }
        Ok(out)
    }

    fn species_fresh(&self, node: &Value, cs: &Value, founding: &Rc<PState>, up_to: f64, already: &[Entry]) -> Result<Vec<Entry>, String> {
        let mut out: Vec<Entry> = vec![];
        let f_entries = founding.entries();
        let mut has: HashSet<String> = f_entries.iter().chain(already.iter()).filter(|e| !e.retired() && !truthy(e.get("paradigm"))).map(|e| e.gloss.clone()).collect();
        let later: Vec<Value> = sget(self.cfg.get("species"), "later").and_then(|l| l.as_array()).cloned().unwrap_or_default();
        let born = self.born(node);
        let to = numv(cs.get("to")).unwrap_or(f64::NAN);
        let nid = self.id(node);
        for sp in &later {
            let gloss = sp.get("gloss").map(|g| g.js_str()).unwrap_or_else(|| "undefined".into());
            let y = numv(sp.get("year")).unwrap_or(f64::NAN);
            if has.contains(&gloss) || y <= born || y > to || y > up_to { continue; }
            let how = sp.get("how").and_then(|h| h.as_str());
            if how == Some("native") {
                if let Some(c) = sp.get("coiners").and_then(|c| c.as_array()).filter(|c| !c.is_empty()) { if !c.iter().any(|x| x.as_str() == Some(nid)) { continue; } }
            }
            let mut rng = rng!(self.seed(), self.roll_of(node), "species", gloss);
            let (inv, shape) = self.sounds_at(node, founding, y)?;
            let year = sp.get("year").cloned().unwrap_or(Value::Null);
            let mut w: Option<Entry> = None;
            if how != Some("native") {
                if let Some(rs) = &self.resolve {
                    for lender in sp.get("lenders").and_then(|l| l.as_array()).into_iter().flatten() {
                        let d = rs(&lender.js_str(), y)?;
                        let de = d.as_ref().map(|d| d.entries());
                        let now = CState::new(&f_entries, &inv, founding.pt(), shape);
                        w = species::borrow_species(sp, de.as_deref().map(|v| &v[..]), lender, &now, &mut rng, &year);
                        if w.is_some() { break; }
                    }
                }
            }
            if w.is_none() {
                let ph = Phon::of(inv.clone(), founding.pt(), founding.profile());
                w = species::coin_species(sp, &ph.view(), &mut rng, &year);
            }
            if let Some(w) = w { out.push(w); has.insert(gloss); }
        }
        Ok(out)
    }

    fn faith_of(&self, node: &Value, cs: &Value, founding: &Rc<PState>, up_to: f64) -> Result<Vec<Entry>, String> {
        let _sp = evolve::span("self faith_of");
        let faiths = self.inputs.faiths.as_deref();
        let nid = self.id(node);
        let to = numv(cs.get("to")).unwrap_or(f64::NAN);
        let born = self.born(node);
        // (faith, year)
        let mut f: Option<(String, Value)> = faiths.and_then(|fs| fs.get(nid)).filter(|f| truthy(Some(f)))
            .map(|f| (f.get("faith").map(|x| x.js_str()).unwrap_or_else(|| "undefined".into()), f.get("year").cloned().unwrap_or(Value::Null)));
        let own_raw = faiths.and_then(|fs| fs.get(nid)).filter(|f| truthy(Some(f)));
        let mut share = 1.0;
        let fy = |f: &Option<(String, Value)>| f.as_ref().map(|x| jsnum(&x.1));
        if f.is_none() || fy(&f).unwrap() > to || fy(&f).unwrap() > up_to {
            let own = own_raw.and_then(|o| o.get("faith")).cloned();
            let mut met: Vec<(String, f64)> = vec![];
            for m in self.inputs.contact.as_ref().and_then(|c| c.get("map")).and_then(|m| m.as_array()).into_iter().flatten() {
                if m.get("toId").and_then(|v| v.as_str()) != Some(nid) { continue; }
                let Some(df) = m.get("fromId").and_then(|fid| faiths.and_then(|fs| fs.get(fid.js_str()))).filter(|x| truthy(Some(x))) else { continue };
                if df.get("faith") == own.as_ref() && own.is_some() { continue; }
                let dname = df.get("faith").map(|x| x.js_str()).unwrap_or_else(|| "undefined".into());
                if own.is_none() && df.get("faith").is_none() { continue; }
                if faith::sacred(&dname).is_none() { continue; }
                let my = numv(m.get("year")).or_else(|| numv(m.get("from"))).unwrap_or(0.0);
                let year = jsmath::max(my, numv(df.get("year")).unwrap_or(f64::NAN));
                if year >= born && year <= to && year <= up_to { met.push((dname, year)); }
            }
            met.sort_by(|a, b| js::ord(js::or_cmp(a.1 - b.1, || js::locale_compare(&a.0, &b.0))));
            if let Some((name, year)) = met.into_iter().next() { f = Some((name, num(year))); share = faith::TRADE_SHARE; }
        }
        let Some((fname, fyear)) = f else { return Ok(vec![]) };
        let Some(sac) = faith::sacred(&fname) else { return Ok(vec![]) };
        let y = jsnum(&fyear);
        if y < born || y > to || y > up_to { return Ok(vec![]); }
        let mut id = Some(nid.to_string());
        let mut n = 0;
        while let Some(cur) = id.filter(|c| !c.is_empty()) {
            if n >= 60 { break; }
            if cur == sac.lang { return Ok(vec![]); }
            id = self.node(&cur).and_then(|x| s(x.get("parentId")));
            n += 1;
        }
        if founding.entries().iter().any(|e| sget(e.get("faith"), "name").and_then(|x| x.as_str()) == Some(fname.as_str())) { return Ok(vec![]); }
        let sacred: Option<Rc<PState>> = match self.node(sac.lang) {
            Some(sn) => Some(self.lineage_at(sn, sac.year)?),
            None => match &self.resolve { Some(r) => r(sac.lang, sac.year)?, None => None },
        };
        let se = sacred.as_ref().map(|s| s.entries());
        let (inv, shape) = self.sounds_at(node, founding, y)?;
        let f_entries = founding.entries();
        let now = CState::new(&f_entries, &inv, founding.pt(), shape);
        let seed = self.seed();
        let roll = self.roll_of(node);
        let words = faith::faith_loans(&fname, se.as_deref().map(|v| &v[..]), &now, &fyear, &|g: &str| rng!(seed, roll, "faith", g), share);
        // and its grammar (lexicon/holy-grammar.js): a believer people only, once its own language is written
        let gy = self.standardised_at.map(|s| jsmath::max(jsnum(&fyear), s));
        let Some(gy) = gy.filter(|g| !(share < 1.0 || *g > to || *g > up_to)) else { return Ok(words) };
        let (ginv, gshape) = self.sounds_at(node, founding, gy)?;
        let gnow = CState::new(&f_entries, &ginv, founding.pt(), gshape);
        let spar = sacred.as_ref().and_then(|s| s.paradigm());
        let srom = sacred.as_ref().and_then(|s| s.romanisation());
        let ssyn = sacred.as_ref().and_then(|s| s.syntax());
        let sac_view = sacred.as_ref().map(|s| holy_grammar::Sacred {
            lang_id: s.jv("langId").cloned(), entries: se.as_deref().map(|v| &v[..]).unwrap_or(&[]), paradigm: spar.as_deref(), pt: s.pt(),
            romanisation: srom.as_deref(), syntax: ssyn.as_ref(),
        });
        let rpar = founding.paradigm();
        let rsyn = founding.syntax();
        let g = holy_grammar::holy_grammar(&fname, sac_view.as_ref(), &gnow, rpar.as_deref(), rsyn.as_ref(), gy, words,
            &|k: &[&str]| { let mut parts: Vec<&dyn JsStr> = vec![&seed, &roll, &"holy-grammar"]; for x in k { parts.push(x); } derive_js(&parts) });
        self.holy_cache.borrow_mut().insert(nid.to_string(), g.constructions);
        let mut out = g.words;
        out.extend(g.loans);
        Ok(out)
    }

    /// A language's learned grammar as it stood in `year`: its own, and its ancestors' from before each split.
    fn learned_grammar_at(&self, node: &Value, year: f64) -> Value {
        let _sp = evolve::span("self learned_grammar_at");
        let mut out: Vec<Value> = vec![];
        let mut until = year;
        let me = self.id(node).to_string();
        let mut n = Some(node);
        let mut k = 0;
        let hc = self.holy_cache.borrow();
        while let Some(cur) = n {
            if k >= 60 { break; }
            let cid = self.id(cur);
            for c in hc.get(cid).map(|v| &v[..]).unwrap_or(&[]) {
                if numv(c.get("year")).unwrap_or(f64::NAN) <= until {
                    if cid == me { out.push(c.clone()); } else { let mut m = c.as_object().cloned().unwrap_or_default(); m.insert("inherited".into(), json!(cid)); out.push(Value::Object(m)); }
                }
            }
            until = jsmath::min(until, self.born(cur));
            n = self.parent(cur);
            k += 1;
        }
        out.sort_by(|a, b| js::ord(numv(a.get("year")).unwrap_or(f64::NAN) - numv(b.get("year")).unwrap_or(f64::NAN)));
        Value::Array(out)
    }

    /// The words the dead dialects and lost peoples whose land this language took left in it (lexicon/relics.js).
    /// Something kept in Rust's own store (kept while the whole world and this build of the engine are the ones it was
    /// made under: see World::stores_of), by key.
    fn own_kept<T: serde::de::DeserializeOwned>(&self, key: &str) -> Option<T> {
        let stored = self.stored.borrow().clone();
        let out = stored.as_ref().and_then(|f| f(key, "own"))?;
        serde_json::from_value(cache::revive(&out)).ok()
    }
    fn own_put<T: serde::Serialize>(&self, key: String, v: &T) {
        if self.stored.borrow().is_none() { return; }
        self.own_now.borrow_mut().insert(key, cache::compact(&serde_json::to_value(v).expect("own store")));
    }

    /// The dead dialects' words this language took up to `up_to`: each costs the dialect's whole life and this
    /// language's to the dialect's death, so they are kept in Rust's own store.
    fn relics_of(&self, node: &Value, cs: &Value, up_to: f64) -> Result<Vec<Entry>, String> {
        if self.relics_to.get(self.id(node)).is_none_or(|v| v.is_empty()) { return Ok(vec![]); }
        let key = format!("relic|{}|{}", self.key_of(node), yr(up_to));
        if let Some(v) = self.own_kept(&key) { evolve::count("own hit: relics"); return Ok(v); }
        evolve::count("own miss: relics");
        let out = self.relics_fresh(node, cs, up_to)?;
        self.own_put(key, &out);
        Ok(out)
    }

    fn relics_fresh(&self, node: &Value, cs: &Value, up_to: f64) -> Result<Vec<Entry>, String> {
        let _sp = evolve::span("self relics_of");
        let mut out = vec![];
        let nid = self.id(node);
        let Some(evs) = self.relics_to.get(nid).filter(|v| !v.is_empty()) else { return Ok(out) };
        let mut already: IndexSet<String> = IndexSet::default();
        for e in self.founding_of(node)?.entries().iter() {
            if truthy(sget(e.get("loan"), "relic")) && !e.retired() { already.insert(format!("{}|{}", e.gloss, e.pos)); }
        }
        let born = self.born(node);
        let to = numv(cs.get("to")).unwrap_or(f64::NAN);
        for ev in evs {
            if ev.year > up_to || ev.year < born || ev.year > to { continue; }
            let want = format!("{}@{}", ev.from_id, yr(ev.year));
            if self.resolving.borrow().contains(&want) { continue; }
            self.resolving.borrow_mut().insert(want.clone());
            let donor: Option<Rc<PState>> = (|| -> Result<Option<Rc<PState>>, String> {
                if self.by_id.contains_key(&ev.from_id) { self.lineage_at_year(&ev.from_id, ev.year) }
                else if let Some(r) = &self.resolve { r(&ev.from_id, ev.year) } else { Ok(None) }
            })().unwrap_or(None);
            self.resolving.borrow_mut().remove(&want);
            let Some(donor) = donor else { continue };
            let before = self.lineage_at(node, ev.year - 1.0)?;
            let shape = self.shape_of(&before);
            let (be, binv) = (before.entries(), before.inventory());
            let rec = CState::new(&be, &binv, before.pt(), shape);
            let got = relics::relic_loans(&donor.entries(), &rec, ev, &format!("{}|{}", self.seed(), self.roll_of(node)), &already);
            for e in &got { already.insert(format!("{}|{}", e.gloss, e.pos)); }
            out.extend(got);
        }
        Ok(out)
    }

    fn environment_of(&self, node: &Value, founding: &Rc<PState>, already: &[Entry]) -> Vec<Entry> {
        let _sp = evolve::span("self environment_of");
        let flags = self.inputs.environment.as_ref().and_then(|e| e.get("languages")).and_then(|l| l.get(self.id(node))).filter(|f| truthy(Some(f)));
        if flags.is_none() || self.parent_id(node).is_none() { return vec![]; }
        let entries: Vec<Entry> = founding.entries().iter().cloned().chain(already.iter().cloned()).collect();
        let ph = Phon::of(founding.inventory(), founding.pt(), founding.profile());
        let seed = self.seed();
        let roll = self.roll_of(node);
        env_words::coin_environment(flags, &entries, &ph.view(), &|g: &str| rng!(seed, roll, "environment", g), node.get("born").unwrap_or(&Value::Null))
    }

    // --- states -----------------------------------------------------------------------------------------------------
    /// One language part-way through its own lifetime.
    pub fn lineage_at(&self, node: &Value, year: f64) -> Result<Rc<PState>, String> {
        let _sp = evolve::span("self lineage_at");
        let cs = self.life_cs_of(node)?;
        let founding = self.founding_of(node)?;
        let Some(cs) = cs else { return Ok(founding) };
        if year <= self.born(node) { return Ok(founding); }
        if year >= numv(cs.get("to")).unwrap_or(f64::NAN) { return self.state_of(self.id(node)).map(|s| s.expect("node")); }
        let key = format!("{}@{}", self.id(node), yr(year));
        if let Some(s) = lately(&self.at_cache, &key) { return Ok(s); }
        let l = self.life_loans_of(node, year)?;
        let sp = self.spelling_opts(node, &cs, year)?;
        if std::env::var("ANDAH_TRACE").is_ok() { eprintln!("evolve lineage_at {} @{}", self.id(node), year); }
        let mut st = evolve(&founding, &truncate_change_set(&cs, year), EvOpts {
            settle_key: self.settle_key(node),
            orthography_frozen: sp.frozen, spellings_from: sp.from, spelling_reform: sp.reform,
            standardised_at: self.standardised_at,
            loans: l.loans.iter().filter(|e| entered(e).unwrap_or(f64::NEG_INFINITY) <= year).cloned().collect(),
            areal_features: Some(l.areal.iter().filter(|x| numv(x.get("year")).map_or(true, |y| y <= year)).cloned().collect()),
            syntax_rng: Some(rng!(self.seed(), self.roll_of(node), "syntax-lifetime")), predication_rng: Some(rng!(self.seed(), self.roll_of(node), "predication-lifetime")), area: self.cfg.get("areas").and_then(|a| a.get(self.id(node))).cloned(),
            areal_syntax: l.areal_syntax.iter().filter(|x| numv(x.get("year")).map_or(true, |y| y <= year)).cloned().collect(),
            ..Default::default()
        })?;
        st.set("langId", F::str(self.id(node)));
        st.set("parentId", match node.get("parentId") { Some(v) => F::j(v.clone()), None => F::Undef });
        st.set("node", F::j(node.clone()));
        st.set("rate", match cs.get("rate") { Some(v) => F::j(v.clone()), None => F::Undef });
        st.set("learnedGrammar", F::j(self.learned_grammar_at(node, year)));
        if let Some(won) = relics::relic_wins(&st.entries(), year) { st.set("entries", F::Entries(Rc::new(won))); }
        let st = Rc::new(st);
        keep_lately(&self.at_cache, key, &st);
        Ok(st)
    }

    pub fn state_of(&self, lang_id: &str) -> Result<Option<Rc<PState>>, String> {
        let _sp = evolve::span("self state_of");
        if let Some(s) = lately(&self.cache, lang_id) { return Ok(Some(s)); }
        let Some(node) = self.node(lang_id) else { return Ok(None) };
        let founding = self.founding_of(node)?;
        let cs = self.life_cs_of(node)?;
        let mut state: PState;
        match &cs {
            Some(cs) => {
                let l = self.life_loans_of(node, f64::INFINITY)?;
                let sp = self.spelling_opts(node, cs, f64::INFINITY)?;
                let present = matches!(self.present_year(), Some(p) if numv(cs.get("to")).unwrap_or(f64::NAN) >= p);
                if std::env::var("ANDAH_TRACE").is_ok() { eprintln!("evolve state_of {}", lang_id); }
                let life = evolve(&founding, cs, EvOpts {
                    settle_key: self.settle_key(node),
                    present, orthography_frozen: sp.frozen, spellings_from: sp.from, spelling_reform: sp.reform, standardised_at: self.standardised_at,
                    loans: l.loans.clone(), areal_features: Some(l.areal.clone()),
                    syntax_rng: Some(rng!(self.seed(), self.roll_of(node), "syntax-lifetime")), predication_rng: Some(rng!(self.seed(), self.roll_of(node), "predication-lifetime")), area: self.cfg.get("areas").and_then(|a| a.get(self.id(node))).cloned(), areal_syntax: l.areal_syntax.clone(),
                    ..Default::default()
                })?;
                state = life;
                state.set("langId", F::str(lang_id));
                state.set("parentId", match node.get("parentId") { Some(v) => F::j(v.clone()), None => F::Undef });
                state.set("isProto", F::bool(self.parent_id(node).is_none()));
                state.set("changeSet", F::J(cs.clone()));
                state.set("founding", F::State(founding.clone()));
                state.set("stillSpoken", F::bool(nn(node.get("died")).is_none() && !truthy(node.get("diverged"))));
            }
            None => {
                state = (*founding).clone();
                state.set("changeSet", F::null());
                state.set("founding", F::State(founding.clone()));
            }
        }
        let end = cs.as_ref().and_then(|c| numv(c.get("to"))).unwrap_or(self.born(node));
        state = apply_locks(state, node.get("locks").and_then(|l| l.as_object()), lang_id, end);
        // the dead dialects' forms that took a word's place, on the language as made (lexicon/relics.js)
        if let Some(won) = relics::relic_wins(&state.entries(), end) { state.set("entries", F::Entries(Rc::new(won))); }
        state.set("node", F::j(node.clone()));
        state.set("rate", match cs.as_ref().and_then(|c| nn(c.get("rate"))) { Some(r) => F::j(r.clone()), None => F::num(self.rate_of_node(node)) });
        state.set("warning", match &cs { Some(c) => rate_warning(c).map(|w| F::str(&w)).unwrap_or(F::null()), None => F::null() });
        let ov = sget(self.sidecar.get("nodes"), &self.key_of(node)).filter(|v| !v.is_null()).or_else(|| sget(self.sidecar.get("nodes"), lang_id)).cloned();
        apply_overrides(&mut state, ov.as_ref());
        // the written grammar it took from a holy language, and its mother before it (lexicon/holy-grammar.js)
        state.set("learnedGrammar", F::j(self.learned_grammar_at(node, end)));
        let st = Rc::new(state);
        keep_lately(&self.cache, lang_id.to_string(), &st);
        Ok(Some(st))
    }

    /// The lineage containing `lang_id` as it stood in `year`: before its birth, an ancestor.
    pub fn lineage_at_year(&self, lang_id: &str, year: f64) -> Result<Option<Rc<PState>>, String> {
        let Some(mut n) = self.node(lang_id) else { return Ok(None) };
        while year < self.born(n) {
            match self.parent(n) { Some(p) if self.parent_id(n).is_some() => n = p, _ => break }
        }
        self.lineage_at(n, year).map(Some)
    }

    pub fn change_set_of(&self, id: &str) -> Option<Rc<Value>> {
        let key = match self.node(id) { Some(n) => self.key_of(n), None => id.to_string() };
        self.change_sets.borrow().get(&key).cloned()
    }
    pub fn targets(&self, id: &str) -> Result<Option<Rc<Map<String, Value>>>, String> {
        match self.node(id) { Some(n) => self.targets_of(n).map(Some), None => Ok(None) }
    }

    /// Hand the project a run's stores (`cachedEdges`/`cachedEvents`), before anything is derived.
    /// The relics worked out afresh, `{ key: { sig, out } }`, sounds stored short (data/cache/relics/<family>.json).
    /// What this run put in Rust's own store, `{ key: value }`, sounds stored short.
    pub fn generated_own(&self) -> Map<String, Value> { self.own_now.borrow().iter().map(|(k, v)| (k.clone(), v.clone())).collect() }
    pub fn use_stores(&self, stored: Option<cache::Stored>) { *self.stored.borrow_mut() = stored; }
    /// Look for a sound change among those other worlds of the same chart made too, and note the ones made here for them.
    pub fn share_edges(&self, shared: SharedEdges) { *self.shared_edges.borrow_mut() = Some(shared); }
    pub fn take_fresh_edges(&self) -> Vec<(String, Value)> { std::mem::take(&mut *self.fresh_edges.borrow_mut()) }
    /// `generatedEdges()`: the sound changes made afresh, `{ key: { sig, cs } }`.
    pub fn generated_edges(&self) -> Value { Value::Object(self.generated_now.borrow().iter().map(|(k, v)| (k.clone(), v.clone())).collect()) }
    /// `generatedEvents()`: the contact and species worked out afresh, `{ key: { sig, out } }`, sounds stored short.
    pub fn generated_events(&self) -> Value {
        Value::Object(self.events_now.borrow().iter().map(|(k, (sig, out))| {
            let out = match out {
                EventOut::Contact(e) => event_value(e),
                EventOut::Species(w) => serde_json::to_value(w).expect("species"),
            };
            (k.clone(), json!({"sig": sig, "out": cache::compact(&out)}))
        }).collect())
    }
}

/// A contact event as the stores keep it.
fn event_value(e: &Event) -> Value {
    let mut m = Map::new();
    m.insert("year".into(), num(e.year));
    m.insert("loans".into(), serde_json::to_value(&e.loans).expect("loans"));
    m.insert("areal".into(), Value::Array(e.areal.clone()));
    m.insert("arealSyntax".into(), e.areal_syntax.clone().unwrap_or(Value::Null));
    Value::Object(m)
}
fn event_from(out: &Value, year: f64) -> Result<Event, String> {
    Ok(Event {
        year: numv(out.get("year")).unwrap_or(year),
        loans: serde_json::from_value(out.get("loans").cloned().unwrap_or(json!([]))).map_err(|e| format!("stored loans: {}", e))?,
        areal: out.get("areal").and_then(|a| a.as_array()).cloned().unwrap_or_default(),
        areal_syntax: nn(out.get("arealSyntax")).cloned(),
    })
}

/// `+x` as a comparison reads it (null 0, undefined NaN).
fn jsnum(v: &Value) -> f64 { if v.is_null() { 0.0 } else { v.as_f64().unwrap_or(f64::NAN) } }
fn entered(e: &Entry) -> Option<f64> { nn(e.get("enteredAt")).map(|v| v.as_f64().unwrap_or(f64::NAN)) }
