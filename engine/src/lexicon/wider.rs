//! js/engine/lexicon/wider.js: the wider vocabulary, its colexifications and its meaning shifts (tables generated
//! from the JS into wider_data.rs by scripts/engine-parity/gen-tables.mjs).
pub use super::wider_data::{WIDER, WIDER_COLEX, WIDER_SHIFTS};
use serde::Serialize;

/// One of WIDER_COLEX's pairs. `older` is present (true) only where B need not be a wider word.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Colex {
    pub key: &'static str,
    pub a: &'static str,
    pub b: &'static str,
    pub p: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub older: Option<bool>,
    pub partners: &'static [&'static str],
    pub attested: &'static str,
}
