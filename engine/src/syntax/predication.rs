//! js/engine/syntax/predication.js: how a language says "be", "have" and "it rains". The reasoning is in the JS;
//! the tables here are written from its objects.

use serde_json::{json, Map, Value};

use crate::jsmath;
use crate::rng::Rng;
use crate::types::truthy;

type Table = &'static [(&'static str, f64)];

/// The values each can take, with their shares at the root (in the JS object's order).
const PREDICATION: [(&str, Table); 6] = [
    ("copula", &[("verb", 0.5), ("zero", 0.3), ("zero-third", 0.12), ("pronoun", 0.08)]),
    ("adjectivePredicate", &[("verbal", 0.45), ("copula", 0.55)]),
    ("locative", &[("be", 0.34), ("sit", 0.23), ("stand", 0.17), ("live", 0.13), ("stay", 0.13)]),
    ("possession", &[("have", 0.26), ("comitative", 0.25), ("locative", 0.2), ("topic", 0.2), ("genitive", 0.09)]),
    ("existential", &[("be", 0.75), ("have", 0.25)]),
    ("weather", &[("bare", 0.3), ("falls", 0.3), ("comes", 0.15), ("sky", 0.1), ("cognate", 0.1), ("dummy", 0.05)]),
];

fn paths(key: &str, has: &str) -> Table {
    match (key, has) {
        ("copula", "verb") => &[("zero", 0.06)],
        ("copula", "zero") => &[("pronoun", 0.08), ("verb", 0.03)],
        ("copula", "zero-third") => &[("zero", 0.05), ("verb", 0.06)],
        ("copula", "pronoun") => &[("verb", 0.15)],
        ("adjectivePredicate", "verbal") => &[("copula", 0.04)],
        ("adjectivePredicate", "copula") => &[("verbal", 0.03)],
        ("locative", "be") => &[("stand", 0.015), ("sit", 0.02), ("live", 0.01), ("stay", 0.01)],
        ("locative", "sit") => &[("be", 0.02)],
        ("locative", "stand") => &[("be", 0.02)],
        ("locative", "live") => &[("be", 0.02)],
        ("locative", "stay") => &[("be", 0.02)],
        ("possession", "have") => &[("locative", 0.015)],
        ("possession", "comitative") => &[("have", 0.06)],
        ("possession", "locative") => &[("have", 0.03)],
        ("possession", "topic") => &[("have", 0.03)],
        ("possession", "genitive") => &[("topic", 0.03), ("locative", 0.02)],
        ("existential", "be") => &[("have", 0.02)],
        ("existential", "have") => &[("be", 0.02)],
        ("weather", "bare") => &[("falls", 0.02)],
        ("weather", "falls") => &[("bare", 0.015), ("comes", 0.01)],
        ("weather", "comes") => &[("falls", 0.02)],
        ("weather", "sky") => &[("bare", 0.02)],
        ("weather", "cognate") => &[("falls", 0.02)],
        ("weather", "dummy") => &[("bare", 0.05)],
        _ => &[],
    }
}

fn areal_rate(key: &str) -> f64 {
    match key {
        "possession" => 0.14,
        "copula" => 0.14,
        "weather" => 0.1,
        "existential" => 0.08,
        "adjectivePredicate" => 0.07,
        "locative" => 0.07,
        _ => 0.0,
    }
}

fn what(key: &str, value: &str) -> &'static str {
    match (key, value) {
        ("copula", "verb") => "a verb \"be\"",
        ("copula", "zero") => "no word for \"is\"",
        ("copula", "zero-third") => "no word for \"is\" of a third person",
        ("copula", "pronoun") => "a pronoun for \"is\"",
        ("adjectivePredicate", "verbal") => "adjectives taking the verb's endings",
        ("adjectivePredicate", "copula") => "adjectives said like nouns",
        ("locative", "be") => "the same verb for being somewhere",
        ("locative", "sit") => "\"sit\" for being somewhere",
        ("locative", "stand") => "\"stand\" for being somewhere",
        ("locative", "live") => "\"live\" for being somewhere",
        ("locative", "stay") => "\"stay\" for being somewhere",
        ("possession", "have") => "a verb \"have\"",
        ("possession", "comitative") => "\"I am with it\"",
        ("possession", "locative") => "\"at me it is\"",
        ("possession", "topic") => "\"as for me, it is\"",
        ("possession", "genitive") => "\"mine is\"",
        ("existential", "be") => "\"there is\" with the verb of being",
        ("existential", "have") => "\"there is\" with \"have\"",
        ("weather", "bare") => "\"rains\"",
        ("weather", "falls") => "\"rain falls\"",
        ("weather", "comes") => "\"rain comes\"",
        ("weather", "sky") => "\"the sky rains\"",
        ("weather", "cognate") => "\"rain rains\"",
        ("weather", "dummy") => "\"it rains\"",
        _ => "undefined",
    }
}

fn label(key: &str) -> &'static str {
    match key {
        "copula" => "\"is\"",
        "adjectivePredicate" => "adjectives as predicates",
        "locative" => "being somewhere",
        "possession" => "\"have\"",
        "existential" => "\"there is\"",
        "weather" => "the weather",
        _ => "undefined",
    }
}

fn analogue(key: &str) -> &'static str {
    match key {
        "copula" => "Mandarin shì was \"this\" and became \"is\"; Russian lost its \"is\" in the present",
        "adjectivePredicate" => "Japanese adjectives take tense endings; English ones need \"is\"",
        "locative" => "Spanish estar, \"stand\", came to mean \"be\" somewhere",
        "possession" => "Latin said mihi est, \"to me is\"; its daughters say \"I have\"",
        "existential" => "French il y a, \"it there has\"",
        "weather" => "Weather is said differently even by close relatives",
        _ => "undefined",
    }
}

fn weighted(rng: &mut Rng, table: Table) -> &'static str { rng.pick_weighted(table, |x| x.1).unwrap().0 }

pub fn describe_predication(syntax: Option<&Map<String, Value>>) -> Vec<String> {
    PREDICATION.iter().filter_map(|(k, _)| syntax.and_then(|s| s.get(*k)).and_then(|v| v.as_str()).filter(|v| !v.is_empty()).map(|v| what(k, v).to_string())).collect()
}

/// The root's ways, added to its syntax from their own stream.
pub fn generate_predication(syntax: &mut Map<String, Value>, rng: &mut Rng, declared: Option<&Value>) {
    for (key, table) in PREDICATION {
        let drawn = weighted(rng, table);
        let v = declared.and_then(|d| d.get(key)).filter(|v| truthy(Some(v))).cloned().unwrap_or_else(|| json!(drawn));
        syntax.insert(key.into(), v);
    }
}

/// The changes on one edge: its own drift, and what neighbours pass on.
pub fn plan_predication_change(syntax: Option<&Map<String, Value>>, rng: &mut Rng, from: f64, to: Option<f64>, rate: f64, areal: &[Value]) -> Vec<Value> {
    let Some(syntax) = syntax else { return vec![] };
    let mut events = vec![];
    let span = jsmath::max(1.0, to.unwrap_or(from) - from);
    let at = |t: f64| jsmath::round(from + t * span);
    for (key, _) in PREDICATION {
        let Some(has) = syntax.get(key).and_then(|v| v.as_str()).filter(|h| !h.is_empty()) else { continue };
        let mut next: Option<String> = None;
        let mut donor: Option<Value> = None;
        let mut year: Option<Value> = None;
        for a in areal {
            let theirs = a.get("donorSyntax").and_then(|d| d.get(key)).and_then(|v| v.as_str()).filter(|t| !t.is_empty());
            let w = super::drift::contact_weight(a, rate);
            let Some(theirs) = theirs else { continue };
            if theirs == has || !(w > 0.0) || !rng.bool(jsmath::min(0.6, areal_rate(key) * w)) { continue; }
            next = Some(theirs.to_string());
            donor = a.get("from").filter(|d| truthy(Some(d))).cloned();
            year = Some(a.get("year").filter(|y| !y.is_null()).cloned().unwrap_or_else(|| json!(at(0.5))));
            break;
        }
        if next.is_none() {
            let steps = paths(key, has);
            let total = steps.iter().fold(0.0, |s, x| s + x.1);
            if total == 0.0 || !rng.bool(jsmath::min(0.5, total * (span / 1000.0) * rate)) { continue; }
            next = Some(weighted(rng, steps).to_string());
            year = Some(json!(at(0.35 + rng.next() * 0.5)));
        }
        let next = next.unwrap();
        let mut e = Map::new();
        e.insert("year".into(), year.unwrap_or(Value::Null));
        e.insert("parameter".into(), json!(key));
        e.insert("from".into(), json!(has));
        e.insert("to".into(), json!(next));
        e.insert("cause".into(), json!(if donor.is_some() { "areal" } else { "drift" }));
        let neighbour = donor.is_some();
        if let Some(d) = donor { e.insert("donor".into(), d); }
        e.insert("note".into(), json!(format!("{}: {} in place of {}{}", label(key), what(key, &next), what(key, has), if neighbour { ", as the neighbouring language says it" } else { "" })));
        e.insert("analogue".into(), json!(analogue(key)));
        events.push(Value::Object(e));
    }
    events
}

/// `areaChanges(syntax, area, changeSet)`: what a language has taken from its area, as dated changes.
pub fn area_changes(syntax: Option<&Map<String, Value>>, area: Option<&Value>, from: f64, to: f64, done: &[Value]) -> Vec<Value> {
    let (Some(syntax), Some(area)) = (syntax, area.and_then(|a| a.as_object())) else { return vec![] };
    let since = area.get("since").and_then(|s| s.as_f64()).unwrap_or(f64::NAN);
    if to < since { return vec![]; }
    // an area's way comes after anything the family had already done with that choice
    let year = |key: &str| done.iter().filter(|c| c.get("parameter").and_then(|p| p.as_str()) == Some(key))
        .filter_map(|c| c.get("year").and_then(|y| y.as_f64())).fold(jsmath::max(since, from), jsmath::max);
    let mut wanted = area.clone();
    // verb before object all but rules out "that" closing its clause or "than" after the standard (Dryer; Greenberg 22)
    if area.get("order").and_then(|o| o.as_str()).is_some_and(|o| o.starts_with('V') || o == "SVO") {
        let has = |k: &str| syntax.get(k).and_then(|v| v.as_str()).map(str::to_owned);
        if has("complementiser").as_deref() == Some("final") { wanted.insert("complementiser".into(), json!("initial")); }
        if has("comparative").as_deref() == Some("standard-marker-adjective") { wanted.insert("comparative".into(), json!("adjective-marker-standard")); }
    }
    // nor does contact easily give a verb-object language postpositions, or the reverse (WALS 85A by 83A: 8% and 3%)
    let vo = wanted.get("order").or_else(|| syntax.get("order")).and_then(|o| o.as_str()).is_some_and(|o| o.starts_with('V') || o == "SVO");
    if wanted.get("adposition").and_then(|v| v.as_str()) == Some(if vo { "postposition" } else { "preposition" }) { wanted.remove("adposition"); }
    wanted.iter().filter(|(k, v)| k.as_str() != "since" && k.as_str() != "headFinal" && syntax.get(k.as_str()) != Some(v)).map(|(k, v)| {
        let mut e = Map::new();
        e.insert("year".into(), json!(year(k)));
        e.insert("parameter".into(), json!(k));
        if let Some(has) = syntax.get(k.as_str()) { e.insert("from".into(), has.clone()); }
        e.insert("to".into(), v.clone());
        e.insert("cause".into(), json!("areal"));
        e.insert("note".into(), json!("taken from the languages around it, whatever their family"));
        e.insert("analogue".into(), json!("the Balkans, South Asia and mainland South-East Asia share grammar across families"));
        Value::Object(e)
    }).collect()
}
