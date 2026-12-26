//! js/engine/script/logo.js: word-signs, the way Chinese writes (pictures, borrowed signs, meaning-and-sound
//! compounds), the changes of the hand stage by stage (bone, bronze, seal, clerical, regular, print, simplified),
//! and another people taking the signs up.
//!
//! Also here, as [`apply_step`]: the step table scripts/build-scripts.js runs a stage's `steps` through, so a
//! stage can be built from its spec.
use super::evolve::{self as E, peucker};
use super::obj::{js_string, num, or_f, Keys, Sign, Slot};
use super::pictograms::{drawable, pictogram};
use super::strokes::{bbox, bbox_of, dist, fit, glyph, rotate, sampled, similarity, stroke_length, Glyph, Stroke, P};
use crate::jsmath;
use crate::rng::{derive, Rng};
use crate::types::truthy;
use crate::fx::IndexMap;
use serde_json::{json, Map, Value};
use crate::fx::{HashMap, HashSet};
use std::f64::consts::PI;

/// The marks a scribe does not hear: tone letters, length, aspiration, ejection, lowering, nasality, palatal and
/// labial colour (`/[˥-˩ːʰʼ̞̃ʲʷ]/gu`).
pub fn base(ipa: &str) -> String {
    ipa.chars().filter(|&c| !(('\u{2E5}'..='\u{2E9}').contains(&c) || matches!(c, 'ː' | 'ʰ' | 'ʼ' | '\u{31E}' | '\u{303}' | 'ʲ' | 'ʷ'))).collect()
}

/// The radical each domain's words take.
pub const RADICAL: [(&str, &str); 25] = [
    ("action", "hand"), ("body", "bone"), ("quality", "heart"), ("cognition", "heart"), ("animal", "dog"), ("motion", "foot"), ("society", "person"), ("person", "person"),
    ("speech", "mouth"), ("nature", "earth"), ("time", "sun"), ("kinship", "woman"), ("space", "road"), ("plant", "leaf"), ("food", "pot"), ("tool", "knife"), ("craft", "rope"),
    ("dwelling", "house"), ("weather", "rain"), ("agriculture", "grain"), ("trade", "shell"), ("religion", "god"), ("war", "spear"), ("perception", "eye"), ("colour", "rope"),
];
pub fn radical(domain: &str) -> Option<&'static str> { RADICAL.iter().find(|(d, _)| *d == domain).map(|(_, r)| *r) }
pub fn radical_value() -> Value { let mut m = Map::new(); for (d, r) in RADICAL { m.insert(d.into(), json!(r)); } Value::Object(m) }

const TOP: [&str; 3] = ["rain", "leaf", "house"];
const BOTTOM: [(&str, f64); 5] = [("heart", 0.5), ("shell", 0.6), ("earth", 0.3), ("woman", 0.2), ("pot", 0.5)];
const ENCLOSE: [&str; 2] = ["door", "wall"];
fn layout_for(radical: &str, rng: &mut Rng) -> &'static str {
    if TOP.contains(&radical) { "top" } else if ENCLOSE.contains(&radical) { "enclose" } else if rng.float(0.0, 1.0) < BOTTOM.iter().find(|(r, _)| *r == radical).map_or(0.0, |x| x.1) { "bottom" } else { "left" }
}
const LOANED: [&str; 2] = ["grammar", "quantity"];
const LOANED_POS: [&str; 11] = ["pron", "adv", "dem", "interrog", "quant", "num", "neg", "adp", "conj", "part", "art"];

/// The clerical change: every closed curve squared, every arc squared off.
pub fn square_rings(g: &Glyph) -> Glyph {
    Glyph::new(g.strokes.iter().map(|s| {
        if !s.curve() || s.mark() { return s.clone(); }
        if !s.closed() {
            let (a, z) = (s.pts[0], s.pts[s.pts.len() - 1]);
            let (dx, dy) = (z[0] - a[0], z[1] - a[1]);
            let l = or_f(jsmath::hypot2(dx, dy), 1e-6);
            let (mut far, mut off) = (0.0f64, [0.0, 0.0]);
            for p in &s.pts {
                let d = ((p[0] - a[0]) * dy - (p[1] - a[1]) * dx) / l;
                if jsmath::abs(d) > jsmath::abs(far) { far = d; off = [(dy / l) * d, (-dx / l) * d]; }
            }
            let mut o = s.with("curve", json!(false));
            o.pts = if jsmath::abs(far) < 0.05 { vec![a, z] } else { vec![a, [a[0] + off[0], a[1] + off[1]], [z[0] + off[0], z[1] + off[1]], z] };
            return o;
        }
        let b = bbox_of([s]);
        let (w, h) = (jsmath::max(b.w, 0.06), jsmath::max(b.h, 0.06));
        let (cx, cy) = (b.x0 + b.w / 2.0, b.y0 + b.h / 2.0);
        let mut o = s.with("curve", json!(false));
        o.pts = vec![[cx - w / 2.0, cy - h / 2.0], [cx + w / 2.0, cy - h / 2.0], [cx + w / 2.0, cy + h / 2.0], [cx - w / 2.0, cy + h / 2.0]];
        o
    }).collect())
}

/// The beasts the bone scribes stood on their tails.
pub const STANDING: [&str; 12] = ["horse", "dog", "cow", "bull", "ox", "sheep", "goat", "pig", "deer", "fish", "snake", "crab"];
pub fn stand_up(g: &Glyph) -> Glyph { let b = bbox(g); if b.w > b.h * 1.15 { fit(&rotate(g, -90.0), 0.12, 0.88) } else { g.clone() } }

/// The bronze casters' line.
pub fn round_out(g: &Glyph) -> Glyph {
    fit(&Glyph::new(g.strokes.iter().map(|s| if s.mark() || s.pts.len() < 3 { s.clone() } else { s.with("curve", json!(true)) }).collect()), 0.1, 0.9)
}

/// The seal script: tall, of one weight, every stroke a smooth curve.
pub fn sealify(g: &Glyph) -> Glyph {
    let out = Glyph::new(g.strokes.iter().map(|s| {
        if s.mark() { return s.clone(); }
        let mut o = s.clone();
        if s.pts.len() >= 3 || s.closed() { o.set("curve", json!(true)); } else if !o.k.has("curve") { o.k.undef("curve"); }
        o
    }).collect());
    let f = fit(&out, 0.12, 0.88);
    let b = bbox(&f);
    Glyph::new(f.strokes.iter().map(|s| s.with_pts(s.pts.iter().map(|&[x, y]| [0.5 + (x - 0.5) * 0.8, 0.06 + ((y - b.y0) / jsmath::max(b.h, 0.05)) * 0.88]).collect())).collect())
}

/// The clerical change (libian). Defaults maxStrokes 6, grid 6, wide 1.25.
pub fn libian(g: &Glyph, max_strokes: f64, grid: f64, wide: f64) -> Glyph {
    let mut pieces: Vec<(P, P)> = vec![];
    let lines = sampled(g, 4.0);
    for k in 0..lines.len() {
        if g.strokes[k].mark() { continue; }
        let line = peucker(&lines[k], 0.07);
        for i in 1..line.len() { pieces.push((line[i - 1], line[i])); }
    }
    let snap = |v: f64| jsmath::round(v * grid) / grid;
    let gap = |a: f64, d: f64| { let x = jsmath::abs(a - d) % 180.0; jsmath::min(x, 180.0 - x) };
    struct K { kind: &'static str, pts: Vec<P> }
    let mut strokes: Vec<K> = vec![];
    for (a, b) in pieces {
        let l = dist(a, b);
        if l < 0.05 { continue; }
        let (mx, my) = ((a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0);
        if l < 0.13 { strokes.push(K { kind: "dian", pts: vec![[mx - 0.03, my - 0.035], [mx + 0.025, my + 0.03]] }); continue; }
        let mut ang = (jsmath::atan2(b[1] - a[1], b[0] - a[0]) * 180.0) / PI;
        if ang < 0.0 { ang += 180.0; }
        let dir = [0.0, 45.0, 90.0, 135.0].iter().fold(0.0, |best, &d| if gap(ang, d) < gap(ang, best) { d } else { best });
        let (r, h) = ((dir * PI) / 180.0, l / 2.0);
        let mut p = [snap(mx - jsmath::cos(r) * h), snap(my - jsmath::sin(r) * h)];
        let mut q = [snap(mx + jsmath::cos(r) * h), snap(my + jsmath::sin(r) * h)];
        if dist(p, q) < 0.05 { continue; }
        if if dir == 0.0 { p[0] > q[0] } else { p[1] > q[1] } { std::mem::swap(&mut p, &mut q); }
        strokes.push(K { kind: if dir == 0.0 { "heng" } else if dir == 90.0 { "shu" } else if dir == 135.0 { "pie" } else { "na" }, pts: vec![p, q] });
    }
    let along = |s: &K, t: &K, i: usize, j: usize| jsmath::abs(s.pts[0][j] - t.pts[0][j]) < 0.02 && s.pts[0][i] <= t.pts[1][i] + 0.02 && t.pts[0][i] <= s.pts[1][i] + 0.02;
    let same = |s: &K, t: &K| s.kind == t.kind && if s.kind == "heng" { along(s, t, 0, 1) } else if s.kind == "shu" { along(s, t, 1, 0) } else { false };
    let mut i = 0;
    while i < strokes.len() {
        let mut j = i + 1;
        while j < strokes.len() {
            if !same(&strokes[i], &strokes[j]) { j += 1; continue; }
            let ax = if strokes[i].kind == "heng" { 0 } else { 1 };
            let mut all: Vec<P> = strokes[i].pts.iter().chain(strokes[j].pts.iter()).cloned().collect();
            all.sort_by(|u, v| crate::js::ord(u[ax] - v[ax]));
            strokes[i].pts = vec![all[0], all[all.len() - 1]];
            strokes.remove(j);
            j = i + 1;
        }
        i += 1;
    }
    while strokes.len() as f64 > max_strokes {
        let mut order: Vec<(f64, usize)> = strokes.iter().enumerate().map(|(i, s)| (if s.kind == "dian" { 0.0 } else { dist(s.pts[0], s.pts[1]) }, i)).collect();
        order.sort_by(|a, b| crate::js::ord(a.0 - b.0));
        strokes.remove(order[0].1);
    }
    let mut out: Vec<Stroke> = strokes.iter().map(|s| Stroke::lit(s.pts.clone(), &[("curve", json!(false)), ("closed", json!(false)), ("kind", json!(s.kind))])).collect();
    let mut joined = vec![false; out.len()];
    let hengs: Vec<usize> = (0..out.len()).filter(|&i| out[i].kind() == Some("heng")).collect();
    for h in hengs {
        let v = (0..out.len()).find(|&x| out[x].kind() == Some("shu") && !joined[x] && dist(out[h].pts[1], out[x].pts[0]) <= 0.06);
        let Some(v) = v else { continue };
        let (hp0, hp1, vp0, vp1) = (out[h].pts[0], out[h].pts[1], out[v].pts[0], out[v].pts[1]);
        out[h].pts = vec![hp0, [vp0[0], hp1[1]], vp1];
        out[h].set("kind", json!("zhe"));
        joined[v] = true;
    }
    let out: Vec<Stroke> = out.into_iter().enumerate().filter(|(i, _)| !joined[*i]).map(|(_, s)| s).map(|s| {
        if s.kind() == Some("heng") && s.pts.len() == 2 && dist(s.pts[0], s.pts[1]) > 0.35 {
            let (a, b) = (s.pts[0], s.pts[1]);
            let mut o = s.with_pts(vec![a, [a[0] + (b[0] - a[0]) * 0.35, a[1] - 0.02], [a[0] + (b[0] - a[0]) * 0.75, a[1] + 0.012], [b[0], b[1] - 0.03]]);
            o.set("curve", json!(true));
            return o;
        }
        if (s.kind() != Some("pie") && s.kind() != Some("na")) || s.pts.len() != 2 { return s; }
        let (a, b) = (s.pts[0], s.pts[1]);
        let m = [(a[0] + b[0]) / 2.0 + if s.kind() == Some("pie") { 0.025 } else { -0.025 }, (a[1] + b[1]) / 2.0 + 0.02];
        let mut o = s.with_pts(vec![a, m, b]);
        o.set("curve", json!(true));
        o
    }).collect();
    let mut all = out;
    all.extend(g.strokes.iter().filter(|t| t.mark()).cloned());
    let f = fit(&Glyph::new(all), 0.12, 0.88);
    fit(&Glyph::new(f.strokes.iter().map(|s| s.with_pts(s.pts.iter().map(|&[x, y]| [0.5 + (x - 0.5) * wide, 0.5 + (y - 0.5) / wide]).collect())).collect()), 0.1, 0.9)
}

/// What makes a written sign look made rather than drawn.
pub fn regularise(g: &Glyph) -> Glyph {
    let marks: Vec<Stroke> = g.strokes.iter().filter(|t| t.mark()).cloned().collect();
    let mut dots = 0;
    let mut st: Vec<Stroke> = g.strokes.iter().filter(|t| !t.mark()).cloned()
        .filter(|t| if t.kind() == Some("dian") { dots += 1; dots <= 2 } else { stroke_length(t) >= 0.14 || t.closed() }).collect();
    let flat = |t: &Stroke, ax: usize| { let (a, z) = (t.pts[0], t.pts[t.pts.len() - 1]); !t.closed() && jsmath::abs(a[1 - ax] - z[1 - ax]) < 0.03 && jsmath::abs(a[ax] - z[ax]) > 0.2 };
    for ax in [0usize, 1] {
        let lines: Vec<usize> = (0..st.len()).filter(|&i| flat(&st[i], ax)).collect();
        let span = |t: &Stroke| { let v: Vec<f64> = t.pts.iter().map(|q| q[ax]).collect(); (jsmath::min_of(&v), jsmath::max_of(&v)) };
        let mut groups: Vec<Vec<usize>> = vec![];
        for &t in &lines {
            let (a0, a1) = span(&st[t]);
            let grp = groups.iter_mut().find(|gr| gr.iter().any(|&u| { let (b0, b1) = span(&st[u]); jsmath::min(a1, b1) - jsmath::max(a0, b0) >= 0.5 * jsmath::min(a1 - a0, b1 - b0) }));
            if let Some(grp) = grp { grp.push(t); } else { groups.push(vec![t]); }
        }
        for grp in groups.iter_mut() {
            if grp.len() < 3 { continue; }
            grp.sort_by(|&a, &b| crate::js::ord(st[a].pts[0][1 - ax] - st[b].pts[0][1 - ax]));
            let (lo, hi) = (st[grp[0]].pts[0][1 - ax], st[grp[grp.len() - 1]].pts[0][1 - ax]);
            let n = grp.len();
            for (i, &t) in grp.iter().enumerate() {
                let v = lo + ((hi - lo) * i as f64) / (n - 1) as f64;
                st[t].pts = st[t].pts.iter().map(|q| if ax == 0 { [q[0], v] } else { [v, q[1]] }).collect();
            }
        }
    }
    let nearest_on = |q: P, t: &Stroke| -> (Option<P>, f64) {
        let (mut best, mut bd) = (None, f64::INFINITY);
        for i in 1..t.pts.len() {
            let (a, b) = (t.pts[i - 1], t.pts[i]);
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let l2 = or_f(dx * dx + dy * dy, 1e-9);
            let u = jsmath::max(0.0, jsmath::min(1.0, ((q[0] - a[0]) * dx + (q[1] - a[1]) * dy) / l2));
            let c = [a[0] + u * dx, a[1] + u * dy];
            let d = dist(q, c);
            if d < bd { bd = d; best = Some(c); }
        }
        (best, bd)
    };
    for ti in 0..st.len() {
        if st[ti].kind() == Some("dian") || st[ti].closed() { continue; }
        let last = st[ti].pts.len() - 1;
        for end in [0, last] {
            let (mut best, mut bd) = (None, 0.1);
            for ui in 0..st.len() {
                if ui == ti || st[ui].kind() == Some("dian") { continue; }
                let (c, d) = nearest_on(st[ti].pts[end], &st[ui]);
                if d > 0.015 && d < bd { bd = d; best = c; }
            }
            if let Some(b) = best { st[ti].pts[end] = b; }
        }
    }
    st.extend(marks);
    let b = bbox_of(&st);
    let (sx, sy) = (if b.w < 0.1 { 1.0 } else { 0.8 / b.w }, if b.h < 0.1 { 1.0 } else { 0.8 / b.h });
    let (mut fx, mut fy) = (sx, sy);
    if b.w >= 0.1 && b.h >= 0.1 { if fx > fy * 1.6 { fx = fy * 1.6; } if fy > fx * 1.6 { fy = fx * 1.6; } }
    let (cx, cy) = (b.x0 + b.w / 2.0, b.y0 + b.h / 2.0);
    Glyph::new(st.iter().map(|t| t.with_pts(t.pts.iter().map(|&[x, y]| [0.5 + (x - cx) * fx, 0.5 + (y - cy) * fy]).collect())).collect())
}

/// The regular script (kaishu).
pub fn kaishu(g: &Glyph) -> Glyph {
    let b = bbox(g);
    let k = b.w / jsmath::max(b.h, 0.05);
    let out = if k > 1.05 { Glyph::new(g.strokes.iter().map(|s| s.with_pts(s.pts.iter().map(|&[x, y]| [x, b.y0 + (y - b.y0) * jsmath::min(k, 1.3)]).collect())).collect()) } else { g.clone() };
    let out = Glyph::new(out.strokes.iter().map(|s| {
        if s.kind() == Some("heng") && s.pts.len() > 2 { let mut o = s.with_pts(vec![s.pts[0], [s.pts[s.pts.len() - 1][0], s.pts[0][1]]]); o.set("curve", json!(false)); return o; }
        if s.kind() == Some("shu") && s.pts.len() == 2 && dist(s.pts[0], s.pts[1]) > 0.4 { let z = s.pts[1]; return s.with_pts(vec![s.pts[0], z, [z[0] - 0.07, z[1] - 0.05]]); }
        s.clone()
    }).collect());
    fit(&out, 0.12, 0.88)
}

/// The cursive road to the simplified signs (takes an rng in JS and draws nothing). Defaults maxStrokes 3, reach 0.3.
pub fn contract(g: &Glyph, max_strokes: f64, reach: f64) -> Glyph {
    let mut order: Vec<Stroke> = g.strokes.iter().filter(|s| !s.mark()).map(|s| {
        let mut pts = s.pts.clone();
        if s.closed() { pts.push(s.pts[0]); }
        let mut o = s.with_pts(pts);
        o.set("closed", json!(false));
        o
    }).collect();
    order.sort_by(|a, b| crate::js::ord((a.pts[0][1] + a.pts[0][0] * 0.3) - (b.pts[0][1] + b.pts[0][0] * 0.3)));
    let mut runs: Vec<Stroke> = vec![];
    for s in order {
        if let Some(last) = runs.last_mut() { if dist(last.pts[last.pts.len() - 1], s.pts[0]) <= reach { last.pts.extend_from_slice(&s.pts); continue; } }
        runs.push(s);
    }
    let mut out: Vec<Stroke> = runs.iter().map(|r| { let mut o = r.with_pts(peucker(&r.pts, 0.05)); o.set("curve", json!(r.pts.len() > 3)); o }).collect();
    while out.len() as f64 > max_strokes {
        let mut by_len: Vec<(f64, usize)> = out.iter().enumerate().map(|(i, s)| (stroke_length(s), i)).collect();
        by_len.sort_by(|a, b| crate::js::ord(a.0 - b.0));
        out.remove(by_len[0].1);
    }
    out.extend(g.strokes.iter().filter(|t| t.mark()).cloned());
    fit(&Glyph::new(out), 0.12, 0.88)
}

const AFFIX_HOSTS: [(&str, &[&str]); 12] = [
    ("DIM", &["child", "small"]), ("ADJDIM", &["small", "child"]), ("AUG", &["big", "great"]), ("AGENT", &["person", "man (male)"]), ("PLACE", &["field", "house", "earth"]),
    ("INSTRUMENT", &["hand", "knife"]), ("ABSTRACT", &["heart"]), ("PRIV", &["not", "without", "no"]), ("COLL", &["all", "many"]), ("CAUS", &["hand", "make", "do"]),
    ("ADJZ", &["heart", "like"]), ("INTENS", &["very", "big", "much"]),
];

// ---------------------------------------------------------------------------------------------------------------
// The language a stage writes: what of its state the word-signs read
// ---------------------------------------------------------------------------------------------------------------

/// A phoneme as the scribe hears it: its IPA, and whether it is a vowel.
#[derive(Clone, Debug)]
pub struct LPh { pub ipa: String, pub vowel: bool }
#[derive(Clone, Debug)]
pub struct LEntry {
    pub id: String, pub gloss: String, pub ipa: String, pub form: Vec<LPh>, pub core: bool, pub rank: f64, pub domain: String, pub pos: String,
    pub retired: bool, pub paradigm: bool, pub same_word_as: bool, pub wider: bool, pub derived_from: Option<(String, String)>,
}
/// The part of a language state the word-signs read (`{langId, entries, inventory: {consonants}}`).
#[derive(Clone, Debug)]
pub struct LState { pub lang_id: String, pub entries: Vec<LEntry>, pub consonants: Vec<String>, core_of: HashMap<String, usize>, any_of: HashMap<String, usize> }

impl LState {
    pub fn new(lang_id: String, entries: Vec<LEntry>, consonants: Vec<String>) -> LState {
        let (mut core_of, mut any_of) = (HashMap::default(), HashMap::default());
        for (i, e) in entries.iter().enumerate() {
            if e.core && !e.retired && !e.paradigm && !e.same_word_as { core_of.entry(e.gloss.clone()).or_insert(i); }
            if !e.retired && !e.paradigm { any_of.entry(e.gloss.clone()).or_insert(i); }
        }
        LState { lang_id, entries, consonants, core_of, any_of }
    }
    pub fn from_state(s: &crate::types::LangState) -> LState {
        let entries = s.entries.iter().map(|e| LEntry {
            id: e.id.clone(), gloss: e.gloss.clone(), ipa: e.ipa.clone(), form: e.form.iter().map(|p| LPh { ipa: p.ipa.clone(), vowel: p.is_vowel() }).collect(),
            core: e.core, rank: e.rank, domain: e.domain.clone(), pos: e.pos.clone(), retired: e.retired(), paradigm: truthy(e.get("paradigm")),
            same_word_as: truthy(e.get("sameWordAs")), wider: truthy(e.get("wider")), derived_from: e.derived_from.as_ref().map(|d| (d.base.clone(), d.affix.clone())),
        }).collect();
        LState::new(s.lang_id.clone(), entries, s.inventory.consonants.iter().map(|c| c.ipa.clone()).collect())
    }
    /// The slim JSON the parity export writes.
    pub fn from_value(v: &Value) -> LState {
        let st = |x: &Value| x.as_str().unwrap_or("").to_string();
        let entries = v["entries"].as_array().unwrap().iter().map(|e| LEntry {
            id: st(&e["id"]), gloss: st(&e["gloss"]), ipa: st(&e["ipa"]),
            form: e["form"].as_array().map(|f| f.iter().map(|p| LPh { ipa: st(&p["ipa"]), vowel: p["type"] == "V" }).collect()).unwrap_or_default(),
            core: truthy(e.get("core")), rank: e.get("rank").and_then(|r| r.as_f64()).unwrap_or(9999.0), domain: st(&e["domain"]), pos: st(&e["pos"]),
            retired: truthy(e.get("retired")), paradigm: truthy(e.get("paradigm")), same_word_as: truthy(e.get("sameWordAs")), wider: truthy(e.get("wider")),
            derived_from: e.get("derivedFrom").filter(|d| d.is_object()).map(|d| (st(&d["base"]), st(&d["affix"]))),
        }).collect();
        LState::new(st(&v["langId"]), entries, v["consonants"].as_array().map(|c| c.iter().map(st).collect()).unwrap_or_default())
    }
    /// `wordOf`: the word a language has for a gloss, live and its own.
    pub fn word_of(&self, gloss: &str) -> Option<&LEntry> { self.core_of.get(gloss).or_else(|| self.any_of.get(gloss)).map(|&i| &self.entries[i]) }
}

/// How like each other two words sound, as a scribe hears it.
pub fn sound_like(a: Option<&[LPh]>, b: Option<&[LPh]>) -> f64 {
    let (Some(a), Some(b)) = (a, b) else { return 0.0 };
    let ca: Vec<String> = a.iter().filter(|p| !p.vowel).map(|p| base(&p.ipa)).collect();
    let cb: Vec<String> = b.iter().filter(|p| !p.vowel).map(|p| base(&p.ipa)).collect();
    let va: Vec<String> = a.iter().filter(|p| p.vowel).map(|p| base(&p.ipa)).collect();
    let vb: Vec<String> = b.iter().filter(|p| p.vowel).map(|p| base(&p.ipa)).collect();
    let first = |w: &[LPh], c: &[String]| -> Option<String> { if w.first().map_or(false, |p| p.vowel) { Some(String::new()) } else { c.first().cloned() } };
    let mut n = 0.0;
    if first(a, &ca) == first(b, &cb) { n += 2.0; }
    if va.first().map_or(false, |x| !x.is_empty()) && va.first() == vb.first() { n += 1.5; }
    if ca.get(1).map_or(false, |x| !x.is_empty()) && ca.get(1) == cb.get(1) { n += 1.0; }
    if (a.len() as f64 - b.len() as f64).abs() <= 1.0 { n += 0.5; }
    n
}

fn place(g: &Glyph, x0: f64, y0: f64, x1: f64, y1: f64) -> Glyph {
    let b = bbox(g);
    let (thin_x, thin_y) = (b.w < 0.08, b.h < 0.08);
    let kx = if thin_x { 1.0 } else { (x1 - x0) / b.w };
    let ky = if thin_y { 1.0 } else { (y1 - y0) / b.h };
    let ox = if thin_x { (x0 + x1) / 2.0 - (b.x0 + b.w / 2.0) } else { x0 - b.x0 * kx };
    let oy = if thin_y { (y0 + y1) / 2.0 - (b.y0 + b.h / 2.0) } else { y0 - b.y0 * ky };
    Glyph::new(g.strokes.iter().map(|s| s.with_pts(s.pts.iter().map(|&[x, y]| [x * kx + ox, y * ky + oy]).collect())).collect())
}

/// A compound put together from its parts' glyphs.
pub fn compose(radical: &Glyph, phonetic: &Glyph, layout: &str) -> Glyph {
    let (r, p) = match layout {
        "top" => (place(radical, 0.1, 0.07, 0.9, 0.33), place(phonetic, 0.08, 0.39, 0.92, 0.93)),
        "bottom" => (place(radical, 0.12, 0.66, 0.88, 0.93), place(phonetic, 0.08, 0.07, 0.92, 0.6)),
        "enclose" => (place(radical, 0.07, 0.07, 0.93, 0.93), place(phonetic, 0.3, 0.32, 0.72, 0.84)),
        _ => (place(radical, 0.07, 0.08, 0.33, 0.92), place(phonetic, 0.39, 0.07, 0.93, 0.93)),
    };
    let mut st = r.strokes;
    st.extend(p.strokes);
    glyph(&st)
}

// ---------------------------------------------------------------------------------------------------------------
// The step table (scripts/build-scripts.js STEP): a step by name, with its options
// ---------------------------------------------------------------------------------------------------------------

fn opt(o: &Value, k: &str, d: f64) -> f64 { match o.get(k) { None | Some(Value::Null) => d, Some(Value::Bool(b)) => if *b { 1.0 } else { 0.0 }, Some(v) => v.as_f64().unwrap_or(f64::NAN) } }
fn optn(o: &Value, d: f64) -> f64 { if o.is_null() { d } else { o.as_f64().unwrap_or(f64::NAN) } }

pub fn apply_step(name: &str, g: &Glyph, rng: &mut Rng, o: &Value) -> Result<Glyph, String> {
    Ok(match name {
        "refit" => fit(g, 0.12, 0.88),
        "straighten" => E::straighten(g, rng, opt(o, "snap", 45.0)),
        "simplify" => E::simplify(g, rng, opt(o, "maxStrokes", 4.0), opt(o, "tolerance", 0.06), opt(o, "keep", 0.5)),
        "cursivise" => E::cursivise(g, rng, opt(o, "slant", 0.1), opt(o, "join", 0.22)),
        "rotate" => E::rotate(g, optn(o, f64::NAN)),
        "mirror" => E::mirror(g),
        "drift" => E::drift(g, rng, optn(o, 0.025)),
        "standardise" => E::standardise(g),
        "typeset" => E::typeset(g, opt(o, "grid", 16.0), opt(o, "maxStrokes", 4.0), opt(o, "snapDeg", 10.0), truthy(o.get("square"))),
        "squareRings" => square_rings(g),
        "roundOut" => round_out(g),
        "sealify" => sealify(g),
        "libian" => libian(g, opt(o, "maxStrokes", 6.0), opt(o, "grid", 6.0), opt(o, "wide", 1.25)),
        "kaishu" => kaishu(g),
        "contract" => contract(g, opt(o, "maxStrokes", 3.0), opt(o, "reach", 0.3)),
        "regularise" => regularise(g),
        "lattice" => E::lattice(g, rng, opt(o, "maxStrokes", 4.0), opt(o, "rows", 3.0)),
        "tidy" => E::tidy(g),
        "headLoops" => E::head_loops(g, rng, opt(o, "share", 0.8), opt(o, "r", 0.07)),
        "roundHand" => E::round_hand(g, rng, opt(o, "bow", 0.08)),
        "circlise" => E::circlise(g, rng),
        "unframe" => E::unframe(g),
        "thaiBody" => E::thai_body(g, rng),
        "finish" => E::finish(g, opt(o, "snapDeg", 12.0), opt(o, "weld", 0.055), opt(o, "reach", 0.12), opt(o, "maxStrokes", 4.0)),
        _ => return Err(format!("STEP[k] is not a function ({})", name)),
    })
}

// ---------------------------------------------------------------------------------------------------------------
// A stage
// ---------------------------------------------------------------------------------------------------------------

/// A script stage: its keys in order, the signs typed at their `signs` slot.
#[derive(Clone, Debug)]
pub struct Stage { pub k: Keys, pub signs: Vec<Sign> }
impl Stage {
    pub fn from_value(v: &Value) -> Stage {
        let m = v.as_object().expect("a stage");
        let (k, typed) = Keys::from_map(m, &["signs"]);
        let signs = typed.first().map(|(_, s)| super::obj::signs_of(s)).unwrap_or_default();
        Stage { k, signs }
    }
    pub fn to_value(&self) -> Value { Value::Object(self.k.to_map(|_| Some(super::obj::signs_value(&self.signs)))) }
    pub fn id(&self) -> Option<&Value> { self.k.get("id") }
}

/// Where each step's rng comes from: the stage's one stream (`() => rng`, the default), or a fresh
/// `derive(...parts, key)` for every call (the build's `rngFor`).
#[derive(Clone, Debug)]
pub enum RngFor { Shared, Keyed(Vec<String>) }
fn rng_for<'a>(how: &RngFor, shared: &'a mut Rng, key: &str, slot: &'a mut Option<Rng>) -> &'a mut Rng {
    match how {
        RngFor::Shared => shared,
        RngFor::Keyed(parts) => { let mut p: Vec<&str> = parts.iter().map(|s| s.as_str()).collect(); p.push(key); *slot = Some(derive(&p)); slot.as_mut().unwrap() }
    }
}

/// logoStage's options (name, year, ductus, direction as given: None is undefined).
#[derive(Clone, Debug)]
pub struct LogoOpts {
    pub id: String, pub name: Option<Value>, pub year: Option<Value>, pub steps: Vec<(String, Value)>, pub grow: f64, pub pictures: f64,
    pub ductus: Option<Value>, pub direction: Option<Value>, pub kind: Value, pub radical_forms: bool, pub simplified: bool, pub pictures_only: bool, pub stand: bool, pub tell_apart: bool,
}
impl LogoOpts {
    pub fn from_value(v: &Value) -> LogoOpts {
        let o = |k: &str| v.get(k).cloned();
        LogoOpts {
            id: js_string(v.get("id")), name: o("name"), year: o("year"),
            steps: v.get("steps").and_then(|s| s.as_array()).map(|a| a.iter().map(|x| (x[0].as_str().unwrap().to_string(), x.get(1).cloned().unwrap_or(Value::Null))).collect()).unwrap_or_default(),
            grow: v.get("grow").and_then(|x| x.as_f64()).unwrap_or(0.0), pictures: v.get("pictures").and_then(|x| x.as_f64()).unwrap_or(drawable().len() as f64),
            ductus: o("ductus"), direction: o("direction"), kind: o("type").unwrap_or(json!("logographic")),
            radical_forms: truthy(v.get("radicalForms")), simplified: truthy(v.get("simplified")), pictures_only: truthy(v.get("picturesOnly")), stand: truthy(v.get("stand")), tell_apart: truthy(v.get("tellApart")),
        }
    }
}

fn strip(s: &str) -> String { s.chars().filter(|c| c.is_ascii_lowercase()).collect() }
fn sget<'a>(s: &'a Sign, k: &str) -> &'a str { s.str(k).unwrap_or("") }
fn strokes_of(s: &Sign) -> usize { s.strokes().len() }
fn put(k: &mut Keys, key: &str, v: Option<Value>) { match v { Some(v) => k.set(key, v), None => k.undef(key) } }

fn run_steps(steps: &[(String, Value)], start: Glyph, how: &RngFor, rng: &mut Rng, key: &str) -> Result<Glyph, String> {
    let mut g = start;
    for (name, o) in steps { let mut slot = None; let r = rng_for(how, rng, key, &mut slot); g = apply_step(name, &g, r, o)?; }
    Ok(g)
}

/// One stage of a word-sign script.
pub fn logo_stage(o: &LogoOpts, parent: Option<&Stage>, state: &LState, rng: &mut Rng, how: &RngFor) -> Result<Stage, String> {
    let id = &o.id;
    let mut signs: Vec<Sign> = vec![];
    let mut order: Vec<usize> = vec![];
    let mut by_gloss: HashMap<String, usize> = HashMap::default();
    let form_of = |s: &Sign| state.word_of(sget(s, "concept")).map(|w| w.form.as_slice());
    // 1. the signs carried over
    for s in parent.map_or(&[][..], |p| &p.signs[..]) {
        let concept = sget(s, "concept").to_string();
        let w = state.word_of(&concept);
        let mut next = s.clone();
        next.set("id", json!(format!("{}:{}", id, js_string(s.get("key")))));
        match s.get("id") { Some(x) => next.set("from", x.clone()), None => next.k.undef("from") }
        let mut v = Map::new();
        v.insert("word".into(), s.get("concept").cloned().unwrap_or(Value::Null));
        match w { Some(w) => { v.insert("reading".into(), json!(w.ipa)); } None => { if let Some(r) = s.value_of("reading") { v.insert("reading".into(), r.clone()); } } }
        if w.is_none() { v.insert("archaic".into(), json!(true)); }
        next.set("value", Value::Object(v));
        if sget(s, "kind") != "compound" {
            let g0 = s.glyph.clone().ok_or("Cannot read properties of undefined (reading 'strokes')")?;
            let start = if o.stand && STANDING.contains(&concept.as_str()) { stand_up(&g0) } else { g0 };
            next.set_glyph(run_steps(&o.steps, start, how, rng, &js_string(s.get("key")))?);
        }
        let loans = s.get("loans").and_then(|l| l.as_array()).cloned().unwrap_or_default();
        next.set("loans", Value::Array(loans));
        signs.push(next); order.push(signs.len() - 1); by_gloss.insert(concept, signs.len() - 1);
    }
    // 2. the pictures still to draw
    let mut drawn = 0.0;
    for concept in drawable() {
        let concept: &str = concept.as_ref();
        if drawn >= o.pictures { break; }
        if by_gloss.contains_key(concept) { continue; }
        let w = state.word_of(concept);
        let pic = pictogram(concept);
        let (Some(w), Some(pic)) = (w, pic) else { continue };
        let key = strip(concept);
        let start = if o.stand && STANDING.contains(&concept) { stand_up(&pic) } else { pic };
        let g = run_steps(&o.steps, start, how, rng, &key)?;
        let mut k = Keys::new();
        k.set("id", json!(format!("{}:{}", id, key)));
        k.set("key", json!(key));
        k.set("concept", json!(concept));
        k.set("kind", json!("picture"));
        k.set("value", json!({"word": concept, "reading": w.ipa}));
        k.here("glyph");
        k.set("from", Value::Null);
        k.set("loans", json!([]));
        k.set("origin", json!(format!("a picture of {}", concept)));
        signs.push(Sign { glyph: Some(g), k }); order.push(signs.len() - 1); by_gloss.insert(concept.to_string(), signs.len() - 1);
        drawn += 1.0;
    }
    // the simple signs that have fallen together tell themselves apart with a dot
    if o.tell_apart {
        let simple: Vec<usize> = order.iter().cloned().filter(|&i| sget(&signs[i], "kind") != "compound").collect();
        let spots: [[P; 2]; 3] = [[[0.74, 0.14], [0.82, 0.24]], [[0.5, 0.06], [0.56, 0.15]], [[0.62, 0.72], [0.7, 0.82]]];
        for i in 0..simple.len() {
            for j in 0..i {
                let (si, sj) = (simple[i], simple[j]);
                let (gi, gj) = (signs[si].glyph.clone().unwrap_or_default(), signs[sj].glyph.clone().unwrap_or_default());
                if similarity(&gi, &gj) < 0.93 { continue; }
                let has = gj.strokes.iter().filter(|t| t.mark()).count();
                let mut st = gi.strokes.clone();
                st.push(Stroke::lit(spots[has % 3].to_vec(), &[("curve", json!(false)), ("closed", json!(false)), ("mark", json!(true)), ("kind", json!("dian"))]));
                signs[si].set_glyph(Glyph::new(st));
                let m = signs[si].get("marked").filter(|v| truthy(Some(v))).and_then(|v| v.as_f64()).unwrap_or(0.0);
                signs[si].set("marked", num(m + 1.0));
                signs[si].set("dotted", json!(true));
                break;
            }
        }
    }
    // 3. the words the language uses most that have no sign yet: borrowed or compounded
    let mut loaned: HashSet<String> = HashSet::default();
    for &i in &order { for l in signs[i].get("loans").and_then(|l| l.as_array()).into_iter().flatten() { loaned.insert(js_string(Some(l))); } }
    let candidates: Vec<&LEntry> = if o.pictures_only { vec![] } else {
        let mut c: Vec<&LEntry> = state.entries.iter().filter(|e| !e.retired && !e.paradigm && !e.same_word_as && e.derived_from.is_none() && !e.form.is_empty() && !by_gloss.contains_key(&e.gloss) && !loaned.contains(&e.gloss)).collect();
        c.sort_by(|a, b| { let d = (a.wider as i32 - b.wider as i32) as f64; crate::js::ord(if d != 0.0 { d } else { a.rank - b.rank }) });
        let mut seen = HashSet::default();
        c.into_iter().filter(|e| seen.insert(e.gloss.clone())).collect()
    };
    let mut made = 0.0;
    let mut series: HashMap<String, f64> = HashMap::default();
    for &i in &order { let x = &signs[i]; if sget(x, "kind") == "compound" && !x.truthy("wider") { *series.entry(js_string(x.get("phonetic"))).or_insert(0.0) += 1.0; } }
    for e in candidates {
        if made >= o.grow { break; }
        let depth = |s: &Sign| s.get("depth").map(|d| { let v = d.as_f64().unwrap_or(f64::NAN); if v == 0.0 || v.is_nan() { 0.0 } else { v } }).unwrap_or(0.0);
        let hosts: Vec<usize> = order.iter().cloned().filter(|&i| (e.wider || !signs[i].truthy("wider")) && strokes_of(&signs[i]) <= 18 && depth(&signs[i]) < 3.0).collect();
        let family = |series: &HashMap<String, f64>, s: &Sign| series.get(sget(s, "concept")).cloned().unwrap_or(0.0);
        let mut scored: Vec<(f64, usize, f64)> = hosts.iter().map(|&i| {
            let s = &signs[i];
            let n = sound_like(Some(&e.form), form_of(s));
            let k = strokes_of(s);
            (n + jsmath::min(1.5, family(&series, s) * 0.5) + if k >= 6 { 0.6 } else if k >= 4 { 0.3 } else { 0.0 }, i, n)
        }).filter(|x| x.2 > 0.0).collect();
        scored.sort_by(|a, b| crate::js::ord(b.0 - a.0));
        let best = scored.first().cloned();
        let rad = radical(&e.domain);
        if LOANED.contains(&e.domain.as_str()) || LOANED_POS.contains(&e.pos.as_str()) || rad.is_none() {
            let Some(best) = best else { continue };
            if best.2 < 2.0 { continue; }
            if let Some(Value::Array(l)) = signs[best.1].k.get_mut("loans") { l.push(json!(e.gloss)); }
            loaned.insert(e.gloss.clone()); made += 1.0;
            continue;
        }
        let radical1 = rad.unwrap();
        let mut radical2 = radical1;
        if radical1 == "house" && by_gloss.contains_key("door") {
            let mut slot = None;
            if rng_for(how, rng, &format!("{}:door", e.gloss), &mut slot).float(0.0, 1.0) < 0.4 { radical2 = "door"; }
        }
        let Some(&rad_i) = by_gloss.get(radical2) else { continue };
        let Some(best) = best else { continue };
        let phon = scored.iter().find(|(n, s, _)| *n >= best.0 - 0.5 && sget(&signs[*s], "concept") != radical2 && signs[*s].str("radical") != Some(radical2)).map(|x| x.1).unwrap_or(best.1);
        let pc = sget(&signs[phon], "concept").to_string();
        let f = family(&series, &signs[phon]);
        series.insert(pc.clone(), f + 1.0);
        let st = strip(&e.gloss);
        let key = if signs.iter().any(|s| s.str("key") == Some(st.as_str())) { format!("{}-{}", st, crate::js::num_to_string(made)) } else { st };
        let layout = { let mut slot = None; layout_for(radical2, rng_for(how, rng, &format!("{}:layout", e.gloss), &mut slot)) };
        let mut k = Keys::new();
        k.set("id", json!(format!("{}:{}", id, key)));
        k.set("key", json!(key));
        k.set("concept", json!(e.gloss));
        k.set("kind", json!("compound"));
        k.set("radical", json!(radical2));
        k.set("phonetic", json!(pc));
        k.set("layout", json!(layout));
        k.set("depth", num(depth(&signs[phon]) + 1.0));
        k.set("value", json!({"word": e.gloss, "reading": e.ipa}));
        k.set("from", Value::Null);
        k.set("loans", json!([]));
        k.set("origin", json!(format!("{} for its meaning beside {} ({}) for its sound", radical2, pc, js_string(signs[phon].value_of("reading")))));
        if e.wider { k.set("wider", json!(true)); }
        let g = compose(signs[rad_i].glyph.as_ref().ok_or("Cannot read properties of undefined (reading 'strokes')")?, signs[phon].glyph.as_ref().ok_or("Cannot read properties of undefined (reading 'strokes')")?, layout);
        let mut s = Sign { glyph: None, k };
        s.set_glyph(g);
        signs.push(s); order.push(signs.len() - 1); by_gloss.insert(e.gloss.clone(), signs.len() - 1); made += 1.0;
    }
    // the older signs before the wider vocabulary's in every pass below
    { let (older, wider): (Vec<usize>, Vec<usize>) = order.iter().partition(|&&i| !signs[i].truthy("wider")); order = older; order.extend(wider); }
    // 4. the simplification
    if o.simplified {
        let mut used: HashMap<String, usize> = HashMap::default();
        for oi in 0..order.len() {
            let si = order[oi];
            if sget(&signs[si], "kind") == "compound" {
                let Some(&now) = signs[si].str("phonetic").and_then(|p| by_gloss.get(p)) else { continue };
                if strokes_of(&signs[now]) < 9 { continue; }
                let form = state.word_of(sget(&signs[si], "concept")).map(|w| w.form.as_slice());
                let was = sound_like(form, form_of(&signs[now]));
                let s = &signs[si];
                let mut simpler: Vec<usize> = order.iter().cloned().filter(|&x| {
                    let xs = &signs[x];
                    (s.truthy("wider") || !xs.truthy("wider")) && sget(xs, "kind") != "compound" && xs.get("concept") != s.get("radical") && xs.get("concept") != s.get("concept")
                        && used.get(sget(xs, "concept")).cloned().unwrap_or(0) < 3 && sound_like(form, form_of(xs)) >= was && strokes_of(xs) >= 3 && strokes_of(xs) as f64 <= strokes_of(&signs[now]) as f64 - 4.0
                }).collect();
                simpler.sort_by(|&a, &b| {
                    let d = sound_like(form, form_of(&signs[b])) - sound_like(form, form_of(&signs[a]));
                    crate::js::ord(if d != 0.0 && !d.is_nan() { d } else { strokes_of(&signs[b]) as f64 - strokes_of(&signs[a]) as f64 })
                });
                if let Some(&x) = simpler.first() {
                    let (xc, nc) = (signs[x].get("concept").cloned().unwrap_or(Value::Null), signs[now].get("concept").cloned().unwrap_or(Value::Null));
                    signs[si].set("phonetic", xc.clone());
                    signs[si].set("simplifiedFrom", nc);
                    *used.entry(js_string(Some(&xc))).or_insert(0) += 1;
                }
            } else if strokes_of(&signs[si]) > 6 {
                let g = contract(signs[si].glyph.as_ref().unwrap(), 5.0, 0.12);
                signs[si].set_glyph(g);
            }
        }
    }
    // 5. every compound put together from its parts of this stage
    struct Ctx<'a> { by_gloss: &'a HashMap<String, usize>, rad_form: HashMap<String, Glyph>, built: HashMap<String, Glyph>, simplified: bool, radical_forms: bool }
    fn radical_glyph(c: &mut Ctx, signs: &[Sign], rng: &mut Rng, concept: &str) -> Result<Glyph, String> {
        if let Some(g) = c.rad_form.get(concept) { return Ok(g.clone()); }
        let i = *c.by_gloss.get(concept).ok_or("Cannot read properties of undefined (reading 'glyph')")?;
        let g = signs[i].glyph.clone().ok_or("Cannot read properties of undefined (reading 'strokes')")?;
        let r = if c.simplified { contract(&g, 3.0, 0.12) } else if c.radical_forms { E::simplify(&g, rng, 4.0, 0.03, 1.0) } else { g };
        c.rad_form.insert(concept.to_string(), r.clone());
        Ok(r)
    }
    fn glyph_of(c: &mut Ctx, signs: &[Sign], rng: &mut Rng, i: usize, cols: f64) -> Result<Glyph, String> {
        let s = &signs[i];
        if sget(s, "kind") != "compound" { return s.glyph.clone().ok_or_else(|| "Cannot read properties of undefined (reading 'strokes')".to_string()); }
        let layout = if sget(s, "layout") == "left" && cols >= 3.0 { "top".to_string() } else { js_string(s.get("layout")) };
        let key = format!("{}|{}|{}", js_string(s.get("concept")), layout, crate::js::num_to_string(jsmath::min(cols, 3.0)));
        if let Some(g) = c.built.get(&key) { return Ok(g.clone()); }
        let ph = s.str("phonetic").and_then(|p| c.by_gloss.get(p)).cloned();
        let rg = radical_glyph(c, signs, rng, &js_string(s.get("radical")))?;
        let pg = match ph { None => glyph(&[Stroke::lit(vec![[0.3, 0.5], [0.7, 0.5]], &[])]), Some(p) => glyph_of(c, signs, rng, p, if layout == "left" { cols + 1.0 } else { cols })? };
        let g = compose(&rg, &pg, &layout);
        c.built.insert(key, g.clone());
        Ok(g)
    }
    {
        let mut c = Ctx { by_gloss: &by_gloss, rad_form: HashMap::default(), built: HashMap::default(), simplified: o.simplified, radical_forms: o.radical_forms };
        for oi in 0..order.len() {
            let i = order[oi];
            if sget(&signs[i], "kind") == "compound" { let g = glyph_of(&mut c, &signs, rng, i, 1.0)?; signs[i].set_glyph(g); }
        }
    }
    // the affixes
    let mut affixes = Map::new();
    for (affix, glosses) in AFFIX_HOSTS {
        let host = glosses.iter().map(|g| by_gloss.get(*g).cloned().or_else(|| order.iter().cloned().find(|&x| signs[x].get("loans").and_then(|l| l.as_array()).map_or(false, |l| l.iter().any(|y| y == g))))).find(|h| h.is_some()).flatten();
        if let Some(h) = host { affixes.insert(affix.into(), signs[h].get("concept").cloned().unwrap_or(Value::Null)); }
    }
    let mut by_id: HashMap<&str, usize> = HashMap::default();
    for (i, e) in state.entries.iter().enumerate() { by_id.insert(&e.id, i); }
    let mut derived: IndexMap<String, Value> = IndexMap::default();
    for e in &state.entries {
        if e.retired || e.paradigm || by_gloss.contains_key(&e.gloss) { continue; }
        let Some((b, a)) = &e.derived_from else { continue };
        let root = by_id.get(b.as_str()).map(|&i| &state.entries[i]);
        if let Some(root) = root { if by_gloss.contains_key(&root.gloss) { if let Some(x) = affixes.get(a) { derived.insert(e.gloss.clone(), json!([root.gloss, x])); } } }
    }
    let dotted = order.iter().filter(|&&i| signs[i].truthy("dotted")).count();
    let mut out_signs: Vec<Sign> = order.iter().map(|&i| signs[i].clone()).collect();
    for x in out_signs.iter_mut() { x.k.delete("dotted"); }
    let picture = out_signs.iter().filter(|s| sget(s, "kind") == "picture").count();
    let compound = out_signs.iter().filter(|s| sget(s, "kind") == "compound").count();
    let loans: usize = out_signs.iter().map(|s| s.get("loans").and_then(|l| l.as_array()).map_or(0, |l| l.len())).sum();
    let mut k = Keys::new();
    k.set("id", json!(id));
    put(&mut k, "name", o.name.clone());
    put(&mut k, "year", o.year.clone());
    k.set("language", json!(state.lang_id));
    k.set("type", o.kind.clone());
    put(&mut k, "direction", o.direction.clone());
    put(&mut k, "ductus", o.ductus.clone());
    k.here("signs");
    k.set("affixes", Value::Object(affixes));
    k.set("derived", Value::Object(derived.into_iter().collect()));
    k.set("parent", parent.and_then(|p| p.id().cloned()).unwrap_or(Value::Null));
    k.set("invented", json!(parent.is_none()));
    k.set("logographic", json!(true));
    k.set("counts", json!({"dotted": dotted, "picture": picture, "compound": compound, "loans": loans, "derived": 0}));
    let nd = k.get("derived").and_then(|d| d.as_object()).map_or(0, |d| d.len());
    if let Some(c) = k.get_mut("counts") { c["derived"] = json!(nd); }
    k.set("changes", json!([]));
    Ok(Stage { k, signs: out_signs })
}

/// Another people takes the word-signs up.
pub fn logo_adopt(id: &str, name: Option<Value>, year: Option<Value>, donor: &Stage, state: &LState, ductus: Option<Value>, direction: Option<Value>) -> Stage {
    let signs = donor.signs.iter().map(|s| {
        let w = state.word_of(sget(s, "concept"));
        let mut n = s.clone();
        n.set("id", json!(format!("{}:{}", id, js_string(s.get("key")))));
        n.set("from", s.get("id").cloned().unwrap_or(Value::Null));
        let mut v = Map::new();
        v.insert("word".into(), s.get("concept").cloned().unwrap_or(Value::Null));
        match w { Some(w) => { v.insert("reading".into(), json!(w.ipa)); } None => { if let Some(r) = s.value_of("reading") { v.insert("reading".into(), r.clone()); } } }
        if let Some(r) = s.value_of("reading") { v.insert("donorReading".into(), r.clone()); }
        if w.is_none() { v.insert("borrowedReading".into(), json!(true)); }
        n.set("value", Value::Object(v));
        let loans: Vec<Value> = s.get("loans").and_then(|l| l.as_array()).cloned().unwrap_or_default().into_iter().filter(|g| state.word_of(&js_string(Some(g))).is_some()).collect();
        n.set("loans", Value::Array(loans));
        n
    }).collect();
    let mut k = Keys::new();
    k.set("id", json!(id));
    put(&mut k, "name", name);
    put(&mut k, "year", year);
    k.set("language", json!(state.lang_id));
    k.set("type", json!("logographic"));
    put(&mut k, "direction", direction);
    put(&mut k, "ductus", ductus);
    k.here("signs");
    match donor.k.0.get("affixes") { Some(Slot::Val(v)) => k.set("affixes", v.clone()), _ => k.undef("affixes") }
    k.set("derived", json!({}));
    put(&mut k, "parent", donor.id().cloned());
    k.set("invented", json!(false));
    k.set("logographic", json!(true));
    k.set("changes", json!([]));
    Stage { k, signs }
}
