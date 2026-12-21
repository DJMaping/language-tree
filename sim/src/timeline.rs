//! Through time, drawn from the simulation (DJ, 21 Dec 2026: "Fixes, then one
//! history"): the steered run as the frames js/views/history.js reads, so the
//! year slider shows the same history as the other maps.
//!
//!   andah-sim timeline <run>    every snapshot, into data/sim/timeline/
//!
//! Same shape as data/cache/years/ (scripts/build-years.py), people's layer
//! only: `common/<year>.png` holds a language's code per pixel (its RGB), one
//! pixel a cell, and frames.json says what the codes are and where each language
//! lies. The page cuts the coast out of it from meta.coast, a yearly map four
//! times finer, so a cell of sea by the shore carries its neighbour's language.
//! DJ's own two maps are kept at their full size.
//! The rulers' layer stays DJ's own yearly maps.
//!
//! What a place speaks: the chart language its run language is matched to, or
//! that one's ancestor alive that year (as cities.rs has it); else the run's own
//! language under the name `run --export` gave it. 1765 is DJ's own map pixel
//! for pixel, and Ayuma in 1565 is DJ's own drawing. Changes no language.

use crate::chart::{Chart, Targets};
use crate::grid::*;
use crate::langs::History;
use crate::prep::parse_hex;
use crate::sim::Run;
use anyhow::{Context, Result};
use image::{Rgb, RgbImage};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, HashMap};

/// Pixels per cell on screen and in DJ's own maps (4000 x 2000, as the yearly maps are), and in frames.json (2000 x 1000).
const PX: usize = 4;
const UNITS: usize = 2;
const SEA: u32 = 0;
const EMPTY: u32 = 1;
/// Codes: the chart's languages keep the ones the yearly maps gave them; one
/// the yearly maps never had, and the run's own, have ranges of their own.
const NEW_CHART: u32 = 300_000;
const RUN: u32 = 400_000;
/// How far (cells) a coast drawn finer than the grid may reach for its language.
const COAST: u32 = 6;
/// The run's snapshot for DJ's map of Ayuma, and that map's year.
const AYUMA: (i32, i32) = (1560, 1565);

fn read_json(path: &std::path::Path) -> Result<Value> {
    Ok(serde_json::from_str(&std::fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?)?)
}

/// Every grid cell's nearest land cell within COAST steps (u32::MAX beyond).
fn nearest_land(land: &Land) -> Vec<u32> {
    let mut near = land.of_grid.clone();
    let mut edge: Vec<usize> = (0..near.len()).filter(|&g| near[g] != u32::MAX).collect();
    for _ in 0..COAST {
        let mut next = vec![];
        for &g in &edge {
            let (x, y) = (g % GW, g / GW);
            let mut take = |x: usize, y: usize| {
                let o = y * GW + x;
                if near[o] == u32::MAX { near[o] = near[g]; next.push(o); }
            };
            if x > 0 { take(x - 1, y); }
            if x + 1 < GW { take(x + 1, y); }
            if y > 0 { take(x, y - 1); }
            if y + 1 < GH { take(x, y + 1); }
        }
        edge = next;
    }
    near
}

/// Each grid cell's distance in cells to the nearest cell of another code (chamfer, two passes): where a name fits.
fn room(grid: &[u32], w: usize, h: usize) -> Vec<f32> {
    let mut d = vec![f32::MAX; w * h];
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let other = |xx: usize, yy: usize| grid[yy * w + xx] != grid[i];
            if x == 0 || y == 0 || x + 1 == w || y + 1 == h || other(x - 1, y) || other(x + 1, y) || other(x, y - 1) || other(x, y + 1) { d[i] = 1.0; }
        }
    }
    let diag = std::f32::consts::SQRT_2;
    for y in 1..h.saturating_sub(1) {
        for x in 1..w - 1 {
            let i = y * w + x;
            d[i] = d[i].min(d[i - 1] + 1.0).min(d[i - w] + 1.0).min(d[i - w - 1] + diag).min(d[i - w + 1] + diag);
        }
    }
    for y in (1..h.saturating_sub(1)).rev() {
        for x in (1..w - 1).rev() {
            let i = y * w + x;
            d[i] = d[i].min(d[i + 1] + 1.0).min(d[i + w] + 1.0).min(d[i + w + 1] + diag).min(d[i + w - 1] + diag);
        }
    }
    d
}

/// code -> [pixels, name x, name y, room, km2], as frames.json has it.
fn areas(land: &Land, code: &[u32]) -> Map<String, Value> {
    let mut grid = vec![SEA; GW * GH];
    for i in 0..land.n { grid[land.y[i] as usize * GW + land.x[i] as usize] = code[i]; }
    let d = room(&grid, GW, GH);
    let mut m: BTreeMap<u32, (usize, usize, f32, f64)> = BTreeMap::new();
    for i in 0..land.n {
        if code[i] <= EMPTY { continue; }
        let g = land.y[i] as usize * GW + land.x[i] as usize;
        let e = m.entry(code[i]).or_insert((0, g, 0.0, 0.0));
        e.0 += 1;
        e.3 += land.km2[i] as f64;
        if d[g] > e.2 { e.1 = g; e.2 = d[g]; }
    }
    let u = UNITS as f64;
    m.into_iter().map(|(c, (n, g, r, km2))| {
        let at = |v: usize| v * UNITS + UNITS / 2;
        (c.to_string(), json!([n * UNITS * UNITS, at(g % GW), at(g / GW), ((r as f64 * u) * 10.0).round() / 10.0, km2.round()]))
    }).collect()
}

/// A shade of its family's colour, the same for a language every time.
fn shade(rgb: [u8; 3], id: u32) -> [u8; 3] {
    let k = id.wrapping_mul(2_654_435_761) >> 16;
    let light = 0.72 + (k % 64) as f32 / 64.0 * 0.56;
    [0, 1, 2].map(|j| {
        let warm = ((k >> 6) % 32) as f32 - 16.0;
        let v = rgb[j] as f32 * light + if j == 0 { warm } else if j == 2 { -warm } else { 0.0 };
        v.clamp(20.0, 235.0) as u8
    })
}
fn hex(c: [u8; 3]) -> String { format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2]) }
fn rgb_of(code: u32) -> Rgb<u8> { Rgb([(code >> 16) as u8, (code >> 8) as u8, code as u8]) }
fn code_of(p: &Rgb<u8>) -> u32 { (p[0] as u32) << 16 | (p[1] as u32) << 8 | p[2] as u32 }

pub fn write(name: &str, run: &Run, h: &History, land: &Land, chart: &Chart, t: &Targets) -> Result<()> {
    let r = root();
    let old = read_json(&r.join("data/cache/years/frames.json"))?;
    let coast = crate::prep::read_rgb(&r.join("data/cache/years/common/1765.png"))?;
    let (iw, ih) = (GW * PX, GH * PX);
    anyhow::ensure!((coast.width() as usize, coast.height() as usize) == (iw, ih), "data/cache/years/common/1765.png is not {iw} x {ih}");
    // the exported names, by run id
    let exported = read_json(&out_dir().join(name).join("languages.json"))?;
    let names: HashMap<u32, String> = exported["languages"].as_array().into_iter().flatten()
        .filter_map(|l| Some((l["id"].as_str()?.strip_prefix("sim-")?.parse().ok()?, l["name"].as_str()?.to_string()))).collect();
    // each run language's nearest relative on the chart, for what the run cannot say (its words, script, grammar):
    // the nearest matched language of its family, as cities.rs has it
    let (matched, line) = crate::cities::lines(land, h, run, t);
    let nearest = |l: u32| -> Option<u32> {
        let lg = &h.langs[l as usize];
        let fam = run.stocks[lg.stock as usize].family?;
        matched.iter().filter(|(&r, _)| run.stocks[h.langs[r as usize].stock as usize].family == Some(fam))
            .map(|(&r, &c)| { let o = &h.langs[r as usize]; ((o.x - lg.x).powi(2) + (o.y - lg.y).powi(2), c) })
            .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))).map(|x| x.1)
    };
    // the chart's codes on the yearly maps
    let old_code: HashMap<&str, u32> = old["langs"].as_object().into_iter().flatten()
        .filter_map(|(c, l)| Some((l["id"].as_str()?, c.parse().ok()?))).collect();
    let chart_code = |c: u32| -> u32 { old_code.get(chart.langs[c as usize].id.as_str()).copied().unwrap_or(NEW_CHART + c) };
    let family_colour = |f: &str| old["meta"]["familyColour"][f].as_str().map(parse_hex);
    // the language of a line alive that year; before its proto was born, the run's own
    let chart_at = |c: u32, year: i32| chart.ancestors(c as usize).into_iter().find(|&a| chart.langs[a].born <= year).map(|a| a as u32);

    let mut langs: BTreeMap<u32, Value> = BTreeMap::new();
    let chart_lang = |langs: &mut BTreeMap<u32, Value>, c: u32| -> u32 {
        let code = chart_code(c);
        langs.entry(code).or_insert_with(|| {
            let l = &chart.langs[c as usize];
            // the yearly maps' own entry (its colour and its key), under the chart's name of today
            if let Some(mut e) = old["langs"].get(code.to_string()).cloned() { e["name"] = json!(l.name); return e; }
            let fam = chart.family_branch(c as usize).0.unwrap_or_else(|| l.name.clone());
            let col = shade(family_colour(&fam).unwrap_or([140, 140, 140]), c);
            json!({ "id": l.id, "name": l.name, "family": fam, "color": hex(col), "key": hex(col) })
        });
        code
    };
    let near = nearest_land(land);
    let keys = crate::chart::key_colours(chart)?;
    let dir = out_dir().join("timeline");
    std::fs::create_dir_all(dir.join("common"))?;
    let mut frames = Map::new();
    let mut years: Vec<i32> = vec![];
    for (k, s) in run.snapshots.iter().enumerate() {
        let year = if s.year == AYUMA.0 { AYUMA.1 } else { s.year };
        let mut of_lang: HashMap<u32, u32> = HashMap::new();
        let mut code = vec![EMPTY; land.n];
        for i in 0..land.n {
            let l = h.labels[k][i];
            if l == u32::MAX { continue; }
            code[i] = *of_lang.entry(l).or_insert_with(|| {
                if let Some(c) = line.get(&l).and_then(|&(c, _)| chart_at(c, year)) { return chart_lang(&mut langs, c); }
                let c = RUN + l;
                langs.entry(c).or_insert_with(|| {
                    let st = &run.stocks[h.langs[l as usize].stock as usize];
                    let fam = st.family.map(|f| run.families[f].clone());
                    let base = fam.as_deref().and_then(family_colour).unwrap_or(st.rgb);
                    let nm = names.get(&l).cloned().unwrap_or_else(|| fam.clone().map(|f| format!("a {f} language")).unwrap_or("an older language".into()));
                    let col = hex(shade(base, l));
                    json!({ "id": format!("sim-{l}"), "name": nm, "family": fam.unwrap_or("Older peoples".into()), "color": col, "key": col,
                        "near": line.get(&l).map(|x| x.0).or_else(|| nearest(l)).map(|c| chart.langs[c as usize].id.clone()) })
                });
                c
            });
        }
        let drawn = if year == AYUMA.1 { Some(&t.ayuma1565) } else if year == 1765 { Some(&t.commoners1765) } else { None };
        if let Some(d) = drawn {
            for i in 0..land.n {
                if d[i] != u32::MAX { code[i] = chart_lang(&mut langs, d[i]); }
                // his 1765 map covers the world: what he left out is not there
                else if year == 1765 { code[i] = EMPTY; }
            }
        }
        // DJ's own map, where there is one, at its full sharpness: colour -> language
        let own = match year {
            1765 => Some("data/language-maps/AFA/commoners/1765 AFA - commoners.png"),
            y if y == AYUMA.1 => Some("data/language-maps/AFA/commoners/regions/1565 AFA - Ayuma.png"),
            _ => None,
        };
        let own = match own { Some(p) => {
            let mut img = image::ImageReader::open(r.join(p)).with_context(|| format!("open {p}"))?.with_guessed_format()?;
            img.no_limits();
            let img = img.decode()?.to_rgba8();
            anyhow::ensure!((img.width() as usize, img.height() as usize) == (iw, ih), "{p} is not {iw} x {ih}");
            Some(img)
        } None => None };
        let at = |x: usize, y: usize| { let i = near[y * GW + x]; if i == u32::MAX { EMPTY } else { code[i as usize] } };
        let img = match &own {
            None => RgbImage::from_fn(GW as u32, GH as u32, |x, y| rgb_of(at(x as usize, y as usize))),
            Some(m) => {
                let (mut own_px, mut land_px) = (0usize, 0usize);
                let mut img = RgbImage::new(iw as u32, ih as u32);
                for (x, y, p) in img.enumerate_pixels_mut() {
                    let q = m.get_pixel(x, y).0;
                    let painted = if q[3] > 127 { keys.get(&[q[0], q[1], q[2]]) } else { None };
                    if painted.is_none() && code_of(coast.get_pixel(x, y)) == SEA { continue; }
                    land_px += 1;
                    if painted.is_some() { own_px += 1; }
                    *p = rgb_of(match painted { Some(&c) => chart_lang(&mut langs, c as u32), None => at(x as usize / PX, y as usize / PX) });
                }
                eprintln!("  {year}: {own_px} of {land_px} land pixels straight from DJ's map");
                img
            }
        };
        img.save(dir.join("common").join(format!("{year}.png")))?;
        frames.insert(year.to_string(), json!({ "keyframe": own.as_ref().map(|_| year), "common": areas(land, &code), "areas": {} }));
        years.push(year);
        eprintln!("{}: {} languages", crate::render::year_label(year), of_lang.len());
    }
    let mut fam_col = old["meta"]["familyColour"].clone();
    fam_col["Older peoples"] = json!("#a0968a");
    let doc = json!({
        "meta": {
            "_readme": "The people's languages through time from the simulation (sim/src/timeline.rs), in the shape of data/cache/years/frames.json, for Views > Maps > Through time. Codes under 300000 are the yearly maps' own; 300000+ chart languages the yearly maps never had; 400000+ the run's own languages (id sim-<n>, as in data/sim/<run>/languages.json; near = the nearest relative on the chart). Pictures: a pixel a cell, the coast to be cut from meta.coast (code 0 is sea); 1565 and 1765 at full size. Areas: [pixels, name x, name y, room, km2] on 2000 x 1000. 1765 is DJ's own map, and Ayuma in 1565 DJ's own drawing. Made by `andah-sim timeline steered`; changes no language.",
            "run": name, "years": years, "size": [GW * UNITS, GH * UNITS], "image": [iw, ih], "cells": GW, "coast": "data/cache/years/common/1765.png",
            "lang0": old["meta"]["lang0"], "civ0": old["meta"]["civ0"], "special": old["meta"]["special"],
            "keyframes": {
                "commoners:1565": { "layer": "commoners", "year": 1565, "kind": "dj" },
                "commoners:1765": { "layer": "commoners", "year": 1765, "kind": "dj" },
            },
            "familyHue": old["meta"]["familyHue"], "familyColour": fam_col,
        },
        "langs": langs.into_iter().map(|(c, l)| (c.to_string(), l)).collect::<Map<_, _>>(),
        "civs": {},
        "frames": frames,
    });
    std::fs::write(dir.join("frames.json"), crate::jsonord::to_string(&doc)?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn room_is_deepest_in_the_middle() {
        // a 5 x 5 square of 7 in a 9 x 9 sea
        let mut g = vec![0u32; 81];
        for y in 2..7 { for x in 2..7 { g[y * 9 + x] = 7; } }
        let d = room(&g, 9, 9);
        assert_eq!(d[4 * 9 + 4], 3.0);
        assert_eq!(d[2 * 9 + 2], 1.0);
    }

    #[test]
    fn codes_survive_the_picture() {
        for c in [0, 1, 1000, 300_187, 423_591] { assert_eq!(code_of(&rgb_of(c)), c); }
    }
}
