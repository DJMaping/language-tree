//! The shapes the engine passes around, as serde structs. Derived from what js/engine actually builds (features.js,
//! project.js evolve()/stateOf(), lexicon/roots.js, soundchange/rule.js), measured on built languages.
//!
//! Conventions (see README):
//! - Every JS number is `f64` (ranks and counts too): integer-valued ones print without ".0" through
//!   [`crate::js::stringify`], which is how all JSON must be written.
//! - Field order is the order the JS builds the object in; serialization follows it.
//! - A key that is sometimes absent is `Option` + `skip_serializing_if`; a key that is present but null is `Option`
//!   without skip; one that can be either is `Option<Option<T>>` with `js::absent_null` (Entry.class). Keys whose position or shape varies go to a `rest` map (flattened, insertion-ordered).
//! - A JS `Map` is an `IndexMap` written as `[[key, value], ...]` (`[...map]`, the parity exporters' convention,
//!   scripts/engine-parity/plain.mjs). Functions on JS objects (romanisation.spell, affix.gloss) are not data and
//!   are not carried.
//! - A number JSON.stringify wrote as null because it was NaN uses `js::nan_null`.
use crate::js::{absent_null, map_entries, nan_null};
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::Arc;

pub type Rest = IndexMap<String, Value>;

fn is_empty(m: &Rest) -> bool { m.is_empty() }

// ---------------------------------------------------------------------------------------------------------------
// Phonemes (features.js)
// ---------------------------------------------------------------------------------------------------------------

/// `'C'` or `'V'`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PhType { C, V }

/// A consonant's features, in DEFAULT_C's order.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ConsF {
    pub place: String,
    pub manner: String,
    pub voice: bool,
    pub lateral: bool,
    pub aspirated: bool,
    pub glottalised: bool,
    pub palatalised: bool,
    pub labialised: bool,
    pub long: bool,
    /// Keys a caller spread in beyond DEFAULT_C's (none in practice).
    #[serde(flatten, skip_serializing_if = "is_empty", default)]
    pub extra: Rest,
}

impl Default for ConsF {
    /// DEFAULT_C: a voiceless alveolar stop.
    fn default() -> Self {
        ConsF { place: "alveolar".into(), manner: "stop".into(), voice: false, lateral: false, aspirated: false, glottalised: false,
            palatalised: false, labialised: false, long: false, extra: Rest::new() }
    }
}

/// A vowel's features, in DEFAULT_V's order. Height 1 (close) .. 5 (open) and backness 1 (front) .. 3 (back) are
/// numbers and may be fractional after a relative delta; tone is null or 0..5; stress 0, 1 (primary), 2 (secondary).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VowF {
    pub height: f64,
    pub back: f64,
    pub round: bool,
    pub nasal: bool,
    pub long: bool,
    pub tone: Option<f64>,
    pub stress: f64,
    #[serde(flatten, skip_serializing_if = "is_empty", default)]
    pub extra: Rest,
}

impl Default for VowF {
    /// DEFAULT_V: an open central unrounded vowel.
    fn default() -> Self { VowF { height: 5.0, back: 2.0, round: false, nasal: false, long: false, tone: None, stress: 0.0, extra: Rest::new() } }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Features { C(ConsF), V(VowF) }

/// A phoneme: `{id, ipa, type, f}`, frozen in JS. `id` is always the IPA.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Phoneme {
    pub id: String,
    pub ipa: String,
    #[serde(rename = "type")]
    pub kind: PhType,
    pub f: Features,
    /// Set by inventory inference on a few phonemes (an unfrozen copy).
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub inferred: Option<bool>,
}

/// Phonemes are shared, never changed (JS freezes them): words hold `Arc`s.
pub type Ph = Arc<Phoneme>;

impl Phoneme {
    pub fn is_vowel(&self) -> bool { self.kind == PhType::V }
    pub fn is_consonant(&self) -> bool { self.kind == PhType::C }
    pub fn cons(&self) -> Option<&ConsF> { if let Features::C(c) = &self.f { Some(c) } else { None } }
    pub fn vow(&self) -> Option<&VowF> { if let Features::V(v) = &self.f { Some(v) } else { None } }
}

/// A word: a sequence of phonemes.
pub type Word = Vec<Ph>;

// ---------------------------------------------------------------------------------------------------------------
// Inventory and phonotactics
// ---------------------------------------------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Inventory {
    pub consonants: Vec<Ph>,
    pub vowels: Vec<Ph>,
    /// ipa -> occurrences in the lexicon (a JS Map). Absent on some hand-built inventories.
    #[serde(default, skip_serializing_if = "Option::is_none", with = "crate::js::opt_map_entries")]
    pub counts: Option<IndexMap<String, f64>>,
    #[serde(flatten, skip_serializing_if = "is_empty", default)]
    pub rest: Rest,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Onset {
    pub max: f64,
    pub sonority_min_distance: f64,
    pub licensed_exceptions: Vec<String>,
    pub forbidden: Vec<Value>,
    pub repair: String,
    #[serde(flatten, skip_serializing_if = "is_empty", default)]
    pub rest: Rest,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Nucleus {
    pub diphthongs: Vec<String>,
    pub long_vowels: bool,
    #[serde(flatten, skip_serializing_if = "is_empty", default)]
    pub rest: Rest,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Coda {
    pub max: f64,
    pub allowed: Vec<String>,
    pub licensed_exceptions: Vec<String>,
    #[serde(flatten, skip_serializing_if = "is_empty", default)]
    pub rest: Rest,
}

/// phonology/phonotactics.js buildPhonotactics.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Phonotactics {
    pub syllable: String,
    pub onset: Onset,
    pub nucleus: Nucleus,
    pub coda: Coda,
    pub syllabification: String,
    /// `{rule, label, note}` (open: stress/stress.js)
    pub stress: Value,
    pub open_syllable_rate: f64,
    pub notes: Vec<String>,
    #[serde(flatten, skip_serializing_if = "is_empty", default)]
    pub rest: Rest,
}

// ---------------------------------------------------------------------------------------------------------------
// The lexicon (lexicon/roots.js and everything after it)
// ---------------------------------------------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DerivedFrom {
    pub base: String,
    pub affix: String,
    #[serde(flatten, skip_serializing_if = "is_empty", default)]
    pub rest: Rest,
}

/// A lexical entry. The fixed part is what roots.js makes; everything later stages add (wider, retired,
/// retiredGloss, replacedBy, compoundOf, environment, loan, colexified, species, replaced, sameWordAs, ...) lands
/// in `rest` in the order it was added. Accessors below read the common ones.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub id: String,
    pub form: Word,
    pub ipa: String,
    pub gloss: String,
    pub pos: String,
    pub domain: String,
    pub core: bool,
    pub rank: f64,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub zipf: Option<f64>,
    /// absent, null, or the inflection class
    #[serde(default, skip_serializing_if = "Option::is_none", with = "absent_null")]
    pub class: Option<Option<String>>,
    pub syllables: f64,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub shape: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub stress_index: Option<f64>,
    pub irregular: bool,
    pub derived_from: Option<DerivedFrom>,
    #[serde(flatten, skip_serializing_if = "is_empty", default)]
    pub rest: Rest,
}

/// JS truthiness of a JSON value.
pub fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => { let f = n.as_f64().unwrap_or(0.0); f != 0.0 && !f.is_nan() }
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

impl Entry {
    pub fn get(&self, key: &str) -> Option<&Value> { self.rest.get(key) }
    /// `e.retired` (truthy).
    pub fn retired(&self) -> bool { truthy(self.rest.get("retired")) }
    /// `e.loan` (the loan record, if the word was borrowed).
    pub fn loan(&self) -> Option<&Value> { self.rest.get("loan").filter(|v| !v.is_null()) }
}

/// One step of a word's recorded history (soundchange/apply.js).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryStep {
    pub rule_id: String,
    pub stage_id: String,
    #[serde(with = "nan_null")]
    pub year: f64,
    pub label: String,
    pub category: Option<String>,
    pub from: String,
    pub to: String,
    pub applied: bool,
    #[serde(flatten, skip_serializing_if = "is_empty", default)]
    pub rest: Rest,
}

/// A word's derivation history (state.histories: entry id -> History).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct History {
    pub root_id: String,
    pub proto_form: String,
    pub proto_stage: String,
    pub steps: Vec<HistoryStep>,
    #[serde(flatten, skip_serializing_if = "is_empty", default)]
    pub rest: Rest,
}

// ---------------------------------------------------------------------------------------------------------------
// Sound changes (soundchange/rule.js, generate.js)
// ---------------------------------------------------------------------------------------------------------------

/// `A > B / env`. `a`, `b` and `env` are matcher/replacement objects whose shape rule.js reads key by key
/// (`{is}`, `{seq: [...]}`, `{set}`, `{delta}`, `{keep}`, `{assimilate}`, `{swap}`, `env.before/after`...): open.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Rule {
    pub id: String,
    #[serde(with = "nan_null")]
    pub year: f64,
    pub category: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub template: Option<String>,
    pub label: String,
    pub a: Value,
    pub b: Value,
    pub env: Value,
    pub probability: f64,
    pub conditions: Value,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub analogue: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub note: Option<String>,
    #[serde(flatten, skip_serializing_if = "is_empty", default)]
    pub rest: Rest,
}

/// The changes on one edge, in the order soundchange/generate.js writes them (`seed` is added after, by project.js).
/// A language state's `changeSet` comes by other paths too, in another key order, so `LangState` keeps it as a
/// `Value`; read it into this with `serde_json::from_value` where its fields are needed.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangeSet {
    pub child_id: String,
    pub parent_id: Option<String>,
    #[serde(with = "nan_null")]
    pub from: f64,
    #[serde(with = "nan_null")]
    pub to: f64,
    pub rate: f64,
    #[serde(default)] pub replacements: Vec<Value>,
    #[serde(default)] pub shifts: Vec<Value>,
    #[serde(default)] pub levellings: Vec<Value>,
    #[serde(default)] pub grammaticalisations: Vec<Value>,
    #[serde(default)] pub classifiers: Vec<Value>,
    #[serde(default)] pub pronouns: Vec<Value>,
    #[serde(default)] pub suppletions: Vec<Value>,
    #[serde(default)] pub articles: Vec<Value>,
    #[serde(default)] pub moods: Vec<Value>,
    #[serde(default)] pub evidentials: Vec<Value>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub interval: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub generated: Option<bool>,
    pub rules: Vec<Rule>,
    #[serde(flatten, skip_serializing_if = "is_empty", default)]
    pub rest: Rest,
}

// ---------------------------------------------------------------------------------------------------------------
// Morphology (morphology/paradigm.js and the stages that change it)
// ---------------------------------------------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Cell {
    pub form: Word,
    pub ipa: String,
    pub key: String,
    #[serde(flatten, skip_serializing_if = "is_empty", default)]
    pub rest: Rest,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InflectionClass {
    pub pos: String,
    pub exemplar_id: String,
    pub exemplar_gloss: String,
    pub exemplar_form: String,
    pub members: f64,
    pub base_cells: f64,
    pub irregular: bool,
    /// cell key ("PST.3SG") -> cell
    pub cells: IndexMap<String, Cell>,
    #[serde(flatten, skip_serializing_if = "is_empty", default)]
    pub rest: Rest,
}

/// `paradigm.categories`: type, alignment, gender(s), cases, numbers, tenses, persons, positions, agreement, and
/// the classifier / pronoun / article / mood / evidential systems.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Categories {
    #[serde(rename = "type")]
    pub kind: String,
    pub type_note: String,
    pub alignment: String,
    pub gender: String,
    pub genders: Vec<Value>,
    pub cases: Vec<String>,
    pub numbers: Vec<String>,
    pub tenses: Vec<String>,
    pub persons: Vec<String>,
    pub person_position: String,
    pub tense_position: String,
    pub agreement: String,
    pub noun_class_prefix: bool,
    #[serde(flatten, skip_serializing_if = "is_empty", default)]
    pub rest: Rest,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Paradigm {
    pub categories: Categories,
    /// class id ("v1", "n3", "vx2") -> class
    pub classes: IndexMap<String, InflectionClass>,
    #[serde(flatten, skip_serializing_if = "is_empty", default)]
    pub rest: Rest,
}

/// syntax/parameters.js: the word-order parameters and their dated changes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Syntax {
    pub order: String,
    pub head_final: bool,
    pub freedom: String,
    pub dominant: bool,
    pub negation: String,
    pub polar: String,
    pub adposition: String,
    pub genitive: String,
    pub relative: String,
    pub complementiser: String,
    pub auxiliary: String,
    pub comparative: String,
    pub question: String,
    pub manner: String,
    pub adjective: String,
    pub numeral: String,
    pub demonstrative: String,
    #[serde(flatten, skip_serializing_if = "is_empty", default)]
    pub rest: Rest,
}

// ---------------------------------------------------------------------------------------------------------------
// A language (project.stateOf)
// ---------------------------------------------------------------------------------------------------------------

/// What `project.stateOf(id)` returns, for a language with a lifetime (evolve()'s object, then stateOf's additions:
/// founding, stillSpoken, node, rate, warning... in `rest`). A proto without a lifetime is its founding state, a
/// different shape: read it as `Value` or into this with the missing fields defaulted.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LangState {
    pub lang_id: String,
    pub is_proto: bool,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub parent_id: Option<String>,
    pub inventory: Inventory,
    pub phonotactics: Phonotactics,
    /// `{map: Map, spell: fn, toneMark: Map, scheme}` (romanise.js): the functions are not data.
    pub romanisation: Value,
    pub phonemic_romanisation: Value,
    /// entry id -> spelling (a JS Map), or null.
    pub spellings: Value,
    pub orthography_frozen: bool,
    pub orthography_frozen_at: Option<f64>,
    pub spelling_reform: Value,
    /// phonology/profile.js: what the family's evidence looks like.
    pub profile: Value,
    /// `{key, label, from, to, gloss: fn, productivity, note?, position, form, ipa}`
    pub affixes: Vec<Value>,
    pub entries: Vec<Entry>,
    #[serde(with = "map_entries")]
    pub histories: IndexMap<String, History>,
    pub entries_replaced: f64,
    /// see [`ChangeSet`]; null for a proto
    pub change_set: Value,
    pub delta: Value,
    pub stats: Value,
    pub paradigm: Paradigm,
    pub erosion: Value,
    pub levellings: Vec<Value>,
    pub grammaticalisations: Vec<Value>,
    pub classifier_changes: Vec<Value>,
    pub pronoun_changes: Vec<Value>,
    pub suppletions: Vec<Value>,
    pub article_changes: Vec<Value>,
    pub mood_changes: Vec<Value>,
    pub evidential_changes: Vec<Value>,
    pub irregular_renewals: Value,
    pub entries_shifted: f64,
    pub syntax: Option<Syntax>,
    pub syntax_changes: Vec<Value>,
    pub loans_received: Vec<Value>,
    pub areal_features: Vec<Value>,
    #[serde(flatten, skip_serializing_if = "is_empty", default)]
    pub rest: Rest,
}
