//! Dialect gradients (DJ, 21 Dec 2026, map idea 3: "dialect continuums as
//! gradients, especially through history"). Each place's speech drawn as a
//! continuous colour, so a dialect continuum reads as a smooth blend and a
//! standard language as a flat field with a hard edge.
//!
//! Read straight from a run's snapshots: every cell carries a dialect position
//! `d` (D numbers) for its main stock (sim.rs, Snapshot), which drifts on its own
//! and levels toward its neighbours and its state's capital. Positions are only
//! comparable within one stock, so each stock is coloured on its own: its
//! cells' offsets from the stock's mean speech, projected on the two directions
//! they vary most in (principal components), turn the stock's family colour
//! around the hue circle (first) and lighter or darker (second). The scale is
//! absolute, in units of the radius a language may spread over (langs.rs
//! LangParams), so a levelled standard stays nearly one colour while a chain
//! of dialects runs through several.
//!
//! Lines: a thin dark line where two neighbouring places of one stock are
//! further apart than `edge` (langs.rs: never one language), a pale one where
//! they are past half of it (a bundle of isoglosses inside a language).
//!
//! Earth grounding: dialect continua (Chambers & Trudgill, Dialectology, 1998:
//! West Romance, Dutch-German, the Slavic and Arabic chains) are the norm
//! before states and schools; a standard flattens its territory and leaves a
//! sharp edge at the border (the Dutch-German line hardened after 1800).
//!
//!   andah-sim gradients <run> <year> <out.png>    one labelled map
//!   andah-sim gradients <run> all                 every century from 3000 BFA
//!                                                 (and 1765), into data/sim/gradients/
//!
//! Writes nothing else. Changes no language.

use crate::bilingual::{family_name, family_rgb, FROM_YEAR};
use crate::grid::*;
use crate::langs::LangParams;
use crate::render::{font, text, year_label};
use crate::sim::{Run, Snapshot, D, NONE};
use anyhow::Result;
use image::{Rgb, RgbImage};
use serde_json::json;
use std::collections::BTreeMap;

const SCALE: u32 = 2;
const SEA: [u8; 3] = [196, 214, 230];
const EMPTY: [u8; 3] = [246, 245, 240];
const EDGE: [u8; 3] = [40, 36, 44];
const ISOGLOSS: [u8; 3] = [120, 114, 126];
/// hue turned per radius of offset along the first component (degrees), and its limit
const HUE_PER_RADIUS: f32 = 55.0;
const HUE_MAX: f32 = 150.0;
/// lightness moved per radius along the second component, and its limit
const LIGHT_PER_RADIUS: f32 = 0.12;
const LIGHT_MAX: f32 = 0.22;

/// One stock's speech in a snapshot: its mean position and two principal directions.
struct Frame {
    mean: [f32; D],
    axes: [[f32; D]; 2],
    /// population-weighted root mean square offset from the mean, in radii
    spread: f32,
}

fn dist(a: &[f32; D], b: &[f32; D]) -> f32 {
    (0..D).map(|k| (a[k] - b[k]).powi(2)).sum::<f32>().sqrt()
}

/// The leading eigenvector of a symmetric DxD matrix by power iteration,
/// started off-axis so it is never orthogonal to the answer by accident.
fn leading(m: &[[f32; D]; D]) -> [f32; D] {
    let mut v = [0.0f32; D];
    for (k, x) in v.iter_mut().enumerate() { *x = 1.0 + 0.1 * k as f32; }
    for _ in 0..60 {
        let mut w = [0.0f32; D];
        for r in 0..D { for c in 0..D { w[r] += m[r][c] * v[c]; } }
        let n = w.iter().map(|x| x * x).sum::<f32>().sqrt();
        if n < 1e-12 { return v; }
        for k in 0..D { v[k] = w[k] / n; }
    }
    v
}

fn frames(land: &Land, s: &Snapshot, radius: f32) -> BTreeMap<u16, Frame> {
    // population-weighted mean per stock
    let mut acc: BTreeMap<u16, ([f64; D], f64)> = BTreeMap::new();
    for i in 0..land.n {
        if s.main[i] == NONE || s.pop[i] <= 0.0 { continue; }
        let e = acc.entry(s.main[i]).or_insert(([0.0; D], 0.0));
        let w = s.pop[i] as f64;
        for k in 0..D { e.0[k] += s.d[i][k] as f64 * w; }
        e.1 += w;
    }
    let means: BTreeMap<u16, [f32; D]> = acc.iter().map(|(&st, (sum, w))| (st, std::array::from_fn(|k| (sum[k] / w.max(1e-9)) as f32))).collect();
    // covariance per stock
    let mut cov: BTreeMap<u16, ([[f64; D]; D], f64)> = BTreeMap::new();
    for i in 0..land.n {
        if s.main[i] == NONE || s.pop[i] <= 0.0 { continue; }
        let m = &means[&s.main[i]];
        let o: [f64; D] = std::array::from_fn(|k| (s.d[i][k] - m[k]) as f64);
        let e = cov.entry(s.main[i]).or_insert(([[0.0; D]; D], 0.0));
        let w = s.pop[i] as f64;
        for r in 0..D { for c in 0..D { e.0[r][c] += o[r] * o[c] * w; } }
        e.1 += w;
    }
    cov.into_iter().map(|(st, (c, w))| {
        let c: [[f32; D]; D] = std::array::from_fn(|r| std::array::from_fn(|k| (c[r][k] / w.max(1e-9)) as f32));
        let a = leading(&c);
        // deflate, then the second direction
        let la: f32 = (0..D).map(|r| (0..D).map(|k| a[r] * c[r][k] * a[k]).sum::<f32>()).sum();
        let c2: [[f32; D]; D] = std::array::from_fn(|r| std::array::from_fn(|k| c[r][k] - la * a[r] * a[k]));
        let b = leading(&c2);
        let trace: f32 = (0..D).map(|k| c[k][k]).sum();
        (st, Frame { mean: means[&st], axes: [a, b], spread: trace.max(0.0).sqrt() / radius })
    }).collect()
}

fn rgb_to_hsl(c: [u8; 3]) -> (f32, f32, f32) {
    let [r, g, b] = c.map(|x| x as f32 / 255.0);
    let (mx, mn) = (r.max(g).max(b), r.min(g).min(b));
    let l = (mx + mn) / 2.0;
    if mx - mn < 1e-6 { return (0.0, 0.0, l); }
    let d = mx - mn;
    let s = if l > 0.5 { d / (2.0 - mx - mn) } else { d / (mx + mn) };
    let h = if mx == r { (g - b) / d + if g < b { 6.0 } else { 0.0 } } else if mx == g { (b - r) / d + 2.0 } else { (r - g) / d + 4.0 };
    (h * 60.0, s, l)
}

fn hsl_to_rgb(h: f32, s: f32, l: f32) -> [u8; 3] {
    let h = h.rem_euclid(360.0) / 360.0;
    let q = if l < 0.5 { l * (1.0 + s) } else { l + s - l * s };
    let p = 2.0 * l - q;
    let f = |mut t: f32| {
        if t < 0.0 { t += 1.0; }
        if t > 1.0 { t -= 1.0; }
        if t < 1.0 / 6.0 { p + (q - p) * 6.0 * t } else if t < 0.5 { q } else if t < 2.0 / 3.0 { p + (q - p) * (2.0 / 3.0 - t) * 6.0 } else { p }
    };
    [f(h + 1.0 / 3.0), f(h), f(h - 1.0 / 3.0)].map(|x| (x.clamp(0.0, 1.0) * 255.0).round() as u8)
}

/// A place's colour: its family's, turned by how its speech sits within its stock.
fn colour(run: &Run, fr: &Frame, st: u16, d: &[f32; D], radius: f32) -> [u8; 3] {
    let o: [f32; D] = std::array::from_fn(|k| d[k] - fr.mean[k]);
    let p = |a: &[f32; D]| (0..D).map(|k| o[k] * a[k]).sum::<f32>() / radius;
    let (h, s, l) = rgb_to_hsl(family_rgb(run, st));
    // greys (the older peoples) get a little colour, or no hue could turn
    let s = s.max(0.35);
    let l = l.clamp(0.38, 0.68);
    let dh = (p(&fr.axes[0]) * HUE_PER_RADIUS).clamp(-HUE_MAX, HUE_MAX);
    let dl = (p(&fr.axes[1]) * LIGHT_PER_RADIUS).clamp(-LIGHT_MAX, LIGHT_MAX);
    hsl_to_rgb(h + dh, s, (l + dl).clamp(0.15, 0.88))
}

/// Per family: (people, place-pairs within one stock, pairs past `edge`, pairs past half of it, population-weighted spread in radii).
type FamStats = BTreeMap<String, (f64, u64, u64, u64, f64)>;

fn stats(run: &Run, land: &Land, s: &Snapshot, fr: &BTreeMap<u16, Frame>, lp: &LangParams) -> FamStats {
    let mut m: FamStats = BTreeMap::new();
    let mut nb = Vec::new();
    for i in 0..land.n {
        let st = s.main[i];
        if st == NONE || s.pop[i] <= 0.0 { continue; }
        let e = m.entry(family_name(run, st)).or_insert((0.0, 0, 0, 0, 0.0));
        e.0 += s.pop[i] as f64;
        e.4 += fr[&st].spread as f64 * s.pop[i] as f64;
        land.neighbours(i, &mut nb);
        for &j in &nb {
            // each pair once, and only within one stock
            if j <= i || s.main[j] != st || s.pop[j] <= 0.0 { continue; }
            let dd = dist(&s.d[i], &s.d[j]);
            e.1 += 1;
            if dd > lp.edge { e.2 += 1; } else if dd > lp.edge * 0.5 { e.3 += 1; }
        }
    }
    for v in m.values_mut() { v.4 /= v.0.max(1.0); }
    m
}

pub fn map(run: &Run, land: &Land, s: &Snapshot, lp: &LangParams) -> RgbImage {
    let fr = frames(land, s, lp.radius);
    let mut img = RgbImage::from_pixel(GW as u32 * SCALE, GH as u32 * SCALE, Rgb(SEA));
    for i in 0..land.n {
        let (x0, y0) = (land.x[i] as u32 * SCALE, land.y[i] as u32 * SCALE);
        let st = s.main[i];
        let lived = st != NONE && s.pop[i] > 0.0;
        let right = if (land.x[i] as usize) + 1 < GW { land.idx(land.x[i] as usize + 1, land.y[i] as usize) } else { None };
        let below = if (land.y[i] as usize) + 1 < GH { land.idx(land.x[i] as usize, land.y[i] as usize + 1) } else { None };
        // 2 = a language edge, 1 = an isogloss bundle, 0 = none; another stock's border is the colours' own
        let line = |j: Option<usize>| match j {
            Some(j) if lived && s.main[j] == st && s.pop[j] > 0.0 => {
                let dd = dist(&s.d[i], &s.d[j]);
                if dd > lp.edge { 2 } else if dd > lp.edge * 0.5 { 1 } else { 0 }
            }
            _ => 0,
        };
        let (lr, lb) = (line(right), line(below));
        let base = if lived { colour(run, &fr[&st], st, &s.d[i], lp.radius) } else { EMPTY };
        for dy in 0..SCALE {
            for dx in 0..SCALE {
                let mut c = base;
                let l = if dx == SCALE - 1 { lr } else { 0 }.max(if dy == SCALE - 1 { lb } else { 0 });
                if l == 2 { c = EDGE; } else if l == 1 { c = ISOGLOSS; }
                img.put_pixel(x0 + dx, y0 + dy, Rgb(c));
            }
        }
    }
    img
}

pub fn png(run: &Run, land: &Land, s: &Snapshot, lp: &LangParams, path: &std::path::Path, labelled: bool) -> Result<FamStats> {
    let mut img = map(run, land, s, lp);
    let fr = frames(land, s, lp.radius);
    let st = stats(run, land, s, &fr, lp);
    if let Some(f) = font().filter(|_| labelled) {
        let ink = [20, 20, 30];
        text(&mut img, &f, 20, 14, 44.0, &year_label(s.year), ink);
        text(&mut img, &f, 20, 62, 20.0, "Dialect gradients: within each people, colour turns as speech changes from place to place", ink);
        text(&mut img, &f, 20, 86, 16.0, "Smooth blends are dialect chains; a flat colour is a levelled standard.", ink);
        text(&mut img, &f, 20, 104, 16.0, "Dark line: neighbours too far apart to be one language. Grey line: a bundle of isoglosses.", ink);
        let mut y = 134;
        let mut fams: Vec<_> = st.iter().collect();
        fams.sort_by(|a, b| b.1 .0.partial_cmp(&a.1 .0).unwrap());
        for (name, (_, pairs, edges, iso, spread)) in fams.into_iter().take(12) {
            let line = format!("{name}: spread {spread:.1} radii, {:.1}% of neighbours split by a language edge, {:.1}% by isoglosses",
                *edges as f64 / (*pairs).max(1) as f64 * 100.0, *iso as f64 / (*pairs).max(1) as f64 * 100.0);
            text(&mut img, &f, 20, y, 16.0, &line, ink);
            y += 19;
        }
    }
    img.save(path)?;
    Ok(st)
}

/// Every century from FROM_YEAR, and 1765, as data/sim/gradients/<year>.png and index.json.
pub fn all(run: &Run, land: &Land, lp: &LangParams) -> Result<()> {
    let dir = out_dir().join("gradients");
    std::fs::create_dir_all(&dir)?;
    let mut years = vec![];
    for s in &run.snapshots {
        if s.year < FROM_YEAR || (s.year % 100 != 0 && s.year != 1765) { continue; }
        let file = format!("{}.png", s.year);
        // plain maps: the Views window draws the legend and the numbers itself
        let st = png(run, land, s, lp, &dir.join(&file), false)?;
        let mut fams: Vec<_> = st.into_iter().collect();
        fams.sort_by(|a, b| b.1 .0.partial_cmp(&a.1 .0).unwrap());
        years.push(json!({
            "year": s.year, "file": file,
            "families": fams.iter().map(|(n, (people, pairs, edges, iso, spread))| json!({
                "name": n,
                "people": people.round(),
                "spread": (spread * 100.0).round() / 100.0,
                "edgeShare": (*edges as f64 / (*pairs).max(1) as f64 * 1000.0).round() / 1000.0,
                "isoglossShare": (*iso as f64 / (*pairs).max(1) as f64 * 1000.0).round() / 1000.0,
            })).collect::<Vec<_>>(),
        }));
        eprintln!("{}", year_label(s.year));
    }
    std::fs::write(dir.join("index.json"), serde_json::to_string_pretty(&json!({
        "_readme": "Dialect gradients from the steered history run (sim/src/gradients.rs): each place's dialect position, within its own people, as a colour: the family's colour turned around the hue circle and lighter or darker by the two directions that people's speech varies most in, on an absolute scale (radius = how far a language may spread). Per family and year: spread (people-weighted, in radii), edgeShare (neighbouring places of one people too far apart to be one language) and isoglossShare (past half of that). Made by `andah-sim gradients steered all`; changes no language.",
        "radius": lp.radius, "edge": lp.edge, "years": years,
        "families": run.families.iter().enumerate().map(|(k, n)| json!({ "name": n, "rgb": run.stocks[k].rgb })).chain(std::iter::once(json!({ "name": "older peoples", "rgb": [160, 150, 135] }))).collect::<Vec<_>>(),
    }))?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hsl_round_trip() {
        for c in [[200u8, 40, 40], [30, 120, 200], [128, 128, 128], [250, 240, 10]] {
            let (h, s, l) = rgb_to_hsl(c);
            let back = hsl_to_rgb(h, s, l);
            for k in 0..3 { assert!((back[k] as i32 - c[k] as i32).abs() <= 1, "{c:?} -> {back:?}"); }
        }
    }

    #[test]
    fn leading_finds_the_long_axis() {
        let mut m = [[0.0f32; D]; D];
        m[0][0] = 1.0; m[1][1] = 9.0; m[2][2] = 0.5; m[3][3] = 0.1;
        let v = leading(&m);
        assert!(v[1].abs() > 0.99, "{v:?}");
    }
}
