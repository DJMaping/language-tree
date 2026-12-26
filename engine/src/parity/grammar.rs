//! Parity for js/engine/morphology/{grammaticalisation,analogy,moods,evidentials,pronouns}.js and js/engine/character.js
//! (scripts/engine-parity/export-grammar.mjs). A module file first registers its lexicons (`$lex`), language states
//! (`$state`: a lexicon, paradigm, phonotactics, syntax) and rulesets (`$rules`); cases name them by index. An output
//! lexicon is written entry by entry: the index of the input entry with the same id where the two are the same JSON,
//! else the entry in full.
use super::morphology::{from, opt, pt_of, s, to, with_rng, word};
use crate::js::{stringify, JsStr};
use crate::morphology::analogy as AN;
use crate::morphology::evidentials as EV;
use crate::morphology::grammaticalisation as GR;
use crate::morphology::grammaticalisation::GState;
use crate::morphology::moods as MO;
use crate::morphology::paradigm::{Morphs, Pools};
use crate::morphology::pronouns as PR;
use crate::phonology::phonotactics::PtView;
use crate::types::{Entry, History, Paradigm, Rule};
use crate::fx::IndexMap;
use serde_json::{json, Map, Value};
use std::cell::RefCell;
use crate::fx::HashMap;
use std::rc::Rc;

struct Lex { entries: Vec<Entry>, raw: Vec<String>, by_id: HashMap<String, usize> }
struct St { lang_id: String, lex: Rc<Lex>, paradigm: Option<Paradigm>, paradigm_json: Value, pt: PtView, syntax: Value }
#[derive(Default)]
struct Reg { lexes: Vec<Rc<Lex>>, states: Vec<Rc<St>>, rules: Vec<Rc<Vec<Rule>>> }
thread_local! { static R: RefCell<Reg> = RefCell::new(Reg::default()); }

fn idx(v: &Value) -> usize { v.as_u64().expect("an index") as usize }
fn lex(v: &Value) -> Rc<Lex> { R.with(|r| r.borrow().lexes[idx(v)].clone()) }
fn state(v: &Value) -> Rc<St> { R.with(|r| r.borrow().states[idx(v)].clone()) }
fn rules(v: &Value) -> Rc<Vec<Rule>> { R.with(|r| r.borrow().rules[idx(v)].clone()) }

fn make_lex(v: &Value) -> Lex {
    let arr = v.as_array().expect("entries");
    let mut by_id = HashMap::default();
    for (i, e) in arr.iter().enumerate() { by_id.entry(e["id"].as_str().unwrap_or("").to_string()).or_insert(i); }
    Lex { entries: arr.iter().map(from).collect(), raw: arr.iter().map(stringify).collect(), by_id }
}

fn nn(v: Option<&Value>) -> Option<&Value> { v.filter(|x| !x.is_null()) }
fn f64v(v: &Value) -> f64 { v.as_f64().unwrap_or(f64::NAN) }
fn optf(v: Option<&Value>) -> Option<f64> { nn(v).map(f64v) }

fn gstate(st: &St) -> GState<'_> {
    GState {
        lang_id: &st.lang_id,
        entries: &st.lex.entries,
        paradigm: st.paradigm.as_ref(),
        categories: nn(st.paradigm_json.get("categories")),
        phonotactics: Some(&st.pt),
        syntax: nn(Some(&st.syntax)),
    }
}

/// An output lexicon against its input.
fn enc(input: &Lex, out: &[Entry]) -> Value {
    Value::Array(out.iter().map(|e| {
        let v = to(e);
        if let Some(&i) = input.by_id.get(&e.id) { if input.raw[i] == stringify(&v) { return json!(i); } }
        v
    }).collect())
}

fn register(f: &str, a: &[Value]) -> Option<Value> {
    match f {
        "$lex" => { let l = Rc::new(make_lex(&a[1])); R.with(|r| { let mut r = r.borrow_mut(); assert_eq!(r.lexes.len(), idx(&a[0])); r.lexes.push(l); }); }
        "$state" => {
            let o = &a[1];
            let paradigm_json = o.get("paradigm").cloned().unwrap_or(Value::Null);
            let st = St {
                lang_id: o.get("langId").map_or_else(|| "undefined".into(), |v| v.js_str()),
                lex: lex(&o["lex"]),
                paradigm: opt(Some(&paradigm_json)),
                paradigm_json,
                pt: o.get("phonotactics").map(pt_of).unwrap_or_else(|| pt_of(&Value::Null)),
                syntax: o.get("syntax").cloned().unwrap_or(Value::Null),
            };
            R.with(|r| { let mut r = r.borrow_mut(); assert_eq!(r.states.len(), idx(&a[0])); r.states.push(Rc::new(st)); });
        }
        "$rules" => { let rs: Vec<Rule> = from(&a[1]); R.with(|r| { let mut r = r.borrow_mut(); assert_eq!(r.rules.len(), idx(&a[0])); r.rules.push(Rc::new(rs)); }); }
        _ => return None,
    }
    Some(Value::Null)
}

fn events(v: &Value) -> Vec<Value> { v.as_array().cloned().unwrap_or_default() }
fn ostr(v: Option<&Value>) -> Option<String> { nn(v).map(|x| x.js_str()) }
fn or_null<T: serde::Serialize>(x: Option<T>) -> Value { x.map_or(Value::Null, |v| to(&v)) }

pub fn eval(module: &str, f: &str, a: &[Value]) -> Result<Value, String> {
    if let Some(v) = register(f, a) { return Ok(v); }
    match module {
        "grammaticalisation" => grammaticalisation(f, a),
        "analogy" => analogy(f, a),
        "moods" => moods(f, a),
        "evidentials" => evidentials(f, a),
        "pronouns" => pronouns(f, a),
        "character" => character(f, a),
        _ => panic!("no grammar module {}", module),
    }
}

fn grammaticalisation(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "CLINES" => GR::clines_value(),
        "reduce" => to(&GR::reduce(&word(&a[0]).unwrap(), s(&a[2]))),
        "affixPosition" => { let pt = nn(a.first()).map(pt_of); json!(GR::affix_position(pt.as_ref())) }
        "positionFor" => { let st = state(&a[0]); json!(GR::position_for(&gstate(&st), s(&a[1]))) }
        "planGrammaticalisation" => with_rng(a, |rng, a| { let st = state(&a[0]); json!(GR::plan_grammaticalisation(&gstate(&st), rng, f64v(&a[1]), optf(a.get(2)), f64v(&a[3]))) }),
        "planCategoryLoss" => {
            let mut err = None;
            let v = with_rng(a, |rng, a| {
                let st = state(&a[0]);
                let rs = rules(&a[1]);
                match GR::plan_category_loss(&gstate(&st), &rs, rng, f64v(&a[2]), optf(a.get(3)), f64v(&a[4]), f64v(&a[5])) { Ok(v) => json!(v), Err(e) => { err = Some(e); Value::Null } }
            });
            if let Some(e) = err { return Err(e); }
            v
        }
        "applyGrammaticalisation" => {
            let l = lex(&a[0]);
            let r = GR::apply_grammaticalisation(&l.entries, &events(&a[1]), &pt_of(&a[2]), nn(a.get(3)));
            json!({"entries": enc(&l, &r.entries), "applied": r.applied, "categories": r.categories.unwrap_or(Value::Null)})
        }
        "formatGrammaticalisation" => json!(GR::format_grammaticalisation(&events(&a[0]))),
        _ => panic!("grammaticalisation has no {}", f),
    })
}

fn cell_map(v: &Value) -> AN::CellMap { v.as_array().unwrap().iter().map(|p| (p[0].js_str(), from(&p[1]))).collect() }

fn analogy(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "analyseStem" => or_null(AN::analyse_stem(&cell_map(&a[0]), f64v(&a[1])).map(|x| json!({"stem": x.stem, "stemIpa": x.stem_ipa, "outliers": x.outliers, "cells": x.cells}))),
        "analyseStemRight" => or_null(AN::analyse_stem_right(&cell_map(&a[0]), f64v(&a[1])).map(|x| json!({"right": x.right, "model": x.model, "outliers": x.outliers, "cells": x.cells}))),
        "planLevellings" => {
            let mut err = None;
            let v = with_rng(a, |rng, a| {
                let st = state(&a[0]);
                let rs = rules(&a[1]);
                match AN::plan_levellings(&gstate(&st), &rs, rng, f64v(&a[2]), optf(a.get(3)), f64v(&a[4])) { Ok(v) => json!(v), Err(e) => { err = Some(e); Value::Null } }
            });
            if let Some(e) = err { return Err(e); }
            v
        }
        "applyLevellings" => {
            let l = lex(&a[0]);
            let mut hs: Option<IndexMap<String, History>> = nn(a.get(2)).map(|h| h.as_array().unwrap().iter().map(|p| (p[0].js_str(), from(&p[1]))).collect());
            let before: HashMap<String, usize> = hs.as_ref().map(|h| h.iter().map(|(k, v)| (k.clone(), v.steps.len())).collect()).unwrap_or_default();
            let stage = ostr(a.get(3)).unwrap_or_else(|| "undefined".into());
            let r = AN::apply_levellings(&l.entries, &events(&a[1]), hs.as_mut(), &stage);
            let added: Vec<Value> = hs.map(|h| h.iter().filter(|(k, v)| v.steps.len() > before[*k]).map(|(k, v)| json!([k, to(&v.steps.iter().skip(before[k]).collect::<Vec<_>>())])).collect()).unwrap_or_default();
            json!({"entries": enc(&l, &r.entries), "applied": r.applied, "histories": added})
        }
        "formatLevellings" => json!(AN::format_levellings(&events(&a[0]))),
        _ => panic!("analogy has no {}", f),
    })
}

fn moods(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "tables" => MO::tables_value(),
        "moodClass" => json!(MO::mood_class(nn(a.first()), nn(a.get(1)))),
        "imperativeState" => json!(MO::imperative_state(nn(a.first()))),
        "prohibitiveState" => json!(MO::prohibitive_state(nn(a.first()))),
        "irrealisState" => json!(MO::irrealis_state(nn(a.first()))),
        "drawMoodSpec" => with_rng(a, |rng, a| MO::draw_mood_spec(rng, ostr(a.first()).as_deref(), ostr(a.get(1)).as_deref(), &a[2])),
        "makeMoodWord" => {
            let srcs: Vec<Entry> = from(&a[2]);
            let refs: Vec<&Entry> = srcs.iter().collect();
            to(&MO::make_mood_word(s(&a[0]), word(&a[1]).unwrap(), &refs, &pt_of(&a[3]), a[4].clone(), s(&a[5])))
        }
        "buildMoodSystem" => with_rng(a, |rng, a| {
            let l = lex(&a[0]);
            let mut p: Option<Paradigm> = opt(a.get(1));
            let pools: Pools = from(&a[3]);
            let morphs: Option<Morphs> = opt(a.get(6));
            let r = MO::build_mood_system(&l.entries, p.as_mut(), nn(a.get(2)), &pools, &pt_of(&a[4]), ostr(a.get(5)).as_deref(), morphs.as_ref(), rng);
            json!({"entries": enc(&l, &r.entries), "system": r.system.unwrap_or(Value::Null), "paradigm": or_null(p)})
        }),
        "planMoods" => with_rng(a, |rng, a| { let st = state(&a[0]); json!(MO::plan_moods(&gstate(&st), rng, f64v(&a[1]), optf(a.get(2)), f64v(&a[3]), &events(&a[4]))) }),
        "applyMoods" => {
            let l = lex(&a[0]);
            let p: Option<Paradigm> = opt(a.get(3));
            let r = MO::apply_moods(&l.entries, &events(&a[1]), &pt_of(&a[2]), p.as_ref(), nn(a.get(4)));
            json!({"entries": enc(&l, &r.entries), "applied": r.applied, "made": r.made, "categories": r.categories.unwrap_or(Value::Null)})
        }
        "commandCell" => { let st = state(&a[0]); or_null(MO::command_cell(&gstate(&st), s(&a[1]), &ostr(a.get(2)).unwrap_or_else(|| "SG".into()), nn(a.get(3)))) }
        "prohibitiveForm" => { let st = state(&a[0]); MO::prohibitive_form(&gstate(&st), s(&a[1]), ostr(a.get(2)).as_deref(), nn(a.get(3))) }
        "irrealisCell" => { let st = state(&a[0]); or_null(MO::irrealis_cell(&gstate(&st), s(&a[1]), s(&a[2]))) }
        "cellLabel" => json!(MO::cell_label(nn(a.first()), s(&a[1]))),
        "moodValues" => { let st = state(&a[0]); MO::mood_values(&gstate(&st)) }
        "describeMoods" => json!(MO::describe_moods(nn(a.first()))),
        _ => panic!("moods has no {}", f),
    })
}

fn evidentials(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "tables" => json!({"EVIDENTIAL_SOURCES": EV::sources_value(), "EVIDENTIAL_VALUES": EV::EVIDENTIAL_VALUES, "CODING_VALUES": EV::CODING_VALUES}),
        "evidClass" => json!(EV::evid_class(ostr(a.first()).as_deref(), nn(a.get(1)))),
        "evidentialState" => json!(EV::evidential_state(nn(a.first()))),
        "drawEvidentialSpec" => with_rng(a, |rng, a| EV::draw_evidential_spec(rng, ostr(a.first()).as_deref(), ostr(a.get(1)).as_deref(), &a[2])),
        "makeMarker" => { let src: Entry = from(&a[1]); to(&EV::make_marker(s(&a[0]), &src, &pt_of(&a[2]), nn(a.get(3)).map(|b| b.as_str().unwrap()), a[4].clone())) }
        "buildEvidentialSystem" => with_rng(a, |rng, a| {
            let l = lex(&a[0]);
            let mut p: Option<Paradigm> = opt(a.get(1));
            let pools: Pools = from(&a[3]);
            let morphs: Option<Morphs> = opt(a.get(6));
            let hf = nn(a.get(7)).map(|v| crate::types::truthy(Some(v)));
            let r = EV::build_evidential_system(&l.entries, p.as_mut(), nn(a.get(2)), &pools, &pt_of(&a[4]), ostr(a.get(5)).as_deref(), morphs.as_ref(), hf, rng);
            json!({"entries": enc(&l, &r.entries), "system": r.system.unwrap_or(Value::Null), "paradigm": or_null(p)})
        }),
        "planEvidentials" => with_rng(a, |rng, a| { let st = state(&a[0]); json!(EV::plan_evidentials(&gstate(&st), rng, f64v(&a[1]), optf(a.get(2)), f64v(&a[3]), &events(&a[4]))) }),
        "applyEvidentials" => {
            let l = lex(&a[0]);
            let r = EV::apply_evidentials(&l.entries, &events(&a[1]), &pt_of(&a[2]), nn(a.get(3)), nn(a.get(4)));
            json!({"entries": enc(&l, &r.entries), "applied": r.applied, "made": r.made, "categories": r.categories.unwrap_or(Value::Null)})
        }
        "chooseTerm" => or_null(EV::choose_term(nn(a.first()), s(&a[1]))),
        "evidentialValues" => { let st = state(&a[0]); EV::evidential_values(&gstate(&st)) }
        "describeEvidentials" => json!(EV::describe_evidentials(nn(a.first()))),
        _ => panic!("evidentials has no {}", f),
    })
}

fn change(c: &PR::PronChange) -> Value { json!({"id": c.id, "before": c.before, "after": c.after, "label": c.label, "year": c.year}) }

fn pronouns(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "tables" => PR::tables_value(),
        "drawPronounSpec" => with_rng(a, |rng, a| PR::draw_pronoun_spec(rng, &a[0])),
        "buildPronounSystem" => with_rng(a, |rng, a| {
            let l = lex(&a[0]);
            let r = PR::build_pronoun_system(&l.entries, nn(a.get(1)), rng);
            json!({"entries": enc(&l, &r.entries), "system": r.system.unwrap_or(Value::Null)})
        }),
        "fuseSubject" => {
            let l = lex(&a[0]);
            let o = &a[1];
            match PR::fuse_subject(&l.entries, o.get("position").and_then(|p| p.as_str()), o.get("year").cloned().unwrap_or(Value::Null), o.get("attested"), &pt_of(&a[2])) {
                None => Value::Null,
                Some(r) => json!({"entries": enc(&l, &r.entries), "changed": r.changed.iter().map(change).collect::<Vec<_>>(), "made": r.made}),
            }
        }
        "planPronouns" => with_rng(a, |rng, a| { let st = state(&a[0]); json!(PR::plan_pronouns(&gstate(&st), rng, f64v(&a[1]), optf(a.get(2)), f64v(&a[3]))) }),
        "applyPronouns" => {
            let l = lex(&a[0]);
            let r = PR::apply_pronouns(&l.entries, &events(&a[1]), &pt_of(&a[2]), nn(a.get(3)));
            json!({"entries": enc(&l, &r.entries), "applied": r.applied, "changed": r.changed.iter().map(change).collect::<Vec<_>>(), "made": r.made, "categories": r.categories.unwrap_or(Value::Null)})
        }
        "describePronouns" => json!(PR::describe_pronouns(nn(a.first()))),
        _ => panic!("pronouns has no {}", f),
    })
}

fn character(f: &str, a: &[Value]) -> Result<Value, String> {
    use crate::character as CH;
    Ok(match f {
        "tables" => json!({"CASE_RATES": CH::CASE_RATES.iter().map(|(k, w)| json!([k, Value::Object(w.iter().map(|(n, p)| (n.to_string(), json!(p))).collect::<Map<_, _>>())])).collect::<Vec<_>>(),
            "EXTRA_CASES": CH::EXTRA_CASES}),
        "inferCharacter" => with_rng(a, |rng, a| CH::infer_character(nn(a.first()), rng, &a[1])),
        _ => panic!("character has no {}", f),
    })
}
