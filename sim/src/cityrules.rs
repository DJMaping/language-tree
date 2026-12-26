//! Who held a town, where the run cannot say (DJ, 21 Dec 2026, on Raledria).
//!
//! The run has no language for a country that chose one of its own (Raledrian,
//! 1549) or for a colony's daughter language, so cities.rs falls back to the
//! nearest matched relative, which named Raledria's towns in Aplasian Creole.
//! data/history/city-language-rules.json says for such a country which chart
//! language its towns were named in before and after it split off; town by
//! town where data/history/regional-layers.json gives a donor's share. The same
//! file gives other countries' towns their official language from the year its
//! state first held them on DJ's yearly maps.

use crate::chart::Chart;
use crate::grid::root;
use anyhow::{Context, Result};
use serde_json::Value;

pub struct Rules { rules: Vec<Value>, layers: Value }

/// One town's rule: from which year, the language before the split, its own language and the year that was
/// born; `founded` if the town did not stand before `from`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Town { pub from: i32, pub before: u32, pub own: u32, pub split: i32, pub founded: bool }

impl Town {
    /// The chart language the town is named in that year (None: the run decides).
    pub fn at(&self, year: i32) -> Option<u32> {
        if year < self.from { None } else if year < self.split { Some(self.before) } else { Some(self.own) }
    }
}

impl Rules {
    pub fn load() -> Result<Rules> {
        let read = |f: &str| -> Result<Value> { Ok(serde_json::from_str(&std::fs::read_to_string(root().join(f)).with_context(|| f.to_string())?)?) };
        Ok(Rules {
            rules: read("data/history/city-language-rules.json")?["rules"].as_array().cloned().context("city-language-rules.json has no rules")?,
            layers: read("data/history/regional-layers.json")?,
        })
    }

    pub fn town(&self, chart: &Chart, state: &str, city: &str, index: usize) -> Result<Option<Town>> {
        let Some(r) = self.rules.iter().find(|r| r["state"] == state) else { return Ok(None) };
        let lang = |v: &Value| -> Result<u32> {
            let id = v.as_str().with_context(|| format!("{state}: a language is missing"))?;
            Ok(chart.langs.iter().position(|l| l.id == id).with_context(|| format!("{state}: {id} is not on the chart"))? as u32)
        };
        // one language all along, from the year its state first held the town on DJ's yearly maps
        if !r["language"].is_null() {
            if r["skip"].as_array().is_some_and(|s| s.iter().any(|i| i.as_u64() == Some(index as u64))) { return Ok(None); }
            let Some(from) = r["towns"][city].as_i64() else { return Ok(None) };
            let own = lang(&r["language"])?;
            return Ok(Some(Town { from: from as i32, before: own, own, split: from as i32, founded: false }));
        }
        let before = lang(before_of(&r["before"], &self.layers, city).with_context(|| format!("{state}: no share for {city}"))?)?;
        let own = lang(&r["own"])?;
        let founded = r["founded"][city].as_i64();
        let from = founded.or(r["from"].as_i64()).context("a rule has no from")? as i32;
        Ok(Some(Town { from, before, own, split: chart.langs[own as usize].born, founded: founded.is_some() }))
    }
}

/// The language a town was named in before the split: one for the country, or by the donor's share there.
fn before_of<'a>(b: &'a Value, layers: &Value, city: &str) -> Option<&'a Value> {
    if b.is_string() { return Some(b); }
    let donor = b["donor"].as_str()?;
    let share = layers[b["layers"].as_str()?]["towns"][city][donor].as_f64()?;
    Some(if share >= b["atLeast"].as_f64()? { &b["donor"] } else { &b["else"] })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_town_takes_the_donor_from_half_and_its_own_language_from_the_split() {
        let b = json!({ "layers": "x", "donor": "north", "atLeast": 0.5, "else": "south" });
        let l = json!({ "x": { "towns": { "A": { "north": 0.5 }, "B": { "north": 0.49 } } } });
        assert_eq!(before_of(&b, &l, "A").unwrap(), "north");
        assert_eq!(before_of(&b, &l, "B").unwrap(), "south");
        assert!(before_of(&b, &l, "C").is_none());
        let t = Town { from: 1500, before: 1, own: 2, split: 1549, founded: false };
        assert_eq!((t.at(1400), t.at(1500), t.at(1600)), (None, Some(1), Some(2)));
        // founded after the split: never named in the older language
        assert_eq!((Town { from: 1555, ..t }).at(1500), None);
    }
}
