//! js/engine/script/adapt.js: a script taken up by another language bent to that language's sounds (new letters
//! by a diacritic or a changed shape, digraphs, letters given new sounds; letters it has no sound for dropped or
//! kept for loanwords).
//!
//! `adapt_stage` returns None where the JS returns the stage itself (unchanged).
use super::adopt::{at, feature_dist, mark_apply, mark_index, obj, SState};
use super::obj::js_string;
use super::strokes::{ink_box_value, similarity, to_path, Glyph, Stroke};
use crate::features::parse_word;
use crate::jsmath;
use crate::js::cmp16;
use crate::rng::derive;
use crate::types::{truthy, Features, Phoneme};
use serde_json::{json, Map, Value};
use std::cell::RefCell;
use crate::fx::{HashMap, HashSet};

pub const ADAPT_SEED: &str = "script-adapt/0001";

/// A dot, bar or ring is a diacritic; the rest change the letter's shape (indices into adopt's MARKS).
const DIACRITIC: [&str; 5] = ["a dot above", "a dot below", "a bar above", "a bar below", "a ring above"];
fn kinds(road: &str) -> Vec<usize> {
    let all = super::adopt::MARKS;
    (0..all.len()).filter(|&i| DIACRITIC.contains(&all[i]) == (road == "diacritic")).collect()
}

/// `/[˥-˩ːʰʲʷʼ̞̃]/gu` removed.
pub fn plain_of(ipa: &str) -> String {
    ipa.chars().filter(|&c| !(('\u{2E5}'..='\u{2E9}').contains(&c) || matches!(c, 'ː' | 'ʰ' | 'ʲ' | 'ʷ' | 'ʼ' | '\u{31E}' | '\u{303}'))).collect()
}
fn plain_v(v: Option<&Value>) -> String { match v { Some(Value::String(s)) => plain_of(s), Some(x) if truthy(Some(x)) => plain_of(&js_string(Some(x))), _ => String::new() } }
const VOWELS: &str = "aeiouəɛɔɪʊɨʉɯyøœæɑɒʌɤɐ";
fn kind_of(s: &Value) -> String {
    let v = s.get("value");
    match at(v, "kind").filter(|k| !k.is_null()) {
        Some(k) => js_string(Some(k)),
        None => { let snd = at(v, "sound").filter(|x| truthy(Some(x))).map(|x| js_string(Some(x))).unwrap_or_default(); if snd.chars().any(|c| VOWELS.contains(c)) { "V".into() } else { "C".into() } }
    }
}
fn sound_of(s: &Value) -> Option<&Value> { at(s.get("value"), "sound").filter(|x| truthy(Some(x))) }

/// (diacritic, shape, digraph, repurpose)
fn weights(t: &str) -> [f64; 4] {
    match t { "alphabet" => [0.35, 0.15, 0.25, 0.25], "abjad" => [0.8, 0.15, 0.0, 0.05], _ => [0.3, 0.5, 0.0, 0.2] }
}
const DROP: f64 = 0.6;

thread_local! { static SEG: RefCell<HashMap<String, Option<Phoneme>>> = RefCell::new(HashMap::default()); }
fn seg_of(s: &str) -> Option<Phoneme> {
    SEG.with(|c| {
        if let Some(v) = c.borrow().get(s) { return v.clone(); }
        let p = parse_word(s).ok().and_then(|p| p.into_iter().next());
        c.borrow_mut().insert(s.to_string(), p.clone());
        p
    })
}
fn dist(a: &str, b: &str) -> f64 { match (seg_of(a), seg_of(b)) { (Some(x), Some(y)) => feature_dist(&x, &y), _ => 50.0 } }

fn uniq_push(v: &mut Vec<String>, x: String) { if !x.is_empty() && !v.contains(&x) { v.push(x); } }
/// What a language needs of a script: its sounds (plain), by kind.
fn sounds_of(stage: &Value, state: &SState) -> (Vec<String>, Vec<String>) {
    let mut cons = vec![];
    for c in &state.consonants { uniq_push(&mut cons, plain_of(&c.ipa)); }
    let mut vows = vec![];
    if stage.get("type").and_then(|t| t.as_str()) != Some("abjad") { for v in &state.vowels { uniq_push(&mut vows, plain_of(&v.ipa)); } }
    (cons, vows)
}
fn is_letters(t: Option<&str>) -> bool { matches!(t, Some("alphabet" | "abjad" | "abugida")) }
fn signs_of(stage: &Value) -> &[Value] { stage.get("signs").and_then(|s| s.as_array()).map(|a| a.as_slice()).unwrap_or(&[]) }

/// The sounds a stage leaves a language without a letter for (with their kind), and the letters (indices) it has
/// no sound for.
pub fn gaps(stage: &Value, state: &SState) -> (Vec<(String, &'static str)>, Vec<usize>) {
    let t = stage.get("type").and_then(|t| t.as_str());
    if !is_letters(t) || !state.has_inventory { return (vec![], vec![]); }
    let (cons, vows) = sounds_of(stage, state);
    let signs = signs_of(stage);
    let have: HashSet<String> = signs.iter().filter_map(sound_of).map(|x| plain_v(Some(x))).collect();
    let covered = |v: &str| have.contains(v) || (t == Some("abugida") && (truthy(stage.get("marks").and_then(|m| m.get(v))) || stage.get("inherent").and_then(|i| i.as_str()) == Some(v)))
        || truthy(stage.get("digraphs").and_then(|d| d.get(v)));
    let mut missing: Vec<(String, &'static str)> = cons.iter().filter(|c| !covered(c)).map(|c| (c.clone(), "C")).collect();
    missing.extend(vows.iter().filter(|v| !covered(v)).map(|v| (v.clone(), "V")));
    let mine: HashSet<&String> = cons.iter().chain(vows.iter()).collect();
    let unused = (0..signs.len()).filter(|&i| { let s = &signs[i]; sound_of(s).is_some() && !mine.contains(&plain_v(sound_of(s))) && !(t == Some("abjad") && kind_of(s) == "V") }).collect();
    (missing, unused)
}

/// The sounds the language has in a row inside its words, to keep a digraph from reading as two sounds.
fn sequences(state: &SState) -> HashSet<String> {
    let mut seen = HashSet::default();
    for e in &state.entries {
        if !e.core || e.retired || e.paradigm || e.form.is_empty() { continue; }
        for i in 1..e.form.len() { seen.insert(format!("{}|{}", plain_of(&e.form[i - 1].ipa), plain_of(&e.form[i].ipa))); }
    }
    seen
}

fn round2(strokes: &[Stroke]) -> Vec<Stroke> {
    strokes.iter().map(|t| t.with_pts(t.pts.iter().map(|&[x, y]| [jsmath::round(x * 100.0) / 100.0, jsmath::round(y * 100.0) / 100.0]).collect())).collect()
}
fn strokes_value(st: &[Stroke]) -> Value { super::strokes::strokes_value(st) }
fn glyph_of(strokes: Option<&Value>) -> Result<Glyph, String> {
    let st = strokes.filter(|s| s.is_array()).ok_or_else(|| "Cannot read properties of undefined (reading 'map')".to_string())?;
    Ok(Glyph::new(super::strokes::strokes_of(st)))
}

/// The stage as `state`'s language writes it (None: the stage itself).
pub fn adapt_stage(stage: &Value, state: &SState, seed: &str) -> Result<Option<Value>, String> { adapt_stage_turned(stage, state, seed, None) }

/// `adaptStage(stage, state, seed, {turn})`: a people that took the script up may write it turned round first
/// (direction.js). None: the stage itself.
pub fn adapt_stage_turned(stage: &Value, state: &SState, seed: &str, turn: Option<&Value>) -> Result<Option<Value>, String> {
    if !stage.is_object() || !state.has_inventory || truthy(stage.get("logographic")) || !is_letters(stage.get("type").and_then(|t| t.as_str())) { return Ok(None); }
    if stage.get("language").and_then(|l| l.as_str()) == Some(state.lang_id.as_str()) || truthy(stage.get("adaptedFor")) || truthy(stage.get("turnedFor")) { return Ok(None); }
    let turned = match turn.filter(|t| truthy(Some(t))) { Some(t) => super::direction::turn_stage(stage, Some(t), &state.lang_id), None => None };
    match build(turned.as_ref().unwrap_or(stage), state, seed)? { Some(v) => Ok(Some(v)), None => Ok(turned) }
}

fn build(stage: &Value, state: &SState, seed: &str) -> Result<Option<Value>, String> {
    let lang = state.lang_id.as_str();
    let t = stage.get("type").and_then(|t| t.as_str()).unwrap();
    let [wd, ws, wg, wr] = weights(t);
    let (missing, unused) = gaps(stage, state);
    if missing.is_empty() && unused.is_empty() { return Ok(None); }
    let (cons, vows) = sounds_of(stage, state);
    let mine: HashSet<String> = cons.iter().chain(vows.iter()).cloned().collect();
    let mut signs: Vec<Value> = signs_of(stage).to_vec();
    let id_of = |s: &Value| js_string(s.get("id"));
    let mut spare: Vec<String> = vec![];          // a Set's order: first insertion
    for &i in &unused { let id = id_of(&signs[i]); if !spare.contains(&id) { spare.push(id); } }
    let seqs = sequences(state);
    let (mut made_l, mut repurposed_l, mut digraphs_l, mut dropped_l, mut loan_l): (Vec<String>, Vec<String>, Vec<String>, Vec<Value>, Vec<Value>) = Default::default();
    let mut digraphs: Map<String, Value> = stage.get("digraphs").and_then(|d| d.as_object()).cloned().unwrap_or_default();
    let mut marks: Option<Map<String, Value>> = if truthy(stage.get("marks")) { Some(stage["marks"].as_object().cloned().unwrap_or_default()) } else { None };
    let mut taken: HashSet<String> = HashSet::default();
    let stage_id = js_string(stage.get("id"));
    let ductus = js_string(stage.get("ductus"));

    // the nearest sounds are settled first
    struct O { snd: String, kind: &'static str, near: Option<(String, f64)> }
    let mut order: Vec<O> = missing.iter().map(|(snd, kind)| {
        let mut near: Vec<(String, f64)> = signs.iter().filter(|s| sound_of(s).is_some() && kind_of(s) == *kind && !spare.contains(&id_of(s)))
            .map(|s| (id_of(s), dist(snd, &plain_v(sound_of(s))))).collect();
        near.sort_by(|a, b| crate::js::ord(crate::js::or_cmp(a.1 - b.1, || if cmp16(&a.0, &b.0) == std::cmp::Ordering::Less { -1.0 } else { 1.0 })));
        O { snd: snd.clone(), kind, near: near.into_iter().next() }
    }).collect();
    order.sort_by(|a, b| crate::js::ord(crate::js::or_cmp(a.near.as_ref().map_or(99.0, |n| n.1) - b.near.as_ref().map_or(99.0, |n| n.1), || if cmp16(&a.snd, &b.snd) == std::cmp::Ordering::Less { -1.0 } else { 1.0 })));

    let find = |signs: &Vec<Value>, id: &str| signs.iter().position(|s| js_string(s.get("id")) == id);
    for O { snd, kind, near } in &order {
        let mut rng = derive(&[seed, &stage_id, lang, "sound", snd]);
        let Some((near_id, _)) = near else { continue };
        let bi = find(&signs, near_id).unwrap();
        let base = signs[bi].clone();
        let base_snd = plain_v(sound_of(&base));
        let mut opts: Vec<(&str, f64)> = vec![];
        let rep: Vec<usize> = spare.iter().filter_map(|id| find(&signs, id)).filter(|&i| {
            let s = &signs[i];
            let k = kind_of(s);
            (*kind == "V" || k == "C") && (if k == *kind { dist(snd, &plain_v(at(s.get("value"), "sound"))) <= 4.0 } else { *kind == "V" })
        }).collect();
        if wr != 0.0 && !rep.is_empty() { opts.push(("repurpose", wr)); }
        if wd != 0.0 { opts.push(("diacritic", wd)); }
        if ws != 0.0 { opts.push(("shape", ws)); }
        let mut pair: Option<(String, String)> = None;
        if wg != 0.0 && *kind == "C" {
            let f = seg_of(snd);
            let (manner, lateral, place) = match f.as_ref().map(|p| &p.f) { Some(Features::C(c)) => (Some(c.manner.as_str()), c.lateral, Some(c.place.as_str())), _ => (None, false, None) };
            let second = if matches!(manner, Some("fricative" | "affricate")) { "h".to_string() } else if matches!(manner, Some("nasal" | "trill" | "tap")) || lateral { base_snd.clone() } else if place == Some("palatal") { "j".into() } else { "h".into() };
            let sb = signs.iter().any(|s| sound_of(s).is_some() && plain_v(sound_of(s)) == second && !spare.contains(&id_of(s)));
            if sb && !seqs.contains(&format!("{}|{}", base_snd, second)) && !digraphs.values().any(|d| d.get(0).and_then(|x| x.as_str()) == Some(base_snd.as_str()) && d.get(1).and_then(|x| x.as_str()) == Some(second.as_str())) {
                pair = Some((base_snd.clone(), second));
            }
            if pair.is_some() { opts.push(("digraph", wg)); }
        }
        let road = opts[rng.pick_weighted_index(opts.len(), |i| opts[i].1).ok_or_else(|| "Cannot read properties of undefined (reading '0')".to_string())?].0;
        if road == "digraph" {
            let (a, b) = pair.unwrap();
            digraphs_l.push(format!("{} = {}+{}", snd, a, b));
            digraphs.insert(snd.clone(), json!([a, b]));
            continue;
        }
        if road == "repurpose" {
            let ci = rep[rng.pick_index(rep.len()).unwrap()];
            let c = signs[ci].clone();
            let csnd = js_string(at(c.get("value"), "sound"));
            repurposed_l.push(format!("{} -> {}", csnd, snd));
            let mut n = c.as_object().unwrap().clone();
            let mut value = c.get("value").and_then(|v| v.as_object()).cloned().unwrap_or_default();
            value.insert("sound".into(), json!(snd));
            value.insert("kind".into(), json!(kind));
            n.insert("value".into(), Value::Object(value));
            let prev = if truthy(c.get("origin")) { format!("{}; ", js_string(c.get("origin"))) } else { String::new() };
            n.insert("origin".into(), json!(format!("{}given to {} in {}, which has no {}", prev, snd, lang, csnd)));
            n.insert("repurposed".into(), at(c.get("value"), "sound").cloned().unwrap_or(Value::Null));
            signs[ci] = Value::Object(n);
            let cid = id_of(&c);
            spare.retain(|x| *x != cid);
            if t == "abugida" && *kind == "V" { if let Some(m) = marks.as_mut() { if !truthy(m.get(snd)) { add_mark(m, &ductus, snd, &base, &signs[ci]); } } }
            continue;
        }
        // diacritic or shape: a mark not yet put on this letter, and a result that is no other letter
        let base_id = id_of(&base);
        let tk = |i: usize| format!("{}|{}|{}", base_id, road, i);
        let pool: Vec<(usize, usize)> = kinds(road).into_iter().enumerate().map(|(i, m)| (m, i)).filter(|&(_, i)| !taken.contains(&tk(i))).collect();
        let pool2: Vec<(usize, usize)> = if !pool.is_empty() { pool } else { kinds(if road == "shape" { "diacritic" } else { "shape" }).into_iter().enumerate().map(|(i, m)| (m, i + 100)).collect() };
        let mut made: Option<(usize, Glyph)> = None;
        let base_glyph = glyph_of(base.get("strokes"))?;
        let mut tries = 0;
        while tries < pool2.len() && made.is_none() {
            let avail: Vec<(usize, usize)> = pool2.iter().copied().filter(|&(_, j)| !taken.contains(&tk(j))).collect();
            let from = if !avail.is_empty() { &avail } else { &pool2 };
            let (m, i) = from[rng.pick_index(from.len()).unwrap()];
            taken.insert(tk(i));
            tries += 1;
            let g = mark_apply(m, &base_glyph);
            if signs.iter().any(|s| truthy(s.get("strokes")) && similarity(&Glyph::new(super::strokes::strokes_of(&s["strokes"])), &g) >= 0.97) { continue; }
            made = Some((m, g));
        }
        let Some((m, g)) = made else { continue };
        let sign = new_sign(&base, &g, snd, kind, m, lang, road, &ductus)?;
        made_l.push(format!("{} ({} with {})", snd, js_string(at(base.get("value"), "sound")), super::adopt::MARKS[m]));
        signs.push(sign);
        if t == "abugida" && *kind == "V" { if let Some(mk) = marks.as_mut() { if !truthy(mk.get(snd)) { let last = signs.last().unwrap().clone(); add_mark(mk, &ductus, snd, &base, &last); } } }
    }

    // letters still without a sound: dropped, or kept for loanwords
    for id in spare.clone() {
        let s = signs[find(&signs, &id).unwrap()].clone();
        let drop = *derive(&[seed, &stage_id, lang, "drop", &id]).pick_weighted(&[true, false], |&v| if v { DROP } else { 1.0 - DROP }).unwrap();
        let snd = at(s.get("value"), "sound").cloned().unwrap_or(Value::Null);
        if drop { signs.retain(|x| id_of(x) != id); dropped_l.push(snd); }
        else {
            for x in signs.iter_mut() { if id_of(x) == id { x.as_object_mut().unwrap().insert("loanOnly".into(), json!(true)); } }
            loan_l.push(snd);
        }
    }
    if made_l.is_empty() && repurposed_l.is_empty() && digraphs_l.is_empty() && dropped_l.is_empty() && loan_l.is_empty() { return Ok(None); }
    let jn = |v: &[Value], sep: &str| v.iter().map(|x| js_string(Some(x))).collect::<Vec<_>>().join(sep);
    let parts: Vec<String> = [
        (!made_l.is_empty()).then(|| format!("new letters for {}", made_l.join(", "))),
        (!digraphs_l.is_empty()).then(|| format!("digraphs {}", digraphs_l.join(", "))),
        (!repurposed_l.is_empty()).then(|| format!("letters given new sounds {}", repurposed_l.join(", "))),
        (!dropped_l.is_empty()).then(|| format!("letters dropped {}", jn(&dropped_l, " "))),
        (!loan_l.is_empty()).then(|| format!("kept for loanwords {}", jn(&loan_l, " "))),
    ].into_iter().flatten().filter(|x| !x.is_empty()).collect();
    let note = parts.join("; ");
    let unused_after = signs.iter().filter(|s| sound_of(s).is_some() && !mine.contains(&plain_v(sound_of(s))) && !(t == "abjad" && kind_of(s) == "V")).count();
    let mut out = stage.as_object().unwrap().clone();
    out.insert("signs".into(), Value::Array(signs));
    out.insert("marks".into(), marks.map(Value::Object).unwrap_or(Value::Null));
    if digraphs.is_empty() { out.shift_remove("digraphs"); } else { out.insert("digraphs".into(), Value::Object(digraphs)); }
    out.insert("adaptedFor".into(), json!(lang));
    out.insert("adapted".into(), json!({"made": made_l, "repurposed": repurposed_l, "digraphs": digraphs_l, "dropped": dropped_l, "loanOnly": loan_l,
        "unusedBefore": unused.len(), "unusedAfter": unused_after, "missingBefore": missing.len()}));
    let mut changes: Vec<Value> = stage.get("changes").and_then(|c| c.as_array()).cloned().unwrap_or_default();
    changes.push(json!({"year": null, "kind": "adaptation", "note": format!("as {} writes it: {}", lang, note), "analogue": "Persian پ چ ژ گ and Urdu ٹ ڈ ڑ from Arabic letters; Czech č š ž; Kazakh ө ү қ ң; Greek vowels from Phoenician consonants"}));
    out.insert("changes".into(), Value::Array(changes));
    Ok(Some(Value::Object(out)))
}

/// A letter made from `base` by a mark: its strokes, ink and, for a bicameral or joined script, its capital and
/// joined forms.
#[allow(clippy::too_many_arguments)]
fn new_sign(base: &Value, g: &Glyph, snd: &str, kind: &str, m: usize, lang: &str, road: &str, ductus: &str) -> Result<Value, String> {
    let label = super::adopt::MARKS[m];
    let apply = |strokes: &Value| -> Vec<Stroke> { mark_apply(mark_index(label).unwrap(), &Glyph::new(super::strokes::strokes_of(strokes))).strokes };
    let base_id = js_string(base.get("id"));
    let first = base_id.split('+').next().unwrap_or("");
    let mut n = base.as_object().unwrap().clone();
    n.insert("id".into(), json!(super::adopt::sanitize(&format!("{}+{}:{}", first, lang, snd), ":+~")));
    n.insert("concept".into(), Value::Null);
    n.insert("word".into(), Value::Null);
    n.insert("value".into(), json!({"sound": snd, "kind": kind}));
    n.insert("from".into(), base.get("from").filter(|x| !x.is_null()).cloned().unwrap_or(Value::Null));
    n.insert("splitFrom".into(), base.get("id").cloned().unwrap_or(Value::Null));
    n.insert("origin".into(), json!(format!("{} with {}, for {} in {} ({})", js_string(at(base.get("value"), "sound")), label, snd, lang, road)));
    n.insert("made".into(), json!(true));
    n.insert("adapted".into(), json!(road));
    n.insert("strokes".into(), strokes_value(&round2(&g.strokes)));
    n.insert("path".into(), json!(to_path(g, ductus, 100.0, 10.0)));
    n.insert("box".into(), ink_box_value(g));
    n.shift_remove("repurposed");
    n.shift_remove("loanOnly");
    if let Some(us) = base.get("upperStrokes").filter(|x| truthy(Some(x))) {
        let u = Glyph::new(apply(us));
        n.insert("upperStrokes".into(), strokes_value(&round2(&u.strokes)));
        n.insert("upperPath".into(), json!(to_path(&u, ductus, 100.0, 10.0)));
        n.insert("upperBox".into(), ink_box_value(&u));
    }
    if let Some(forms) = base.get("forms").filter(|x| truthy(Some(x))) {
        let mut fm = Map::new();
        if let Some(o) = forms.as_object() {
            for (k, f) in o {
                let fg = Glyph::new(apply(f.get("strokes").unwrap_or(&Value::Null)));
                fm.insert(k.clone(), json!({"path": to_path(&fg, ductus, 100.0, 10.0), "box": ink_box_value(&fg), "strokes": strokes_value(&round2(&fg.strokes))}));
            }
        }
        n.insert("forms".into(), Value::Object(fm));
    }
    Ok(Value::Object(n))
}

/// An abugida's vowel mark for a new vowel: the nearest vowel's mark with a tick, in the same place.
fn add_mark(marks: &mut Map<String, Value>, ductus: &str, snd: &str, base: &Value, sign: &Value) {
    let key = plain_v(at(base.get("value"), "sound"));
    let from = marks.get(&key).filter(|m| truthy(Some(m))).or_else(|| marks.values().next()).cloned();
    let Some(from) = from else { return };
    let Some(st) = from.get("strokes").filter(|s| truthy(Some(s))) else { return };
    let mut strokes: Vec<Value> = st.as_array().cloned().unwrap_or_default();
    strokes.push(json!({"pts": [[0.72, 0.02], [0.78, 0.12]], "curve": false, "closed": false}));
    let g = Glyph::new(strokes.iter().map(Stroke::from_value).collect());
    marks.insert(snd.to_string(), obj(vec![("at", from.get("at").cloned()), ("from", sign.get("id").cloned()), ("path", Some(json!(to_path(&g, ductus, 100.0, 10.0)))), ("strokes", Some(Value::Array(strokes)))]));
}

/// For reports: how a stage stands for a language, before and after adaptation.
pub fn coverage(stage: &Value, state: &SState, seed: &str) -> Result<(Value, Option<Value>), String> {
    let (bm, bu) = gaps(stage, state);
    let adapted = adapt_stage(stage, state, seed)?;
    let (am, au) = gaps(adapted.as_ref().unwrap_or(stage), state);
    Ok((json!({"missingBefore": bm.len(), "missingAfter": am.len(), "unusedBefore": bu.len(), "unusedAfter": au.len()}), adapted))
}

