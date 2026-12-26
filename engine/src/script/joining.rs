//! js/engine/script/joining.js: joined letter forms (initial, medial, final, isolated).
use super::obj::Sign;
use super::strokes::{Stroke, P};
use crate::jsmath;
use serde_json::Value;

const BASE: f64 = 0.68;
const NON_JOINING: [&str; 4] = ["alif", "dal", "ra", "waw"];

/// How a letter joins: "dual" to both sides, or "right" to the letter before it only.
pub fn join_class(sign: &Sign) -> &'static str { if sign.str("rasm").map_or(false, |r| NON_JOINING.contains(&r)) { "right" } else { "dual" } }

fn copy(strokes: &[Stroke]) -> Vec<Stroke> { strokes.to_vec() }
fn l(pts: &[P]) -> Stroke { Stroke::pcc(pts.to_vec(), false, false) }
fn c(pts: &[P]) -> Stroke { Stroke::pcc(pts.to_vec(), true, false) }
fn ink(strokes: &[Stroke]) -> Vec<P> { strokes.iter().filter(|t| !t.mark()).flat_map(|t| t.pts.iter().cloned()).collect() }

fn tuck(strokes: &[Stroke]) -> Vec<Stroke> {
    strokes.iter().map(|t| if t.mark() { t.clone() } else { t.with_pts(t.pts.iter().map(|&[x, y]| [x, if y > BASE + 0.02 { BASE + 0.02 + (y - BASE - 0.02) * 0.25 } else { y }]).collect()) }).collect()
}
fn narrow(strokes: &[Stroke], k: f64) -> Vec<Stroke> {
    let xs: Vec<f64> = ink(strokes).iter().map(|p| p[0]).collect();
    let mid = (jsmath::min_of(&xs) + jsmath::max_of(&xs)) / 2.0;
    strokes.iter().map(|t| t.with_pts(t.pts.iter().map(|&[x, y]| [mid + (x - mid) * k, y]).collect())).collect()
}
fn edge_at(strokes: &[Stroke], left: bool) -> f64 {
    let all = ink(strokes);
    let near: Vec<P> = all.iter().filter(|p| jsmath::abs(p[1] - BASE) < 0.08).cloned().collect();
    let pts = if !near.is_empty() { near } else { all };
    let xs: Vec<f64> = pts.iter().map(|p| p[0]).collect();
    if left { jsmath::min_of(&xs) } else { jsmath::max_of(&xs) }
}

/// `{isol, init, medi, fina}`
#[derive(Clone, Debug)]
pub struct Forms { pub isol: Vec<Stroke>, pub init: Vec<Stroke>, pub medi: Vec<Stroke>, pub fina: Vec<Stroke> }

fn horizontal_forms(strokes: &[Stroke]) -> Forms {
    let to_next = |s: Vec<Stroke>| { let e = edge_at(&s, true); let mut s = s; s.push(l(&[[e, BASE], [0.0, BASE]])); s };
    let from_prev = |s: Vec<Stroke>| { let e = edge_at(&s, false); let mut s = s; s.push(l(&[[1.0, BASE], [e, BASE]])); s };
    let inner = tuck(strokes);
    Forms {
        isol: copy(strokes),
        init: to_next(copy(&inner)),
        medi: from_prev(to_next(narrow(&copy(&inner), 0.78))),
        fina: from_prev(copy(strokes)),
    }
}
fn vertical_forms(strokes: &[Stroke]) -> Forms {
    let ys: Vec<f64> = ink(strokes).iter().map(|p| p[1]).collect();
    let (top, bottom) = (jsmath::min_of(&ys), jsmath::max_of(&ys));
    let crown = l(&[[0.34, jsmath::max(0.02, top - 0.06)], [0.5, top]]);
    let tail = c(&[[0.5, bottom], [0.56, jsmath::min(0.98, bottom + 0.08)], [0.72, jsmath::min(0.98, bottom + 0.05)]]);
    let with = |extra: &[&Stroke]| { let mut v = copy(strokes); v.extend(extra.iter().map(|s| (*s).clone())); v };
    Forms { isol: with(&[&crown, &tail]), init: with(&[&crown]), medi: copy(strokes), fina: with(&[&tail]) }
}

/// A sign's joined forms, or None where its script does not join. `joining`, `direction`: the stage's.
pub fn join_forms(sign: &Sign, joining: bool, direction: Option<&str>) -> Option<(&'static str, Forms)> {
    if !joining || sign.strokes().is_empty() { return None; }
    let ttb = direction == Some("ttb");
    let mut forms = if ttb { vertical_forms(sign.strokes()) } else { horizontal_forms(sign.strokes()) };
    let joins = if ttb { "dual" } else { join_class(sign) };
    if joins == "right" { forms.init = forms.isol.clone(); forms.medi = forms.fina.clone(); }
    Some((joins, forms))
}

/// Which form each letter of a word takes. `joins`: each sign's `joins` (None where it has none).
pub fn forms_of_word(joins: &[Option<&Value>]) -> Vec<&'static str> {
    let dual = |j: Option<&Value>| match j { None | Some(Value::Null) => true, Some(v) => v.as_str() == Some("dual") };
    (0..joins.len()).map(|i| {
        let from_prev = i > 0 && dual(joins[i - 1]);
        let to_next = i + 1 < joins.len() && dual(joins[i]);
        if from_prev && to_next { "medi" } else if from_prev { "fina" } else if to_next { "init" } else { "isol" }
    }).collect()
}
