//! Parity for js/engine/lexicon/names.js (scripts/engine-parity/export-names.mjs), on recorded projects (projmock).
use super::projmock::{self, after, index_of, key_of, rng_of, Mock};
use crate::lexicon::names::*;
use serde_json::{json, Map, Value};

pub fn name_out(n: &Name) -> Value {
    json!({ "form": index_of(&n.form), "ipa": n.ipa, "spelling": n.spelling, "gloss": n.gloss, "etymology": n.etymology, "parts": n.parts, "kind": n.kind })
}

fn steps_out(s: &[NameStep]) -> Value { Value::Array(s.iter().map(|s| json!({ "stageId": s.stage_id, "from": s.from, "to": s.to })).collect()) }

pub fn score_out(s: &NameScore) -> Map<String, Value> {
    let v = if !s.full {
        json!({ "score": 0, "unreadable": s.unreadable, "segments": [], "ipa": "", "reasons": s.reasons })
    } else {
        json!({ "score": s.score, "typicality": s.typicality, "coverage": s.coverage, "illegal": s.illegal, "segments": index_of(&s.segments),
            "ipa": s.ipa, "unreadable": s.unreadable, "syllables": s.syllables, "reasons": s.reasons })
    };
    v.as_object().unwrap().clone()
}

fn s<'a>(v: &'a Value, k: &str) -> Option<&'a str> { v.get(k).and_then(|x| x.as_str()) }

pub fn eval(f: &str, a: &[Value]) -> Result<Value, String> {
    let pid = |v: &Value| Mock { pid: v.as_u64().unwrap() as usize };
    Ok(match f {
        "$tables" => { projmock::load(a); Value::Null }
        "pathChangeSets" => {
            let p = pid(&a[0]);
            Value::Array(path_change_sets(&p, a[1].as_str().unwrap(), a[2].as_str().unwrap()).iter()
                .map(|cs| json!([cs.child_id, cs.rules.iter().map(|r| r.id.clone()).collect::<Vec<_>>()])).collect())
        }
        "coiningState" => coining_state(&pid(&a[0]), a[1].as_str().unwrap(), a[2].as_str().unwrap()).map_or(Value::Null, |st| key_of(&st)),
        "generateName" => {
            let st = projmock::state(a[0].as_u64().unwrap() as usize);
            let mut rng = rng_of(&a[1]);
            let n = generate_name(&st, &mut rng, s(&a[2], "kind"), s(&a[2], "order"));
            json!({ "name": n.as_ref().map_or(Value::Null, name_out), "after": after(&mut rng) })
        }
        "generateNames" => {
            let st = projmock::state(a[0].as_u64().unwrap() as usize);
            let mut rng = rng_of(&a[1]);
            let ns = generate_names(&st, &mut rng, a[2].get("count").and_then(|c| c.as_f64()).unwrap_or(20.0), s(&a[2], "kind"), s(&a[2], "order"));
            json!({ "names": ns.iter().map(name_out).collect::<Vec<_>>(), "after": after(&mut rng) })
        }
        "coinAt" => {
            let mut rng = rng_of(&a[3]);
            let c = coin_at(&pid(&a[0]), a[1].as_str().unwrap(), a[2].as_str().unwrap(), &mut rng, s(&a[4], "kind"), s(&a[4], "order"))?;
            let name = c.map_or(Value::Null, |c| {
                let mut o = name_out(&c.coined).as_object().unwrap().clone();
                o.insert("form".into(), index_of(&c.form));
                o.insert("ipa".into(), json!(c.ipa));
                o.insert("spelling".into(), json!(c.spelling));
                o.insert("coinedIn".into(), json!(c.coined_in));
                o.insert("coinedForm".into(), json!(c.coined.ipa));
                o.insert("coinedSpelling".into(), json!(c.coined.spelling));
                o.insert("steps".into(), steps_out(&c.steps));
                o.insert("opaque".into(), json!(c.opaque));
                Value::Object(o)
            });
            json!({ "name": name, "after": after(&mut rng) })
        }
        "wearName" => Value::Array(a[0].as_array().unwrap().iter().map(|w| index_of(&wear_name(&projmock::form(w)))).collect()),
        "scoreName" => Value::Object(score_out(&score_name(a[0].as_str().unwrap(), &projmock::state(a[1].as_u64().unwrap() as usize)))),
        "identifyLanguage" => {
            let ids: Vec<String> = a[2].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect();
            let (ranked, verdict) = identify_language(a[0].as_str().unwrap(), &pid(&a[1]), &ids);
            json!({ "ranked": ranked.iter().map(|r| {
                let mut o = Map::new();
                o.insert("langId".into(), json!(r.lang_id));
                o.insert("name".into(), json!(r.name));
                o.extend(score_out(&r.score));
                Value::Object(o)
            }).collect::<Vec<_>>(), "verdict": verdict })
        }
        "NAME_SOURCES" => name_sources_value(),
        _ => panic!("names has no {}", f),
    })
}
