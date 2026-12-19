//! The structures the analysis builds and the renderer reads (translate.js's plain objects),
//! with the JSON names the JavaScript analysis writes, so its output can be read back.
use serde::{Deserialize, Deserializer, Serialize};

fn present<'de, D: Deserializer<'de>>(d: D) -> Result<bool, D::Error> { Option::<serde::de::IgnoredAny>::deserialize(d).map(|o| o.is_some()) }

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Pron { pub gloss: String, pub person: String, pub inclusive: bool }

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Pp { pub prep: String, pub np: Np }

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Np {
    pub det: Option<String>,
    pub num: Option<String>,
    pub quant: Option<String>,
    pub adjs: Vec<String>,
    pub head: Option<String>,
    pub pron: Option<Pron>,
    pub possessor: Option<Box<Np>>,
    pub plural: bool,
    pub and: Option<Box<Np>>,
    pub proper: Option<String>,
    pub dem: Option<String>,
    pub unknown: Option<String>,
    pub figure: Option<f64>,
    pub num_parts: Option<Vec<String>>,
    pub grouped: bool,
    pub year: Option<Vec<String>>,
    pub day: Option<Vec<String>>,
    pub month: Option<u32>,
    pub approx: Option<String>,
    pub quant_of: bool,
    pub rel: Option<Box<Rel>>,
    pub appos: Option<Box<Np>>,
    pub pp: Option<Box<Pp>>,
    pub score: Option<String>,
    pub label: Option<String>,
    pub and_link: Option<String>,
    pub how_many: bool,
    pub wh_det: Option<String>,
    pub rel_pronoun: bool,
    pub one_thing: bool,
    /// the phrase a question asks about (JS: the same object as clause.whNP)
    pub is_wh: bool,
    pub impersonal: bool,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RelMore { pub link: String, pub clause: Clause, pub gap: String }

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Rel {
    pub gap: String,
    pub prep: Option<String>,
    pub clause: Clause,
    pub word: String,
    pub human: Option<bool>,
    pub owned: Option<String>,
    pub more: Vec<RelMore>,
    pub restrictive: bool,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PredMore { pub link: String, pub adj: String }

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Pred { pub adj: Option<String>, pub np: Option<Np>, pub more: Vec<PredMore> }

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Obl { pub prep: String, pub np: Np, pub join: Option<String> }

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Clause {
    pub link: Option<String>,
    pub subject: Option<Np>,
    pub surface_subject: Option<Np>,
    pub object: Option<Np>,
    pub recipient: Option<Np>,
    pub predicate: Option<Pred>,
    pub obliques: Vec<Obl>,
    pub adverbs: Vec<String>,
    pub verb: Option<String>,
    pub verb_form: Option<String>,
    pub tense: String,
    pub neg: bool,
    pub question: bool,
    pub wh: Option<String>,
    pub imperative: bool,
    pub interjections: Vec<String>,
    pub complement: Option<String>,
    pub complement2: Option<String>,
    pub modal: Option<String>,
    pub mood: Option<String>,
    pub passive: bool,
    pub finite: Option<String>,
    pub hortative: bool,
    pub utterance: bool,
    pub there_verb: bool,
    pub existential: bool,
    #[serde(rename = "whNP", deserialize_with = "present")]
    pub wh_np: bool,
    pub wh_adj: Option<String>,
    pub comp: bool,
    pub participle: bool,
    pub said: Option<Box<Clause>>,
    pub purpose: Option<Box<Clause>>,
    pub purpose_kind: Option<String>,
    pub infinitive: bool,
    pub subject_shared: bool,
    pub object_shared: bool,
    pub object_gap: bool,
    pub needs_object: bool,
    pub neg_purpose: bool,
    pub join_next: Option<String>,
    pub addressee: Option<String>,
    pub evidence: Option<String>,
    pub scores: Vec<String>,
    pub very_predicate: bool,
}

impl Clause {
    pub fn new() -> Clause { Clause { tense: "PRS".into(), ..Default::default() } }
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Sentence {
    pub english: String,
    pub question: bool,
    pub clauses: Vec<Clause>,
    pub vocative: Option<Np>,
    pub vocative_at: Option<String>,
    pub evidence: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Analysis { pub sentences: Vec<Sentence>, pub missing: Vec<String> }

pub fn head_np(head: &str) -> Np { Np { head: Some(head.into()), ..Default::default() } }

/// A token of the sentence (translate.js's { w, proper, name, ... } objects).
#[derive(Clone, Debug, Default)]
pub struct Tok {
    pub w: String,
    pub proper: bool,
    pub name: bool,
    pub ordinal: bool,
    pub score: bool,
    pub decimal: bool,
    pub grouped: bool,
    pub after_comma: bool,
    pub comp: bool,
    pub participle: bool,
    pub ends: bool,
    pub float: Option<String>,
    pub rel: Option<Box<Rel>>,
    pub appos: Option<Box<Np>>,
    pub pp_aside: Option<Box<Pp>>,
    pub kinds: Option<Vec<String>>,
}
impl Tok {
    pub fn word(w: &str) -> Tok { Tok { w: w.to_string(), ..Default::default() } }
}
