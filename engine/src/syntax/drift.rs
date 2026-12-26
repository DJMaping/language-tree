//! js/engine/syntax/drift.js: word order changing, and the three things that make it change (case loss
//! rigidifying the order, areal contact, Greenberg realignment of the correlates), with the negative and question
//! cycles and the verb-first excursion.
//!
//! The syntax is read and built as an ordered JSON object (`Map`), as the JS spreads it and adds keys to it
//! (`adpositionWas`, `changes`); `serde_json::to_value(&Syntax)` gives one.
use crate::js::JsStr;
use crate::jsmath;
use crate::rng::{derive, Rng};
use crate::syntax::parameters::{basic_order, correlate, harmonic_p, negation, question, stiffen, AFFIXAL, CORRELATES, PRAGMATIC_ALTERNATIVES};
use crate::types::{truthy, Paradigm};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

/// What coreCaseDistinctness returns.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CaseDistinctness { pub share: f64, pub classes: f64, pub distinct: f64, pub cases: Vec<String> }

/// `coreCaseDistinctness(paradigm)`: the share of noun classes still telling subject from object (None: nothing to
/// measure).
pub fn core_case_distinctness(paradigm: Option<&Paradigm>) -> Option<CaseDistinctness> {
    let p = paradigm?;
    let core: [&str; 2] = if p.categories.alignment == "erg-abs" { ["ABS", "ERG"] } else { ["NOM", "ACC"] };
    let (mut classes, mut distinct) = (0.0, 0.0);
    for c in p.classes.values() {
        if c.pos != "n" || c.irregular == Some(true) { continue; }
        let (Some(a), Some(b)) = (c.cells.get(&format!("{}.SG", core[0])), c.cells.get(&format!("{}.SG", core[1]))) else { continue };
        classes += 1.0;
        if a.key.as_deref().unwrap_or(&a.ipa) != b.key.as_deref().unwrap_or(&b.ipa) { distinct += 1.0; }
    }
    if classes == 0.0 { return None; }
    Some(CaseDistinctness { share: distinct / classes, classes, distinct, cases: core.iter().map(|s| s.to_string()).collect() })
}

/// `x === y` for two keys that may be absent (undefined === undefined).
fn same(a: Option<&Value>, b: Option<&Value>) -> bool { a == b }

/// `arealOrderPressure(donorSyntax, recipientSyntax)`: `{order, headFinal, note, analogue}`, or None.
pub fn areal_order_pressure(donor: Option<&Map<String, Value>>, recipient: Option<&Map<String, Value>>) -> Option<Value> {
    let (d, r) = (donor?, recipient?);
    if same(d.get("order"), r.get("order")) { return None; }
    if same(d.get("headFinal"), r.get("headFinal")) { return None; }
    let mut o = Map::new();
    if let Some(v) = d.get("order") { o.insert("order".into(), v.clone()); }
    if let Some(v) = d.get("headFinal") { o.insert("headFinal".into(), v.clone()); }
    o.insert("note".into(), json!(format!("contact with a {} language of the opposite head direction", tpl(d.get("order")))));
    o.insert("analogue".into(), json!("Ethiopian Semitic went SOV surrounded by Cushitic while its relatives stayed VSO; Akkadian went SOV under Sumerian"));
    Some(Value::Object(o))
}

/// CONTACT_GRAMMAR
fn contact_grammar(kind: &str) -> Option<f64> { match kind { "superstrate" => Some(0.5), "loan" => Some(1.0), "areal" => Some(1.0), "substrate" => Some(1.5), _ => None } }

/// `contactWeight(a, rate)`: one contact's pull on grammar.
pub fn contact_weight(a: &Value, rate: f64) -> f64 {
    let k = a.get("kind").map(|k| k.js_str()).and_then(|k| contact_grammar(&k)).unwrap_or(1.0);
    let strength = a.get("strength").filter(|s| !s.is_null()).map(|s| s.as_f64().unwrap_or(f64::NAN)).unwrap_or(1.0);
    k * jsmath::min(1.6, jsmath::pow(strength / 2.0, 1.2)) * rate
}

const CONTACT_PARAMS: [(&str, f64); 10] = [
    ("demonstrative", 0.15), ("numeral", 0.12), ("polar", 0.12), ("adjective", 0.12), ("question", 0.1),
    ("genitive", 0.08), ("negation", 0.08), ("comparative", 0.06), ("adposition", 0.04), ("relative", 0.04),
];
fn contact_label(k: &str) -> &'static str {
    match k {
        "demonstrative" => "\"this\" and \"that\" now stand", "numeral" => "numerals now stand", "polar" => "yes-no questions now marked",
        "adjective" => "adjectives now stand", "question" => "question words now stand", "genitive" => "the possessor now stands",
        "negation" => "\"not\" now stands", "comparative" => "comparison now built", "adposition" => "adpositions now stand", _ => "relative clauses now stand",
    }
}
fn contact_analogue(k: &str) -> &'static str {
    match k {
        "demonstrative" | "numeral" => "demonstrative and numeral orders follow neighbours more than the verb (Dryer)",
        "polar" | "question" => "mainland South-East Asia asks with sentence-final particles across four families",
        "adjective" => "Romanian, Albanian and Greek placed the adjective as their Balkan neighbours did",
        "negation" => "where \"not\" goes clusters by area on the WALS maps (143A), across families",
        _ => "these orders follow neighbours more than the verb (Dryer)",
    }
}

/// `String(x)` of a key that may be absent.
fn tpl(v: Option<&Value>) -> String { v.map_or("undefined".into(), |x| x.js_str()) }
fn s_of<'a>(m: &'a Map<String, Value>, k: &str) -> Option<&'a str> { m.get(k).and_then(|v| v.as_str()) }

/// `orderOf(syntax, key)` on a syntax object: while 'mixed', the older order (`<key>Was`, else the head-initial one).
pub fn order_of_map(syntax: &Map<String, Value>, key: &str) -> Option<Value> {
    if s_of(syntax, key) == Some("mixed") {
        return syntax.get(&format!("{}Was", key)).filter(|v| !v.is_null()).cloned().or_else(|| correlate(key).map(|c| json!(c.vo)));
    }
    syntax.get(key).cloned()
}

fn is_affixal(v: &Value) -> bool { v.as_str().is_some_and(|s| AFFIXAL.contains(&s)) }

/// NEG_STEP and NEG_PACE.
fn neg_step(k: &str) -> Option<&'static [(&'static str, f64)]> {
    Some(match k {
        "before" => &[("double", 0.5), ("prefix", 0.45), ("aux", 0.05)],
        "double" => &[("after", 1.0)],
        "after" => &[("before", 0.6), ("suffix", 0.4)],
        "prefix" => &[("before", 1.0)],
        "suffix" => &[("before", 0.5), ("after", 0.5)],
        "aux" => &[("before", 0.6), ("prefix", 0.4)],
        _ => return None,
    })
}
fn neg_pace(k: &str) -> f64 { match k { "before" => 0.5, "double" => 1.0, "after" => 1.0, "prefix" => 0.4, "suffix" => 0.4, "aux" => 0.3, _ => f64::NAN } }
/// Q_STEP and Q_PACE.
fn q_step(k: &str) -> Option<&'static [(&'static str, f64)]> {
    Some(match k {
        "particle-final" => &[("verb-suffix", 0.6), ("intonation", 0.25), ("particle-initial", 0.15)],
        "intonation" => &[("particle-final", 0.6), ("particle-initial", 0.4)],
        "particle-initial" => &[("intonation", 0.4), ("particle-final", 0.6)],
        "verb-suffix" => &[("particle-final", 1.0)],
        "particle-second" => &[("intonation", 1.0)],
        "inversion" => &[("intonation", 1.0)],
        _ => return None,
    })
}
fn q_pace(k: &str) -> Option<f64> { match k { "intonation" => Some(1.3), "verb-suffix" => Some(2.0), _ => None } }

/// One realignment candidate.
struct Move { key: &'static str, has: String, to: String, toward: String, realign: bool, clash: bool, p: f64 }

fn ev(pairs: Vec<(&str, Value)>) -> Value { Value::Object(pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect()) }

/// `planSyntaxChange(parentState, childCases, rng, {from, to, rate, areal})` with `parentState.syntax` (as an object)
/// and `parentState.paradigm`: dated events for the ChangeSet, sorted by year.
#[allow(clippy::too_many_arguments)]
pub fn plan_syntax_change(syntax: Option<&Map<String, Value>>, paradigm: Option<&Paradigm>, child_cases: Option<&CaseDistinctness>, rng: &mut Rng,
    from: f64, to: Option<f64>, rate: f64, areal: &[Value]) -> Vec<Value> {
    let Some(syntax) = syntax else { return vec![] };
    let mut events: Vec<Value> = vec![];
    let span = jsmath::max(1.0, to.unwrap_or(from) - from);
    let at = |t: f64| jsmath::round(from + t * span);
    let mut current = syntax.clone();
    let has_order_event = |events: &Vec<Value>| events.iter().any(|e| e.get("parameter").and_then(|p| p.as_str()) == Some("order"));

    // 1. rigidification
    let parent_cases = core_case_distinctness(paradigm);
    if let (Some(pc), Some(cc)) = (&parent_cases, child_cases) {
        if s_of(&current, "freedom") != Some("rigid") {
            let lost = pc.share - cc.share;
            let pressure = jsmath::max(0.0, lost) * 2.2 + jsmath::max(0.0, 0.5 - cc.share) * 0.8;
            if rng.bool(jsmath::min(0.85, pressure * rate)) {
                let freedom = tpl(current.get("freedom"));
                let next = stiffen(&freedom, 1.0);
                if next.as_deref() != Some(freedom.as_str()) {
                    let nv = next.clone().map_or(Value::Null, Value::String);
                    events.push(ev(vec![("year", json!(at(0.45))), ("parameter", json!("freedom")), ("from", current.get("freedom").cloned().unwrap_or(Value::Null)), ("to", nv.clone()),
                        ("cause", json!("case-loss")),
                        ("note", json!(format!("subject and object are distinct in only {}% of noun classes, down from {}% \u{2014} word order takes over the work the endings were doing",
                            crate::js::num_to_string(jsmath::round(cc.share * 100.0)), crate::js::num_to_string(jsmath::round(pc.share * 100.0))))),
                        ("analogue", json!("Latin's nominative and accusative fell together across most declensions, and Romance word order rigidified around what was already the commonest arrangement"))]));
                    current.insert("freedom".into(), nv);
                }
            }
            if s_of(&current, "freedom") == Some("rigid") && s_of(syntax, "freedom") != Some("rigid") {
                let order = tpl(current.get("order"));
                let alternatives: &[&str] = PRAGMATIC_ALTERNATIVES.iter().find(|(k, _)| *k == order).map(|(_, v)| *v).unwrap_or(&[]);
                if !alternatives.is_empty() && rng.bool(0.35) {
                    let next = *rng.pick(alternatives).unwrap();
                    events.push(ev(vec![("year", json!(at(0.6))), ("parameter", json!("order")), ("from", current.get("order").cloned().unwrap_or(Value::Null)), ("to", json!(next)),
                        ("cause", json!("rigidification")),
                        ("note", json!(format!("{} was the pragmatically unmarked alternative while the order was still free; when the case cues went, it was the arrangement left standing", next))),
                        ("analogue", json!("Latin was basic SOV with SVO as its unmarked alternative, and every Romance language rigidified into SVO rather than into anything else"))]));
                    current.insert("order".into(), json!(next));
                    current.insert("headFinal".into(), json!(basic_order(next).unwrap().head_final));
                }
            }
        }
    }

    // 1b. dominance within a free order
    if s_of(&current, "freedom") == Some("free") {
        let settle = current.get("dominant") == Some(&json!(false));
        let p = (if settle { 0.12 } else { 0.1 }) * (span / 1000.0) * rate;
        if rng.bool(jsmath::min(0.5, p)) {
            let order = tpl(current.get("order"));
            events.push(ev(vec![("year", json!(at(0.5))), ("parameter", json!("dominant")), ("from", json!(!settle)), ("to", json!(settle)),
                ("cause", json!(if settle { "conventionalisation" } else { "discourse-order" })),
                ("note", json!(if settle { format!("{}, already the commonest arrangement, became the usual one; the others now mark emphasis", order) }
                    else { format!("with the case endings carrying who did what, the order came to follow topic and focus, and {} stopped being the usual one", order) })),
                ("analogue", json!(if settle { "Russian keeps a free order with SVO as its neutral arrangement; Old Russian\u{2019}s was freer" }
                    else { "Hungarian places the focused phrase straight before the verb and the topic first, so no order of subject, verb and object is basic" }))]));
            current.insert("dominant".into(), json!(settle));
        }
    }

    // 1d. verb fronting
    let cats = paradigm.map(|p| &p.categories);
    let agrees = cats.map_or(0, |c| c.persons.len()) >= 3 && cats.map_or(true, |c| c.kind != "isolating");
    if s_of(&current, "order") == Some("SVO") && s_of(&current, "freedom") != Some("rigid") && agrees && !has_order_event(&events)
        && rng.bool(jsmath::min(0.3, 0.07 * (span / 1000.0) * rate)) {
        events.push(ev(vec![("year", json!(at(0.5))), ("parameter", json!("order")), ("from", json!("SVO")), ("to", json!("VSO")), ("cause", json!("verb-fronting")),
            ("note", json!("with the verb carrying the subject's person, the subject was often left out or put after it, and verb-first became the usual order")),
            ("analogue", json!("Welsh and Irish put the verb first (Welsh gwelodd y dyn y ci, \"saw the man the dog\"), as Classical Arabic and Berber do"))]));
        current.insert("order".into(), json!("VSO"));
        current.insert("headFinal".into(), json!(false));
    }

    // 1e. subject fronting: verb-first back to SVO, from its own stream
    let vfirst = matches!(s_of(&current, "order"), Some("VSO" | "VOS"));
    if vfirst && !has_order_event(&events) && derive(&[&rng.label, "subject-fronting"]).bool(jsmath::min(0.6, 0.27 * (span / 1000.0) * rate)) {
        events.push(ev(vec![("year", json!(at(0.55))), ("parameter", json!("order")), ("from", current.get("order").cloned().unwrap()), ("to", json!("SVO")),
            ("cause", json!("subject-fronting")),
            ("note", json!("the subject, usually the topic, came to stand before the verb, and subject-first became the usual order")),
            ("analogue", json!("Classical Arabic was verb-first; its spoken descendants put the subject first (Egyptian Arabic il-walad shaaf il-kalb, \"the boy saw the dog\"), as Coptic did after Egyptian"))]));
        current.insert("order".into(), json!("SVO"));
        current.insert("headFinal".into(), json!(false));
    }

    // 1f. object after the verb, SOV to SVO, from its own stream
    let few_cases = child_cases.map_or(0.0, |c| c.share) < 0.5;
    if s_of(&current, "order") == Some("SOV") && !has_order_event(&events)
        && derive(&[&rng.label, "object-after-verb"]).bool(jsmath::min(0.6, (if few_cases { 0.12 } else { 0.04 }) * (span / 1000.0) * rate)) {
        events.push(ev(vec![("year", json!(at(0.6))), ("parameter", json!("order")), ("from", json!("SOV")), ("to", json!("SVO")),
            ("cause", json!("object-postposing")),
            ("note", json!("heavy and newly mentioned objects were put after the verb until that became their usual place")),
            ("analogue", json!("Latin was verb-last and its descendants put the object after the verb; Old English moved the same way"))]));
        current.insert("order".into(), json!("SVO"));
        current.insert("headFinal".into(), json!(false));
    }

    // 1c. Jespersen's cycle, and the question
    let isolating = cats.is_some_and(|c| c.kind == "isolating");
    let open = |steps: Option<&'static [(&'static str, f64)]>| -> Vec<(&'static str, f64)> {
        steps.unwrap_or(&[]).iter().filter(|x| !isolating || !AFFIXAL.contains(&x.0)).copied().collect()
    };
    let neg = current.get("negation").filter(|v| truthy(Some(v))).map(|v| v.js_str());
    if let Some(neg) = neg {
        let neg_steps = open(if current["negation"].is_string() { neg_step(&neg) } else { None });
        let neg_open: f64 = neg_steps.iter().fold(0.0, |s, x| s + x.1);
        if !neg_steps.is_empty() && rng.bool(jsmath::min(0.6, 0.12 * neg_pace(&neg) * neg_open * (span / 1000.0) * rate)) {
            let to2 = rng.pick_weighted(&neg_steps, |x| x.1).unwrap().0;
            events.push(ev(vec![("year", json!(at(0.55))), ("parameter", json!("negation")), ("from", json!(neg)), ("to", json!(to2)), ("cause", json!("negative-cycle")),
                ("note", json!(format!("negation moved from {} to {}", negation(&neg).unwrap().label, negation(to2).unwrap().label))),
                ("analogue", json!("French: Old French \"jeo ne di\", Modern \"je ne dis pas\", colloquial \"je dis pas\" (Jespersen\u{2019}s cycle)"))]));
            current.insert("negation".into(), json!(to2));
        }
    }
    let polar = current.get("polar").filter(|v| truthy(Some(v))).map(|v| v.js_str());
    if let Some(polar) = polar {
        let steps = open(if current["polar"].is_string() { q_step(&polar) } else { None });
        if !steps.is_empty() && rng.bool(jsmath::min(0.4, 0.08 * q_pace(&polar).unwrap_or(1.0) * (span / 1000.0) * rate)) {
            let to2 = rng.pick_weighted(&steps, |x| x.1).unwrap().0;
            events.push(ev(vec![("year", json!(at(0.6))), ("parameter", json!("polar")), ("from", json!(polar)), ("to", json!(to2)), ("cause", json!("question-marking")),
                ("note", json!(format!("yes-no questions moved from {} to {}", question(&polar).unwrap().label, question(to2).unwrap().label))),
                ("analogue", json!("Spoken Spanish and Portuguese ask by intonation alone; Turkish m\u{131} is a particle on its way to an ending"))]));
            current.insert("polar".into(), json!(to2));
        }
    }

    // 2. contact
    for a in areal {
        let w = contact_weight(a, rate);
        let Some(donor) = a.get("donorSyntax").filter(|d| truthy(Some(d))).and_then(|d| d.as_object()) else { continue };
        if !(w > 0.0) { continue; }
        let mut moved = 0;
        let year_of = |a: &Value| a.get("year").filter(|y| !y.is_null()).cloned().unwrap_or_else(|| json!(at(0.5)));
        let pressure = areal_order_pressure(Some(donor), Some(&current));
        if let Some(pr) = pressure {
            if rng.bool(jsmath::min(0.5, 0.15 * w)) {
                let mut e = vec![("year", year_of(a)), ("parameter", json!("order")), ("from", current.get("order").cloned().unwrap_or(Value::Null)),
                    ("to", pr.get("order").cloned().unwrap_or(Value::Null)), ("cause", json!("areal"))];
                if let Some(f) = a.get("from") { e.push(("donor", f.clone())); }
                e.push(("note", pr["note"].clone()));
                e.push(("analogue", pr["analogue"].clone()));
                events.push(ev(e));
                if let Some(v) = pr.get("order") { current.insert("order".into(), v.clone()); }
                if let Some(v) = pr.get("headFinal") { current.insert("headFinal".into(), v.clone()); }
                moved += 1;
            }
        }
        for (key, p) in CONTACT_PARAMS {
            if moved >= 3 { break; }
            let theirs = if s_of(donor, key) == Some("mixed") { order_of_map(donor, key) } else { donor.get(key).cloned() };
            let ours = current.get(key).cloned();
            let (Some(theirs), Some(ours)) = (theirs.filter(|v| !v.is_null()), ours.filter(|v| !v.is_null())) else { continue };
            if theirs == ours || (ours.as_str() == Some("mixed") && order_of_map(&current, key).as_ref() == Some(&theirs)) { continue; }
            if (key == "negation" || key == "polar") && (is_affixal(&theirs) || is_affixal(&ours)) { continue; }
            if !rng.bool(jsmath::min(0.6, p * w)) { continue; }
            let mut e = vec![("year", year_of(a)), ("parameter", json!(key)), ("from", ours.clone()), ("to", theirs.clone()), ("cause", json!("areal"))];
            if let Some(f) = a.get("from") { e.push(("donor", f.clone())); }
            e.push(("note", json!(format!("{} as the neighbouring language has it", contact_label(key)))));
            e.push(("analogue", json!(contact_analogue(key))));
            events.push(ev(e));
            current.insert(key.into(), theirs);
            current.shift_remove(&format!("{}Was", key));
            moved += 1;
        }
    }

    // 3. realignment of the correlates
    let hf = match current.get("headFinal").filter(|v| !v.is_null()) {
        Some(v) => truthy(Some(v)),
        None => basic_order(&tpl(current.get("order"))).is_some_and(|o| o.head_final),
    };
    let side = if hf { "final" } else { "initial" };
    let mut moves: Vec<Move> = vec![];
    for (key, spec) in CORRELATES {
        let Some(has) = current.get(*key).filter(|v| truthy(Some(v))).map(|v| v.js_str()) else { continue };
        if has == "mixed" { continue; }
        let (expected, other) = if hf { (spec.ov, spec.vo) } else { (spec.vo, spec.ov) };
        let usual = if has == expected { harmonic_p(spec, hf) } else { 1.0 - harmonic_p(spec, hf) };
        let toward = if has == expected { other } else { expected };
        moves.push(Move { key, to: if spec.mixed.is_some_and(|m| m != 0.0) { "mixed".into() } else { toward.to_string() }, toward: toward.to_string(),
            realign: has != expected, clash: has != expected && usual < 0.25, has, p: (1.0 - usual) * 0.30 * (if usual < 0.25 { 4.0 } else { 1.0 }) * (span / 1000.0) * rate });
    }
    moves.sort_by(|a, b| crate::js::ord(b.p - a.p));
    let mut realigned = 0;
    for m in &moves {
        // a second move only for an order that all but never goes with this word order, as after a change of it
        if realigned > 0 && !m.clash { continue; }
        if !rng.bool(jsmath::min(if m.clash { 0.85 } else { 0.5 }, m.p)) { continue; }
        let spec = correlate(m.key).unwrap();
        let year = at(0.3 + rng.next() * 0.6);
        let note = if m.to == "mixed" {
            format!("{}: {} came into use beside {}, {}; both orders now stand", spec.label, m.toward, m.has,
                if m.realign { format!("as a head-{} grammar has it", side) } else { format!("against the commoner pattern for a head-{} grammar", side) })
        } else if m.realign { format!("{} realigning with a head-{} grammar", spec.label, side) }
        else { format!("{} moved against the commoner pattern for a head-{} grammar", spec.label, side) };
        events.push(ev(vec![("year", json!(year)), ("parameter", json!(m.key)), ("from", json!(m.has)), ("to", json!(m.to)),
            ("cause", json!(if m.realign { "realignment" } else { "drift" })), ("note", json!(note)),
            ("analogue", json!(if m.to == "mixed" { "Latin adjectives and possessors stood on either side of the noun; Romance settled them after it" } else { spec.note }))]));
        current.insert(m.key.into(), json!(m.to));
        if m.to == "mixed" { current.insert(format!("{}Was", m.key), json!(m.has)); }
        realigned += 1;
        if realigned >= 2 { break; }
    }

    // an order in variation settles
    for (key, spec) in CORRELATES {
        let Some(mixed) = spec.mixed.filter(|m| *m != 0.0) else { continue };
        if s_of(&current, key) != Some("mixed") { continue; }
        let pp = harmonic_p(spec, hf);
        // but where the old order was the odd one out for this word order, it is on its way out: it
        // settles sooner and mostly for the harmonic one (or half a world's adpositions stayed in two minds)
        let expected = if hf { spec.ov } else { spec.vo };
        let leaving = s_of(&current, &format!("{}Was", key)).is_some_and(|w| w != expected);
        let r = 0.5 * 2.0 * 0.30 * pp * (1.0 - pp) * ((1.0 - mixed) / mixed) * (if leaving { 3.0 } else { 1.0 }) * rate;
        if !rng.bool(1.0 - jsmath::exp(-r * (span / 1000.0))) { continue; }
        let to2 = if leaving { if rng.bool(0.9) { expected } else if hf { spec.vo } else { spec.ov } }
            else if rng.bool(0.5) { spec.ov } else { spec.vo };
        let was = order_of_map(&current, key);
        let was_s = tpl(was.as_ref());
        let year = at(0.5 + rng.next() * 0.45);
        let note = if was.as_ref().and_then(|w| w.as_str()) == Some(to2) { format!("{}: {} won out again", spec.label, to2) }
            else { format!("{}: {} became the usual order, {} giving way", spec.label, to2, was_s) };
        events.push(ev(vec![("year", json!(year)), ("parameter", json!(key)), ("from", json!("mixed")), ("to", json!(to2)), ("cause", json!("settled")),
            ("note", json!(note)), ("analogue", json!(spec.note))]));
        current.insert((*key).into(), json!(to2));
        current.insert(format!("{}Was", key), Value::Null);
    }

    // 4. numeral and demonstrative
    for key in ["numeral", "demonstrative"] {
        let Some(hv) = current.get(key).filter(|v| truthy(Some(v))).cloned() else { continue };
        let (after, before) = if key == "numeral" { ("NNum", "NumN") } else { ("NDem", "DemN") };
        let has_after = hv.as_str() == Some(after);
        let pulled = s_of(&current, "adjective") == Some("AdjN") && has_after;
        // the noun-first side pulls the numeral back (WALS 87A by 89A: 510 NAdj-NNum against 168 NAdj-NumN; drift.js)
        let pulled_back = key == "numeral" && s_of(&current, "adjective") == Some("NAdj") && hv.as_str() == Some(before);
        if !rng.bool(jsmath::min(0.4, (if pulled { 0.25 } else if pulled_back { 0.09 } else { 0.03 }) * (span / 1000.0) * rate)) { continue; }
        let to2 = if has_after { before } else { after };
        let year = at(0.4 + rng.next() * 0.5);
        events.push(ev(vec![("year", json!(year)), ("parameter", json!(key)), ("from", hv), ("to", json!(to2)), ("cause", json!(if pulled || pulled_back { "realignment" } else { "drift" })),
            ("note", json!(format!("the {} moved {} the noun{}", key, if to2 == before { "before" } else { "after" }, if pulled { ", where the adjective already stood" } else if pulled_back { ", as the adjective stood after it" } else { "" }))),
            ("analogue", json!(if pulled { "Amharic: adjective, numeral and demonstrative all before the noun, where Ge\u{2019}ez mostly had them after" }
                else if pulled_back { "three in four of Earth\u{2019}s noun-adjective languages put the numeral after the noun too (WALS 87A by 89A)" }
                else if key == "demonstrative" && to2 == before { "Late Latin ille settled before the noun on its way to the Romance articles" }
                else { "these orders follow neighbours more than the verb (Dryer): they move slowly, mostly under contact" }))]));
        current.insert(key.into(), json!(to2));
    }

    events.sort_by(|a, b| crate::js::ord(year_num(a) - year_num(b)));
    events
}

/// An event's year as `a.year - b.year` reads it.
fn year_num(e: &Value) -> f64 {
    match e.get("year") { Some(Value::Number(n)) => n.as_f64().unwrap(), Some(Value::Null) => 0.0, Some(Value::Bool(b)) => if *b { 1.0 } else { 0.0 }, _ => f64::NAN }
}

/// `applySyntaxChanges(parentSyntax, events)`: the events folded onto the parent's syntax.
pub fn apply_syntax_changes(parent: Option<&Map<String, Value>>, events: &[Value]) -> Option<Map<String, Value>> {
    let parent = parent?;
    let mut out = parent.clone();
    let changes: Vec<Value> = parent.get("changes").filter(|c| truthy(Some(c))).and_then(|c| c.as_array()).cloned().unwrap_or_default();
    out.insert("changes".into(), Value::Array(changes));
    for e in events {
        let param = tpl(e.get("parameter"));
        match e.get("to") { Some(t) => { out.insert(param.clone(), t.clone()); } None => { out.shift_remove(&param); } }
        if e.get("to").and_then(|t| t.as_str()) == Some("mixed") { out.insert(format!("{}Was", param), e.get("from").cloned().unwrap_or(Value::Null)); }
        else if e.get("from").and_then(|t| t.as_str()) == Some("mixed") { out.shift_remove(&format!("{}Was", param)); }
        if param == "order" {
            if let Some(o) = basic_order(&tpl(e.get("to"))) { out.insert("headFinal".into(), json!(o.head_final)); }
        }
        if param == "freedom" && e.get("to").and_then(|t| t.as_str()) != Some("free") { out.insert("dominant".into(), json!(true)); }
        if let Some(Value::Array(c)) = out.get_mut("changes") { c.push(e.clone()); }
    }
    Some(out)
}

/// `formatSyntaxChanges(events)`: the readable log.
pub fn format_syntax_changes(events: &[Value]) -> String {
    events.iter().map(|e| {
        let p = tpl(e.get("parameter"));
        let label = match p.as_str() {
            "order" => "basic order".to_string(), "freedom" => "order freedom".into(), "dominant" => "dominant order".into(), "negation" => "negation".into(),
            "polar" => "yes-no questions".into(), "numeral" => "numeral and noun".into(), "demonstrative" => "demonstrative and noun".into(),
            _ => correlate(&p).map(|c| c.label.to_string()).filter(|l| !l.is_empty()).unwrap_or(p.clone()),
        };
        format!("  c.{}  {}: {} \u{2192} {}   ({})\n      {}", crate::morphology::paradigm::pad_start(&tpl(e.get("year")), 5), label, tpl(e.get("from")), tpl(e.get("to")),
            tpl(e.get("cause")), tpl(e.get("note")))
    }).collect::<Vec<_>>().join("\n")
}
