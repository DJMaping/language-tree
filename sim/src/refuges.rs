//! Language refuges (DJ, 21 Dec 2026, map idea 13: "mountains, islands,
//! swamps where old languages survive"). A place is a refuge in a given
//! century when its people still speak what they spoke `WINDOW` years before,
//! while most of the land around it has changed speech in the same time: a
//! pocket the spreading languages went round.
//!
//! Earth grounding: Nichols' residual zones (Linguistic Diversity in Space and
//! Time, 1992; "Linguistic diversity and the first settlement of the New
//! World", 1990): the Caucasus, the Pyrenees (Basque under Celtic, Latin and
//! Spanish), the Himalaya, the Pacific Northwest, against spread zones such as
//! the Eurasian steppe where one family replaces another. The run already
//! makes rough ground resist a family's pull (sim.rs `family_pull_rough`), so
//! this map is also a check that the run makes refuges where Earth does: the
//! index gives each kind of ground's share of refuges against its share of
//! all land (above 1: refuges gather there).
//!
//!   andah-sim refuges <run> <year> <out.png>    one labelled map
//!   andah-sim refuges <run> all                 every century from 3000 BFA
//!                                               (and 1765), into data/sim/refuges/
//!
//! Writes nothing else. Changes no language.

use crate::bilingual::{family_name, family_rgb, wash, FROM_YEAR};
use crate::grid::*;
use crate::prep::Biome;
use crate::render::{font, text, year_label};
use crate::sim::{Run, Snapshot, NONE};
use anyhow::Result;
use image::{Rgb, RgbImage};
use serde_json::json;
use std::collections::BTreeMap;

const SCALE: u32 = 2;
const SEA: [u8; 3] = [196, 214, 230];
const EMPTY: [u8; 3] = [246, 245, 240];
const OUTLINE: [u8; 3] = [30, 26, 34];
/// how far back a place's speech is compared (years)
pub const WINDOW: i32 = 500;
/// the neighbourhood whose turnover is measured, in grid cells each way (about 330 km)
const REACH: usize = 8;
/// the share of the neighbourhood's people-held land that must have changed speech
const TURNOVER: f32 = 0.5;
/// a landmass smaller than this many cells counts as an island (about Madagascar's size)
const ISLAND_CELLS: u32 = 400;
/// highland from this height band up (0 lowest, 7 ice-capped peaks)
const HIGHLAND: u8 = 4;
/// Smallest pocket kept, in cells (about 16,000 km2 at the equator): a residual zone is a region, not a valley
/// (Nichols' smallest, the Pyrenees' Basque country, is about 20,000 km2).
const MIN_POCKET: usize = 10;
/// How far back a missing snapshot may be looked for (1765 has no 1265 to compare with; the run saved 1200).
const SLACK: i32 = 100;

pub const GROUNDS: [&str; 5] = ["highland", "island", "forest or jungle", "desert", "open lowland"];

pub fn ground(land: &Land, i: usize) -> usize {
    if land.band[i] >= HIGHLAND { return 0; }
    if land.mass_cells[land.mass[i] as usize] < ISLAND_CELLS { return 1; }
    match Biome::from(land.biome[i]) {
        Biome::Jungle | Biome::Boreal => 2,
        Biome::Desert => 3,
        _ => 4,
    }
}

/// Per cell: Some(true) a refuge, Some(false) lived in both years but not a refuge, None otherwise;
/// and per cell whether its speech changed in the window.
pub fn refuges(land: &Land, now: &Snapshot, then: &Snapshot) -> (Vec<Option<bool>>, Vec<bool>) {
    let lived = |s: &Snapshot, i: usize| s.main[i] != NONE && s.pop[i] > 0.0;
    let mut changed = vec![false; land.n];
    // summed-area tables over the grid of (lived in both years) and (changed), for the neighbourhood shares
    let mut both = vec![0u32; (GW + 1) * (GH + 1)];
    let mut chg = vec![0u32; (GW + 1) * (GH + 1)];
    let at = |x: usize, y: usize| y * (GW + 1) + x;
    let mut grid_both = vec![0u32; GW * GH];
    let mut grid_chg = vec![0u32; GW * GH];
    for i in 0..land.n {
        if !(lived(now, i) && lived(then, i)) { continue; }
        let g = land.y[i] as usize * GW + land.x[i] as usize;
        grid_both[g] = 1;
        if now.main[i] != then.main[i] { changed[i] = true; grid_chg[g] = 1; }
    }
    for y in 0..GH {
        for x in 0..GW {
            both[at(x + 1, y + 1)] = grid_both[y * GW + x] + both[at(x, y + 1)] + both[at(x + 1, y)] - both[at(x, y)];
            chg[at(x + 1, y + 1)] = grid_chg[y * GW + x] + chg[at(x, y + 1)] + chg[at(x + 1, y)] - chg[at(x, y)];
        }
    }
    let sum = |t: &[u32], x0: usize, y0: usize, x1: usize, y1: usize| t[at(x1, y1)] + t[at(x0, y0)] - t[at(x0, y1)] - t[at(x1, y0)];
    let mut out = vec![None; land.n];
    for i in 0..land.n {
        if !(lived(now, i) && lived(then, i)) { continue; }
        if changed[i] { out[i] = Some(false); continue; }
        let (x, y) = (land.x[i] as usize, land.y[i] as usize);
        let (x0, x1) = (x.saturating_sub(REACH), (x + REACH + 1).min(GW));
        let (y0, y1) = (y.saturating_sub(REACH), (y + REACH + 1).min(GH));
        let b = sum(&both, x0, y0, x1, y1);
        let c = sum(&chg, x0, y0, x1, y1);
        out[i] = Some(b > 8 && c as f32 / b as f32 >= TURNOVER);
    }
    open_up(land, now, &mut out);
    (out, changed)
}

/// Morphological opening (erode, then grow back inside the old refuge land) and a minimum pocket size.
/// Without it a stable language border beside a changed neighbour shows as a strip one or two cells
/// wide: the cell kept its speech and half its neighbourhood changed, but nothing went round it.
fn open_up(land: &Land, now: &Snapshot, out: &mut [Option<bool>]) {
    let mut nb = Vec::new();
    let core: Vec<bool> = (0..land.n).map(|i| {
        if out[i] != Some(true) { return false; }
        land.neighbours(i, &mut nb);
        // sea around a coast or a small island does not count against it: every land neighbour must
        // be the same refuge, and there must be at least five (fewer and a coastal strip passes as a pocket)
        nb.len() >= 5 && nb.iter().all(|&j| out[j] == Some(true) && now.main[j] == now.main[i])
    }).collect();
    let mut kept: Vec<bool> = (0..land.n).map(|i| {
        if out[i] != Some(true) { return false; }
        if core[i] { return true; }
        land.neighbours(i, &mut nb);
        nb.iter().any(|&j| core[j] && now.main[j] == now.main[i])
    }).collect();
    // drop pockets below MIN_POCKET
    let mut seen = vec![false; land.n];
    for s in 0..land.n {
        if seen[s] || !kept[s] { continue; }
        let mut comp = vec![s];
        let mut stack = vec![s];
        seen[s] = true;
        while let Some(i) = stack.pop() {
            land.neighbours(i, &mut nb);
            for &j in &nb {
                if !seen[j] && kept[j] && now.main[j] == now.main[s] { seen[j] = true; stack.push(j); comp.push(j); }
            }
        }
        if comp.len() < MIN_POCKET { for i in comp { kept[i] = false; } }
    }
    for i in 0..land.n {
        if out[i] == Some(true) && !kept[i] { out[i] = Some(false); }
    }
}

pub struct Pocket {
    pub people: String,
    pub family: String,
    pub cells: usize,
    pub km2: f64,
    pub ground: [f64; 5],
    pub x: f64,
    pub y: f64,
}

/// Connected pockets of refuge cells held by one stock, largest first.
pub fn pockets(run: &Run, land: &Land, now: &Snapshot, is: &[Option<bool>]) -> Vec<Pocket> {
    let mut seen = vec![false; land.n];
    let mut out = vec![];
    let mut nb = Vec::new();
    for s in 0..land.n {
        if seen[s] || is[s] != Some(true) { continue; }
        let st = now.main[s];
        let mut stack = vec![s];
        seen[s] = true;
        let mut p = Pocket { people: run.stocks[st as usize].name.clone(), family: family_name(run, st), cells: 0, km2: 0.0, ground: [0.0; 5], x: 0.0, y: 0.0 };
        while let Some(i) = stack.pop() {
            p.cells += 1;
            p.km2 += land.km2[i] as f64;
            p.ground[ground(land, i)] += land.km2[i] as f64;
            p.x += land.x[i] as f64;
            p.y += land.y[i] as f64;
            land.neighbours(i, &mut nb);
            for &j in &nb {
                if !seen[j] && is[j] == Some(true) && now.main[j] == st { seen[j] = true; stack.push(j); }
            }
        }
        p.x /= p.cells as f64;
        p.y /= p.cells as f64;
        out.push(p);
    }
    out.sort_by(|a, b| b.km2.partial_cmp(&a.km2).unwrap());
    out
}

/// Each kind of ground's share of land that kept its speech over the window against the share of all
/// lived land that did (1 = as stable as anywhere). Islands seldom count as refuges, since the land
/// around an island is mostly the island itself; this is their test (Nichols: islands keep old speech).
pub fn kept(land: &Land, is: &[Option<bool>], changed: &[bool]) -> [Option<f64>; 5] {
    let (mut all, mut k) = ([0.0f64; 5], [0.0f64; 5]);
    for i in 0..land.n {
        if is[i].is_none() { continue; }
        let g = ground(land, i);
        all[g] += land.km2[i] as f64;
        if !changed[i] { k[g] += land.km2[i] as f64; }
    }
    let (ta, tk) = (all.iter().sum::<f64>(), k.iter().sum::<f64>());
    std::array::from_fn(|g| if all[g] <= 0.0 || tk <= 0.0 { None } else { Some((k[g] / all[g]) / (tk / ta)) })
}

/// Each kind of ground's share of refuge land against its share of all lived land (1 = no preference).
pub fn enrichment(land: &Land, is: &[Option<bool>]) -> [Option<f64>; 5] {
    let (mut all, mut refu) = ([0.0f64; 5], [0.0f64; 5]);
    for i in 0..land.n {
        let Some(r) = is[i] else { continue };
        let g = ground(land, i);
        all[g] += land.km2[i] as f64;
        if r { refu[g] += land.km2[i] as f64; }
    }
    let (ta, tr) = (all.iter().sum::<f64>(), refu.iter().sum::<f64>());
    std::array::from_fn(|g| if all[g] <= 0.0 || tr <= 0.0 { None } else { Some((refu[g] / tr) / (all[g] / ta)) })
}

pub fn map(run: &Run, land: &Land, now: &Snapshot, is: &[Option<bool>], changed: &[bool]) -> RgbImage {
    let mut img = RgbImage::from_pixel(GW as u32 * SCALE, GH as u32 * SCALE, Rgb(SEA));
    for i in 0..land.n {
        let (x0, y0) = (land.x[i] as u32 * SCALE, land.y[i] as u32 * SCALE);
        let lived = now.main[i] != NONE && now.pop[i] > 0.0;
        let refuge = is[i] == Some(true);
        let right = if (land.x[i] as usize) + 1 < GW { land.idx(land.x[i] as usize + 1, land.y[i] as usize) } else { None };
        let below = if (land.y[i] as usize) + 1 < GH { land.idx(land.x[i] as usize, land.y[i] as usize + 1) } else { None };
        let edge = |j: Option<usize>| j.map(|j| (is[j] == Some(true)) != refuge).unwrap_or(refuge);
        let (er, eb) = (edge(right), edge(below));
        for dy in 0..SCALE {
            for dx in 0..SCALE {
                let mut c = if !lived { EMPTY } else if refuge { family_rgb(run, now.main[i]) }
                    // land the newcomers took: faint; land that kept its speech without being a pocket: fainter still
                    else if changed[i] { wash(family_rgb(run, now.main[i]), 0.7) } else { wash(family_rgb(run, now.main[i]), 0.85) };
                if refuge && ((er && dx == SCALE - 1) || (eb && dy == SCALE - 1)) { c = OUTLINE; }
                img.put_pixel(x0 + dx, y0 + dy, Rgb(c));
            }
        }
    }
    img
}

/// The snapshot `WINDOW` years before `year`, or the latest one up to `SLACK` years earlier still.
pub fn then_of(run: &Run, year: i32) -> Option<&Snapshot> {
    let want = year - WINDOW;
    run.snapshots.iter().filter(|s| s.year <= want && s.year >= want - SLACK).max_by_key(|s| s.year)
}

pub fn png(run: &Run, land: &Land, now: &Snapshot, path: &std::path::Path, labelled: bool) -> Result<Option<(Vec<Pocket>, [Option<f64>; 5], [Option<f64>; 5])>> {
    let Some(then) = then_of(run, now.year) else { return Ok(None) };
    let (is, changed) = refuges(land, now, then);
    let mut img = map(run, land, now, &is, &changed);
    let ps = pockets(run, land, now, &is);
    let en = enrichment(land, &is);
    let kp = kept(land, &is, &changed);
    if let Some(f) = font().filter(|_| labelled) {
        let ink = [20, 20, 30];
        text(&mut img, &f, 20, 14, 44.0, &year_label(now.year), ink);
        text(&mut img, &f, 20, 62, 20.0, &format!("Refuges: places that kept their speech for {WINDOW} years while most land around them changed"), ink);
        let mut y = 90;
        for (g, e) in GROUNDS.iter().zip(en.iter()) {
            if let Some(e) = e { text(&mut img, &f, 20, y, 16.0, &format!("{g}: {e:.1}x its share of the land"), ink); y += 19; }
        }
        y += 8;
        for p in ps.iter().take(10) {
            text(&mut img, &f, 20, y, 16.0, &format!("{} ({}): {:.0} km2", p.people, p.family, p.km2), ink);
            y += 19;
        }
    }
    img.save(path)?;
    Ok(Some((ps, en, kp)))
}

/// Every century from FROM_YEAR, and 1765, as data/sim/refuges/<year>.png and index.json.
pub fn all(run: &Run, land: &Land) -> Result<()> {
    let dir = out_dir().join("refuges");
    std::fs::create_dir_all(&dir)?;
    let mut years = vec![];
    for s in &run.snapshots {
        if s.year < FROM_YEAR || (s.year % 100 != 0 && s.year != 1765) { continue; }
        let file = format!("{}.png", s.year);
        let Some((ps, en, kp)) = png(run, land, s, &dir.join(&file), false)? else { continue };
        let total: f64 = ps.iter().map(|p| p.km2).sum();
        let mut by_family: BTreeMap<String, f64> = BTreeMap::new();
        for p in &ps { *by_family.entry(p.family.clone()).or_default() += p.km2; }
        years.push(json!({
            "year": s.year, "file": file, "since": then_of(run, s.year).map(|t| t.year),
            "refugeKm2": total.round(),
            "enrichment": GROUNDS.iter().zip(en.iter()).map(|(g, e)| json!({ "ground": g, "ratio": e.map(|x| (x * 100.0).round() / 100.0) })).collect::<Vec<_>>(),
            "kept": GROUNDS.iter().zip(kp.iter()).map(|(g, e)| json!({ "ground": g, "ratio": e.map(|x| (x * 100.0).round() / 100.0) })).collect::<Vec<_>>(),
            "byFamily": by_family.iter().map(|(f, k)| json!({ "family": f, "km2": k.round() })).collect::<Vec<_>>(),
            "pockets": ps.iter().take(15).map(|p| {
                let g = (0..5).max_by(|&a, &b| p.ground[a].partial_cmp(&p.ground[b]).unwrap()).unwrap();
                json!({ "people": p.people, "family": p.family, "km2": p.km2.round(), "ground": GROUNDS[g], "x": (p.x * 10.0).round() / 10.0, "y": (p.y * 10.0).round() / 10.0 })
            }).collect::<Vec<_>>(),
        }));
        eprintln!("{}", year_label(s.year));
    }
    std::fs::write(dir.join("index.json"), serde_json::to_string_pretty(&json!({
        "_readme": "Language refuges from the steered history run (sim/src/refuges.rs): a place is a refuge when its people speak what they spoke `window` years before (`since`: the year compared with) while at least `turnover` of the lived land within about 330 km changed speech, in a pocket at least `minPocket` cells across after strips are opened away (a core cell has at least five land neighbours, all the same refuge). enrichment = a kind of ground's share of refuge land over its share of all land lived in both years (above 1: refuges gather there; Nichols' residual zones predict highland and islands). kept = a kind of ground's share of land that kept its speech over the window against all land's (the island test: an island's surroundings are mostly itself, so it is seldom a refuge by turnover). pockets: connected refuge land of one people, x and y on the 1000x500 grid. Made by `andah-sim refuges steered all`; changes no language.",
        "window": WINDOW, "turnover": TURNOVER, "minPocket": MIN_POCKET, "years": years,
        "families": run.families.iter().enumerate().map(|(k, n)| json!({ "name": n, "rgb": run.stocks[k].rgb })).chain(std::iter::once(json!({ "name": "older peoples", "rgb": [160, 150, 135] }))).collect::<Vec<_>>(),
    }))?)?;
    Ok(())
}
