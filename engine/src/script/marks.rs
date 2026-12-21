//! js/engine/script/marks.js: an abugida's vowel marks, cut from its own vowel letters.
use super::obj::{js_string, Sign};
use super::strokes::{Glyph, Stroke, P};
use crate::jsmath;
use crate::fx::IndexMap;
use serde_json::{json, Map, Value};

const FRONT: &[char] = &['i', 'e', 'ɛ', 'æ', 'y', 'ø', 'œ', 'ɪ'];
const BACK: &[char] = &['u', 'o', 'ɔ', 'ʊ', 'ɒ', 'ɯ', 'ɤ'];
const STRIP: &[char] = &['ʲ', 'ʷ', 'ʰ', 'ʼ', '\u{303}', 'ː', 'ˑ', '˥', '˦', '˧', '˨', '˩'];
fn base(v: &str) -> String { v.chars().filter(|c| !STRIP.contains(c)).collect() }

/// Where a vowel's mark sits: "above", "below" or "after".
pub fn mark_place(v: &str) -> &'static str {
    let b = base(v);
    if b.chars().any(|c| FRONT.contains(&c)) { "above" } else if b.chars().any(|c| BACK.contains(&c)) { "below" } else { "after" }
}

fn into(strokes: &[Stroke], z: [f64; 4]) -> Vec<Stroke> {
    let [x0, y0, x1, y1] = z;
    let pts: Vec<P> = strokes.iter().flat_map(|t| t.pts.iter().cloned()).collect();
    let xs: Vec<f64> = pts.iter().map(|p| p[0]).collect();
    let ys: Vec<f64> = pts.iter().map(|p| p[1]).collect();
    let (ax, bx, ay, by) = (jsmath::min_of(&xs), jsmath::max_of(&xs), jsmath::min_of(&ys), jsmath::max_of(&ys));
    let k = jsmath::min((x1 - x0) / jsmath::max(0.05, bx - ax), (y1 - y0) / jsmath::max(0.05, by - ay));
    let (cx, cy, mx, my) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0, (ax + bx) / 2.0, (ay + by) / 2.0);
    strokes.iter().map(|t| t.with_pts(t.pts.iter().map(|&[x, y]| [cx + (x - mx) * k, cy + (y - my) * k]).collect())).collect()
}
fn zone(at: &str) -> [f64; 4] { match at { "above" => [0.3, 0.0, 0.7, 0.1], "below" => [0.32, 0.88, 0.68, 0.99], _ => [0.9, 0.3, 1.06, 0.72] } }

/// One vowel's mark: `{at, from, glyph}`.
#[derive(Clone, Debug)]
pub struct Mark { pub at: &'static str, pub from: Option<Value>, pub glyph: Glyph }
impl Mark {
    pub fn to_value(&self) -> Value {
        let mut m = Map::new();
        m.insert("at".into(), json!(self.at));
        if let Some(f) = &self.from { m.insert("from".into(), f.clone()); }
        m.insert("glyph".into(), self.glyph.to_value());
        Value::Object(m)
    }
}

/// `JSON.stringify` of the strokes' points at a 1/50 grain: what makes two marks the same mark.
fn key(st: &[Stroke]) -> String {
    let n = |x: f64| { let r = jsmath::round(x * 50.0); if r.is_finite() { crate::js::num_to_string(r) } else { "null".into() } };
    format!("[{}]", st.iter().map(|t| format!("[{}]", t.pts.iter().map(|&[x, y]| format!("[{},{}]", n(x), n(y))).collect::<Vec<_>>().join(","))).collect::<Vec<_>>().join(","))
}

/// The marks for every vowel the language has, keyed by its sound; None where the stage has no vowel letters.
/// `inherent`, `headline`: the stage's inherent vowel and `style.headline`.
pub fn vowel_marks(signs: &[Sign], inherent: Option<&str>, headline: bool, vowels: &[String]) -> Option<IndexMap<String, Mark>> {
    let letters: Vec<&Sign> = signs.iter().filter(|s| s.value_of("kind").and_then(|k| k.as_str()) == Some("V") && !s.strokes().is_empty()).collect();
    if letters.is_empty() { return None; }
    let sound = |s: &Sign| js_string(s.value_of("sound"));
    let mut marks: IndexMap<String, Mark> = IndexMap::default();
    for v in vowels {
        if base(v) == base(inherent.filter(|s| !s.is_empty()).unwrap_or("a")) { continue; }
        let own = letters.iter().find(|s| base(&sound(s)) == base(v)).copied();
        let near = own.or_else(|| letters.iter().find(|s| mark_place(&sound(s)) == mark_place(v)).copied()).unwrap_or(letters[0]);
        let mut cands: Vec<(&Stroke, f64)> = near.strokes().iter().filter(|t| !t.mark() && !t.headline() && !(t.pts.len() == 2 && jsmath::abs(t.pts[0][1] - t.pts[1][1]) < 0.02 && jsmath::abs(t.pts[0][1] - 0.12) < 0.06))
            .map(|t| { let mut n = 0.0; for i in 0..t.pts.len().saturating_sub(1) { let p = t.pts[i + 1]; n += jsmath::hypot2(p[0] - t.pts[i][0], p[1] - t.pts[i][1]); } (t, n) }).collect();
        cands.sort_by(|x, y| crate::js::ord(y.1 - x.1));
        let Some(main) = cands.first().map(|c| c.0) else { continue };
        let pts: Vec<P> = if main.pts.len() >= 3 { vec![main.pts[0], main.pts[main.pts.len() / 2], main.pts[main.pts.len() - 1]] } else { main.pts.clone() };
        let at = mark_place(v);
        let z = if at == "above" && headline { [0.36, 0.0, 0.64, 0.06] } else { zone(at) };
        let curve = pts.len() >= 3;
        let mut strokes = into(&[Stroke::pcc(pts, curve, false)], z);
        if own.is_none() { strokes = strokes.iter().map(|t| t.with_pts(t.pts.iter().map(|&[x, y]| [z[0] + z[2] - x, y]).collect())).collect(); }
        let taken: Vec<String> = marks.values().filter(|m| m.at == at).map(|m| key(&m.glyph.strokes)).collect();
        if taken.contains(&key(&strokes)) { strokes = strokes.iter().map(|t| t.with_pts(t.pts.iter().map(|&[x, y]| [x, z[1] + z[3] - y]).collect())).collect(); }
        if taken.contains(&key(&strokes)) { strokes.push(Stroke::pcc(vec![[z[2] + 0.02, z[1]], [z[2] + 0.05, z[3]]], false, false)); }
        let from = near.get("id").cloned();
        marks.insert(v.clone(), Mark { at, from, glyph: Glyph::new(strokes.iter().map(|t| t.with("vowelMark", Value::Bool(true))).collect()) });
    }
    Some(marks)
}
pub fn marks_value(m: &Option<IndexMap<String, Mark>>) -> Value {
    match m { None => Value::Null, Some(m) => Value::Object(m.iter().map(|(k, v)| (k.clone(), v.to_value())).collect()) }
}
