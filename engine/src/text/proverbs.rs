//! js/engine/text/proverbs.js: a language's proverbs, Earth's proverb frames filled with its own world and said by the
//! translator. The tables are `proverbs_data.json` (scripts/engine-parity/gen-verse-data.mjs). `say(english)` is the
//! translator bound to the language, a callback whose answer is its JSON (`{sentences, missing}`); an Err is a throw.
use crate::js::JsStr;
use crate::rng::Rng;
use crate::types::{truthy, Entry};
use crate::fx::IndexMap;
use serde_json::{json, Map, Value};
use std::sync::OnceLock;

fn data() -> &'static Value {
    static D: OnceLock<Value> = OnceLock::new();
    D.get_or_init(|| serde_json::from_str(include_str!("proverbs_data.json")).expect("proverbs_data.json"))
}
/// `TYPES`
pub fn types() -> &'static Map<String, Value> { data()["TYPES"].as_object().unwrap() }
/// `SLOTS`
pub fn slots() -> &'static Map<String, Value> { data()["SLOTS"].as_object().unwrap() }
/// `PROVERBS`
pub fn bank() -> &'static Vec<Value> { data()["PROVERBS"].as_array().unwrap() }
/// `SOURCES`
pub fn sources() -> &'static Value { &data()["SOURCES"] }

const ENV: [&str; 5] = ["cold", "polar", "dry", "tropical", "coast"];
const CROPS: [&str; 4] = ["grain", "food", "yam", "crop"];

fn live(entries: &[Entry]) -> impl Iterator<Item = &Entry> {
    entries.iter().filter(|e| !e.retired() && !truthy(e.get("paradigm")) && !e.form.is_empty())
}

/// The world a language's words show (`cultureOf`).
pub struct Culture { pub env: Vec<String>, pub animals: Vec<String>, pub crops: Vec<String>, pub faith: Value, pub tags: Vec<String> }

impl Culture {
    pub fn to_value(&self) -> Value {
        json!({"env": self.env, "animals": self.animals, "crops": self.crops, "faith": self.faith, "tags": self.tags})
    }
    fn has(&self, tag: &str) -> bool { self.tags.iter().any(|t| t == tag) }
}

fn str_of(v: Option<&Value>) -> Option<String> { v.filter(|x| truthy(Some(x))).map(|x| x.js_str()) }

/// `cultureOf(state, faith, lands)`: `faith` is `{name, year}` or None, `lands` the environment flags or None.
pub fn culture_of(entries: &[Entry], faith: Option<&Value>, lands: Option<&Value>) -> Culture {
    let (mut env, mut animals, mut crops): (Vec<String>, Vec<String>, Vec<String>) = (vec![], vec![], vec![]);
    let mut held: Value = faith.and_then(|f| f.get("name")).filter(|n| !n.is_null()).cloned().unwrap_or(Value::Null);
    for e in live(entries) {
        if let Some(f) = str_of(e.get("environment")) { if !env.contains(&f) { env.push(f); } }
        let kind = e.get("species").and_then(|s| s.get("kind")).and_then(|k| k.as_str());
        if kind == Some("animal") && !animals.contains(&e.gloss) { animals.push(e.gloss.clone()); }
        if kind.map_or(false, |k| CROPS.contains(&k)) && !crops.contains(&e.gloss) { crops.push(e.gloss.clone()); }
        if held.is_null() {
            if let Some(n) = e.get("faith").and_then(|f| f.get("name")).filter(|n| truthy(Some(n))) { held = n.clone(); }
        }
    }
    let env: Vec<String> = match lands {
        Some(l) => ENV.iter().filter(|f| truthy(l.get(**f))).map(|f| f.to_string()).collect(),
        None => ENV.iter().filter(|f| env.iter().any(|x| x == *f)).map(|f| f.to_string()).collect(),
    };
    let mut tags = env.clone();
    if !crops.is_empty() { tags.push("farm".into()); }
    if !animals.is_empty() { tags.push("herd".into()); }
    if !held.is_null() { tags.push("faith".into()); }
    Culture { env, animals, crops, faith: held, tags }
}

fn pick_share<T: Clone>(rng: &mut Rng, items: &[(T, f64)]) -> T {
    let mut total = 0.0;
    for x in items { total += x.1; }
    let mut r = rng.float(0.0, total);
    for x in items { r -= x.1; if r < 0.0 { return x.0.clone(); } }
    items[items.len() - 1].0.clone()
}

fn weight_of(tag: &Value, c: &Culture) -> f64 {
    let t = match tag.as_str() { None => return 1.0, Some(t) => t };
    if c.has(t) { return 3.0; }
    if ENV.contains(&t) { 0.2 } else { 0.6 }
}

/// A filler: gloss, plural, tag.
#[derive(Clone)]
struct Filler { gloss: String, plural: Option<String>, tag: Value }

fn fillers_of(cls: &str, by: &IndexMap<&str, &Entry>) -> Vec<Filler> {
    slots().get(cls).and_then(|v| v.as_array()).map_or(vec![], |list| list.iter().filter(|x| by.contains_key(x[0].as_str().unwrap()))
        .map(|x| Filler { gloss: x[0].as_str().unwrap().to_string(), plural: x.get(2).and_then(|p| p.as_str()).map(|p| p.to_string()), tag: x.get(1).cloned().unwrap_or(Value::Null) }).collect())
}

/// A fill: slot name -> gloss, or [gloss, plural].
type Fill = IndexMap<String, Value>;

fn fill_of(v: &Value) -> Fill { v.as_object().map_or(IndexMap::default(), |o| o.iter().map(|(k, v)| (k.clone(), v.clone())).collect()) }

/// `fillEnglish(en, fill)`: `{x}` and `{x.pl}` (one word character) filled.
fn fill_english(en: &str, fill: &Fill) -> String {
    let b: Vec<char> = en.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] == '{' && i + 2 < b.len() && (b[i + 1].is_ascii_alphanumeric() || b[i + 1] == '_') {
            let k = b[i + 1];
            let pl = i + 5 < b.len() && b[i + 2] == '.' && b[i + 3] == 'p' && b[i + 4] == 'l' && b[i + 5] == '}';
            let close = if pl { i + 5 } else { i + 2 };
            if pl || b[i + 2] == '}' {
                let m: String = b[i..=close].iter().collect();
                match fill.get(&k.to_string()) {
                    Some(Value::Array(a)) => out.push_str(&a[if pl { 1 } else { 0 }].js_str()),
                    Some(v) => out.push_str(&v.js_str()),
                    None => out.push_str(&m),
                }
                i = close + 1;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    out
}

fn head_gloss(v: &Value) -> String { match v { Value::Array(a) => a[0].js_str(), v => v.js_str() } }

/// The glosses a fill needs (`a thorn` needs `thorn`).
fn glosses_of(fill: &Fill) -> Vec<String> {
    fill.values().map(|v| {
        let g = head_gloss(v);
        for p in ["a ", "an ", "the "] { if let Some(rest) = g.strip_prefix(p) { return rest.to_string(); } }
        g
    }).collect()
}

struct Cand { fill: Fill, w: f64, tag: Value, meaning: Value }

fn candidates_of(p: &Value, by: &IndexMap<&str, &Entry>, c: &Culture, rng: &mut Rng) -> Vec<Cand> {
    let en = p["en"].as_str().unwrap();
    if let Some(fills) = p.get("fills").and_then(|f| f.as_array()) {
        return fills.iter().map(|f| (fill_of(&f[0]), f))
            .filter(|(fill, _)| glosses_of(fill).iter().all(|g| by.contains_key(g.as_str())))
            .map(|(fill, f)| {
                let tag = f.get(1).cloned().unwrap_or(Value::Null);
                Cand { w: weight_of(&tag, c), fill, tag, meaning: f.get(2).filter(|m| !m.is_null()).cloned().unwrap_or(Value::Null) }
            }).collect();
    }
    let mut out: Vec<Cand> = vec![];
    for _attempt in 0..4 {
        let mut fill: Fill = IndexMap::default();
        let (mut w, mut tag, mut best, mut ok) = (1.0, Value::Null, -1.0, true);
        for (k, cls) in p["slots"].as_object().unwrap() {
            let used: Vec<String> = fill.values().map(head_gloss).collect();
            let opts: Vec<Filler> = fillers_of(cls.as_str().unwrap(), by).into_iter().filter(|x| !used.contains(&x.gloss)).collect();
            if opts.is_empty() { ok = false; break; }
            let items: Vec<(Filler, f64)> = opts.iter().map(|o| (o.clone(), weight_of(&o.tag, c))).collect();
            let x = pick_share(rng, &items);
            fill.insert(k.clone(), match &x.plural { Some(pl) => json!([x.gloss, pl]), None => json!(x.gloss) });
            let xw = weight_of(&x.tag, c);
            if xw > best { best = xw; tag = x.tag.clone(); }
            w *= xw;
        }
        if !ok { break; }
        let e = fill_english(en, &fill);
        if !out.iter().any(|o| fill_english(en, &o.fill) == e) { out.push(Cand { fill, w, tag, meaning: Value::Null }); }
    }
    out
}

fn why_of(tag: &Value, c: &Culture) -> Value {
    let s = match tag.as_str() {
        Some("faith") => return json!(if truthy(Some(&c.faith)) { format!("a people of the {} faith", c.faith.js_str()) } else { "a people with a faith".into() }),
        Some("farm") => "a people that farms",
        Some("herd") => "a people that keeps herds",
        Some("coast") => "a people of the coast",
        Some("dry") => "a people of a dry land",
        Some("cold") => "a people of a cold land",
        Some("polar") => "a people of the far north",
        Some("tropical") => "a people of a hot, wet land",
        _ => return Value::Null,
    };
    json!(s)
}

fn join_field(sentences: &[Value], k: &str, sep: &str, skip_empty: bool) -> String {
    let parts: Vec<String> = sentences.iter().map(|x| match x.get(k) { None | Some(Value::Null) => String::new(), Some(v) => v.js_str() }).collect();
    let parts: Vec<String> = if skip_empty { parts.into_iter().filter(|p| !p.is_empty()).collect() } else { parts };
    parts.join(sep)
}

/// `proverbs(state, say, seed, {faith, lands, count})`: `{culture, proverbs}`.
pub fn proverbs(entries: &[Entry], say: &dyn Fn(&str) -> Result<Value, String>, seed: &dyn JsStr, faith: Option<&Value>, lands: Option<&Value>, count: usize) -> Value {
    let by = crate::lexicon::calendar::words_by(entries);
    let c = culture_of(entries, faith, lands);
    let offered: Vec<&Value> = bank().iter().filter(|p| p.get("needs").and_then(|n| n.as_str()).map_or(true, |n| c.has(n))).collect();
    let mut left: Vec<(usize, f64)> = offered.iter().enumerate().map(|(i, p)| (i, if p.get("needs").map_or(false, |n| truthy(Some(n))) { 3.0 } else { 1.0 })).collect();
    let mut orng = crate::derive!(seed.js_str(), "proverbs", "order");
    let mut order = vec![];
    while !left.is_empty() {
        let i = pick_share(&mut orng, &left);
        order.push(offered[i]);
        let k = left.iter().position(|x| x.0 == i).unwrap();
        left.remove(k);
    }
    let mut out: Vec<Value> = vec![];
    let mut per_type: IndexMap<String, usize> = IndexMap::default();
    for p in order {
        if out.len() >= count { break; }
        let ty = p["type"].as_str().unwrap();
        if per_type.get(ty).copied().unwrap_or(0) >= 2 { continue; }
        let id = p["id"].as_str().unwrap();
        let mut rng = crate::derive!(seed.js_str(), "proverbs", id);
        let mut cands = candidates_of(p, &by, &c, &mut rng);
        let mut tried = 0;
        while !cands.is_empty() && tried < 3 {
            let items: Vec<(usize, f64)> = cands.iter().enumerate().map(|(i, x)| (i, x.w)).collect();
            let i = pick_share(&mut rng, &items);
            let cand = cands.remove(i);
            let english = fill_english(p["en"].as_str().unwrap(), &cand.fill);
            tried += 1;
            let r = match say(&english) { Ok(r) => r, Err(_) => continue };
            let sentences = match r.get("sentences").and_then(|s| s.as_array()) { Some(s) if !s.is_empty() => s, _ => continue };
            if r.get("missing").map_or(false, |m| m.as_array().map_or(false, |a| !a.is_empty())) { continue; }
            let spelling = join_field(sentences, "spelling", " ", false);
            if spelling.is_empty() { continue; }
            let mut o = Map::new();
            o.insert("id".into(), json!(id));
            o.insert("type".into(), json!(ty));
            o.insert("typeName".into(), types()[ty]["name"].clone());
            o.insert("english".into(), json!(english));
            o.insert("meaning".into(), if cand.meaning.is_null() { p["meaning"].clone() } else { cand.meaning.clone() });
            o.insert("earth".into(), p["earth"].clone());
            o.insert("why".into(), why_of(&cand.tag, &c));
            o.insert("sentences".into(), Value::Array(sentences.clone()));
            o.insert("spelling".into(), json!(spelling));
            o.insert("ipa".into(), json!(join_field(sentences, "ipa", " ‖ ", false)));
            o.insert("gloss".into(), json!(join_field(sentences, "gloss", " | ", true)));
            out.push(Value::Object(o));
            *per_type.entry(ty.to_string()).or_insert(0) += 1;
            break;
        }
    }
    json!({"culture": c.to_value(), "proverbs": out})
}
