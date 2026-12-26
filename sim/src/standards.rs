//! Dates from events on DJ's own yearly maps, not from the run (DJ asked for
//! canon dates as proposals only). For each chart language's land on DJ's
//! 1765 commoners map: when it first came under states at all, which state
//! ruled most of it in 1765 and since when, and which state ruled it longest.
//! A standard language usually forms under a long-lasting state (Latin under
//! Rome, French under the Capetians), so these are candidate years for "the
//! language begins". Writes data/sim/standard-dates.json; changes nothing else.

use crate::chart::{Chart, Targets};
use crate::grid::Land;
use crate::prep::{Frames, Kind};
use anyhow::Result;
use serde_json::json;
use std::collections::BTreeMap;

pub fn write(land: &Land, fr: &Frames, chart: &Chart, t: &Targets) -> Result<()> {
    // frames from 3000 BFA to 1765, each weighted by the years until the next
    let ks: Vec<usize> = (0..fr.frames.len()).filter(|&k| fr.frames[k].year >= -3000 && fr.frames[k].year <= 1765).collect();
    let mut cells: BTreeMap<u32, Vec<usize>> = BTreeMap::new();
    for i in 0..land.n { let c = t.commoners1765[i]; if c != u32::MAX { cells.entry(c).or_default().push(i); } }
    let mut out = vec![];
    for (&c, g) in &cells {
        let tot: f64 = g.iter().map(|&i| land.km2[i] as f64).sum();
        if tot < 20_000.0 { continue; }
        // per frame: (year, share under any state, civ -> share)
        let mut rows: Vec<(i32, f64, BTreeMap<i32, f64>)> = vec![];
        for &k in &ks {
            let f = &fr.frames[k];
            let mut any = 0.0;
            let mut by: BTreeMap<i32, f64> = BTreeMap::new();
            for &i in g {
                let p = f.polity[i];
                if p == 0 { continue; }
                let pol = &f.polities[p as usize - 1];
                if pol.kind != Kind::Civ || pol.civ < 0 { continue; }
                let a = land.km2[i] as f64 / tot;
                any += a;
                *by.entry(pol.civ).or_default() += a;
            }
            rows.push((f.year, any, by));
        }
        if rows.is_empty() { continue; }
        let first_states = rows.iter().find(|r| r.1 >= 0.5).map(|r| r.0);
        // the 1765 ruler, and since when it has held half or more without a break
        let last = rows.last().unwrap();
        let ruler = last.2.iter().max_by(|a, b| a.1.partial_cmp(b.1).unwrap().then(b.0.cmp(a.0))).filter(|r| *r.1 >= 0.5).map(|r| *r.0);
        let ruler_since = ruler.map(|r| {
            let mut y = last.0;
            for row in rows.iter().rev() { if row.2.get(&r).copied().unwrap_or(0.0) >= 0.5 { y = row.0; } else { break; } }
            y
        });
        // the state that held half or more for the most years, and its first such year
        let mut years: BTreeMap<i32, (i32, i32)> = BTreeMap::new(); // civ -> (years, first year)
        for (n, row) in rows.iter().enumerate() {
            let span = rows.get(n + 1).map(|r| r.0 - row.0).unwrap_or(1);
            for (&civ, &s) in &row.2 { if s >= 0.5 { let e = years.entry(civ).or_insert((0, row.0)); e.0 += span; } }
        }
        let longest = years.iter().max_by(|a, b| a.1 .0.cmp(&b.1 .0).then(b.0.cmp(a.0))).map(|(&c, &v)| (c, v));
        let name = |civ: i32| fr.civs.get(civ as usize).map(|x| x.name.clone()).unwrap_or_default();
        let cl = &chart.langs[c as usize];
        out.push(json!({
            "chartId": cl.id, "name": cl.name, "chartBorn": cl.born,
            "km2OnDJsMap": tot.round(),
            "firstHalfUnderStates": first_states,
            "rulerIn1765": ruler.map(name),
            "rulerIn1765HeldItSince": ruler_since,
            "longestRuler": longest.map(|(c, _)| name(c)),
            "longestRulerYears": longest.map(|(_, v)| v.0),
            "longestRulerFirstYear": longest.map(|(_, v)| v.1),
        }));
    }
    let path = crate::grid::root().join("data/sim/standard-dates.json");
    std::fs::write(&path, crate::jsonord::to_string_pretty(&json!({
        "_readme": "Proposals only, read from DJ's yearly maps (not the run). For each chart language's land on DJ's 1765 commoners map (20,000 km2 or more): firstHalfUnderStates = first year half of it was inside named states; rulerIn1765 and since when it held half or more without a break; longestRuler = the state that held half or more for the most years from 3000 BFA, with those years and its first year. A standard language usually forms under a long-lasting state, so these are candidate birth years to compare with chartBorn. Nothing in data/languages.json is changed.",
        "languages": out,
    }))?)?;
    eprintln!("wrote {}", path.display());
    Ok(())
}
