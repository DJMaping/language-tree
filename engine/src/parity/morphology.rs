//! Parity for js/engine/morphology/{paradigm,articles,classifiers,erosion,type-measure}.js, syntax/drift.js and
//! text/sentence.js (scripts/engine-parity/export-morphology.mjs).
use super::pack::unpack;
use crate::morphology::paradigm as P;
use crate::phonology::phonotactics::PtView;
use crate::rng::Rng;
use crate::types::{Categories, Cell, Paradigm, Word};
use crate::fx::IndexMap;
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

// --- articles and classifiers ----------------------------------------------------------------------------------

use crate::morphology::{articles as A, classifiers as C};
use crate::types::Entry;
use std::borrow::Cow;

/// An output lexicon as the exporter writes it: a word of the input as its index there, a new one in full.
pub fn enc_entries(input: &[Entry], out: Option<&[Cow<Entry>]>) -> Value {
    match out {
        None => json!((0..input.len()).collect::<Vec<_>>()),
        Some(list) => Value::Array(list.iter().map(|e| match e {
            Cow::Borrowed(b) => json!(input.iter().position(|x| std::ptr::eq(x, *b)).expect("a borrowed entry of the input")),
            Cow::Owned(o) => to(o),
        }).collect()),
    }
}
fn optv(v: Option<&Value>) -> Option<&Value> { v.filter(|x| !x.is_null()) }
fn f64v(v: &Value) -> f64 { v.as_f64().unwrap_or(f64::NAN) }

pub fn articles(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "drawArticleSpec" => with_rng(a, |rng, a| A::draw_article_spec(rng, &a[0])),
        "weakened" => to(&A::weakened(&word(&a[0]).unwrap(), &pt_of(&a[1]))),
        "makeArticle" => { let src: Entry = from(&a[1]); to(&A::make_article(s(&a[0]), &src, &pt_of(&a[2]), a[3].clone())) }
        "buildArticleSystem" => {
            let es = unpack(&a[0]);
            let (out, system) = A::build_article_system(&es, optv(a.get(1)), &pt_of(&a[2]));
            json!({"entries": enc_entries(&es, Some(&out)), "system": system})
        }
        "planArticles" => {
            let es = unpack(&a[1]);
            let parts: Vec<&str> = a[5].as_array().unwrap().iter().map(|p| p.as_str().unwrap()).collect();
            let mut rng = crate::rng::derive(&parts);
            let to_ = optv(a.get(3)).map(f64v);
            let out = A::plan_articles(optv(a.first()), &es, &mut rng, f64v(&a[2]), to_, f64v(&a[4]));
            json!({"out": out, "after": rng.next()})
        }
        "applyArticles" => {
            let es = unpack(&a[0]);
            let events: Vec<Value> = a[1].as_array().cloned().unwrap_or_default();
            let r = A::apply_articles(&es, &events, &pt_of(&a[2]), optv(a.get(3)));
            let mut o = serde_json::Map::new();
            o.insert("entries".into(), enc_entries(&es, r.entries.as_deref()));
            o.insert("applied".into(), json!(r.applied));
            if let Some(m) = r.made { o.insert("made".into(), json!(m)); }
            o.insert("categories".into(), r.categories.unwrap_or(Value::Null));
            Value::Object(o)
        }
        "articleValues" => { let (d, i) = A::article_values(optv(a.first())); json!({"definite": d, "indefinite": i}) }
        "describeArticles" => json!(A::describe_articles(optv(a.first()))),
        _ => panic!("articles has no {}", f),
    })
}

pub fn classifiers(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "CLASSIFIER_CLASSES" => Value::Array(C::CLASSIFIER_CLASSES.iter().map(|(k, c)| json!([k, {"label": c.label, "sources": c.sources, "weight": c.weight, "attested": c.attested}])).collect()),
        "CLASSIFIER_LABELS" => Value::Array(C::CLASSIFIER_CLASSES.iter().map(|(k, c)| json!([k, c.label])).collect()),
        "CLASSIFIER_USE" => Value::Array(C::CLASSIFIER_USE.iter().map(|(k, v)| json!([k, v])).collect()),
        "CLASSIFIER_RATES" => Value::Array(C::CLASSIFIER_RATES.iter().map(|(k, v)| json!([k, v.iter().map(|(a, b)| json!([a, b])).collect::<Vec<_>>()])).collect()),
        "classifierCandidates" => {
            let es = unpack(&a[0]);
            let by = C::by_id(&es);
            let use_by = a[1].as_bool().unwrap();
            json!(es.iter().map(|e| C::classifier_candidates(Some(e), if use_by { Some(&by) } else { None }, 0)).collect::<Vec<_>>())
        }
        "classifierOf" => {
            let es = unpack(&a[0]);
            let by = C::by_id(&es);
            json!(es.iter().map(|e| C::classifier_of(Some(e), optv(a.get(1)), Some(&by))).collect::<Vec<_>>())
        }
        "classifierWord" => { let es = unpack(&a[0]); to(&C::classifier_word(&es, s(&a[1]))) }
        "makeClassifier" => { let src: Entry = from(&a[1]); to(&C::make_classifier(s(&a[0]), &src, &pt_of(&a[2]), a[3].as_bool().unwrap(), a[4].clone())) }
        "drawClassifierSpec" => with_rng(a, |rng, a| C::draw_classifier_spec(rng, s(&a[0]), a[1].as_str(), a[2].as_str())),
        "buildClassifierSystem" => with_rng(a, |rng, a| {
            let es = unpack(&a[0]);
            let (system, entries) = C::build_classifier_system(&es, optv(a.get(1)), &pt_of(&a[2]), rng, optv(a.get(3)), a[4].clone());
            json!({"system": system, "entries": entries.iter().map(to).collect::<Vec<_>>()})
        }),
        "planClassifiers" => {
            let es = unpack(&a[1]);
            let parts: Vec<&str> = a[7].as_array().unwrap().iter().map(|p| p.as_str().unwrap()).collect();
            let mut rng = crate::rng::derive(&parts);
            let out = C::plan_classifiers(optv(a.first()), &es, &mut rng, f64v(&a[2]), optv(a.get(3)).map(f64v), f64v(&a[4]), s(&a[5]), f64v(&a[6]));
            json!({"out": out, "after": rng.next()})
        }
        "formatClassifierChanges" => json!(C::format_classifier_changes(&a[0].as_array().cloned().unwrap_or_default())),
        "applyClassifiers" => {
            let es = unpack(&a[0]);
            let events: Vec<Value> = a[1].as_array().cloned().unwrap_or_default();
            let r = C::apply_classifiers(&es, &events, &pt_of(&a[2]), optv(a.get(3)));
            json!({"entries": enc_entries(&es, r.entries.as_deref()), "applied": r.applied, "categories": r.categories})
        }
        "describeClassifiers" => {
            let es: Option<Vec<Entry>> = optv(a.get(1)).map(unpack);
            let rom = optv(a.get(2)).and_then(crate::phonology::romanise::Romanisation::from_value);
            let spell = rom.as_ref().map(|r| move |w: &Entry| r.spell(&w.form));
            let sp: Option<&dyn Fn(&Entry) -> String> = spell.as_ref().map(|f| f as &dyn Fn(&Entry) -> String);
            json!(C::describe_classifiers(optv(a.first()), es.as_deref(), sp))
        }
        _ => panic!("classifiers has no {}", f),
    })
}

// --- erosion and type-measure ----------------------------------------------------------------------------------

use crate::morphology::{erosion as Er, type_measure as T};
use crate::types::{History, Syntax};

fn histories_of(v: &Value) -> IndexMap<String, History> {
    let pairs: Vec<(String, History)> = from(v);
    pairs.into_iter().collect()
}

pub fn erosion(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "findSyncretism" => { let p: Option<Paradigm> = opt(a.first()); json!(Er::find_syncretism(p.as_ref())) }
        "inflectionalSurvival" => { let p: Option<Paradigm> = opt(a.first()); json!(Er::inflectional_survival(p.as_ref())) }
        "attributeMerger" => json!(Er::attribute_merger(&histories_of(&a[0]), s(&a[1]), s(&a[2]))),
        "erosionReport" => {
            let p: Option<Paradigm> = opt(a.first());
            let pp: Option<Paradigm> = opt(a.get(2));
            Er::erosion_report(p.as_ref(), &histories_of(&a[1]), pp.as_ref())
        }
        "formatErosion" => json!(Er::format_erosion(&a[0])),
        "confirmAcrossClass" => {
            let es = unpack(&a[1]);
            let table = optv(a.get(2)).cloned();
            let size = a.get(3).and_then(|x| x.as_u64()).unwrap_or(8) as usize;
            let look = table.as_ref().map(|t| move |e: &Entry, _cls: &str, cell: &str| t.get(format!("{}|{}", e.id, cell)).and_then(|x| x.as_str()).map(|x| x.to_string()));
            let inflect: Option<&dyn Fn(&Entry, &str, &str) -> Option<String>> = look.as_ref().map(|f| f as &dyn Fn(&Entry, &str, &str) -> Option<String>);
            Er::confirm_across_class(&a[0], &es, inflect, size)
        }
        _ => panic!("erosion has no {}", f),
    })
}

pub fn type_measure(f: &str, a: &[Value]) -> Result<Value, String> {
    let p: Option<Paradigm> = opt(a.first());
    let es = unpack(&a[1]);
    let syn: Option<Syntax> = opt(a.get(2));
    let st = T::MState { paradigm: p.as_ref(), entries: &es, syntax: syn.as_ref() };
    Ok(match f {
        "subjectAgreement" => to(&T::subject_agreement(&st)),
        "verbSynthesis" => json!(T::verb_synthesis(&st)),
        "cumulativeExponence" => json!(T::cumulative_exponence(&st)),
        "morphologyChapters" => to(&T::morphology_chapters(&st)),
        "morphologyValue" => json!(T::morphology_value(&st)),
        _ => panic!("type-measure has no {}", f),
    })
}

// --- syntax/drift ----------------------------------------------------------------------------------------------

use crate::syntax::drift as Dr;

pub fn drift(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "coreCaseDistinctness" => { let p: Option<Paradigm> = opt(a.first()); to(&Dr::core_case_distinctness(p.as_ref())) }
        "arealOrderPressure" => to(&Dr::areal_order_pressure(optv(a.first()).and_then(|x| x.as_object()), optv(a.get(1)).and_then(|x| x.as_object()))),
        "contactWeight" => json!(Dr::contact_weight(&a[0], a.get(1).map_or(1.0, f64v))),
        "planSyntaxChange" => {
            let syntax = optv(a.first()).and_then(|x| x.as_object());
            let p: Option<Paradigm> = opt(a.get(1));
            let child: Option<Dr::CaseDistinctness> = opt(a.get(2));
            let parts: Vec<&str> = a[3].as_array().unwrap().iter().map(|p| p.as_str().unwrap()).collect();
            let mut rng = crate::rng::derive(&parts);
            let o = &a[4];
            let areal: Vec<Value> = o.get("areal").and_then(|x| x.as_array()).cloned().unwrap_or_default();
            let out = Dr::plan_syntax_change(syntax, p.as_ref(), child.as_ref(), &mut rng, o.get("from").map_or(f64::NAN, f64v),
                optv(o.get("to")).map(f64v), optv(o.get("rate")).map_or(1.0, f64v), &areal);
            json!({"out": out, "after": rng.next()})
        }
        "applySyntaxChanges" => to(&Dr::apply_syntax_changes(optv(a.first()).and_then(|x| x.as_object()), &a[1].as_array().cloned().unwrap_or_default())),
        "formatSyntaxChanges" => json!(Dr::format_syntax_changes(&a[0].as_array().cloned().unwrap_or_default())),
        _ => panic!("drift has no {}", f),
    })
}

// --- text/sentence ---------------------------------------------------------------------------------------------

use crate::phonology::romanise::Romanisation;
use crate::text::sentence as Se;
use crate::types::Inventory;

pub fn sentence(f: &str, a: &[Value]) -> Result<Value, String> {
    let rom_of = |v: Option<&Value>| v.and_then(Romanisation::from_value).unwrap_or(Romanisation { map: IndexMap::default(), tone_mark: vec![], scheme: "default".into() });
    Ok(match f {
        "SENTENCES" => Se::sentences(),
        "READER_ALPHABET" => json!(Se::READER_ALPHABET.chars().map(|c| c.to_string()).collect::<Vec<_>>()),
        "readerSafe" => json!(a[0].as_array().unwrap().iter().map(|x| Se::reader_safe(s(x))).collect::<Vec<_>>()),
        "inflect" => {
            let es = unpack(&a[0]);
            let p: Option<Paradigm> = opt(a.get(2));
            let pt = pt_of(&a[3]);
            let rom = rom_of(None);
            let st = Se::SState { paradigm: p.as_ref(), entries: &es, phonotactics: Some(&pt), romanisation: &rom, syntax: None };
            json!(a[1].as_array().unwrap().iter().map(|pair| {
                let k = pair[0].as_i64().unwrap();
                let e = if k >= 0 { es.get(k as usize) } else { None };
                Se::inflect(e, pair[1].as_str(), &st)
            }).collect::<Vec<_>>())
        }
        "renderAll" | "renderSentence" => {
            let es = unpack(&a[0]);
            let p: Option<Paradigm> = opt(a.get(1));
            let pt = pt_of(&a[2]);
            let rom = rom_of(optv(a.get(3)));
            let syn: Option<Syntax> = opt(a.get(4));
            let st = Se::SState { paradigm: p.as_ref(), entries: &es, phonotactics: Some(&pt), romanisation: &rom, syntax: syn.as_ref() };
            if f == "renderAll" {
                let os: Option<Syntax> = opt(a.get(6));
                json!(Se::render_all(&st, optv(a.get(5)).and_then(|o| o.as_str()), os.as_ref()))
            } else {
                Se::render_sentence(&st, &a[5], None, None)
            }
        }
        "describeLanguage" => {
            let inv: Inventory = from(&a[0]);
            let es = unpack(&a[2]);
            Value::String(Se::describe_language(&inv, &pt_of(&a[1]), &es, optv(a.get(3)).map(f64v)))
        }
        _ => panic!("sentence has no {}", f),
    })
}
