//! Parity for js/engine/lexicon/colonial.js (scripts/engine-parity/export-colonial.mjs). `$tables` holds the
//! phonemes; `$state` registers a state (its slim parts, its entries with every phoneme as `{"$ph": i}`, its
//! histories); the cases name states by index.
use crate::js::JsStr;
use crate::lexicon::colonial as CO;
use crate::phonology::phonotactics::PtView;
use crate::soundchange::generate::GenState;
use crate::types::{Entry, History, Inventory, Paradigm, Phonotactics, Rule};
use serde_json::{json, Value};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

struct St {
    lang_id: String,
    inventory: Inventory,
    phonotactics: Option<Phonotactics>,
    pt: PtView,
    entries: Vec<Entry>,
    paradigm: Option<Paradigm>,
    categories: Option<Value>,
    syntax: Option<Value>,
    rules: Vec<Rule>,
    histories: HashMap<String, History>,
}
impl St {
    fn view(&self) -> GenState<'_> {
        GenState {
            lang_id: &self.lang_id, inventory: &self.inventory, phonotactics: self.phonotactics.as_ref(), pt: &self.pt, entries: &self.entries,
            paradigm: self.paradigm.as_ref(), categories: self.categories.as_ref(), syntax: self.syntax.as_ref(), prev_rules: &self.rules,
        }
    }
}

#[derive(Default)]
struct Reg {
    phonemes: Vec<Value>,
    states: Vec<Rc<St>>,
}
thread_local! { static R: RefCell<Reg> = RefCell::new(Reg::default()); }

fn unpack(v: &Value, phs: &[Value]) -> Value {
    match v {
        Value::Array(a) => Value::Array(a.iter().map(|x| unpack(x, phs)).collect()),
        Value::Object(o) => {
            if o.len() == 1 { if let Some(i) = o.get("$ph").and_then(|i| i.as_u64()) { return phs[i as usize].clone(); } }
            Value::Object(o.iter().map(|(k, x)| (k.clone(), unpack(x, phs))).collect())
        }
        _ => v.clone(),
    }
}
fn from<T: serde::de::DeserializeOwned>(v: &Value) -> T { serde_json::from_value(v.clone()).unwrap_or_else(|e| panic!("{}: {}", e, &crate::js::stringify(v).chars().take(300).collect::<String>())) }
fn nn(v: Option<&Value>) -> Option<&Value> { v.filter(|x| !x.is_null()) }

fn state(v: &Value) -> Rc<St> { R.with(|r| r.borrow().states[v.as_u64().expect("a state index") as usize].clone()) }
fn colony(v: &Value) -> CO::Colony {
    CO::Colony { from: v["from"].as_f64().unwrap_or(f64::NAN), independence: nn(v.get("independence")).map(|x| x.as_f64().unwrap_or(f64::NAN)) }
}

pub fn eval(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "$tables" => { R.with(|r| r.borrow_mut().phonemes = a[0].as_array().expect("phonemes").clone()); Value::Null }
        "$state" => {
            R.with(|r| {
                let mut r = r.borrow_mut();
                assert_eq!(r.states.len() as u64, a[0].as_u64().unwrap());
                let o = unpack(&a[1], &r.phonemes);
                let ptv = o.get("phonotactics").cloned().unwrap_or(Value::Null);
                let paradigm_json = nn(o.get("paradigm")).cloned();
                let st = St {
                    lang_id: o.get("langId").map_or_else(|| "undefined".into(), |v| v.js_str()),
                    inventory: from(&o["inventory"]),
                    phonotactics: nn(Some(&ptv)).map(from),
                    pt: PtView::from_value(&ptv),
                    entries: unpack(&a[2], &r.phonemes).as_array().unwrap().iter().map(from).collect(),
                    paradigm: paradigm_json.as_ref().map(from),
                    categories: paradigm_json.as_ref().and_then(|p| nn(p.get("categories")).cloned()),
                    syntax: nn(o.get("syntax")).cloned(),
                    rules: nn(o.get("changeSet")).and_then(|c| c.get("rules")).and_then(|r| r.as_array()).map(|rs| rs.iter().map(from).collect()).unwrap_or_default(),
                    histories: a[3].as_array().unwrap().iter().map(|kv| (kv[0].as_str().unwrap().to_string(), from(&kv[1]))).collect(),
                };
                r.states.push(Rc::new(st));
            });
            Value::Null
        }
        "colonialVariety" => {
            let st = state(&a[0]);
            match CO::colonial_variety(&st.view(), &st.histories, &colony(&a[1]), a[2].as_str().unwrap()) { Ok((v, _)) => v, Err(e) => json!({ "$throw": e }) }
        }
        "colonialForm" => {
            let st = state(&a[0]);
            let (_, mut variety) = CO::colonial_variety(&st.view(), &st.histories, &colony(&a[1]), a[2].as_str().unwrap())?;
            if a[3].as_bool() == Some(true) {
                variety.lag = st.rules.iter().map(|r| CO::Lag { id: r.id.clone(), label: r.label.clone(), year: r.year, missed: true }).collect();
            }
            let mut out = Vec::new();
            for id in a[4].as_array().unwrap() {
                let id = id.as_str().unwrap();
                let e = st.entries.iter().find(|e| e.id == id).expect("an entry");
                let (form, ipa) = CO::colonial_form(e, st.histories.get(id), &variety, &st.view())?;
                out.push(json!({ "form": serde_json::to_value(&form).expect("serialize"), "ipa": ipa }));
            }
            Value::Array(out)
        }
        "tables" => json!({
            "COLONIAL_LAG": { "colony": CO::LAG_COLONY, "apart": CO::LAG_APART },
            "NEW_LAND_COMPOUNDS": CO::NEW_LAND_COMPOUNDS.iter().map(|(m, h, e)| json!([m, h, e])).collect::<Vec<_>>(),
            "NEW_LAND_TRANSFERS": CO::NEW_LAND_TRANSFERS.iter().map(|(g, e)| json!([g, e])).collect::<Vec<_>>(),
        }),
        _ => panic!("colonial has no {}", f),
    })
}
