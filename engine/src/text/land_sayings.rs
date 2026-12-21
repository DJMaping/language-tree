//! js/engine/text/land-sayings.js: set phrases said with what a people sees around it. `say(english)` is the
//! translator bound to the language, answering with its JSON; an Err is a throw.
use super::living::data;
use crate::types::truthy;
use serde_json::{json, Value};

/// The translator's sentences, or None where it threw, said nothing or lacked a word.
pub(crate) fn said(say: &dyn Fn(&str) -> Result<Value, String>, english: &str) -> Option<Vec<Value>> {
    let r = say(english).ok()?;
    let lacks = match r.get("missing") { Some(Value::Array(a)) => !a.is_empty(), Some(Value::Object(o)) => !o.is_empty(), _ => false };
    let s = r.get("sentences")?.as_array()?;
    (!s.is_empty() && !lacks).then(|| s.clone())
}
pub(crate) fn joined(s: &[Value], key: &str, with: &str) -> String { s.iter().map(|x| x.get(key).and_then(|v| v.as_str()).unwrap_or("")).collect::<Vec<_>>().join(with) }

/// `landSayings(say, seed, lands, count)`: those of the language's own land first.
pub fn land_sayings(say: &dyn Fn(&str) -> Result<Value, String>, seed: &str, lands: Option<&Value>, count: usize) -> Vec<Value> {
    let flag = |n: &str| lands.is_some_and(|l| truthy(l.get(n)));
    let mut out = vec![];
    for t in data()["THOUGHTS"].as_array().unwrap() {
        let row = t.as_array().unwrap();
        let meaning = row[0].as_str().unwrap();
        let local: Vec<&Value> = row[1..].iter().filter(|p| p[0].as_str().is_some_and(|n| flag(n) || (n == "cold" && flag("polar")))).collect();
        let pool = if local.is_empty() { row[1..].iter().filter(|p| p[0].is_null()).collect() } else { local };
        if pool.is_empty() { continue; }
        let p = pool[crate::derive!(seed, "land-sayings", meaning).int(0, pool.len() as i64 - 1) as usize];
        let Some(s) = said(say, p[1].as_str().unwrap()) else { continue };
        let gloss = s.iter().filter_map(|x| x.get("gloss").and_then(|v| v.as_str())).filter(|g| !g.is_empty()).collect::<Vec<_>>().join(" | ");
        out.push(json!({"meaning": meaning, "english": p[1], "earth": p[2], "land": p[0], "sentences": s, "spelling": joined(&s, "spelling", " "), "ipa": joined(&s, "ipa", " \u{2016} "), "gloss": gloss}));
    }
    out.sort_by_key(|o| o["land"].is_null());
    out.truncate(count);
    out
}
