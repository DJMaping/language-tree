//! js/engine/sign/lexicon.js: coining a sign from an image, its measured iconicity, inheriting it.
use super::concepts::{concept, motivation};
use super::params::{form_similarity, nearest_in, parse_spec, repair_battison};
use super::{fixed, num, nv, tv};
use crate::js::JsStr;
use crate::rng::Rng;
use serde_json::{json, Map, Value};

/// `coinSign(concept, rng, {year, lang, image, avoid, inventory})`. `avoid` is the image index not to draw.
pub fn coin_sign(key: &str, rng: &mut Rng, year: f64, lang: &str, image: Option<f64>, avoid: Option<f64>, inventory: Option<&[String]>) -> Value {
    let c = concept(key).expect("CONCEPT[concept]");
    let images = c["images"].as_array().unwrap();
    let idxs: Vec<f64> = (0..images.len()).map(|i| i as f64).filter(|i| Some(*i) != avoid).collect();
    let idx = match image { Some(i) => i, None => *rng.pick(if idxs.is_empty() { &[0.0][..] } else { &idxs[..] }).unwrap() };
    let im = images[idx as usize].as_array().unwrap();
    let (kind, text, spec) = (im[0].as_str().unwrap(), &im[1], im[2].as_str().unwrap());
    let p = parse_spec(spec);
    let mut f = p.form;
    for (k, opts) in &p.alt { f[k.as_str()] = json!(rng.pick(opts).unwrap()); }
    if let Some(inv) = inventory {
        f["hs"] = json!(nearest_in(f["hs"].as_str().unwrap_or(""), inv));
        if tv(&f, "then") { let h = f["then"]["hs"].as_str().unwrap_or("").to_string(); f["then"]["hs"] = json!(nearest_in(&h, inv)); }
    }
    repair_battison(&mut f);
    let mut o = Map::new();
    o.insert("concept".into(), json!(key));
    o.insert("cog".into(), json!(format!("{}:{}:{}:{}", key, lang, idx.js_str(), year.js_str())));
    o.insert("form".into(), f.clone());
    o.insert("ideal".into(), f);
    o.insert("motive".into(), json!({"kind": kind, "image": text, "idx": num(idx)}));
    o.insert("base".into(), motivation().get(kind).cloned().unwrap_or(Value::Null));
    o.insert("coinedYear".into(), num(year));
    o.insert("origin".into(), json!("coined"));
    o.insert("from".into(), Value::Null);
    o.insert("history".into(), json!([]));
    Value::Object(o)
}

/// `iconicity(sign)`
pub fn iconicity(sign: &Value) -> f64 { fixed(nv(sign, "base") * form_similarity(&sign["form"], &sign["ideal"]), 3) }

/// `inherit(sign, {lang, year, via})`
pub fn inherit(sign: &Value, via: Option<&str>) -> Value {
    let mut s = sign.clone();
    if let Some(v) = via.filter(|v| !v.is_empty()) {
        let before = if tv(sign, "via") { format!("{}>", super::tpl(sign.get("via"))) } else { String::new() };
        s["via"] = json!(before + v);
    }
    s
}

/// `foundLexicon(concepts, seed, {lang, year, inventory})`
pub fn found_lexicon(concepts: &[&str], seed: &dyn JsStr, lang: &str, year: f64, inventory: Option<&[String]>) -> Map<String, Value> {
    let mut lex = Map::new();
    for k in concepts {
        let mut rng = crate::derive!(seed.js_str(), "sign", lang, "found", *k);
        lex.insert(k.to_string(), coin_sign(k, &mut rng, year, lang, None, None, inventory));
    }
    lex
}
