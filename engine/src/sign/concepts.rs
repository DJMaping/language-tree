//! js/engine/sign/concepts.js: the forty meanings and the images each can be coined from.
use serde_json::{Map, Value};

/// `CONCEPTS`: `{key, gloss, freq, images: [[motivation, what the hands depict, spec], ...]}`.
pub fn concepts() -> &'static Vec<Value> { super::data()["CONCEPTS"].as_array().expect("CONCEPTS") }
/// `CONCEPT_KEYS`
pub fn concept_keys() -> Vec<&'static str> { concepts().iter().map(|c| c["key"].as_str().unwrap()).collect() }
/// `CONCEPT[key]`
pub fn concept(key: &str) -> Option<&'static Value> { concepts().iter().rev().find(|c| c["key"].as_str() == Some(key)) }
/// `MOTIVATION`
pub fn motivation() -> &'static Map<String, Value> { super::table("MOTIVATION") }
