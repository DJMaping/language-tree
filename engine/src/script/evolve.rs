//! js/engine/script/evolve.js: how the shapes of signs change down a script's tree, a branch's house style, print,
//! and the type designer's finishing pass.
use super::obj::{num, or_f, Sign, Slot};
use super::strokes::{dist, fit, fit0, glyph, map, mirror as flip, rotate as turn, similarity, stroke_length, symmetric, Glyph, Stroke, P};
use crate::js::ord;
use crate::jsmath;
use crate::rng::Rng;
use serde_json::{json, Map, Value};
use std::f64::consts::PI;

/// `{...s, curve: cond ? true : s.curve}`: true, or the key kept as it was (added as undefined where absent).
fn curve_or_same(s: &mut Stroke, cond: bool) { if cond { s.set("curve", Value::Bool(true)); } else if !s.k.has("curve") { s.k.undef("curve"); } }
/// `{...a, curve: a.curve || b.curve}`
fn curve_or(a: &mut Stroke, b: &Stroke) {
    if a.curve() { return; }
    match b.k.0.get("curve") { Some(Slot::Val(v)) => a.set("curve", v.clone()), _ => a.k.undef("curve") }
}

/// A little wandering of every point: the hands of one generation (amount 0.025 by default).
pub fn drift(g: &Glyph, rng: &mut Rng, amount: f64) -> Glyph {
    fit0(&Glyph::new(g.strokes.iter().map(|s| s.with_pts(s.pts.iter().map(|&[x, y]| { let a = x + rng.float(-amount, amount); [a, y + rng.float(-amount, amount)] }).collect())).collect()))
}

fn plain_count(st: &[Stroke]) -> usize { st.iter().filter(|s| !s.headline() && !s.mark() && !s.head()).count() }
fn by_len(st: &[Stroke]) -> Vec<(f64, usize)> {
    let mut v: Vec<(f64, usize)> = st.iter().enumerate().map(|(i, s)| (stroke_length(s) * if s.closed() { 1.5 } else { 1.0 } + if s.headline() || s.mark() || s.head() { 9.0 } else { 0.0 }, i)).collect();
    v.sort_by(|a, b| ord(a.0 - b.0));
    v
}

/// Fewer points on each stroke (Douglas-Peucker), fewer strokes, the small ones first. Defaults 4, 0.06, 0.5.
pub fn simplify(g: &Glyph, rng: &mut Rng, max_strokes: f64, tolerance: f64, keep: f64) -> Glyph {
    let mut strokes: Vec<Stroke> = g.strokes.iter().map(|s| s.with_pts(if s.closed() { s.pts.clone() } else { peucker(&s.pts, tolerance) })).collect();
    strokes = join_touching(&strokes, 0.05);
    while plain_count(&strokes) as f64 > max_strokes {
        let bl = by_len(&strokes);
        let victim = if rng.bool(keep) { bl[0].1 } else { bl.get(1).unwrap_or(&bl[0]).1 };
        strokes.remove(victim);
    }
    fit0(&Glyph::new(strokes))
}

/// The curves taken out, directions snapped to the knife's eight (chisel) or straightened only (snap 0). Default 45.
pub fn straighten(g: &Glyph, _rng: &mut Rng, snap: f64) -> Glyph {
    let strokes = g.strokes.iter().map(|s| {
        if s.mark() { return s.clone(); }
        let pts = if s.curve() { thin(&s.pts, if s.closed() { 4 } else { 3 }) } else { s.pts.clone() };
        if snap == 0.0 || snap.is_nan() { let mut o = s.with_pts(pts); o.set("curve", Value::Bool(false)); return o; }
        let mut out: Vec<P> = pts.first().cloned().into_iter().collect();
        for i in 1..pts.len() {
            let [x0, y0] = out[i - 1];
            let (dx, dy) = (pts[i][0] - x0, pts[i][1] - y0);
            let l = jsmath::hypot2(dx, dy);
            let a = jsmath::round((jsmath::atan2(dy, dx) * 180.0) / PI / snap) * snap * (PI / 180.0);
            out.push([x0 + l * jsmath::cos(a), y0 + l * jsmath::sin(a)]);
        }
        let mut o = s.with_pts(out);
        o.set("curve", Value::Bool(false));
        o
    }).collect();
    fit0(&Glyph::new(strokes))
}

/// Strokes join and corners round: the fast hand with a pen. Defaults slant 0.1, join 0.22.
pub fn cursivise(g: &Glyph, rng: &mut Rng, slant: f64, join: f64) -> Glyph {
    let mut strokes = join_touching(&g.strokes, join);
    strokes = strokes.iter().map(|s| { let mut o = s.clone(); curve_or_same(&mut o, s.pts.len() >= 3); o.pts = s.pts.iter().map(|&[x, y]| [x + slant * (0.5 - y), y]).collect(); o }).collect();
    strokes = strokes.into_iter().map(|s| {
        if s.closed() || s.pts.len() < 3 || !rng.bool(0.3) { return s; }
        let i = rng.int(1, s.pts.len() as i64 - 2) as usize;
        let [x, y] = s.pts[i];
        let mut pts = s.pts[..i].to_vec();
        pts.push([x - 0.05, y - 0.05]);
        pts.push([x + 0.05, y - 0.05]);
        pts.extend_from_slice(&s.pts[i..]);
        let mut o = s.clone();
        o.set("curve", Value::Bool(true));
        o.pts = pts;
        o
    }).collect();
    fit0(&Glyph::new(strokes))
}

pub fn rotate(g: &Glyph, degrees: f64) -> Glyph { turn(g, degrees) }
/// Mirrored, unless the shape is the same mirrored.
pub fn mirror(g: &Glyph) -> Glyph { if symmetric(g) { g.clone() } else { flip(g) } }

/// Even size, points evenly spaced: the state's standard.
pub fn standardise(g: &Glyph) -> Glyph {
    fit(&Glyph::new(g.strokes.iter().map(|s| s.with_pts(s.pts.iter().enumerate().filter(|(i, p)| *i == 0 || dist(**p, s.pts[i - 1]) > 0.03).map(|(_, p)| *p).collect())).collect()), 0.12, 0.88)
}

fn mark_kind(g: &Glyph) -> String {
    let m: Vec<&Stroke> = g.strokes.iter().filter(|t| t.mark()).collect();
    m.iter().map(|t| t.pts.iter().map(|q| q.iter().map(|v| crate::js::num_to_string(jsmath::round(v * 4.0))).collect::<Vec<_>>().join(",")).collect::<Vec<_>>().join(";")).collect::<Vec<_>>().join("|")
}

/// Every sign told from every other (threshold 0.9 by default): where two look alike, one takes a mark.
pub fn distinguish(signs: &[Sign], rng: &mut Rng, threshold: f64) -> Result<Vec<Sign>, String> {
    let mut out: Vec<Sign> = signs.to_vec();
    let dot = |cx: f64, cy: f64| Stroke::lit(vec![[cx - 0.035, cy], [cx, cy - 0.035], [cx + 0.035, cy], [cx, cy + 0.035]], &[("curve", json!(true)), ("closed", json!(true)), ("mark", json!(true))]);
    let mark_fn = |m: usize, g: &Glyph| -> Glyph {
        let mut st = g.strokes.clone();
        st.push(match m {
            0 => dot(0.5, 0.06),
            1 => dot(0.5, 0.94),
            2 => Stroke::lit(vec![[0.2, 0.95], [0.8, 0.95]], &[("mark", json!(true))]),
            _ => Stroke::lit(vec![[0.84, 0.3], [0.94, 0.42]], &[("mark", json!(true))]),
        });
        glyph(&st)
    };
    let empty = Glyph::default();
    let kinds: Vec<String> = (0..4).map(|m| mark_kind(&mark_fn(m, &empty))).collect();
    let need = |s: &Sign| s.glyph.clone().ok_or_else(|| "Cannot read properties of undefined (reading 'strokes')".to_string());
    for i in 0..out.len() {
        for j in 0..i {
            let (gi, gj) = (need(&out[i])?, need(&out[j])?);
            if similarity(&gi, &gj) < threshold { continue; }
            if mark_kind(&gi) != mark_kind(&gj) { continue; }
            let marked = out[i].get("marked").map(|v| v.as_f64().unwrap_or(if v.is_null() { 0.0 } else { f64::NAN }));
            if marked.map_or(false, |m| m >= 2.0) { break; }
            let kj = mark_kind(&gj);
            let free: Vec<usize> = (0..4).filter(|&m| kinds[m] != kj).collect();
            let m = free[rng.pick_index(free.len()).expect("a free mark")];
            let mut o = out[i].clone();
            o.set_glyph(mark_fn(m, &gi));
            let prev = match out[i].get("marked") { Some(v) if crate::types::truthy(Some(v)) => v.as_f64().unwrap_or(f64::NAN), _ => 0.0 };
            o.set("marked", num(prev + 1.0));
            o.set("markedAt", json!("now"));
            out[i] = o;
            break;
        }
    }
    Ok(out)
}

// ---------------------------------------------------------------------------------------------------------------
// The house style of a branch, and print
// ---------------------------------------------------------------------------------------------------------------

/// A house style: `{aspect, slant, round, headline, tall}`. A number the object lacks is NaN (undefined in JS
/// arithmetic); `headline` None is undefined.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Style { pub aspect: f64, pub slant: f64, pub round: f64, pub headline: Option<bool>, pub tall: f64 }

impl Style {
    pub const NEUTRAL: Style = Style { aspect: 1.0, slant: 0.0, round: 0.0, headline: Some(false), tall: 0.0 };
    pub fn from_value(v: &Value) -> Style {
        let n = |k: &str| v.get(k).map_or(f64::NAN, |x| match x { Value::Null => 0.0, Value::Bool(b) => if *b { 1.0 } else { 0.0 }, _ => x.as_f64().unwrap_or(f64::NAN) });
        Style { aspect: n("aspect"), slant: n("slant"), round: n("round"), headline: v.get("headline").map(|h| crate::types::truthy(Some(h))), tall: n("tall") }
    }
    pub fn to_value(&self) -> Value {
        let mut m = Map::new();
        m.insert("aspect".into(), num(self.aspect));
        m.insert("slant".into(), num(self.slant));
        m.insert("round".into(), num(self.round));
        if let Some(h) = self.headline { m.insert("headline".into(), json!(h)); }
        m.insert("tall".into(), num(self.tall));
        Value::Object(m)
    }
    fn hl(&self) -> bool { self.headline.unwrap_or(false) }
}

/// A branch's own hand: mostly inherited from `parent`, `fresh` of it new (0.35 by default).
pub fn house_style(rng: &mut Rng, parent: Option<&Style>, fresh: f64) -> Style {
    let base = parent.copied().unwrap_or(Style::NEUTRAL);
    let mut mix = |a: f64, lo: f64, hi: f64| jsmath::max(lo, jsmath::min(hi, a + rng.float(-fresh, fresh) * (hi - lo)));
    let aspect = mix(base.aspect, 0.8, 1.25);
    let slant = mix(base.slant, 0.0, 0.14);
    let round = mix(base.round, -1.0, 1.0);
    let headline = if rng.bool(fresh * 0.4) { Some(!base.hl()) } else { base.headline };
    let tall = jsmath::max(0.0, jsmath::min(0.3, base.tall + rng.float(-fresh, fresh) * (0.3 - 0.0)));
    Style { aspect, slant, round, headline, tall }
}

/// A glyph moved from its parent's house style (`from`) to this stage's; None style leaves it as it is.
pub fn apply_style(g: &Glyph, style: Option<&Style>, from: Option<&Style>) -> Glyph {
    let Some(style) = style else { return g.clone() };
    let base = from.copied().unwrap_or(Style { aspect: 1.0, slant: 0.0, round: 0.0, headline: Some(false), tall: f64::NAN });
    let mut out = Glyph::new(g.strokes.iter().filter(|s| !s.headline()).cloned().collect());
    if base.hl() && !style.hl() { out = fit(&out, 0.12, 0.88); }
    out = map(&out, |[x, y]| [0.5 + (x - 0.5) * (style.aspect / base.aspect), y]);
    out = map(&out, |[x, y]| [x + (style.slant - base.slant) * (0.5 - y), y]);
    if style.round > 0.35 && base.round <= 0.35 { out = Glyph::new(out.strokes.iter().map(|s| { let mut o = s.clone(); curve_or_same(&mut o, s.pts.len() >= 3); o }).collect()); }
    if style.round < -0.35 && base.round >= -0.35 {
        out = Glyph::new(out.strokes.iter().map(|s| {
            let pts = if s.curve() && s.pts.len() > 4 { let n = s.pts.len(); s.pts.iter().enumerate().filter(|(i, _)| i % 2 == 0 || *i == n - 1).map(|(_, p)| *p).collect() } else { s.pts.clone() };
            let mut o = s.clone(); o.set("curve", Value::Bool(false)); o.pts = pts; o
        }).collect());
    }
    out = fit(&out, 0.12, 0.88);
    if style.hl() {
        let mut st = map(&out, |[x, y]| [x, 0.22 + (y - 0.12) * 0.86]).strokes;
        st.push(Stroke::lit(vec![[0.06, 0.12], [0.94, 0.12]], &[("headline", json!(true))]));
        out = Glyph::new(st);
    }
    out
}

/// Print: the forms set in type. Defaults grid 16, maxStrokes 4, snapDeg 10, square false.
pub fn typeset(g: &Glyph, grid: f64, max_strokes: f64, snap_deg: f64, square: bool) -> Glyph {
    let mut strokes: Vec<Stroke> = g.strokes.iter().map(|s| s.with_pts(if s.curve() { thin(&s.pts, if s.closed() { if square { 5 } else { 6 } } else if square { 4 } else { 5 }) } else { s.pts.clone() })).collect();
    if square { strokes = strokes.into_iter().map(|s| if s.mark() { s } else { s.with("curve", Value::Bool(false)) }).collect(); }
    strokes = join_touching(&strokes, 0.06);
    while plain_count(&strokes) as f64 > max_strokes { let bl = by_len(&strokes); strokes.remove(bl[0].1); }
    strokes.retain(|s| s.closed() || s.headline() || s.mark() || stroke_length(s) > 0.05);
    let snap = |v: f64| jsmath::round(v * grid) / grid;
    strokes = strokes.into_iter().map(|s| {
        if s.mark() || s.head() { return s; }
        if s.curve() { let p = s.pts.iter().map(|&[x, y]| [snap(x), snap(y)]).collect(); return s.with_pts(p); }
        let mut pts = vec![[snap(s.pts[0][0]), snap(s.pts[0][1])]];
        for i in 1..s.pts.len() {
            let (mut x, mut y) = (snap(s.pts[i][0]), snap(s.pts[i][1]));
            let [x0, y0] = pts[pts.len() - 1];
            let a = jsmath::abs((jsmath::atan2(y - y0, x - x0) * 180.0) / PI);
            let long = jsmath::hypot2(x - x0, y - y0) > 0.12;
            if long && (a < snap_deg || a > 180.0 - snap_deg) { y = y0; }
            else if long && jsmath::abs(a - 90.0) < snap_deg { x = x0; }
            else if square && jsmath::hypot2(x - x0, y - y0) > 0.08 { pts.push([x, y0]); }
            pts.push([x, y]);
        }
        s.with_pts(pts)
    }).collect();
    fit(&Glyph::new(strokes), 0.12, 0.88)
}

/// Douglas-Peucker, as the indices of the points kept (the JS keeps the very point objects: trace.js finds them
/// again with indexOf).
pub fn peucker_idx(pts: &[P], tol: f64) -> Vec<usize> {
    fn go(pts: &[P], lo: usize, hi: usize, tol: f64) -> Vec<usize> {
        // pts[lo..hi]
        if hi - lo < 3 { return (lo..hi).collect(); }
        let (mut max_d, mut idx) = (0.0, 0usize);
        let (a, b) = (pts[lo], pts[hi - 1]);
        for i in 1..(hi - lo - 1) {
            let d = line_dist(pts[lo + i], a, b);
            if d > max_d { max_d = d; idx = i; }
        }
        if max_d <= tol { return vec![lo, hi - 1]; }
        let mut left = go(pts, lo, lo + idx + 1, tol);
        left.pop();
        left.extend(go(pts, lo + idx, hi, tol));
        left
    }
    go(pts, 0, pts.len(), tol)
}
pub fn peucker(pts: &[P], tol: f64) -> Vec<P> { peucker_idx(pts, tol).into_iter().map(|i| pts[i]).collect() }
fn line_dist(p: P, a: P, b: P) -> f64 {
    let l2 = jsmath::pow(b[0] - a[0], 2.0) + jsmath::pow(b[1] - a[1], 2.0);
    if l2 == 0.0 || l2.is_nan() { return dist(p, a); }
    let t = jsmath::max(0.0, jsmath::min(1.0, ((p[0] - a[0]) * (b[0] - a[0]) + (p[1] - a[1]) * (b[1] - a[1])) / l2));
    dist(p, [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])])
}
/// Keep n evenly chosen points of a curve.
fn thin(pts: &[P], n: usize) -> Vec<P> {
    if pts.len() <= n { return pts.to_vec(); }
    (0..n).map(|i| pts[jsmath::round((i as f64 * (pts.len() - 1) as f64) / (n - 1) as f64) as usize]).collect()
}
pub fn join_touching(strokes: &[Stroke], eps: f64) -> Vec<Stroke> {
    let mut out: Vec<Stroke> = strokes.to_vec();
    let mut i: isize = 0;
    while (i as usize) < out.len() {
        let iu = i as usize;
        if out[iu].closed() || out[iu].mark() { i += 1; continue; }
        let mut j: isize = 0;
        while (j as usize) < out.len() {
            let (iu, ju) = (i as usize, j as usize);
            if iu == ju || out[ju].closed() || out[ju].mark() { j += 1; continue; }
            let end = *out[iu].pts.last().expect("a stroke with points");
            let start = out[ju].pts[0];
            if dist(end, start) <= eps {
                let b = out[ju].clone();
                let mut a = out[iu].clone();
                a.pts.extend_from_slice(&b.pts[1..]);
                curve_or(&mut a, &b);
                out[iu] = a;
                out.remove(ju);
                if j < i { i -= 1; }
                j = -1;
            }
            j += 1;
        }
        i += 1;
    }
    out
}

/// The stone-cutters' letters. Defaults maxStrokes 4, rows 3.
pub fn lattice(g: &Glyph, _rng: &mut Rng, max_strokes: f64, rows: f64) -> Glyph {
    let xs = [0.18, 0.5, 0.82];
    let ys: Vec<f64> = if rows == 5.0 { vec![0.12, 0.31, 0.5, 0.69, 0.88] } else { vec![0.12, 0.5, 0.88] };
    let f = fit(&Glyph::new(g.strokes.iter().filter(|t| !t.mark() && !t.headline()).cloned().collect()), 0.12, 0.88);
    let near = |v: f64, arr: &[f64]| arr.iter().fold(arr[0], |b, &a| if jsmath::abs(a - v) < jsmath::abs(b - v) { a } else { b });
    struct Piece { p: P, q: P, bulge: f64, len: f64 }
    let mut pieces: Vec<Piece> = vec![];
    let mut rings: Vec<Stroke> = vec![];
    for t in &f.strokes {
        if t.closed() && t.curve() {
            let px: Vec<f64> = t.pts.iter().map(|q| q[0]).collect();
            let py: Vec<f64> = t.pts.iter().map(|q| q[1]).collect();
            let (bx0, bx1, by0, by1) = (jsmath::min_of(&px), jsmath::max_of(&px), jsmath::min_of(&py), jsmath::max_of(&py));
            let (mut x0, mut x1, mut y0, mut y1) = (near(bx0, &xs), near(bx1, &xs), near(by0, &ys), near(by1, &ys));
            if x0 == x1 { x0 = jsmath::max(xs[0], x0 - 0.16); x1 = jsmath::min(xs[2], x1 + 0.16); }
            if y0 == y1 { y0 = jsmath::max(ys[0], y0 - 0.19); y1 = jsmath::min(ys[ys.len() - 1], y1 + 0.19); }
            let (cx, cy, rx, ry) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0, (x1 - x0) / 2.0, (y1 - y0) / 2.0);
            rings.push(Stroke::pcc((0..8).map(|i| { let i = i as f64; [cx + rx * jsmath::cos((PI * i) / 4.0), cy + ry * jsmath::sin((PI * i) / 4.0)] }).collect(), true, true));
            continue;
        }
        let mut pts = t.pts.clone();
        if t.closed() { pts.push(t.pts[0]); }
        let line = if t.curve() { peucker(&pts, 0.12) } else { peucker(&pts, 0.06) };
        for i in 1..line.len() {
            let (a, b) = (line[i - 1], line[i]);
            if dist(a, b) < 0.1 { continue; }
            let (p, q) = ([near(a[0], &xs), near(a[1], &ys)], [near(b[0], &xs), near(b[1], &ys)]);
            if p[0] == q[0] && p[1] == q[1] { continue; }
            let mut bulge = 0.0;
            if t.curve() {
                let mid = pts[pts.len() / 2];
                let (dx, dy) = (q[0] - p[0], q[1] - p[1]);
                let l = jsmath::hypot2(dx, dy);
                let side = ((mid[0] - p[0]) * dy - (mid[1] - p[1]) * dx) / or_f(l, 1.0);
                bulge = if jsmath::abs(side) > 0.04 { jsmath::sign(side) } else { 0.0 };
            }
            pieces.push(Piece { p, q, bulge, len: dist(p, q) });
        }
    }
    let key = |x: &Piece| {
        let s = |p: P| format!("{},{}", crate::js::num_to_string(p[0]), crate::js::num_to_string(p[1]));
        let mut v = vec![s(x.p), s(x.q)];
        v.sort_by(|a, b| crate::js::cmp16(a, b));
        v.join("|")
    };
    let mut seen = std::collections::HashSet::new();
    let mut kept: Vec<Piece> = pieces.into_iter().filter(|x| seen.insert(key(x))).collect();
    while (kept.len() + rings.len()) as f64 > max_strokes && !kept.is_empty() {
        let mut m = 0;
        for k in 1..kept.len() { if kept[k].len < kept[m].len { m = k; } }
        kept.remove(m);
    }
    if kept.is_empty() && rings.is_empty() { return g.clone(); }
    let strokes = kept.iter().map(|x| {
        let (p, q, bulge) = (x.p, x.q, x.bulge);
        if bulge == 0.0 || bulge.is_nan() { return Stroke::pcc(vec![p, q], false, false); }
        let (dx, dy) = (q[0] - p[0], q[1] - p[1]);
        let l = jsmath::hypot2(dx, dy);
        let k = 0.22 * l;
        let m = [(p[0] + q[0]) / 2.0 + (dy / l) * k * bulge, (p[1] + q[1]) / 2.0 - (dx / l) * k * bulge];
        Stroke::pcc(vec![p, m, q], true, false)
    });
    let mut out = rings;
    out.extend(strokes);
    out.extend(g.strokes.iter().filter(|t| t.mark() || t.headline()).cloned());
    Glyph::new(out)
}

/// Print's tidying: no specks, and an end that stops just short of another stroke drawn on to meet it.
pub fn tidy(g: &Glyph) -> Glyph {
    let mut st: Vec<Stroke> = g.strokes.iter().map(|t| {
        if t.closed() || t.pts.len() < 3 { return t.clone(); }
        let mut pts = vec![t.pts[0]];
        for i in 1..t.pts.len() {
            let q = t.pts[i];
            if pts.len() >= 2 && dist(q, pts[pts.len() - 2]) < 0.04 { pts.pop(); continue; }
            pts.push(q);
        }
        t.with_pts(pts)
    }).collect();
    st.retain(|t| t.mark() || t.headline() || t.closed() || stroke_length(t) >= 0.1);
    for ti in 0..st.len() {
        if st[ti].mark() || st[ti].closed() { continue; }
        let last = st[ti].pts.len().wrapping_sub(1);
        for end in [0usize, last] {
            let mut best: Option<P> = None;
            let mut bd = 0.08;
            for ui in 0..st.len() {
                if ui == ti || st[ui].mark() { continue; }
                let (u, q) = (&st[ui], st[ti].pts[end]);
                for i in 1..u.pts.len() {
                    let (a, b) = (u.pts[i - 1], u.pts[i]);
                    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                    let l2 = or_f(dx * dx + dy * dy, 1e-9);
                    let w = jsmath::max(0.0, jsmath::min(1.0, ((q[0] - a[0]) * dx + (q[1] - a[1]) * dy) / l2));
                    let c = [a[0] + w * dx, a[1] + w * dy];
                    let d = dist(q, c);
                    if d > 0.012 && d < bd { bd = d; best = Some(c); }
                }
            }
            if let Some(b) = best { st[ti].pts[end] = b; }
        }
    }
    Glyph::new(st)
}

/// The heads of the Thai, Lao and Khmer letters. Defaults share 0.8, r 0.07.
pub fn head_loops(g: &Glyph, rng: &mut Rng, share: f64, r: f64) -> Glyph {
    if !rng.bool(share) { return g.clone(); }
    let mut c: Vec<&Stroke> = g.strokes.iter().filter(|t| !t.mark() && !t.closed() && !t.headline()).collect();
    c.sort_by(|a, b| ord(stroke_length(b) - stroke_length(a)));
    let Some(main) = c.first() else { return g.clone() };
    if stroke_length(main) < 0.25 { return g.clone(); }
    let (a, b) = (main.pts[0], main.pts[1]);
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let l = or_f(jsmath::hypot2(dx, dy), 1.0);
    let cc = [a[0] - (dx / l) * r + (dy / l) * r * 0.6, a[1] - (dy / l) * r - (dx / l) * r * 0.6];
    let lp = Stroke::lit((0..6).map(|i| { let i = i as f64; [cc[0] + r * jsmath::cos((PI * i) / 3.0), cc[1] + r * jsmath::sin((PI * i) / 3.0)] }).collect(), &[("curve", json!(true)), ("closed", json!(true)), ("head", json!(true))]);
    let mut st = g.strokes.clone();
    st.push(lp);
    fit(&Glyph::new(st), 0.12, 0.88)
}

/// The palm-leaf hand: every stroke goes round. Default bow 0.08.
pub fn round_hand(g: &Glyph, rng: &mut Rng, bow: f64) -> Glyph {
    Glyph::new(g.strokes.iter().map(|t| {
        if t.mark() || t.head() || t.headline() { return t.clone(); }
        if t.pts.len() == 2 {
            let (a, b) = (t.pts[0], t.pts[1]);
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let l = or_f(jsmath::hypot2(dx, dy), 1.0);
            let side = if rng.bool(0.5) { 1.0 } else { -1.0 };
            let mut o = t.with_pts(vec![a, [(a[0] + b[0]) / 2.0 + (dy / l) * bow * l * side, (a[1] + b[1]) / 2.0 - (dx / l) * bow * l * side], b]);
            o.set("curve", json!(true));
            return o;
        }
        t.with("curve", json!(true))
    }).collect())
}

fn centroid(all: &[P]) -> (f64, f64) {
    let (mut sx, mut sy) = (0.0, 0.0);
    for q in all { sx += q[0]; }
    for q in all { sy += q[1]; }
    (sx / all.len() as f64, sy / all.len() as f64)
}
fn second_longest(body: &[&Stroke]) -> Option<Stroke> {
    let mut v: Vec<&Stroke> = body.to_vec();
    v.sort_by(|a, b| ord(stroke_length(b) - stroke_length(a)));
    v.get(1).map(|s| (*s).clone())
}

/// The Burmese circle.
pub fn circlise(g: &Glyph, _rng: &mut Rng) -> Glyph {
    let body: Vec<&Stroke> = g.strokes.iter().filter(|t| !t.mark() && !t.head() && !t.headline()).collect();
    if body.is_empty() { return g.clone(); }
    let all: Vec<P> = body.iter().flat_map(|t| t.pts.iter().cloned()).collect();
    let (cx, cy) = centroid(&all);
    let gap = jsmath::atan2(0.5 - cy, 0.5 - cx);
    let arc: Vec<P> = (0..9).map(|i| { let a = gap + 0.55 + (i as f64 * (2.0 * PI - 1.1)) / 8.0; [0.5 + 0.34 * jsmath::cos(a), 0.5 + 0.34 * jsmath::sin(a)] }).collect();
    let mut out = vec![Stroke::pcc(arc, true, false)];
    if let Some(k) = second_longest(&body) { out.push(inner_bar(&k)); }
    out.extend(g.strokes.iter().filter(|t| t.mark() || t.head() || t.headline()).cloned());
    Glyph::new(out)
}

fn inner_bar(t: &Stroke) -> Stroke {
    let (a, z) = (t.pts[0], t.pts[t.pts.len() - 1]);
    let level = jsmath::abs(z[0] - a[0]) >= jsmath::abs(z[1] - a[1]);
    if level { Stroke::pcc(vec![[0.4, 0.5], [0.6, 0.5]], false, false) } else { Stroke::pcc(vec![[0.5, 0.42], [0.5, 0.6]], false, false) }
}

/// The block's frame dropped when the signs become letters.
pub fn unframe(g: &Glyph) -> Glyph {
    let b = |t: &Stroke| {
        let xs: Vec<f64> = t.pts.iter().map(|q| q[0]).collect();
        let ys: Vec<f64> = t.pts.iter().map(|q| q[1]).collect();
        (jsmath::max_of(&xs) - jsmath::min_of(&xs)) * (jsmath::max_of(&ys) - jsmath::min_of(&ys))
    };
    let mut closed: Vec<usize> = (0..g.strokes.len()).filter(|&i| g.strokes[i].closed()).collect();
    closed.sort_by(|&x, &y| ord(b(&g.strokes[y]) - b(&g.strokes[x])));
    let Some(&big) = closed.first() else { return g.clone() };
    if b(&g.strokes[big]) < 0.35 || g.strokes.len() < 2 { return g.clone(); }
    fit(&Glyph::new(g.strokes.iter().enumerate().filter(|(i, _)| *i != big).map(|(_, t)| t.clone()).collect()), 0.12, 0.88)
}

/// The Thai body.
pub fn thai_body(g: &Glyph, _rng: &mut Rng) -> Glyph {
    let body: Vec<&Stroke> = g.strokes.iter().filter(|t| !t.mark() && !t.headline() && !t.head()).collect();
    if body.is_empty() { return g.clone(); }
    let all: Vec<P> = body.iter().flat_map(|t| t.pts.iter().cloned()).collect();
    let (cx, cy) = centroid(&all);
    let (x0, x1, y0, y1, r) = (0.22, 0.78, 0.38, 0.86, 0.08);
    let open = if jsmath::abs(cx - 0.5) > jsmath::abs(cy - 0.5) { if cx > 0.5 { "left" } else { "right" } } else if cy > 0.5 { "top" } else { "bottom" };
    let ring: [P; 8] = [[x0 + r, y0], [x1 - r, y0], [x1, y0 + r], [x1, y1 - r], [x1 - r, y1], [x0 + r, y1], [x0, y1 - r], [x0, y0 + r]];
    let gap_at = match open { "top" => 0, "right" => 2, "bottom" => 4, _ => 6 };
    let path: Vec<P> = (0..7).map(|i| ring[(gap_at + 1 + i) % 8]).collect();
    let start = path[0];
    let lp = Stroke::lit((0..6).map(|i| { let i = i as f64; [start[0] + 0.07 * jsmath::cos((PI * i) / 3.0), start[1] + 0.07 * jsmath::sin((PI * i) / 3.0)] }).collect(), &[("curve", json!(true)), ("closed", json!(true)), ("head", json!(true))]);
    let mut out = vec![Stroke::pcc(path, true, false), lp];
    if let Some(k) = second_longest(&body) { let ib = inner_bar(&k); let p = ib.pts.iter().map(|&[x, y]| [x, y + 0.12]).collect(); out.push(ib.with_pts(p)); }
    out.extend(g.strokes.iter().filter(|t| t.mark() || t.headline()).cloned());
    Glyph::new(out)
}

fn turn_of(ax: f64, ay: f64, bx: f64, by: f64) -> f64 {
    jsmath::acos(jsmath::max(-1.0, jsmath::min(1.0, (ax * bx + ay * by) / or_f(jsmath::hypot2(ax, ay) * jsmath::hypot2(bx, by), 1e-9)))) * 180.0 / PI
}
fn turn_at(a: P, b: P, c: P) -> f64 {
    let (ax, ay, bx, by) = (b[0] - a[0], b[1] - a[1], c[0] - b[0], c[1] - b[1]);
    (jsmath::acos(jsmath::max(-1.0, jsmath::min(1.0, (ax * bx + ay * by) / or_f(jsmath::hypot2(ax, ay) * jsmath::hypot2(bx, by), 1e-9)))) * 180.0) / PI
}
fn plen(p: &[P]) -> f64 { let mut l = 0.0; for k in 0..p.len() { l = l + if k != 0 { dist(p[k - 1], p[k]) } else { 0.0 }; } l }

fn cross(p1: P, p2: P, p3: P, p4: P) -> Option<P> {
    let d = (p2[0] - p1[0]) * (p4[1] - p3[1]) - (p2[1] - p1[1]) * (p4[0] - p3[0]);
    if jsmath::abs(d) < 1e-9 { return None; }
    let t = ((p3[0] - p1[0]) * (p4[1] - p3[1]) - (p3[1] - p1[1]) * (p4[0] - p3[0])) / d;
    let u = ((p3[0] - p1[0]) * (p2[1] - p1[1]) - (p3[1] - p1[1]) * (p2[0] - p1[0])) / d;
    if t >= 0.0 && t <= 1.0 && u >= 0.0 && u <= 1.0 { Some([p1[0] + t * (p2[0] - p1[0]), p1[1] + t * (p2[1] - p1[1])]) } else { None }
}

/// The type designer's finishing pass. Defaults snapDeg 12, weld 0.055, reach 0.12, maxStrokes 4.
pub fn finish(g: &Glyph, snap_deg: f64, weld: f64, reach: f64, max_strokes: f64) -> Glyph {
    let keep: Vec<Stroke> = g.strokes.iter().filter(|t| t.mark() || t.head() || t.headline()).map(|t| {
        if !t.mark() || !t.closed() { return t.clone(); }
        let mut sx = 0.0; for q in &t.pts { sx += q[0]; }
        let mut sy = 0.0; for q in &t.pts { sy += q[1]; }
        let (cx, cy) = (sx / t.pts.len() as f64, sy / t.pts.len() as f64);
        let mut o = t.clone();
        o.set("curve", json!(true));
        o.pts = (0..6).map(|i| { let i = i as f64; [cx + 0.035 * jsmath::cos((PI * i) / 3.0), cy + 0.035 * jsmath::sin((PI * i) / 3.0)] }).collect();
        o
    }).collect();
    let mut st: Vec<Stroke> = g.strokes.iter().filter(|t| !t.mark() && !t.head() && !t.headline())
        .map(|t| t.with_pts(t.pts.iter().enumerate().filter(|(i, q)| *i == 0 || dist(**q, t.pts[i - 1]) > 1e-4).map(|(_, q)| *q).collect()))
        .filter(|t| t.pts.len() >= 2).collect();
    st = st.into_iter().map(|t| {
        if !t.closed() || t.curve() || t.pts.len() < 3 { return t; }
        let mut seq = t.pts.clone(); seq.push(t.pts[0]); seq.push(t.pts[1]);
        for i in 1..seq.len() - 1 {
            if turn_at(seq[i - 1], seq[i], seq[i + 1]) > 150.0 { let mut o = t.clone(); o.set("closed", json!(false)); o.pts.push(t.pts[0]); return o; }
        }
        t
    }).collect();
    st = st.into_iter().map(|t| if t.curve() && !t.closed() && t.pts.len() >= 4 && dist(t.pts[0], t.pts[t.pts.len() - 1]) < 0.12 && stroke_length(&t) > 0.5 { t.with("closed", json!(true)) } else { t }).collect();
    st = st.into_iter().map(|t| {
        if !t.closed() || !t.curve() || t.pts.len() < 4 { return t; }
        let xs: Vec<f64> = t.pts.iter().map(|q| q[0]).collect();
        let ys: Vec<f64> = t.pts.iter().map(|q| q[1]).collect();
        let (x0, x1, y0, y1) = (jsmath::min_of(&xs), jsmath::max_of(&xs), jsmath::min_of(&ys), jsmath::max_of(&ys));
        if x1 - x0 < 0.1 || y1 - y0 < 0.1 {
            let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
            let mut o = t.clone(); o.set("closed", json!(false)); o.set("curve", json!(false));
            o.pts = if x1 - x0 >= y1 - y0 { vec![[x0, cy], [x1, cy]] } else { vec![[cx, y0], [cx, y1]] };
            return o;
        }
        let (cx, cy, rx, ry) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0, (x1 - x0) / 2.0, (y1 - y0) / 2.0);
        t.with_pts((0..8).map(|i| { let i = i as f64; [cx + rx * jsmath::cos((PI * i) / 4.0), cy + ry * jsmath::sin((PI * i) / 4.0)] }).collect())
    }).collect();
    st.retain(|t| t.closed() || t.kind() == Some("dian") || stroke_length(t) >= 0.08);
    // 0. no hairpins
    let mut split: Vec<Stroke> = vec![];
    for t in &st {
        if t.closed() { split.push(t.clone()); continue; }
        let mut cur: Vec<P> = vec![t.pts[0]];
        let mut i = 1;
        while i < t.pts.len() {
            let prev = cur[cur.len() - 1];
            let q = t.pts[i];
            cur.push(q);
            let Some(&nxt) = t.pts.get(i + 1) else { break };
            let (ax, ay, bx, by) = (q[0] - prev[0], q[1] - prev[1], nxt[0] - q[0], nxt[1] - q[1]);
            let turn = turn_of(ax, ay, bx, by);
            if turn > 100.0 {
                let rest_len = plen(&t.pts[i..]);
                let cur_len = plen(&cur);
                if turn > 150.0 && rest_len < 0.12 { break; }
                if turn > 150.0 && cur_len < 0.12 { cur = vec![q]; i += 1; continue; }
                split.push(t.with_pts(cur));
                cur = vec![q];
            }
            i += 1;
        }
        if cur.len() >= 2 { split.push(t.with_pts(cur)); }
    }
    st = split;
    // 1. angles set true
    for t in st.iter_mut() {
        if t.curve() { continue; }
        for i in 1..t.pts.len() {
            let (a, b) = (t.pts[i - 1], t.pts[i]);
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let l = jsmath::hypot2(dx, dy);
            if l < 0.08 { continue; }
            let ang = (jsmath::atan2(dy, dx) * 180.0) / PI;
            for target in [-180.0, -135.0, -90.0, -45.0, 0.0, 45.0, 90.0, 135.0, 180.0] {
                if jsmath::abs(ang - target) <= snap_deg && jsmath::abs(ang - target) > 0.01 {
                    let r = (target * PI) / 180.0;
                    t.pts[i] = [a[0] + jsmath::cos(r) * l, a[1] + jsmath::sin(r) * l];
                    break;
                }
            }
        }
    }
    // 2. ends that nearly meet welded to one point
    let mut ends: Vec<(usize, usize)> = vec![];
    for (k, t) in st.iter().enumerate() { if !t.closed() { ends.push((k, 0)); ends.push((k, t.pts.len() - 1)); } }
    for i in 0..ends.len() {
        let (ki, pi) = ends[i];
        let mut group = vec![(ki, pi)];
        for j in i + 1..ends.len() {
            let (kj, pj) = ends[j];
            if kj == ki { continue; }
            if dist(st[ki].pts[pi], st[kj].pts[pj]) <= weld { group.push((kj, pj)); }
        }
        if group.len() < 2 { continue; }
        let n = group.len() as f64;
        let mut c = [0.0, 0.0];
        for &(k, p) in &group { c = [c[0] + st[k].pts[p][0] / n, c[1] + st[k].pts[p][1] / n]; }
        for &(k, p) in &group { st[k].pts[p] = c; }
    }
    // 3. an end just short of a stroke, or just past it, set on it
    let onto = |q: P, u: &Stroke| -> (Option<P>, f64) {
        let (mut best, mut bd) = (None, f64::INFINITY);
        for i in 1..u.pts.len() {
            let (a, b) = (u.pts[i - 1], u.pts[i]);
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let l2 = or_f(dx * dx + dy * dy, 1e-9);
            let w = jsmath::max(0.0, jsmath::min(1.0, ((q[0] - a[0]) * dx + (q[1] - a[1]) * dy) / l2));
            let c = [a[0] + w * dx, a[1] + w * dy];
            let d = dist(q, c);
            if d < bd { bd = d; best = Some(c); }
        }
        (best, bd)
    };
    for ti in 0..st.len() {
        if st[ti].closed() || st[ti].pts.len() < 2 { continue; }
        let n = st[ti].pts.len();
        for end in [0usize, n - 1] {
            let t = &st[ti];
            let q = t.pts[end];
            let inner = t.pts[if end == 0 { 1 } else { n - 2 }];
            let mut best: Option<P> = None;
            let mut bd = weld;
            for ui in 0..st.len() {
                if ui == ti { continue; }
                let u = &st[ui];
                let (c, d) = onto(q, u);
                if d > 0.004 && d < bd { bd = d; best = c; }
                let (_c2, d2) = onto(inner, u);
                if !t.curve() && d2 > 0.004 && dist(q, inner) > 0.1 {
                    for i in 1..u.pts.len() {
                        if let Some(x) = cross(inner, q, u.pts[i - 1], u.pts[i]) {
                            if dist(x, q) < weld * 1.4 && dist(x, q) > 0.004 { bd = 0.0; best = Some(x); }
                        }
                    }
                }
            }
            if best.is_none() && !t.curve() {
                let (dx, dy) = (q[0] - inner[0], q[1] - inner[1]);
                let l = or_f(jsmath::hypot2(dx, dy), 1e-9);
                let far = [q[0] + (dx / l) * reach, q[1] + (dy / l) * reach];
                let (mut hit, mut hd) = (None, f64::INFINITY);
                for ui in 0..st.len() {
                    if ui == ti { continue; }
                    let u = &st[ui];
                    for i in 1..u.pts.len() {
                        if let Some(x) = cross(q, far, u.pts[i - 1], u.pts[i]) { if dist(x, q) < hd { hd = dist(x, q); hit = Some(x); } }
                    }
                }
                if hit.is_some() && hd > 0.004 { best = hit; }
            }
            if let Some(b) = best { st[ti].pts[end] = b; }
        }
    }
    // 3b. a stroke lying along another is one stroke: the shorter goes
    {
        let on_line = |q: P, u: &Stroke| {
            let mut bd = f64::INFINITY;
            for i in 1..u.pts.len() {
                let (a, b) = (u.pts[i - 1], u.pts[i]);
                let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                let l2 = or_f(dx * dx + dy * dy, 1e-9);
                let w = jsmath::max(0.0, jsmath::min(1.0, ((q[0] - a[0]) * dx + (q[1] - a[1]) * dy) / l2));
                bd = jsmath::min(bd, dist(q, [a[0] + w * dx, a[1] + w * dy]));
            }
            bd
        };
        let samples = |t: &Stroke| { let mut out = vec![]; for i in 1..t.pts.len() { for k in 0..=4 { let k = k as f64; out.push([t.pts[i - 1][0] + ((t.pts[i][0] - t.pts[i - 1][0]) * k) / 4.0, t.pts[i - 1][1] + ((t.pts[i][1] - t.pts[i - 1][1]) * k) / 4.0]); } } out };
        let mut drop = vec![false; st.len()];
        for i in 0..st.len() { for j in 0..st.len() {
            if i == j || drop[i] || drop[j] || st[i].closed() || st[j].closed() { continue; }
            if stroke_length(&st[i]) > stroke_length(&st[j]) { continue; }
            if samples(&st[i]).iter().all(|q| on_line(*q, &st[j]) < 0.06) { drop[i] = true; }
        } }
        let mut k = 0;
        st.retain(|_| { let keep = !drop[k]; k += 1; keep });
    }
    // 4. strokes that meet end to end drawn as one line
    let mut merged = true;
    while merged {
        merged = false;
        'outer: for i in 0..st.len() { for j in 0..st.len() {
            if i == j || st[i].closed() || st[j].closed() || st[i].curve() != st[j].curve() { continue; }
            let (a, b) = (&st[i], &st[j]);
            let tail = a.pts[a.pts.len() - 1];
            let pick: Vec<P> = if dist(tail, b.pts[0]) < 0.002 { b.pts.clone() } else if dist(tail, b.pts[b.pts.len() - 1]) < 0.002 { b.pts.iter().rev().cloned().collect() } else { continue };
            if st.iter().enumerate().any(|(k, u)| k != i && k != j && u.pts.iter().any(|q| dist(*q, tail) < 0.002)) { continue; }
            {
                let (p0, p2) = (a.pts[a.pts.len() - 2], pick[1]);
                let turn = turn_of(tail[0] - p0[0], tail[1] - p0[1], p2[0] - tail[0], p2[1] - tail[1]);
                if turn > 100.0 { continue; }
            }
            let mut na = a.clone();
            na.pts.extend_from_slice(&pick[1..]);
            st[i] = na;
            st.remove(j);
            merged = true;
            break 'outer;
        } }
    }
    while st.len() as f64 > max_strokes {
        let mut m = 0;
        for k in 1..st.len() { if stroke_length(&st[k]) < stroke_length(&st[m]) { m = k; } }
        st.remove(m);
    }
    st.extend(keep);
    Glyph::new(st)
}

pub use super::strokes::map as map_glyph;
