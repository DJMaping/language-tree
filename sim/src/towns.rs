//! The canon towns through time and the chart's lines of stages, shared by the builds that read
//! data/sim/steered/city-languages.json (bin/lingua.rs, bin/quarters.rs). Reads only.

use anyhow::{Context, Result};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};

pub const GW: usize = 1000;
pub const GH: usize = 500;
/// DJ's yearly maps of who rules, a language's code to a pixel (scripts/build-years.py read_packed)
pub const YEARS: &str = "data/cache/years/lang";

/// years after which sister languages no longer understand each other at all
const APART: f64 = 1000.0;

pub fn read(p: &str) -> Result<Value> { Ok(serde_json::from_str(&std::fs::read_to_string(p).with_context(|| p.to_string())?)?) }
pub fn s<'a>(v: &'a Value, k: &str) -> &'a str { v[k].as_str().unwrap_or("") }
pub fn f(v: &Value, k: &str) -> f64 { v[k].as_f64().unwrap_or(0.0) }

pub fn km(a: (f64, f64), b: (f64, f64)) -> f64 {
    let ll = |p: (f64, f64)| ((p.0 * 360.0 / GW as f64 - 180.0).to_radians(), (90.0 - p.1 * 180.0 / GH as f64).to_radians());
    let ((lo0, la0), (lo1, la1)) = (ll(a), ll(b));
    let h = ((la1 - la0) / 2.0).sin().powi(2) + la0.cos() * la1.cos() * ((lo1 - lo0) / 2.0).sin().powi(2);
    2.0 * 6371.0 * h.sqrt().min(1.0).asin()
}

pub struct Chart { pub by: HashMap<String, Value>, pub next: HashMap<String, String> }
impl Chart {
    /// The first stage of a language's line of stages: Old, Middle and Modern X are one language here.
    pub fn line(&self, id: &str) -> String {
        let mut cur = id.to_string();
        for _ in 0..80 {
            let Some(l) = self.by.get(&cur) else { break };
            if s(l, "relation") != "stage" { break; }
            cur = s(l, "parentId").to_string();
        }
        cur
    }
    /// The stage of a line spoken in a year.
    pub fn stage(&self, line: &str, year: i64) -> String {
        let mut cur = line.to_string();
        for _ in 0..80 {
            match self.next.get(&cur) { Some(n) if self.by[n]["born"].as_i64().unwrap_or(0) <= year => cur = n.clone(), _ => break }
        }
        cur
    }
}

impl Chart {
    /// How far two languages still understand each other: whole at the split, nothing a thousand years on.
    pub fn close(&self, a: &str, b: &str, year: i64) -> f64 {
        if a == b { return 1.0; }
        if a.starts_with('?') || b.starts_with('?') { return 0.0; }
        // (ancestor, the year this line left it), the language itself first
        let up = |id: &str| { let mut v = vec![(id.to_string(), year)]; let mut cur = id.to_string(); while let Some(p) = self.by.get(&cur).and_then(|l| l["parentId"].as_str()) { if v.len() > 80 { break; } v.push((p.into(), self.by[&cur]["born"].as_i64().unwrap_or(0))); cur = p.into(); } v };
        let (ua, ub) = (up(a), up(b));
        let Some((x, y)) = ua.iter().find_map(|x| ub.iter().find(|y| y.0 == x.0).map(|y| (x.1, y.1))) else { return 0.0 };
        (1.0 - (year - x.min(y)) as f64 / APART).clamp(0.0, 1.0)
    }
}

pub struct Town { pub name: String, pub nation: String, pub at: (f64, f64), pub homes: BTreeMap<i64, (String, f64)> }

impl Chart {
    pub fn load() -> Result<Chart> {
        let doc = read("data/languages.json")?;
        let mut ch = Chart { by: HashMap::new(), next: HashMap::new() };
        for l in doc["languages"].as_array().context("no languages")? {
            ch.by.insert(s(l, "id").into(), l.clone());
            if s(l, "relation") == "stage" { ch.next.insert(s(l, "parentId").into(), s(l, "id").into()); }
        }
        Ok(ch)
    }
}

pub fn towns(ch: &Chart) -> Result<Vec<Town>> {
    // Every town: its people's language each century. An older people with no chart language keeps its run id, so it
    // still counts as a different language, but it is never named as a lingua franca.
    Ok(read("data/sim/steered/city-languages.json")?["cities"].as_array().unwrap().iter().map(|c| Town {
        name: s(c, "name").into(), nation: s(c, "nation").into(), at: (f(c, "x"), f(c, "y")),
        homes: c["centuries"].as_array().unwrap().iter().map(|x| {
            let home = match x["chart"].as_str() { Some(id) => ch.line(id), None => format!("?{}", s(x, "sim")) };
            (x["year"].as_i64().unwrap(), (home, f(x, "pop")))
        }).collect(),
    }).collect())
}
