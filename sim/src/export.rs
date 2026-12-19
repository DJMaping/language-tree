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
    // the chart language whose line each run language belongs to
    let mut line_of: HashMap<u32, u32> = m.clone();
    for (&r, &c) in &m { names.insert(r, (chart.langs[c as usize].name.clone(), "chart")); }
    for (&r, &c) in &m {
        let mut p = h.langs[r as usize].parent;
        while let Some(pp) = p {
            if names.contains_key(&pp) { break; }
            names.insert(pp, (format!("Pre-{}", chart.langs[c as usize].name), "ancestor"));
            line_of.insert(pp, c);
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
    // Accents (DJ, 18 Dec 2026): in 1765, as on Earth in 2015, a state's people
    // learn its national language, and what differs inside it are accents.
    // A living language lying mostly (60%+) inside one state, of the same
    // family as that state's biggest language, is an accent of it. Languages
    // of other families stay languages (minorities like Basque).
    let mut accent_of: HashMap<u32, u32> = HashMap::new();
    {
        let fr: crate::prep::Frames = crate::prep::load("frames.bin")?;
        let last = run.snapshots.len() - 1;
        let s = &run.snapshots[last];
        let lab = &h.labels[last];
        if let Some(f) = fr.frames.iter().filter(|f| f.year <= s.year).last() {
            // how long each language's land has been under states: accents are
            // for developed (long-civilised) land; elsewhere a language inside a
            // state stays a language (DJ: less developed regions keep theirs)
            let mut mat: HashMap<u32, (f64, f64)> = HashMap::new();
            for i in 0..land.n {
                if lab[i] == u32::MAX { continue; }
                let e = mat.entry(lab[i]).or_default();
                e.0 += land.km2[i] as f64 * crate::sim::development(s.civ_years[i], s.settled_years[i], &run.params) as f64;
                e.1 += land.km2[i] as f64;
            }
            let mature = |l: u32| mat.get(&l).map(|e| e.0 / e.1 >= 0.6).unwrap_or(false);
            let mut in_pol: HashMap<(u32, u16), f64> = HashMap::new();
            let mut area: HashMap<u32, f64> = HashMap::new();
            let mut pop_in: HashMap<(u16, u32), f64> = HashMap::new();
            for i in 0..land.n {
                let l = lab[i];
                if l == u32::MAX { continue; }
                *area.entry(l).or_default() += land.km2[i] as f64;
                let pi = f.polity[i];
                if pi == 0 || f.polities[pi as usize - 1].kind != crate::prep::Kind::Civ { continue; }
                *in_pol.entry((l, pi)).or_default() += land.km2[i] as f64;
                *pop_in.entry((pi, l)).or_default() += s.pop[i] as f64;
            }
            let mut national: HashMap<u16, (u32, f64)> = HashMap::new();
            for (&(pi, l), &p) in &pop_in {
                let e = national.entry(pi).or_insert((l, -1.0));
                if p > e.1 { *e = (l, p); }
            }
            let fam = |l: u32| run.stocks[h.langs[l as usize].stock as usize].family;
            for (&(l, pi), &km) in &in_pol {
                if km < 0.6 * area[&l] { continue; }
                let Some(&(nat, _)) = national.get(&pi) else { continue };
                if nat != l && fam(nat).is_some() && fam(nat) == fam(l) && mature(l) { accent_of.insert(l, nat); }
            }
        }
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
            "accentOf": accent_of.get(&l.id).map(|n| format!("sim-{n}")),
        }));
    }
    std::fs::write(dir.join("languages.json"), serde_json::to_string(&json!({
        "_readme": "Languages found by the simulation (sim/). x, y on the 1000 x 500 grid. 'how': split from its parent, arrived (a people's speech new to the area), first (there at the start). 'knownToHistorians': share of its centuries spent inside a named state on DJ's maps. Names: 'chart' = matched to DJ's chart language on his maps; 'ancestor' = the run's ancestor of one; 'placeholder' = the nearest canon town, to be named properly. 'accentOf' (living languages only): in 1765 this is an accent of that state's national language, not a separate language (DJ: a modern country has one language with accents).",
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

    // The same contact for the word engine, in data/history/contact.json's
    // "map" shape, between chart languages: a run language stands for the
    // chart language of its line alive that century (its own, or that one's
    // ancestor then). Not wired in: the engine reads data/history/contact.json,
    // and replacing it needs DJ's go-ahead.
    let chart_at = |c: u32, year: i32| -> u32 {
        for a in chart.ancestors(c as usize) { if chart.langs[a].born <= year { return a as u32; } }
        chart.langs[c as usize].root as u32
    };
    let mut pop_at: HashMap<(u32, i32), f64> = HashMap::new();
    for l in &h.langs { for &(y, _, p) in &l.series { pop_at.insert((l.id, y), p as f64); } }
    let mut eng: HashMap<(u32, u32, &str, i32), (f64, f64)> = HashMap::new();
    for b in &batches {
        let from = b["from"].as_str().unwrap()[4..].parse::<u32>().unwrap();
        let to = b["to"].as_str().unwrap()[4..].parse::<u32>().unwrap();
        let (Some(&fc), Some(&tc)) = (line_of.get(&from), line_of.get(&to)) else { continue };
        let y = b["year"].as_i64().unwrap() as i32;
        let (fa, ta) = (chart_at(fc, y), chart_at(tc, y));
        if fa == ta { continue; }
        let kind = b["kind"].as_str().unwrap();
        let sp = b["speakers"].as_f64().unwrap();
        let e = eng.entry((fa, ta, kind, y)).or_default();
        e.0 += sp;
        e.1 = pop_at.get(&(to, y)).copied().unwrap_or(0.0);
    }
    let mut engine: Vec<Value> = eng.into_iter().map(|((fa, ta, kind, y), (sp, tot))| {
        let share = if tot > 0.0 { (sp / tot).min(1.0) } else { 0.0 };
        let (fi, ti) = (&chart.langs[fa as usize].id, &chart.langs[ta as usize].id);
        json!({
            "id": format!("sim:{kind}:{fi}:{ti}:{y}"),
            "fromId": fi, "toId": ti, "kind": kind,
            "from": y, "year": y + 50, "until": y + 100,
            "share": (share * 100.0).round() / 100.0,
            // one century's worth: about a third of what one batch for a whole
            // 300-year rule lent before, so long contact adds up slowly
            "strength": ((0.15 + share) * 0.33 * 100.0).round() / 100.0,
            "label": format!("from the simulation: {} {} {}, {}-{}", chart.langs[fa as usize].name, match kind { "substrate" => "under", "superstrate" => "ruling", _ => "beside" }, chart.langs[ta as usize].name, y, y + 100),
        })
    }).filter(|v| v["share"].as_f64().unwrap_or(0.0) >= 0.02).collect();
    engine.sort_by_key(|v| (v["from"].as_i64(), v["toId"].as_str().map(|s| s.to_string())));
    std::fs::write(dir.join("contact-for-engine.json"), serde_json::to_string_pretty(&json!({
        "_readme": "The run's contact between chart languages, century by century, in the shape of data/history/contact.json 'map' (kind, from, year, until, share, strength). Many small dated batches instead of one per arrow (DJ: words build up slowly from many sources). NOT wired in: copying it into data/history/contact.json needs DJ's go-ahead. Strength per batch is a first guess (sim/src/export.rs).",
        "map": engine,
    }))?)?;
    std::fs::write(dir.join("contact.json"), serde_json::to_string(&json!({
        "_readme": "Contact between languages, a batch per century per pair: substrate = the old speech of people who shifted; superstrate = rulers' speech over their subjects'; areal = a lasting minority beside the main speech. 'speakers' = people involved that century (the weight of the batch). Meant for the word engine as many small dated loan layers (DJ: words build up slowly from many sources); fromChart/toChart where both ends are chart languages.",
        "batches": batches,
    }))?)?;

    // labelled maps
    for (k, snap) in run.snapshots.iter().enumerate() {
        let y = snap.year;
        let full = y % 1000 == 0 || (y >= -3000 && y % 500 == 0) || [1560, 1765, -1200].contains(&y);
        // every century from 2000 BFA, at half size, in maps/century (DJ:
        // pictures century by century)
        let century = y >= -2000 && y % 100 == 0;
        if !full && !century { continue; }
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
        // the last map draws accents inside their national language (no border)
        let merged: Vec<u32>;
        let lab_k = if k == run.snapshots.len() - 1 {
            merged = h.labels[k].iter().map(|l| *accent_of.get(l).unwrap_or(l)).collect();
            &merged
        } else { &h.labels[k] };
        let file = format!("{}.png", crate::render::year_label(y).replace(' ', "_"));
        let full_path = dir.join("maps").join(&file);
        crate::render::century_png(run, land, snap, Some(lab_k), &labels, &full_path)?;
        if century {
            std::fs::create_dir_all(dir.join("maps").join("century"))?;
            let im = image::open(&full_path)?;
            let small = im.resize(im.width() / 2, im.height() / 2, image::imageops::FilterType::Triangle);
            // year first, zero-padded from 2000 BFA, so the files sort in order
            small.save(dir.join("maps").join("century").join(format!("{:04}_{}", y + 2000, file)))?;
        }
        if !full { std::fs::remove_file(&full_path)?; }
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
