//! Parity for js/engine/text/proverbs.js and js/engine/text/poetry.js (scripts/engine-parity/export-verse.mjs): every
//! living language's proverbs and every old language's poem, in each form it could take. A `$state` case writes a
//! language once (kept here by id); a `$say` case the translator's answers for it, replayed here: a call the JS never
//! made panics.
use super::pack::unpack;
use crate::phonology::phonotactics::PtView;
use crate::text::poetry::{self, PoState};
use crate::text::proverbs;
use crate::types::Entry;
use serde_json::{json, Value};
use std::cell::RefCell;
use crate::fx::HashMap;
use std::rc::Rc;

struct Held { entries: Vec<Entry>, pt: PtView }

thread_local! {
    static STATES: RefCell<HashMap<String, Rc<Held>>> = RefCell::new(HashMap::default());
    static SAYS: RefCell<HashMap<String, Value>> = RefCell::new(HashMap::default());
}

fn held(id: &str) -> Rc<Held> { STATES.with(|s| s.borrow().get(id).cloned()).unwrap_or_else(|| panic!("no $state {}", id)) }
fn says(id: &str) -> Value { SAYS.with(|s| s.borrow().get(id).cloned()).unwrap_or_else(|| panic!("no $say {}", id)) }

fn replay(rec: &Value, en: &str) -> Result<Value, String> {
    let r = rec.get(en).unwrap_or_else(|| panic!("the JS never said {:?}", en));
    match r.get("$throw") { Some(m) => Err(m.as_str().unwrap_or("").to_string()), None => Ok(r.clone()) }
}

pub fn eval(module: &str, f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match (module, f) {
        (_, "$state") => {
            let st = &a[1];
            let h = Held { entries: unpack(&st["entries"]), pt: PtView::from_value(&st["phonotactics"]) };
            STATES.with(|s| s.borrow_mut().insert(a[0].as_str().unwrap().to_string(), Rc::new(h)));
            Value::Null
        }
        (_, "$say") => { SAYS.with(|s| s.borrow_mut().insert(format!("{}:{}", module, a[0].as_str().unwrap()), a[1].clone())); Value::Null }
        ("proverbs", "tables") => json!({"TYPES": proverbs::types(), "SLOTS": proverbs::slots(), "PROVERBS": proverbs::bank(), "SOURCES": proverbs::sources()}),
        ("proverbs", "cultureOf") => {
            let h = held(a[0].as_str().unwrap());
            proverbs::culture_of(&h.entries, a.get(1).filter(|f| !f.is_null()), a.get(2).filter(|f| !f.is_null())).to_value()
        }
        ("proverbs", "proverbs") => {
            let id = a[0].as_str().unwrap();
            let h = held(id);
            let rec = says(&format!("proverbs:{}", id));
            let say = |en: &str| replay(&rec, en);
            proverbs::proverbs(&h.entries, &say, &a[1], a[2].as_object().map(|_| &a[2]), a[3].as_object().map(|_| &a[3]), a[4].as_u64().unwrap() as usize)
        }
        ("poetry", "tables") => json!({"DEVICES": poetry::devices(), "SOURCES": poetry::sources(), "THEMES": poetry::themes(), "DYADS": poetry::dyads()}),
        ("poetry", "measure") => { let h = held(a[0].as_str().unwrap()); poetry::measure(&PoState { entries: &h.entries, pt: &h.pt }).to_value() }
        ("poetry", "deviceFor") => {
            let h = held(a[0].as_str().unwrap());
            let d = poetry::device_for(&PoState { entries: &h.entries, pt: &h.pt }, &a[1]);
            json!({"device": d.device, "eligible": d.eligible, "rhyme": d.rhyme, "measures": d.measures.to_value(), "why": d.why})
        }
        ("poetry", "rhymeKey") => {
            let h = held(a[0].as_str().unwrap());
            let rule = h.pt.stress_rule.clone().unwrap_or_else(|| "penultimate".into());
            Value::Array(a[1].as_array().unwrap().iter().map(|i| json!(poetry::rhyme_key(&h.entries[i.as_u64().unwrap() as usize].form, &h.pt, &rule))).collect())
        }
        ("poetry", "poem") => {
            let id = a[0].as_str().unwrap();
            let h = held(id);
            let rec = says(&format!("poetry:{}", id));
            let say = |en: &str| replay(&rec, en);
            poetry::poem(&PoState { entries: &h.entries, pt: &h.pt }, &say, &a[1], a[2].as_str())
        }
        _ => panic!("{} has no {}", module, f),
    })
}
