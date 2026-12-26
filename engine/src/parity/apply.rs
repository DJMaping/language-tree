//! Parity for js/engine/soundchange/apply.js (scripts/engine-parity/export-apply.mjs). The export's first case,
//! `$tables`, carries the phoneme table (forms are indices into it) and the rule table (rules are indices).
use crate::js::JsStr;
use crate::phonology::phonotactics::PtView;
use crate::soundchange::apply::*;
use crate::types::{Entry, History, Inventory, Ph, Phoneme, Rule};
use crate::fx::IndexMap;
use serde_json::{json, Value};
use std::cell::RefCell;
use crate::fx::HashMap;
use std::sync::Arc;

#[derive(Default)]
struct Tables { phonemes: Vec<Ph>, phoneme_json: Vec<Value>, index: HashMap<String, usize>, rules: Vec<Rule> }

thread_local! { static T: RefCell<Tables> = RefCell::new(Tables::default()); }

fn form(v: &Value) -> Vec<Ph> {
    T.with(|t| { let t = t.borrow(); v.as_array().expect("form").iter().map(|i| t.phonemes[i.as_u64().unwrap() as usize].clone()).collect() })
}
fn form_json(v: &Value) -> Value {
    T.with(|t| { let t = t.borrow(); Value::Array(v.as_array().expect("form").iter().map(|i| t.phoneme_json[i.as_u64().unwrap() as usize].clone()).collect()) })
}
/// A form back as indices (a phoneme the table lacks is an error in the comparison, written as its JSON).
fn index_of(w: &[Ph]) -> Value {
    T.with(|t| { let t = t.borrow(); Value::Array(w.iter().map(|p| {
        let k = crate::js::stringify_ser(&**p);
        t.index.get(&k).map_or_else(|| json!({ "missing": k }), |i| json!(i))
    }).collect()) })
}
fn rules(v: &Value) -> Vec<Rule> {
    T.with(|t| { let t = t.borrow(); v.as_array().expect("rules").iter().map(|i| t.rules[i.as_u64().unwrap() as usize].clone()).collect() })
}

fn hist_out(h: &History, skip: usize) -> Value {
    let mut v = serde_json::to_value(h).expect("history");
    let steps: Vec<Value> = v["steps"].as_array().unwrap().iter().skip(skip).cloned().collect();
    v["steps"] = Value::Array(steps);
    v
}

fn stats_out(s: &LexStats) -> Value {
    json!({ "changed": s.changed, "unchanged": s.unchanged, "sites": s.sites,
        "byRule": s.by_rule.iter().map(|(k, v)| json!([k, v])).collect::<Vec<_>>() })
}

fn lex_out<E: LexEntry>(r: &EvolvedLexicon<E>, keys: impl Fn(&E) -> String, skip: &HashMap<String, usize>) -> Value {
    json!({
        "entries": r.entries.iter().map(|e| json!([index_of(e.form()), word_ipa(e), keys(e)])).collect::<Vec<_>>(),
        "histories": r.histories.iter().map(|(id, h)| json!([id, hist_out(h, skip.get(id).copied().unwrap_or(0))])).collect::<Vec<_>>(),
        "stats": stats_out(&r.stats),
    })
}
fn word_ipa<E: LexEntry>(e: &E) -> String { crate::features::word_to_ipa(e.form()) }

fn evolve_lexicon_case(a: &[Value]) -> Result<Value, String> {
    // entries back with their forms as phonemes
    let raw: Vec<Value> = a[0].as_array().unwrap().iter().map(|e| {
        let mut e = e.clone();
        if let Some(f) = e.get("form").filter(|f| f.is_array()).cloned() { e["form"] = form_json(&f); }
        e
    }).collect();
    let rs = rules(&a[1]);
    let o = &a[2];
    let pt = o.get("phonotactics").map(PtView::from_value);
    let stage = o.get("stageId").and_then(|s| s.as_str());
    let mut histories: IndexMap<String, History> = IndexMap::default();
    let mut skip: HashMap<String, usize> = HashMap::default();
    for h in o["histories"].as_array().unwrap() {
        let id = h[0].as_str().unwrap().to_string();
        let hist: History = serde_json::from_value(h[1].clone()).expect("history");
        skip.insert(id.clone(), hist.steps.len());
        histories.insert(id, hist);
    }
    let opts = LexOpts { phonotactics: pt.as_ref(), stage_id: stage, histories: Some(&histories) };
    let vals: Vec<ValEntry> = raw.iter().map(ValEntry::from_value).collect();
    let r = evolve_lexicon(&vals, &rs, &opts)?;
    let out = lex_out(&r, |e| e.obj.keys().cloned().collect::<Vec<_>>().join(","), &skip);
    // the typed path must agree wherever the entries read as Entry
    let typed: Result<Vec<Entry>, _> = raw.iter().map(|e| serde_json::from_value::<Entry>(e.clone())).collect();
    if let Ok(typed) = typed {
        let rt = evolve_lexicon(&typed, &rs, &opts)?;
        let key_of = |i: usize| out["entries"][i][2].clone();
        let mut ot = lex_out(&rt, |_| String::new(), &skip);
        for (i, e) in ot["entries"].as_array_mut().unwrap().iter_mut().enumerate() { e[2] = key_of(i); }
        if crate::js::stringify(&ot) != crate::js::stringify(&out) { return Ok(json!({ "typedDiffers": true })); }
    }
    Ok(out)
}

fn word_ctx_owned(c: &Value) -> (Option<PtView>, Option<History>) {
    (c.get("phonotactics").map(PtView::from_value), c.get("history").map(|h| serde_json::from_value(h.clone()).expect("history")))
}

fn word_ctx<'a>(c: &'a Value, pt: Option<&'a PtView>, h: Option<&'a History>) -> WordCtx<'a> {
    let s = |k: &str| c.get(k).and_then(|v| v.as_str());
    WordCtx {
        root_id: s("rootId"),
        rank: match c.get("rank") { None => f64::NAN, Some(Value::Null) => 0.0, Some(v) => v.as_f64().unwrap_or(f64::NAN) },
        domain: s("domain"), pos: s("pos"), phonotactics: pt, history: h, stage_id: s("stageId"),
        entered_at: c.get("enteredAt").filter(|v| !v.is_null()).map(|v| v.as_f64().unwrap_or_else(|| crate::js::str_to_num(&v.js_str()))),
        diffusion_key: s("diffusionKey"),
    }
}

pub fn eval(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "$tables" => {
            T.with(|t| {
                let mut t = t.borrow_mut();
                t.phoneme_json = a[0].as_array().unwrap().clone();
                t.phonemes = t.phoneme_json.iter().map(|p| Arc::new(serde_json::from_value::<Phoneme>(p.clone()).expect("phoneme"))).collect();
                t.index = t.phonemes.iter().enumerate().map(|(i, p)| (crate::js::stringify_ser(&**p), i)).collect();
                t.rules = a[1].as_array().unwrap().iter().map(|r| serde_json::from_value(r.clone()).expect("rule")).collect();
            });
            Value::Null
        }
        "evolveLexicon" => evolve_lexicon_case(a)?,
        "evolveWord" => {
            let (pt, h) = word_ctx_owned(&a[2]);
            let ctx = word_ctx(&a[2], pt.as_ref(), h.as_ref());
            let r = evolve_word(&form(&a[0]), &rules(&a[1]), &ctx)?;
            json!({ "segments": index_of(&r.segments), "ipa": r.ipa, "history": hist_out(&r.history, 0) })
        }
        "trace" => {
            let (pt, _) = word_ctx_owned(&a[2]);
            json!(trace(&form(&a[0]), &rules(&a[1]), &word_ctx(&a[2], pt.as_ref(), None))?)
        }
        "formatChangeLog" => {
            let by: Option<IndexMap<String, f64>> = a[1].as_array().map(|l| l.iter().map(|p| (p[0].as_str().unwrap().to_string(), p[1].as_f64().unwrap())).collect());
            let n = |k: &str| a[2].get(k).and_then(|v| v.as_f64());
            json!(format_change_log(&rules(&a[0]), by.as_ref(), n("from"), n("to"))?)
        }
        "inventoryFromLexicon" => {
            let forms: Vec<Vec<Ph>> = a[0].as_array().unwrap().iter().map(form).collect();
            serde_json::to_value(inventory_from_lexicon(forms.iter().map(|f| f.as_slice()))).unwrap()
        }
        "diffInventories" => {
            let inv = |v: &Value| -> Inventory { serde_json::from_value(v.clone()).expect("inventory") };
            let d = diff_inventories(&inv(&a[0]), &inv(&a[1]));
            json!({ "lost": d.lost, "gained": d.gained, "kept": d.kept })
        }
        _ => panic!("apply has no {}", f),
    })
}

