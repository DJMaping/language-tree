//! Parity for js/engine/lexicon/{naming,numbase,colour,replacement,colexify}.js and morphology/irregular.js
//! (scripts/engine-parity/export-replacement.mjs).
//!
//! Case 0 of each file is `$phonemes`; every `{"$ph": i}` refers to it. An rng is `{seedLabel}`, a stream
//! function `{$stream: prefix}`. A call that took an rng writes `{out, $after: [next draw]}`. A lexicon returned is
//! written against the input: `{"$in": i}` for an entry whose JSON text is input entry i's (the first such).
use crate::js::{self, JsStr};
use crate::lexicon::colour as co;
use crate::lexicon::naming as nm;
use crate::lexicon::numbase as nb;
use crate::lexicon::replacement as rp;
use crate::lexicon::colexify as cx;
use crate::morphology::irregular as ir;
use crate::types::Paradigm;
use crate::phonology::phonotactics::PtView;
use crate::rng::{derive, Rng};
use crate::types::{Entry, Ph, Phoneme};
use crate::fx::{IndexMap, IndexSet};
use serde_json::{json, Value};
use std::cell::RefCell;
use crate::fx::HashMap;
use std::sync::Arc;

thread_local! {
    static TABLE: RefCell<(Vec<Ph>, IndexMap<String, usize>)> = RefCell::new((vec![], IndexMap::default()));
    static MODELS: RefCell<HashMap<String, Arc<(Vec<Value>, Vec<Value>)>>> = RefCell::new(HashMap::default());
}

pub(crate) fn set_table(list: &Value) {
    TABLE.with(|t| {
        let mut t = t.borrow_mut();
        t.0 = list.as_array().unwrap().iter().map(|p| Arc::new(serde_json::from_value::<Phoneme>(p.clone()).expect("phoneme"))).collect();
        t.1 = list.as_array().unwrap().iter().enumerate().map(|(i, p)| (js::stringify(p), i)).collect();
    });
}
pub(crate) fn unpack(v: &Value) -> Value {
    match v {
        Value::Array(a) => Value::Array(a.iter().map(unpack).collect()),
        Value::Object(o) => {
            if o.len() == 1 { if let Some(i) = o.get("$ph").and_then(|i| i.as_u64()) { return TABLE.with(|t| serde_json::to_value(&*t.borrow().0[i as usize]).unwrap()); } }
            Value::Object(o.iter().map(|(k, v)| (k.clone(), unpack(v))).collect())
        }
        _ => v.clone(),
    }
}
fn is_ph(o: &serde_json::Map<String, Value>) -> bool {
    o.get("ipa").map_or(false, |x| x.is_string()) && matches!(o.get("type").and_then(|t| t.as_str()), Some("C") | Some("V")) && o.get("f").map_or(false, |f| f.is_object())
}
pub(crate) fn pack(v: Value) -> Value {
    match v {
        Value::Array(a) => Value::Array(a.into_iter().map(pack).collect()),
        Value::Object(o) => {
            if is_ph(&o) {
                let k = js::stringify(&Value::Object(o.clone()));
                if let Some(i) = TABLE.with(|t| t.borrow().1.get(&k).copied()) { return json!({"$ph": i}); }
                return Value::Object(o);
            }
            Value::Object(o.into_iter().map(|(k, v)| (k, pack(v))).collect())
        }
        _ => v,
    }
}
pub(crate) fn entries(v: &Value) -> Vec<Entry> {
    v.as_array().expect("entries").iter().map(|e| serde_json::from_value(e.clone()).unwrap_or_else(|x| panic!("entry {}: {}", x, js::stringify(e)))).collect()
}
pub(crate) fn ev(e: &Entry) -> Value { serde_json::to_value(e).unwrap() }
/// A lexicon against its input (unpacked JSON): `{"$in": i}` or the entry in full.
pub(crate) fn against(out: &[Entry], input: &[Entry]) -> Value {
    let mut idx: HashMap<String, usize> = HashMap::default();
    for (i, e) in input.iter().enumerate() { idx.entry(js::stringify(&ev(e))).or_insert(i); }
    Value::Array(out.iter().map(|e| { let v = ev(e); match idx.get(&js::stringify(&v)) { Some(&i) => json!({"$in": i}), None => v } }).collect())
}
pub(crate) fn rng_of(v: &Value) -> Rng { derive(&[v["seedLabel"].as_str().expect("seedLabel")]) }
pub(crate) fn stream_of(v: &Value) -> impl Fn(&str) -> Rng { let p = v["$stream"].as_str().expect("$stream").to_string(); move |k: &str| derive(&[p.as_str(), k]) }
pub(crate) fn with_after(out: Value, rngs: &mut [&mut Rng]) -> Value { json!({"out": out, "$after": rngs.iter_mut().map(|r| r.next()).collect::<Vec<_>>()}) }
pub(crate) fn opt_num(v: Option<&Value>) -> Option<f64> { v.filter(|x| !x.is_null()).map(|x| x.as_f64().unwrap_or(f64::NAN)) }
pub(crate) fn num_or(v: Option<&Value>, d: f64) -> f64 { opt_num(v).unwrap_or(d) }
pub(crate) fn exclude(v: Option<&Value>) -> IndexSet<String> { v.and_then(|x| x.as_array()).map(|a| a.iter().map(|x| x.js_str()).collect()).unwrap_or_default() }
pub(crate) fn pt(v: &Value) -> PtView { PtView::from_value(v) }

pub fn eval(module: &str, f: &str, a: &[Value]) -> Result<Value, String> {
    if f == "$phonemes" { set_table(&a[0]); return Ok(Value::Null); }
    let a: Vec<Value> = a.iter().map(unpack).collect();
    let out = match module {
        "naming" => naming(f, &a)?,
        "numbase" => numbase(f, &a)?,
        "colour" => colour(f, &a)?,
        "replacement" => replacement(f, &a)?,
        "colexify" => colexify(f, &a)?,
        "irregular" => irregular(f, &a)?,
        _ => return Err(format!("unknown module {}", module)),
    };
    Ok(pack(out))
}

fn naming(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "$model" => { MODELS.with(|m| m.borrow_mut().insert(a[0].js_str(), Arc::new((a[1].as_array().unwrap().clone(), a[2].as_array().unwrap().clone())))); Value::Null }
        "tables" => nm::tables_value(),
        "customsOf" => {
            let md = MODELS.with(|m| m.borrow().get(&a[0].js_str()).cloned()).expect("$model first");
            let model = nm::NamingModel::from_values(&md.0, md.1.clone());
            let seeds = a[1].as_object().unwrap().clone();
            let seed_of = move |id: &str| seeds.get(id).cloned().unwrap_or(Value::Null);
            let mode = a[2].js_str();
            let pf = move |id: &str| match mode.as_str() { "all" => true, "none" => false, _ => derive(&["pf", id]).bool(0.4) };
            let o = nm::CustomsOpts { seed_of: &seed_of, possessor_first: &pf, contact: a[3] == json!(true) };
            Value::Array(a[4].as_array().unwrap().iter().map(|c| {
                let (id, y) = (c[0].js_str(), c[1].as_f64().unwrap());
                match nm::customs_of(&model, &id, y, &o) { Some(c) => json!({"c": c.to_value(), "d": nm::describe_customs(&c)}), None => Value::Null }
            }).collect())
        }
        "describeCustoms" => json!(nm::describe_value(&a[0])),
        _ => return Err(format!("unknown fn {}", f)),
    })
}

fn numbase(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "consts" => json!({"EARTH_131A": nb::EARTH_131A.iter().map(|(k, v)| (k.to_string(), json!(v))).collect::<serde_json::Map<_, _>>(), "SHIFT": nb::SHIFT}),
        "familyBase" => json!(nb::family_base(&a[0].js_str())),
        "composeDigits" | "composeHundred" => {
            let roots = entries(&a[0]);
            let p = pt(&a[1]);
            let out = if f == "composeDigits" { nb::compose_digits(&roots, &p, &a[2].js_str()) } else { nb::compose_hundred(&roots, &p, &a[2].js_str()) };
            against(&out, &roots)
        }
        "numberBaseOf" => json!(nb::number_base_of(&entries(&a[0]))),
        "quinaryDigits" => json!(nb::quinary_digits(&entries(&a[0]))),
        "planBaseShift" => {
            let es = a[0].get("entries").map(entries).unwrap_or_default();
            let mut r = rng_of(&a[1]);
            let o = a.get(2).cloned().unwrap_or(json!({}));
            let opts = nb::ShiftOpts { from: num_or(o.get("from"), f64::NAN), to: opt_num(o.get("to")), rate: num_or(o.get("rate"), 1.0), wear: num_or(o.get("wear"), 0.0), exclude: exclude(o.get("exclude")) };
            let out = Value::Array(nb::plan_base_shift(&es, &mut r, &opts));
            with_after(out, &mut [&mut r])
        }
        _ => return Err(format!("unknown fn {}", f)),
    })
}

fn colour(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "consts" => {
            let derived: serde_json::Map<String, Value> = co::DERIVED.iter().map(|(k, d)| (k.to_string(), json!({"inside": d.inside.iter().map(|(c, p)| json!([c, p])).collect::<Vec<_>>(), "things": d.things, "attested": d.attested}))).collect();
            json!({"PRIMARY": co::PRIMARY, "SECONDARY": co::SECONDARY, "BASIC_COLOURS": co::BASIC_COLOURS, "DERIVED": derived, "GROWTH": co::GROWTH})
        }
        "colourTerms" => co::colour_terms(&entries(&a[0])).to_value(),
        "colourStageProto" => {
            let es = entries(&a[0]);
            let s = stream_of(&a[2]);
            against(&co::colour_stage_proto(&es, &pt(&a[1]), &s), &es)
        }
        "planColourGrowth" => {
            let es = a[0].get("entries").map(entries).unwrap_or_default();
            let s = stream_of(&a[1]);
            let o = a.get(2).cloned().unwrap_or(json!({}));
            let opts = co::GrowthOpts { from: num_or(o.get("from"), f64::NAN), to: opt_num(o.get("to")), rate: num_or(o.get("rate"), 1.0), exclude: exclude(o.get("exclude")) };
            Value::Array(co::plan_colour_growth(&es, &s, &opts))
        }
        "keepColoursOnStage" => Value::Array(co::keep_colours_on_stage(a[0].as_array().unwrap(), &entries(&a[1]))),
        _ => return Err(format!("unknown fn {}", f)),
    })
}

fn replacement(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "consts" => json!({"CORE_LOAN_CEILING": rp::CORE_LOAN_CEILING}),
        "replacementCount" => json!(rp::replacement_count(a[0].as_f64().unwrap_or(f64::NAN), a[1].as_f64().unwrap_or(f64::NAN), a.get(2).and_then(|x| x.as_f64()).unwrap_or(1.0))),
        "affixShapes" => {
            let es = entries(&a[0]);
            let refs: Vec<&Entry> = es.iter().collect();
            Value::Array(rp::affix_shapes(&refs).into_iter().map(|(k, s)| json!([k, s.to_value()])).collect())
        }
        "planReplacements" => {
            let es = a[0].get("entries").map(entries).unwrap_or_default();
            let mut r = rng_of(&a[1]);
            let o = a.get(2).cloned().unwrap_or(json!({}));
            let opts = rp::PlanOpts { from: num_or(o.get("from"), f64::NAN), to: opt_num(o.get("to")), rate: num_or(o.get("rate"), 1.0), count: opt_num(o.get("count")) };
            let out = Value::Array(rp::plan_replacements(&es, &mut r, &opts));
            with_after(out, &mut [&mut r])
        }
        "applyReplacements" => {
            let es = entries(&a[0]);
            let p = a.get(2).filter(|x| !x.is_null()).map(pt);
            against(&rp::apply_replacements(&es, a[1].as_array().unwrap(), p.as_ref())?, &es)
        }
        "formatReplacements" => json!(rp::format_replacements(a[0].as_array().unwrap(), &a.get(1).map(entries).unwrap_or_default())),
        _ => return Err(format!("unknown fn {}", f)),
    })
}

fn colexify(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "consts" => json!({"COLEXIFICATIONS": cx::colexifications_value(), "TRIPLES": cx::triples_value()}),
        "colexValues" => cx::colex_values(&entries(&a[0])),
        "colexifyProto" => {
            let es = entries(&a[0]);
            let mut r = rng_of(&a[1]);
            let sf = a.get(2).and_then(|o| o.get("streamFor")).map(stream_of);
            let out = cx::colexify_proto(&es, &mut r, sf.as_ref().map(|f| f as &dyn Fn(&str) -> Rng));
            with_after(against(&out, &es), &mut [&mut r])
        }
        "planColexification" => {
            let es = a[0].get("entries").map(entries).unwrap_or_default();
            let mut r = if a[1].is_object() { Some(rng_of(&a[1])) } else { None };
            let o = a.get(2).cloned().unwrap_or(json!({}));
            let rf = o.get("rngFor").map(stream_of);
            let opts = cx::PlanOpts { from: num_or(o.get("from"), f64::NAN), to: opt_num(o.get("to")), rate: num_or(o.get("rate"), 1.0), exclude: exclude(o.get("exclude")),
                wider: crate::types::truthy(o.get("wider")), rng_for: rf.as_ref().map(|f| f as &dyn Fn(&str) -> Rng) };
            let out = Value::Array(cx::plan_colexification(&es, r.as_mut(), &opts));
            match r.as_mut() { Some(r) => with_after(out, &mut [r]), None => out }
        }
        _ => return Err(format!("unknown fn {}", f)),
    })
}

fn paradigm_of(v: Option<&Value>) -> Option<Paradigm> { v.filter(|x| x.is_object()).map(|x| serde_json::from_value(x.clone()).expect("paradigm")) }
fn irregular(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "consts" => json!({"IRREGULAR_VERBS": ir::IRREGULAR_VERBS, "IRREGULAR_NOUNS": ir::IRREGULAR_NOUNS, "SUPPLETION_SOURCES": ir::sources_value()}),
        "markIrregulars" => { let es = entries(&a[0]); against(&ir::mark_irregulars(&es), &es) }
        "hasSuppletion" => json!(ir::has_suppletion(&entries(&a[0]), a.get(1).and_then(|k| k.as_str()))),
        "planSuppletion" => {
            let es = a[0].get("entries").map(entries).unwrap_or_default();
            let p = paradigm_of(a[0].get("paradigm"));
            let mut r = rng_of(&a[1]);
            let o = a.get(2).cloned().unwrap_or(json!({}));
            let opts = ir::PlanOpts { from: num_or(o.get("from"), f64::NAN), to: opt_num(o.get("to")), rate: num_or(o.get("rate"), 1.0) };
            let out = Value::Array(ir::plan_suppletion(&es, p.as_ref(), &mut r, &opts));
            with_after(out, &mut [&mut r])
        }
        "applySuppletion" => {
            let es = entries(&a[0]);
            let o = a.get(2).cloned().unwrap_or(json!({}));
            let p = paradigm_of(o.get("paradigm"));
            let t = o.get("phonotactics").filter(|x| x.is_object()).map(pt);
            let r = ir::apply_suppletion(&es, a[1].as_array().unwrap(), t.as_ref(), p.as_ref());
            json!({"entries": against(&r.entries, &es), "applied": r.applied, "changed": r.changed})
        }
        "renewIrregulars" => {
            let es = entries(&a[0]);
            let o = a.get(1).cloned().unwrap_or(json!({}));
            let p = paradigm_of(o.get("paradigm"));
            let t = o.get("phonotactics").filter(|x| x.is_object()).map(pt);
            let r = ir::renew_irregulars(&es, p.as_ref(), t.as_ref())?;
            json!({"entries": against(&r.entries, &es), "made": r.made, "dropped": r.dropped})
        }
        _ => return Err(format!("unknown fn {}", f)),
    })
}

// export/formats (export-formats.mjs): a state once (`$state`, then by index), each export of it as text
thread_local! { static FSTATES: RefCell<Vec<Arc<crate::export::formats::FState>>> = RefCell::new(vec![]); }
pub fn formats(f: &str, a: &[Value]) -> Result<Value, String> {
    use crate::export::formats as fm;
    if f == "$state" { FSTATES.with(|s| s.borrow_mut().push(Arc::new(fm::FState::from_value(a[1].clone())))); return Ok(Value::Null); }
    if f == "zip" {
        let files: Vec<(String, String)> = a[0].as_object().unwrap().iter().map(|(k, v)| (k.clone(), v.as_str().unwrap().to_string())).collect();
        return Ok(json!(hex(&fm::zip(&files))));
    }
    let st = FSTATES.with(|s| s.borrow()[a[0].as_u64().unwrap() as usize].clone());
    let o = a.get(1).cloned().unwrap_or(json!({}));
    Ok(match f {
        "lexiconCsv" => json!(fm::lexicon_csv(&st, crate::types::truthy(o.get("includeArchaic")))),
        "polyglotXml" => json!(fm::polyglot_xml(&st, o.get("name"))),
        "polyglotPgd" => json!(hex(&fm::polyglot_pgd(&st, o.get("name")))),
        // (as its lines, so a difference shows where it is)
        "grammarSketch" => json!(fm::grammar_sketch(&st, &fm::SketchOpts {
            name: o.get("name").cloned(),
            lineage: o.get("lineage").and_then(|l| l.as_array()).map(|l| l.iter().map(|x| x.js_str()).collect()),
            lexicon_limit: o.get("lexiconLimit").filter(|x| !x.is_null()).map(|x| x.as_f64().unwrap_or(f64::NAN)),
        }).split('\n').collect::<Vec<_>>()),
        "stageJson" => json!(fm::stage_json(&st)),
        _ => return Err(format!("unknown fn {}", f)),
    })
}
fn hex(b: &[u8]) -> String { b.iter().map(|x| format!("{:02x}", x)).collect() }
