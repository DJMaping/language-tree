//! js/engine/script/own.js: DJ's own hand in the scripts (the lock keys, the descent of a sign, a glyph moved
//! from one hand to another, the hand's words, two-place strokes).
use super::evolve::{apply_style, finish, Style};
use super::obj::js_string;
use super::strokes::{bbox_of, Glyph, Stroke};
use crate::jsmath;
use serde_json::{json, Map, Value};

/// What a sign writes, as its key in the lock and in DJ's own file.
pub fn lock_key(sign: &Value) -> String {
    let v = sign.get("value").filter(|v| crate::types::truthy(Some(v)));
    let get = |k: &str| v.and_then(|v| v.get(k)).filter(|x| !x.is_null());
    if let Some(x) = get("sound") { format!("s:{}", js_string(Some(x))) }
    else if let Some(x) = get("syllable") { format!("y:{}", js_string(Some(x))) }
    else if let Some(x) = get("word") { format!("w:{}", js_string(Some(x))) }
    else if let Some(x) = get("mark") { format!("m:{}", js_string(Some(x))) }
    else { format!("i:{}", js_string(sign.get("id"))) }
}

/// Every sign of a stage with its key (a JS Map from the sign's id, in order; a repeated id keeps its first place).
pub fn stage_keys(signs: &[Value]) -> Vec<(Value, String)> {
    let mut seen: Vec<String> = vec![];
    let mut out: Vec<(Value, String)> = vec![];
    for x in signs {
        let mut k = lock_key(x);
        if seen.contains(&k) { k = format!("{}#{}", k, js_string(x.get("id"))); }
        seen.push(k.clone());
        let id = x.get("id").cloned().unwrap_or(Value::Null);
        if let Some(e) = out.iter_mut().find(|(i, _)| *i == id) { e.1 = k; } else { out.push((id, k)); }
    }
    out
}

/// The signs that came down from one sign: `{stage, sign, key}` for every later stage's sign whose line of descent
/// reaches it.
pub fn descendants_of(stages: &[Value], stage_id: &Value, sign_id: &Value) -> Vec<Value> {
    fn walk(stages: &[Value], parent_id: &Value, from_ids: &[Value], out: &mut Vec<Value>) {
        for st in stages {
            if st.get("parent") != Some(parent_id) { continue; }
            let signs: Vec<Value> = st.get("signs").and_then(|s| s.as_array()).cloned().unwrap_or_default();
            let keys = stage_keys(&signs);
            let mut mine: Vec<&Value> = signs.iter().filter(|x| from_ids.contains(x.get("from").unwrap_or(&Value::Null)) && x.get("from").is_some()).collect();
            let split: Vec<Value> = mine.iter().map(|x| x.get("id").cloned().unwrap_or(Value::Null)).collect();
            let extra: Vec<&Value> = signs.iter().filter(|x| crate::types::truthy(x.get("splitFrom")) && split.contains(&x["splitFrom"]) && !split.contains(x.get("id").unwrap_or(&Value::Null))).collect();
            mine.extend(extra);
            for x in &mine {
                let id = x.get("id").cloned().unwrap_or(Value::Null);
                let key = keys.iter().find(|(i, _)| *i == id).map(|(_, k)| json!(k));
                let mut m = Map::new();
                if let Some(s) = st.get("id") { m.insert("stage".into(), s.clone()); }
                if let Some(s) = x.get("id") { m.insert("sign".into(), s.clone()); }
                if let Some(k) = key { m.insert("key".into(), k); }
                out.push(Value::Object(m));
            }
            if !mine.is_empty() {
                let ids: Vec<Value> = mine.iter().map(|x| x.get("id").cloned().unwrap_or(Value::Null)).collect();
                walk(stages, st.get("id").unwrap_or(&Value::Null), &ids, out);
            }
        }
    }
    let mut out = vec![];
    if stages.iter().any(|s| s.get("id") == Some(stage_id)) { walk(stages, stage_id, &[sign_id.clone()], &mut out); }
    out
}

/// Every stage below one, nearest first.
pub fn stages_below(stages: &[Value], stage_id: &Value) -> Vec<Value> {
    fn walk(stages: &[Value], id: &Value, out: &mut Vec<Value>) {
        for st in stages { if st.get("parent") == Some(id) { out.push(st.clone()); walk(stages, st.get("id").unwrap_or(&Value::Null), out); } }
    }
    let mut out = vec![];
    walk(stages, stage_id, &mut out);
    out
}

fn body_box(g: &Glyph) -> super::strokes::BBox { bbox_of(g.strokes.iter().filter(|t| !t.mark() && !t.headline())) }

/// A glyph moved from one hand (`from`) to another (`to`), kept in its place on the line; `typed` stands it
/// upright and gives it the type designer's pass. A glyph with no strokes comes back as it was.
pub fn restyle(g: &Glyph, from: Option<&Style>, to: Option<&Style>, typed: bool) -> Glyph {
    if g.strokes.is_empty() { return g.clone(); }
    let target = if typed { let mut t = to.copied().unwrap_or(Style { aspect: f64::NAN, slant: 0.0, round: f64::NAN, headline: None, tall: f64::NAN }); t.slant = 0.0; Some(t) } else { to.copied() };
    let before = body_box(g);
    let mut out = apply_style(g, target.as_ref(), from);
    let after = body_box(&out);
    if after.h > 0.02 && before.h > 0.02 {
        let k = before.h / after.h;
        let (cx0, cx1) = ((after.x0 + after.x1) / 2.0, (before.x0 + before.x1) / 2.0);
        out = Glyph::new(out.strokes.iter().map(|t| if t.headline() { t.clone() } else { t.with_pts(t.pts.iter().map(|&[x, y]| [cx1 + (x - cx0) * k, before.y0 + (y - after.y0) * k]).collect()) }).collect());
    }
    if typed { out = finish(&out, 12.0, 0.055, 0.12, 4.0); }
    out
}

/// How one hand differs from another, in words (`ps` NEUTRAL by default).
pub fn hand_words(st: &Style, ps: Option<&Style>) -> Vec<&'static str> {
    let ps = ps.copied().unwrap_or(Style { aspect: 1.0, slant: 0.0, round: 0.0, headline: Some(false), tall: f64::NAN });
    let (sh, ph) = (st.headline.unwrap_or(false), ps.headline.unwrap_or(false));
    [if st.aspect > ps.aspect + 0.08 { Some("wider") } else if st.aspect < ps.aspect - 0.08 { Some("narrower") } else { None },
     if st.slant > ps.slant + 0.03 { Some("leaning more") } else if st.slant < ps.slant - 0.03 { Some("more upright") } else { None },
     if st.round > ps.round + 0.25 { Some("rounder") } else if st.round < ps.round - 0.25 { Some("more angular") } else { None },
     if sh && !ph { Some("hung from a line") } else if !sh && ph { Some("cut loose from the line") } else { None }].into_iter().flatten().collect()
}

/// The change a stage records when DJ picked its hand.
pub fn own_change(year: &Value) -> Value {
    json!({"year": year, "kind": "own hand", "note": "the hand DJ picked from the pick-one sheet", "analogue": "a type designer or a scribal school choosing a house style"})
}

/// Strokes to two places, as data/scripts.json keeps them.
pub fn round2(strokes: &[Stroke]) -> Vec<Stroke> {
    strokes.iter().map(|t| t.with_pts(t.pts.iter().map(|&[x, y]| [jsmath::round(x * 100.0) / 100.0, jsmath::round(y * 100.0) / 100.0]).collect())).collect()
}
