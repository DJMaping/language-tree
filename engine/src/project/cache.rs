//! What a family's derivation worked out that need not be worked out again (js/engine/project.js `cachedEdges`,
//! `cachedEvents`; scripts/cs-cache.js keeps them in data/cache/changesets/<family>.json): a language's generated
//! sound changes, reused only for the very edge they were made for, and its contact and tamed species, reused while
//! the family's fingerprint holds. The signatures, the short form of a stored word's sounds and the stored form of a
//! change set are the JS's own, so a store either engine wrote serves the other.
use super::state::PState;
use crate::features::{from_ipa, vowel};
use crate::js::{stringify, JsStr};
use crate::fx::HashMap;
use crate::types::{Entry, Features, Ph};
use serde_json::{json, Map, Value};

/// A lookup into the stores: `(key, kind)` with kind "edge" or "event", answering the kept variants (one or an array).
pub type Stored = std::rc::Rc<dyn Fn(&str, &str) -> Option<Value>>;

/// FNV-1a over UTF-16 code units in two lanes, as edgeSignature: `h1.h2.length`, base 36. Fed piece by piece.
#[derive(Clone, Copy)]
pub struct Signer { h1: u32, h2: u32, n: usize }
impl Signer {
    pub fn new() -> Signer { Signer { h1: 0x811c9dc5, h2: 0x01000193, n: 0 } }
    #[inline]
    fn unit(&mut self, c: u32) {
        self.h1 = (self.h1 ^ c).wrapping_mul(16777619);
        self.h2 = (self.h2 ^ c).wrapping_mul(2246822519);
        self.n += 1;
    }
    pub fn text(&mut self, t: &str) {
        for ch in t.chars() {
            let c = ch as u32;
            if c < 0x10000 { self.unit(c); } else { let mut b = [0u16; 2]; for u in ch.encode_utf16(&mut b) { self.unit(*u as u32); } }
        }
    }
    pub fn done(self) -> String { format!("{}.{}.{}", base36(self.h1), base36(self.h2), self.n) }
}
impl Default for Signer { fn default() -> Self { Signer::new() } }

/// The part of every signature a project shares, its config, already fed (`[rest, species, environment, `).
pub fn signer_of(cfg: &Map<String, Value>) -> Signer {
    let mut rest = Map::new();
    for (k, v) in cfg { if k != "species" && k != "environment" { rest.insert(k.clone(), v.clone()); } }
    let mut s = Signer::new();
    s.text("[");
    s.text(&stringify(&Value::Object(rest)));
    for k in ["species", "environment"] { s.text(","); s.text(&stringify(cfg.get(k).unwrap_or(&Value::Null))); }
    s.text(",");
    s
}

/// A whole text's signature.
pub fn sign(text: &str) -> String { let mut s = Signer::new(); s.text(text); s.done() }

fn base36(mut x: u32) -> String {
    if x == 0 { return "0".into(); }
    let digits = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let mut out = vec![];
    while x > 0 { out.push(digits[(x % 36) as usize]); x /= 36; }
    out.reverse();
    String::from_utf8(out).unwrap()
}

/// The parts of a founding state a signature reads, the entries as given (steeringOf filters some out).
pub struct Founding<'a> { pub state: &'a PState, pub entries: &'a [Entry] }

/// `edgeSignature(edge, cfg, founding)`, from the config's [`signer_of`].
pub fn edge_signature(edge: &Value, cfg: Signer, founding: Option<Founding>) -> String {
    let mut lap = super::evolve::Lap::new();
    let mut s = cfg;
    s.text(&stringify(edge));
    match &founding {
        None => s.text(",null,null,null,null,null]"),
        Some(f) => {
            let st = f.state;
            let inv = st.inventory();
            s.text(",");
            s.text(&stringify(&st.json("syntax").unwrap_or(Value::Null)));
            s.text(",");
            s.text(&match st.categories() { Some(c) => stringify(&c), None => stringify(&st.json("paradigm").and_then(|p| p.get("categories").cloned()).unwrap_or(Value::Null)) });
            s.text(",");
            s.text(&stringify(&st.json("phonotactics").unwrap_or(Value::Null)));
            for list in [&inv.consonants, &inv.vowels] {
                s.text(",");
                s.text(&stringify(&Value::Array(list.iter().map(|p| json!(p.ipa)).collect())));
            }
            s.text("]");
            for (i, e) in f.entries.iter().enumerate() {
                if i > 0 { s.text(","); }
                for part in [&e.id, &e.ipa, &e.gloss, &e.pos] { s.text(part); s.text(":"); }
                for flag in [e.retired(), e.core, e.loan().is_some(), crate::types::truthy(e.rest.get("sameWordAs"))] {
                    s.text(if flag { "1" } else { "0" });
                }
            }
        }
    }
    let out = s.done();
    lap.at("cache: signature");
    out
}

/// The kept variant with this signature (`[stored].flat().find((x) => x?.sig === sig)`).
pub fn kept<'a>(stored: &'a Option<Value>, sig: &str) -> Option<&'a Value> {
    match stored {
        Some(Value::Array(a)) => a.iter().find(|x| x.get("sig").and_then(|s| s.as_str()) == Some(sig)),
        Some(x) if x.get("sig").and_then(|s| s.as_str()) == Some(sig) => Some(x),
        _ => None,
    }
}

const PH: char = '\u{1}';
const ST: char = '\u{2}';
const SEP: char = '\u{3}';
const INF: char = '\u{4}';

/// `revivePhonemes`: a stored result's sounds as the engine's own.
pub fn revive(x: &Value) -> Value {
    match x {
        Value::String(s) if s.starts_with(PH) => Value::Array(s[PH.len_utf8()..].split(SEP).map(|tok| {
            let inferred = tok.ends_with(INF);
            let tok = if inferred { &tok[..tok.len() - INF.len_utf8()] } else { tok };
            let mut parts = tok.splitn(2, ST);
            let ipa = parts.next().unwrap_or("");
            let stress = parts.next();
            let mut ph = from_ipa(ipa);
            if let (Some(st), Some(p)) = (stress.filter(|s| !s.is_empty()), ph.as_ref()) {
                if let Features::V(f) = &p.f {
                    let mut f = f.clone();
                    f.stress = st.parse::<f64>().unwrap_or(f64::NAN);
                    ph = Some(vowel(f));
                }
            }
            let mut v = ph.map(|p| serde_json::to_value(p).expect("phoneme")).unwrap_or(Value::Null);
            if inferred { if let Value::Object(m) = &mut v { m.insert("inferred".into(), Value::Bool(true)); } }
            v
        }).collect()),
        Value::Array(a) => Value::Array(a.iter().map(revive).collect()),
        Value::Object(m) => Value::Object(m.iter().map(|(k, v)| (k.clone(), revive(v))).collect()),
        _ => x.clone(),
    }
}

fn plain_phoneme(p: &Map<String, Value>) -> bool {
    let ipa = match p.get("ipa").and_then(|v| v.as_str()) { Some(s) => s, None => return false };
    let ty = p.get("type").and_then(|v| v.as_str());
    if !(ty == Some("C") || ty == Some("V")) || !p.get("f").map_or(false, |f| f.is_object()) || p.get("id").and_then(|v| v.as_str()) != Some(ipa) { return false; }
    let keys: Vec<&String> = p.keys().collect();
    if !(keys.len() == 4 || (keys.len() == 5 && keys[4] == "inferred" && p.get("inferred") == Some(&Value::Bool(true)))) { return false; }
    let f = &p["f"];
    let mut back = match from_ipa(ipa) { Some(b) => b, None => return false };
    let stress = f.get("stress").and_then(|s| s.as_f64()).unwrap_or(0.0);
    if ty == Some("V") && stress != 0.0 {
        if let Features::V(vf) = &back.f { let mut vf = vf.clone(); vf.stress = stress; back = vowel(vf); }
    }
    let back_ty = if matches!(back.f, Features::V(_)) { "V" } else { "C" };
    back_ty == ty.unwrap() && stringify(&serde_json::to_value(&back.f).expect("f")) == stringify(f)
}

/// `compactPhonemes`: a word's sounds stored short.
pub fn compact(x: &Value) -> Value {
    match x {
        Value::Array(a) => {
            if !a.is_empty() && a.iter().all(|p| p.as_object().map_or(false, plain_phoneme)) {
                let toks: Vec<String> = a.iter().map(|p| {
                    let mut t = p["ipa"].js_str();
                    let stress = p["f"].get("stress").and_then(|s| s.as_f64()).unwrap_or(0.0);
                    if p["type"] == "V" && stress != 0.0 { t.push(ST); t.push_str(&crate::js::num_to_string(stress)); }
                    if p.get("inferred") == Some(&Value::Bool(true)) { t.push(INF); }
                    t
                }).collect();
                return Value::String(format!("{}{}", PH, toks.join(&SEP.to_string())));
            }
            Value::Array(a.iter().map(compact).collect())
        }
        Value::Object(m) => Value::Object(m.iter().map(|(k, v)| (k.clone(), compact(v))).collect()),
        _ => x.clone(),
    }
}

/// A word's sounds stored short as it is made JSON: what [`compact`] makes of them, without the JSON between.
/// `None`: they are not all plain, or there are none.
fn compact_word(w: &[Ph], known: &mut HashMap<usize, Option<String>>) -> Option<String> {
    if w.is_empty() { return None; }
    let mut out = String::from(PH);
    for (i, ph) in w.iter().enumerate() {
        if i > 0 { out.push(SEP); }
        let tok = known.entry(std::sync::Arc::as_ptr(ph) as usize).or_insert_with(|| {
            match compact(&Value::Array(vec![serde_json::to_value(ph).expect("phoneme")])) { Value::String(s) => Some(s[PH.len_utf8()..].to_string()), _ => None }
        });
        out.push_str(tok.as_deref()?);
    }
    Some(out)
}

thread_local! {
    /// While [`compactly`] runs: each phoneme's short form, by its address (the value being written holds them all).
    static SHORT: std::cell::RefCell<Option<HashMap<usize, Option<String>>>> = const { std::cell::RefCell::new(None) };
}

/// A word's `Serialize`: the list of its phonemes, or its short form within [`compactly`].
pub fn word<S: serde::Serializer>(w: &[Ph], s: S) -> Result<S::Ok, S::Error> {
    match SHORT.with(|k| k.borrow_mut().as_mut().and_then(|known| compact_word(w, known))) {
        Some(t) => s.serialize_str(&t),
        None => serde::Serialize::serialize(w, s),
    }
}

/// `compact(&to_value())`, the words made short as they are written.
pub fn compactly(to_value: impl FnOnce() -> Option<Value>) -> Option<Value> {
    SHORT.with(|k| *k.borrow_mut() = Some(HashMap::default()));
    let v = to_value();
    SHORT.with(|k| *k.borrow_mut() = None);
    v.map(|mut v| { compact_in(&mut v); v })
}

/// [`compact`], in place.
fn compact_in(x: &mut Value) {
    match x {
        Value::Array(a) => if a.first().is_some_and(|p| p.as_object().is_some_and(plain_phoneme)) { *x = compact(x); } else { a.iter_mut().for_each(compact_in); },
        Value::Object(m) => m.values_mut().for_each(compact_in),
        _ => {}
    }
}

/// `serialiseChangeSet(cs)`: a change set as it is stored.
pub fn serialise_change_set(cs: &Value) -> Value {
    let g = |k: &str| cs.get(k).cloned();
    let list = |k: &str| cs.get(k).filter(|v| crate::types::truthy(Some(v))).cloned().unwrap_or(json!([]));
    let mut m = Map::new();
    for k in ["childId", "parentId", "from", "to", "rate", "interval", "generated", "seed"] { if let Some(v) = g(k) { m.insert(k.into(), v); } }
    for k in ["replacements", "shifts", "levellings", "grammaticalisations", "classifiers", "pronouns", "suppletions", "articles", "moods", "evidentials"] { m.insert(k.into(), list(k)); }
    let rules = cs.get("rules").and_then(|r| r.as_array()).cloned().unwrap_or_default().into_iter().map(|r| {
        let mut o = Map::new();
        for k in ["id", "year", "category", "template", "label", "a", "b", "env", "probability", "conditions", "analogue", "note"] {
            if let Some(v) = r.get(k) { o.insert(k.into(), v.clone()); }
        }
        Value::Object(o)
    }).collect();
    m.insert("rules".into(), Value::Array(rules));
    Value::Object(m)
}
