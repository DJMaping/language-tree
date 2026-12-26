//! The run's settings, all in sim/config/*.json so they can be read and changed
//! without touching code. Every value there says where it came from: DJ's own
//! answer ("dj") or Claude's guess ("guess").

use crate::grid::root;
use anyhow::Result;
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Deserialize, Clone, Debug)]
pub struct Family {
    pub family: String,
    pub root: String,
    pub x: usize,
    pub y: usize,
    pub start: i32,
    #[serde(default = "one")]
    pub mobility: f32,
    #[serde(default = "one")]
    pub sea: f32,
    #[serde(default)]
    pub source: String,
    /// start where this civilisation first appears on the yearly maps
    #[serde(default)]
    pub civ: Option<String>,
}
fn one() -> f32 { 1.0 }

#[derive(Deserialize, Clone, Debug)]
pub struct Event {
    pub id: String,
    pub year: i32,
    pub years: i32,
    pub family: String,
    pub area: String,
    #[serde(rename = "xMin", default)]
    pub x_min: Option<usize>,
    #[serde(rename = "xMax", default)]
    pub x_max: Option<usize>,
    #[serde(rename = "yMin", default)]
    pub y_min: Option<usize>,
    #[serde(rename = "yMax", default)]
    pub y_max: Option<usize>,
    pub share: f32,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Centre { pub name: String, pub x: usize, pub y: usize, pub start: i32 }
#[derive(Deserialize, Clone, Debug)]
pub struct Centres {
    #[serde(rename = "kmPerYear")]
    pub km_per_year: f32,
    pub list: Vec<Centre>,
}

#[derive(Deserialize)]
pub struct FamiliesFile {
    pub families: Vec<Family>,
    pub centres: Centres,
    #[serde(default)]
    pub events: Vec<Event>,
}

#[derive(Deserialize, Clone, Debug)]
pub struct StyleEntry {
    pub style: String,
    #[serde(rename = "southStyle", default)]
    pub south_style: Option<String>,
}

#[derive(Deserialize)]
pub struct StylesFile {
    #[serde(rename = "byLegend")]
    pub by_legend: HashMap<String, StyleEntry>,
    #[serde(rename = "byNation")]
    pub by_nation: HashMap<String, StyleEntry>,
}

/// How a ruling people spreads its speech.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Style {
    /// to ordinary people over centuries (Latin)
    L,
    /// rulers only; the people keep their speech (Mongols)
    M,
    /// settlers replace the locals (Spanish America)
    S,
    /// traders and ports only
    T,
    /// not named by DJ and nothing marks it: a slow, Earth-typical assimilation
    Default,
}

impl Style {
    pub fn parse(s: &str) -> Style {
        match s.trim().chars().next() {
            Some('L') => Style::L,
            Some('M') => Style::M,
            Some('S') => Style::S,
            Some('T') => Style::T,
            _ => Style::Default,
        }
    }
}

pub fn load_families() -> Result<FamiliesFile> {
    Ok(serde_json::from_str(&std::fs::read_to_string(root().join("sim/config/families.json"))?)?)
}
pub fn load_styles() -> Result<StylesFile> {
    Ok(serde_json::from_str(&std::fs::read_to_string(root().join("sim/config/styles.json"))?)?)
}

/// Canon cities (data/canon/cities.json) on the simulation grid: (nation, x, y, capital).
pub fn cities() -> Result<Vec<(String, String, usize, usize, bool)>> {
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(root().join("data/canon/cities.json"))?)?;
    let mut out = vec![];
    for c in v["cities"].as_array().cloned().unwrap_or_default() {
        let (lat, lon) = (c["lat"].as_f64().unwrap_or(0.0), c["lon"].as_f64().unwrap_or(0.0));
        let x = (((lon + 180.0) / 360.0 * crate::grid::GW as f64) as usize).min(crate::grid::GW - 1);
        let y = (((90.0 - lat) / 180.0 * crate::grid::GH as f64) as usize).min(crate::grid::GH - 1);
        out.push((
            c["name"].as_str().unwrap_or("").to_string(),
            c["nation"].as_str().unwrap_or("").to_string(),
            x,
            y,
            c["capital"].as_bool().unwrap_or(false),
        ));
    }
    Ok(out)
}
