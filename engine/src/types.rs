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
use crate::js::{absent_null, map_entries, nan_null, present, KeyOrder};
use crate::fx::IndexMap;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::Arc;

/// The keys of an object beyond its fixed fields, in insertion order. Shared copy-on-write: cloning an entry (which
/// the lexicon passes do for every word on every edge) copies a pointer; the first change copies the map.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rest(Arc<IndexMap<String, Value>>);

impl Rest {
    pub fn new() -> Rest { Rest::default() }
    /// A handful of keys at most: read in order, no hash.
    #[inline]
    pub fn get(&self, key: &str) -> Option<&Value> {
        if self.0.len() > 24 { return self.0.get(key); }
        self.0.iter().find(|(k, _)| k.as_str() == key).map(|(_, v)| v)
    }
}
impl std::ops::Deref for Rest {
    type Target = IndexMap<String, Value>;
    fn deref(&self) -> &IndexMap<String, Value> { &self.0 }
}
impl std::ops::DerefMut for Rest {
    fn deref_mut(&mut self) -> &mut IndexMap<String, Value> { Arc::make_mut(&mut self.0) }
}
impl From<IndexMap<String, Value>> for Rest {
    fn from(m: IndexMap<String, Value>) -> Rest { Rest(Arc::new(m)) }
}
impl FromIterator<(String, Value)> for Rest {
    fn from_iter<I: IntoIterator<Item = (String, Value)>>(it: I) -> Rest { Rest(Arc::new(it.into_iter().collect())) }
}
impl<'a> IntoIterator for &'a Rest {
    type Item = (&'a String, &'a Value);
    type IntoIter = indexmap::map::Iter<'a, String, Value>;
    fn into_iter(self) -> Self::IntoIter { self.0.iter() }
}
impl IntoIterator for Rest {
    type Item = (String, Value);
    type IntoIter = indexmap::map::IntoIter<String, Value>;
    fn into_iter(self) -> Self::IntoIter { Arc::unwrap_or_clone(self.0).into_iter() }
}
impl Serialize for Rest {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> { self.0.serialize(s) }
}
impl<'de> Deserialize<'de> for Rest {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Rest, D::Error> { Ok(Rest(Arc::new(IndexMap::deserialize(d)?))) }
}

fn is_empty(m: &Rest) -> bool { m.is_empty() }

/// Serialize and Deserialize for a struct derived with `remote = "Self"` and a `key_order: KeyOrder` field: read
/// the keys' order with the value, and write them back in it.
macro_rules! keyed_serde {
    ($t:ident, $fields:expr) => {
        impl Serialize for $t {
            fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
                if self.key_order.0.is_none() { return $t::serialize(self, s); }
                let v = $t::serialize(self, serde_json::value::Serializer).map_err(serde::ser::Error::custom)?;
                self.key_order.apply(v).serialize(s)
            }
        }
        impl<'de> Deserialize<'de> for $t {
            fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
                let m = serde_json::Map::<String, Value>::deserialize(d)?;
                let order = KeyOrder::of(m.keys(), $fields);
                let mut x = $t::deserialize(Value::Object(m)).map_err(serde::de::Error::custom)?;
                x.key_order = order;
                Ok(x)
            }
        }
    };
}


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

/// (Lastnu's lists `forbidden` and `repair` first: `key_order`.)
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", remote = "Self")]
pub struct Onset {
    pub max: f64,
    pub sonority_min_distance: f64,
    pub licensed_exceptions: Vec<String>,
    pub forbidden: Vec<Value>,
    pub repair: String,
    #[serde(flatten, skip_serializing_if = "is_empty", default)]
    pub rest: Rest,
    #[serde(skip)]
    pub key_order: KeyOrder,
}
keyed_serde!(Onset, &["max", "sonorityMinDistance", "licensedExceptions", "forbidden", "repair"]);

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
///
/// `syllables` is absent on Lastnu's built entries (None, and not written), which also list their keys in another
/// order: `key_order` keeps it, so they are written back as read (see [`KeyOrder`]).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", remote = "Self")]
pub struct EntryData {
    pub id: String,
    #[serde(serialize_with = "crate::project::cache::word")]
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
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub syllables: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub shape: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub stress_index: Option<f64>,
    pub irregular: bool,
    pub derived_from: Option<DerivedFrom>,
    #[serde(flatten, skip_serializing_if = "is_empty", default)]
    pub rest: Rest,
    /// The key order it was read in, where that is not the order above (Lastnu's).
    #[serde(skip)]
    pub key_order: KeyOrder,
}

keyed_serde!(EntryData, &["id", "form", "ipa", "gloss", "pos", "domain", "core", "rank", "zipf", "class", "syllables", "shape", "stressIndex",
    "irregular", "derivedFrom"]);

/// A lexical entry ([`EntryData`]), shared copy-on-write: every pass over the lexicon copies every word, and most
/// words it leaves alone, so a copy is a pointer and only the first change to one copies its strings.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry(Arc<EntryData>);

impl Entry {
    pub fn new(data: EntryData) -> Entry { Entry(Arc::new(data)) }
    /// The entry's own data, to take apart (copied only if it is shared).
    pub fn into_data(self) -> EntryData { Arc::unwrap_or_clone(self.0) }
}
impl std::ops::Deref for Entry {
    type Target = EntryData;
    fn deref(&self) -> &EntryData { &self.0 }
}
impl std::ops::DerefMut for Entry {
    fn deref_mut(&mut self) -> &mut EntryData { Arc::make_mut(&mut self.0) }
}
impl Serialize for Entry {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> { Serialize::serialize(self.0.as_ref(), s) }
}
impl<'de> Deserialize<'de> for Entry {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Entry, D::Error> {
        Ok(Entry::new(<EntryData as Deserialize>::deserialize(d)?))
    }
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
    pub rule_id: Arc<str>,
    pub stage_id: Arc<str>,
    #[serde(with = "nan_null")]
    pub year: f64,
    pub label: Arc<str>,
    pub category: Option<Arc<str>>,
    pub from: Arc<str>,
    pub to: Arc<str>,
    pub applied: bool,
    #[serde(flatten, skip_serializing_if = "is_empty", default)]
    pub rest: Rest,
}

/// A history's steps. A daughter's word carries on its mother's list: a fork is two pointers, and what the daughter
/// adds goes in a list of its own on top of the shared one (a step is never changed once pushed), so forty edges down
/// a line no step has been copied.
#[derive(Clone, Debug, Default)]
pub struct Steps { base: Option<Arc<Steps>>, own: Arc<Vec<HistoryStep>>, len: usize }

impl Steps {
    pub fn push(&mut self, s: HistoryStep) {
        self.len += 1;
        if let Some(own) = Arc::get_mut(&mut self.own) { own.push(s); return; }
        let below = Steps { base: self.base.take(), own: std::mem::replace(&mut self.own, Arc::new(vec![s])), len: self.len - 1 };
        self.base = if below.own.is_empty() { below.base } else { Some(Arc::new(below)) };
    }
    pub fn len(&self) -> usize { self.len }
    pub fn is_empty(&self) -> bool { self.len == 0 }
    /// Oldest first.
    pub fn iter(&self) -> std::vec::IntoIter<&HistoryStep> {
        let mut lists: Vec<&Vec<HistoryStep>> = vec![&self.own];
        let mut at = &self.base;
        while let Some(b) = at { lists.push(&b.own); at = &b.base; }
        let mut out = Vec::with_capacity(self.len);
        for l in lists.into_iter().rev() { out.extend(l.iter()); }
        out.into_iter()
    }
    /// Every step, in no order that matters.
    pub fn each(&self, mut f: impl FnMut(&HistoryStep)) {
        let mut at = Some(self);
        while let Some(s) = at { for x in s.own.iter() { f(x); } at = s.base.as_deref(); }
    }
}
impl PartialEq for Steps {
    fn eq(&self, o: &Steps) -> bool { self.len == o.len && self.iter().eq(o.iter()) }
}
impl<'a> IntoIterator for &'a Steps {
    type Item = &'a HistoryStep;
    type IntoIter = std::vec::IntoIter<&'a HistoryStep>;
    fn into_iter(self) -> Self::IntoIter { self.iter() }
}
impl Serialize for Steps {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> { s.collect_seq(self.iter()) }
}
impl<'de> Deserialize<'de> for Steps {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Steps, D::Error> {
        let own = Vec::<HistoryStep>::deserialize(d)?;
        Ok(Steps { base: None, len: own.len(), own: Arc::new(own) })
    }
}

/// A word's derivation history (state.histories: entry id -> History).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct History {
    pub root_id: Arc<str>,
    pub proto_form: Arc<str>,
    pub proto_stage: Arc<str>,
    pub steps: Steps,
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
    // makeRule and generate.js always write template, analogue and note, null when unset: written as null, not dropped
    #[serde(default)]
    pub template: Option<String>,
    pub label: String,
    pub a: Value,
    pub b: Value,
    pub env: Value,
    pub probability: f64,
    pub conditions: Value,
    #[serde(default)]
    pub analogue: Option<String>,
    #[serde(default)]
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

/// A cell as paradigmFromEntries makes it, `{form, ipa, key}`. buildParadigms' cells have an `ending` first (in
/// `rest`, placed by `key_order`); Lastnu's have no `key`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self")]
pub struct Cell {
    #[serde(serialize_with = "crate::project::cache::word")]
    pub form: Word,
    pub ipa: String,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub key: Option<String>,
    #[serde(flatten, skip_serializing_if = "is_empty", default)]
    pub rest: Rest,
    #[serde(skip)]
    pub key_order: KeyOrder,
}
keyed_serde!(Cell, &["form", "ipa", "key"]);

/// Lastnu's classes have no `baseCells` or `irregular` and another key order (`key_order`). `exemplarId` is null
/// for a class new on an edge whose cells name no stem (paradigmFromEntries).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", remote = "Self")]
pub struct InflectionClass {
    pub pos: String,
    pub exemplar_id: Option<String>,
    pub exemplar_gloss: String,
    pub exemplar_form: String,
    pub members: f64,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub base_cells: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub irregular: Option<bool>,
    /// cell key ("PST.3SG") -> cell
    pub cells: IndexMap<String, Cell>,
    #[serde(flatten, skip_serializing_if = "is_empty", default)]
    pub rest: Rest,
    #[serde(skip)]
    pub key_order: KeyOrder,
}
keyed_serde!(InflectionClass, &["pos", "exemplarId", "exemplarGloss", "exemplarForm", "members", "baseCells", "irregular", "cells"]);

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
///
/// Lastnu (built once, never derived: js/lang-project.js) has no lifetime's changes: the keys an evolved language
/// has and it lacks are `Option`s (None = absent, not written; a key that can also be null is `Option<Option<_>>` or,
/// for a `Value`, `js::present`), and it lists its keys in another order, which `key_order` keeps.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", remote = "Self")]
pub struct LangState {
    pub lang_id: String,
    pub is_proto: bool,
    /// absent (a proto), null (Lastnu) or the parent
    #[serde(default, skip_serializing_if = "Option::is_none", with = "absent_null")]
    pub parent_id: Option<Option<String>>,
    pub inventory: Inventory,
    pub phonotactics: Phonotactics,
    /// `{map: Map, spell: fn, toneMark: Map, scheme}` (romanise.js): the functions are not data.
    pub romanisation: Value,
    pub phonemic_romanisation: Value,
    /// entry id -> spelling (a JS Map), or null.
    pub spellings: Value,
    pub orthography_frozen: bool,
    #[serde(default, skip_serializing_if = "Option::is_none", with = "absent_null")]
    pub orthography_frozen_at: Option<Option<f64>>,
    #[serde(default, skip_serializing_if = "Option::is_none", with = "present")]
    pub spelling_reform: Option<Value>,
    /// phonology/profile.js: what the family's evidence looks like.
    #[serde(default, skip_serializing_if = "Option::is_none", with = "present")]
    pub profile: Option<Value>,
    /// `{key, label, from, to, gloss: fn, productivity, note?, position, form, ipa}`
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub affixes: Option<Vec<Value>>,
    pub entries: Vec<Entry>,
    #[serde(with = "map_entries")]
    pub histories: IndexMap<String, History>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub entries_replaced: Option<f64>,
    /// see [`ChangeSet`]; null for a proto
    pub change_set: Value,
    #[serde(default, skip_serializing_if = "Option::is_none", with = "present")]
    pub delta: Option<Value>,
    pub stats: Value,
    pub paradigm: Paradigm,
    #[serde(default, skip_serializing_if = "Option::is_none", with = "present")]
    pub erosion: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub levellings: Option<Vec<Value>>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub grammaticalisations: Option<Vec<Value>>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub classifier_changes: Option<Vec<Value>>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub pronoun_changes: Option<Vec<Value>>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub suppletions: Option<Vec<Value>>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub article_changes: Option<Vec<Value>>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub mood_changes: Option<Vec<Value>>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub evidential_changes: Option<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Option::is_none", with = "present")]
    pub irregular_renewals: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub entries_shifted: Option<f64>,
    pub syntax: Option<Syntax>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub syntax_changes: Option<Vec<Value>>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub loans_received: Option<Vec<Value>>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub areal_features: Option<Vec<Value>>,
    #[serde(flatten, skip_serializing_if = "is_empty", default)]
    pub rest: Rest,
    /// The key order it was read in, where that is not the order above (Lastnu's).
    #[serde(skip)]
    pub key_order: KeyOrder,
}

keyed_serde!(LangState, &["langId", "isProto", "parentId", "inventory", "phonotactics", "romanisation", "phonemicRomanisation", "spellings",
    "orthographyFrozen", "orthographyFrozenAt", "spellingReform", "profile", "affixes", "entries", "histories", "entriesReplaced", "changeSet",
    "delta", "stats", "paradigm", "erosion", "levellings", "grammaticalisations", "classifierChanges", "pronounChanges", "suppletions",
    "articleChanges", "moodChanges", "evidentialChanges", "irregularRenewals", "entriesShifted", "syntax", "syntaxChanges", "loansReceived",
    "arealFeatures"]);
