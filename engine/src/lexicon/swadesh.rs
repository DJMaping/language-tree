//! js/engine/lexicon/swadesh.js: the concept list every language's lexicon is built from (tables generated from
//! the JS into swadesh_data.rs by scripts/engine-parity/gen-tables.mjs).
pub use super::swadesh_data::{EVERYDAY, EXTENDED, POS, SWADESH_207};
use super::semantics::path_glosses;
use super::wider::WIDER;
use serde::Serialize;
use std::collections::HashSet;

/// One concept: `{gloss, pos, domain, core, rankAs?, wider?, index}` in that key order.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Concept {
    pub gloss: &'static str,
    pub pos: &'static str,
    pub domain: &'static str,
    pub core: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rank_as: Option<&'static str>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub wider: bool,
    pub index: usize,
}

pub const SWADESH_COUNT: usize = 207;

/// `EXTENDED.length`
pub fn extended_count() -> usize { EXTENDED.len() }

/// `conceptList(size = 600)`: the Swadesh 207 first, then the high-priority tier (grammar, quantity, person and
/// every gloss on a semantic-shift path), the rest, the everyday tier, and the wider vocabulary; cut to
/// `max(207, size)`.
pub fn concept_list(size: f64) -> Vec<Concept> {
    let mut seen: HashSet<String> = HashSet::new();
    let mut tiers: [Vec<Concept>; 4] = Default::default();
    let pg = path_glosses();
    let mut push = |tiers: &mut [Vec<Concept>; 4], gloss: &'static str, pos: &'static str, domain: &'static str, core: bool| {
        if !seen.insert(format!("{}|{}", gloss, pos)) { return; }
        let tier = if core { 0 } else if matches!(domain, "grammar" | "quantity" | "person") || pg.contains(gloss) { 1 } else { 2 };
        tiers[tier].push(Concept { gloss, pos, domain, core, rank_as: None, wider: false, index: 0 });
    };
    for &(g, p, d) in SWADESH_207 { push(&mut tiers, g, p, d, true); }
    for &(g, p, d) in EXTENDED { push(&mut tiers, g, p, d, false); }
    drop(push);
    let mut seen2 = seen;
    for &(g, p, d, extra) in EVERYDAY {
        if seen2.insert(format!("{}|{}", g, p)) { tiers[3].push(Concept { gloss: g, pos: p, domain: d, core: false, rank_as: extra, wider: false, index: 0 }); }
    }
    let mut wider = Vec::new();
    for &(g, p, d) in WIDER {
        if seen2.insert(format!("{}|{}", g, p)) { wider.push(Concept { gloss: g, pos: p, domain: d, core: false, rank_as: None, wider: true, index: 0 }); }
    }
    let ordered: Vec<Concept> = tiers.into_iter().flatten().chain(wider).collect();
    let n = crate::jsmath::max(SWADESH_207.len() as f64, size);
    let n = if n.is_nan() { 0 } else { n as usize };
    ordered.into_iter().take(n).enumerate().map(|(index, c)| Concept { index, ..c }).collect()
}
