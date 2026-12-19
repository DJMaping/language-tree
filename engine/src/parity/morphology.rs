//! Parity for js/engine/morphology/{paradigm,articles,classifiers,erosion,type-measure}.js, syntax/drift.js and
//! text/sentence.js (scripts/engine-parity/export-morphology.mjs).
use super::pack::unpack;
use crate::morphology::paradigm as P;
use crate::phonology::phonotactics::PtView;
use crate::rng::Rng;
use crate::types::{Categories, Cell, Paradigm, Word};
use indexmap::IndexMap;
use serde_json::{json, Value};

pub fn to<T: serde::Serialize>(x: &T) -> Value { serde_json::to_value(x).expect("serialize") }
pub fn from<T: serde::de::DeserializeOwned>(v: &Value) -> T { serde_json::from_value(v.clone()).unwrap_or_else(|e| panic!("read: {}", e)) }
pub fn opt<T: serde::de::DeserializeOwned>(v: Option<&Value>) -> Option<T> { v.filter(|x| !x.is_null()).map(from) }
pub fn word(v: &Value) -> Option<Word> { opt(Some(v)) }
pub fn s(v: &Value) -> &str { v.as_str().expect("a string") }

/// A runR case: the stream from the last argument's parts, and `{out, after}`.
pub fn with_rng(a: &[Value], f: impl FnOnce(&mut Rng, &[Value]) -> Value) -> Value {
    let parts: Vec<&str> = a[a.len() - 1].as_array().unwrap().iter().map(|p| p.as_str().unwrap()).collect();
    let mut rng = crate::rng::derive(&parts);
    let out = f(&mut rng, &a[..a.len() - 1]);
    json!({"out": out, "after": rng.next()})
}

pub fn pt_of(v: &Value) -> PtView { PtView::from_value(v) }

pub fn paradigm(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "MORPH_TYPES" => Value::Array(P::MORPH_TYPES.iter().map(|(k, t)| json!([k, {"label": t.label, "cases": t.cases, "numbers": t.numbers, "tenses": t.tenses, "note": t.note}])).collect()),
        "CASE_NOTES" => Value::Array(P::CASE_NOTES.iter().map(|(k, v)| json!([k, v])).collect()),
        "DEFAULT_MORPHOLOGY" => P::default_morphology(),
        "TRANSITIVE" => json!(P::TRANSITIVE),
        "resolveCategories" => to(&P::resolve_categories(&a[0])),
        "buildParadigms" => with_rng(a, |rng, a| {
            let es = unpack(&a[0]);
            let pt = pt_of(&a[1]["phonotactics"]);
            let pools: P::Pools = from(&a[2]);
            to(&P::build_paradigms(&es, &pt, &pools, rng, &a[3]))
        }),
        "makeEnding" => with_rng(a, |rng, a| {
            let pools: P::Pools = from(&a[0]);
            json!((0..30).map(|_| P::make_ending(&pools, rng, a[1].as_bool().unwrap())).collect::<Vec<_>>())
        }),
        "makePrefix" => with_rng(a, |rng, a| {
            let pools: P::Pools = from(&a[0]);
            json!((0..30).map(|_| P::make_prefix(&pools, rng)).collect::<Vec<_>>())
        }),
        "paradigmFromEntries" => {
            let es = unpack(&a[0]);
            let prev: Option<Paradigm> = opt(a.get(1));
            let cats: Option<Categories> = opt(a.get(2));
            to(&P::paradigm_from_entries(&es, prev.as_ref(), cats.as_ref()))
        }
        "splitAround" => to(&P::split_around(word(&a[0]).as_deref(), word(&a[1]).as_deref(), a[2].as_bool().unwrap())),
        "splitForm" => {
            let cells: Option<IndexMap<String, Cell>> = opt(a.get(1));
            to(&P::split_form(word(&a[0]).as_deref(), cells.as_ref(), s(&a[2])))
        }
        "paradigmSplit" => {
            let cells: Option<IndexMap<String, Cell>> = opt(a.first());
            to(&P::paradigm_split(cells.as_ref(), s(&a[1])))
        }
        "sharedSuffix" => json!(P::shared_suffix(&word(&a[0]).unwrap(), &word(&a[1]).unwrap())),
        "stemTail" => to(&P::stem_tail(&word(&a[0]).unwrap(), &word(&a[1]).unwrap())),
        "endingsOf" => { let p: Option<Paradigm> = opt(a.first()); to(&P::endings_of(p.as_ref(), s(&a[1]))) }
        "conflatedClasses" => { let p: Option<Paradigm> = opt(a.first()); to(&P::conflated_classes(p.as_ref())) }
        "formatParadigm" => { let p: Option<Paradigm> = opt(a.first()); json!(P::format_paradigm(p.as_ref(), s(&a[1]))) }
        "isIrregularClass" => json!(P::is_irregular_class(s(&a[0]))),
        "slotOf" => json!(P::slot_of(s(&a[0]))),
        "isMoodCell" => json!(P::is_mood_cell(s(&a[0]))),
        "isMoodCellEntry" | "isMoodWord" | "isParadigmEntry" => {
            let id = s(&a[0]["id"]);
            json!(match f { "isMoodCellEntry" => id.starts_with("para:") && P::is_mood_cell(id.split(':').nth(2).unwrap_or("undefined")),
                "isMoodWord" => id.starts_with("mood:") || id.starts_with("evid:"), _ => id.starts_with("para:") })
        }
        "parseCellId" => { let (c, l) = P::parse_cell_id(s(&a[0])); let mut o = serde_json::Map::new(); if let Some(c) = c { o.insert("cls".into(), json!(c)); } if let Some(l) = l { o.insert("cell".into(), json!(l)); } Value::Object(o) }
        "cellIdOf" => json!(P::cell_id_of(s(&a[0]), s(&a[1]))),
        _ => panic!("paradigm has no {}", f),
    })
}
