//! Parity for js/engine/script/{adopt,write,adapt,use}.js (scripts/engine-parity/export-script-write.mjs). Every fn
//! is "<module>.<function>"; states, donors, build stages and the app's scripts are sent once and named.
use crate::js::{len16, stringify};
use crate::phonology::phonotactics::PtView;
use crate::rng::{derive, hash_string};
use crate::script::adapt::{self as AP, ADAPT_SEED};
use crate::script::adopt::{self as AD, SEntry, SState};
use crate::script::obj::num;
use crate::script::strokes::Glyph;
use crate::script::use_::{self as US, PassageWord, Scripts};
use crate::script::direction as DI;
use crate::script::write::{self as WR, StageCtx, W};
use crate::types::{truthy, Ph, Phoneme};
use serde_json::{json, Value};
use std::cell::RefCell;
use crate::fx::HashMap;
use std::sync::Arc;

thread_local! {
    static STATES: RefCell<HashMap<String, Arc<SState>>> = RefCell::new(HashMap::default());
    static OBJS: RefCell<HashMap<String, Arc<Value>>> = RefCell::new(HashMap::default());
    static DATA: RefCell<Option<Arc<(Scripts, Scripts)>>> = RefCell::new(None);
    static PARENTS: RefCell<HashMap<String, String>> = RefCell::new(HashMap::default());
    static ADAPTED: RefCell<HashMap<(usize, String, String), Arc<Option<Value>>>> = RefCell::new(HashMap::default());
}

fn state(k: &Value) -> Arc<SState> { STATES.with(|m| m.borrow().get(k.as_str().unwrap()).cloned().expect("state.set first")) }
fn object(k: &Value) -> Arc<Value> { OBJS.with(|m| m.borrow().get(k.as_str().unwrap()).cloned().expect("set first")) }
fn data() -> Arc<(Scripts, Scripts)> { DATA.with(|d| d.borrow().clone().expect("use.load first")) }
fn parent_of(x: &str) -> Option<String> { PARENTS.with(|p| p.borrow().get(x).cloned()) }
fn rng_of(v: &Value) -> crate::rng::Rng { let p: Vec<String> = v.as_array().unwrap().iter().map(|x| crate::script::obj::js_string(Some(x))).collect(); derive(&p.iter().map(|s| s.as_str()).collect::<Vec<_>>()) }
fn phonemes(v: &Value) -> Vec<Ph> { v.as_array().map(|a| a.iter().map(|p| Arc::new(serde_json::from_value::<Phoneme>(p.clone()).expect("phoneme"))).collect()).unwrap_or_default() }
fn ostr(v: Option<&Value>) -> Option<String> { v.and_then(|x| x.as_str()).map(|s| s.to_string()) }
fn idx(v: &Value) -> usize { v.as_u64().unwrap() as usize }

fn read_state(o: &Value) -> SState {
    let table: Vec<Ph> = phonemes(&o["phonemes"]);
    let pick = |v: &Value| -> Vec<Ph> { v.as_array().map(|a| a.iter().map(|i| table[idx(i)].clone()).collect()).unwrap_or_default() };
    SState {
        lang_id: o["langId"].as_str().unwrap_or("").to_string(), has_inventory: !o["consonants"].is_null(), consonants: pick(&o["consonants"]), vowels: pick(&o["vowels"]),
        pt: if o["phonotactics"] == json!("$undefined") { None } else { Some(PtView::from_value(&o["phonotactics"])) },
        entries: o["entries"].as_array().unwrap().iter().map(|e| SEntry {
            id: e["id"].as_str().unwrap_or("").to_string(), gloss: ostr(e.get("gloss")), ipa: ostr(e.get("ipa")), form: pick(&e["form"]), core: truthy(e.get("core")),
            rank: e.get("rank").and_then(|r| r.as_f64()), retired: truthy(e.get("retired")), paradigm: truthy(e.get("paradigm")), same_word_as: truthy(e.get("sameWordAs")), domain: ostr(e.get("domain")),
        }).collect(),
    }
}

/// The stage as `key`'s language writes it (`adapt`), else the stage itself.
fn adapted(si: usize, key: &Value) -> Result<Arc<Option<Value>>, String> { adapted_turned(si, key, None) }
/// The same with a turn (direction.js), as scriptOf adapts a stage a people took up and turned.
fn adapted_turned(si: usize, key: &Value, turn: Option<&Value>) -> Result<Arc<Option<Value>>, String> {
    let k = (si, key.as_str().unwrap().to_string(), turn.map_or(String::new(), stringify));
    if let Some(v) = ADAPTED.with(|m| m.borrow().get(&k).cloned()) { return Ok(v); }
    let d = data();
    let v = Arc::new(AP::adapt_stage_turned(&d.0.stages[si], &state(key), ADAPT_SEED, turn)?);
    ADAPTED.with(|m| m.borrow_mut().insert(k, v.clone()));
    Ok(v)
}
/// `adapt`: false (the stage itself), true (adapted), or `{turn}` (turned, then adapted).
fn with_stage<T>(si: &Value, key: &Value, adapt: &Value, f: impl FnOnce(&Value) -> Result<T, String>) -> Result<T, String> {
    let d = data();
    let base = &d.0.stages[idx(si)];
    if adapt.is_object() { let a = adapted_turned(idx(si), key, adapt.get("turn"))?; return f(a.as_ref().as_ref().unwrap_or(base)); }
    if *adapt == json!(true) { let a = adapted(idx(si), key)?; f(a.as_ref().as_ref().unwrap_or(base)) } else { f(base) }
}
fn same_full_hash(v: Option<&Value>, full: bool) -> Value {
    match v {
        None => json!("$same"),
        Some(v) => if full { json!({"full": v}) } else { let s = stringify(v); json!({"hash": hash_string(&s), "len": len16(&s)}) },
    }
}

fn wcode(w: &W) -> Value {
    let i = json!(w.sign.unwrap());
    if w.bare || w.mark.is_some() || w.capital { json!([i, w.reading, if w.bare { 1 } else { 0 }, w.mark.clone().map_or(json!(0), Value::String), if w.capital { 1 } else { 0 }]) } else { json!([i, w.reading]) }
}
fn ws_value(ws: &[W]) -> Value { Value::Array(ws.iter().map(|w| w.to_value()).collect()) }
fn write_entry(cx: &StageCtx, st: &SState, i: usize, concept: bool, capital: bool) -> Vec<W> {
    let e = &st.entries[i];
    if concept { WR::write_word(cx, &e.form, e.gloss.as_deref(), st.pt.as_ref(), capital, e.domain.as_deref()) } else { WR::write_word(cx, &e.form, None, st.pt.as_ref(), capital, None) }
}
fn ids(v: &Value) -> Vec<usize> { v.as_array().unwrap().iter().map(idx).collect() }

pub fn eval(fname: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match fname {
        "state.set" => { let st = read_state(&a[1]); STATES.with(|m| m.borrow_mut().insert(a[0].as_str().unwrap().to_string(), Arc::new(st))); Value::Null }
        "adopt.setDonor" | "write.setStage" => { OBJS.with(|m| m.borrow_mut().insert(a[0].as_str().unwrap().to_string(), Arc::new(a[1].clone()))); Value::Null }
        "adopt.inventScript" => AD::invent_script(&AD::InventOpts::from_value(&a[0]), &state(&a[1]), &mut rng_of(&a[2])),
        "adopt.adoptScript" => AD::adopt_script(&AD::AdoptOpts::from_value(&a[0]), &object(&a[1]), &state(&a[2]), &mut rng_of(&a[3]))?,
        "adopt.firstSyllable" => AD::first_syllable(&phonemes(&a[0])).to_value(),
        "adopt.featureDist" => { let p = phonemes(&json!([a[0].clone(), a[1].clone()])); num(AD::feature_dist(&p[0], &p[1])) }
        "adopt.scriptKind" => {
            let st = state(&a[0]);
            let mut cons: Vec<String> = vec![];
            for c in &st.consonants { let b = AD::base(&c.ipa); if !cons.contains(&b) { cons.push(b); } }
            let mut vows: Vec<String> = vec![];
            for v in &st.vowels { let b = AD::base(&v.ipa); if !vows.contains(&b) { vows.push(b); } }
            json!(AD::script_kind(&st, &cons, &vows))
        }
        "adopt.MARKS" => AD::mark_apply(idx(&a[0]), &Glyph::from_value(&a[1])).to_value(),
        "adopt.MARKS.labels" => json!(AD::MARKS),
        "adapt.plainOf" => json!(AP::plain_of(a[0].as_str().unwrap_or(""))),
        "write.writeWord" => {
            let stage = object(&a[0]);
            let cx = StageCtx::new(&stage);
            let pt = if truthy(a.get(3)) { Some(PtView::from_value(&a[3])) } else { None };
            let o = a.get(4).cloned().unwrap_or(Value::Null);
            ws_value(&WR::write_word(&cx, &phonemes(&a[1]), a.get(2).and_then(|c| c.as_str()), pt.as_ref(), truthy(o.get("capital")), o.get("domain").and_then(|d| d.as_str())))
        }
        "write.writeWordData" => {
            let d = data();
            let cx = StageCtx::new(&d.0.stages[idx(&a[0])]);
            ws_value(&WR::write_word(&cx, &phonemes(&a[1]), a[2].as_str(), None, truthy(a.get(4)), a[3].as_str()))
        }
        "use.load" => {
            let text = std::fs::read_to_string(a[0].as_str().unwrap()).map_err(|e| e.to_string())?;
            let v: Value = serde_json::from_str(&text).expect("data");
            let stages = v["stages"].as_array().unwrap().clone();
            DATA.with(|d| *d.borrow_mut() = Some(Arc::new((Scripts::new(stages.clone(), Some(v["history"].clone())), Scripts::new(stages, None)))));
            Value::Null
        }
        "use.parents" => { PARENTS.with(|p| *p.borrow_mut() = a[0].as_object().unwrap().iter().map(|(k, v)| (k.clone(), v.as_str().unwrap().to_string())).collect()); Value::Null }
        "use.scriptOf" => {
            let d = data();
            let sc = if a[2] == json!(true) { &d.0 } else { &d.1 };
            let st = a.get(3).map(state);
            match US::script_of(sc, a[0].as_str().unwrap(), a[1].as_f64().unwrap(), &parent_of, st.as_deref())? {
                None => Value::Null,
                Some(r) => {
                    let stage = r.adapted.as_ref().unwrap_or(&sc.stages[r.stage]);
                    let nn = |k: &str| Some(stage.get(k).filter(|x| !x.is_null()).cloned().unwrap_or(Value::Null));
                    AD::obj(vec![("stage", Some(json!(if r.adapted.is_some() { -1 } else { r.stage as i64 }))), ("adaptedFor", nn("adaptedFor")),
                        ("via", Some(r.via)), ("reason", r.reason), ("since", r.since), ("turn", Some(r.turn.clone().unwrap_or(Value::Null))), ("turnedFor", nn("turnedFor")), ("direction", nn("direction")),
                        ("hash", Some(if r.adapted.is_some() { json!(hash_string(&stringify(stage))) } else { Value::Null }))])
                }
            }
        }
        "use.stageInForce" => { let d = data(); US::stage_in_force(&d.0, &a[0], a[1].as_f64().unwrap(), a[2].as_str().unwrap(), &parent_of).map_or(Value::Null, |i| json!(i)) }
        "adapt.gaps" => {
            let d = data();
            let (m, u) = AP::gaps(&d.0.stages[idx(&a[0])], &state(&a[1]));
            json!({"missing": m.iter().map(|(s, k)| json!([s, k])).collect::<Vec<_>>(), "unused": u})
        }
        "adapt.adaptStageTurned" => same_full_hash(adapted_turned(idx(&a[0]), &a[1], Some(&a[2]))?.as_ref().as_ref(), a[3] == json!(true)),
        "direction.consts" => json!({"EARTH_CASES": DI::earth_cases_value(), "RATES": DI::rates_value()}),
        "direction.eraOf" => json!(DI::era_of(&data().0.stages[idx(&a[0])])),
        "direction.turnOnAdoption" => { let d = data(); DI::turn_on_adoption(if a[0].is_null() { None } else { Some(&d.0.stages[idx(&a[0])]) }, a[1].as_str().unwrap(), a[2].as_str().unwrap()).unwrap_or(Value::Null) }
        "direction.turnOnAdoptionObj" => DI::turn_on_adoption(Some(&a[0]), a[1].as_str().unwrap(), US::TURN_SEED).unwrap_or(Value::Null),
        "direction.turnedDirection" => { let d = data(); DI::turned_direction(&d.0.stages[idx(&a[0])], if a[1].is_null() { None } else { Some(&a[1]) }).unwrap_or(json!("$undefined")) }
        "direction.turnStage" => { let d = data(); same_full_hash(DI::turn_stage(&d.0.stages[idx(&a[0])], Some(&a[1]), a[2].as_str().unwrap()).as_ref(), a[3] == json!(true)) }
        "adapt.adaptStage" => match adapted(idx(&a[0]), &a[1])?.as_ref() {
            None => json!("$same"),
            Some(v) => if a[2] == json!(true) { json!({"full": v}) } else { let s = stringify(v); json!({"hash": hash_string(&s), "len": len16(&s)}) },
        },
        "adapt.coverage" => {
            let d = data();
            let (mut c, ad) = AP::coverage(&d.0.stages[idx(&a[0])], &state(&a[1]), ADAPT_SEED)?;
            c["adapted"] = ad.map_or(json!("$same"), |v| v.get("adaptedFor").cloned().unwrap_or(Value::Null));
            c
        }
        "write.lexicon" => {
            let st = state(&a[1]);
            let o = &a[4];
            let (no_concept, capital) = (truthy(o.get("noConcept")), truthy(o.get("capital")));
            with_stage(&a[0], &a[1], &a[2], |stage| {
                let cx = StageCtx::new(stage);
                Ok(Value::Array(ids(&a[3]).into_iter().map(|i| Value::Array(write_entry(&cx, &st, i, !no_concept, capital).iter().map(wcode).collect())).collect()))
            })?
        }
        "write.writeWordFull" => {
            let st = state(&a[1]);
            with_stage(&a[0], &a[1], &a[2], |stage| { let cx = StageCtx::new(stage); Ok(ws_value(&write_entry(&cx, &st, idx(&a[3]), true, false))) })?
        }
        "write.svgs" => {
            let st = state(&a[1]);
            let sizes: Vec<f64> = a[4].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
            let full = a[5] == json!(true);
            with_stage(&a[0], &a[1], &a[2], |stage| {
                let cx = StageCtx::new(stage);
                Ok(Value::Array(ids(&a[3]).into_iter().enumerate().map(|(i, e)| {
                    let w = write_entry(&cx, &st, e, true, false);
                    if w.is_empty() { return Value::Null; }
                    let v = WR::word_svg(stage, &[w], sizes[i % 4], 0.08);
                    if full || i % 50 == 0 { json!(v) } else { json!(hash_string(&v)) }
                }).collect()))
            })?
        }
        "write.layout" | "write.phraseSvg" => {
            let st = state(&a[1]);
            let sizes: Vec<f64> = a[5].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
            let full = a.get(6) == Some(&json!(true));
            with_stage(&a[0], &a[1], &a[2], |stage| {
                let cx = StageCtx::new(stage);
                let written: Vec<Vec<W>> = ids(&a[4]).into_iter().map(|e| write_entry(&cx, &st, e, true, false)).collect();
                Ok(Value::Array(a[3].as_array().unwrap().iter().enumerate().map(|(i, p)| {
                    let mut words: Vec<Vec<W>> = ids(p).into_iter().map(|k| written[k].clone()).collect();
                    if words.is_empty() { words.push(vec![]); }
                    let (size, gap) = (sizes[i % 4], if i % 3 != 0 { 0.08 } else { 0.15 });
                    if fname == "write.phraseSvg" {
                        let v = WR::word_svg(stage, &words, size, gap);
                        return if full || i % 10 == 0 { json!(v) } else { json!(hash_string(&v)) };
                    }
                    let l = WR::layout_written(stage, &words, size, gap);
                    let items: Vec<Value> = l.items.iter().map(|it| {
                        let (x, y) = l.place(it);
                        json!({"dot": it.dot, "at": num(it.at), "word": if it.dot { Value::Null } else { json!(it.word) }, "place": {"x": num(x), "y": num(y)},
                            "box": it.bx.map_or(Value::Null, |b| json!({"x0": num(b.x0), "x1": num(b.x1), "y0": num(b.y0), "y1": num(b.y1)}))})
                    }).collect();
                    json!({"items": items, "headlines": l.headlines, "k": num(l.k), "w": num(l.w), "h": num(l.h)})
                }).collect()))
            })?
        }
        "use.writePassage" => {
            let st = state(&a[1]);
            let d = data();
            let words: Vec<PassageWord> = a[2].as_array().unwrap().iter().map(|w| PassageWord { form: phonemes(&w["form"]), entry_id: ostr(w.get("entryId")) }).collect();
            let (_, out) = US::write_passage(&d.0.stages[idx(&a[0])], &st, &words)?;
            Value::Array(out.iter().map(|w| Value::Array(w.iter().map(wcode).collect())).collect())
        }
        _ => panic!("script-write has no {}", fname),
    })
}
