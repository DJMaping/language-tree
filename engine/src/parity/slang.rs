//! Parity for js/engine/lexicon/slang.js and js/engine/text/proto-texts.js (scripts/engine-parity/export-slang.mjs):
//! every living language and every proto the Proto texts view offers. A `$state` case writes a language once (kept
//! here by id); a `$say` case the translator's answers for it (or for a proto and its leaves), replayed here: a call
//! the JS never made panics. protoTexts' `proto.state` is written as "$state:<id>" and its `concepts` as indices into
//! the proto's entries, on both sides.
use super::pack::unpack;
use crate::lexicon::calendar::StateView;
use crate::lexicon::slang::{self, SlangState, Tools};
use crate::phonology::phonotactics::PtView;
use crate::phonology::romanise::Romanisation;
use crate::text::proto_texts::{self as pt, Leaf, PtState};
use crate::types::{Entry, Ph};
use crate::fx::IndexSet;
use serde_json::{json, Value};
use std::cell::RefCell;
use crate::fx::HashMap;
use std::rc::Rc;

struct Held { entries: Vec<Entry>, pt: PtView, rom: Romanisation, syntax: Value, vowels: Option<Vec<Ph>> }

thread_local! {
    static STATES: RefCell<HashMap<String, Rc<Held>>> = RefCell::new(HashMap::default());
    static SAYS: RefCell<HashMap<String, Value>> = RefCell::new(HashMap::default());
}

fn held(id: &str) -> Rc<Held> { STATES.with(|s| s.borrow().get(id).cloned()).unwrap_or_else(|| panic!("no $state {}", id)) }
fn says(id: &str) -> Value { SAYS.with(|s| s.borrow().get(id).cloned()).unwrap_or_else(|| panic!("no $say {}", id)) }

fn keep_state(a: &[Value]) {
    let st = &a[1];
    let h = Held {
        entries: unpack(&st["entries"]),
        pt: PtView::from_value(&st["phonotactics"]),
        rom: Romanisation::from_value(&st["romanisation"]).expect("romanisation"),
        syntax: st.get("syntax").cloned().unwrap_or(Value::Null),
        vowels: st.get("vowels").filter(|v| !v.is_null()).map(|v| serde_json::from_value(v.clone()).expect("vowels")),
    };
    STATES.with(|s| s.borrow_mut().insert(a[0].as_str().unwrap().to_string(), Rc::new(h)));
}

fn slang_state(h: &Held) -> SlangState<'_> {
    let field = |k: &str| h.syntax.get(k).and_then(|x| x.as_str()).map(|x| x.to_string());
    SlangState { view: StateView { entries: &h.entries, pt: h.pt.clone(), romanisation: h.rom.clone(), adjective: field("adjective"), genitive: field("genitive") }, vowels: h.vowels.clone() }
}

/// The translator's recorded answer for `en`, or its throw.
fn replay(rec: &Value, en: &str) -> Result<Value, String> {
    let r = rec.get(en).unwrap_or_else(|| panic!("the JS never said {:?}", en));
    match r.get("$throw") { Some(m) => Err(m.as_str().unwrap_or("").to_string()), None => Ok(r.clone()) }
}

fn tabooed_of(v: &Value) -> IndexSet<String> { v.as_array().map(|a| a.iter().map(|x| x.as_str().unwrap().to_string()).collect()).unwrap_or_default() }

pub fn slang(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "$state" => { keep_state(a); Value::Null }
        "$say" => { SAYS.with(|s| s.borrow_mut().insert(a[0].as_str().unwrap().to_string(), a[1].clone())); Value::Null }
        "tables" => json!({"DOMAINS": slang::domains(), "ARCHETYPES": slang::archetypes(), "SOURCES": slang::sources(), "USES": slang::uses()}),
        "swearingCulture" => {
            let o = &a[2];
            let faith = o.get("faith").filter(|f| !f.is_null());
            slang::swearing_culture(&a[0], &a[1], faith, &tabooed_of(o.get("tabooed").unwrap_or(&Value::Null)))
        }
        "taboosAvoided" => { let h = held(a[0].as_str().unwrap()); json!(slang::taboos_avoided(&h.entries).into_iter().collect::<Vec<_>>()) }
        "swearing" => {
            let id = a[0].as_str().unwrap();
            let h = held(id);
            let st = slang_state(&h);
            let rec = says(id);
            let say = |en: &str| replay(&rec, en);
            // each culture with its seed
            let seeds = a[2].as_array().unwrap();
            Value::Array(a[1].as_array().unwrap().iter().zip(seeds).map(|(c, s)| slang::swearing(&st, c, &say, s)).collect())
        }
        "slang" => { let h = held(a[0].as_str().unwrap()); json!(slang::slang(&slang_state(&h), &a[1])) }
        "mince" => {
            let h = held(a[0].as_str().unwrap());
            let st = slang_state(&h);
            let tools = Tools::of(&st);
            let mut out = vec![];
            for i in a[1].as_array().unwrap() {
                let w = &h.entries[i.as_u64().unwrap() as usize];
                for s in a[2].as_array().unwrap() { out.push(slang::mince(&st, w, s, &tools).unwrap_or(Value::Null)); }
            }
            Value::Array(out)
        }
        _ => panic!("slang has no {}", f),
    })
}

fn pt_state(h: &Held) -> PtState<'_> { PtState { entries: &h.entries, romanisation: &h.rom } }

pub fn proto_texts(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "$state" => { keep_state(a); Value::Null }
        "$say" => { SAYS.with(|s| s.borrow_mut().insert(format!("proto:{}", a[0].as_str().unwrap()), a[1].clone())); Value::Null }
        "tables" => json!({"SHORT_TEXTS": pt::short_texts(), "LONG_TEXTS": pt::long_texts()}),
        "protoTexts" => {
            let pid = a[0].as_str().unwrap();
            let ph = held(pid);
            let rec = says(&format!("proto:{}", pid));
            let leaf_ids: Vec<(Value, Value)> = a[1].as_array().unwrap().iter().map(|l| (l["id"].clone(), l["name"].clone())).collect();
            let hs: Vec<Rc<Held>> = leaf_ids.iter().map(|(id, _)| held(id.as_str().unwrap())).collect();
            let leaves: Vec<Leaf> = leaf_ids.iter().zip(&hs).map(|((id, name), h)| Leaf { id: id.clone(), name: name.clone(), state: pt_state(h) }).collect();
            let none = json!({});
            let say = |who: Option<usize>, en: &str| {
                let id = match who { None => pid, Some(i) => leaf_ids[i].0.as_str().unwrap() };
                replay(rec.get(id).unwrap_or(&none), en)
            };
            let (short, long) = pt::proto_texts(&pt_state(&ph), &leaves, &say);
            let v = |x: Option<pt::ProtoText>| x.map_or(Value::Null, |t| { let c = json!(t.concepts); t.to_value(json!(format!("$state:{}", pid)), c) });
            json!({"short": v(short), "long": v(long)})
        }
        "fateOf" => {
            let (p, l) = (held(a[0].as_str().unwrap()), held(a[1].as_str().unwrap()));
            let (ps, ls) = (pt_state(&p), pt_state(&l));
            Value::Array(a[2].as_array().unwrap().iter().map(|i| pt::fate_of(&ps, &ls, &p.entries[i.as_u64().unwrap() as usize])).collect())
        }
        _ => panic!("proto-texts has no {}", f),
    })
}
