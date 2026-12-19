//! Parity for js/engine/lexicon/toponyms.js (scripts/engine-parity/export-toponyms.mjs), on recorded projects.
use super::projmock::{self, after, index_of, rng_of, Mock};
use crate::lexicon::names::NameStep;
use crate::lexicon::toponyms::*;
use serde_json::{json, Map, Value};

fn steps(s: &[NameStep]) -> Value { Value::Array(s.iter().map(|s| json!({ "stageId": s.stage_id, "from": s.from, "to": s.to })).collect()) }

fn opacity_out(o: &Opacity) -> Value {
    json!({ "reading": o.reading, "opaque": o.opaque, "elements": o.elements.iter().map(|f| json!({
        "gloss": f.gloss, "protoForm": f.proto_form, "modernReflex": f.modern_reflex, "recoverable": f.recoverable, "wordSurvives": f.word_survives,
        "modernWord": f.modern_word, "displacedBy": f.displaced_by, "displacedAt": f.displaced_at })).collect::<Vec<_>>(), "note": o.note })
}

fn name_out(n: &TopoName) -> Value {
    let mut st = Map::new();
    st.insert("ancestorId".into(), json!(n.ancestor_id));
    if let Some(a) = &n.ancestor_name { st.insert("ancestorName".into(), json!(a)); }
    st.insert("depth".into(), json!(n.depth));
    st.insert("note".into(), json!(n.note));
    let mut o = Map::new();
    o.insert("kind".into(), json!(n.kind));
    o.insert("stratum".into(), Value::Object(st));
    o.insert("coinedForm".into(), json!(n.coined_form));
    o.insert("coinedSpelling".into(), json!(n.coined_spelling));
    o.insert("coinedGloss".into(), json!(n.coined_gloss));
    o.insert("elements".into(), Value::Array(n.elements.iter().map(|e| json!({ "id": e.id, "gloss": e.gloss, "form": index_of(&e.form) })).collect()));
    o.insert("form".into(), index_of(&n.form));
    o.insert("ipa".into(), json!(n.ipa));
    o.insert("spelling".into(), json!(n.spelling));
    o.insert("steps".into(), steps(&n.steps));
    o.insert("opacity".into(), n.opacity.as_ref().map_or(Value::Null, opacity_out));
    Value::Object(o)
}

fn elements(v: &Value) -> Vec<Element> {
    v.as_array().unwrap().iter().map(|e| Element { id: e["id"].as_str().unwrap().into(), gloss: e["gloss"].as_str().unwrap().into(), form: projmock::form(&e["form"]) }).collect()
}

pub fn eval(f: &str, a: &[Value]) -> Result<Value, String> {
    let pid = |v: &Value| Mock { pid: v.as_u64().unwrap() as usize };
    Ok(match f {
        "$tables" => { projmock::load(a); Value::Null }
        "lineageOf" => Value::Array(lineage_of(&pid(&a[0]), a[1].as_str().unwrap()).iter().map(|n| json!(n.id)).collect()),
        "coinArchaicLayer" => {
            let mut rng = rng_of(&a[2]);
            let kinds: Option<Vec<String>> = a[3].get("kinds").and_then(|k| k.as_array()).map(|k| k.iter().map(|x| x.as_str().unwrap().to_string()).collect());
            let names = coin_archaic_layer(&pid(&a[0]), a[1].as_str().unwrap(), &mut rng, kinds.as_deref(), a[3].get("count").and_then(|c| c.as_f64()).unwrap_or(14.0))?;
            json!({ "names": names.iter().map(name_out).collect::<Vec<_>>(), "describe": names.iter().map(describe_name).collect::<Vec<_>>(),
                "layer": format_name_layer(&names), "after": after(&mut rng) })
        }
        "carryForward" => {
            let p = pid(&a[0]);
            let o = &a[4];
            let st = p.state_of_anc(a[2].as_str().unwrap());
            let pt = if o.get("phonotactics").is_some() { Some(&st.phonotactics) } else { None };
            let c = carry_forward(&p, &projmock::form(&a[1]), a[2].as_str().unwrap(), a[3].as_str().unwrap(), o["rootId"].as_str().unwrap(), pt, o["wear"].as_bool().unwrap())?;
            json!({ "form": index_of(&c.form), "ipa": c.ipa, "steps": steps(&c.steps) })
        }
        "analyseOpacity" => analyse_opacity(&pid(&a[0]), a[1]["ipa"].as_str().unwrap(), &elements(&a[1]["elements"]), a[2].as_str().unwrap(), a[3].as_str().unwrap())?
            .as_ref().map_or(Value::Null, opacity_out),
        "STRATA" => {
            let mut o = Map::new();
            for s in STRATA { o.insert(s.kind.into(), json!({ "depth": s.depth, "spread": s.spread, "note": s.note })); }
            Value::Object(o)
        }
        "formatNameLayer" => json!(format_name_layer(&[])),
        "describeOpaque" => { let n = topo_from(&a[0]); json!({ "describe": describe_name(&n), "layer": format_name_layer(&[n]) }) }
        _ => panic!("toponyms has no {}", f),
    })
}

trait AncState { fn state_of_anc(&self, id: &str) -> std::rc::Rc<crate::lexicon::names::NameState>; }
impl AncState for Mock {
    fn state_of_anc(&self, id: &str) -> std::rc::Rc<crate::lexicon::names::NameState> { crate::lexicon::names::Project::state_of(self, id).expect("ancestor state") }
}

/// A name rebuilt from the export's JSON (describeName and formatNameLayer only read these fields).
pub fn topo_from(n: &Value) -> TopoName {
    let o = &n["opacity"];
    let reading: &'static str = ["transparent", "the word died", "worn past recognition", "wholly opaque"].into_iter().find(|r| Some(*r) == o["reading"].as_str()).expect("reading");
    TopoName {
        kind: n["kind"].as_str().unwrap().into(), ancestor_id: String::new(), ancestor_name: n["stratum"]["ancestorName"].as_str().map(|s| s.to_string()), depth: 0.0, note: "",
        coined_form: n["coinedForm"].as_str().unwrap().into(), coined_spelling: String::new(), coined_gloss: n["coinedGloss"].as_str().unwrap().into(), elements: vec![],
        form: vec![], ipa: n["ipa"].as_str().unwrap().into(), spelling: n["spelling"].as_str().unwrap().into(), steps: vec![],
        opacity: Some(Opacity { reading, opaque: reading != "transparent", note: opacity_note(reading), elements: o["elements"].as_array().unwrap().iter().map(|e| Finding {
            gloss: e["gloss"].as_str().unwrap().into(), proto_form: e["protoForm"].as_str().unwrap().into(), modern_reflex: e["modernReflex"].as_str().unwrap().into(),
            recoverable: e["recoverable"].as_bool().unwrap(), word_survives: e["wordSurvives"].as_bool().unwrap(), modern_word: e["modernWord"].as_str().map(|s| s.to_string()),
            displaced_by: e["displacedBy"].clone(), displaced_at: e["displacedAt"].clone() }).collect() }),
    }
}
