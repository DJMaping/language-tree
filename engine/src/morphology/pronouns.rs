//! js/engine/morphology/pronouns.js: two kinds of "we", a polite "you" (WALS 39A, 45A), and the agreement cycle
//! (subject pronouns turned clitics, then fused into the verb's persons).
//!
//! The settings (`categories.pronouns`) and events are JSON objects, as the JS builds them. A JS `same()` gives an
//! entry its source's form array itself, and `set()` compares arrays by identity; the port tracks which form each
//! entry holds by a token per array (`refs`).
use crate::features::word_to_ipa;
use crate::js::{JsStr, KeyOrder};
use crate::jsmath;
use crate::morphology::grammaticalisation::{get, get_str, grammar_entry, has_para, jstr, obj, reduce, GState};
use crate::morphology::paradigm::{cell_id_of, is_paradigm_entry, parse_cell_id};
use crate::morphology::type_measure::{subject_agreement, MState};
use crate::phonology::phonotactics::{repair_hiatus, syllabify, PtView};
use crate::rng::Rng;
use crate::types::{truthy, Entry, Rest, Word};
use crate::fx::{IndexMap, IndexSet};
use serde_json::{json, Map, Value};

pub struct PoliteStrategy { pub key: &'static str, pub label: &'static str, pub from: Option<&'static str>, pub person: &'static str, pub weight: f64, pub attested: &'static str }
pub const POLITE_STRATEGIES: &[PoliteStrategy] = &[
    PoliteStrategy { key: "plural", label: "the plural \"you\"", from: Some("you (pl)"), person: "2PL", weight: 0.45, attested: "French vous, Russian \u{432}\u{44b}, Turkish siz, Finnish te" },
    PoliteStrategy { key: "noun", label: "a noun of respect", from: None, person: "3SG", weight: 0.3, attested: "Spanish usted from vuestra merced \"your grace\", Portuguese voc\u{ea}, Polish pan \"lord\", Thai khun" },
    PoliteStrategy { key: "they", label: "\"they\"", from: Some("they"), person: "3PL", weight: 0.15, attested: "German Sie, Danish De" },
    PoliteStrategy { key: "she", label: "\"she\"", from: Some("she"), person: "3SG", weight: 0.1, attested: "Italian Lei, once \"Your Lordship\" (Vostra Signoria)" },
];
fn strategy(k: &str) -> Option<&'static PoliteStrategy> { POLITE_STRATEGIES.iter().find(|s| s.key == k) }
const RESPECT_NOUNS: [&str; 6] = ["lord", "honour", "elder", "teacher", "chief", "guest"];

pub struct SubjectHost { pub key: &'static str, pub label: &'static str, pub attested: &'static str }
pub const SUBJECT_HOSTS: &[SubjectHost] = &[
    SubjectHost { key: "verb", label: "on the verb", attested: "French je, tu, il, unstressed and never apart from the verb" },
    SubjectHost { key: "aux", label: "on the tense word before the verb", attested: "Hausa naa \"I (perfective)\", kaa \"you\"; the subject markers of the Oceanic and Kwa languages" },
    SubjectHost { key: "second", label: "after the first word of the clause", attested: "Warlpiri ngaju ka-rna \"I (present)-1SG\"; Polish my-\u{15b}my byli; the second-position clitics of Uto-Aztecan" },
];
fn host(k: &str) -> Option<&'static SubjectHost> { SUBJECT_HOSTS.iter().find(|s| s.key == k) }

/// The tables as the JS objects (for the parity export).
pub fn tables_value() -> Value {
    json!({
        "POLITE_STRATEGIES": Value::Object(POLITE_STRATEGIES.iter().map(|s| (s.key.to_string(), json!({"label": s.label, "from": s.from, "person": s.person, "weight": s.weight, "attested": s.attested}))).collect()),
        "SUBJECT_HOSTS": Value::Object(SUBJECT_HOSTS.iter().map(|s| (s.key.to_string(), json!({"label": s.label, "attested": s.attested}))).collect()),
    })
}

fn clitic_fuse(h: &str) -> f64 { match h { "verb" => 0.8, "aux" => 0.05, "second" => 0.15, _ => f64::NAN } }
const CLITIC_LOST: f64 = 0.05;
const PERSON_GLOSS: [(&str, &str); 6] = [("1SG", "I"), ("2SG", "you (sg)"), ("3SG", "he"), ("1PL", "we"), ("2PL", "you (pl)"), ("3PL", "they")];
fn person_gloss(p: &str) -> Option<&'static str> { PERSON_GLOSS.iter().find(|(k, _)| *k == p).map(|(_, g)| *g) }

/// `live(entries, gloss)`: the core word, else any.
fn live_i(entries: &[Entry], gloss: &str) -> Option<usize> {
    entries.iter().position(|e| e.gloss == gloss && e.core && !e.retired() && !has_para(e))
        .or_else(|| entries.iter().position(|e| e.gloss == gloss && !e.retired() && !has_para(e)))
}

/// `drawPronounSpec(rng, declared)`: `{spec, reason}`.
pub fn draw_pronoun_spec(rng: &mut Rng, declared: &Value) -> Value {
    let dc = declared.get("clusivity").filter(|v| !v.is_null());
    let clusivity = match dc { Some(v) => v.clone(), None => json!(rng.bool(0.33)) };
    let drawn = if rng.bool(0.3) { json!(POLITE_STRATEGIES[rng.pick_weighted_index(POLITE_STRATEGIES.len(), |i| POLITE_STRATEGIES[i].weight).unwrap()].key) } else { Value::Null };
    let dp = declared.get("polite");
    let polite = match dp { None => drawn, Some(v) if v.as_str() == Some("none") => Value::Null, Some(v) => v.clone() };
    let r1 = if truthy(Some(&clusivity)) { "two words for \"we\", with and without the listener, as a third of Earth's languages have" } else { "one \"we\"" };
    let r2 = if truthy(Some(&polite)) { format!("a polite \"you\" from {}", strategy(&polite.js_str()).map_or("undefined", |s| s.label)) } else { "no polite \"you\"".into() };
    let set = if dc.is_some() || dp.is_some() { " (set in lang-config)" } else { "" };
    json!({"spec": {"clusivity": clusivity, "polite": polite}, "reason": format!("{}; {}{}", r1, r2, set)})
}

const ENTRY_FIELDS: [&str; 15] = ["id", "form", "ipa", "gloss", "pos", "domain", "core", "rank", "zipf", "class", "syllables", "shape", "stressIndex", "irregular", "derivedFrom"];

/// `{...entry, k: v, ...}`: the keys the entry had keep their places, new ones follow in the order given.
fn spread_order(e: &Entry, keys: &[&str], next: &Entry) -> KeyOrder {
    let before = serde_json::to_value(e).ok().and_then(|v| v.as_object().map(|m| m.keys().cloned().collect::<Vec<_>>())).unwrap_or_default();
    let after = serde_json::to_value(next).ok().and_then(|v| v.as_object().map(|m| m.keys().cloned().collect::<IndexSet<_>>())).unwrap_or_default();
    let mut order: Vec<String> = before.into_iter().filter(|k| after.contains(k)).collect();
    for k in keys { if after.contains(*k) && !order.iter().any(|x| x == k) { order.push((*k).to_string()); } }
    for k in &after { if !order.contains(k) { order.push(k.clone()); } }
    KeyOrder::of(order.iter(), &ENTRY_FIELDS)
}

/// `same(entry, src)`: the entry made into the same word as `src`.
fn same(entry: &Entry, src: &Entry) -> Entry {
    let mut n = entry.clone();
    n.form = src.form.clone();
    n.ipa = src.ipa.clone();
    n.syllables = src.syllables;
    let swa = src.get("sameWordAs").filter(|v| !v.is_null()).cloned().unwrap_or_else(|| json!(src.id));
    n.rest.insert("sameWordAs".into(), swa);
    n.class = src.class.clone();
    n.rest.insert("builtFrom".into(), Value::Null);
    n.rest.insert("grammaticalisedFrom".into(), Value::Null);
    n.key_order = spread_order(entry, &["form", "ipa", "syllables", "sameWordAs", "class", "builtFrom", "grammaticalisedFrom"], &n);
    n
}

/// `fromNoun(entry, noun, year)`: a noun worn into a pronoun.
fn from_noun(entry: &Entry, noun: &Entry, year: Value) -> Entry {
    let mut n = entry.clone();
    n.form = noun.form.clone();
    n.ipa = noun.ipa.clone();
    n.syllables = noun.syllables;
    n.rest.insert("sameWordAs".into(), Value::Null);
    n.rest.insert("builtFrom".into(), Value::Null);
    n.rest.insert("grammaticalisedFrom".into(), json!({"lexeme": noun.id, "gloss": noun.gloss, "year": year, "cline": "polite-pronoun", "attested": strategy("noun").unwrap().attested}));
    n.key_order = spread_order(entry, &["form", "ipa", "syllables", "sameWordAs", "builtFrom", "grammaticalisedFrom"], &n);
    n
}

/// `inclusiveFrom(entry, you, me, pt)`: "you and I" fused into an inclusive "we".
fn inclusive_from(entry: &Entry, you: &Entry, me: &Entry, pt: &PtView) -> Entry {
    let form = repair_hiatus(&you.form.iter().chain(me.form.iter()).cloned().collect::<Vec<_>>(), Some(pt));
    let mut n = entry.clone();
    n.ipa = word_to_ipa(&form);
    n.syllables = Some(syllabify(&form, pt).len() as f64);
    n.form = form;
    n.rest.insert("sameWordAs".into(), Value::Null);
    n.rest.insert("builtFrom".into(), json!([you.gloss, me.gloss]));
    n.rest.insert("grammaticalisedFrom".into(), Value::Null);
    n.key_order = spread_order(entry, &["form", "ipa", "syllables", "sameWordAs", "builtFrom", "grammaticalisedFrom"], &n);
    n
}

fn respect_noun(entries: &[Entry], rng: &mut Rng) -> Option<usize> {
    let avail: Vec<usize> = RESPECT_NOUNS.iter().filter_map(|g| entries.iter().position(|e| e.gloss == *g && e.pos == "n" && !e.retired() && !has_para(e) && !e.form.is_empty())).collect();
    if avail.is_empty() { return None; }
    rng.pick_weighted_index(avail.len(), |i| 1.0 / (1.0 + i as f64)).map(|i| avail[i])
}

/// What buildPronounSystem returns (system None: null).
pub struct PronBuilt { pub entries: Vec<Entry>, pub system: Option<Value> }

/// `buildPronounSystem(entries, spec, rng)`.
pub fn build_pronoun_system(entries: &[Entry], spec: Option<&Value>, rng: &mut Rng) -> PronBuilt {
    let Some(spec) = spec.filter(|s| truthy(Some(s))) else { return PronBuilt { entries: entries.to_vec(), system: None } };
    let we = live_i(entries, "we");
    let incl = live_i(entries, "we (inclusive)");
    let you = live_i(entries, "you (sg)");
    let pol = live_i(entries, "you (polite)");
    let sp = spec.get("polite").filter(|p| truthy(Some(p))).map(|p| p.js_str());
    let mut strat: Option<String> = sp;
    let mut noun = None;
    if strat.as_deref() == Some("noun") { noun = respect_noun(entries, rng); if noun.is_none() { strat = Some("plural".into()); } }
    let source = match strat.as_deref() { Some(s) if s != "noun" => strategy(s).and_then(|x| x.from).and_then(|f| live_i(entries, f)), _ => None };
    if strat.as_deref().is_some_and(|s| s != "noun") && source.is_none() { strat = None; }
    let clus = truthy(spec.get("clusivity"));
    let out: Vec<Entry> = entries.iter().enumerate().map(|(i, e)| {
        if Some(i) == incl && we.is_some() && !clus { return same(e, &entries[we.unwrap()]); }
        if Some(i) == pol {
            if strat.as_deref() == Some("noun") { return from_noun(e, &entries[noun.unwrap()], Value::Null); }
            if strat.is_some() { return same(e, &entries[source.unwrap()]); }
            if let Some(y) = you { return same(e, &entries[y]); }
        }
        e.clone()
    }).collect();
    let polite = match (&strat, pol) {
        (Some(s), Some(_)) => {
            let st = strategy(s).unwrap();
            let sg = noun.map(|n| json!(entries[n].gloss)).unwrap_or_else(|| json!(st.from));
            json!({"strategy": s, "person": st.person, "sourceGloss": sg, "since": null})
        }
        _ => Value::Null,
    };
    PronBuilt { entries: out, system: Some(json!({"clusivity": clus && incl.is_some(), "polite": polite})) }
}

// --- the agreement cycle ----------------------------------------------------------------------------------------

fn host_for(st: &GState, rng: &mut Rng) -> &'static str {
    let s = st.syntax;
    if get(s, "dominant") == Some(&Value::Bool(false)) || get_str(s, "freedom") == Some("free") { return "second"; }
    if truthy(get(s, "headFinal")) && rng.bool(0.5) { return "second"; }
    if get_str(st.categories, "type") == Some("isolating") { "aux" } else { "verb" }
}

fn fused_side(host: &str, order: Option<&str>) -> &'static str {
    if host == "second" { "suffix" } else if host == "aux" || order == Some("SVO") || order == Some("OSV") { "prefix" } else { "suffix" }
}

/// One change `{id, before, after, label, year}`.
#[derive(Clone, Debug)]
pub struct PronChange { pub id: String, pub before: Word, pub after: Word, pub label: String, pub year: Value }

/// What fuseSubject returns.
pub struct Fused { pub entries: Vec<Entry>, pub changed: Vec<PronChange>, pub made: Vec<String>, pub changed_idx: Vec<usize> }

/// `fuseSubject(entries, {position, year, attested}, pt)`: None where nothing fused (null).
pub fn fuse_subject(entries: &[Entry], position: Option<&str>, year: Value, attested: Option<&Value>, pt: &PtView) -> Option<Fused> {
    let markers: IndexMap<&str, Word> = PERSON_GLOSS.iter().map(|(p, g)| {
        let w = live_i(entries, g).map(|i| &entries[i]);
        (*p, match w { Some(w) if !w.form.is_empty() => reduce(&w.form, "prefix"), _ => vec![] })
    }).collect();
    if !markers.values().any(|m| !m.is_empty()) { return None; }
    let join = |form: &[crate::types::Ph], p: &str| -> Word {
        match markers.get(p).filter(|m| !m.is_empty()) {
            Some(m) => repair_hiatus(&if position == Some("prefix") { m.iter().chain(form.iter()).cloned().collect::<Vec<_>>() } else { form.iter().chain(m.iter()).cloned().collect::<Vec<_>>() }, Some(pt)),
            None => form.to_vec(),
        }
    };
    let from = |p: &str| -> Value {
        let g = person_gloss(p).unwrap();
        let mut m = Map::new();
        m.insert("lexeme".into(), live_i(entries, g).map_or(Value::Null, |i| json!(entries[i].id)));
        m.insert("gloss".into(), json!(g));
        m.insert("year".into(), year.clone());
        m.insert("cline".into(), json!("agreement-from-pronoun"));
        if let Some(a) = attested { m.insert("attested".into(), a.clone()); }
        Value::Object(m)
    };
    let sylls = |f: &[crate::types::Ph]| Some(syllabify(f, pt).len() as f64);
    let mut changed = vec![];
    let mut changed_idx = vec![];
    let out: Vec<Entry> = entries.iter().enumerate().map(|(i, e)| {
        if !is_paradigm_entry(e) || e.retired() { return e.clone(); }
        let (cls, cell) = parse_cell_id(&e.id);
        let cell = cell.unwrap_or("undefined");
        let mut parts = cell.split('.');
        let slot = parts.next().unwrap_or("");
        let rest = parts.next().unwrap_or("");
        if !cls.unwrap_or("").starts_with('v') || slot == "IMP" { return e.clone(); }
        let p = rest.split('>').next().unwrap_or("");
        if !markers.get(p).is_some_and(|m| !m.is_empty()) { return e.clone(); }
        let form = join(&e.form, p);
        changed.push(PronChange { id: e.id.clone(), before: e.form.clone(), after: form.clone(), label: format!("the subject clitic \"{}\" fused with the verb", person_gloss(p).unwrap()), year: year.clone() });
        changed_idx.push(i);
        let mut n = e.clone();
        n.ipa = word_to_ipa(&form);
        n.syllables = sylls(&form);
        n.form = form;
        if e.syllables.is_none() { n.key_order = spread_order(e, &["form", "ipa", "syllables"], &n); }
        n
    }).collect();
    let with_cells: IndexSet<String> = out.iter().filter(|e| is_paradigm_entry(e) && parse_cell_id(&e.id).0.unwrap_or("").starts_with('v')).map(|e| parse_cell_id(&e.id).0.unwrap_or("").to_string()).collect();
    let mut by_cls: IndexMap<String, Vec<&Entry>> = IndexMap::default();
    for e in &out {
        let Some(Some(c)) = &e.class else { continue };
        if e.pos != "v" || e.retired() || has_para(e) || c.is_empty() || e.derived_from.is_some() || e.form.is_empty() || with_cells.contains(c) || truthy(e.get("wider")) { continue; }
        by_cls.entry(c.clone()).or_default().push(e);
    }
    let mut made: Vec<Entry> = vec![];
    for (cls, members) in &by_cls {
        let mut sy: Vec<f64> = members.iter().map(|m| m.syllables.unwrap_or(1.0)).collect();
        sy.sort_by(|a, b| crate::js::ord(a - b));
        let median = sy[sy.len() / 2];
        let pool: Vec<&&Entry> = members.iter().filter(|m| m.syllables.unwrap_or(1.0) == median).collect();
        let cand: Vec<&Entry> = if pool.is_empty() { members.clone() } else { pool.into_iter().copied().collect() };
        let ex = cand[1..].iter().fold(cand[0], |b, m| if m.rank < b.rank { m } else { b });
        for (p, _) in PERSON_GLOSS {
            let form = join(&ex.form, p);
            let cell = format!("PRS.{}", p);
            let mut rest = Rest::new();
            rest.insert("paradigm".into(), json!({"cls": cls, "cell": cell, "stem": ex.id, "stemGloss": ex.gloss}));
            rest.insert("grammaticalisedFrom".into(), from(p));
            let mut e = grammar_entry(cell_id_of(cls, &cell), form, format!("{}.{}", ex.gloss, cell), "v", true, jsmath::max(1.0, ex.rank), Some(Some(cls.clone())), pt, false, rest);
            e.syllables = sylls(&e.form);
            made.push(e);
        }
    }
    if changed.is_empty() && made.is_empty() { return None; }
    let ids = made.iter().map(|e| e.id.clone()).collect();
    let mut all = out;
    all.extend(made);
    Some(Fused { entries: all, changed, made: ids, changed_idx })
}

// --- change -----------------------------------------------------------------------------------------------------

const POLITE_RISE: f64 = 0.07;
const POLITE_GENERALISED: f64 = 0.05;
const POLITE_DROPPED: f64 = 0.05;
const POLITE_RENEWED: f64 = 0.04;
const INCLUSIVE_RISE: f64 = 0.03;
const INCLUSIVE_LOST: f64 = 0.04;
const STEP: f64 = 250.0;

/// `planPronouns(state, rng, {from, to, rate})`.
pub fn plan_pronouns(st: &GState, rng: &mut Rng, from: f64, to: Option<f64>, rate: f64) -> Vec<Value> {
    let Some(cats) = st.categories.filter(|c| truthy(Some(c))) else { return vec![] };
    let entries = st.entries;
    let words = live_i(entries, "we (inclusive)").is_some() && live_i(entries, "you (polite)").is_some();
    let years = jsmath::max(0.0, to.unwrap_or(from) - from);
    let prons = cats.get("pronouns");
    let mut pol: Option<Value> = get(prons, "polite").filter(|v| !v.is_null()).cloned();
    let mut cl = truthy(get(prons, "clusivity"));
    let mut subj: Option<Value> = get(prons, "subject").filter(|v| !v.is_null()).cloned();
    let mut worn = !subject_agreement(&MState { paradigm: st.paradigm, entries, syntax: None }).rich;
    let isolating = get_str(Some(cats), "type") == Some("isolating");
    let mut events: Vec<Value> = vec![];
    let mut t = 0.0;
    while t < years {
        let dt = jsmath::min(STEP, years - t);
        let k = (dt / 1000.0) * rate;
        let year = jsmath::round(from + t + dt * rng.float(0.2, 0.8));
        if !words {
        } else if !pol.as_ref().is_some_and(|p| truthy(Some(p))) {
            if rng.bool(POLITE_RISE * k) {
                let mut s = POLITE_STRATEGIES[rng.pick_weighted_index(POLITE_STRATEGIES.len(), |i| POLITE_STRATEGIES[i].weight).unwrap()].key;
                let noun = if s == "noun" { respect_noun(entries, rng).map(|i| &entries[i]) } else { None };
                if s == "noun" && noun.is_none() { s = "plural"; }
                let st_ = strategy(s).unwrap();
                let what = if s == "noun" { format!("\"{}\"", noun.unwrap().gloss) } else { st_.label.to_string() };
                events.push(json!({"kind": "pronoun", "step": "polite-rise", "year": year, "strategy": s, "sourceId": noun.map(|n| &n.id),
                    "sourceGloss": noun.map(|n| json!(n.gloss)).unwrap_or_else(|| json!(st_.from)),
                    "note": format!("{} came into use as a polite \"you\"", what), "attested": st_.attested}));
                pol = Some(json!({"strategy": s, "person": st_.person}));
            }
        } else {
            let r = rng.next();
            if r < POLITE_GENERALISED * k {
                events.push(json!({"kind": "pronoun", "step": "polite-generalised", "year": year, "note": "the polite \"you\" became the only \"you\"",
                    "attested": "English you, once the plural and polite form, displaced thou"}));
                pol = None;
            } else if r < (POLITE_GENERALISED + POLITE_DROPPED) * k {
                events.push(json!({"kind": "pronoun", "step": "polite-dropped", "year": year, "note": "the familiar \"you\" came to be used to everyone; the polite one fell out of use",
                    "attested": "Swedish du replaced ni for nearly everyone in the 1960s"}));
                pol = None;
            } else if r < (POLITE_GENERALISED + POLITE_DROPPED + POLITE_RENEWED) * k && get_str(pol.as_ref(), "strategy") != Some("noun") {
                if let Some(n) = respect_noun(entries, rng).map(|i| &entries[i]) {
                    events.push(json!({"kind": "pronoun", "step": "polite-rise", "year": year, "strategy": "noun", "sourceId": n.id, "sourceGloss": n.gloss,
                        "note": format!("\"{}\" became the polite \"you\" in place of the old one", n.gloss),
                        "attested": "Spanish usted, from vuestra merced \"your grace\", took the place of vos"}));
                    pol = Some(json!({"strategy": "noun", "person": "3SG"}));
                }
            }
        }
        if !words {
        } else if !cl && rng.bool(INCLUSIVE_RISE * k) {
            events.push(json!({"kind": "pronoun", "step": "inclusive-rise", "year": year, "note": "\"you\" and \"I\" fused into a \"we\" that takes in the listener",
                "attested": "Tok Pisin yumi (\"you-me\") beside mipela; northern Mandarin z\u{e1}nmen beside w\u{1d2}men"}));
            cl = true;
        } else if cl && rng.bool(INCLUSIVE_LOST * k) {
            let keep = if rng.bool(0.5) { "inclusive" } else { "exclusive" };
            events.push(json!({"kind": "pronoun", "step": "inclusive-lost", "year": year, "keep": keep,
                "note": if keep == "inclusive" { "the inclusive \"we\" came to be used for every \"we\"" } else { "the inclusive \"we\" fell out of use; one \"we\" serves for both" },
                "attested": "colloquial Indonesian kita, once inclusive only, now often means any \"we\""}));
            cl = false;
        }
        let subj_truthy = subj.as_ref().is_some_and(|s| truthy(Some(s)));
        if !subj_truthy && worn {
            if rng.bool((if isolating { 0.12 } else { 0.8 }) * k) {
                let h = host_for(st, rng);
                let hh = host(h).unwrap();
                events.push(json!({"kind": "pronoun", "step": "subject-clitic", "year": year, "host": h,
                    "note": format!("the unstressed subject pronouns became clitics {}", hh.label), "attested": hh.attested}));
                subj = Some(json!({"stage": "clitic", "host": h}));
            }
        } else if get_str(subj.as_ref(), "stage") == Some("clitic") {
            let r = rng.next();
            let h = jstr(subj.as_ref().and_then(|s| s.get("host")));
            let f = clitic_fuse(&h);
            if r < f * k {
                let position = fused_side(&h, get_str(st.syntax, "order"));
                let mut ev = obj(json!({"kind": "pronoun", "step": "subject-affix", "year": year}));
                ev.insert("host".into(), subj.as_ref().and_then(|s| s.get("host")).cloned().unwrap_or(Value::Null));
                ev.insert("position".into(), json!(position));
                ev.insert("note".into(), json!(format!("the subject clitics fused with the verb: the persons are marked by {}es again", position)));
                ev.insert("attested".into(), json!("the Bantu subject prefixes (Swahili ni-, u-, a-) were pronouns; German du liebst has an old \"thou\" in its -st; spoken French j'parle, tu parles is fusing now"));
                events.push(Value::Object(ev));
                subj = None;
                worn = false;
            } else if r < (f + CLITIC_LOST) * k {
                events.push(json!({"kind": "pronoun", "step": "subject-free", "year": year, "note": "the subject clitics gave way to full pronouns again",
                    "attested": "stressed pronouns used for emphasis become the ordinary ones, and the old clitics fall out of use"}));
                subj = None;
            }
        }
        t += STEP;
    }
    events
}

/// What applyPronouns returns (`categories` None: null).
pub struct PronApplied { pub entries: Vec<Entry>, pub applied: Vec<Value>, pub changed: Vec<PronChange>, pub made: Vec<String>, pub categories: Option<Value> }

/// `applyPronouns(entries, events, {phonotactics, categories})`.
pub fn apply_pronouns(entries: &[Entry], events: &[Value], pt: &PtView, categories: Option<&Value>) -> PronApplied {
    let mut out: Vec<Entry> = entries.to_vec();
    // which form array each entry holds (a JS array's identity)
    let mut refs: Vec<usize> = (0..out.len()).collect();
    let mut next_ref = out.len();
    let mut changed: Vec<PronChange> = vec![];
    let mut applied: Vec<Value> = vec![];
    let mut made: Vec<String> = vec![];
    let mut fused: Option<Value> = None;
    let prons = get(categories, "pronouns");
    let mut sys = obj(json!({"clusivity": truthy(get(prons, "clusivity")),
        "polite": get(prons, "polite").cloned().filter(|v| !v.is_null()).unwrap_or(Value::Null),
        "subject": get(prons, "subject").cloned().filter(|v| !v.is_null()).unwrap_or(Value::Null)}));
    let at = |out: &[Entry], gloss: &str| -> Option<usize> { out.iter().position(|e| e.gloss == gloss && !e.retired() && !has_para(e)) };
    // set(i, next, label, year), `next` holding the form array `nref`
    let set = |out: &mut Vec<Entry>, refs: &mut Vec<usize>, changed: &mut Vec<PronChange>, i: usize, next: Entry, nref: usize, label: String, year: Value| {
        if nref == refs[i] && next.get("sameWordAs") == out[i].get("sameWordAs") { out[i] = next; return; }
        changed.push(PronChange { id: out[i].id.clone(), before: out[i].form.clone(), after: next.form.clone(), label, year });
        out[i] = next;
        refs[i] = nref;
    };
    let truthy_k = |sys: &Map<String, Value>, k: &str| truthy(sys.get(k));
    for ev in events {
        let i_pol = at(&out, "you (polite)");
        let i_you = at(&out, "you (sg)");
        let i_we = at(&out, "we");
        let i_incl = at(&out, "we (inclusive)");
        let year = ev.get("year").cloned().unwrap_or(Value::Null);
        match get_str(Some(ev), "step") {
            Some("polite-rise") => {
                let Some(ip) = i_pol else { continue };
                let s = jstr(ev.get("strategy"));
                if s == "noun" {
                    let sid = ev.get("sourceId");
                    let Some(n) = out.iter().position(|e| sid.is_some_and(|x| x.as_str() == Some(e.id.as_str()))).filter(|&n| !out[n].form.is_empty()) else { continue };
                    let next = from_noun(&out[ip], &out[n], year.clone());
                    let label = format!("\"{}\" became the polite \"you\"", out[n].gloss);
                    let r = refs[n];
                    set(&mut out, &mut refs, &mut changed, ip, next, r, label, year.clone());
                } else {
                    let Some(stt) = strategy(&s) else { continue };
                    let Some(i) = stt.from.and_then(|f| at(&out, f)) else { continue };
                    let next = same(&out[ip], &out[i]);
                    let r = refs[i];
                    set(&mut out, &mut refs, &mut changed, ip, next, r, format!("{} came into use as the polite \"you\"", stt.label), year.clone());
                }
                let mut p = Map::new();
                p.insert("strategy".into(), ev.get("strategy").cloned().unwrap_or(Value::Null));
                p.insert("person".into(), strategy(&s).map_or(Value::Null, |x| json!(x.person)));
                if let Some(g) = ev.get("sourceGloss") { p.insert("sourceGloss".into(), g.clone()); }
                p.insert("since".into(), year.clone());
                sys.insert("polite".into(), Value::Object(p));
            }
            Some("polite-generalised") | Some("polite-dropped") => {
                let (Some(ip), Some(iy)) = (i_pol, i_you) else { continue };
                if !truthy_k(&sys, "polite") { continue; }
                if get_str(Some(ev), "step") == Some("polite-generalised") {
                    let next = same(&out[iy], &out[ip]);
                    let r = refs[ip];
                    set(&mut out, &mut refs, &mut changed, iy, next, r, "the polite \"you\" became the only \"you\"".into(), year.clone());
                } else {
                    let next = same(&out[ip], &out[iy]);
                    let r = refs[iy];
                    set(&mut out, &mut refs, &mut changed, ip, next, r, "the familiar \"you\" came to be used to everyone".into(), year.clone());
                }
                sys.insert("polite".into(), Value::Null);
            }
            Some("inclusive-rise") => {
                let i_me = at(&out, "I");
                let (Some(ii), Some(iy), Some(im)) = (i_incl, i_you, i_me) else { continue };
                if truthy_k(&sys, "clusivity") { continue; }
                let next = inclusive_from(&out[ii], &out[iy], &out[im], pt);
                let r = next_ref; next_ref += 1;
                set(&mut out, &mut refs, &mut changed, ii, next, r, "\"you\" and \"I\" fused into an inclusive \"we\"".into(), year.clone());
                sys.insert("clusivity".into(), json!(true));
            }
            Some("inclusive-lost") => {
                let (Some(ii), Some(iw)) = (i_incl, i_we) else { continue };
                if !truthy_k(&sys, "clusivity") { continue; }
                if get_str(Some(ev), "keep") == Some("inclusive") {
                    let next = same(&out[iw], &out[ii]);
                    let r = refs[ii];
                    set(&mut out, &mut refs, &mut changed, iw, next, r, "the inclusive \"we\" came to be used for every \"we\"".into(), year.clone());
                } else {
                    let next = same(&out[ii], &out[iw]);
                    let r = refs[iw];
                    set(&mut out, &mut refs, &mut changed, ii, next, r, "one \"we\" came to serve with and without the listener".into(), year.clone());
                }
                sys.insert("clusivity".into(), json!(false));
            }
            Some("subject-clitic") => {
                if truthy_k(&sys, "subject") { continue; }
                let mut s = Map::new();
                s.insert("stage".into(), json!("clitic"));
                if let Some(h) = ev.get("host") { s.insert("host".into(), h.clone()); }
                if let Some(y) = ev.get("year") { s.insert("since".into(), y.clone()); }
                sys.insert("subject".into(), Value::Object(s));
            }
            Some("subject-free") => {
                if !truthy_k(&sys, "subject") { continue; }
                sys.insert("subject".into(), Value::Null);
            }
            Some("subject-affix") => {
                if get_str(sys.get("subject"), "stage") != Some("clitic") { continue; }
                let Some(f) = fuse_subject(&out, get_str(Some(ev), "position"), year.clone(), ev.get("attested"), pt) else { continue };
                for &i in &f.changed_idx { refs[i] = next_ref; next_ref += 1; }
                for _ in &f.made { refs.push(next_ref); next_ref += 1; }
                out = f.entries;
                changed.extend(f.changed);
                made.extend(f.made);
                fused = Some(ev.clone());
                sys.insert("subject".into(), Value::Null);
            }
            _ => continue,
        }
        applied.push(ev.clone());
    }
    if truthy(prons) {
        let i_we = at(&out, "we");
        let i_incl = at(&out, "we (inclusive)");
        let i_you = at(&out, "you (sg)");
        let i_pol = at(&out, "you (polite)");
        if !truthy_k(&sys, "clusivity") {
            if let (Some(iw), Some(ii)) = (i_we, i_incl) {
                if out[ii].ipa != out[iw].ipa { let next = same(&out[ii], &out[iw]); let r = refs[iw]; set(&mut out, &mut refs, &mut changed, ii, next, r, "the same word as \"we\"".into(), Value::Null); }
            }
        }
        if !truthy_k(&sys, "polite") {
            if let (Some(iy), Some(ip)) = (i_you, i_pol) {
                if out[ip].ipa != out[iy].ipa { let next = same(&out[ip], &out[iy]); let r = refs[iy]; set(&mut out, &mut refs, &mut changed, ip, next, r, "the same word as \"you\"".into(), Value::Null); }
            }
        }
    }
    if applied.is_empty() && changed.is_empty() { return PronApplied { entries: entries.to_vec(), applied, changed: vec![], made: vec![], categories: None }; }
    let cats = if applied.is_empty() { None } else {
        let mut c = obj(categories.cloned().unwrap_or(Value::Null));
        if let Some(f) = &fused {
            let persons = get(categories, "persons").filter(|p| p.as_array().is_some_and(|a| !a.is_empty())).cloned()
                .unwrap_or_else(|| json!(PERSON_GLOSS.iter().map(|(p, _)| *p).collect::<Vec<_>>()));
            c.insert("persons".into(), persons);
            c.insert("personPosition".into(), f.get("position").cloned().unwrap_or(Value::Null));
            let tenses = get(categories, "tenses").filter(|p| p.as_array().is_some_and(|a| !a.is_empty())).cloned().unwrap_or_else(|| json!(["PRS"]));
            c.insert("tenses".into(), tenses);
            if get_str(categories, "type") == Some("isolating") {
                c.insert("type".into(), json!("agglutinative"));
                let mut tf = Map::new();
                tf.insert("type".into(), json!("isolating"));
                if let Some(y) = f.get("year") { tf.insert("year".into(), y.clone()); }
                tf.insert("cline".into(), json!("agreement-from-pronoun"));
                c.insert("typeFrom".into(), Value::Object(tf));
            }
        }
        c.insert("pronouns".into(), Value::Object(sys));
        Some(Value::Object(c))
    };
    PronApplied { entries: out, applied, changed, made, categories: cats }
}

/// `describePronouns(system)`.
pub fn describe_pronouns(system: Option<&Value>) -> String {
    let Some(s) = system.filter(|s| truthy(Some(s))) else { return String::new() };
    let mut parts: Vec<String> = vec![];
    if truthy(s.get("clusivity")) { parts.push("two words for \"we\" (with and without the listener)".into()); }
    if let Some(p) = s.get("polite").filter(|p| truthy(Some(p))) {
        let what = if get_str(Some(p), "strategy") == Some("noun") { format!("\"{}\"", jstr(p.get("sourceGloss"))) } else { strategy(&jstr(p.get("strategy"))).map_or("undefined".into(), |x| x.label.to_string()) };
        parts.push(format!("a polite \"you\" from {}", what));
    }
    if get_str(s.get("subject"), "stage") == Some("clitic") {
        parts.push(format!("subject pronouns are clitics {}", host(&jstr(s.get("subject").and_then(|x| x.get("host")))).map_or("undefined", |h| h.label)));
    }
    parts.join("; ")
}
