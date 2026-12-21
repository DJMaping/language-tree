//! js/engine/sign/languages.js: the sign languages (`NATIONS`) and their school lineages (`SPEC`), as data.
use serde_json::{Map, Value};

/// `NATIONS`
pub fn nations() -> &'static Vec<Value> { super::data()["NATIONS"].as_array().expect("NATIONS") }
/// `SPEC`
pub fn spec() -> &'static Map<String, Value> { super::table("SPEC") }
