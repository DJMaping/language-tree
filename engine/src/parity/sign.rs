//! Parity for js/engine/sign/*.js (scripts/engine-parity/export-signs.mjs). An rng is its derive label; a case that
//! takes one answers `{out, next}`, the stream's next draw after the call.
use crate::rng::{derive, Rng};
use crate::sign::{self, change, concepts, draw, fingerspell, generate, grammar, languages, lexicon, params};
use serde_json::{json, Map, Value};

fn s(v: &Value) -> &str { v.as_str().unwrap() }
fn n(v: &Value) -> f64 { v.as_f64().unwrap_or(f64::NAN) }
fn strs(v: &Value) -> Vec<String> { v.as_array().unwrap().iter().map(|x| sign::key_of(x)).collect() }
fn obj(v: &Value) -> Map<String, Value> { v.as_object().unwrap().clone() }
/// An argument the exporter wrote as null for undefined.
fn opt(v: Option<&Value>) -> Option<&Value> { v.filter(|x| !x.is_null()) }
fn with_rng(label: &Value, f: impl FnOnce(&mut Rng) -> Value) -> Value {
    let mut r = derive(&[s(label)]);
    let out = f(&mut r);
    json!({"out": out, "next": r.next()})
}

pub fn eval(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "tables" => {
            let d = sign::data();
            let mut o = Map::new();
            for k in ["HANDSHAPES", "UNMARKED", "LOCATIONS", "CENTRALISE", "MOVEMENTS", "CONTACTS", "DIRS", "SIZES", "BROWS", "HEADS", "MOUTHS", "MOTIVATION", "CONCEPTS"] { o.insert(k.into(), d[k].clone()); }
            o.insert("CONCEPT_KEYS".into(), json!(concepts::concept_keys()));
            o.insert("GENERATION".into(), json!(change::GENERATION));
            o.insert("DEFAULT_DIALS".into(), Value::Object(change::default_dials().clone()));
            o.insert("OPTIONS".into(), Value::Object(grammar::options().clone()));
            o.insert("SIGN_SOURCES".into(), generate::sign_sources().clone());
            o.insert("NATIONS".into(), json!(languages::nations()));
            o.insert("SPEC".into(), Value::Object(languages::spec().clone()));
            assert_eq!(json!(params::unmarked()), d["UNMARKED"]);
            Value::Object(o)
        }
        // params
        "handDistance" => { let ids = strs(&a[0]); json!(ids.iter().map(|x| ids.iter().map(|y| params::hand_distance(x, y)).collect::<Vec<_>>()).collect::<Vec<_>>()) }
        "nearestUnmarked" => json!(strs(&a[0]).iter().map(|x| params::nearest_unmarked(x)).collect::<Vec<_>>()),
        "nearestIn" => json!(params::nearest_in(s(&a[0]), &strs(&a[1]))),
        "blankForm" => params::blank_form(),
        "parseSpec" => params::parse_spec(s(&a[0])).to_value(),
        "battison" => {
            let mut f = a[0].clone();
            let faults = params::battison_faults(&f);
            params::repair_battison(&mut f);
            json!({"faults": faults, "repaired": f, "faultsAfter": params::battison_faults(&f)})
        }
        "notation" => json!(a[0].as_array().unwrap().iter().map(|f| json!({"ham": params::ham(f), "stokoe": params::stokoe(f), "describe": params::describe(f)})).collect::<Vec<_>>()),
        "formDifference" => {
            let b = a[0].as_array().unwrap();
            json!(b.iter().enumerate().map(|(i, f)| { let o = &b[(i * 7 + 3) % b.len()]; json!({"d": params::form_difference(f, o), "s": params::form_similarity(f, o), "self": params::form_similarity(f, f)}) }).collect::<Vec<_>>())
        }
        // lexicon
        "coinSign" => with_rng(&a[0], |r| {
            let o = &a[2];
            let inv = opt(o.get("inventory")).map(strs);
            lexicon::coin_sign(s(&a[1]), r, n(&o["year"]), s(&o["lang"]), opt(o.get("image")).map(n), opt(o.get("avoid")).map(n), inv.as_deref())
        }),
        "iconicity" => json!(a[0].as_array().unwrap().iter().map(lexicon::iconicity).collect::<Vec<_>>()),
        "inherit" => lexicon::inherit(&a[0], a[1].as_str()),
        "foundLexicon" => {
            let inv = opt(a.get(3)).map(strs);
            Value::Object(lexicon::found_lexicon(&concepts::concept_keys(), &a[0], s(&a[1]), n(&a[2]), inv.as_deref()))
        }
        // change
        "erodeSign" => with_rng(&a[0], |r| { let mut sg = a[1].clone(); change::erode_sign(&mut sg, n(&a[2]), r, &a[3], n(&a[4]), n(&a[5])); sg }),
        "evolveLexicon" => {
            let c = &a[3];
            let fq = c["freq"].clone();
            let freq_of = move |k: &str| fq[k].as_f64().unwrap_or(f64::NAN);
            let inv = opt(c.get("inventory")).map(strs);
            let ctx = change::Ctx { lang: s(&c["lang"]), seed: &c["seed"], dials: &c["dials"], freq_of: &freq_of, inventory: inv.as_deref() };
            Value::Object(change::evolve_lexicon(&obj(&a[0]), n(&a[1]), n(&a[2]), &ctx))
        }
        "borrowSigns" => { let o = &a[2]; Value::Object(change::borrow_signs(&obj(&a[0]), &obj(&a[1]), n(&o["rate"]), s(&o["from"]), &o["seed"], s(&o["lang"]))) }
        "initialiseSigns" => {
            let o = &a[1];
            let hands = o["hands"].clone();
            let lh = move |k: &str| hands.get(k).and_then(|v| v.as_str()).map(|v| v.to_string());
            Value::Object(change::initialise_signs(&obj(&a[0]), n(&o["rate"]), n(&o["year"]), &o["seed"], s(&o["lang"]), &lh))
        }
        // fingerspell
        "buildFingerspelling" => { let o = &a[0]; fingerspell::build_fingerspelling(s(&o["lang"]), &o["seed"], &o["script"], opt(o.get("handed")), opt(o.get("freq"))) }
        "letterHand" => json!(a[1].as_array().unwrap().iter().map(|k| fingerspell::letter_hand(opt(Some(&a[0])), k).unwrap_or(Value::Null)).collect::<Vec<_>>()),
        // grammar
        "freshGrammar" => grammar::fresh_grammar(s(&a[0]), &a[1], a[2].as_bool().unwrap_or(false)),
        "inheritGrammar" => grammar::inherit_grammar(&a[0], s(&a[1]), &a[2], n(&a[3])),
        "grammarTables" => {
            let gl: Map<String, Value> = concepts::concepts().iter().map(|c| (sign::key_of(&c["key"]), c["gloss"].clone())).collect();
            let mut gl2 = gl.clone();
            for (k, v) in [("I", "me (myself)"), ("dog", "hound (the beast) (x)"), ("see", ""), ("mother", "stra\u{df}e"), ("father", "\u{1c6}e")] { gl2.insert(k.into(), json!(v)); }
            json!({"ex": grammar::example_clauses(&a[0], &gl), "ex2": grammar::example_clauses(&a[0], &gl2), "cls": grammar::classifier_table(&a[0])})
        }
        // generate
        "buildSignLanguages" => generate::build_sign_languages(&a[0]),
        // draw
        "handSvg" => {
            let hs = opt(Some(&a[0]));
            let mut ori: Vec<Option<Value>> = params::dirs().keys().map(|k| Some(json!(k))).collect();
            ori.push(Some(Value::Null));
            ori.push(None);
            let mut out: Vec<String> = vec![];
            for pr in &ori { for fg in &ori { out.push(draw::hand_svg(hs, pr.as_ref(), fg.as_ref())); } }
            out.push(draw::hand_svg(hs, None, None));
            json!(out)
        }
        "draw" => json!(a[0].as_array().unwrap().iter().enumerate().map(|(i, f)| json!({"body": draw::body_svg(f), "sign": if i % 3 == 0 { draw::sign_svg(f, Some(&json!(140))) } else { draw::sign_svg(f, None) }})).collect::<Vec<_>>()),
        _ => panic!("sign has no {}", f),
    })
}
