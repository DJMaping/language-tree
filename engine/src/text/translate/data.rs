//! The translator's language-independent tables: translate.js's module-private tables (tables.json, written by
//! scripts/engine-parity/gen-translate-data.mjs from its source) and the engine's own (english.js, the concept list,
//! the modern words, the months).
use crate::lexicon::{calendar::ENGLISH_MONTHS, modern::MODERN, swadesh::concept_list};
use crate::text::english as ED;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

#[derive(Clone, Debug, Default)]
pub struct Prep { pub cases: Vec<String>, pub adp: Option<String>, pub motion_cases: Option<Vec<String>> }

macro_rules! sets {
    ($($f:ident = $n:literal),* $(,)?) => {
        pub struct Sets { $(pub $f: HashSet<String>),* }
        fn load_sets(t: &Value) -> Sets { Sets { $($f: set_of(t, $n)),* } }
    };
}
sets!(undone = "UNDONE", same_past = "SAME_PAST", two_objects = "TWO_OBJECTS", people_adjs = "PEOPLE_ADJS", motion = "MOTION", speech_to = "SPEECH_TO",
    time_words = "TIME_WORDS", time_nouns = "TIME_NOUNS", there_verbs = "THERE_VERBS", time_lead = "TIME_LEAD", cause_verbs = "CAUSE_VERBS", conj = "CONJ",
    subordinate = "SUBORDINATE", copular = "COPULAR", addressed = "ADDRESSED", comp_verbs = "COMP_VERBS", rel_words = "REL_WORDS", aux = "AUX", dets = "DETS",
    content_nouns = "CONTENT_NOUNS", tell_verbs = "TELL_VERBS", state_participles = "STATE_PARTICIPLES", pure_past = "PURE_PAST", name_leads = "NAME_LEADS",
    name_kinds = "NAME_KINDS", units = "UNITS", role_words = "ROLE_WORDS", people = "PEOPLE", people_domains = "PEOPLE_DOMAINS", same_plural = "SAME_PLURAL");

pub struct Eng {
    pub s: Sets,
    pub irr_verbs: HashMap<String, (String, String)>,
    pub irr_verbs_order: Vec<String>,
    pub irr_plurals: HashMap<String, String>,
    pub irr_plurals_order: Vec<String>,
    pub ordinals: HashMap<String, String>,
    pub pronouns: HashMap<String, (String, String, String)>,
    pub preps: HashMap<String, Prep>,
    pub preps_order: Vec<String>,
    pub link_words: HashMap<String, String>,
    pub wh: HashMap<String, String>,
    pub numbers: HashMap<String, String>,
    pub quant: HashMap<String, String>,
    pub interj: HashMap<String, String>,
    pub default_sense: HashMap<String, String>,
    pub synonyms: HashMap<String, String>,
    pub evidence_words: HashMap<String, String>,
    pub irr_degree: HashMap<String, (String, String)>,
    pub approx: HashMap<String, String>,
    pub person_of: HashMap<String, String>,
    pub short: HashMap<String, String>,
    pub teens: HashMap<String, usize>,
    pub tens: HashMap<String, usize>,
    pub ord_units: HashMap<String, usize>,
    pub ord_teens: HashMap<String, usize>,
    pub ord_tens: HashMap<String, usize>,
    pub senses: HashMap<String, String>,
    pub senses_list: Vec<(String, String)>,
    pub more_syn: HashMap<String, String>,
    pub verb_senses: HashMap<String, String>,
    pub noun_senses: HashMap<String, String>,
    pub adj_senses: HashMap<String, String>,
    pub concepts: Vec<(String, String)>,
    pub modern: Vec<String>,
    pub months: Vec<String>,
}

fn set_of(t: &Value, n: &str) -> HashSet<String> {
    t[n]["set"].as_array().unwrap_or_else(|| panic!("table {n}")).iter().map(|x| x.as_str().unwrap().to_string()).collect()
}
fn map_pairs(t: &Value, n: &str) -> Vec<(String, Value)> {
    t[n]["map"].as_array().unwrap_or_else(|| panic!("map {n}")).iter().map(|p| (p[0].as_str().unwrap().to_string(), p[1].clone())).collect()
}
fn str_map(t: &Value, n: &str) -> HashMap<String, String> { map_pairs(t, n).into_iter().map(|(k, v)| (k, v.as_str().unwrap_or("").to_string())).collect() }
fn num_map(t: &Value, n: &str) -> HashMap<String, usize> { map_pairs(t, n).into_iter().map(|(k, v)| (k, v.as_u64().unwrap() as usize)).collect() }
fn strs(v: &Value) -> Vec<String> { v.as_array().map(|a| a.iter().map(|x| x.as_str().unwrap_or("").to_string()).collect()).unwrap_or_default() }

static ENG: OnceLock<Eng> = OnceLock::new();
pub fn eng() -> &'static Eng { ENG.get_or_init(load) }

fn pairs_map(p: &[(&str, &str)]) -> HashMap<String, String> { p.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect() }

fn load() -> Eng {
    let t: Value = serde_json::from_str(include_str!("tables.json")).expect("tables.json");
    let t = &t;
    let pairs = map_pairs(t, "IRREGULAR_VERBS");
    let irr_verbs_order: Vec<String> = pairs.iter().map(|(k, _)| k.clone()).collect();
    let irr_verbs = pairs.iter().map(|(k, v)| (k.clone(), (v[0].as_str().unwrap().to_string(), v[1].as_str().unwrap().to_string()))).collect();
    let pp = map_pairs(t, "IRREGULAR_PLURALS");
    let irr_plurals_order = pp.iter().map(|(k, _)| k.clone()).collect();
    let irr_plurals = pp.iter().map(|(k, v)| (k.clone(), v.as_str().unwrap().to_string())).collect();
    let preps_pairs = map_pairs(t, "PREPS");
    let preps_order = preps_pairs.iter().map(|(k, _)| k.clone()).collect();
    let preps = preps_pairs.iter().map(|(k, v)| (k.clone(), Prep {
        cases: strs(&v["cases"]), adp: v["adp"].as_str().map(|s| s.to_string()),
        motion_cases: if v["motionCases"].is_array() { Some(strs(&v["motionCases"])) } else { None } })).collect();
    let pronouns = map_pairs(t, "PRONOUNS").into_iter().map(|(k, v)| (k, (v[0].as_str().unwrap().to_string(), v[1].as_str().unwrap().to_string(), v[2].as_str().unwrap().to_string()))).collect();
    let irr_degree = map_pairs(t, "IRREGULAR_DEGREE").into_iter().map(|(k, v)| (k, (v[0].as_str().unwrap().to_string(), v[1].as_str().unwrap().to_string()))).collect();
    let senses_list: Vec<(String, String)> = ED::SENSES.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
    Eng {
        s: load_sets(t), irr_verbs, irr_verbs_order, irr_plurals, irr_plurals_order, ordinals: str_map(t, "ORDINALS"), pronouns, preps, preps_order,
        link_words: str_map(t, "LINK_WORDS"), wh: str_map(t, "WH"), numbers: str_map(t, "NUMBERS"), quant: str_map(t, "QUANT"), interj: str_map(t, "INTERJ"),
        default_sense: str_map(t, "DEFAULT_SENSE"), synonyms: str_map(t, "SYNONYMS"), evidence_words: str_map(t, "EVIDENCE_WORDS"), irr_degree, approx: str_map(t, "APPROX"),
        person_of: str_map(t, "PERSON_OF"), short: str_map(t, "SHORT"), teens: num_map(t, "TEENS"), tens: num_map(t, "TENS"), ord_units: num_map(t, "ORD_UNITS"),
        ord_teens: num_map(t, "ORD_TEENS"), ord_tens: num_map(t, "ORD_TENS"),
        senses: senses_list.iter().cloned().collect(), senses_list,
        more_syn: pairs_map(ED::MORE_SYNONYMS), verb_senses: pairs_map(ED::VERB_SENSES), noun_senses: pairs_map(ED::NOUN_SENSES), adj_senses: pairs_map(ED::ADJ_SENSES),
        concepts: concept_list(5000.0).iter().map(|c| (c.gloss.to_string(), c.pos.to_string())).collect(),
        modern: MODERN.iter().map(|m| m.gloss.to_string()).collect(), months: ENGLISH_MONTHS.iter().map(|m| m.to_string()).collect(),
    }
}
