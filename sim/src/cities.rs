//! The language of every canon city, century by century (DJ, 19 Dec 2026: "all
//! names of cities will change with the languages changed, don't worry about
//! canon names for the cities").
//!
//! For each canon city (data/canon/cities.json) and each century from the
//! first one the place held people, this says which run language was spoken in
//! its cell and which chart language that stands for:
//!
//!   matched    the run's language is matched to a chart language on DJ's maps
//!   ancestor   the run's language is an ancestor ("Pre-X") of a matched one
//!   relative   neither: the nearest matched language of the same family
//!              (as the invented names are made, export.rs Namer); the
//!              nearest few are given, the first is the best
//!   none       an older people with no chart relative: no chart language
//!   rule       a country whose language the run has not got or guessed wrong
//!              (data/history/city-language-rules.json, cityrules.rs)
//!
//! `chart` is the chart language STAGE alive that century (the matched
//! language, or the ancestor of it that was alive then, the same rule as
//! contact-for-engine.json). `cont` says whether the people of the place are
//! the same as the century before (same run language, or its descendant or
//! ancestor, or a sister split off within five centuries of it); where `cont`
//! is false the place has changed language: scripts/build-city-names.mjs
//! carries the old name over, adapted, or renames it.
//!
//! Written to data/sim/<run>/city-languages.json by `andah-sim cities <run>`
//! (and at the end of `run --export`).

use crate::chart::{Chart, Targets};
use crate::grid::*;
use crate::langs::History;
use crate::sim::Run;
use anyhow::Result;

/// People in the cell from which a place is a settlement with a name (foragers there are 20-40 a cell, a farming town thousands).
const SETTLED: f32 = 200.0;
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};

/// The cell of a city: its own, or the nearest land cell within a few cells.
fn land_cell(land: &Land, x: usize, y: usize) -> Option<usize> {
    for r in 0..=6i32 {
        let mut best: Option<(i32, usize)> = None;
        for dy in -r..=r {
            for dx in -r..=r {
                if dx.abs().max(dy.abs()) != r { continue; }
                let (xx, yy) = (x as i32 + dx, y as i32 + dy);
                if xx < 0 || yy < 0 || xx >= GW as i32 || yy >= GH as i32 { continue; }
                let li = land.of_grid[yy as usize * GW + xx as usize];
                if li == u32::MAX { continue; }
                let d = dx * dx + dy * dy;
                if best.map(|b| d < b.0).unwrap_or(true) { best = Some((d, li as usize)); }
            }
        }
        if let Some((_, li)) = best { return Some(li); }
    }
    None
}

/// Every run language's chart line: matched (m), or an ancestor of a matched one.
pub fn lines(land: &Land, h: &History, run: &Run, t: &Targets) -> (BTreeMap<u32, u32>, HashMap<u32, (u32, &'static str)>) {
    let m: BTreeMap<u32, u32> = crate::export::matches(land, h, run, t).into_iter().collect();
    let mut line: HashMap<u32, (u32, &'static str)> = m.iter().map(|(&a, &b)| (a, (b, "matched"))).collect();
    for (&r, &c) in &m {
        let mut p = h.langs[r as usize].parent;
        while let Some(pp) = p {
            if line.contains_key(&pp) { break; }
            line.insert(pp, (c, "ancestor"));
            p = h.langs[pp as usize].parent;
        }
    }
    (m, line)
}

/// A run language's ancestors, nearest first.
fn ancestry(h: &History, mut id: u32) -> Vec<u32> {
    let mut v = vec![];
    while let Some(p) = h.langs[id as usize].parent {
        v.push(p);
        id = p;
        if v.len() > 400 { break; }
    }
    v
}

/// The same people as the century before? Same language, its descendant or
/// ancestor, or a sister that split off within five centuries.
fn continuous(h: &History, a: u32, b: u32) -> bool {
    if a == b { return true; }
    let (aa, ab) = (ancestry(h, a), ancestry(h, b));
    if aa.contains(&b) || ab.contains(&a) { return true; }
    if let Some(&c) = ab.iter().find(|x| aa.contains(x)) {
        let cb = h.langs[c as usize].born;
        // a common parent, and both left it not long ago
        let youngest = h.langs[a as usize].born.max(h.langs[b as usize].born);
        return youngest - cb <= 500;
    }
    false
}

pub fn write(name: &str, run: &Run, h: &History, land: &Land, chart: &Chart, t: &Targets) -> Result<()> {
    let cities = crate::config::cities()?;
    // pop and name from the canon file itself (config::cities drops the size)
    let raw: Value = serde_json::from_str(&std::fs::read_to_string(root().join("data/canon/cities.json"))?)?;
    let raw = raw["cities"].as_array().cloned().unwrap_or_default();
    let (m, line) = lines(land, h, run, t);
    // anchors for the relative fallback: matched languages with a family, by family
    let mut anchors: Vec<(usize, f32, f32, u32)> = vec![];
    for (&r, &c) in &m {
        if let Some(f) = run.stocks[h.langs[r as usize].stock as usize].family { anchors.push((f, h.langs[r as usize].x, h.langs[r as usize].y, c)); }
    }
    let chart_at = |c: u32, year: i32| -> u32 {
        for a in chart.ancestors(c as usize) { if chart.langs[a].born <= year { return a as u32; } }
        chart.langs[c as usize].root as u32
    };
    let relatives = |l: u32| -> Vec<u32> {
        let lg = &h.langs[l as usize];
        let Some(f) = run.stocks[lg.stock as usize].family else { return vec![] };
        let mut v: Vec<(f32, u32)> = anchors.iter().filter(|a| a.0 == f)
            .map(|a| ((a.1 - lg.x).powi(2) + (a.2 - lg.y).powi(2), a.3)).collect();
        v.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap().then(a.1.cmp(&b.1)));
        let mut out: Vec<u32> = vec![];
        for (_, c) in v { if !out.contains(&c) { out.push(c); } if out.len() == 3 { break; } }
        out
    };

    let rules = crate::cityrules::Rules::load()?;
    let mut ruled_rows = 0usize;
    let mut out_cities = vec![];
    let mut counts = (0usize, 0usize, 0usize, 0usize, 0usize); // matched, ancestor, relative, none, changes
    for (ci, (cname, nation, x, y, capital)) in cities.iter().enumerate() {
        let pop = raw.get(ci).and_then(|c| c["pop"].as_f64()).unwrap_or(0.0);
        let Some(li) = land_cell(land, *x, *y) else { continue };
        let mut rows: Vec<Value> = vec![];
        let mut prev: Option<u32> = None;
        let mut first: Option<i32> = None;
        // a place that never held a town's worth of people is named from the first century anyone was there
        let reaches = run.snapshots.iter().any(|s| s.pop[li] >= SETTLED);
        let floor = if reaches { SETTLED } else { 1.0 };
        let rule = rules.town(chart, nation, cname, ci)?;
        for (k, s) in run.snapshots.iter().enumerate() {
            let yr = s.year;
            if yr % 100 != 0 { continue; }
            let l = h.labels[k][li];
            // the country's own rule, whatever the run guessed there; before a town was founded it has no name
            if let Some(t) = &rule {
                if let Some(c) = t.at(yr) {
                    first.get_or_insert(yr);
                    ruled_rows += 1;
                    let started = rows.last().map(|r| r["via"] == "rule").unwrap_or(true);
                    let id = chart.langs[chart_at(c, yr) as usize].id.clone();
                    rows.push(json!({
                        "year": yr, "sim": Value::Null, "runSim": (l != u32::MAX).then(|| format!("sim-{l}")), "family": chart.family_branch(c as usize).0,
                        "via": "rule", "cont": started, "line": id, "chart": id, "alt": Vec::<String>::new(),
                        "pop": ((s.pop[li] * 10.0).round() as f64) / 10.0,
                    }));
                    continue;
                }
                if t.founded { continue; }
            }
            if l == u32::MAX || s.pop[li] < floor { continue; }
            first.get_or_insert(yr);
            let fam = run.stocks[h.langs[l as usize].stock as usize].family.map(|f| run.families[f].clone());
            let (chart_line, via, alt): (Option<u32>, &str, Vec<u32>) = if let Some(&(c, how)) = line.get(&l) { (Some(c), how, vec![]) } else {
                let r = relatives(l);
                if r.is_empty() { (None, "none", vec![]) } else { (Some(r[0]), "relative", r[1..].to_vec()) }
            };
            let cont = prev.map(|p| continuous(h, p, l)).unwrap_or(true);
            match via { "matched" => counts.0 += 1, "ancestor" => counts.1 += 1, "relative" => counts.2 += 1, _ => counts.3 += 1 }
            if !cont { counts.4 += 1; }
            prev = Some(l);
            rows.push(json!({
                "year": yr, "sim": format!("sim-{l}"), "family": fam, "via": via, "cont": cont,
                "line": chart_line.map(|c| chart.langs[c as usize].id.clone()),
                "chart": chart_line.map(|c| chart.langs[chart_at(c, yr) as usize].id.clone()),
                "alt": alt.iter().map(|&c| chart.langs[chart_at(c, yr) as usize].id.clone()).collect::<Vec<_>>(),
                "pop": ((s.pop[li] * 10.0).round() as f64) / 10.0,
            }));
        }
        out_cities.push(json!({ "index": ci, "name": cname, "nation": nation, "x": x, "y": y, "capital": capital, "pop": (pop * 100.0).round() / 100.0, "first": first, "centuries": rows }));
    }
    eprintln!("city-languages: {} cities; rows matched {} ancestor {} relative {} none {} rule {ruled_rows}; {} changes of people", out_cities.len(), counts.0, counts.1, counts.2, counts.3, counts.4);
    let dir = out_dir().join(name);
    std::fs::create_dir_all(&dir)?;
    std::fs::write(dir.join("city-languages.json"), crate::jsonord::to_string(&json!({
        "_readme": "For each canon city (data/canon/cities.json, in file order) and each century from the first one its cell held people (200 people or more, or 1 where a place never had that many), the run language spoken there and the chart language stage it stands for. via: matched (the run's language is matched to a chart language), ancestor (an ancestor of a matched one), relative (the nearest matched language of the same family; alt = the next nearest), none (an older people with no chart relative: chart is null), rule (a country that split off with a language the run has not got: data/history/city-language-rules.json; runSim = what the run had there). chart = the chart language stage alive that century. cont = the same people as the century before (false = the place changed language). scripts/build-city-names.mjs turns this into data/sim/city-names.json. Made by `andah-sim cities`.",
        "run": name,
        "cities": out_cities,
    }))?)?;
    Ok(())
}

// ---------------------------------------------------------------- on the maps

/// The city names file (scripts/build-city-names.mjs), if it has been made.
pub struct CityNames { pub cities: Vec<CityName> }
pub struct CityName { pub name: String, pub x: f32, pub y: f32, pub pop: f64, pub capital: bool, pub names: Vec<(i32, String)> }

pub fn load_names() -> Option<CityNames> {
    let s = std::fs::read_to_string(out_dir().join("city-names.json")).ok()?;
    let v: Value = serde_json::from_str(&s).ok()?;
    let mut cities = vec![];
    for c in v["cities"].as_array()? {
        let names: Vec<(i32, String)> = c["names"].as_array()?.iter()
            .filter_map(|n| Some((n["century"].as_i64()? as i32, n["name"].as_str()?.to_string()))).collect();
        if names.is_empty() { continue; }
        cities.push(CityName { name: c["name"].as_str()?.to_string(), x: c["x"].as_f64()? as f32, y: c["y"].as_f64()? as f32,
            pop: c["pop"].as_f64().unwrap_or(0.0), capital: c["capital"].as_bool().unwrap_or(false), names });
    }
    Some(CityNames { cities })
}

/// How many cities a map names at most.
const LABELLED: usize = 50;

/// The bigger cities that have a name by `year`, with that year's name, the
/// biggest first, none over a language label (given as grid x, y) or another
/// city. Sizes are in grid cells: a letter of the 19 px city text is about
/// 5 cells wide at two pixels a cell.
pub fn labels(names: &Option<CityNames>, year: i32, langs: &[(i32, i32, String)]) -> Vec<(i32, i32, String)> {
    let Some(cn) = names else { return vec![] };
    // (x0, y0, x1, y1) boxes in grid cells
    let mut taken: Vec<(f32, f32, f32, f32)> = langs.iter()
        .map(|(x, y, s)| (*x as f32, *y as f32, *x as f32 + s.chars().count() as f32 * 3.9, *y as f32 + 8.0)).collect();
    let mut order: Vec<&CityName> = cn.cities.iter().collect();
    order.sort_by(|a, b| (b.capital as u8).cmp(&(a.capital as u8)).then(b.pop.partial_cmp(&a.pop).unwrap()).then(a.name.cmp(&b.name)));
    let mut out = vec![];
    for c in order {
        if out.len() >= LABELLED { break; }
        // the name it had that century (none yet: not named)
        let Some((_, nm)) = c.names.iter().rev().find(|(cy, _)| *cy <= year) else { continue };
        let w = nm.chars().count() as f32 * 5.0 + 5.0;
        let bx = (c.x - 3.0, c.y - 9.0, c.x + 4.0 + w, c.y + 3.0);
        if taken.iter().any(|t| bx.0 < t.2 && bx.2 > t.0 && bx.1 < t.3 && bx.3 > t.1) { continue; }
        taken.push(bx);
        out.push((c.x as i32, c.y as i32, nm.clone()));
    }
    out
}
