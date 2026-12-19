//! Helpers shared by the parity modules of soundchange/rule, soundchange/catalogue and lexicon/*.
use crate::types::{Entry, Ph, Phoneme};
use serde_json::Value;
use std::sync::Arc;

/// A JSON phoneme array as a word.
pub fn word(v: &Value) -> Vec<Ph> {
    v.as_array().expect("word").iter().map(|p| Arc::new(serde_json::from_value::<Phoneme>(p.clone()).expect("phoneme"))).collect()
}

/// Entries read from JSON.
pub fn entries(v: &Value) -> Vec<Entry> {
    v.as_array().expect("entries").iter().map(|e| serde_json::from_value(e.clone()).unwrap_or_else(|err| panic!("entry {}: {}", err, crate::js::stringify(e).chars().take(300).collect::<String>()))).collect()
}

pub fn to_value<T: serde::Serialize>(x: &T) -> Value { serde_json::to_value(x).expect("serialize") }
