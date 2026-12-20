//! Parity for the render half of js/engine/text/translate.js and for js/engine/text/readback.js
//! (scripts/engine-parity/export-translate-render.mjs): the analysis given as the JS made it. `$state` registers a
//! language (a plain state), `$derived` the words the JS's analysis read off English since the last case.
use crate::text::readback::{form_index, read_back, reading_gloss, REntry, Reading};
use crate::text::translate::lex::{Derived, DERIVED};
use crate::text::translate::render as R;
use crate::text::translate::state::TState;
use crate::text::translate::v::{catching, Obj, V};
use serde_json::{json, Value};
use std::cell::RefCell;
use std::rc::Rc;

thread_local! { static STATES: RefCell<Vec<Rc<TState>>> = RefCell::new(vec![]); }
fn state(v: &Value) -> Rc<TState> { STATES.with(|s| s.borrow()[v.as_u64().expect("an index") as usize].clone()) }

/// A clause's `whNP` is its object, subject or predicate noun phrase itself: link them again.
fn relink(v: &V) {
    match v {
        V::A(a) => for x in a.items() { relink(&x) },
        V::O(o) => {
            for k in o.keys() { relink(&o.get(&k)); }
            if let Some(which) = o.gs("$whIs") {
                let np = if which == "predicate" { o.get("predicate").get("np") } else { o.get(&which) };
                o.set("whNP", np);
            }
            if o.has("$whIs") { o.del("$whIs"); }
        }
        _ => {}
    }
}

pub fn eval(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "$state" => {
            let i = a[0].as_u64().unwrap() as usize;
            let st = Rc::new(TState::from_plain(&a[1]));
            STATES.with(|s| { let mut s = s.borrow_mut(); if s.len() <= i { s.resize_with(i + 1, || st.clone()); } s[i] = st; });
            json!(i)
        }
        "$derived" => {
            for p in a[0].as_array().unwrap() {
                let d = &p[1];
                let s = |k: &str| d[k].as_str().unwrap_or("").to_string();
                DERIVED.with(|m| { m.borrow_mut().insert(p[0].as_str().unwrap().to_string(), Derived { base: s("base"), affix: s("affix"), pos: s("pos") }); });
            }
            Value::Null
        }
        "relativeStrategy" => R::relative_strategy(&state(&a[0])).to_json(),
        "complementiserFor" => R::complementiser_for(&state(&a[0])).to_json(),
        "grammarNotes" => json!(R::grammar_notes(&state(&a[0]))),
        "classFor" => { let st = state(&a[0]); json!(R::class_for(&st, &st.entries[a[1].as_u64().unwrap() as usize])) }
        "formIndex" => {
            let st = state(&a[0]);
            let ix = form_index(&st);
            json!({
                "forms": ix.forms.iter().map(|(k, rs)| json!([k, rs.iter().map(|r| json!([r.entry.id, r.cell, r.inflected])).collect::<Vec<_>>()])).collect::<Vec<_>>(),
                "bound": ix.bound.iter().map(|(e, s)| json!([e.id, s])).collect::<Vec<_>>(),
            })
        }
        "translate" => {
            let st = state(&a[0]);
            let analysis = V::from_json(&a[1]);
            relink(&analysis);
            let options = V::from_json(&a[2]);
            let (an, op) = (analysis.obj().cloned().unwrap(), options.obj().cloned().unwrap_or_else(Obj::new));
            catching(|| R::translate_value(&st, &an, &op))?
        }
        "readBack" => { let st = state(&a[0]); catching(|| read_back(&st, a[1].as_str().unwrap()))? }
        "readingGloss" => {
            let st = state(&a[0]);
            match st.entries.iter().position(|e| Some(e.id.as_str()) == a[1].as_str()) {
                Some(i) => json!(reading_gloss(&Reading { entry: Rc::new(REntry::of(st.raw[i].clone())), cell: None, inflected: false, gloss: None, english: None, affix: None })),
                None => Value::Null,
            }
        }
        "shortGloss" => json!(R::short_gloss(a[0].as_str().unwrap())),
        _ => return Err(format!("unknown translate-render function {}", f)),
    })
}
