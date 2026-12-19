//! A family project replayed from a parity export (scripts/engine-parity/projrec.mjs): the `$tables` case carries
//! the phoneme and rule tables, every state the JS saw (as `NameState`) and each project's answers to stateOf,
//! nodeOf, changeSetOf and lineageAtYear. A call the JS never made panics: the Rust walked somewhere the JS did not.
use crate::lexicon::names::{Edge, NameState, Node, Project};
use crate::phonology::phonotactics::PtView;
use crate::phonology::romanise::Romanisation;
use crate::types::{Entry, Ph, Phoneme, Rule};
use serde_json::{json, Value};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

#[derive(Default)]
pub struct Tables {
    pub phonemes: Vec<Ph>,
    pub index: HashMap<String, usize>,
    pub rules: Vec<Rule>,
    pub states: Vec<Rc<NameState>>,
    pub projects: Vec<Value>,
}

thread_local! { pub static T: RefCell<Tables> = RefCell::new(Tables::default()); }

/// Read the `$tables` case.
pub fn load(a: &[Value]) {
    let phonemes: Vec<Ph> = a[0].as_array().unwrap().iter().map(|p| Arc::new(serde_json::from_value::<Phoneme>(p.clone()).expect("phoneme"))).collect();
    let index = phonemes.iter().enumerate().map(|(i, p)| (crate::js::stringify_ser(&**p), i)).collect();
    let rules: Vec<Rule> = a[1].as_array().unwrap().iter().map(|r| serde_json::from_value(r.clone()).expect("rule")).collect();
    let form = |v: &Value| -> Value { Value::Array(v.as_array().unwrap().iter().map(|i| serde_json::to_value(&*phonemes[i.as_u64().unwrap() as usize]).unwrap()).collect()) };
    let raw: Vec<(NameState, Option<usize>)> = a[2].as_array().unwrap().iter().map(|s| {
        let entries: Vec<Entry> = s["entries"].as_array().unwrap().iter().map(|e| {
            let mut e = e.clone();
            if let Some(f) = e.get("form").filter(|f| f.is_array()).cloned() { e["form"] = form(&f); }
            serde_json::from_value(e.clone()).unwrap_or_else(|err| panic!("entry {}: {}", err, crate::js::stringify(&e).chars().take(200).collect::<String>()))
        }).collect();
        let st = NameState {
            lang_id: s["langId"].as_str().unwrap_or("").to_string(),
            node_name: s["nodeName"].as_str().map(|x| x.to_string()),
            entries,
            phonotactics: PtView::from_value(&s["phonotactics"]),
            romanisation: Romanisation::from_value(&s["romanisation"]).expect("romanisation"),
            spellings: s["spellings"].as_array().map(|a| a.iter().map(|p| (p[0].as_str().unwrap().to_string(), p[1].as_str().unwrap_or("").to_string())).collect()),
            inventory: serde_json::from_value(s["inventory"].clone()).expect("inventory"),
            syntax: s["syntax"].clone(),
            paradigm_type: s["paradigmType"].as_str().map(|x| x.to_string()),
            affixes: s["affixes"].as_array().cloned().unwrap_or_default(),
            change_set_rules: s["changeSetRules"].as_array().map(|l| l.iter().map(|i| rules[i.as_u64().unwrap() as usize].clone()).collect()),
            founding: None,
            form_ids: s["formIds"].as_array().map(|l| l.iter().map(|i| i.as_u64().unwrap() as usize).collect()),
        };
        (st, s["founding"].as_u64().map(|k| k as usize))
    }).collect();
    let plain: Vec<Rc<NameState>> = raw.iter().map(|(s, _)| Rc::new(s.clone())).collect();
    let states = raw.into_iter().map(|(mut s, f)| { s.founding = f.map(|k| plain[k].clone()); Rc::new(s) }).collect();
    T.with(|t| { *t.borrow_mut() = Tables { phonemes, index, rules, states, projects: a[3].as_array().unwrap().clone() }; });
}

pub fn state(k: usize) -> Rc<NameState> { T.with(|t| t.borrow().states[k].clone()) }
/// The key of a state the mock handed out (by identity; a founding state by its content's lang id and entries).
pub fn key_of(st: &Rc<NameState>) -> Value {
    T.with(|t| {
        let t = t.borrow();
        if let Some(i) = t.states.iter().position(|s| Rc::ptr_eq(s, st)) { return json!(i); }
        json!({ "unknown": st.lang_id })
    })
}
pub fn form(v: &Value) -> Vec<Ph> { T.with(|t| { let t = t.borrow(); v.as_array().expect("form").iter().map(|i| t.phonemes[i.as_u64().unwrap() as usize].clone()).collect() }) }
pub fn index_of(w: &[Ph]) -> Value {
    T.with(|t| { let t = t.borrow(); Value::Array(w.iter().map(|p| {
        let k = crate::js::stringify_ser(&**p);
        t.index.get(&k).map_or_else(|| json!({ "missing": k }), |i| json!(i))
    }).collect()) })
}
pub fn rules(v: &Value) -> Vec<Rule> { T.with(|t| { let t = t.borrow(); v.as_array().unwrap().iter().map(|i| t.rules[i.as_u64().unwrap() as usize].clone()).collect() }) }

/// One recorded project.
pub struct Mock { pub pid: usize }

impl Mock {
    fn answer(&self, table: &str, key: &str) -> Value {
        T.with(|t| {
            let t = t.borrow();
            let list = t.projects[self.pid][table].as_array().unwrap();
            list.iter().find(|p| p[0].as_str() == Some(key)).map(|p| p[1].clone())
                .unwrap_or_else(|| panic!("project {} was never asked {}({})", self.pid, table, key))
        })
    }
}

impl Project for Mock {
    fn state_of(&self, id: &str) -> Option<Rc<NameState>> { self.answer("stateOf", id).as_u64().map(|k| state(k as usize)) }
    fn node_of(&self, id: &str) -> Option<Node> {
        let n = self.answer("nodeOf", id);
        if n.is_null() { return None; }
        Some(Node { id: n["id"].as_str().unwrap().to_string(), parent_id: n["parentId"].as_str().map(|s| s.to_string()),
            born: n["born"].as_f64().unwrap_or(f64::NAN), name: n["name"].as_str().map(|s| s.to_string()) })
    }
    fn change_set_of(&self, id: &str) -> Option<Rc<Edge>> {
        let c = self.answer("changeSetOf", id);
        if c.is_null() { return None; }
        Some(Rc::new(Edge { child_id: c["childId"].as_str().unwrap_or("").to_string(), rules: rules(&c["rules"]) }))
    }
    fn has_lineage_at_year(&self) -> bool { true }
    fn lineage_at_year(&self, id: &str, year: f64) -> Option<Rc<NameState>> {
        self.answer("lineage", &format!("{}@{}", id, crate::js::num_to_string(year))).as_u64().map(|k| state(k as usize))
    }
}

/// The rng a case names: `derive(...parts)`.
pub fn rng_of(parts: &Value) -> crate::rng::Rng {
    let p: Vec<String> = parts.as_array().unwrap().iter().map(|v| crate::js::JsStr::js_str(v)).collect();
    crate::rng::derive(&p.iter().map(|s| s.as_str()).collect::<Vec<_>>())
}
/// What the rng gives next: `[gaussian(0, 1), next()]` (an extra or missing draw, or a stale spare, shows).
pub fn after(rng: &mut crate::rng::Rng) -> Value { json!([rng.gaussian(0.0, 1.0), rng.next()]) }
