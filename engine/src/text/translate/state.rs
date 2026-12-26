//! The language as the translator (and text/readback.js) reads it: built from a plain exported state
//! (`plain(stateInWorld(id))`, phonemes already decoded), with the per-state caches the JS keeps in WeakMaps
//! (SHAPES, COINED, REL_STRATEGY, COMP_STRATEGY; readback's INDEX).
use crate::lexicon::calendar::{month_names, Named, StateView};
use crate::morphology::grammaticalisation::GState;
use crate::morphology::type_measure::{subject_agreement, MState};
use crate::phonology::phonotactics::PtView;
use crate::phonology::romanise::{spell_entry, Romanisation};
use crate::text::sentence::SState;
use crate::types::{Entry, Paradigm, Ph, Syntax};
use crate::fx::IndexMap;
use serde::Deserialize;
use serde_json::Value;
use std::cell::{OnceCell, RefCell};
use crate::fx::HashMap;
use std::rc::Rc;

use super::v::Obj;

/// An affix's shape now: (position, segments).
pub type Shape = Option<(String, Vec<Ph>)>;

pub struct TState {
    pub lang_id: String,
    pub entries: Vec<Entry>,
    /// The same entries, shared (what `lookup` hands out).
    pub rc: Vec<Rc<Entry>>,
    /// The same entries as the JSON they were read from (readback's readings carry them whole).
    pub raw: Vec<Value>,
    /// gloss -> entry indices, in order (`state.entries.find((e) => e.gloss === g ...)`).
    pub by_gloss: HashMap<String, Vec<usize>>,
    pub id_index: HashMap<String, usize>,
    pub paradigm: Option<Paradigm>,
    /// `state.paradigm` as the JS object (null where none).
    pub paradigm_json: Value,
    pub syntax: Option<Syntax>,
    /// `state.syntax` as the JS object (null where none).
    pub syntax_json: Value,
    pub pt: PtView,
    pub rom: Romanisation,
    pub spellings: Option<IndexMap<String, String>>,
    pub shapes: RefCell<HashMap<String, Shape>>,
    pub coined: RefCell<HashMap<String, Option<Rc<Entry>>>>,
    pub rel_strategy: RefCell<Option<Obj>>,
    pub comp_strategy: RefCell<Option<Obj>>,
    pub months: OnceCell<Vec<Named>>,
    pub rich: OnceCell<bool>,
    /// readback's formIndex
    pub index: RefCell<Option<Rc<crate::text::readback::FormIndex>>>,
}

fn nn(v: Option<&Value>) -> Option<&Value> { v.filter(|x| !x.is_null()) }

impl TState {
    /// From a plain state (`{langId, entries, paradigm, syntax, phonotactics, romanisation, spellings}`: a Map as
    /// plain.mjs writes it, an array of [key, value] pairs).
    pub fn from_plain(v: &Value) -> TState {
        let table: Vec<Ph> = v.get("phonemes").map(|p| Vec::<Ph>::deserialize(p).unwrap_or_else(|e| panic!("phonemes: {e}"))).unwrap_or_default();
        // where the state carries its phonemes, a form is a list of indices into them: the words then share them, and a
        // language loads in a fraction of the time (its words' feature sets are most of its size)
        let mut raw: Vec<Value> = v["entries"].as_array().cloned().unwrap_or_default();
        let entries: Vec<Entry> = raw.iter_mut().map(|e| {
            let packed: Option<Vec<usize>> = e.get_mut("form").and_then(|f| f.as_array_mut()).filter(|f| f.first().is_some_and(|i| i.is_u64()))
                .map(|f| f.drain(..).map(|i| i.as_u64().unwrap() as usize).collect());
            let entry = Entry::deserialize(&*e).unwrap_or_else(|err| panic!("entry {}: {}", e["id"], err));
            let Some(form) = packed else { return entry };
            let mut data = entry.into_data();
            data.form = form.into_iter().map(|i| table[i].clone()).collect();
            Entry::new(data)
        }).collect();
        let mut by_gloss: HashMap<String, Vec<usize>> = HashMap::default();
        let mut id_index = HashMap::default();
        for (i, e) in entries.iter().enumerate() {
            by_gloss.entry(e.gloss.clone()).or_default().push(i);
            id_index.entry(e.id.clone()).or_insert(i);
        }
        let paradigm_json = nn(v.get("paradigm")).cloned().unwrap_or(Value::Null);
        let paradigm: Option<Paradigm> = if paradigm_json.is_null() { None } else { Some(serde_json::from_value(paradigm_json.clone()).unwrap_or_else(|e| panic!("paradigm: {}", e))) };
        let syntax_json = nn(v.get("syntax")).cloned().unwrap_or(Value::Null);
        let syntax: Option<Syntax> = if syntax_json.is_null() { None } else { Some(serde_json::from_value(syntax_json.clone()).unwrap_or_else(|e| panic!("syntax: {}", e))) };
        let spellings = nn(v.get("spellings")).and_then(|s| s.as_array()).map(|a| a.iter().map(|p| (p[0].as_str().unwrap_or("").to_string(), p[1].as_str().unwrap_or("").to_string())).collect());
        TState {
            lang_id: v["langId"].as_str().unwrap_or("").to_string(),
            rc: entries.iter().cloned().map(Rc::new).collect(),
            entries, raw, by_gloss, id_index, paradigm, paradigm_json, syntax, syntax_json,
            pt: PtView::from_value(v.get("phonotactics").unwrap_or(&Value::Null)),
            rom: Romanisation::from_value(&v["romanisation"]).expect("romanisation"),
            spellings,
            shapes: Default::default(), coined: Default::default(), rel_strategy: Default::default(), comp_strategy: Default::default(),
            months: OnceCell::new(), rich: OnceCell::new(), index: Default::default(),
        }
    }
    /// Entry `i` as its JSON. A packed state keeps its words' sounds only in `entries`.
    pub fn json(&self, i: usize) -> Value {
        let mut j = self.raw[i].clone();
        if j["form"].as_array().is_some_and(|f| f.is_empty()) { j["form"] = serde_json::to_value(&self.entries[i].form).expect("form"); }
        j
    }
    /// `state.paradigm?.categories` (None where null or absent)
    pub fn cats(&self) -> Option<&Value> { nn(self.paradigm_json.get("categories")) }
    /// `state.paradigm?.categories?.[k]`
    pub fn cat(&self, k: &str) -> Option<&Value> { self.cats().and_then(|c| nn(c.get(k))) }
    /// `state.syntax?.[k]` as a string
    pub fn syn(&self, k: &str) -> Option<&str> { self.syntax_json.get(k).and_then(|x| x.as_str()) }
    pub fn syntax_opt(&self) -> Option<&Value> { nn(Some(&self.syntax_json)) }
    pub fn sstate(&self) -> SState<'_> { SState { paradigm: self.paradigm.as_ref(), entries: &self.entries, phonotactics: Some(&self.pt), romanisation: &self.rom, syntax: self.syntax.as_ref() } }
    pub fn gstate(&self) -> GState<'_> {
        GState { lang_id: &self.lang_id, entries: &self.entries, paradigm: self.paradigm.as_ref(), categories: self.cats(), phonotactics: Some(&self.pt), syntax: self.syntax_opt() }
    }
    pub fn months(&self) -> &Vec<Named> {
        self.months.get_or_init(|| {
            let sv = StateView { entries: &self.entries, pt: self.pt.clone(), romanisation: self.rom.clone(),
                adjective: self.syntax.as_ref().map(|s| s.adjective.clone()), genitive: self.syntax.as_ref().map(|s| s.genitive.clone()) };
            month_names(&sv)
        })
    }
    /// `subjectAgreement(state).rich`
    pub fn rich(&self) -> bool { *self.rich.get_or_init(|| subject_agreement(&MState { paradigm: self.paradigm.as_ref(), entries: &self.entries, syntax: self.syntax.as_ref() }).rich) }
    /// `spellEntry(state, e)`
    pub fn spell_entry(&self, e: &Entry) -> String { spell_entry(self.spellings.as_ref(), &self.rom, &e.id, &e.form) }
    pub fn spell(&self, f: &[Ph]) -> String { self.rom.spell(f) }
    /// `state.paradigm?.classes` as JSON
    pub fn classes_json(&self) -> Option<&serde_json::Map<String, Value>> { self.paradigm_json.get("classes").and_then(|c| c.as_object()) }
}
