//! js/engine/script/strokes.js: glyphs as strokes, and the pens (DUCTUS) that ink them.
use super::obj::{f, num, or_f, Keys, Slot};
use crate::js::{num_to_string, str_to_num, to_fixed};
use crate::jsmath;
use serde_json::{json, Map, Value};
use std::f64::consts::PI;

pub type P = [f64; 2];

/// A stroke: `pts` and the other keys in their JS order (`pts` sits at its `Slot::Here`).
#[derive(Clone, Debug, PartialEq)]
pub struct Stroke {
    pub pts: Vec<P>,
    pub k: Keys,
}

/// A glyph: `{strokes}`.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Glyph {
    pub strokes: Vec<Stroke>,
}

impl Stroke {
    /// An object literal `{pts, k1: v1, ...}` (pts first).
    pub fn lit(pts: Vec<P>, kv: &[(&str, Value)]) -> Stroke {
        let mut k = Keys::new();
        k.here("pts");
        for (key, v) in kv { k.set(key, v.clone()); }
        Stroke { pts, k }
    }
    /// `{pts, curve, closed}`
    pub fn pcc(pts: Vec<P>, curve: bool, closed: bool) -> Stroke { Stroke::lit(pts, &[("curve", Value::Bool(curve)), ("closed", Value::Bool(closed))]) }
    /// `{...s, pts}`
    pub fn with_pts(&self, pts: Vec<P>) -> Stroke { Stroke { pts, k: self.k.clone() } }
    /// `{...s, key: v}`
    pub fn with(&self, key: &str, v: Value) -> Stroke { let mut s = self.clone(); s.k.set(key, v); s }
    pub fn set(&mut self, key: &str, v: Value) { self.k.set(key, v); }
    pub fn curve(&self) -> bool { self.k.truthy("curve") }
    pub fn closed(&self) -> bool { self.k.truthy("closed") }
    pub fn mark(&self) -> bool { self.k.truthy("mark") }
    pub fn headline(&self) -> bool { self.k.truthy("headline") }
    pub fn head(&self) -> bool { self.k.truthy("head") }
    pub fn kind(&self) -> Option<&str> { self.k.str("kind") }

    pub fn from_value(v: &Value) -> Stroke {
        let m = v.as_object().expect("stroke is an object");
        let (mut k, typed) = Keys::from_map(m, &["pts"]);
        let pts = typed.into_iter().next().map(|(_, p)| pts_of(&p)).unwrap_or_else(|| { k.0.shift_remove("pts"); vec![] });
        Stroke { pts, k }
    }
    pub fn to_value(&self) -> Value {
        Value::Object(self.k.to_map(|_| Some(pts_value(&self.pts))))
    }
}

pub fn pts_of(v: &Value) -> Vec<P> {
    v.as_array().map(|a| a.iter().map(|q| { let q = q.as_array().expect("point"); [f(q.get(0).unwrap_or(&Value::Null)), f(q.get(1).unwrap_or(&Value::Null))] }).collect()).unwrap_or_default()
}
pub fn pts_value(pts: &[P]) -> Value { Value::Array(pts.iter().map(|p| json!([num(p[0]), num(p[1])])).collect()) }
pub fn strokes_value(st: &[Stroke]) -> Value { Value::Array(st.iter().map(|s| s.to_value()).collect()) }
pub fn strokes_of(v: &Value) -> Vec<Stroke> { v.as_array().map(|a| a.iter().map(Stroke::from_value).collect()).unwrap_or_default() }

impl Glyph {
    pub fn new(strokes: Vec<Stroke>) -> Glyph { Glyph { strokes } }
    pub fn from_value(v: &Value) -> Glyph { Glyph { strokes: strokes_of(&v["strokes"]) } }
    pub fn to_value(&self) -> Value { let mut m = Map::new(); m.insert("strokes".into(), strokes_value(&self.strokes)); Value::Object(m) }
}

// ---------------------------------------------------------------------------------------------------------------
// Making and measuring
// ---------------------------------------------------------------------------------------------------------------

/// `stroke(pts, opts)`: the canonical stroke, `{pts, curve, closed, mark?, headline?, kind?, head?}`.
pub fn stroke(pts: &[P], opts: &Keys) -> Stroke {
    let mut s = Stroke::pcc(pts.to_vec(), opts.truthy("curve"), opts.truthy("closed"));
    if opts.truthy("mark") { s.set("mark", Value::Bool(true)); }
    if opts.truthy("headline") { s.set("headline", Value::Bool(true)); }
    if opts.truthy("kind") { s.set("kind", opts.get("kind").cloned().unwrap()); }
    if opts.truthy("head") { s.set("head", Value::Bool(true)); }
    s
}
/// `glyph(strokes)`
pub fn glyph(strokes: &[Stroke]) -> Glyph { Glyph { strokes: strokes.iter().map(|s| stroke(&s.pts, &s.k)).collect() } }
/// `clone(g)`
pub fn clone(g: &Glyph) -> Glyph { glyph(&g.strokes) }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BBox { pub x0: f64, pub y0: f64, pub x1: f64, pub y1: f64, pub w: f64, pub h: f64 }

pub fn bbox_of<'a>(strokes: impl IntoIterator<Item = &'a Stroke>) -> BBox {
    let (mut x0, mut y0, mut x1, mut y1) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    for s in strokes { for p in &s.pts { x0 = jsmath::min(x0, p[0]); y0 = jsmath::min(y0, p[1]); x1 = jsmath::max(x1, p[0]); y1 = jsmath::max(y1, p[1]); } }
    if x0.is_finite() { BBox { x0, y0, x1, y1, w: x1 - x0, h: y1 - y0 } } else { BBox { x0: 0.0, y0: 0.0, x1: 1.0, y1: 1.0, w: 1.0, h: 1.0 } }
}
pub fn bbox(g: &Glyph) -> BBox { bbox_of(&g.strokes) }

/// Fit the glyph into the box from `lo` to `hi` (defaults 0.12, 0.88), keeping its proportions.
pub fn fit(g: &Glyph, lo: f64, hi: f64) -> Glyph {
    let b = bbox(g);
    let span = jsmath::max(jsmath::max(b.w, b.h), 1e-6);
    let k = (hi - lo) / span;
    let dx = lo + ((hi - lo) - b.w * k) / 2.0 - b.x0 * k;
    let dy = lo + ((hi - lo) - b.h * k) / 2.0 - b.y0 * k;
    map(g, |[x, y]| [x * k + dx, y * k + dy])
}
pub fn fit0(g: &Glyph) -> Glyph { fit(g, 0.12, 0.88) }

pub fn map(g: &Glyph, mut f: impl FnMut(P) -> P) -> Glyph {
    Glyph { strokes: g.strokes.iter().map(|s| s.with_pts(s.pts.iter().map(|p| f(*p)).collect())).collect() }
}

pub fn rotate(g: &Glyph, degrees: f64) -> Glyph {
    let a = (degrees * PI) / 180.0;
    let (c, s) = (jsmath::cos(a), jsmath::sin(a));
    fit0(&map(g, |[x, y]| [0.5 + (x - 0.5) * c - (y - 0.5) * s, 0.5 + (x - 0.5) * s + (y - 0.5) * c]))
}
pub fn mirror(g: &Glyph) -> Glyph { map(g, |[x, y]| [1.0 - x, y]) }
pub fn flip_y(g: &Glyph) -> Glyph { map(g, |[x, y]| [x, 1.0 - y]) }

#[inline]
pub fn dist(a: P, b: P) -> f64 { jsmath::hypot2(a[0] - b[0], a[1] - b[1]) }
/// `strokeLength(s)`
pub fn length(pts: &[P]) -> f64 { let mut l = 0.0; for i in 1..pts.len() { l += dist(pts[i - 1], pts[i]); } l }
pub fn stroke_length(s: &Stroke) -> f64 { length(&s.pts) }

/// Is the shape the same when mirrored?
pub fn symmetric(g: &Glyph) -> bool {
    let (a, b) = (raster(g, RASTER), raster(&mirror(g), RASTER));
    let (mut same, mut all) = (0.0, 0.0);
    for i in 0..a.len() { if a[i] != 0 || b[i] != 0 { all += 1.0; if a[i] != 0 && b[i] != 0 { same += 1.0; } } }
    if all != 0.0 { same / all > 0.8 } else { true }
}

/// How alike two glyphs are to a reader, 0 to 1.
pub fn similarity(g1: &Glyph, g2: &Glyph) -> f64 {
    let strip = |g: &Glyph| Glyph { strokes: g.strokes.iter().filter(|s| !s.headline()).cloned().collect() };
    const N: usize = 28;
    let (a, b) = (raster(&strip(g1), N), raster(&strip(g2), N));
    let near = |grid: &[u8], i: usize| {
        let (x, y) = ((i % N) as isize, (i / N) as isize);
        for dy in -1isize..=1 { for dx in -1isize..=1 {
            let (xx, yy) = (x + dx, y + dy);
            if xx >= 0 && yy >= 0 && xx < N as isize && yy < N as isize && grid[yy as usize * N + xx as usize] != 0 { return true; }
        } }
        false
    };
    let (mut na, mut nb, mut hit) = (0.0, 0.0, 0.0);
    for i in 0..a.len() {
        if a[i] != 0 { na += 1.0; if near(&b, i) { hit += 1.0; } }
        if b[i] != 0 { nb += 1.0; if near(&a, i) { hit += 1.0; } }
    }
    if na + nb != 0.0 { hit / (na + nb) } else { 1.0 }
}

const RASTER: usize = 14;
fn raster(g: &Glyph, n: usize) -> Vec<u8> {
    let mut grid = vec![0u8; n * n];
    let nf = n as f64;
    for s in sampled(&fit(g, 0.08, 0.92), 60.0) {
        for i in 1..s.len() {
            let m = jsmath::max(2.0, jsmath::ceil(dist(s[i - 1], s[i]) * nf * 2.0));
            let mut k = 0.0;
            while k <= m {
                let t = k / m;
                let x = jsmath::floor((s[i - 1][0] + (s[i][0] - s[i - 1][0]) * t) * nf);
                let y = jsmath::floor((s[i - 1][1] + (s[i][1] - s[i - 1][1]) * t) * nf);
                if x >= 0.0 && y >= 0.0 && x < nf && y < nf {
                    let (x, y) = (x as usize, y as usize);
                    grid[y * n + x] = 1;
                    if x + 1 < n { grid[y * n + x + 1] = 1; }
                    if y + 1 < n { grid[(y + 1) * n + x] = 1; }
                }
                k += 1.0;
            }
        }
    }
    grid
}

// ---------------------------------------------------------------------------------------------------------------
// Curves
// ---------------------------------------------------------------------------------------------------------------

/// Each stroke as a dense polyline, curves smoothed through their points (Catmull-Rom).
pub fn sampled(g: &Glyph, per_segment: f64) -> Vec<Vec<P>> {
    sampled_strokes(&g.strokes, per_segment)
}
pub fn sampled_strokes(strokes: &[Stroke], per_segment: f64) -> Vec<Vec<P>> {
    strokes.iter().map(|s| {
        let closed = s.closed();
        let mut pp = s.pts.clone();
        if closed { if let Some(&p0) = s.pts.first() { pp.push(p0); } else { pp.push([f64::NAN, f64::NAN]); } }
        if !s.curve() || pp.len() < 3 { return pp; }
        let mut out = vec![];
        let n = s.pts.len() as isize;
        let at = |i: isize| -> P {
            if closed { s.pts[(((i % n) + n) % n) as usize] } else { pp[(jsmath::max(0.0, jsmath::min((pp.len() - 1) as f64, i as f64))) as usize] }
        };
        for i in 0..pp.len() - 1 {
            let (p0, p1, p2, p3) = (at(i as isize - 1), pp[i], pp[i + 1], at(i as isize + 2));
            let mut k = 0.0;
            while k < per_segment {
                let t = k / per_segment;
                let t2 = t * t;
                let t3 = t2 * t;
                out.push([
                    0.5 * ((2.0 * p1[0]) + (-p0[0] + p2[0]) * t + (2.0 * p0[0] - 5.0 * p1[0] + 4.0 * p2[0] - p3[0]) * t2 + (-p0[0] + 3.0 * p1[0] - 3.0 * p2[0] + p3[0]) * t3),
                    0.5 * ((2.0 * p1[1]) + (-p0[1] + p2[1]) * t + (2.0 * p0[1] - 5.0 * p1[1] + 4.0 * p2[1] - p3[1]) * t2 + (-p0[1] + 3.0 * p1[1] - 3.0 * p2[1] + p3[1]) * t3),
                ]);
                k += 1.0;
            }
        }
        out.push(pp[pp.len() - 1]);
        out
    }).collect()
}

// ---------------------------------------------------------------------------------------------------------------
// The pens
// ---------------------------------------------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Profile { Even, Wedge, Brush, Nib }

#[derive(Clone, Copy, Debug)]
pub struct Ductus {
    pub key: &'static str,
    pub label: &'static str,
    pub width: f64,
    pub profile: Profile,
    pub nib: f64,
    pub cap_round: bool,
    pub curves: bool,
    pub serif: bool,
    pub round: bool,
    pub note: &'static str,
}

const fn du(key: &'static str, label: &'static str, width: f64, profile: Profile, nib: f64, cap_round: bool, curves: bool, serif: bool, round: bool, note: &'static str) -> Ductus {
    Ductus { key, label, width, profile, nib, cap_round, curves, serif, round, note }
}
use Profile::*;
pub const DUCTUS: [Ductus; 14] = [
    du("painted", "painted", 0.055, Even, f64::NAN, true, true, false, false, "the first signs were pictures, drawn and painted before anyone cut them"),
    du("incised", "incised on bone", 0.035, Even, f64::NAN, false, false, false, false, "a point on bone or wood cuts straight lines; curves become angles (Chinese oracle bone script, the runes)"),
    du("chisel", "cut in stone", 0.05, Even, f64::NAN, false, false, true, false, "a chisel likes straight cuts and leaves a small foot at each end (Roman capitals, early Greek)"),
    du("stylus", "pressed into clay", 0.11, Wedge, f64::NAN, false, false, false, false, "a reed stylus pressed into wet clay leaves a wedge at each push (cuneiform)"),
    du("brush", "brushed", 0.1, Brush, f64::NAN, false, true, false, false, "a brush thickens as it presses and thins as it lifts (Chinese regular script)"),
    du("pen", "reed pen", 0.085, Nib, 30.0, false, true, false, false, "a broad nib is thick across its edge and thin along it (Latin, Greek, Arabic hands)"),
    du("cast", "cast in bronze", 0.075, Even, f64::NAN, true, true, false, false, "cut into a clay mould and cast: thick strokes, rounded ends (the Chinese bronze inscriptions)"),
    du("relief", "carved in relief", 0.05, Even, f64::NAN, true, true, false, false, "cut in relief on stone, the picture whole, every curve kept (the Egyptian hieroglyphs on temple walls)"),
    du("seal", "seal script", 0.045, Even, f64::NAN, false, true, false, false, "thin lines of one weight, curving, every sign in the same tall frame (the Qin small seal script of 221 BC)"),
    du("song", "printed, Song face", 0.08, Nib, 0.0, false, true, true, false, "cut in wood for printing: thin across, thick down, a small foot at the turns (the Song typeface of the Chinese block printers)"),
    du("leaf", "on palm leaf", 0.04, Even, f64::NAN, true, true, false, true, "a point on a palm leaf must curve: a straight stroke splits the leaf (the round scripts of south India, Burma, Java)"),
    du("roman", "printed, with serifs", 0.08, Nib, 25.0, false, true, true, false, "the printed roman of the 1470s (Jenson): the pen's thick and thin made regular, with the chisel's feet"),
    du("type", "printed, sans-serif", 0.075, Even, f64::NAN, true, true, false, false, "the grotesque and geometric faces of the 1800s and 1900s: one even line, no feet"),
    // a placeholder past the table's end, never matched by a key
    du("", "", 0.0, Even, f64::NAN, false, false, false, false, ""),
];
/// `DUCTUS[key] || DUCTUS.pen`
pub fn ductus(key: &str) -> &'static Ductus {
    DUCTUS[..13].iter().find(|d| d.key == key).unwrap_or(&DUCTUS[5])
}
/// `DUCTUS` as JSON, as the JS object writes it.
pub fn ductus_value() -> Value {
    let mut m = Map::new();
    for d in &DUCTUS[..13] {
        let mut o = Map::new();
        o.insert("label".into(), json!(d.label));
        o.insert("width".into(), num(d.width));
        o.insert("profile".into(), json!(match d.profile { Even => "even", Wedge => "wedge", Brush => "brush", Nib => "nib" }));
        if d.profile == Nib { o.insert("nib".into(), num(d.nib)); }
        if d.cap_round { o.insert("cap".into(), json!("round")); }
        o.insert("curves".into(), json!(d.curves));
        if d.serif { o.insert("serif".into(), json!(true)); }
        if d.round { o.insert("round".into(), json!(true)); }
        o.insert("note".into(), json!(d.note));
        m.insert(d.key.into(), Value::Object(o));
    }
    Value::Object(m)
}

/// The glyph inked with the ductus, as filled rings in unit coordinates, each wound the same way.
pub fn to_rings(g: &Glyph, ductus_key: &str, per_segment: f64) -> Vec<Vec<P>> {
    let d = ductus(ductus_key);
    let mut shown: Vec<Stroke> = g.strokes.clone();
    if !d.curves { shown = g.strokes.iter().map(|s| s.with("curve", Value::Bool(false))).collect(); }
    if d.round { shown = g.strokes.iter().map(|s| s.with("curve", Value::Bool(true))).collect(); }
    let mut rings: Vec<Vec<P>> = vec![];
    let lines = sampled_strokes(&shown, per_segment);
    for k in 0..lines.len() {
        let a = &lines[k];
        let whole: Vec<P> = a.iter().enumerate().filter(|(i, q)| *i == 0 || dist(**q, a[i - 1]) > 1e-4).map(|(_, q)| *q).collect();
        if whole.len() < 2 { continue; }
        if d.profile == Wedge { rings.extend(wedges(&whole, d.width)); continue; }
        for (pts, closed) in unfolded(&whole, shown.get(k).map_or(false, |s| s.closed()), 100.0) {
            if pts.len() < 2 { continue; }
            rings.push(ribbon(&pts, d, closed));
            if d.serif && pts.len() <= 3 && dist(pts[0], pts[pts.len() - 1]) > 0.35 { rings.extend(serifs(&pts, d.width)); }
        }
    }
    rings.into_iter().map(|r| oriented(&r)).collect()
}

/// The glyph as an SVG path of the filled rings, scaled to `size` (defaults pen, 100, 10).
pub fn to_path(g: &Glyph, ductus_key: &str, size: f64, per_segment: f64) -> String {
    to_rings(g, ductus_key, per_segment).iter().map(|r| ring_path(r, size)).collect::<Vec<_>>().join(" ")
}

fn turn_deg(a: P, b: P, c: P) -> f64 {
    let (ax, ay, bx, by) = (b[0] - a[0], b[1] - a[1], c[0] - b[0], c[1] - b[1]);
    (jsmath::acos(jsmath::max(-1.0, jsmath::min(1.0, (ax * bx + ay * by) / or_f(jsmath::hypot2(ax, ay) * jsmath::hypot2(bx, by), 1e-9)))) * 180.0) / PI
}

/// A polyline cut at every turn sharper than `deg`; each piece with its `closed` flag.
fn unfolded(pts: &[P], closed: bool, deg: f64) -> Vec<(Vec<P>, bool)> {
    let mut seq = pts.to_vec();
    if closed { seq.push(pts[0]); }
    let mut cuts = vec![];
    for i in 1..seq.len().saturating_sub(1) { if turn_deg(seq[i - 1], seq[i], seq[i + 1]) > deg { cuts.push(i); } }
    if cuts.is_empty() { return vec![(pts.to_vec(), closed)]; }
    let mut out = vec![];
    let mut start = 0;
    cuts.push(seq.len() - 1);
    for c in cuts { out.push((seq[start..=c].to_vec(), false)); start = c; }
    out
}

fn oriented(ring: &[P]) -> Vec<P> {
    let mut a = 0.0;
    for i in 0..ring.len() { let [x1, y1] = ring[i]; let [x2, y2] = ring[(i + 1) % ring.len()]; a += x1 * y2 - x2 * y1; }
    if a < 0.0 { ring.iter().rev().cloned().collect() } else { ring.to_vec() }
}
fn ring_path(ring: &[P], size: f64) -> String {
    format!("M{}Z", oriented(ring).iter().map(|[x, y]| format!("{},{}", to_fixed(x * size, 1), to_fixed(y * size, 1))).collect::<Vec<_>>().join("L"))
}

fn ribbon(pts: &[P], d: &Ductus, closed: bool) -> Vec<P> {
    let mut total = 0.0;
    for (i, p) in pts.iter().enumerate() { total = total + if i != 0 { dist(pts[i - 1], *p) } else { 0.0 }; }
    let total = or_f(total, 1e-6);
    let (mut left, mut right) = (vec![], vec![]);
    let mut along = 0.0;
    let n = pts.len();
    for i in 0..n {
        let prev = pts[i.saturating_sub(1)];
        let next = pts[(i + 1).min(n - 1)];
        if i != 0 { along += dist(pts[i - 1], pts[i]); }
        let (tx, ty) = (next[0] - prev[0], next[1] - prev[1]);
        let len = or_f(jsmath::hypot2(tx, ty), 1e-6);
        let (nx, ny) = (-ty / len, tx / len);
        let mut miter = 1.0;
        if i > 0 && i < n - 1 {
            let (ax, ay) = (pts[i][0] - prev[0], pts[i][1] - prev[1]);
            let al = or_f(jsmath::hypot2(ax, ay), 1e-6);
            let cos = if al < 1e-3 { 1.0 } else { jsmath::abs((-ay / al) * nx + (ax / al) * ny) };
            miter = if cos >= 0.66 { 1.0 / cos } else { 1.0 };
        }
        let t = along / total;
        let mut w = d.width;
        if d.profile == Brush { w = d.width * (0.25 + 0.75 * jsmath::pow(jsmath::sin(PI * jsmath::min(1.0, jsmath::max(0.0, t))), 0.6)); }
        else if d.profile == Nib {
            let theta = jsmath::atan2(ty, tx);
            let nib = (d.nib * PI) / 180.0;
            w = d.width * (0.22 + 0.78 * jsmath::abs(jsmath::sin(theta - nib)));
        }
        left.push([pts[i][0] + nx * w * miter / 2.0, pts[i][1] + ny * w * miter / 2.0]);
        right.push([pts[i][0] - nx * w * miter / 2.0, pts[i][1] - ny * w * miter / 2.0]);
    }
    let mut caps: [Vec<P>; 2] = [vec![], vec![]];
    if d.cap_round && !closed && n >= 2 {
        let hw = d.width / 2.0;
        let back = |p: P, q: P| -> Vec<P> {
            let (tx, ty) = (q[0] - p[0], q[1] - p[1]);
            let len = or_f(jsmath::hypot2(tx, ty), 1e-6);
            let (ux, uy) = (tx / len, ty / len);
            let (nx, ny) = (-uy, ux);
            (0..5).map(|i| { let a = -PI / 2.0 - ((i as f64 + 1.0) * PI) / 6.0; [p[0] + hw * (jsmath::cos(a) * ux + jsmath::sin(a) * nx), p[1] + hw * (jsmath::cos(a) * uy + jsmath::sin(a) * ny)] }).collect()
        };
        let front = |p: P, q: P| -> Vec<P> {
            let (tx, ty) = (p[0] - q[0], p[1] - q[1]);
            let len = or_f(jsmath::hypot2(tx, ty), 1e-6);
            let (ux, uy) = (tx / len, ty / len);
            let (nx, ny) = (-uy, ux);
            (0..5).map(|i| { let a = PI / 2.0 - ((i as f64 + 1.0) * PI) / 6.0; [p[0] + hw * (jsmath::cos(a) * ux + jsmath::sin(a) * nx), p[1] + hw * (jsmath::cos(a) * uy + jsmath::sin(a) * ny)] }).collect()
        };
        caps[0] = back(pts[0], pts[1]);
        caps[1] = front(pts[n - 1], pts[n - 2]);
    }
    let mut out = left;
    out.extend(caps[1].iter().cloned());
    out.extend(right.into_iter().rev());
    out.extend(caps[0].iter().cloned());
    out
}

fn wedges(pts: &[P], width: f64) -> Vec<Vec<P>> {
    let mut out = vec![];
    for i in 1..pts.len() {
        let (a, b) = (pts[i - 1], pts[i]);
        let l = dist(a, b);
        if l < 0.02 { continue; }
        let (ux, uy) = ((b[0] - a[0]) / l, (b[1] - a[1]) / l);
        let (nx, ny) = (-uy, ux);
        let head = jsmath::min(width, l * 0.6);
        out.push(vec![
            [a[0] + nx * width / 2.0, a[1] + ny * width / 2.0],
            [a[0] + ux * head * 0.4 + nx * width * 0.12, a[1] + uy * head * 0.4 + ny * width * 0.12],
            [b[0] + nx * 0.006, b[1] + ny * 0.006],
            [b[0] - nx * 0.006, b[1] - ny * 0.006],
            [a[0] + ux * head * 0.4 - nx * width * 0.12, a[1] + uy * head * 0.4 - ny * width * 0.12],
            [a[0] - nx * width / 2.0, a[1] - ny * width / 2.0],
        ]);
    }
    out
}

fn serifs(pts: &[P], width: f64) -> Vec<Vec<P>> {
    let mut out = vec![];
    let n = pts.len();
    for (p, q) in [(pts[0], pts[1]), (pts[n - 1], pts[n - 2])] {
        let (tx, ty) = (q[0] - p[0], q[1] - p[1]);
        let len = or_f(jsmath::hypot2(tx, ty), 1e-6);
        let (nx, ny) = (-ty / len, tx / len);
        let f = width * 1.1;
        out.push(vec![
            [p[0] + nx * f, p[1] + ny * f],
            [p[0] - nx * f, p[1] - ny * f],
            [p[0] - nx * f + tx / len * width * 0.5, p[1] - ny * f + ty / len * width * 0.5],
            [p[0] + nx * f + tx / len * width * 0.5, p[1] + ny * f + ty / len * width * 0.5],
        ]);
    }
    out
}

/// The ink's box (headlines left out), each side to three places.
pub fn ink_box(g: &Glyph) -> [f64; 4] {
    let b = bbox_of(g.strokes.iter().filter(|s| !s.headline()));
    let r = |x: f64| str_to_num(&to_fixed(x, 3));
    [r(b.x0), r(b.x1), r(b.y0), r(b.y1)]
}
pub fn ink_box_value(g: &Glyph) -> Value { let [x0, x1, y0, y1] = ink_box(g); json!({ "x0": num(x0), "x1": num(x1), "y0": num(y0), "y1": num(y1) }) }
pub fn stroke_count(g: &Glyph) -> usize { g.strokes.len() }

fn two(v: f64) -> String {
    let s = num_to_string(jsmath::max(0.0, jsmath::min(99.0, jsmath::round(v * 99.0))));
    if s.len() < 2 { format!("{}{}", "0".repeat(2 - s.len()), s) } else { s }
}
pub fn encode_strokes(g: &Glyph) -> String {
    g.strokes.iter().map(|t| format!("{}{}{}:{}", if t.curve() { "c" } else { "" }, if t.closed() { "o" } else { "" }, if t.mark() { "m" } else { "" },
        t.pts.iter().map(|&[x, y]| format!("{}{}", two(x), two(y))).collect::<String>())).collect::<Vec<_>>().join(" ")
}
pub fn decode_strokes(d: &str) -> Result<Glyph, String> {
    let mut strokes = vec![];
    for part in d.split(' ').filter(|p| !p.is_empty()) {
        let mut it = part.split(':');
        let flags = it.next().unwrap_or("");
        let nums = it.next().ok_or_else(|| "Cannot read properties of undefined (reading 'length')".to_string())?;
        let u: Vec<u16> = nums.encode_utf16().collect();
        let mut pts = vec![];
        let mut i = 0;
        while i + 3 < u.len() {
            let a = str_to_num(&String::from_utf16_lossy(&u[i..i + 2])) / 99.0;
            let b = str_to_num(&String::from_utf16_lossy(&u[i + 2..i + 4])) / 99.0;
            pts.push([a, b]);
            i += 4;
        }
        let mut s = Stroke::pcc(pts, flags.contains('c'), flags.contains('o'));
        if flags.contains('m') { s.set("mark", Value::Bool(true)); }
        strokes.push(s);
    }
    Ok(Glyph { strokes })
}
/// The path `hydrate` draws for an encoded sign on first use (the getter itself is not data).
pub fn hydrated_path(d: &str, ductus_key: &str) -> Result<String, String> { Ok(to_path(&decode_strokes(d)?, ductus_key, 100.0, 4.0)) }

#[allow(dead_code)]
fn _unused(_: Slot) {}
