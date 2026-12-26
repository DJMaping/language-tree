//! Parity for js/engine/lexicon/placenames.js (scripts/engine-parity/export-placenames.mjs): makePlaceNames on
//! recorded projects with recorded founders and a `taken` carried from case to case, namingHabit, englishName, and
//! NFKD over every code point.
use super::projmock::{self, after, rng_of, Mock};
use crate::lexicon::names::{Edge, NameState, Node, Project};
use crate::lexicon::placenames::*;
use crate::fx::IndexMap;
use serde_json::{json, Map, Value};
use std::cell::RefCell;
use std::rc::Rc;

thread_local! {
    static REAL: RefCell<Value> = RefCell::new(Value::Null);
    static TAKEN: RefCell<IndexMap<String, String>> = RefCell::new(IndexMap::default());
}

struct NoProject;
impl Project for NoProject {
    fn state_of(&self, _: &str) -> Option<Rc<NameState>> { None }
    fn node_of(&self, _: &str) -> Option<Node> { None }
    fn change_set_of(&self, _: &str) -> Option<Rc<Edge>> { None }
    fn has_lineage_at_year(&self) -> bool { false }
    fn lineage_at_year(&self, _: &str, _: f64) -> Option<Rc<NameState>> { None }
}

fn fmap(m: &IndexMap<String, f64>) -> Value { Value::Object(m.iter().map(|(k, v)| (k.clone(), json!(v))).collect()) }

fn habit_out(h: &Habit) -> Value {
    json!({
        "traditions": h.traditions.iter().map(|(n, s)| json!({ "name": n, "share": s })).collect::<Vec<_>>(),
        "bands": Value::Object(h.bands.iter().map(|(b, x)| (b.to_string(), json!({ "shapes": fmap(&x.shapes), "twoWords": x.two_words }))).collect()),
        "curve": h.curve, "heads": fmap(&h.heads),
        "modsOf": Value::Object(h.mods_of.iter().map(|(k, m)| (k.clone(), fmap(m))).collect()),
        "quals": fmap(&h.quals), "repeats": h.repeats,
    })
}

fn place_out(p: &Place) -> Value {
    let mut o = Map::new();
    let mut put = |k: &str, v: Value| { o.insert(k.into(), v); };
    put("rank", json!(p.rank));
    put("name", json!(p.name));
    if p.from.is_some() { put("english", json!(p.english)); }
    put("ipa", json!(p.ipa));
    put("coinedIn", json!(p.coined_in));
    put("coinedDepth", json!(p.coined_depth));
    put("coinedSpelling", json!(p.coined_spelling));
    put("worn", json!(p.worn));
    put("readable", json!(p.readable));
    if let Some(a) = &p.also_in { put("alsoIn", json!(a)); }
    if p.from.is_none() { put("english", json!(p.english)); }
    put("meaning", json!(p.meaning));
    put("shape", json!(p.shape));
    if let Some(h) = &p.head { put("head", json!(h)); }
    put("mod", json!(p.mod_));
    put("like", json!(p.like));
    if let Some(f) = &p.founder { put("founder", json!(f)); }
    if let Some(r) = &p.river { put("river", json!(r)); }
    if let Some(s) = p.same_as { put("sameAs", json!(s)); }
    if let Some(x) = p.of { put("of", json!(x)); }
    if let Some(f) = &p.from { put("from", json!({ "nation": f.nation, "name": f.name, "canon": f.canon })); }
    Value::Object(o)
}

pub fn eval(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "$real" => {
            REAL.with(|r| *r.borrow_mut() = a[0].clone());
            TAKEN.with(|t| *t.borrow_mut() = a[1].as_array().unwrap().iter().map(|p| (p[0].as_str().unwrap().to_string(), p[1].as_str().unwrap().to_string())).collect());
            Value::Null
        }
        "$tables" => { projmock::load(a); Value::Null }
        "namingHabit" => {
            let st = projmock::state(a[0].as_u64().unwrap() as usize);
            let mut rng = rng_of(&a[1]);
            let h = REAL.with(|r| naming_habit(&r.borrow(), &st, &mut rng, a[2].as_str()));
            json!({ "habit": habit_out(&h), "after": after(&mut rng) })
        }
        "englishName" => Value::Array(a[0].as_array().unwrap().iter().map(|s| json!(english_name(s.as_str().unwrap()))).collect()),
        "makePlaceNames" => {
            let o = &a[3];
            let lang = a[1].as_str().unwrap();
            let mut rng = rng_of(&a[2]);
            let founders: Option<Vec<(usize, Vec<Founder>)>> = o["founders"].as_array().map(|l| l.iter().map(|p| {
                (p[0].as_u64().unwrap() as usize, p[1].as_array().unwrap().iter().map(|f| Founder {
                    form: projmock::form(&f["form"]), form_id: FormId::Rec(f["formId"].as_u64().unwrap() as usize), spelling: f["spelling"].as_str().unwrap_or("").to_string(),
                    family: if f["family"].is_null() { None } else { Some((f["family"]["spelling"].as_str().unwrap_or("").to_string(), f["family"]["ipa"].as_str().unwrap_or("").to_string())) },
                }).collect())
            }).collect());
            let founders_at = |st: &Rc<NameState>| -> Vec<Founder> {
                let k = projmock::key_of(st).as_u64().expect("a recorded state") as usize;
                founders.as_ref().unwrap().iter().find(|(s, _)| *s == k).unwrap_or_else(|| panic!("no founders recorded for state {}", k)).1.clone()
            };
            let real = REAL.with(|r| r.borrow().clone());
            let mock;
            let none = NoProject;
            let project: &dyn Project = match a[0].as_u64() { Some(p) => { mock = Mock { pid: p as usize }; &mock } None => &none };
            let mut taken = TAKEN.with(|t| t.borrow().clone());
            let before = taken.len();
            let res = make_place_names(project, lang, &mut rng, PlaceOpts {
                count: o["count"].as_f64().unwrap_or(500.0), real: Some(&real), taken: &mut taken, country: o["country"].as_str(),
                founders_at: if founders.is_some() { Some(&founders_at) } else { None },
                transfers: if o["transfers"].is_null() { None } else { Some(&o["transfers"]) }, named_like: o["namedLike"].as_str(),
            });
            let added: Vec<Value> = taken.iter().skip(before).map(|(k, v)| json!([k, v])).collect();
            if !o["reset"].as_bool().unwrap_or(false) { TAKEN.with(|t| *t.borrow_mut() = taken); }
            match res {
                Err(e) => json!({ "$throw": e }),
                Ok(r) => json!({
                    "habit": r.habit.as_ref().map_or(Value::Null, |(t, rep)| json!({ "traditions": t.iter().map(|(n, s)| json!({ "name": n, "share": s })).collect::<Vec<_>>(), "repeats": rep })),
                    "rivers": r.rivers.iter().map(|x| json!({ "name": x.name, "english": x.english, "ipa": x.ipa, "meaning": x.meaning, "coinedIn": x.coined_in, "coinedSpelling": x.coined_spelling })).collect::<Vec<_>>(),
                    "names": r.names.iter().map(place_out).collect::<Vec<_>>(),
                    "added": added, "after": after(&mut rng),
                }),
            }
        }
        "nfkd" => {
            let mut out = Vec::new();
            for cp in 0..=0x10ffffu32 {
                let Some(c) = char::from_u32(cp) else { continue };
                let s = c.to_string();
                let n = crate::unicode::nfkd(&s);
                if n != s { out.push(json!([cp, n])); }
            }
            Value::Array(out)
        }
        "englishLetter" => {
            let mut out = Vec::new();
            for cp in 0..=0x10ffffu32 {
                let Some(c) = char::from_u32(cp) else { continue };
                let w = english_word(&c.to_string());
                if w != if c.is_ascii_lowercase() { c.to_string() } else { String::new() } { out.push(json!([cp, w])); }
            }
            Value::Array(out)
        }
        _ => panic!("placenames has no {}", f),
    })
}
