//! Parity for js/engine/text/translate.js and js/engine/text/readback.js (scripts/engine-parity/export-translate.mjs):
//! English read and rendered into every living language as world.js derives it. `$state` registers a language (its
//! output is the state's index); a large output is compared as `{hash, len}` (cyrb53 of its JSON, unencoded).
use crate::text::readback::{form_index, read_back, reading_gloss, REntry, Reading};
use crate::text::translate as T;
use crate::text::translate::state::TState;
use crate::text::translate::v::{catching, Obj, V};
use serde_json::{json, Value};
use std::cell::RefCell;
use std::rc::Rc;

thread_local! { static STATES: RefCell<Vec<Rc<TState>>> = RefCell::new(vec![]); }
fn state(v: &Value) -> Rc<TState> { STATES.with(|s| s.borrow()[v.as_u64().expect("an index") as usize].clone()) }
/// The output as the case wants it: whole, or `{hash, len}` where the JS hashed it.
fn shaped(v: Value, want: &Value) -> Value {
    if want.get("hash").is_some() && want.get("len").is_some() && want.as_object().map(|o| o.len() == 2).unwrap_or(false) {
        let s = crate::js::stringify(&v);
        json!({ "hash": crate::rng::hash_string(&s), "len": crate::js::len16(&s) })
    } else { v }
}
fn reading_of(v: &Value) -> Reading {
    let s = |k: &str| v.get(k).and_then(|x| x.as_str()).map(|x| x.to_string());
    Reading { entry: Rc::new(REntry::of(v["entry"].clone())), cell: s("cell"), inflected: v["inflected"].as_bool().unwrap_or(false), gloss: s("gloss"), english: s("english"),
        affix: v.get("affix").filter(|a| a.is_object()).map(|a| Rc::new(REntry::of(a.clone()))) }
}

pub fn eval(f: &str, a: &[Value], want: &Value) -> Result<Value, String> {
    Ok(match f {
        "$state" => {
            let st = Rc::new(TState::from_plain(&a[0]));
            STATES.with(|s| { let mut s = s.borrow_mut(); s.push(st); json!(s.len() - 1) })
        }
        "analyseEnglish" => catching(|| T::analyse_english(a[0].as_str().unwrap()).to_json())?,
        "englishPast" => json!(T::english_past(a[0].as_str().unwrap())),
        "englishPlural" => json!(T::english_plural(a[0].as_str().unwrap())),
        "englishWord" => catching(|| json!(T::english_word(a[0].as_str().unwrap())))?,
        "shortGloss" => json!(T::short_gloss(a[0].as_str().unwrap())),
        "grammarNotes" => json!(T::grammar_notes(&state(&a[0]))),
        "relativeStrategy" => T::relative_strategy(&state(&a[0])).to_json(),
        "complementiserFor" => T::complementiser_for(&state(&a[0])).to_json(),
        "classFor" => {
            let st = state(&a[0]);
            let e = st.entries.iter().find(|e| Some(e.id.as_str()) == a[1].as_str()).expect("an entry");
            json!(T::class_for(&st, e))
        }
        "formIndex" => {
            let st = state(&a[0]);
            let ix = catching(|| form_index(&st))?;
            let forms: Vec<Value> = ix.forms.iter().map(|(k, rs)| json!([k, rs.iter().map(|r| r.to_json()).collect::<Vec<_>>()])).collect();
            let bound: Vec<Value> = ix.bound.iter().map(|(e, s)| json!({ "entry": e.json.clone(), "spelling": s })).collect();
            let p = json!({ "forms": forms, "bound": bound });
            let s = crate::js::stringify(&p);
            let sample: Vec<Value> = forms.iter().take(20).cloned().collect();
            json!({ "hash": crate::rng::hash_string(&s), "len": crate::js::len16(&s), "size": forms.len(), "sample": sample })
        }
        "translate" => {
            let st = state(&a[0]);
            let options = V::from_json(&a[2]).obj().cloned().unwrap_or_else(Obj::new);
            shaped(catching(|| T::translate_text(&st, a[1].as_str().unwrap(), &options).to_json())?, want)
        }
        "readBack" => { let st = state(&a[0]); shaped(catching(|| read_back(&st, a[1].as_str().unwrap()))?, want) }
        "readingGloss" => json!(reading_gloss(&reading_of(&a[0]))),
        _ => return Err(format!("unknown translate function {}", f)),
    })
}
