//! Parity for js/engine/script/* (scripts/engine-parity/export-script.mjs). Every fn is "<module>.<function>".
use crate::script::obj::{f, num, Keys};
use crate::script::strokes::{self as S, pts_of, pts_value, Glyph, Stroke};
use crate::script::pictograms as PIC;
use serde_json::{json, Map, Value};

pub(crate) fn g(v: &Value) -> Glyph { Glyph::from_value(v) }
pub(crate) fn gv(g: &Glyph) -> Value { g.to_value() }
fn arg<'a>(a: &'a [Value], i: usize) -> Option<&'a Value> { a.get(i).filter(|v| !v.is_null()) }
fn fnum(a: &[Value], i: usize, d: f64) -> f64 { arg(a, i).map(f).unwrap_or(d) }
fn s(a: &[Value], i: usize) -> String { a.get(i).and_then(|v| v.as_str()).unwrap_or("undefined").to_string() }
fn bbox_value(b: S::BBox) -> Value { json!({"x0": num(b.x0), "y0": num(b.y0), "x1": num(b.x1), "y1": num(b.y1), "w": num(b.w), "h": num(b.h)}) }
fn rings_value(r: &[Vec<S::P>]) -> Value { Value::Array(r.iter().map(|x| pts_value(x)).collect()) }

pub fn eval(fname: &str, a: &[Value]) -> Result<Value, String> {
    let (module, func) = fname.split_once('.').expect("module.fn");
    match module {
        "strokes" => strokes(func, a),
        "pictograms" => pictograms(func, a),
        "joining" => joining(func, a),
        "marks" => marks(func, a),
        "hands" => hands(func, a),
        "evolve" => evolve(func, a),
        "own" => own(func, a),
        "trace" => trace(func, a),
        "logo" => logo(func, a),
        "hiero" => hiero(func, a),
        _ => panic!("script has no module {}", module),
    }
}

fn strokes(func: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match func {
        "DUCTUS" => S::ductus_value(),
        "glyph" => gv(&S::glyph(&S::strokes_of(&a[0]))),
        "clone" => gv(&S::clone(&g(&a[0]))),
        "bbox" => bbox_value(S::bbox(&g(&a[0]))),
        "fit" => gv(&S::fit(&g(&a[0]), fnum(a, 1, 0.12), fnum(a, 2, 0.88))),
        "rotate" => gv(&S::rotate(&g(&a[0]), f(&a[1]))),
        "mirror" => gv(&S::mirror(&g(&a[0]))),
        "flipY" => gv(&S::flip_y(&g(&a[0]))),
        "symmetric" => json!(S::symmetric(&g(&a[0]))),
        "similarity" => num(S::similarity(&g(&a[0]), &g(&a[1]))),
        "sampled" => rings_value(&S::sampled(&g(&a[0]), fnum(a, 1, 8.0))),
        "inkBox" => S::ink_box_value(&g(&a[0])),
        "strokeCount" => json!(S::stroke_count(&g(&a[0]))),
        "encodeStrokes" => json!(S::encode_strokes(&g(&a[0]))),
        "strokeLength" => num(S::stroke_length(&Stroke::from_value(&a[0]))),
        "stroke" => {
            let opts = a.get(1).and_then(|v| v.as_object()).map(|m| Keys::from_map(m, &[]).0).unwrap_or_default();
            S::stroke(&pts_of(&a[0]), &opts).to_value()
        }
        "dist" => { let (p, q) = (pts_of(&json!([a[0].clone(), a[1].clone()])), ()); let _ = q; num(S::dist(p[0], p[1])) }
        "toRings" => rings_value(&S::to_rings(&g(&a[0]), &s(a, 1), fnum(a, 2, 10.0))),
        "toPath" => json!(S::to_path(&g(&a[0]), &s(a, 1), fnum(a, 2, 100.0), fnum(a, 3, 10.0))),
        "decodeStrokes" => gv(&S::decode_strokes(a[0].as_str().unwrap())?),
        "hydratedPath" => json!(S::hydrated_path(a[0].as_str().unwrap(), &s(a, 1))?),
        _ => panic!("strokes has no {}", func),
    })
}

fn pictograms(func: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match func {
        "DRAWABLE" => json!(PIC::drawable()),
        "pictogram" => PIC::pictogram(a[0].as_str().unwrap()).map(|g| gv(&g)).unwrap_or(Value::Null),
        _ => panic!("pictograms has no {}", func),
    })
}

#[allow(dead_code)]
fn _m(_: Map<String, Value>) {}

// --- joining, marks, hands ---
use crate::script::{hands as H, joining as J, marks as M};
use crate::script::obj::{signs_of, signs_value, Sign};

fn joining(func: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match func {
        "joinClass" => json!(J::join_class(&Sign::from_value(&a[0]))),
        "joinForms" => {
            let st = &a[1];
            match J::join_forms(&Sign::from_value(&a[0]), crate::types::truthy(st.get("joining")), st.get("direction").and_then(|d| d.as_str())) {
                None => Value::Null,
                Some((joins, fo)) => json!({"joins": joins, "forms": {"isol": S::strokes_value(&fo.isol), "init": S::strokes_value(&fo.init), "medi": S::strokes_value(&fo.medi), "fina": S::strokes_value(&fo.fina)}}),
            }
        }
        "formsOfWord" => { let v = a[0].as_array().unwrap(); json!(J::forms_of_word(&v.iter().map(|x| x.get("joins")).collect::<Vec<_>>())) }
        _ => panic!("joining has no {}", func),
    })
}
fn marks(func: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match func {
        "markPlace" => json!(M::mark_place(a[0].as_str().unwrap())),
        "vowelMarks" => {
            let st = &a[0];
            let vowels: Vec<String> = a[1].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect();
            let headline = st.get("style").map_or(false, |s| crate::types::truthy(s.get("headline")));
            M::marks_value(&M::vowel_marks(&signs_of(&st["signs"]), st.get("inherent").and_then(|v| v.as_str()), headline, &vowels))
        }
        _ => panic!("marks has no {}", func),
    })
}
fn hands(func: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match func {
        "rasmScript" => signs_value(&H::rasm_script(&signs_of(&a[0]), a.get(1).and_then(|o| o.get("shape")).and_then(|v| v.as_str()))?),
        "archScript" => signs_value(&H::arch_script(&signs_of(&a[0]))?),
        _ => panic!("hands has no {}", func),
    })
}

// --- evolve ---
use crate::script::evolve::{self as E, Style};
use crate::rng::{derive, Rng};

pub(crate) fn rng_of(v: &Value) -> Rng { let parts: Vec<String> = v.as_array().unwrap().iter().map(|p| p.as_str().unwrap().to_string()).collect(); derive(&parts.iter().map(|s| s.as_str()).collect::<Vec<_>>()) }
fn opt(o: Option<&Value>, k: &str, d: f64) -> f64 { o.and_then(|o| o.get(k)).filter(|v| !v.is_null()).map(|v| match v { Value::Bool(b) => if *b { 1.0 } else { 0.0 }, _ => f(v) }).unwrap_or(d) }
fn optb(o: Option<&Value>, k: &str) -> bool { crate::types::truthy(o.and_then(|o| o.get(k))) }
fn style_arg(v: Option<&Value>) -> Option<Style> { v.filter(|v| !v.is_null()).map(Style::from_value) }

fn evolve(func: &str, a: &[Value]) -> Result<Value, String> {
    let o = |i: usize| a.get(i).filter(|v| !v.is_null());
    Ok(match func {
        "drift" => gv(&E::drift(&g(&a[0]), &mut rng_of(&a[1]), fnum(a, 2, 0.025))),
        "simplify" => gv(&E::simplify(&g(&a[0]), &mut rng_of(&a[1]), opt(o(2), "maxStrokes", 4.0), opt(o(2), "tolerance", 0.06), opt(o(2), "keep", 0.5))),
        "straighten" => gv(&E::straighten(&g(&a[0]), &mut rng_of(&a[1]), opt(o(2), "snap", 45.0))),
        "cursivise" => gv(&E::cursivise(&g(&a[0]), &mut rng_of(&a[1]), opt(o(2), "slant", 0.1), opt(o(2), "join", 0.22))),
        "rotate" => gv(&E::rotate(&g(&a[0]), f(&a[1]))),
        "mirror" => gv(&E::mirror(&g(&a[0]))),
        "standardise" => gv(&E::standardise(&g(&a[0]))),
        "typeset" => gv(&E::typeset(&g(&a[0]), opt(o(1), "grid", 16.0), opt(o(1), "maxStrokes", 4.0), opt(o(1), "snapDeg", 10.0), optb(o(1), "square"))),
        "lattice" => gv(&E::lattice(&g(&a[0]), &mut rng_of(&a[1]), opt(o(2), "maxStrokes", 4.0), opt(o(2), "rows", 3.0))),
        "tidy" => gv(&E::tidy(&g(&a[0]))),
        "headLoops" => gv(&E::head_loops(&g(&a[0]), &mut rng_of(&a[1]), opt(o(2), "share", 0.8), opt(o(2), "r", 0.07))),
        "roundHand" => gv(&E::round_hand(&g(&a[0]), &mut rng_of(&a[1]), opt(o(2), "bow", 0.08))),
        "circlise" => gv(&E::circlise(&g(&a[0]), &mut rng_of(&a[1]))),
        "unframe" => gv(&E::unframe(&g(&a[0]))),
        "thaiBody" => gv(&E::thai_body(&g(&a[0]), &mut rng_of(&a[1]))),
        "finish" => gv(&E::finish(&g(&a[0]), opt(o(1), "snapDeg", 12.0), opt(o(1), "weld", 0.055), opt(o(1), "reach", 0.12), opt(o(1), "maxStrokes", 4.0))),
        "applyStyle" => gv(&E::apply_style(&g(&a[0]), style_arg(a.get(1)).as_ref(), style_arg(a.get(2)).as_ref())),
        "peucker" => S::pts_value(&E::peucker(&pts_of(&a[0]), f(&a[1]))),
        "joinTouching" => S::strokes_value(&E::join_touching(&S::strokes_of(&a[0]), f(&a[1]))),
        "chain" => {
            let mut q = rng_of(&a[1]);
            let x = E::straighten(&g(&a[0]), &mut q, 45.0);
            let x = E::simplify(&x, &mut q, 3.0, 0.06, 0.5);
            let x = E::cursivise(&x, &mut q, 0.1, 0.22);
            let x = E::typeset(&x, 16.0, 4.0, 10.0, false);
            gv(&E::finish(&x, 12.0, 0.055, 0.12, 4.0))
        }
        "houseStyle" => E::house_style(&mut rng_of(&a[0]), style_arg(a.get(1)).as_ref(), fnum(a, 2, 0.35)).to_value(),
        "distinguish" => signs_value(&E::distinguish(&signs_of(&a[0]), &mut rng_of(&a[1]), fnum(a, 2, 0.9))?),
        _ => panic!("evolve has no {}", func),
    })
}

// --- own, trace ---
use crate::script::{own as O, trace as T};
thread_local! { static STAGES: std::cell::RefCell<Vec<Value>> = std::cell::RefCell::new(vec![]); }

fn own(func: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match func {
        "setStages" => { STAGES.with(|s| *s.borrow_mut() = a[0].as_array().unwrap().clone()); Value::Null }
        "lockKey" => json!(O::lock_key(&a[0])),
        "stageKeys" => Value::Array(O::stage_keys(a[0].as_array().unwrap()).into_iter().map(|(k, v)| json!([k, v])).collect()),
        "descendantsOf" => STAGES.with(|s| Value::Array(O::descendants_of(&s.borrow(), &a[0], &a[1]))),
        "stagesBelow" => STAGES.with(|s| Value::Array(O::stages_below(&s.borrow(), &a[0]).into_iter().map(|x| x["id"].clone()).collect())),
        "restyle" => gv(&O::restyle(&g(&a[0]), style_arg(a.get(1)).as_ref(), style_arg(a.get(2)).as_ref(), optb(a.get(3), "typed"))),
        "round2" => S::strokes_value(&O::round2(&S::strokes_of(&a[0]))),
        "handWords" => json!(O::hand_words(&Style::from_value(&a[0]), style_arg(a.get(1)).as_ref())),
        "OWN_CHANGE" => O::own_change(&a[0]),
        _ => panic!("own has no {}", func),
    })
}
fn bytes(v: &Value) -> Vec<u8> { v.as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as u8).collect() }
fn trace(func: &str, a: &[Value]) -> Result<Value, String> {
    let wh = || (a[1].as_u64().unwrap() as usize, a[2].as_u64().unwrap() as usize);
    Ok(match func {
        "thin" => { let mut ink = bytes(&a[0]); let (w, h) = wh(); T::thin(&mut ink, w, h); json!(ink) }
        "runs" => { let (w, h) = wh(); json!(T::runs(&bytes(&a[0]), w, h)) }
        "joinThrough" => { let paths: Vec<Vec<S::P>> = a[0].as_array().unwrap().iter().map(pts_of).collect(); Value::Array(T::join_through(&paths, fnum(a, 1, 2.0)).iter().map(|p| pts_value(p)).collect()) }
        "traceInk" => { let (w, h) = wh(); gv(&T::trace_ink(&bytes(&a[0]), w, h, opt(a.get(3), "tolerance", 0.012), opt(a.get(3), "spur", 0.05))) }
        "otsu" => num(T::otsu(&bytes(&a[0]))),
        _ => panic!("trace has no {}", func),
    })
}

// --- logo, hiero ---
use crate::script::{hiero as HI, logo as LG};
thread_local! { static LSTATES: std::cell::RefCell<std::collections::HashMap<String, LG::LState>> = std::cell::RefCell::new(Default::default()); }
fn with_state<T>(k: &Value, f: impl FnOnce(&LG::LState) -> T) -> T { LSTATES.with(|m| f(m.borrow().get(k.as_str().unwrap()).expect("logo.setState first"))) }
fn lforms(v: &Value) -> Option<Vec<LG::LPh>> { v.as_array().map(|a| a.iter().map(|p| LG::LPh { ipa: p["ipa"].as_str().unwrap_or("").to_string(), vowel: p["type"] == "V" }).collect()) }
fn parts(v: &Value) -> Vec<String> { v.as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect() }

fn logo(func: &str, a: &[Value]) -> Result<Value, String> {
    let o = |i: usize| a.get(i).cloned().unwrap_or(Value::Null);
    Ok(match func {
        "setState" => { let st = LG::LState::from_value(&a[1]); LSTATES.with(|m| m.borrow_mut().insert(a[0].as_str().unwrap().to_string(), st)); Value::Null }
        "wordOf" => with_state(&a[0], |st| st.word_of(a[1].as_str().unwrap()).map_or(Value::Null, |w| json!(w.id))),
        "soundLike" => num(LG::sound_like(lforms(&a[0]).as_deref(), lforms(&o(1)).as_deref())),
        "squareRings" => gv(&LG::square_rings(&g(&a[0]))),
        "standUp" => gv(&LG::stand_up(&g(&a[0]))),
        "roundOut" => gv(&LG::round_out(&g(&a[0]))),
        "sealify" => gv(&LG::sealify(&g(&a[0]))),
        "regularise" => gv(&LG::regularise(&g(&a[0]))),
        "kaishu" => gv(&LG::kaishu(&g(&a[0]))),
        "libian" => { let x = o(2); gv(&LG::libian(&g(&a[0]), opt(Some(&x), "maxStrokes", 6.0), opt(Some(&x), "grid", 6.0), opt(Some(&x), "wide", 1.25))) }
        "contract" => { let x = o(1); gv(&LG::contract(&g(&a[0]), opt(Some(&x), "maxStrokes", 3.0), opt(Some(&x), "reach", 0.3))) }
        "compose" => gv(&LG::compose(&g(&a[0]), &g(&a[1]), a[2].as_str().unwrap())),
        "RADICAL" => LG::radical_value(),
        "STANDING" => json!(LG::STANDING),
        "logoStage" => {
            let opts = LG::LogoOpts::from_value(&a[0]);
            let parent = if a[1].is_null() { None } else { Some(LG::Stage::from_value(&a[1])) };
            let mut rng = rng_of(&a[3]);
            let how = if o(4).is_null() { LG::RngFor::Shared } else { LG::RngFor::Keyed(parts(&a[4])) };
            with_state(&a[2], |st| LG::logo_stage(&opts, parent.as_ref(), st, &mut rng, &how))?.to_value()
        }
        "logoAdopt" => {
            let x = &a[0];
            let donor = LG::Stage::from_value(&a[1]);
            with_state(&a[2], |st| LG::logo_adopt(x["id"].as_str().unwrap(), x.get("name").cloned(), x.get("year").cloned(), &donor, st, x.get("ductus").cloned(), x.get("direction").cloned())).to_value()
        }
        _ => panic!("logo has no {}", func),
    })
}
fn hiero(func: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match func {
        "hieroScript" => {
            let x = &a[0];
            let donor = LG::Stage::from_value(&a[1]);
            let d = |k: &str, def: &str| Some(x.get(k).cloned().unwrap_or(json!(def)));
            with_state(&a[2], |st| HI::hiero_script(x["id"].as_str().unwrap(), x.get("name").cloned(), x.get("year").cloned(), &donor, st, d("ductus", "relief"), d("direction", "rtl"))).to_value()
        }
        "carryReadings" => { let mut st = a[0].as_object().unwrap().clone(); HI::carry_readings(&mut st, a[1].as_object().unwrap()); Value::Object(st) }
        _ => panic!("hiero has no {}", func),
    })
}
