//! js/engine/script/hands.js: whole-script hands (the rasm road of Arabic, the arch road of Armenian).
use super::obj::Sign;
use super::strokes::{similarity, Glyph, Stroke, P};
use crate::jsmath;
use serde_json::{json, Value};
use std::f64::consts::PI;

fn c(pts: &[P]) -> Stroke { Stroke::pcc(pts.to_vec(), true, false) }
fn l(pts: &[P]) -> Stroke { Stroke::pcc(pts.to_vec(), false, false) }
fn ring_at(cx: f64, cy: f64, r: f64, ry: f64) -> Stroke {
    Stroke::pcc((0..8).map(|i| { let i = i as f64; [cx + r * jsmath::cos((PI * i) / 4.0), cy + ry * jsmath::sin((PI * i) / 4.0)] }).collect(), true, true)
}

const RASM_NAMES: [&str; 15] = ["alif", "ba", "jim", "dal", "ra", "sin", "sad", "ta", "ain", "fa", "lam", "mim", "nun", "waw", "ya"];
fn rasm(k: &str) -> Vec<Stroke> {
    match k {
        "alif" => vec![l(&[[0.5, 0.14], [0.5, 0.68]])],
        "ba" => vec![c(&[[0.14, 0.52], [0.2, 0.68], [0.8, 0.68], [0.86, 0.52]])],
        "jim" => vec![c(&[[0.24, 0.42], [0.72, 0.42], [0.3, 0.6], [0.34, 0.86], [0.78, 0.9]])],
        "dal" => vec![c(&[[0.36, 0.38], [0.62, 0.56], [0.58, 0.68], [0.28, 0.68]])],
        "ra" => vec![c(&[[0.62, 0.5], [0.56, 0.72], [0.28, 0.9]])],
        "sin" => vec![l(&[[0.12, 0.56], [0.16, 0.68], [0.34, 0.68], [0.38, 0.56], [0.42, 0.68], [0.6, 0.68], [0.64, 0.56], [0.68, 0.68], [0.88, 0.68]])],
        "sad" => vec![ring_at(0.58, 0.6, 0.18, 0.09), c(&[[0.4, 0.62], [0.24, 0.84], [0.12, 0.66]])],
        "ta" => vec![ring_at(0.55, 0.6, 0.2, 0.09), l(&[[0.36, 0.14], [0.36, 0.64]])],
        "ain" => vec![c(&[[0.66, 0.4], [0.4, 0.38], [0.42, 0.56], [0.66, 0.6], [0.36, 0.76], [0.42, 0.94]])],
        "fa" => vec![ring_at(0.68, 0.52, 0.09, 0.09), c(&[[0.66, 0.62], [0.6, 0.68], [0.14, 0.68], [0.12, 0.56]])],
        "lam" => vec![c(&[[0.62, 0.14], [0.62, 0.7], [0.42, 0.86], [0.2, 0.7]])],
        "mim" => vec![ring_at(0.52, 0.6, 0.1, 0.1), l(&[[0.42, 0.66], [0.42, 0.94]])],
        "nun" => vec![c(&[[0.16, 0.5], [0.2, 0.84], [0.8, 0.84], [0.84, 0.5]])],
        "waw" => vec![ring_at(0.6, 0.54, 0.1, 0.1), c(&[[0.68, 0.6], [0.58, 0.8], [0.3, 0.92]])],
        "ya" => vec![c(&[[0.78, 0.44], [0.5, 0.56], [0.72, 0.74], [0.32, 0.86], [0.14, 0.7]])],
        _ => unreachable!(),
    }
}
const DOTS: [(&str, usize); 7] = [("", 0), ("above", 1), ("below", 1), ("above", 2), ("above", 3), ("below", 2), ("below", 3)];
fn dot(x: f64, y: f64) -> Stroke { let mut s = ring_at(x, y, 0.032, 0.032); s.set("mark", Value::Bool(true)); s }
fn dotted(strokes: Vec<Stroke>, (where_, n): (&str, usize)) -> Vec<Stroke> {
    if where_.is_empty() { return strokes; }
    let y = if where_ == "above" { 0.3 } else { 0.97 };
    let mut out = strokes;
    if n == 3 {
        let dy = if where_ == "above" { 0.04 } else { -0.02 };
        out.push(dot(0.42, y + dy)); out.push(dot(0.58, y + dy)); out.push(dot(0.5, y - 0.07));
    } else {
        for i in 0..n { out.push(dot(0.5 + (i as f64 - (n as f64 - 1.0) / 2.0) * 0.12, y)); }
    }
    out
}

fn sim(s: &Sign, t: &Glyph) -> Result<f64, String> {
    match &s.glyph { Some(g) => Ok(similarity(g, t)), None => Err("Cannot read properties of undefined (reading 'strokes')".into()) }
}

/// Every sign worn onto the skeleton it is most like, three at most to a skeleton; `shape` "squat" for Syriac's.
pub fn rasm_script(signs: &[Sign], shape: Option<&str>) -> Result<Vec<Sign>, String> {
    let tpl: Vec<Glyph> = RASM_NAMES.iter().map(|k| Glyph::new(rasm(k))).collect();
    let mut load = [0usize; 15];
    let mut pairs: Vec<(f64, usize, usize)> = vec![];
    for (i, s) in signs.iter().enumerate() { for k in 0..15 { pairs.push((sim(s, &tpl[k])?, i, k)); } }
    pairs.sort_by(|a, b| crate::js::ord(b.0 - a.0));
    let mut chosen: Vec<Option<usize>> = vec![None; signs.len()];
    for &(_, i, k) in &pairs {
        if chosen[i].is_some() || load[k] >= 3 { continue; }
        chosen[i] = Some(k); load[k] += 1;
    }
    let mut seen = [0usize; 15];
    Ok(signs.iter().enumerate().map(|(i, s)| {
        let k = chosen[i].unwrap_or(1);
        let n = seen[k]; seen[k] = n + 1;
        let mut strokes = rasm(RASM_NAMES[k]);
        if shape == Some("squat") { strokes = strokes.iter().map(|t| t.with_pts(t.pts.iter().map(|&[x, y]| [0.5 + (x - 0.5) * 1.1, 0.68 + (y - 0.68) * 0.75]).collect())).collect(); }
        let mut out = s.clone();
        out.set_glyph(Glyph::new(dotted(strokes, DOTS[n % DOTS.len()])));
        out.set("rasm", json!(RASM_NAMES[k]));
        if n != 0 { out.set("marked", json!(1)); } else { out.k.undef("marked"); }
        out
    }).collect())
}

const BODY: [&str; 7] = ["arch", "cup", "ring", "arches", "cups", "open", "hook"];
const STEM: [&str; 5] = ["none", "upL", "upR", "downL", "downR"];
const CURL: [&str; 3] = ["none", "top", "foot"];
fn body(b: &str) -> Vec<Stroke> {
    match b {
        "arch" => vec![c(&[[0.25, 0.78], [0.25, 0.52], [0.5, 0.4], [0.75, 0.52], [0.75, 0.78]])],
        "cup" => vec![c(&[[0.25, 0.42], [0.25, 0.68], [0.5, 0.8], [0.75, 0.68], [0.75, 0.42]])],
        "ring" => vec![ring_at(0.5, 0.6, 0.2, 0.18)],
        "arches" => vec![c(&[[0.14, 0.78], [0.14, 0.52], [0.32, 0.42], [0.5, 0.52], [0.5, 0.78]]), c(&[[0.5, 0.52], [0.68, 0.42], [0.86, 0.52], [0.86, 0.78]])],
        "cups" => vec![c(&[[0.14, 0.42], [0.14, 0.68], [0.32, 0.8], [0.5, 0.68], [0.5, 0.42]]), c(&[[0.5, 0.68], [0.68, 0.8], [0.86, 0.68], [0.86, 0.42]])],
        "open" => vec![c(&[[0.74, 0.46], [0.42, 0.4], [0.26, 0.6], [0.42, 0.79], [0.74, 0.76]])],
        "hook" => vec![c(&[[0.26, 0.46], [0.58, 0.4], [0.74, 0.6], [0.58, 0.79], [0.26, 0.76]])],
        _ => unreachable!(),
    }
}
fn stem(s: &str) -> Vec<Stroke> {
    match s {
        "none" => vec![],
        "upL" => vec![l(&[[0.25, 0.62], [0.25, 0.1]])], "upR" => vec![l(&[[0.75, 0.62], [0.75, 0.1]])],
        "downL" => vec![l(&[[0.25, 0.6], [0.25, 0.96]])], "downR" => vec![l(&[[0.75, 0.6], [0.75, 0.96]])],
        _ => unreachable!(),
    }
}
fn curl(c_: &str) -> Vec<Stroke> {
    match c_ { "none" => vec![], "top" => vec![c(&[[0.75, 0.1], [0.86, 0.06], [0.92, 0.14]])], "foot" => vec![c(&[[0.25, 0.96], [0.14, 0.98], [0.08, 0.9]])], _ => unreachable!() }
}

/// Every sign made anew from a body, a stem and a curl, each letter its own combination.
pub fn arch_script(signs: &[Sign]) -> Result<Vec<Sign>, String> {
    let mut combos: Vec<[&str; 3]> = vec![];
    for b in BODY { for st in STEM { for cu in CURL {
        if cu == "top" && !st.starts_with("up") { continue; }
        if cu == "foot" && !st.starts_with("down") { continue; }
        combos.push([b, st, cu]);
    } } }
    let glyph_of = |[b, st, cu]: [&str; 3]| -> Glyph {
        let mut strokes = body(b);
        strokes.extend(stem(st));
        if cu == "top" { strokes.extend(curl("top").into_iter().map(|t| if st == "upL" { t.with_pts(t.pts.iter().map(|&[x, y]| [x - 0.5, y]).collect()) } else { t })); }
        else if cu == "foot" { strokes.extend(curl("foot").into_iter().map(|t| if st == "downR" { t.with_pts(t.pts.iter().map(|&[x, y]| [x + 0.5, y]).collect()) } else { t })); }
        Glyph::new(strokes)
    };
    let tpls: Vec<([&str; 3], Glyph)> = combos.iter().map(|c| (*c, glyph_of(*c))).collect();
    let mut pairs: Vec<(f64, usize, usize)> = vec![];
    for (i, s) in signs.iter().enumerate() { for (j, t) in tpls.iter().enumerate() { pairs.push((sim(s, &t.1)?, i, j)); } }
    pairs.sort_by(|a, b| crate::js::ord(b.0 - a.0));
    let mut taken = vec![false; tpls.len()];
    let mut chosen: Vec<Option<usize>> = vec![None; signs.len()];
    for &(_, i, j) in &pairs {
        if chosen[i].is_some() || taken[j] { continue; }
        chosen[i] = Some(j); taken[j] = true;
    }
    signs.iter().enumerate().map(|(i, s)| {
        let j = chosen[i].ok_or_else(|| "Cannot read properties of undefined (reading 'g')".to_string())?;
        let mut out = s.clone();
        out.set_glyph(tpls[j].1.clone());
        out.set("arch", json!(tpls[j].0.join("-")));
        Ok(out)
    }).collect()
}
