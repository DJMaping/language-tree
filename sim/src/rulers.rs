//! Rulers and ruled (DJ, 21 Dec 2026, map ideas 2 and 11): where the people
//! who rule a place speak another family's language than the people who live
//! there, and where the borders of rule and the borders of speech disagree.
//! Read straight from a run's snapshots: `ruler` is the speech of the state
//! that rules a cell on DJ's yearly maps (NONE where no state does), `main` the
//! speech of most of its people (sim.rs, Snapshot).
//!
//!   andah-sim rulers <run> <year> <out.png>    one labelled map
//!   andah-sim rulers <run> all                 every century from 3000 BFA,
//!                                              into data/sim/rulers/
//!
//! Writes nothing else. Changes no language.

use crate::bilingual::{family_name, family_rgb, wash, FROM_YEAR};
use crate::grid::*;
use crate::render::{font, text, year_label};
use crate::sim::{Run, Snapshot, NONE};
use anyhow::Result;
use image::{Rgb, RgbImage};
use serde_json::json;
use std::collections::HashMap;

const SCALE: u32 = 2;
const SEA: [u8; 3] = [196, 214, 230];
const EMPTY: [u8; 3] = [246, 245, 240];
const BORDER: [u8; 3] = [40, 36, 44];

/// The family of a cell's rulers, where they speak another family's language than its people.
pub fn foreign_rule(run: &Run, s: &Snapshot, i: usize) -> Option<u16> {
    let (r, m) = (s.ruler[i], s.main[i]);
    if r == NONE || m == NONE || s.pop[i] <= 0.0 { return None; }
    if family_name(run, r) == family_name(run, m) { None } else { Some(r) }
}

/// (rulers' family, people's family) -> (people, km2), largest first.
pub fn pairs(run: &Run, land: &Land, s: &Snapshot) -> Vec<(String, String, f64, f64)> {
    let mut m: HashMap<(String, String), (f64, f64)> = HashMap::new();
    for i in 0..land.n {
        let Some(r) = foreign_rule(run, s, i) else { continue };
        let e = m.entry((family_name(run, r), family_name(run, s.main[i]))).or_insert((0.0, 0.0));
        e.0 += s.pop[i] as f64;
        e.1 += land.km2[i] as f64;
    }
    let mut v: Vec<_> = m.into_iter().map(|((a, b), (p, k))| (a, b, p, k)).collect();
    v.sort_by(|x, y| y.2.partial_cmp(&x.2).unwrap().then(x.0.cmp(&y.0)).then(x.1.cmp(&y.1)));
    v
}

/// (people ruled at all, people ruled by another family, everyone)
pub fn totals(run: &Run, land: &Land, s: &Snapshot) -> (f64, f64, f64) {
    let (mut ruled, mut foreign, mut all) = (0.0, 0.0, 0.0);
    for i in 0..land.n {
        if s.main[i] == NONE { continue; }
        all += s.pop[i] as f64;
        if s.ruler[i] != NONE { ruled += s.pop[i] as f64; }
        if foreign_rule(run, s, i).is_some() { foreign += s.pop[i] as f64; }
    }
    (ruled, foreign, all)
}

pub fn map(run: &Run, land: &Land, s: &Snapshot) -> RgbImage {
    let mut img = RgbImage::from_pixel(GW as u32 * SCALE, GH as u32 * SCALE, Rgb(SEA));
    let fam = |st: u16| if st == NONE { String::new() } else { family_name(run, st) };
    for i in 0..land.n {
        let (x0, y0) = (land.x[i] as u32 * SCALE, land.y[i] as u32 * SCALE);
        let lived = s.main[i] != NONE && s.pop[i] > 0.0;
        let right = if (land.x[i] as usize) + 1 < GW { land.idx(land.x[i] as usize + 1, land.y[i] as usize) } else { None };
        let below = if (land.y[i] as usize) + 1 < GH { land.idx(land.x[i] as usize, land.y[i] as usize + 1) } else { None };
        // the edge of rule: the neighbour is ruled by another people, or one
        // side is ruled and the other not
        let edge = |j: Option<usize>| j.map(|j| (s.ruler[i] != NONE || s.ruler[j] != NONE) && fam(s.ruler[j]) != fam(s.ruler[i])).unwrap_or(false);
        let (er, eb) = (edge(right), edge(below));
        let foreign = foreign_rule(run, s, i);
        for dy in 0..SCALE {
            for dx in 0..SCALE {
                let (px, py) = (x0 + dx, y0 + dy);
                let mut c = if !lived { EMPTY } else {
                    let people = family_rgb(run, s.main[i]);
                    match foreign {
                        // dots in the rulers' colour over the people's own
                        Some(r) if px % 6 < 3 && py % 6 < 3 => family_rgb(run, r),
                        Some(_) => wash(people, 0.5),
                        None => wash(people, if s.ruler[i] != NONE { 0.45 } else { 0.72 }),
                    }
                };
                if (er && dx == SCALE - 1) || (eb && dy == SCALE - 1) { c = BORDER; }
                img.put_pixel(px, py, Rgb(c));
            }
        }
    }
    img
}

pub fn png(run: &Run, land: &Land, s: &Snapshot, path: &std::path::Path, labelled: bool) -> Result<Vec<(String, String, f64, f64)>> {
    let mut img = map(run, land, s);
    let ps = pairs(run, land, s);
    if let Some(f) = font().filter(|_| labelled) {
        let ink = [20, 20, 30];
        let (ruled, foreign, all) = totals(run, land, s);
        text(&mut img, &f, 20, 14, 44.0, &year_label(s.year), ink);
        text(&mut img, &f, 20, 62, 20.0, &format!("Rulers and ruled: {:.0}% of everyone is ruled by a state, {:.0}% by speakers of another family", ruled / all.max(1.0) * 100.0, foreign / all.max(1.0) * 100.0), ink);
        let mut y = 92;
        for (k, name) in run.families.iter().enumerate() {
            imageproc::drawing::draw_filled_rect_mut(&mut img, imageproc::rect::Rect::at(20, y).of_size(22, 16), Rgb(run.stocks[k].rgb));
            text(&mut img, &f, 48, y - 3, 18.0, name, ink);
            y += 21;
        }
        imageproc::drawing::draw_filled_rect_mut(&mut img, imageproc::rect::Rect::at(20, y).of_size(22, 16), Rgb([160, 150, 135]));
        text(&mut img, &f, 48, y - 3, 18.0, "older peoples", ink);
        y += 26;
        for line in ["Colour: what the people speak. Strong: inside a state; pale: no state.",
                     "Dots: the rulers speak another family's language (dots in theirs).",
                     "Dark lines: where rule changes hands. Where they cross a change",
                     "of colour, the border of rule and the border of speech disagree."] {
            text(&mut img, &f, 20, y, 16.0, line, ink);
            y += 18;
        }
        let mut yy = GH as i32 * SCALE as i32 - 30 - 21 * ps.len().min(8) as i32;
        text(&mut img, &f, 20, yy - 24, 18.0, "Ruled by speakers of another family (people, thousands)", ink);
        for (a, b, p, _) in ps.iter().take(8) {
            text(&mut img, &f, 20, yy, 17.0, &format!("{a} rulers over {b} speakers: {:.0}", p / 1000.0), ink);
            yy += 21;
        }
    }
    img.save(path)?;
    Ok(ps)
}

/// Every century from FROM_YEAR, as data/sim/rulers/<year>.png and index.json.
pub fn all(run: &Run, land: &Land) -> Result<()> {
    let dir = out_dir().join("rulers");
    std::fs::create_dir_all(&dir)?;
    let mut years = vec![];
    for s in &run.snapshots {
        if s.year < FROM_YEAR || (s.year % 100 != 0 && s.year != 1765) { continue; }
        let file = format!("{}.png", s.year);
        let ps = png(run, land, s, &dir.join(&file), false)?;
        let (ruled, foreign, all) = totals(run, land, s);
        years.push(json!({
            "year": s.year, "file": file,
            "ruledShare": (ruled / all.max(1.0) * 1000.0).round() / 1000.0,
            "foreignShare": (foreign / all.max(1.0) * 1000.0).round() / 1000.0,
            "pairs": ps.iter().take(12).map(|(a, b, p, k)| json!({ "rulers": a, "people": b, "people_count": p.round(), "km2": k.round() })).collect::<Vec<_>>(),
        }));
        eprintln!("{}", year_label(s.year));
    }
    std::fs::write(dir.join("index.json"), serde_json::to_string_pretty(&json!({
        "_readme": "Rulers and ruled from the steered history run (sim/src/rulers.rs): each cell's people's speech (main) against the speech of the state ruling it on DJ's yearly maps (ruler). Maps: the people's family as colour (strong inside a state, pale outside), dots in the rulers' colour where they speak another family's language, dark lines where rule changes hands. ruledShare = share of everyone inside a state; foreignShare = ruled by speakers of another family. Made by `andah-sim rulers steered all`; changes no language.",
        "years": years,
        "families": run.families.iter().enumerate().map(|(k, n)| json!({ "name": n, "rgb": run.stocks[k].rgb })).chain(std::iter::once(json!({ "name": "older peoples", "rgb": [160, 150, 135] }))).collect::<Vec<_>>(),
    }))?)?;
    Ok(())
}
