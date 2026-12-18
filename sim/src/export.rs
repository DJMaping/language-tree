//! What a run leaves behind for DJ and the app, in data/sim/<run>/ (a new
//! folder: nothing else in data/ is touched).
//!
//!   languages.json   every language the run found that lasted (dates, parent,
//!                    family, where, how big; the chart language it became, if any)
//!   contact.json     dated contact between languages, century by century, as
//!                    small loan batches (substrate, superstrate, neighbours)
//!   canon-dates.json for each chart language the run matched: the run's dates
//!                    beside the chart's, as proposals for DJ to approve
//!   maps/<year>.png  labelled maps, every 500 years and at the key years

use crate::chart::{Chart, Targets};
use crate::grid::*;
use crate::langs::History;
use crate::sim::{Links, Run, NONE};
use anyhow::Result;
use serde_json::{json, Value};
use std::collections::HashMap;

/// A language worth listing: more than a flicker at a frontier.
pub fn notable(h: &History, id: u32) -> bool {
    let l = &h.langs[id as usize];
    let life = l.died.unwrap_or(crate::sim::END + 100) - l.born;
    l.max_km2 >= 8000.0 && (life >= 300 || l.died.is_none())
}

/// One-to-one matches between the run's languages and the chart's, from DJ's maps.
pub fn matches(land: &Land, h: &History, run: &Run, t: &Targets) -> HashMap<u32, u32> {
    let mut out: HashMap<u32, u32> = HashMap::new(); // run lang -> chart lang
    for (yr, tgt) in [(1765, &t.commoners1765), (1560, &t.ayuma1565)] {
        let Some(k) = run.snapshots.iter().position(|s| s.year == yr) else { continue };
        let lab = &h.labels[k];
        let mut ov: HashMap<(u32, u32), f64> = HashMap::new();
        for i in 0..land.n {
            if tgt[i] != u32::MAX && lab[i] != u32::MAX { *ov.entry((lab[i], tgt[i])).or_default() += land.km2[i] as f64; }
        }
        let mut pairs: Vec<_> = ov.into_iter().collect();
        pairs.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        let taken: std::collections::HashSet<u32> = out.values().cloned().collect();
        let mut used_c = taken;
        for ((r, c), _) in pairs {
            if out.contains_key(&r) || used_c.contains(&c) { continue; }
            out.insert(r, c);
            used_c.insert(c);
        }
    }
    out
}

pub fn nearest_city(cities: &[(String, String, usize, usize, bool)], x: f32, y: f32) -> String {
    cities
        .iter()
        .min_by(|a, b| {
            let da = (a.2 as f32 - x).powi(2) + (a.3 as f32 - y).powi(2);
            let db = (b.2 as f32 - x).powi(2) + (b.3 as f32 - y).powi(2);
            da.partial_cmp(&db).unwrap()
        })
        .map(|c| c.0.clone())
        .unwrap_or_default()
}

pub fn write(name: &str, run: &Run, h: &History, land: &Land, links: &Links, chart: &Chart, t: &Targets) -> Result<()> {
    let dir = out_dir().join(name);
    std::fs::create_dir_all(dir.join("maps"))?;
    let cities = crate::config::cities()?;
    let m = matches(land, h, run, t);
    // a name for every listed language: the chart's, else "Pre-<chart>" for an
    // ancestor of a chart language, else a placeholder from the nearest canon town
    let mut names: HashMap<u32, (String, &'static str)> = HashMap::new();
    for (&r, &c) in &m { names.insert(r, (chart.langs[c as usize].name.clone(), "chart")); }
    for (&r, &c) in &m {
        let mut p = h.langs[r as usize].parent;
        while let Some(pp) = p {
            if names.contains_key(&pp) { break; }
            names.insert(pp, (format!("Pre-{}", chart.langs[c as usize].name), "ancestor"));
            p = h.langs[pp as usize].parent;
        }
    }
    // how much of its life Andah's historians could see each language
    let mut seen: HashMap<u32, (u32, u32)> = HashMap::new();
    for (k, s) in run.snapshots.iter().enumerate() {
        let mut this: HashMap<u32, bool> = HashMap::new();
        for (i, &l) in h.labels[k].iter().enumerate() {
            if l == u32::MAX { continue; }
            let e = this.entry(l).or_insert(false);
            if s.known[i] { *e = true; }
        }
        for (l, kn) in this { let e = seen.entry(l).or_default(); e.0 += 1; if kn { e.1 += 1; } }
    }
    let mut list = vec![];
    for l in &h.langs {
        if !notable(h, l.id) && !names.contains_key(&l.id) { continue; }
        let stock = &run.stocks[l.stock as usize];
        let (nm, src) = names.get(&l.id).cloned().unwrap_or_else(|| (format!("{} speech", nearest_city(&cities, l.x, l.y)), "placeholder"));
        // how much of its life Andah's historians could see it (inside a named state)
        let known = seen.get(&l.id).map(|&(a, b)| b as f32 / a.max(1) as f32).unwrap_or(0.0);
        list.push(json!({
            "id": format!("sim-{}", l.id),
            "name": nm,
            "nameFrom": src,
            "chartId": m.get(&l.id).map(|&c| chart.langs[c as usize].id.clone()),
            "family": stock.family.map(|f| run.families[f].clone()),
            "people": if stock.family.is_none() { Some(stock.name.clone()) } else { None },
            "born": l.born,
            "died": l.died,
            "parent": l.parent.map(|p| format!("sim-{p}")),
            "how": l.how,
            "maxKm2": l.max_km2.round(),
            "maxYear": l.max_year,
            "maxSpeakers": l.max_pop.round(),
            "x": l.x, "y": l.y,
            "knownToHistorians": (known * 100.0).round() / 100.0,
        }));
    }
    std::fs::write(dir.join("languages.json"), serde_json::to_string(&json!({
        "_readme": "Languages found by the simulation (sim/). x, y on the 1000 x 500 grid. 'how': split from its parent, arrived (a people's speech new to the area), first (there at the start). 'knownToHistorians': share of its centuries spent inside a named state on DJ's maps. Names: 'chart' = matched to DJ's chart language on his maps; 'ancestor' = the run's ancestor of one; 'placeholder' = the nearest canon town, to be named properly.",
        "run": name,
        "params": run.params,
        "languages": list,
    }))?)?;

    // contact, aggregated: (century, to language, from stock, kind)
    let mut agg: HashMap<(i32, u32, u16, u8), (f64, usize)> = HashMap::new();
    let snap_of: HashMap<i32, usize> = run.snapshots.iter().enumerate().map(|(k, s)| (s.year, k)).collect();
    for c in &run.contact {
        let cy = c.year - (c.year - crate::sim::START).rem_euclid(100);
        let Some(&k) = snap_of.get(&cy) else { continue };
        let li = land.of_grid[c.y as usize * GW + c.x as usize];
        if li == u32::MAX { continue; }
        let to = h.labels[k][li as usize];
        if to == u32::MAX { continue; }
        let e = agg.entry((cy, to, c.from, c.kind)).or_insert((0.0, li as usize));
        e.0 += c.weight as f64;
    }
    // the giving language: the nearest place where the giving stock is spoken
    let mut batches = vec![];
    for ((cy, to, from_stock, kind), (wt, cell)) in agg {
        if wt < 20_000.0 { continue; }
        let k = snap_of[&cy];
        let s = &run.snapshots[k];
        let from = nearest_lang(land, links, &h.labels[k], &s.main, cell, from_stock);
        let Some(from) = from else { continue };
        if from == to { continue; }
        batches.push(json!({
            "year": cy,
            "until": cy + 100,
            "from": format!("sim-{from}"),
            "to": format!("sim-{to}"),
            "fromName": names.get(&from).map(|n| n.0.clone()),
            "toName": names.get(&to).map(|n| n.0.clone()),
            "fromChart": m.get(&from).map(|&c| chart.langs[c as usize].id.clone()),
            "toChart": m.get(&to).map(|&c| chart.langs[c as usize].id.clone()),
            "kind": (["substrate", "superstrate", "areal"])[kind as usize],
            "speakers": wt.round(),
        }));
    }
    batches.sort_by_key(|b| (b["year"].as_i64(), b["to"].as_str().map(|s| s.to_string())));
    std::fs::write(dir.join("contact.json"), serde_json::to_string(&json!({
        "_readme": "Contact between languages, a batch per century per pair: substrate = the old speech of people who shifted; superstrate = rulers' speech over their subjects'; areal = a lasting minority beside the main speech. 'speakers' = people involved that century (the weight of the batch). Meant for the word engine as many small dated loan layers (DJ: words build up slowly from many sources); fromChart/toChart where both ends are chart languages.",
        "batches": batches,
    }))?)?;

    // labelled maps
    for (k, snap) in run.snapshots.iter().enumerate() {
        let y = snap.year;
        if !(y % 1000 == 0 || (y >= -3000 && y % 500 == 0) || [1560, 1765, -1200].contains(&y)) { continue; }
        let mut acc: HashMap<u32, (f64, f64, f64)> = HashMap::new();
        for (i, &l) in h.labels[k].iter().enumerate() {
            if l == u32::MAX { continue; }
            let e = acc.entry(l).or_default();
            let km = land.km2[i] as f64;
            e.0 += km; e.1 += land.x[i] as f64 * km; e.2 += land.y[i] as f64 * km;
        }
        let mut big: Vec<(u32, f64, f64, f64)> = acc.into_iter().map(|(l, (km, sx, sy))| (l, km, sx / km, sy / km)).collect();
        big.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        let mut labels = vec![];
        let mut placed: Vec<(f64, f64)> = vec![];
        for (l, km, x, yy) in big.into_iter().take(160) {
            if km < 60_000.0 { break; }
            if placed.iter().any(|p| (p.0 - x).abs() < 28.0 && (p.1 - yy).abs() < 7.0) { continue; }
            placed.push((x, yy));
            let nm = names.get(&l).map(|n| n.0.clone()).unwrap_or_else(|| format!("{} speech", nearest_city(&cities, x as f32, yy as f32)));
            labels.push(((x - 12.0) as i32, yy as i32, nm));
        }
        crate::render::century_png(run, land, snap, Some(&h.labels[k]), &labels, &dir.join("maps").join(format!("{}.png", crate::render::year_label(y).replace(' ', "_"))))?;
    }

    // canon date proposals: when each chart language's own line began in the
    // run (the earliest ancestor that is not also an ancestor of another chart
    // language), and the line it split from
    let mut desc: HashMap<u32, usize> = HashMap::new();
    for &r in m.keys() {
        let mut p = Some(r);
        while let Some(x) = p { *desc.entry(x).or_default() += 1; p = h.langs[x as usize].parent; }
    }
    let mut props = vec![];
    for (&r, &c) in &m {
        let cl = &chart.langs[c as usize];
        let mut own = r;
        while let Some(p) = h.langs[own as usize].parent {
            if desc.get(&p).copied().unwrap_or(0) > 1 { break; }
            own = p;
        }
        let shared = h.langs[own as usize].parent;
        let shared_children: Vec<String> = m.iter().filter(|(&rr, _)| rr != r && shared.map(|s| { let mut q = Some(rr); let mut hit = false; while let Some(x) = q { if x == s { hit = true; break; } q = h.langs[x as usize].parent; } hit }).unwrap_or(false)).map(|(_, &cc)| chart.langs[cc as usize].name.clone()).take(6).collect();
        let began = h.langs[own as usize].born;
        let how = h.langs[own as usize].how.as_str();
        // a date is evidence only if the run made it: not the run's first year,
        // and not the steering toward DJ's maps (1300 on in a steered run)
        let evidence = if how == "first" || began <= crate::sim::START {
            "none: the line goes back to the run's start"
        } else if run.params.steer && began >= crate::sim::STEER_AYUMA.0 {
            "none: the line began while the run was being steered toward DJ's maps"
        } else { "run" };
        props.push(json!({
            "chartId": cl.id, "name": cl.name,
            "evidence": evidence,
            "chartBorn": cl.born,
            "runLineBegins": h.langs[own as usize].born,
            "runLineBeganHow": h.langs[own as usize].how,
            "runLatestSplit": h.langs[r as usize].born,
            "splitFromLineOf": shared_children,
            "chartParent": cl.parent.map(|p| chart.langs[p].id.clone()),
        }));
    }
    props.sort_by_key(|p| p["chartId"].as_str().map(|s| s.to_string()));
    std::fs::write(dir.join("canon-dates.json"), serde_json::to_string_pretty(&json!({
        "_readme": "Proposals only (DJ: write the dates of canon languages as proposals to approve). Use only entries whose evidence is \"run\"; the others are listed so nothing is silently missing. For each chart language the run matched on DJ's maps: runLineBegins = when its own line began in the run (the earliest ancestor shared with no other chart language), beside the chart's date; splitFromLineOf = chart languages whose lines it split from then; runLatestSplit = its last split (late ones are often the steering toward DJ's 1765 map drawing his borders, not history). Nothing in data/languages.json is changed.",
        "proposals": props,
    }))?)?;
    Ok(())
}

fn nearest_lang(land: &Land, links: &Links, lab: &[u32], main: &[u16], start: usize, stock: u16) -> Option<u32> {
    let mut seen = std::collections::HashSet::new();
    let mut q = std::collections::VecDeque::new();
    q.push_back((start, 0));
    seen.insert(start);
    while let Some((i, d)) = q.pop_front() {
        if main[i] == stock && lab[i] != u32::MAX { return Some(lab[i]); }
        if d > 60 { continue; }
        for e in links.start[i] as usize..links.start[i + 1] as usize {
            let j = links.to[e] as usize;
            if seen.insert(j) { q.push_back((j, d + 1)); }
        }
    }
    let _ = (land, NONE);
    None
}

pub fn _unused(_: Value) {}
