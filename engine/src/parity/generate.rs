//! Parity for js/engine/soundchange/generate.js and js/engine/lexicon/dialects.js
//! (scripts/engine-parity/export-generate.mjs). Each file starts with `$tables` (its phonemes, and its entries with
//! every phoneme as `{"$ph": i}`); `$state` registers a parent state (its entries as indices into the table); the
//! cases name states by index and rngs by their label.
use crate::js::{stringify, JsStr};
use crate::lexicon::dialects as DI;
use crate::phonology::phonotactics::PtView;
use crate::rng::{derive, Rng};
use crate::soundchange::generate as GE;
use crate::soundchange::rule::RuleCtx;
use crate::types::{Entry, Inventory, Paradigm, Ph, Phonotactics, Rule};
use indexmap::IndexMap;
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
    prev_rules: Vec<Rule>,
}
impl St {
    fn view(&self) -> GE::GenState<'_> {
        GE::GenState {
            lang_id: &self.lang_id, inventory: &self.inventory, phonotactics: self.phonotactics.as_ref(), pt: &self.pt, entries: &self.entries,
            paradigm: self.paradigm.as_ref(), categories: self.categories.as_ref(), syntax: self.syntax.as_ref(), prev_rules: &self.prev_rules,
        }
    }
}

#[derive(Default)]
struct Reg {
    phonemes: Vec<Value>,
    ph_index: HashMap<String, usize>,
    entries: Vec<Entry>,
    states: Vec<Rc<St>>,
    /// (state, seed, count) -> dialectChanges
    changes: HashMap<(usize, String, String), Rc<Result<Vec<DI::DialectChange>, String>>>,
}
thread_local! { static R: RefCell<Reg> = RefCell::new(Reg::default()); }

fn idx(v: &Value) -> usize { v.as_u64().expect("an index") as usize }

/// `{"$ph": i}` back to the phoneme, anywhere in a value.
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
fn from<T: serde::de::DeserializeOwned>(v: &Value) -> T { serde_json::from_value(v.clone()).unwrap_or_else(|e| panic!("{}: {}", e, &stringify(v).chars().take(300).collect::<String>())) }
fn nn(v: Option<&Value>) -> Option<&Value> { v.filter(|x| !x.is_null()) }

fn register(f: &str, a: &[Value]) -> Option<Value> {
    match f {
        "$tables" => R.with(|r| {
            let mut r = r.borrow_mut();
            let phs = a[0].as_array().expect("phonemes").clone();
            r.ph_index = phs.iter().enumerate().map(|(i, p)| (stringify(p), i)).collect();
            r.entries = a[1].as_array().expect("entries").iter().map(|e| from(&unpack(e, &phs))).collect();
            r.phonemes = phs;
        }),
        "$state" => R.with(|r| {
            let mut r = r.borrow_mut();
            assert_eq!(r.states.len(), idx(&a[0]));
            let o = unpack(&a[1], &r.phonemes);
            let ptv = o.get("phonotactics").cloned().unwrap_or(Value::Null);
            let paradigm_json = nn(o.get("paradigm")).cloned();
            let st = St {
                lang_id: o.get("langId").map_or_else(|| "undefined".into(), |v| v.js_str()),
                inventory: from(&o["inventory"]),
                phonotactics: nn(Some(&ptv)).map(from),
                pt: PtView::from_value(&ptv),
                entries: a[2].as_array().unwrap().iter().map(|i| r.entries[idx(i)].clone()).collect(),
                paradigm: paradigm_json.as_ref().map(from),
                categories: paradigm_json.as_ref().and_then(|p| nn(p.get("categories")).cloned()),
                syntax: nn(o.get("syntax")).cloned(),
                prev_rules: nn(o.get("changeSet")).and_then(|c| c.get("rules")).and_then(|r| r.as_array()).map(|rs| rs.iter().map(from).collect()).unwrap_or_default(),
            };
            r.states.push(Rc::new(st));
        }),
        _ => return None,
    }
    Some(Value::Null)
}

fn state(v: &Value) -> Rc<St> { R.with(|r| r.borrow().states[idx(v)].clone()) }
fn rng_of(label: &Value) -> Rng {
    match label {
        Value::Array(parts) => { let ps: Vec<String> = parts.iter().map(|p| p.js_str()).collect(); derive(&ps.iter().map(|s| s.as_str()).collect::<Vec<_>>()) }
        v => derive(&[v.as_str().expect("a label")]),
    }
}
fn to<T: serde::Serialize>(x: &T) -> Value { serde_json::to_value(x).expect("serialize") }
fn throw(e: String) -> Value { json!({ "$throw": e }) }
fn pack_form(form: &[Ph]) -> Value {
    R.with(|r| {
        let r = r.borrow();
        Value::Array(form.iter().map(|p| json!({ "$ph": r.ph_index[&stringify(&to(&**p))] })).collect())
    })
}

fn seq_opts(o: &Value) -> GE::SeqOpts {
    let num = |k: &str| nn(o.get(k)).map(|x| x.as_f64().unwrap_or(f64::NAN));
    GE::SeqOpts {
        id_prefix: nn(o.get("idPrefix")).map(|v| v.js_str()),
        edge_from: num("edgeFrom"),
        drift: nn(o.get("drift")).and_then(|d| d.as_object()).map(|m| m.iter().map(|(k, v)| (k.clone(), v.clone())).collect::<IndexMap<_, _>>()),
        consonant_target: num("consonantTarget"),
        vowel_target: num("vowelTarget"),
        open_syllables: crate::types::truthy(o.get("openSyllables")),
        closed_syllables: crate::types::truthy(o.get("closedSyllables")),
        typology_pull: num("typologyPull"),
    }
}

fn changes(a: &[Value]) -> Rc<Result<Vec<DI::DialectChange>, String>> {
    let key = (idx(&a[0]), a[1].js_str(), stringify(&a[2]));
    if let Some(c) = R.with(|r| r.borrow().changes.get(&key).cloned()) { return c; }
    let st = state(&a[0]);
    let c = Rc::new(DI::dialect_changes(&st.view(), a[1].as_str().unwrap(), a[2].as_f64().unwrap_or(8.0)));
    R.with(|r| r.borrow_mut().changes.insert(key, c.clone()));
    c
}
fn places(v: &Value) -> Vec<DI::Place> {
    v.as_array().unwrap().iter().map(|p| DI::Place { name: p["name"].clone(), lat: p["lat"].as_f64().unwrap_or(f64::NAN), lon: p["lon"].as_f64().unwrap_or(f64::NAN) }).collect()
}

pub fn eval(f: &str, a: &[Value]) -> Result<Value, String> {
    if let Some(v) = register(f, a) { return Ok(v); }
    Ok(match f {
        "generateChangeSet" => {
            let st = state(&a[1]);
            let edge = GE::Edge::from_value(&a[0]);
            let mut rng = rng_of(&a[2]);
            let cs = match GE::generate_change_set(&edge, &st.view(), &mut rng) { Ok(cs) => to(&cs), Err(e) => throw(e) };
            json!({ "cs": cs, "next": rng.next(), "mutated": false })
        }
        "candidateSequence" => {
            let st = state(&a[0]);
            let mut rng = rng_of(&a[1]);
            let out = match GE::candidate_sequence(&st.view(), &mut rng, &seq_opts(&a[2])) { Ok(r) => to(&r), Err(e) => throw(e) };
            json!({ "out": out, "next": rng.next() })
        }
        // `to`: "$undefined", or a number (null: NaN)
        "retime" => GE::retime(&a[0], a[1].as_f64().unwrap_or(f64::NAN), if a[2].as_str() == Some("$undefined") { None } else { Some(a[2].as_f64().unwrap_or(f64::NAN)) }),
        "rateWarning" => json!(GE::rate_warning(&a[0])),
        "EARTH_VOWELS" => GE::earth_vowels_value(),
        "dialectChanges" => match &*changes(a) { Ok(c) => to(c), Err(e) => throw(e.clone()) },
        "isoglosses" => {
            let c = changes(a);
            let Ok(c) = &*c else { return Err(c.as_ref().clone().unwrap_err()) };
            let (lines, ps) = DI::isoglosses(c, &places(&a[3]), a[4].as_str().unwrap());
            json!({ "lines": to(&lines), "places": to(&ps) })
        }
        "localForm" => {
            let c = changes(a);
            let Ok(c) = &*c else { return Err(c.as_ref().clone().unwrap_err()) };
            let (lines, _) = DI::isoglosses(c, &places(&a[3]), a[4].as_str().unwrap());
            let st = state(&a[0]);
            let phs = R.with(|r| r.borrow().phonemes.clone());
            let form: Vec<Ph> = from(&unpack(&a[5], &phs));
            let which: Vec<f64> = a[6].as_array().unwrap().iter().map(|x| x.as_f64().unwrap_or(f64::NAN)).collect();
            let c = &a[7];
            let ctx = RuleCtx {
                root_id: nn(c.get("rootId")).and_then(|v| v.as_str()),
                rank: nn(c.get("rank")).and_then(|v| v.as_f64()).unwrap_or(f64::NAN),
                domain: nn(c.get("domain")).and_then(|v| v.as_str()),
                pos: nn(c.get("pos")).and_then(|v| v.as_str()),
                diffusion_key: None,
            };
            let (f, ipa) = DI::local_form(&form, &lines, &which, &st.view(), &ctx)?;
            json!({ "form": pack_form(&f), "ipa": ipa })
        }
        _ => panic!("generate has no {}", f),
    })
}
