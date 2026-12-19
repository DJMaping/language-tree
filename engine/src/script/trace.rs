//! js/engine/script/trace.js: a drawing traced into strokes (thinning, runs, joins through forks, the trace).
//! `imageToInk` draws an image on a browser canvas and has no counterpart here; `otsu`, its threshold, does.
use super::evolve::peucker_idx;
use super::strokes::{fit, Glyph, Stroke, P};
use crate::js::num_to_string;
use crate::jsmath;
use indexmap::IndexMap;
use serde_json::{json, Value};
use std::collections::HashSet;

/// Thin the ink (1) to a skeleton one pixel wide (Zhang and Suen), in place.
pub fn thin(ink: &mut [u8], w: usize, h: usize) {
    let at = |ink: &[u8], x: isize, y: isize| -> u32 { if x < 0 || y < 0 || x >= w as isize || y >= h as isize { 0 } else { ink[y as usize * w + x as usize] as u32 } };
    let mut changed = true;
    let mut kill: Vec<usize> = vec![];
    while changed {
        changed = false;
        for pass in [0, 1] {
            kill.clear();
            for y in 0..h as isize { for x in 0..w as isize {
                if ink[y as usize * w + x as usize] == 0 { continue; }
                let p = [at(ink, x, y - 1), at(ink, x + 1, y - 1), at(ink, x + 1, y), at(ink, x + 1, y + 1), at(ink, x, y + 1), at(ink, x - 1, y + 1), at(ink, x - 1, y), at(ink, x - 1, y - 1)];
                let b: u32 = p.iter().sum();
                if b < 2 || b > 6 { continue; }
                let mut a = 0;
                for i in 0..8 { if p[i] == 0 && p[(i + 1) % 8] != 0 { a += 1; } }
                if a != 1 { continue; }
                let hit = if pass == 0 { p[0] * p[2] * p[4] != 0 || p[2] * p[4] * p[6] != 0 } else { p[0] * p[2] * p[6] != 0 || p[0] * p[4] * p[6] != 0 };
                if hit { continue; }
                kill.push(y as usize * w + x as usize);
            } }
            for &i in &kill { ink[i] = 0; }
            if !kill.is_empty() { changed = true; }
        }
    }
}

const N8: [(isize, isize); 8] = [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)];

/// The skeleton's runs, in pixel coordinates: from every end and fork to the next, then the rings, then lone dots.
pub fn runs(ink: &[u8], w: usize, h: usize) -> Vec<Vec<[usize; 2]>> {
    let on = |x: isize, y: isize| x >= 0 && y >= 0 && x < w as isize && y < h as isize && ink[y as usize * w + x as usize] != 0;
    let nbrs = |i: usize| -> Vec<usize> {
        let (x, y) = ((i % w) as isize, (i / w) as isize);
        let mut out = vec![];
        for (dx, dy) in N8 { if on(x + dx, y + dy) && !(dx != 0 && dy != 0 && (on(x + dx, y) || on(x, y + dy))) { out.push(((y + dy) * w as isize + x + dx) as usize); } }
        out
    };
    let mut deg: IndexMap<usize, usize> = IndexMap::new();
    for i in 0..ink.len() { if ink[i] != 0 { deg.insert(i, nbrs(i).len()); } }
    let mut used: HashSet<(usize, usize)> = HashSet::new();
    let edge = |a: usize, b: usize| if a < b { (a, b) } else { (b, a) };
    let node = |deg: &IndexMap<usize, usize>, i: usize| deg.get(&i) != Some(&2);
    let mut out: Vec<Vec<usize>> = vec![];
    let follow = |start: usize, next: usize, used: &mut HashSet<(usize, usize)>| -> Vec<usize> {
        let mut path = vec![start];
        let (mut prev, mut cur) = (start, next);
        used.insert(edge(prev, cur));
        loop {
            path.push(cur);
            if node(&deg, cur) { break; }
            let step = nbrs(cur).into_iter().find(|&n| n != prev && !used.contains(&edge(cur, n)));
            let Some(step) = step else { break };
            used.insert(edge(cur, step));
            prev = cur; cur = step;
            if cur == start { path.push(cur); break; }
        }
        path
    };
    for (&i, &d) in &deg { if d != 2 { for n in nbrs(i) { if !used.contains(&edge(i, n)) { let p = follow(i, n, &mut used); out.push(p); } } } }
    for (&i, _) in &deg { for n in nbrs(i) { if !used.contains(&edge(i, n)) { let p = follow(i, n, &mut used); out.push(p); } } }
    for (&i, &d) in &deg { if d == 0 { out.push(vec![i]); } }
    out.into_iter().map(|p| p.into_iter().map(|i| [i % w, i / w]).collect()).collect()
}

fn key(q: P) -> String { format!("{},{}", num_to_string(q[0]), num_to_string(q[1])) }

/// Runs that meet at a fork and go on straight through it are one stroke (skip 2 by default).
pub fn join_through(paths: &[Vec<P>], skip: f64) -> Vec<Vec<P>> {
    let mut ps: Vec<Vec<P>> = paths.to_vec();
    let away = |p: &[P], at_start: bool| -> [f64; 2] {
        let n = (p.len() - 1) as f64;
        let i = jsmath::min(skip, n);
        let j = jsmath::min(skip + 10.0, n);
        let ix = |k: f64| -> P { p.get(k as usize).copied().filter(|_| k >= 0.0 && k.fract() == 0.0).unwrap_or([f64::NAN, f64::NAN]) };
        let a = if at_start { ix(if i == j { 0.0 } else { i }) } else { ix(n - if i == j { 0.0 } else { i }) };
        let b = if at_start { ix(j) } else { ix(n - j) };
        let v = [b[0] - a[0], b[1] - a[1]];
        let m = super::obj::or_f(jsmath::hypot2(v[0], v[1]), 1.0);
        [v[0] / m, v[1] / m]
    };
    loop {
        let mut at: IndexMap<String, Vec<(usize, bool)>> = IndexMap::new();
        for (i, p) in ps.iter().enumerate() {
            if p.len() < 2 || key(p[0]) == key(p[p.len() - 1]) { continue; }
            for s in [true, false] { let k = key(if s { p[0] } else { p[p.len() - 1] }); at.entry(k).or_default().push((i, s)); }
        }
        let mut best: Option<(f64, (usize, bool), (usize, bool))> = None;
        for list in at.values() {
            if list.len() < 2 { continue; }
            for a in 0..list.len() { for b in a + 1..list.len() {
                if list[a].0 == list[b].0 { continue; }
                let (u, v) = (away(&ps[list[a].0], list[a].1), away(&ps[list[b].0], list[b].1));
                let cos = u[0] * v[0] + u[1] * v[1];
                if cos < -0.82 && best.map_or(true, |b| cos < b.0) { best = Some((cos, list[a], list[b])); }
            } }
        }
        let Some((_, ba, bb)) = best else { return ps };
        let a: Vec<P> = if ba.1 { ps[ba.0].iter().rev().cloned().collect() } else { ps[ba.0].clone() };
        let b: Vec<P> = if bb.1 { ps[bb.0].clone() } else { ps[bb.0].iter().rev().cloned().collect() };
        let mut joined = a;
        joined.extend_from_slice(&b[1..]);
        ps = ps.into_iter().enumerate().filter(|(i, _)| *i != ba.0 && *i != bb.0).map(|(_, p)| p).collect();
        ps.push(joined);
    }
}

fn turn_at(a: P, b: P, c: P) -> f64 {
    let (u, v) = ([b[0] - a[0], b[1] - a[1]], [c[0] - b[0], c[1] - b[1]]);
    let (nu, nv) = (jsmath::hypot2(u[0], u[1]), jsmath::hypot2(v[0], v[1]));
    let t = |x: f64| x != 0.0 && !x.is_nan();
    if t(nu) && t(nv) { jsmath::acos(jsmath::max(-1.0, jsmath::min(1.0, (u[0] * v[0] + u[1] * v[1]) / (nu * nv)))) } else { 0.0 }
}

/// Ink (0/1, w by h) to a glyph in the unit box. Defaults tolerance 0.012, spur 0.05.
pub fn trace_ink(ink: &[u8], w: usize, h: usize, tolerance: f64, spur: f64) -> Glyph {
    let size = w.max(h) as f64;
    let mut sk = ink.to_vec();
    thin(&mut sk, w, h);
    let ink_n: f64 = ink.iter().map(|&b| b as f64).sum();
    let sk_n: f64 = sk.iter().map(|&b| b as f64).sum();
    let pen = if sk_n != 0.0 { ink_n / sk_n } else { 1.0 };
    let len = |p: &[P]| { let mut l = 0.0; for i in 1..p.len() { l += jsmath::hypot2(p[i][0] - p[i - 1][0], p[i][1] - p[i - 1][1]); } l };
    let pix: Vec<Vec<P>> = runs(&sk, w, h).into_iter().map(|p| p.into_iter().map(|[x, y]| [x as f64, y as f64]).collect()).collect();
    let mut ends: IndexMap<String, usize> = IndexMap::new();
    for p in &pix { for q in [p[0], p[p.len() - 1]] { *ends.entry(key(q)).or_default() += 1; } }
    let loose = |q: P| ends.get(&key(q)) == Some(&1);
    let kept: Vec<Vec<P>> = pix.into_iter().filter(|p| {
        if p.len() == 1 { return true; }
        let l = len(p);
        if l < jsmath::max(spur * size, 1.6 * pen) && loose(p[0]) != loose(p[p.len() - 1]) { return false; }
        !(l < 0.03 * size && !loose(p[0]) && !loose(p[p.len() - 1]))
    }).collect();
    let raw: Vec<Vec<P>> = join_through(&kept, jsmath::max(2.0, jsmath::round(pen))).into_iter().map(|p| p.into_iter().map(|[x, y]| [(x + 0.5) / size, (y + 0.5) / size]).collect()).collect();
    let mut strokes: Vec<Stroke> = vec![];
    for p in &raw {
        let l = len(p);
        if p.len() == 1 || l < 0.03 {
            let c = p[p.len() / 2];
            strokes.push(Stroke::lit(vec![[c[0] - 0.01, c[1]], [c[0] + 0.01, c[1]]], &[("curve", json!(false)), ("closed", json!(false)), ("mark", json!(true))]));
            continue;
        }
        let closed = p.len() > 4 && jsmath::hypot2(p[0][0] - p[p.len() - 1][0], p[0][1] - p[p.len() - 1][1]) < 2.5 / size;
        let line: &[P] = if closed { &p[..p.len() - 1] } else { &p[..] };
        let reach = (1.2 * pen) / size;
        // indices into `line`, as the JS keeps the point objects themselves
        let trim = |idx: Vec<usize>| -> Vec<usize> {
            if closed { return idx; }
            let (f, z) = (line[idx[0]], line[idx[idx.len() - 1]]);
            let n = idx.len();
            idx.into_iter().enumerate().filter(|&(i, q)| i == 0 || i == n - 1 || (jsmath::hypot2(line[q][0] - f[0], line[q][1] - f[1]) > reach && jsmath::hypot2(line[q][0] - z[0], line[q][1] - z[1]) > reach)).map(|(_, q)| q).collect()
        };
        let coarse = trim(peucker_idx(line, tolerance * 2.5));
        if coarse.len() == 2 && !closed { strokes.push(Stroke::pcc(coarse.iter().map(|&i| line[i]).collect(), false, false)); continue; }
        let wn = jsmath::max(2.0, jsmath::round(1.5 * pen));
        let sharp = coarse.len() > 2 && coarse[1..coarse.len() - 1].iter().any(|&i| {
            let fi = i as f64;
            i > 0 && turn_at(line[jsmath::max(0.0, fi - wn) as usize], line[i], line[jsmath::min((line.len() - 1) as f64, fi + wn) as usize]) > 1.0
        });
        let idx = if sharp { trim(peucker_idx(line, tolerance * 1.5)) } else { coarse };
        let pts: Vec<P> = idx.iter().map(|&i| line[i]).collect();
        let n = pts.len();
        strokes.push(Stroke::pcc(pts, !sharp && n >= 3, closed && n >= 3));
    }
    if strokes.is_empty() { Glyph::default() } else { fit(&Glyph::new(strokes), 0.12, 0.88) }
}

/// The grey level that best parts ink from paper (Otsu's method).
pub fn otsu(grey: &[u8]) -> f64 {
    let mut hist = [0f64; 256];
    for &v in grey { hist[v as usize] += 1.0; }
    let total = grey.len() as f64;
    let mut sum = 0.0;
    for i in 0..256 { sum += i as f64 * hist[i]; }
    let (mut sum_b, mut w_b, mut best, mut t) = (0.0, 0.0, 0.0, 128.0);
    for i in 0..256 {
        w_b += hist[i];
        if w_b == 0.0 { continue; }
        let w_f = total - w_b;
        if w_f == 0.0 { break; }
        sum_b += i as f64 * hist[i];
        let (m_b, m_f) = (sum_b / w_b, (sum - sum_b) / w_f);
        let between = w_b * w_f * jsmath::pow(m_b - m_f, 2.0);
        if between > best { best = between; t = i as f64 + 0.5; }
    }
    t
}
#[allow(dead_code)]
fn _v(_: Value) {}
