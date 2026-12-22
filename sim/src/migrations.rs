//! Migration arrows (DJ, 21 Dec 2026, map idea 14: "where each family came
//! from"). For every family, the centre of its speakers on each landmass,
//! century by century, joined into tracks: the arrows a historical atlas draws
//! for the Bantu expansion or the Indo-European spread, here measured from the
//! run instead of drawn by hand. A family that reaches a new landmass gets an
//! arrow from its nearest earlier centre (a crossing by sea).
//!
//! Earth grounding: centres of gravity of language families are how
//! homelands are argued (Sapir 1916, the "centre of gravity" principle: the
//! homeland lies where the family is most diverse, which a moving centre of
//! speakers shows as the place the tracks start from); the arrows show the
//! spread, not a claim that a people moved wholesale (language spread by
//! shift is the usual case, Renfrew 1987, Bellwood 2005).
//!
//!   andah-sim migrations <run> <year> <out.png>   one labelled map (tracks up to that year)
//!   andah-sim migrations <run> all                every century from 3000 BFA (and 1765)
//!                                                 into data/sim/migrations/, with every track
//!
//! Writes nothing else. Changes no language.

use crate::bilingual::{family_name, family_rgb, wash, FROM_YEAR};
use crate::grid::*;
use crate::render::{font, text, year_label};
use crate::sim::{Run, Snapshot, NONE};
use anyhow::Result;
use image::{Rgb, RgbImage};
use serde_json::json;
use std::collections::BTreeMap;

const SCALE: u32 = 2;
const SEA: [u8; 3] = [196, 214, 230];
const EMPTY: [u8; 3] = [246, 245, 240];
/// a family's people on a landmass count as a centre of their own past this share of the family
const MIN_SHARE: f64 = 0.05;
/// tracks drawn on a year's map reach back this far
const TRAIL: i32 = 1500;
/// Longest believable century step on one landmass, km. Earth's fast spreads run well under this
/// (Bantu ~1-2 km a year, the Turkic steppe and Arabic conquests at most ~1,000 km a century for the
/// speakers' centre); a longer jump is the centre flipping between two groups, not a move.
const MAX_STEP_KM: f64 = 1500.0;
/// Longest believable sea crossing, km: the Polynesian voyages reached ~4,000 km (Marquesas to Hawaii).
const MAX_CROSSING_KM: f64 = 4000.0;

/// A family's centre of speakers on one landmass in one year (grid coordinates).
#[derive(Clone, Debug)]
pub struct Centre { pub family: String, pub mass: u32, pub x: f64, pub y: f64, pub people: f64 }

/// Population-weighted centres per (family, landmass), x as a circular mean (the map wraps east-west).
pub fn centres(run: &Run, land: &Land, s: &Snapshot) -> Vec<Centre> {
    // (family, mass) -> (sum cos, sum sin, sum y, people)
    let mut acc: BTreeMap<(String, u32), (f64, f64, f64, f64)> = BTreeMap::new();
    let mut fam_total: BTreeMap<String, f64> = BTreeMap::new();
    for i in 0..land.n {
        if s.main[i] == NONE || s.pop[i] <= 0.0 { continue; }
        let st = s.main[i];
        if run.stocks[st as usize].family.is_none() { continue; }
        let f = family_name(run, st);
        let w = s.pop[i] as f64;
        let a = land.x[i] as f64 / GW as f64 * std::f64::consts::TAU;
        let e = acc.entry((f.clone(), land.mass[i])).or_insert((0.0, 0.0, 0.0, 0.0));
        e.0 += a.cos() * w; e.1 += a.sin() * w; e.2 += land.y[i] as f64 * w; e.3 += w;
        *fam_total.entry(f).or_default() += w;
    }
    acc.into_iter().filter(|((f, _), v)| v.3 >= MIN_SHARE * fam_total[f]).map(|((family, mass), (c, sn, y, w))| {
        let x = (sn.atan2(c).rem_euclid(std::f64::consts::TAU)) / std::f64::consts::TAU * GW as f64;
        Centre { family, mass, x, y: y / w, people: w }
    }).collect()
}

/// Shortest east-west step from a to b on the wrapping map.
fn dx(a: f64, b: f64) -> f64 {
    let d = b - a;
    if d > GW as f64 / 2.0 { d - GW as f64 } else if d < -(GW as f64) / 2.0 { d + GW as f64 } else { d }
}

/// Ground distance between two grid points, km.
fn km(from: (f64, f64), to: (f64, f64)) -> f64 {
    let lat = (90.0 - (to.1 + 0.5) * 180.0 / GH as f64).to_radians();
    (dx(from.0, to.0) * 360.0 / GW as f64 * lat.cos()).hypot((to.1 - from.1) * 180.0 / GH as f64) * KM_PER_DEG
}

/// One step of a track: from a centre to the same family's centre a century later.
#[derive(Clone, Debug)]
pub struct Step { pub family: String, pub from: (f64, f64), pub to: (f64, f64), pub year: i32, pub people: f64, pub crossing: bool }

/// Every step from the first snapshot to the last: same family and landmass a century on; a new landmass from the nearest earlier centre.
pub fn steps(run: &Run, land: &Land) -> Vec<Step> {
    let mut out = vec![];
    let mut prev: Vec<Centre> = vec![];
    for s in run.snapshots.iter().filter(|s| s.year >= FROM_YEAR - TRAIL && (s.year % 100 == 0 || s.year == 1765)) {
        let now = centres(run, land, s);
        for c in &now {
            let same = prev.iter().find(|p| p.family == c.family && p.mass == c.mass);
            let (from, crossing) = match same {
                Some(p) => ((p.x, p.y), false),
                None => match prev.iter().filter(|p| p.family == c.family).min_by(|a, b| {
                    let da = dx(a.x, c.x).hypot(a.y - c.y);
                    let db = dx(b.x, c.x).hypot(b.y - c.y);
                    da.partial_cmp(&db).unwrap()
                }) {
                    Some(p) => ((p.x, p.y), true),
                    None => continue,
                },
            };
            // a jump past what people walk or sail in a century: a new group whose origin is unclear, no arrow
            if km(from, (c.x, c.y)) > if crossing { MAX_CROSSING_KM } else { MAX_STEP_KM } { continue; }
            out.push(Step { family: c.family.clone(), from, to: (c.x, c.y), year: s.year, people: c.people, crossing });
        }
        prev = now;
    }
    out
}

fn line(img: &mut RgbImage, (x0, y0): (f64, f64), (x1, y1): (f64, f64), width: f64, c: [u8; 3], dashed: bool) {
    // the shorter way round the wrapping map
    let x1 = x0 + dx(x0, x1);
    let (sx0, sy0, sx1, sy1) = (x0 * SCALE as f64, y0 * SCALE as f64, x1 * SCALE as f64, y1 * SCALE as f64);
    let len = (sx1 - sx0).hypot(sy1 - sy0).max(1.0);
    let n = len.ceil() as usize;
    let r = (width / 2.0).max(0.6);
    for k in 0..=n {
        if dashed && (k / 6) % 2 == 1 { continue; }
        let t = k as f64 / n as f64;
        let (px, py) = (sx0 + (sx1 - sx0) * t, sy0 + (sy1 - sy0) * t);
        let ri = r.ceil() as i64;
        for oy in -ri..=ri {
            for ox in -ri..=ri {
                if ((ox * ox + oy * oy) as f64) > r * r { continue; }
                let (qx, qy) = ((px as i64 + ox).rem_euclid(img.width() as i64), py as i64 + oy);
                if qy < 0 || qy >= img.height() as i64 { continue; }
                img.put_pixel(qx as u32, qy as u32, Rgb(c));
            }
        }
    }
}

fn arrowhead(img: &mut RgbImage, from: (f64, f64), to: (f64, f64), c: [u8; 3]) {
    let (vx, vy) = (dx(from.0, to.0), to.1 - from.1);
    let l = vx.hypot(vy);
    if l < 0.5 { return; }
    let (vx, vy) = (vx / l, vy / l);
    let size = 3.0;
    for side in [-1.0f64, 1.0] {
        let back = (to.0 - vx * size - vy * size * 0.6 * side, to.1 - vy * size + vx * size * 0.6 * side);
        line(img, back, to, 1.5, c, false);
    }
}

fn darken(c: [u8; 3], k: f32) -> [u8; 3] { c.map(|v| (v as f32 * k) as u8) }

pub fn map(run: &Run, land: &Land, s: &Snapshot, all_steps: &[Step]) -> RgbImage {
    let mut img = RgbImage::from_pixel(GW as u32 * SCALE, GH as u32 * SCALE, Rgb(SEA));
    for i in 0..land.n {
        let lived = s.main[i] != NONE && s.pop[i] > 0.0;
        let c = if lived { wash(family_rgb(run, s.main[i]), 0.78) } else { EMPTY };
        for dy in 0..SCALE { for dx_ in 0..SCALE { img.put_pixel(land.x[i] as u32 * SCALE + dx_, land.y[i] as u32 * SCALE + dy, Rgb(c)); } }
    }
    let colour: BTreeMap<&str, [u8; 3]> = run.families.iter().enumerate().map(|(k, n)| (n.as_str(), run.stocks[k].rgb)).collect();
    let max_people = all_steps.iter().map(|x| x.people).fold(1.0, f64::max);
    for st in all_steps.iter().filter(|x| x.year <= s.year && x.year > s.year - TRAIL) {
        let c = darken(*colour.get(st.family.as_str()).unwrap_or(&[90, 90, 90]), 0.7);
        let w = 1.0 + 4.0 * (st.people / max_people).sqrt();
        line(&mut img, st.from, st.to, w, c, st.crossing);
    }
    for st in all_steps.iter().filter(|x| x.year == s.year) {
        let c = darken(*colour.get(st.family.as_str()).unwrap_or(&[90, 90, 90]), 0.5);
        arrowhead(&mut img, st.from, st.to, c);
    }
    img
}

pub fn png(run: &Run, land: &Land, s: &Snapshot, all_steps: &[Step], path: &std::path::Path, labelled: bool) -> Result<()> {
    let mut img = map(run, land, s, all_steps);
    if let Some(f) = font().filter(|_| labelled) {
        let ink = [20, 20, 30];
        text(&mut img, &f, 20, 14, 44.0, &year_label(s.year), ink);
        text(&mut img, &f, 20, 62, 20.0, &format!("Where each family's speakers moved, the last {TRAIL} years: wider = more people; dashed = across the sea"), ink);
    }
    img.save(path)?;
    Ok(())
}

/// Every century from FROM_YEAR, and 1765, as data/sim/migrations/<year>.png, and index.json with every track.
pub fn all(run: &Run, land: &Land) -> Result<()> {
    let dir = out_dir().join("migrations");
    std::fs::create_dir_all(&dir)?;
    let st = steps(run, land);
    let mut years = vec![];
    for s in &run.snapshots {
        if s.year < FROM_YEAR || (s.year % 100 != 0 && s.year != 1765) { continue; }
        let file = format!("{}.png", s.year);
        png(run, land, s, &st, &dir.join(&file), false)?;
        // the century's biggest moves (km on the ground, from the grid's degrees)
        let mut moves: Vec<_> = st.iter().filter(|x| x.year == s.year).map(|x| (x, km(x.from, x.to))).collect();
        moves.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        years.push(json!({
            "year": s.year, "file": file,
            "moves": moves.iter().take(12).map(|(x, km)| json!({ "family": x.family, "km": km.round(), "people": x.people.round(), "crossing": x.crossing })).collect::<Vec<_>>(),
        }));
        eprintln!("{}", year_label(s.year));
    }
    std::fs::write(dir.join("index.json"), serde_json::to_string_pretty(&json!({
        "_readme": "Migration arrows from the steered history run (sim/src/migrations.rs): every family's population-weighted centre of speakers on each landmass (where it holds at least minShare of the family), joined century to century; a family new to a landmass is joined to its nearest earlier centre (crossing). Steps longer than maxStepKm on one landmass, or maxCrossingKm by sea, are dropped as a centre flipping between groups. Each map draws the last `trail` years of tracks. tracks: every step, x and y on the 1000x500 grid. Made by `andah-sim migrations steered all`; changes no language.",
        "minShare": MIN_SHARE, "trail": TRAIL, "maxStepKm": MAX_STEP_KM, "maxCrossingKm": MAX_CROSSING_KM, "years": years,
        "tracks": st.iter().map(|x| json!({ "family": x.family, "year": x.year, "from": [(x.from.0 * 10.0).round() / 10.0, (x.from.1 * 10.0).round() / 10.0], "to": [(x.to.0 * 10.0).round() / 10.0, (x.to.1 * 10.0).round() / 10.0], "people": x.people.round(), "crossing": x.crossing })).collect::<Vec<_>>(),
        "families": run.families.iter().enumerate().map(|(k, n)| json!({ "name": n, "rgb": run.stocks[k].rgb })).collect::<Vec<_>>(),
    }))?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wraps_the_short_way() {
        assert_eq!(dx(990.0, 10.0), 20.0);
        assert_eq!(dx(10.0, 990.0), -20.0);
        assert_eq!(dx(100.0, 300.0), 200.0);
    }
}
