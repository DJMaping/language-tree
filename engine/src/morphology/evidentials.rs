//! js/engine/morphology/evidentials.js: saying how you know (WALS 77A, 78A). Markers are words or bound morphs
//! ("evid:REP:...") or a cell series (NFH.<person>, or the perfect itself); each lifetime's changes are a chain at
//! Earth's shares for the language's class.
//!
//! The system (`categories.evidentials`) is a JSON object `{terms: {...}}`, as the JS spreads and compares it.
use crate::features::{word_to_ipa, word_to_ipa_stressed};
use crate::js::{stringify, JsStr, KeyOrder};
use crate::jsmath;
use crate::morphology::articles::weakened;
use crate::morphology::grammaticalisation::{affix_position, cat3, get, get_nn, get_str, grammar_entry, has_para, jstr, num, obj, reduce, GState};
use crate::morphology::paradigm::{cell_id_of, is_paradigm_entry, make_ending, parse_cell_id, Morphs, Pools};
use crate::phonology::phonotactics::{repair_hiatus, PtView};
use crate::rng::Rng;
use crate::types::{truthy, Cell, Entry, Paradigm, Rest, Word};
use indexmap::IndexSet;
use serde_json::{json, Map, Value};

pub const EVIDENTIAL_VALUES: [&str; 3] = ["none", "indirect only", "direct and indirect"];
pub const CODING_VALUES: [&str; 6] = ["none", "affix or clitic", "separate particle", "part of the tense system", "modal morpheme", "mixed"];
fn coding_label(c: &str) -> Option<&'static str> {
    match c { "affix" => Some("affix or clitic"), "particle" => Some("separate particle"), "tense" => Some("part of the tense system"), "modal" => Some("modal morpheme"), _ => None }
}

type W = &'static [(&'static str, f64)];
fn proto(cls: &str) -> Option<W> {
    Some(match cls {
        "OV" => &[("0", 0.328), ("Ip", 0.132), ("Ia", 0.274), ("Im", 0.008), ("It", 0.014), ("Dp", 0.001), ("Da", 0.12), ("Dt", 0.079), ("X", 0.044)],
        "SVO" => &[("0", 0.658), ("Ip", 0.101), ("Ia", 0.156), ("Im", 0.046), ("It", 0.005), ("Dp", 0.0), ("Da", 0.014), ("Dt", 0.018), ("X", 0.003)],
        "V1" => &[("0", 0.479), ("Ip", 0.214), ("Ia", 0.263), ("Im", 0.001), ("It", 0.0), ("Dp", 0.001), ("Da", 0.04), ("Dt", 0.002), ("X", 0.001)],
        "isolating-SVO" => &[("0", 0.867), ("Ip", 0.067), ("Dp", 0.066)],
        "isolating-other" => &[("0", 0.619), ("Ip", 0.238), ("Dp", 0.143)],
        _ => return None,
    })
}
fn term_sets(state: &str) -> Option<&'static [(&'static [&'static str], f64)]> {
    Some(match state {
        "Ip" => &[(&["REP"], 0.75), (&["INFR"], 0.25)],
        "Ia" => &[(&["REP"], 0.55), (&["INFR"], 0.25), (&["REP", "INFR"], 0.2)],
        "Dp" => &[(&["DIR", "REP"], 1.0)],
        "Da" => &[(&["DIR", "REP"], 0.4), (&["DIR", "INFR"], 0.25), (&["DIR", "REP", "INFR"], 0.35)],
        _ => return None,
    })
}
struct Loss { lost_p: f64, lost_a: f64, lost_m: f64, dir_lost: f64, past_plain: f64, mix_lost_a: f64, particle_join: f64 }
const LOSS: Loss = Loss { lost_p: 0.448, lost_a: 0.196, lost_m: 0.594, dir_lost: 0.03, past_plain: 0.05, mix_lost_a: 0.367, particle_join: 0.519 };
struct Gain { rise: f64, perfect: f64, bond: f64, dir: f64, modal: f64 }
fn gain(ec: &str) -> Gain {
    let g = |rise, perfect, bond, dir, modal| Gain { rise, perfect, bond, dir, modal };
    match ec {
        "OV" => g(0.362, 0.064, 0.433, 0.025, 0.052),
        "V1" => g(0.311, 0.002, 0.247, 0.009, 0.006),
        "free" => g(0.252, 0.007, 0.218, 0.026, 0.295),
        "isolating-SVO" => g(0.069, 0.0, 0.0, 0.478, 0.0),
        "isolating-other" => g(0.276, 0.0, 0.0, 0.287, 0.0),
        _ => g(0.116, 0.007, 0.308, 0.005, 0.256),
    }
}
const STEP: f64 = 250.0;
const DIRECT_SHARE: f64 = 0.88;

pub struct EvSource { pub glosses: &'static [&'static str], pub attested: &'static str }
pub fn evidential_source(term: &str) -> &'static EvSource {
    const REP: EvSource = EvSource { glosses: &["say", "tell", "speak"], attested: "Lhasa Tibetan reportative from \"say\"; Quechua -si; Estonian -vat" };
    const INFR: EvSource = EvSource { glosses: &["seem", "think"], attested: "inferentials from \"seem\" and \"think\"; Shipibo -bira" };
    const DIR: EvSource = EvSource { glosses: &["see"], attested: "direct-evidence markers from \"see\"; Quechua -mi" };
    match term { "REP" => &REP, "INFR" => &INFR, _ => &DIR }
}
/// EVIDENTIAL_SOURCES as the JS object (for the parity export).
pub fn sources_value() -> Value {
    Value::Object(["REP", "INFR", "DIR"].iter().map(|k| { let s = evidential_source(k); (k.to_string(), json!({"glosses": s.glosses, "attested": s.attested})) }).collect())
}

fn is_head_final_order(order: Option<&str>) -> bool { matches!(order.unwrap_or(""), "SOV" | "OSV" | "OVS") }

/// `evidClass(type, syntax)`.
pub fn evid_class(kind: Option<&str>, syntax: Option<&Value>) -> &'static str {
    let order = get_str(syntax, "order");
    if kind == Some("isolating") { return if order == Some("SVO") { "isolating-SVO" } else { "isolating-other" }; }
    if get(syntax, "dominant") == Some(&Value::Bool(false)) { return "free"; }
    let hf = match get_nn(syntax, "headFinal") { Some(v) => truthy(Some(v)), None => is_head_final_order(order) };
    if hf { return "OV"; }
    if order == Some("SVO") { "SVO" } else { "V1" }
}

fn terms_of(sys: Option<&Value>) -> Map<String, Value> { get(sys, "terms").and_then(|t| t.as_object()).cloned().unwrap_or_default() }
fn t_get<'a>(t: &'a Map<String, Value>, k: &str) -> Option<&'a Value> { t.get(k).filter(|v| truthy(Some(v))) }

/// `evidentialState(sys)` over the terms.
fn state_of_terms(t: &Map<String, Value>) -> &'static str {
    let ind: Vec<&str> = ["REP", "INFR", "NFH"].into_iter().filter(|k| t_get(t, k).is_some()).collect();
    if ind.is_empty() { return "0"; }
    let codings: IndexSet<String> = ind.iter().map(|k| jstr(t[*k].get("coding"))).collect();
    let dir = t_get(t, "DIR").is_some();
    let has = |c: &str| codings.contains(c);
    if has("tense") && codings.len() > 1 { return "X"; }
    if has("tense") { return if dir { "Dt" } else { "It" }; }
    if has("modal") { return "Im"; }
    if has("affix") { return if dir { "Da" } else { "Ia" }; }
    if dir { "Dp" } else { "Ip" }
}
/// `evidentialState(sys)`.
pub fn evidential_state(sys: Option<&Value>) -> &'static str { state_of_terms(&terms_of(sys)) }

/// `drawEvidentialSpec(rng, {type, order}, declared)`: `{spec, reason}`.
pub fn draw_evidential_spec(rng: &mut Rng, kind: Option<&str>, order: Option<&str>, declared: &Value) -> Value {
    let head_final = is_head_final_order(order);
    let mut syn = Map::new();
    if let Some(o) = order { syn.insert("order".into(), json!(o)); }
    syn.insert("headFinal".into(), json!(head_final));
    let cls = evid_class(kind, Some(&Value::Object(syn)));
    let w = proto(cls).unwrap_or_else(|| proto("SVO").unwrap());
    let drawn = rng.pick_weighted(w, |k| k.1).unwrap().0;
    let u = rng.next();
    let dec = declared.get("evidentials");
    let state: String = if dec.and_then(|d| d.as_str()) == Some("none") { "0".into() }
        else if dec.is_some_and(|d| truthy(Some(d))) && w.iter().any(|(k, _)| *k == dec.unwrap().js_str()) { dec.unwrap().js_str() }
        else { drawn.into() };
    let mut terms: Vec<&str> = vec![];
    if let Some(sets) = term_sets(&state) {
        let mut acc = 0.0;
        for (ts, wt) in sets { acc += wt; if u < acc { terms = ts.to_vec(); break; } }
        if terms.is_empty() { terms = sets[sets.len() - 1].0.to_vec(); }
    }
    let reason = if state == "0" { "no evidentials, as about two languages in five".to_string() } else {
        let d = match state.as_str() {
            "Ip" => "a particle for what one did not see", "Ia" => "an ending for what one did not see", "Im" => "a modal for hearsay",
            "It" => "a past of its own for what one did not see", "Dp" => "particles for seen and unseen", "Da" => "endings for seen and unseen",
            "Dt" => "a past for what one did not see, the plain past for what one saw", "X" => "a past for the unseen and a hearsay ending", _ => "undefined",
        };
        format!("{}, drawn at Earth's rates", d)
    };
    json!({"spec": {"state": state, "terms": terms}, "reason": reason})
}

// --- forms ------------------------------------------------------------------------------------------------------

fn live<'a>(entries: &'a [Entry], gloss: &str, pos: Option<&str>) -> Option<&'a Entry> {
    entries.iter().find(|e| e.gloss == gloss && pos.map_or(true, |p| e.pos == p) && !e.retired() && !has_para(e) && !e.form.is_empty())
}
fn source_for<'a>(entries: &'a [Entry], term: &str) -> Option<&'a Entry> {
    evidential_source(term).glosses.iter().find_map(|g| live(entries, g, Some("v")))
}

/// `makeMarker(term, source, pt, {bound, year})`.
pub fn make_marker(term: &str, source: &Entry, pt: &PtView, bound: Option<&str>, year: Value) -> Entry {
    let form = match bound { Some(b) => reduce(&source.form, b), None => weakened(&source.form, pt) };
    let gloss = match term { "REP" => "reportative (\"they say\")", "INFR" => "inferential (\"it seems\")", "DIR" => "direct (\"I saw\")", _ => "undefined" };
    let cline = match term { "REP" => json!("reportative-from-say"), "INFR" => json!("inferential-from-seem"), "DIR" => json!("direct-from-see"), _ => Value::Null };
    let mut rest = Rest::new();
    rest.insert("evidential".into(), json!(term));
    rest.insert("bound".into(), bound.map_or(Value::Null, |b| json!(b)));
    rest.insert("paradigm".into(), json!({"cls": "evid", "cell": term, "stem": source.id, "stemGloss": source.gloss}));
    let mut gf = Map::new();
    gf.insert("lexeme".into(), json!(source.id));
    gf.insert("gloss".into(), json!(source.gloss));
    gf.insert("year".into(), year);
    gf.insert("cline".into(), cline);
    gf.insert("attested".into(), json!(evidential_source(term).attested));
    rest.insert("grammaticalisedFrom".into(), Value::Object(gf));
    let id = format!("evid:{}:{}{}", term, source.id, if bound.is_some() { ":b" } else { "" });
    grammar_entry(id, form, gloss.into(), "part", false, jsmath::max(1.0, source.rank), None, pt, false, rest)
}

fn particle_position(syntax: Option<&Value>, head_final: Option<bool>) -> &'static str {
    match get_str(syntax, "polar") {
        Some("particle-final") => "final", Some("particle-second") => "second", Some("particle-initial") => "initial",
        _ => {
            let hf = match get_nn(syntax, "headFinal") { Some(v) => truthy(Some(v)), None => head_final.unwrap_or(false) };
            if hf { "final" } else { "second" }
        }
    }
}

/// What buildEvidentialSystem returns (system None: null).
pub struct EvBuilt { pub entries: Vec<Entry>, pub system: Option<Value> }

/// `buildEvidentialSystem(entries, paradigm, spec, {pools, phonotactics, type, morphs, headFinal, rng})`. Writes the
/// NFH cells into `paradigm.classes[cls].cells` as the JS does.
#[allow(clippy::too_many_arguments)]
pub fn build_evidential_system(entries: &[Entry], mut paradigm: Option<&mut Paradigm>, spec: Option<&Value>, pools: &Pools, pt: &PtView, kind: Option<&str>, morphs: Option<&Morphs>, head_final: Option<bool>, rng: &mut Rng) -> EvBuilt {
    let Some(spec) = spec.filter(|s| truthy(Some(s)) && get_str(Some(s), "state") != Some("0")) else { return EvBuilt { entries: entries.to_vec(), system: None } };
    let mut out: Vec<Entry> = entries.to_vec();
    let mut terms = Map::new();
    let state = jstr(spec.get("state"));
    let coding: Option<&str> = match state.as_str() { "Ip" | "Dp" => Some("particle"), "Ia" | "Da" => Some("affix"), _ => None };
    let bound = if coding == Some("affix") { Some(affix_position(Some(pt))) } else { None };
    let spec_terms: Vec<String> = spec.get("terms").and_then(|t| t.as_array()).map(|a| a.iter().map(|x| x.js_str()).collect()).unwrap_or_default();
    for t in &spec_terms {
        let Some(src) = source_for(&out, t) else { continue };
        let m = make_marker(t, src, pt, bound, Value::Null);
        let mut o = Map::new();
        o.insert("coding".into(), coding.map_or(Value::Null, |c| json!(c)));
        o.insert("marker".into(), json!(m.id));
        o.insert("position".into(), if coding == Some("particle") { json!(particle_position(None, head_final)) } else { Value::Null });
        o.insert("source".into(), json!(src.gloss));
        o.insert("since".into(), Value::Null);
        out.push(m);
        terms.insert(t.clone(), Value::Object(o));
    }
    let persons: Vec<String> = paradigm.as_ref().map(|p| p.categories.persons.iter().filter(|p| !p.contains('>')).cloned().collect()).unwrap_or_default();
    let prefix = paradigm.as_ref().is_some_and(|p| p.categories.person_position == "prefix");
    if ["It", "Dt", "X"].contains(&state.as_str()) && kind != Some("isolating") && !persons.is_empty() {
        let paradigm = paradigm.as_deref_mut().unwrap();
        let mut morph = make_ending(pools, rng, false);
        let classes: Vec<String> = paradigm.classes.keys().cloned().collect();
        for cls in classes {
            if paradigm.classes[&cls].pos != "v" { continue; }
            let ex = paradigm.classes[&cls].exemplar_id.clone();
            let Some(stem) = out.iter().find(|e| ex.as_deref() == Some(e.id.as_str())).filter(|e| !e.form.is_empty()).cloned() else { continue };
            for p in &persons {
                let empty: Word = vec![];
                let person = morphs.and_then(|m| m.person.get(p)).unwrap_or(&empty);
                let form = repair_hiatus(&if prefix { cat3(person, &stem.form, &morph) } else { cat3(&stem.form, &morph, person) }, Some(pt));
                let cell = format!("NFH.{}", p);
                let mut rest = Rest::new();
                rest.insert("paradigm".into(), json!({"cls": cls, "cell": cell, "stem": stem.id, "stemGloss": stem.gloss}));
                let e = grammar_entry(cell_id_of(&cls, &cell), form.clone(), format!("{}.{}", stem.gloss, cell), "v", true, jsmath::max(1.0, stem.rank), Some(Some(cls.clone())), pt, stem.irregular, rest);
                let mut crest = Rest::new();
                crest.insert("ending".into(), json!(word_to_ipa(&morph)));
                let c = Cell { ipa: e.ipa.clone(), key: Some(word_to_ipa_stressed(&form)), form, rest: crest,
                    key_order: KeyOrder(Some(vec!["ending".to_string(), "form".into(), "ipa".into(), "key".into()].into())) };
                out.push(e);
                paradigm.classes.get_mut(&cls).unwrap().cells.insert(cell, c);
            }
            if morphs.is_none() { morph = make_ending(pools, rng, false); }
        }
        terms.insert(if state == "X" { "INFR" } else { "NFH" }.into(), json!({"coding": "tense", "marker": null, "slot": "NFH", "source": null, "since": null}));
        if state != "It" { terms.insert("DIR".into(), json!({"coding": "tense", "marker": null, "slot": "PST", "byContrast": true, "source": null, "since": null})); }
        if state == "X" {
            if let Some(src) = source_for(&out, "REP") {
                let m = make_marker("REP", src, pt, Some(affix_position(Some(pt))), Value::Null);
                terms.insert("REP".into(), json!({"coding": "affix", "marker": m.id, "source": src.gloss, "since": null}));
                out.push(m);
            }
        }
    }
    let sbjv = paradigm.as_ref().is_some_and(|p| get_str(get(p.categories.rest.get("moods"), "irrealis"), "series") == Some("SBJV"));
    if state == "Im" && sbjv { terms.insert("REP".into(), json!({"coding": "modal", "marker": null, "slot": "IRR", "source": null, "since": null})); }
    if terms.is_empty() { EvBuilt { entries: entries.to_vec(), system: None } } else { EvBuilt { entries: out, system: Some(json!({"terms": Value::Object(terms)})) } }
}

// --- change -----------------------------------------------------------------------------------------------------

fn note(step: &str) -> (&'static str, &'static str) {
    match step {
        "rise" => ("a word for \"they say\" or \"it seems\" came into use beside the verb", "Lhasa Tibetan reportative from zer \"say\""),
        "bond" => ("the evidential particle bonded to the verb as an ending", "Quechua -mi and -si are clitics; many Tibeto-Burman particles became suffixes"),
        "dir-rise" => ("a marker for what the speaker saw came into use", "Quechua -mi \"I saw it\""),
        "dir-lost" => ("the marker for what the speaker saw fell out of use", "direct markers are the first to go (Aikhenvald)"),
        "lost" => ("the evidentials fell out of use", "evidential particles are often lost and renewed"),
        "reanalyse-perfect" => ("the perfect came to mean \"it seems\" or \"it is said\": a past for what one did not see", "Turkish -mi\u{15f}, Bulgarian and Macedonian, Georgian: the perfect turned non-firsthand"),
        "past-plain" => ("the non-firsthand past became an ordinary past", "a non-firsthand past can lose its evidential sense (Persian, in part)"),
        "modal" => ("a modal form came to report hearsay", "German soll \"is said to\", the Latvian oblique mood"),
        _ => ("", ""),
    }
}

fn outgoing(s: &str, ec: &str, perfect: bool, sbjv: bool) -> Vec<(&'static str, f64, &'static str)> {
    let g = gain(ec);
    let affixing = !ec.starts_with("isolating");
    let l = &LOSS;
    let perf = if perfect { jsmath::min(0.5, g.perfect) } else { 0.0 };
    match s {
        "0" => vec![("Ip", g.rise, "rise"), ("Im", if sbjv { g.modal } else { 0.0 }, "modal"), ("PERF", perf, "reanalyse-perfect")],
        "Ip" => vec![("Ia", if affixing { g.bond } else { 0.0 }, "bond"), ("Dp", g.dir * (if affixing { 0.25 } else { 1.0 }), "dir-rise"), ("X", perf, "reanalyse-perfect"), ("0", l.lost_p, "lost")],
        "Ia" => vec![("Da", g.dir, "dir-rise"), ("X", perf, "reanalyse-perfect"), ("0", l.lost_a, "lost")],
        "Im" => vec![("0", l.lost_m, "lost")],
        "It" => vec![("Dt", g.dir, "dir-rise"), ("0", l.past_plain, "past-plain")],
        "Dp" => vec![("Ip", l.dir_lost, "dir-lost"), ("Da", if affixing { g.bond } else { 0.0 }, "bond"), ("0", l.lost_p, "lost")],
        "Da" => vec![("Ia", l.dir_lost, "dir-lost"), ("0", l.lost_a * 0.15, "lost")],
        "Dt" => vec![("X", l.particle_join * g.rise, "rise"), ("0", l.past_plain, "past-plain"), ("It", l.dir_lost * 0.3, "dir-lost")],
        "X" => vec![("Dt", l.mix_lost_a, "lost"), ("Ia", l.past_plain, "past-plain")],
        _ => vec![],
    }
}

/// `planEvidentials(state, rng, {from, to, rate, pending})`.
pub fn plan_evidentials(st: &GState, rng: &mut Rng, from: f64, to: Option<f64>, rate: f64, pending: &[Value]) -> Vec<Value> {
    let Some(cats) = st.categories.filter(|c| truthy(Some(c))) else { return vec![] };
    let years = jsmath::max(0.0, to.unwrap_or(from) - from);
    let empty = json!({});
    let ec = evid_class(get_str(Some(cats), "type"), Some(st.syntax.filter(|s| truthy(Some(s))).unwrap_or(&empty)));
    let mut s: &str = evidential_state(cats.get("evidentials"));
    let tenses: Vec<String> = cats.get("tenses").and_then(|t| t.as_array()).map(|a| a.iter().map(|x| x.js_str()).collect()).unwrap_or_default();
    let has_t = |t: &str| tenses.iter().any(|x| x == t);
    let perfect_now = has_t("PRF") || has_t("PFV");
    let perfect_pending = pending.iter().find(|g| matches!(get_str(Some(g), "cell"), Some("PRF") | Some("PFV")));
    let sbjv = get_str(get(get(Some(cats), "moods"), "irrealis"), "series") == Some("SBJV");
    let mut events = vec![];
    let mut t = 0.0;
    while t < years {
        let dt = jsmath::min(STEP, years - t);
        let k = (dt / 1000.0) * rate;
        let year = jsmath::round(from + t + dt * rng.float(0.2, 0.8));
        let perfect = perfect_now || perfect_pending.is_some_and(|p| num(p.get("year")) <= year);
        let r = rng.next();
        let mut acc = 0.0;
        for (to0, p, step) in outgoing(s, ec, perfect, sbjv) {
            if p == 0.0 || p.is_nan() { continue; }
            acc += p * k;
            if r >= acc { continue; }
            let next = if to0 == "PERF" { if rng.bool(DIRECT_SHARE) { "Dt" } else { "It" } } else { to0 };
            let (n, a) = note(step);
            let mut ev = obj(json!({"kind": "evidential", "step": step, "from": s, "to": next, "year": year, "note": n, "attested": a}));
            if step == "rise" { ev.insert("term".into(), json!(if rng.bool(0.75) { "REP" } else { "INFR" })); }
            if step == "reanalyse-perfect" {
                let prf = has_t("PRF") || perfect_pending.and_then(|p| get_str(Some(p), "cell")) == Some("PRF");
                ev.insert("slot".into(), json!(if prf { "PRF" } else { "PFV" }));
            }
            events.push(Value::Object(ev));
            s = next;
            break;
        }
        t += STEP;
    }
    events
}

/// What applyEvidentials returns (`categories` None: null).
pub struct EvApplied { pub entries: Vec<Entry>, pub applied: Vec<Value>, pub made: Vec<String>, pub categories: Option<Value> }

fn cell_starts(out: &[Entry], slot: &str) -> bool {
    let pre = format!("{}.", slot);
    out.iter().any(|e| is_paradigm_entry(e) && parse_cell_id(&e.id).1.unwrap_or("").starts_with(&pre))
}

/// `applyEvidentials(entries, events, {phonotactics, categories, syntax})`.
pub fn apply_evidentials(entries: &[Entry], events: &[Value], pt: &PtView, categories: Option<&Value>, syntax: Option<&Value>) -> EvApplied {
    let sys0 = get(categories, "evidentials").filter(|s| truthy(Some(s)));
    let mut out: Vec<Entry> = entries.to_vec();
    let mut changed = false;
    let mut terms: Map<String, Value> = terms_of(sys0);
    let mut applied: Vec<Value> = vec![];
    let mut made: Vec<String> = vec![];
    let sbjv = get_str(get(get(categories, "moods"), "irrealis"), "series") == Some("SBJV");

    fn drop(out: &mut Vec<Entry>, changed: &mut bool, terms: &mut Map<String, Value>, keys: &[String]) {
        for k in keys {
            if let Some(m) = terms.get(k).and_then(|t| t.get("marker")).filter(|m| truthy(Some(m))) {
                let id = m.js_str();
                out.retain(|e| e.id != id);
                *changed = true;
            }
            terms.shift_remove(k);
        }
    }
    let add_marker = |out: &mut Vec<Entry>, changed: &mut bool, made: &mut Vec<String>, terms: &mut Map<String, Value>, term: &str, coding: &str, year: Value| -> bool {
        let Some(src) = source_for(out, term).cloned() else { return false };
        let bound = if coding == "affix" { Some(affix_position(Some(pt))) } else { None };
        let m = make_marker(term, &src, pt, bound, year.clone());
        out.retain(|e| e.id != m.id);
        *changed = true;
        made.push(m.id.clone());
        let mut o = Map::new();
        o.insert("coding".into(), json!(coding));
        o.insert("marker".into(), json!(m.id));
        o.insert("position".into(), if coding == "particle" { json!(particle_position(syntax, None)) } else { Value::Null });
        o.insert("source".into(), json!(src.gloss));
        o.insert("since".into(), year);
        out.push(m);
        terms.insert(term.into(), Value::Object(o));
        true
    };
    let keys_where = |terms: &Map<String, Value>, coding: &str| -> Vec<String> { terms.iter().filter(|(_, t)| get_str(Some(t), "coding") == Some(coding)).map(|(k, _)| k.clone()).collect() };

    for ev in events {
        let s = state_of_terms(&terms);
        if ev.get("from").and_then(|f| f.as_str()) != Some(s) { continue; }
        let affix_state = s == "Ia" || s == "Da";
        let year = ev.get("year").cloned().unwrap_or(Value::Null);
        match get_str(Some(ev), "step") {
            Some("rise") => {
                let coding = if s == "Dt" { "affix" } else { "particle" };
                let term = if s == "Dt" { "REP".to_string() } else { jstr(ev.get("term")) };
                if !add_marker(&mut out, &mut changed, &mut made, &mut terms, &term, coding, year) { continue; }
                if s == "Dt" { if let Some(nfh) = t_get(&terms, "NFH").cloned() { terms.insert("INFR".into(), nfh); terms.shift_remove("NFH"); } }
            }
            Some("bond") => {
                let mut any = false;
                for k in ["REP", "INFR", "DIR"] {
                    if get_str(terms.get(k), "coding") != Some("particle") { continue; }
                    let mid = terms[k].get("marker").map(|m| m.js_str());
                    let Some(old) = out.iter().find(|e| mid.as_deref() == Some(e.id.as_str())).cloned() else { continue };
                    let stem = old.get("paradigm").and_then(|p| p.get("stem")).map(|s| s.js_str());
                    let src = out.iter().find(|e| stem.as_deref() == Some(e.id.as_str())).cloned().unwrap_or_else(|| old.clone());
                    if src.form.is_empty() { continue; }
                    let position = affix_position(Some(pt));
                    let mut m = make_marker(k, &src, pt, Some(position), year.clone());
                    m.form = reduce(&old.form, position);
                    m.ipa = word_to_ipa(&m.form);
                    out.retain(|e| e.id != old.id && e.id != m.id);
                    changed = true;
                    made.push(m.id.clone());
                    let mut t = obj(terms[k].clone());
                    t.insert("coding".into(), json!("affix"));
                    t.insert("marker".into(), json!(m.id));
                    t.insert("position".into(), Value::Null);
                    terms.insert(k.into(), Value::Object(t));
                    out.push(m);
                    any = true;
                }
                if !any { continue; }
            }
            Some("dir-rise") => {
                if s == "It" { terms.insert("DIR".into(), json!({"coding": "tense", "marker": null, "slot": "PST", "byContrast": true, "source": null, "since": year})); }
                else if !add_marker(&mut out, &mut changed, &mut made, &mut terms, "DIR", if affix_state { "affix" } else { "particle" }, year) { continue; }
            }
            Some("dir-lost") => drop(&mut out, &mut changed, &mut terms, &["DIR".into()]),
            Some("lost") => {
                let keys = if s == "X" { keys_where(&terms, "affix") } else { terms.keys().cloned().collect() };
                drop(&mut out, &mut changed, &mut terms, &keys);
            }
            Some("reanalyse-perfect") => {
                let slot = jstr(ev.get("slot"));
                if !cell_starts(&out, &slot) { continue; }
                let key = if s == "0" { "NFH" } else { "INFR" };
                if s != "0" { terms.shift_remove("INFR"); }
                terms.insert(key.into(), json!({"coding": "tense", "marker": null, "slot": slot, "source": null, "since": year}));
                if s == "0" && get_str(Some(ev), "to") == Some("Dt") {
                    terms.insert("DIR".into(), json!({"coding": "tense", "marker": null, "slot": "PST", "byContrast": true, "source": null, "since": year}));
                }
            }
            Some("past-plain") => { let keys = keys_where(&terms, "tense"); drop(&mut out, &mut changed, &mut terms, &keys); }
            Some("modal") => {
                if !sbjv { continue; }
                terms.insert("REP".into(), json!({"coding": "modal", "marker": null, "slot": "IRR", "source": null, "since": year}));
            }
            _ => continue,
        }
        applied.push(ev.clone());
    }
    // sync
    let keys: Vec<String> = terms.keys().cloned().collect();
    for k in &keys {
        let Some(t) = terms.get(k).cloned() else { continue };
        if truthy(t.get("marker")) {
            let mid = t["marker"].js_str();
            let alive = out.iter().find(|e| e.id == mid).is_some_and(|m| !m.form.is_empty());
            if !alive {
                drop(&mut out, &mut changed, &mut terms, &[k.clone()]);
                applied.push(json!({"kind": "evidential", "step": "merged", "year": null, "note": format!("the {} marker wore away", k), "attested": ""}));
            }
        } else if get_str(Some(&t), "coding") == Some("tense") && get_str(Some(&t), "slot") != Some("PST") && !cell_starts(&out, &jstr(t.get("slot"))) {
            drop(&mut out, &mut changed, &mut terms, &[k.clone()]);
        } else if get_str(Some(&t), "coding") == Some("modal") && !sbjv {
            drop(&mut out, &mut changed, &mut terms, &[k.clone()]);
        }
    }
    if t_get(&terms, "DIR").is_some() && !["REP", "INFR", "NFH"].iter().any(|k| t_get(&terms, k).is_some()) { drop(&mut out, &mut changed, &mut terms, &["DIR".into()]); }
    if terms.is_empty() && out.iter().any(|e| truthy(e.get("evidential"))) { out.retain(|e| !truthy(e.get("evidential"))); changed = true; }
    let sys = if terms.is_empty() { Value::Null } else { json!({"terms": Value::Object(terms)}) };
    let same = stringify(&sys) == stringify(sys0.unwrap_or(&Value::Null));
    if same && !changed && applied.is_empty() { return EvApplied { entries: entries.to_vec(), applied, made, categories: None }; }
    let categories = if same { None } else {
        let mut c = obj(categories.cloned().unwrap_or(Value::Null));
        c.insert("evidentials".into(), sys);
        Some(Value::Object(c))
    };
    EvApplied { entries: out, applied, made, categories }
}

// --- reading ----------------------------------------------------------------------------------------------------

/// `chooseTerm(cats, wanted)`: `{term, ...settings}` or None (null).
pub fn choose_term(cats: Option<&Value>, wanted: &str) -> Option<Value> {
    let t = terms_of(get(cats, "evidentials"));
    let order: &[&str] = match wanted { "reported" => &["REP", "NFH"], "inferred" => &["INFR", "NFH"], "seen" => &["DIR"], _ => &[] };
    for k in order {
        if let Some(x) = t_get(&t, k) {
            let mut o = Map::new();
            o.insert("term".into(), json!(k));
            if let Some(m) = x.as_object() { for (a, b) in m { o.insert(a.clone(), b.clone()); } }
            return Some(Value::Object(o));
        }
    }
    None
}

/// `evidentialValues(state)`: WALS 77A and 78A.
pub fn evidential_values(st: &GState) -> Value {
    let t = terms_of(get(st.categories, "evidentials"));
    let alive = |k: &str| -> bool {
        let Some(x) = t_get(&t, k) else { return false };
        match x.get("marker").filter(|m| truthy(Some(m))) {
            Some(m) => { let id = m.js_str(); st.entries.iter().find(|e| e.id == id).is_some_and(|e| !e.form.is_empty()) }
            None => true,
        }
    };
    let ind: Vec<&str> = ["REP", "INFR", "NFH"].into_iter().filter(|k| alive(k)).collect();
    if ind.is_empty() { return json!({"evidentials": "none", "evidentialCoding": "none"}); }
    let dir = alive("DIR");
    let mut all = ind.clone();
    if dir { all.push("DIR"); }
    let codings: IndexSet<String> = all.iter().map(|k| jstr(t[*k].get("coding"))).collect();
    let coding = if codings.len() > 1 { "mixed" } else { coding_label(&codings[0]).unwrap_or("mixed") };
    json!({"evidentials": if dir { "direct and indirect" } else { "indirect only" }, "evidentialCoding": coding})
}

/// `describeEvidentials(cats)`.
pub fn describe_evidentials(cats: Option<&Value>) -> String {
    let Some(t) = get(get(cats, "evidentials"), "terms").filter(|t| truthy(Some(t))) else { return String::new() };
    let Some(t) = t.as_object() else { return "evidentials: ".into() };
    let say = |k: &str| match k { "REP" => "hearsay", "INFR" => "inference", "NFH" => "the unseen", "DIR" => "what one saw", _ => "undefined" };
    let how = |x: &Value| match get_str(Some(x), "coding") { Some("particle") => "a particle", Some("affix") => "an ending", Some("tense") => "a past of its own", Some("modal") => "a modal form", _ => "undefined" };
    let parts: Vec<String> = t.iter().map(|(k, x)| format!("{} by {}", say(k), if truthy(x.get("byContrast")) { "the plain past" } else { how(x) })).collect();
    format!("evidentials: {}", parts.join(", "))
}
