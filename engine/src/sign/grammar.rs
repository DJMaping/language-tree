//! js/engine/sign/grammar.js: a sign language's grammar in outline, drawn fresh or inherited with drift.
use super::params::handshapes;
use super::{js_eq, sv, tpl};
use crate::js::JsStr;
use crate::jsmath;
use regex::Regex;
use serde_json::{json, Map, Value};
use std::sync::OnceLock;

/// `OPTIONS`
pub fn options() -> &'static Map<String, Value> { super::table("OPTIONS") }
fn classes() -> &'static Map<String, Value> { super::table("CLASSES") }
fn opts(k: &str) -> &'static Vec<Value> { options()[k].as_array().unwrap() }

/// `freshGrammar(lang, seed, {village})`
pub fn fresh_grammar(lang: &str, seed: &dyn JsStr, village: bool) -> Value {
    let mut rng = crate::derive!(seed.js_str(), "sign", lang, "grammar");
    let mut g = Map::new();
    let order = if village { json!("SOV") } else { rng.pick_weighted(opts("order"), |o| if o.as_str() == Some("SOV") { 0.55 } else { 0.45 }).unwrap().clone() };
    g.insert("order".into(), order);
    let agreement = if village { json!("none") } else {
        rng.pick_weighted(opts("agreement"), |a| match a.as_str() { Some("full") => 0.5, Some("partial") => 0.35, _ => 0.15 }).unwrap().clone()
    };
    g.insert("agreement".into(), agreement);
    for k in ["timeline", "whPosition", "negation", "plural", "numbers", "topic"] {
        g.insert(k.into(), rng.pick(opts(k)).cloned().unwrap_or(Value::Null));
    }
    let cls: Map<String, Value> = classes().iter().map(|(k, v)| (k.clone(), rng.pick(v.as_array().unwrap()).cloned().unwrap_or(Value::Null))).collect();
    g.insert("classifiers".into(), Value::Object(cls));
    g.insert("nonmanual".into(), json!({
        "yesNo": if village { "face and body forward, a held look" } else { "brows raised, head forward" },
        "wh": if village { "a pointing sign and a questioning look" } else { "brows furrowed, head tilted" },
        "negation": "headshake", "conditional": "brows raised, then a pause",
    }));
    g.insert("roleShift".into(), json!(!village || rng.bool(0.6)));
    if village {
        g.insert("space".into(), json!("absolute: signers point to real places, hills and houses, instead of setting up loci"));
        g.insert("timeline".into(), json!("none: time is told from the sun or by an event"));
    } else {
        g.insert("space".into(), json!("relative: referents are set at loci in the signing space"));
    }
    Value::Object(g)
}

/// `inheritGrammar(parent, lang, seed, years)`
pub fn inherit_grammar(parent: &Value, lang: &str, seed: &dyn JsStr, years: f64) -> Value {
    let mut rng = crate::derive!(seed.js_str(), "sign", lang, "grammar-drift");
    let mut g = parent.clone();
    let p = jsmath::min(0.5, 0.12 * (years / 100.0));
    for k in ["order", "agreement", "timeline", "whPosition", "negation", "plural", "numbers", "topic"] {
        if rng.bool(p) {
            let was = g.get(k).cloned();
            let pool: Vec<&Value> = opts(k).iter().filter(|x| !js_eq(Some(x), was.as_ref())).collect();
            if let Some(to) = rng.pick(&pool) { if crate::types::truthy(Some(to)) { g[k] = (*to).clone(); } }
        }
    }
    let keys: Vec<String> = g["classifiers"].as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default();
    for k in keys {
        if rng.bool(p) { g["classifiers"][k.as_str()] = rng.pick(classes()[k.as_str()].as_array().unwrap()).cloned().unwrap_or(Value::Null); }
    }
    g
}

fn paren() -> &'static Regex { static R: OnceLock<Regex> = OnceLock::new(); R.get_or_init(|| Regex::new(r" \(.*\)").unwrap()) }

/// `exampleClauses(g, gloss)`
pub fn example_clauses(g: &Value, gloss: &Map<String, Value>) -> Vec<Value> {
    let s = |k: &str| {
        let w = gloss.get(k).filter(|v| crate::types::truthy(Some(v))).map_or(k.to_string(), |v| tpl(Some(v)));
        paren().replacen(&w.to_uppercase(), 1, "").into_owned()
    };
    let sov = sv(g, "order") == "SOV";
    let svo = |a: String, o: String, v: String| if sov { format!("{} {} {}", a, o, v) } else { format!("{} {} {}", a, v, o) };
    let nm = &g["nonmanual"];
    let mut out = vec![];
    out.push(json!({"en": "I see the dog.", "gloss": svo(s("I"), s("dog"), s("see")),
        "nm": if sv(g, "agreement") == "none" { "SEE stays at the eye; no movement toward the dog" } else { "SEE moves from the signer toward the place where DOG was set" }}));
    let tail = if sov { format!("{} {}", s("water"), s("drink")) } else { format!("{} {}", s("drink"), s("water")) };
    out.push(json!({"en": "My mother drinks water.", "gloss": format!("{} {}-POSS {}", s("mother"), s("I"), tail), "nm": format!("topic MOTHER: {}", tpl(g.get("topic")))}));
    out.push(json!({"en": "Do you know my father?", "gloss": format!("{} {} {}-POSS {}", s("you"), s("father"), s("I"), s("know")), "nm": format!("yes/no question: {}", tpl(nm.get("yesNo")))}));
    let wh = match sv(g, "whPosition") {
        "initial" => format!("WHO {} {}", s("give"), s("water")),
        "final" => format!("{} {} WHO", s("give"), s("water")),
        _ => format!("WHO {} {} WHO", s("give"), s("water")),
    };
    out.push(json!({"en": "Who gives water?", "gloss": wh, "nm": format!("content question: {}", tpl(nm.get("wh")))}));
    let neg = if sv(g, "negation").contains("NOT") { format!("{} {} NOT", s("I"), s("know")) } else { format!("{} {}", s("I"), s("know")) };
    out.push(json!({"en": "I do not know.", "gloss": neg, "nm": format!("negation: {}", tpl(nm.get("negation")))}));
    out
}

/// `classifierTable(g)`
pub fn classifier_table(g: &Value) -> Vec<Value> {
    let upper = Regex::new(r"([A-Z])").unwrap();
    g["classifiers"].as_object().map(|o| o.iter().map(|(cls, hs)| {
        let name = handshapes().get(&super::key_of(hs)).expect("HANDSHAPES[hs]").get("name").cloned().unwrap_or(Value::Null);
        json!({"class": upper.replace_all(cls, " $1").to_lowercase(), "hs": hs, "name": name})
    }).collect()).unwrap_or_default()
}
