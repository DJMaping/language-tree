//! The forty meanings and the images each can be coined from.
//!
//! What a sign can be made from: forty meanings, each with several images a
//! signing community might have seized on (DJ, 19 Dec 2026).
//!
//! Unrelated sign languages choose different images for the same thing: ASL
//! has TREE as a forearm trunk with a shaking hand for the crown; Danish Sign
//! Language draws the trunk and crown with both hands; Chinese Sign Language
//! traces a trunk upward. All of them are iconic, none is shared. Which image a
//! language picks is one draw from its own stream, so two languages coin the
//! same sign only by the descent the lineage records, or by chance where an
//! image is nearly forced (pointing to the eye for EYE). That is why BSL and
//! ASL, spoken around by the same English, share few signs (Woodward's 1978
//! counts put ASL and French Sign Language at about three signs in five).
//!
//! Each image is [motivation, what the hands depict, form spec]. The spec is
//! read by params::parse_spec; `a|b` offers alternatives the founders draw from.
//! Motivations (after Taub 2001; Klima and Bellugi 1979; Pizzuto and Volterra
//! 2000): `pointing` (indexical, touching or pointing at the thing),
//! `handling` (the hand shows how the object is held or handled), `depicting`
//! (the hand stands for the thing or traces its shape), `action` (the hands
//! mime what is done), `metaphor` (a body-based extension: the forehead for the
//! mind), `gesture` (a hearing gesture the community already used).
use serde_json::{Map, Value};

/// `CONCEPTS`: `{key, gloss, freq, images: [[motivation, what the hands depict, spec], ...]}`.
pub fn concepts() -> &'static Vec<Value> { super::data()["CONCEPTS"].as_array().expect("CONCEPTS") }
/// `CONCEPT_KEYS`
pub fn concept_keys() -> Vec<&'static str> { concepts().iter().map(|c| c["key"].as_str().unwrap()).collect() }
/// `CONCEPT[key]`
pub fn concept(key: &str) -> Option<&'static Value> { concepts().iter().rev().find(|c| c["key"].as_str() == Some(key)) }
/// `MOTIVATION`
pub fn motivation() -> &'static Map<String, Value> { super::table("MOTIVATION") }
