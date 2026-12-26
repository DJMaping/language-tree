//! Parity for js/engine/contact.js, lexicon/{modern,faith,species}.js and text/places.js
//! (scripts/engine-parity/export-contact.mjs).
//!
//! Case 0 of each file is `$phonemes` (`{"$ph": i}` refers to it). Entries come once each in `$entries` cases
//! (global indices), language states in `$state` cases (their entries as indices); an argument `{"$st": i, shape?}`
//! is that state with the borrower's word shape. An entry's `$same` gives, for each place in its form, the first
//! place holding the same phoneme object: those places share one `Arc` here, as contact.js counts sounds by object.
//! An rng is `{seedLabel}`, a stream function `{$stream}`; a call that took an rng writes `{out, $after}`.
use super::lexrep::{pack, rng_of, set_table, stream_of, unpack};
use crate::contact::{self as ct, CState, SelOpts, Shape};
use crate::js::JsStr;
use crate::lexicon::faith as fa;
use crate::lexicon::modern as mo;
use crate::lexicon::roots::Phonology;
use crate::lexicon::species as sp;
use crate::phonology::phonotactics::PtView;
use crate::rng::Rng;
use crate::text::places as pl;
use crate::types::{Entry, Inventory, Ph, Phoneme};
use crate::fx::{IndexMap, IndexSet};
use serde_json::{json, Value};
use std::cell::RefCell;
use crate::fx::HashMap;
use std::sync::Arc;

struct StData {
    entries: Vec<Arc<Entry>>,
    inventory: Inventory,
    pt: PtView,
    profile: Value,
    seg_map: IndexMap<String, String>,
}

thread_local! {
    static ENTRIES: RefCell<HashMap<usize, Arc<Entry>>> = RefCell::new(HashMap::default());
    static STATES: RefCell<HashMap<usize, Arc<StData>>> = RefCell::new(HashMap::default());
    static DOMESTICATION: RefCell<Value> = RefCell::new(Value::Null);
    static LASTNU: Value = serde_json::from_str(&std::fs::read_to_string("data/lastnu.json").expect("data/lastnu.json")).expect("lastnu JSON");
}

/// An entry from its JSON, the places `$same` names sharing one phoneme.
fn entry_of(v: &Value) -> Entry {
    let mut o = v.as_object().cloned().expect("entry");
    let same = o.shift_remove("$same");
    let mut e: Entry = serde_json::from_value(Value::Object(o)).unwrap_or_else(|x| panic!("entry: {}", x));
    if let Some(Value::Array(s)) = same {
        let form = e.form.clone();
        // the first place holding an object names itself, so one pass gives every later place that Arc
        e.form = s.iter().map(|k| form[k.as_u64().unwrap() as usize].clone()).collect();
    }
    e
}

fn seg_map(v: Option<&Value>) -> IndexMap<String, String> {
    v.and_then(|m| m.as_array()).map(|a| a.iter().map(|p| (p[0].js_str(), p[1].as_str().map(|s| s.to_string()).unwrap_or_default())).collect()).unwrap_or_default()
}
fn inventory(v: Option<&Value>) -> Inventory {
    match v {
        Some(x) if x.is_object() => serde_json::from_value(x.clone()).expect("inventory"),
        _ => Inventory { consonants: vec![], vowels: vec![], counts: None, rest: Default::default() },
    }
}

fn define_state(i: usize, v: &Value) {
    let entries: Vec<Arc<Entry>> = ENTRIES.with(|m| { let m = m.borrow(); v["entries"].as_array().unwrap().iter().map(|k| m[&(k.as_u64().unwrap() as usize)].clone()).collect() });
    let pt = match v.get("phonotactics") { Some(p) if p.is_object() => PtView::from_value(p), _ => PtView::default() };
    let st = StData { entries, inventory: inventory(v.get("inventory")), pt, profile: v.get("profile").cloned().unwrap_or(Value::Null),
        seg_map: seg_map(v.get("inventory").and_then(|i| i.get("segmentMap"))) };
    STATES.with(|s| s.borrow_mut().insert(i, Arc::new(st)));
}

fn state(v: &Value) -> Option<(Arc<StData>, Option<Shape>)> {
    let i = v.get("$st")?.as_u64()? as usize;
    let st = STATES.with(|s| s.borrow().get(&i).cloned()).expect("$state defined");
    Some((st, Shape::from_value(v.get("shape"))))
}
fn cstate<'a>(d: &'a StData, shape: Option<Shape>) -> CState<'a> {
    CState { entries: d.entries.iter().map(|e| &**e).collect(), inventory: &d.inventory, pt: d.pt.clone(), shape, later: vec![] }
}

fn ph(v: &Value) -> Ph { Arc::new(serde_json::from_value::<Phoneme>(v.clone()).expect("phoneme")) }
fn form(v: &Value) -> Vec<Ph> { v.as_array().map(|a| a.iter().map(ph).collect()).unwrap_or_default() }
fn ev(e: &Entry) -> Value { serde_json::to_value(e).unwrap() }
fn evs(es: &[Entry]) -> Value { Value::Array(es.iter().map(ev).collect()) }
fn opt_entry(e: Option<Entry>) -> Value { e.as_ref().map_or(Value::Null, ev) }
fn after(out: Value, r: &mut Rng) -> Value { json!({"out": out, "$after": [r.next()]}) }
fn num(v: Option<&Value>) -> f64 { match v { Some(Value::Number(n)) => n.as_f64().unwrap(), Some(Value::Null) => 0.0, Some(o) if o.get("$nan").is_some() => f64::NAN, _ => f64::NAN } }

pub fn eval(module: &str, f: &str, a: &[Value]) -> Result<Value, String> {
    if f == "$phonemes" { set_table(&a[0]); return Ok(Value::Null); }
    let a: Vec<Value> = a.iter().map(unpack).collect();
    match f {
        "$entries" => {
            let ix = a[0].as_array().unwrap();
            let es = a[1].as_array().unwrap();
            ENTRIES.with(|m| { let mut m = m.borrow_mut(); for (k, e) in ix.iter().zip(es) { m.insert(k.as_u64().unwrap() as usize, Arc::new(entry_of(e))); } });
            return Ok(Value::Null);
        }
        "$state" => { define_state(a[0].as_u64().unwrap() as usize, &a[1]); return Ok(Value::Null); }
        _ => {}
    }
    let out = match module {
        "contact" => contact(f, &a)?,
        "modern" => modern(f, &a)?,
        "faith" => faith(f, &a)?,
        "species" => species(f, &a)?,
        "places" => places(f, &a)?,
        _ => return Err(format!("unknown module {}", module)),
    };
    Ok(pack(out))
}

// ---------------------------------------------------------------------------------------------------------------

fn keep_of(v: Option<&Value>) -> Option<IndexSet<String>> { v.and_then(|k| k.as_array()).map(|a| a.iter().map(|x| x.js_str()).collect()) }

fn contact(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "consts" => json!({
            "BORROWABILITY": Value::Object(ct::BORROWABILITY.iter().map(|(k, v)| (k.to_string(), json!(v))).collect()),
            "LEXICAL_SCALE": ct::LEXICAL_SCALE,
            "CONTACT_KINDS": ct::contact_kinds_value(),
        }),
        "makeLoans" => {
            let (d, _) = state(&a[0]).expect("donor");
            let (r, sh) = state(&a[1]).expect("recipient");
            let (ds, rs) = (cstate(&d, Shape::from_value(a[0].get("shape"))), cstate(&r, sh));
            let mut rng = rng_of(&a[3]);
            let out = ct::make_loans(&ds, &rs, &a[2], &mut rng);
            after(evs(&out), &mut rng)
        }
        "adapt" => {
            let (r, sh) = state(&a[1]).expect("recipient");
            let keep = keep_of(a.get(2));
            Value::Array(ct::adapt(&form(&a[0]), &cstate(&r, sh), keep.as_ref()).iter().map(|p| serde_json::to_value(&**p).unwrap()).collect())
        }
        "adaptAll" => {
            let (r, sh) = state(&a[1]).expect("recipient");
            let rs = cstate(&r, sh);
            let keep = keep_of(a.get(2));
            Value::Array(a[0].as_array().unwrap().iter().map(|fm| serde_json::to_value(ct::adapt(&form(fm), &rs, keep.as_ref())).unwrap()).collect())
        }
        "nearest" => serde_json::to_value(&*ct::nearest(&ph(&a[0]), &inventory(a.get(1)))).unwrap(),
        "nearestAll" => {
            let inv = inventory(a.get(1));
            Value::Array(a[0].as_array().unwrap().iter().map(|p| serde_json::to_value(&*ct::nearest(&ph(p), &inv)).unwrap()).collect())
        }
        "arealFeatures" => {
            let (d, ds) = state(&a[0]).expect("donor");
            let (r, rs) = state(&a[1]).expect("recipient");
            Value::Array(ct::areal_features(&cstate(&d, ds), &cstate(&r, rs)))
        }
        "selectLoans" => {
            let (d, sh) = state(&a[0]).expect("donor");
            let ds = cstate(&d, sh);
            let kind = a[1].js_str();
            let mut rng = rng_of(&a[2]);
            let o = &a[6];
            let opts = SelOpts { wold: crate::types::truthy(o.get("wold")), stable: o.get("stable").filter(|s| crate::types::truthy(Some(s))).map(|s| s.js_str()) };
            let got = ct::select_loans(&ds, &kind, &mut rng, num(a.get(3)), num(a.get(4)), num(a.get(5)), &opts);
            let idx: Vec<Value> = got.iter().map(|e| json!(d.entries.iter().position(|x| std::ptr::eq(&**x, *e)).map_or(-1, |p| p as i64))).collect();
            after(Value::Array(idx), &mut rng)
        }
        "strata" => {
            let es: Vec<Entry> = a[0].as_array().unwrap().iter().map(entry_of).collect();
            let rules: Vec<Value> = a.get(1).and_then(|r| r.as_array()).cloned().unwrap_or_default();
            let out = ct::strata(&es, &rules);
            Value::Array(out.iter().map(|s| {
                let mut m = s.loan.clone();
                m.shift_remove("words");
                m.insert("rulesEscaped".into(), Value::Array(s.rules_escaped.iter().map(|r| (*r).clone()).collect()));
                m.insert("words".into(), Value::Array(s.words.iter().map(|w| json!(es.iter().position(|x| std::ptr::eq(x, *w)).unwrap())).collect()));
                Value::Object(m)
            }).collect())
        }
        _ => return Err(format!("unknown fn {}", f)),
    })
}

// ---------------------------------------------------------------------------------------------------------------

fn modern_row(g: &Value) -> &'static mo::Modern { mo::MODERN.iter().find(|m| Value::String(m.gloss.into()) == *g).expect("a MODERN gloss") }
fn lastnu_arg(v: Option<&Value>, f: impl FnOnce(Option<&Value>) -> Value) -> Value {
    match v { Some(x) if x.get("$lastnu").is_some() => LASTNU.with(|l| f(Some(l))), _ => f(None) }
}

fn modern(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "consts" => json!({"LASTNU_FROM": mo::LASTNU_FROM, "MODERN": mo::MODERN.iter().map(|m| m.to_value()).collect::<Vec<_>>(), "MODERN_PARTS": mo::modern_parts()}),
        "coinModern" | "internationalism" => {
            let m = modern_row(&a[0]);
            let (d, sh) = state(&a[1]).expect("state");
            let st = cstate(&d, sh);
            let born = a[2].get("born");
            let o = &a[3];
            let mut rng = rng_of(&o["rng"]);
            let open = num(o.get("open"));
            let res = lastnu_arg(o.get("lastnu"), |lastnu| {
                let r = if f == "coinModern" {
                    let co = mo::CoinOpts { open, lastnu, year: o.get("year").map(|y| num(Some(y))), is_origin: crate::types::truthy(o.get("isOrigin")) };
                    mo::coin_modern(m, &st, born, &mut rng, &co)
                } else {
                    let end = match o.get("end") { None => f64::NAN, e => num(e) };
                    mo::internationalism(m, &st, born, &mut rng, open, lastnu, end)
                };
                match r { Ok(e) => opt_entry(e), Err(msg) => json!({"$throw": msg}) }
            });
            if res.get("$throw").is_some() { return Ok(res); }
            after(res, &mut rng)
        }
        _ => return Err(format!("unknown fn {}", f)),
    })
}

fn faith(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "consts" => json!({"SACRED": fa::sacred_value(), "TRADE_SHARE": fa::TRADE_SHARE, "FAITH_WORDS": fa::FAITH_WORDS.iter().map(|(g, p, x)| json!([g, p, x])).collect::<Vec<_>>()}),
        "faithLoans" => {
            let sacred = state(&a[1]);
            let sacred_entries: Option<Vec<Entry>> = sacred.as_ref().map(|(d, _)| d.entries.iter().map(|e| (**e).clone()).collect());
            let (d, sh) = state(&a[2]).expect("state");
            let st = cstate(&d, sh);
            let s = stream_of(&a[4]);
            let share = match a.get(5) { None => 1.0, v => num(v) };
            evs(&fa::faith_loans(&a[0].js_str(), sacred_entries.as_deref(), &st, &a[3], &s, share))
        }
        _ => return Err(format!("unknown fn {}", f)),
    })
}

fn species(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "$domestication" => { DOMESTICATION.with(|d| *d.borrow_mut() = a[0].clone()); Value::Null }
        "speciesOfFamily" => {
            let dom = if a[0].as_str() == Some("$domestication") { DOMESTICATION.with(|d| d.borrow().clone()) } else { a[0].clone() };
            let dom = if dom.is_null() { None } else { Some(&dom) };
            sp::species_of_family(dom, a.get(1), a.get(2)).cloned().unwrap_or(Value::Null)
        }
        "speciesConcepts" => Value::Array(sp::species_concepts(a.first().filter(|x| !x.is_null()))),
        "coinSpecies" => {
            let (d, _) = state(&a[1]).expect("state");
            let phon = Phonology { inventory: &d.inventory, pt: &d.pt, profile: &d.profile, segment_map: &d.seg_map };
            let mut rng = rng_of(&a[2]);
            let out = sp::coin_species(&a[0], &phon, &mut rng, &a[3]);
            after(opt_entry(out), &mut rng)
        }
        "borrowSpecies" => {
            let donor = state(&a[1]);
            let donor_entries: Option<Vec<Entry>> = donor.as_ref().map(|(d, _)| d.entries.iter().map(|e| (**e).clone()).collect());
            let (d, sh) = state(&a[3]).expect("state");
            let st = cstate(&d, sh);
            let mut rng = rng_of(&a[4]);
            let out = sp::borrow_species(&a[0], donor_entries.as_deref(), &a[2], &st, &mut rng, &a[5]);
            after(opt_entry(out), &mut rng)
        }
        _ => return Err(format!("unknown fn {}", f)),
    })
}

// ---------------------------------------------------------------------------------------------------------------

fn names(v: &Value) -> Vec<String> { v.as_array().unwrap().iter().map(|x| x.js_str()).collect() }
fn opt_num(x: Option<f64>) -> Value { x.map_or(Value::Null, |v| json!(v)) }
fn model_with_pairs(m: &pl::Model) -> Value { pl::model_value(m) }
fn words_for(words: &Value) -> impl Fn(&str) -> Option<Vec<Ph>> + '_ {
    move |g: &str| words.get(g).map(|w| crate::features::parse_word(&w.js_str()).unwrap().into_iter().map(Arc::new).collect())
}

fn places(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "tables" => pl::tables_value(),
        "plainAll" => Value::Array(names(&a[0]).iter().map(|s| json!(pl::plain(s))).collect()),
        "nameWordsAll" => Value::Array(names(&a[0]).iter().map(|s| json!(pl::name_words(s))).collect()),
        "readerJson" => {
            let inv = inventory(a.get(2));
            let adj = if a[4].as_str() == Some("$nosyntax") { None } else { Some(&a[4]) };
            pl::reader_json(&a[0], &a[1], &inv, Some(&a[3]), adj).to_value()
        }
        "readerFrom" => {
            let r = pl::reader_from(&pl::ReaderJson::from_value(&a[0]));
            json!({
                "letters": r.letters.iter().map(|(k, v)| json!([k, v])).collect::<Vec<_>>(),
                "longest": r.longest,
                "byIpa": r.by_ipa.iter().map(|(k, v)| json!([k, serde_json::to_value(&**v).unwrap()])).collect::<Vec<_>>(),
                "inventory": {"consonants": serde_json::to_value(&r.inventory.consonants).unwrap(), "vowels": serde_json::to_value(&r.inventory.vowels).unwrap()},
            })
        }
        "readAll" => {
            let r = pl::reader_from(&pl::ReaderJson::from_value(&a[0]));
            let wf = words_for(&a[1]);
            let sounds = a.get(3).filter(|s| !s.is_null()).map(pl::model_from_json);
            Value::Array(names(&a[2]).iter().map(|n| {
                let x = pl::read_name(n, &r, Some(&wf));
                let breaks = pl::syllable_breaks(&x.parts, &r);
                let typ = sounds.as_ref().and_then(|m| pl::typicality(m, &x.parts)).map_or(Value::Null, |(bits, share)| json!({"bits": bits, "share": share}));
                json!({"x": x.to_value(), "breaks": breaks, "typ": typ})
            }).collect())
        }
        "readAllNoWords" => {
            let r = pl::reader_from(&pl::ReaderJson::from_value(&a[0]));
            Value::Array(names(&a[1]).iter().map(|n| pl::read_name(n, &r, None).to_value()).collect())
        }
        "readWordAll" => {
            let r = pl::reader_from(&pl::ReaderJson::from_value(&a[0]));
            Value::Array(names(&a[1]).iter().map(|w| { let (fm, fo) = pl::read_word(w, &r); json!({"form": serde_json::to_value(&fm).unwrap(), "foreign": fo}) }).collect())
        }
        "trigramModel" => {
            let m = pl::trigram_model(&names(&a[0]));
            json!({"model": model_with_pairs(&m), "json": pl::model_to_json(&m), "pairs": pl::pairs_json(&m)})
        }
        "soundModel" => {
            let forms: Vec<Vec<Ph>> = a[0].as_array().unwrap().iter().map(form).collect();
            let m = pl::sound_model(&forms);
            json!({"model": model_with_pairs(&m), "json": pl::model_to_json(&m)})
        }
        "bits" => {
            let m = pl::model_from_json(&a[0]);
            let pairs = pl::pairs_json(&m);
            Value::Array(names(&a[1]).iter().map(|n| json!([opt_num(pl::bits_per_letter(&m, n)), opt_num(pl::pair_bits(&pairs, n))])).collect())
        }
        "modelFromJson" => model_with_pairs(&pl::model_from_json(&a[0])),
        "wordsWithNames" => {
            let r = pl::reader_from(&pl::ReaderJson::from_value(&a[0]));
            Value::Array(pl::words_with_names(&r, a[1].as_array().unwrap()))
        }
        "pairBits" => Value::Array(names(&a[1]).iter().map(|n| opt_num(pl::pair_bits(&a[0], n))).collect()),
        _ => return Err(format!("unknown fn {}", f)),
    })
}

