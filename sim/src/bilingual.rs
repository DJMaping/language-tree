//! Bilingual zones (DJ, 21 Dec 2026, map idea 1): where most people speak two
//! languages. Read straight from a run's snapshots: each place keeps its main
//! speech community and a second one with its share (sim.rs, Snapshot). A
//! place counts as bilingual when its second community is at least
//! `MIN_SHARE` of the people there; the map draws it in stripes of the two
//! families, the second family's stripe as wide as its share.
//!
//!   andah-sim bilingual <run> <year> <out.png>    one map
//!   andah-sim bilingual <run> all                 every century from 3000 BFA,
//!                                                 into data/sim/bilingual/
//!
//! Writes nothing else. Changes no language.

use crate::grid::*;
use crate::render::{font, text, year_label};
use crate::sim::{Run, Snapshot, NONE};
use anyhow::Result;
use image::{Rgb, RgbImage};
use serde_json::json;
use std::collections::HashMap;

/// the share of a place's people in its second community that makes it bilingual
pub const MIN_SHARE: f32 = 0.15;
/// first year written by `all`
pub const FROM_YEAR: i32 = -3000;
const SCALE: u32 = 2;
/// stripes run diagonally with this period in pixels
const PERIOD: u32 = 8;
const SEA: [u8; 3] = [196, 214, 230];
const EMPTY: [u8; 3] = [246, 245, 240];

pub fn family_name(run: &Run, stock: u16) -> String {
    let st = &run.stocks[stock as usize];
    match st.family { Some(f) => run.families[f].clone(), None => "older peoples".into() }
}

pub fn family_rgb(run: &Run, stock: u16) -> [u8; 3] {
    let st = &run.stocks[stock as usize];
    // the older peoples each have their own colour in the run; on this map they
    // share one, so the families stand out
    match st.family { Some(_) => st.rgb, None => [160, 150, 135] }
}

pub fn wash(c: [u8; 3], k: f32) -> [u8; 3] {
    [0, 1, 2].map(|i| (c[i] as f32 * (1.0 - k) + 238.0 * k) as u8)
}

pub fn is_bilingual(s: &Snapshot, i: usize) -> bool {
    s.main[i] != NONE && s.pop[i] > 0.0 && s.second[i] != NONE && s.second_share[i] >= MIN_SHARE
}

/// One pair of families living together: (main family, second family) -> (people, km2).
pub fn pairs(run: &Run, land: &Land, s: &Snapshot) -> Vec<(String, String, f64, f64)> {
    let mut m: HashMap<(String, String), (f64, f64)> = HashMap::new();
    for i in 0..land.n {
        if !is_bilingual(s, i) { continue; }
        let k = (family_name(run, s.main[i]), family_name(run, s.second[i]));
        let e = m.entry(k).or_insert((0.0, 0.0));
        e.0 += (s.pop[i] * s.second_share[i]) as f64;
        e.1 += land.km2[i] as f64;
    }
    let mut v: Vec<_> = m.into_iter().map(|((a, b), (p, k))| (a, b, p, k)).collect();
    v.sort_by(|x, y| y.2.partial_cmp(&x.2).unwrap().then(x.0.cmp(&y.0)).then(x.1.cmp(&y.1)));
    v
}

pub fn map(run: &Run, land: &Land, s: &Snapshot) -> RgbImage {
    let mut img = RgbImage::from_pixel(GW as u32 * SCALE, GH as u32 * SCALE, Rgb(SEA));
    for i in 0..land.n {
        let (x0, y0) = (land.x[i] as u32 * SCALE, land.y[i] as u32 * SCALE);
        let lived = s.main[i] != NONE && s.pop[i] > 0.0;
        for dy in 0..SCALE {
            for dx in 0..SCALE {
                let (px, py) = (x0 + dx, y0 + dy);
                let c = if !lived { EMPTY } else if is_bilingual(s, i) {
                    // the second family's stripe is as wide as its share
                    let w = ((s.second_share[i] * PERIOD as f32).round() as u32).clamp(1, PERIOD / 2);
                    let (a, b) = (family_rgb(run, s.main[i]), family_rgb(run, s.second[i]));
                    // two peoples of one colour (two older peoples, or two
                    // languages of one family): a quiet stripe of a darker shade,
                    // so their many small borders do not cover the map
                    let (a, b) = if a == b { (wash(a, 0.6), wash(a, 0.25)) } else { (a, b) };
                    if (px + py) % PERIOD < w { b } else { a }
                } else {
                    wash(family_rgb(run, s.main[i]), 0.72)
                };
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
        text(&mut img, &f, 20, 14, 44.0, &year_label(s.year), ink);
        let (mut people, mut bil) = (0.0f64, 0.0f64);
        for i in 0..land.n { if s.main[i] != NONE { people += s.pop[i] as f64; if is_bilingual(s, i) { bil += s.pop[i] as f64; } } }
        text(&mut img, &f, 20, 62, 20.0, &format!("Where people speak two languages: {:.0}% of everyone lives in a bilingual place", bil / people.max(1.0) * 100.0), ink);
        let mut y = 92;
        for (k, name) in run.families.iter().enumerate() {
            imageproc::drawing::draw_filled_rect_mut(&mut img, imageproc::rect::Rect::at(20, y).of_size(22, 16), Rgb(run.stocks[k].rgb));
            text(&mut img, &f, 48, y - 3, 18.0, name, ink);
            y += 21;
        }
        imageproc::drawing::draw_filled_rect_mut(&mut img, imageproc::rect::Rect::at(20, y).of_size(22, 16), Rgb([160, 150, 135]));
        text(&mut img, &f, 48, y - 3, 18.0, "older peoples", ink);
        y += 26;
        text(&mut img, &f, 20, y, 16.0, "Stripes: two languages spoken. The thinner stripe is the second", ink);
        text(&mut img, &f, 20, y + 18, 16.0, "language; wider means more people speak it. Pale: one language.", ink);
        // the biggest pairs, bottom left
        let mut yy = GH as i32 * SCALE as i32 - 30 - 21 * ps.len().min(8) as i32;
        text(&mut img, &f, 20, yy - 24, 18.0, "Most bilingual speakers (second language speakers, thousands)", ink);
        for (a, b, p, _) in ps.iter().take(8) {
            let line = if a == b { format!("{a}, two of its own languages: {:.0}", p / 1000.0) } else { format!("{a} with {b}: {:.0}", p / 1000.0) };
            text(&mut img, &f, 20, yy, 17.0, &line, ink);
            yy += 21;
        }
    }
    img.save(path)?;
    Ok(ps)
}

/// Every century from FROM_YEAR, as data/sim/bilingual/<year>.png and index.json.
pub fn all(run: &Run, land: &Land) -> Result<()> {
    let dir = out_dir().join("bilingual");
    std::fs::create_dir_all(&dir)?;
    let mut years = vec![];
    for s in &run.snapshots {
        if s.year < FROM_YEAR || (s.year % 100 != 0 && s.year != 1765) { continue; }
        let file = format!("{}.png", s.year);
        // plain maps: the Views window draws the legend and the pairs itself
        let ps = png(run, land, s, &dir.join(&file), false)?;
        let (mut people, mut bil, mut km2) = (0.0f64, 0.0f64, 0.0f64);
        for i in 0..land.n {
            if s.main[i] == NONE { continue; }
            people += s.pop[i] as f64;
            if is_bilingual(s, i) { bil += s.pop[i] as f64; km2 += land.km2[i] as f64; }
        }
        years.push(json!({
            "year": s.year, "file": file,
            "bilingualShare": (bil / people.max(1.0) * 1000.0).round() / 1000.0,
            "bilingualKm2": km2.round(),
            "pairs": ps.iter().take(12).map(|(a, b, p, k)| json!({ "main": a, "second": b, "speakers": p.round(), "km2": k.round() })).collect::<Vec<_>>(),
        }));
        eprintln!("{}", year_label(s.year));
    }
    std::fs::write(dir.join("index.json"), serde_json::to_string_pretty(&json!({
        "_readme": "Bilingual zones from the steered history run (sim/src/bilingual.rs): a place is bilingual where its second speech community is at least minShare of its people. Each year's map draws those places in stripes of the two families, the second family's stripe as wide as its share. speakers = people speaking the second language there. Made by `andah-sim bilingual steered all`; changes no language.",
        "minShare": MIN_SHARE, "years": years,
        "families": run.families.iter().enumerate().map(|(k, n)| json!({ "name": n, "rgb": run.stocks[k].rgb })).chain(std::iter::once(json!({ "name": "older peoples", "rgb": [160, 150, 135] }))).collect::<Vec<_>>(),
    }))?)?;
    Ok(())
}
