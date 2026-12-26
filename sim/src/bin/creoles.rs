//! creoles: turns data/sim/steered/creole-proposals.json into proposed creole
//! languages (DJ's pick 2, 19 Dec 2026). Proposals only; nothing goes on the chart.
//!
//!   creoles map     which chart language stands for each parent  -> data/sim/creoles/parent-map.json
//!   (then)  node --max-old-space-size=12000 sim/node/extract-parents.mjs   (the word engine, read-only)
//!   creoles build   the creoles, chart entries                  -> data/sim/creoles/*.json
//!   creoles render  map.png and index.html
//!
//! Run from the repo root: sim/target/release/creoles <step>

use anyhow::{Context, Result};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};

pub fn read(p: &str) -> Result<Value> {
    let s = std::fs::read_to_string(p).with_context(|| p.to_string())?;
    Ok(serde_json::from_str(&s)?)
}
pub fn write(p: &str, v: &Value) -> Result<()> {
    if let Some(d) = std::path::Path::new(p).parent() { std::fs::create_dir_all(d)?; }
    std::fs::write(p, serde_json::to_string_pretty(v)?)?;
    Ok(())
}
pub fn s<'a>(v: &'a Value, k: &str) -> &'a str { v[k].as_str().unwrap_or("") }
pub fn f(v: &Value, k: &str) -> f64 { v[k].as_f64().unwrap_or(0.0) }

const OUT: &str = "data/sim/creoles";

struct City { x: f64, y: f64, family: String, chart: String, name: String }

/// The canon cities with where the run put their 1765-era (last century) language on the chart.
fn cities() -> Result<Vec<City>> {
    let cl = read("data/sim/steered/city-languages.json")?;
    let mut out = vec![];
    for c in cl["cities"].as_array().unwrap() {
        let cs = c["centuries"].as_array().unwrap();
        // the last century with a chart language: the 1765-era state
        if let Some(last) = cs.iter().rev().find(|x| x["chart"].is_string()) {
            out.push(City { x: f(c, "x"), y: f(c, "y"), family: s(last, "family").to_string(), chart: s(last, "chart").to_string(), name: s(c, "name").to_string() });
        }
    }
    Ok(out)
}

fn nearest<'a>(cs: &'a [City], x: f64, y: f64, fam: Option<&str>) -> Option<&'a City> {
    cs.iter().filter(|c| fam.map_or(true, |f| c.family == f))
        .min_by(|a, b| ((a.x - x).powi(2) + (a.y - y).powi(2)).partial_cmp(&((b.x - x).powi(2) + (b.y - y).powi(2))).unwrap().then(a.name.cmp(&b.name)))
}

fn map_step() -> Result<()> {
    let props = read("data/sim/steered/creole-proposals.json")?;
    let sim = read("data/sim/steered/languages.json")?;
    let sims: Vec<&Value> = sim["languages"].as_array().unwrap().iter().collect();
    let cs = cities()?;
    let mut out = vec![];
    for (i, p) in props["proposals"].as_array().unwrap().iter().enumerate() {
        let (cx, cy) = (f(p, "x"), f(p, "y"));
        let year = p["from"].as_i64().unwrap();
        // LEXIFIER: a language on the chart, else the sim's language of that name alive at the date (its place), then the nearest chart language of its people
        let lname = s(p, "lexifier");
        let lpeople = s(p, "lexifierPeople");
        let mut lex = json!({"name": lname, "people": lpeople});
        if let Some(ch) = p["lexifierChart"].as_str() {
            lex["chart"] = json!(ch); lex["how"] = json!("named on the chart");
        } else {
            let cand: Vec<&&Value> = sims.iter().filter(|l| s(l, "name") == lname && s(l, "family") == lpeople).collect();
            let alive = cand.iter().find(|l| l["born"].as_i64().unwrap_or(0) <= year && l["died"].as_i64().map_or(true, |d| d > year)).or(cand.last());
            let (lx, ly, sid) = alive.map_or((cx, cy, String::new()), |l| (f(l, "x"), f(l, "y"), s(l, "id").to_string()));
            lex["simId"] = json!(sid);
            lex["x"] = json!(lx); lex["y"] = json!(ly);
            let c = nearest(&cs, lx, ly, Some(lpeople)).or_else(|| nearest(&cs, lx, ly, None)).context("no city")?;
            lex["chart"] = json!(c.chart); lex["how"] = json!(format!("the 1765 language of {} (nearest canon town of {} to where the sim put {})", c.name, lpeople, lname));
        }
        // SUBSTRATE: the local language, at the creole's own place
        let sname = s(p, "substrate");
        let speople = s(p, "substratePeople");
        let mut sub = json!({"name": sname, "people": speople});
        let sim_id = sname.split("(sim-").nth(1).map(|t| format!("sim-{}", t.trim_end_matches(')')));
        sub["simId"] = json!(sim_id);
        let fam_known = ["Irasumi", "Kuhn", "Dahen-Kino", "Alzuria-Ayuman", "Ankusano-Elaian", "Casa-Mahean", "Amnant", "Arten"].contains(&speople);
        if fam_known {
            let c = nearest(&cs, cx, cy, Some(speople)).context("no city")?;
            sub["chart"] = json!(c.chart); sub["how"] = json!(format!("the 1765 language of {} ({}), the nearest town of that people to the creole", c.name, speople));
        } else {
            // an older people with no family on the chart: no words exist for it. Its sounds are borrowed from the nearest chart language, its words invented.
            let lc = lex["chart"].as_str().unwrap_or("").to_string();
            let others: Vec<City> = cities()?.into_iter().filter(|c| !c.chart.starts_with("proto") && c.chart != lc).collect();
            let c = nearest(&others, cx, cy, None).context("no city")?;
            sub["chart"] = Value::Null; sub["phonologyFrom"] = json!(c.chart);
            sub["how"] = json!(format!("{} has no chart relative; its words are invented here on the sounds of {} ({}), the nearest chart language", speople, c.chart, c.name));
        }
        out.push(json!({"index": i, "lexifier": lex, "substrate": sub}));
    }
    write(&format!("{OUT}/parent-map.json"), &json!({"_readme": "Which chart language stands for each parent of each proposed creole. The sim's own languages have no words; the word engine has them only for chart languages, so each is stood for by the 1765 language of the nearest canon town of its people.", "parents": out}))?;
    let mut need: BTreeMap<String, ()> = BTreeMap::new();
    for o in &out { for k in ["lexifier", "substrate"] { if let Some(c) = o[k]["chart"].as_str() { need.insert(c.into(), ()); } if let Some(c) = o[k]["phonologyFrom"].as_str() { need.insert(c.into(), ()); } } }
    eprintln!("{} chart languages to derive: {:?}", need.len(), need.keys().collect::<Vec<_>>());
    Ok(())
}

fn main() -> Result<()> {
    let a: Vec<String> = std::env::args().collect();
    match a.get(1).map(|x| x.as_str()) {
        Some("map") => map_step(),
        Some("build") => creole_build::run(),
        Some("render") => creole_render::run(),
        _ => { eprintln!("usage: creoles map|build|render (from the repo root)"); Ok(()) }
    }
}

#[path = "creoles/build.rs"]
mod creole_build;
#[path = "creoles/render.rs"]
mod creole_render;
