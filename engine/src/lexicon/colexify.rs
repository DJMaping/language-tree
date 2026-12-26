//! js/engine/lexicon/colexify.js: colexification (one word for two meanings, at Earth's WALS rates) set on a
//! proto-language, and its turnover on every edge (a pair joins as a neighbour's extension, or splits with a fresh
//! derivative or a compound).
use crate::features::word_to_ipa;
use crate::jsmath;
use crate::lexicon::colour::{id_of, same_word};
use crate::lexicon::numbase::live;
use crate::lexicon::replacement::{affix_shapes, Shape};
use crate::lexicon::wider::WIDER_COLEX;
use crate::rng::Rng;
use crate::types::{truthy, Entry};
use crate::fx::{IndexMap, IndexSet};
use serde_json::{json, Value};
use std::sync::OnceLock;

/// One pair: COLEXIFICATIONS' or WIDER_COLEX's.
#[derive(Clone, Debug)]
pub struct Pair { pub key: String, pub a: String, pub b: String, pub p: f64, pub affix: Option<String>, pub older: bool, pub partners: Vec<String>, pub attested: String }
/// One of TRIPLES.
#[derive(Clone, Debug)]
pub struct Triple { pub key: String, pub a: String, pub pair: [String; 2], p: f64, partners: Vec<String>, attested: String }

/// COLEXIFICATIONS, as the JS writes it.
pub fn colexifications_value() -> &'static Value {
    static V: OnceLock<Value> = OnceLock::new();
    V.get_or_init(|| json!([
        { "key": "hand-arm", "a": "hand", "b": "arm", "p": 0.37, "wals": "129A", "affix": "AUG", "partners": ["long", "big"],
          "attested": "Russian ruka, Lithuanian ranka and Hawaiian lima name the hand and the whole arm with one word" },
        { "key": "finger-hand", "a": "hand", "b": "finger", "p": 0.12, "wals": "130A", "affix": "DIM", "partners": ["small", "child"],
          "attested": "many languages have one word for finger and hand, or call the finger the \"small hand\" or \"child of the hand\"" },
        { "key": "green-blue", "a": "green", "b": "blue", "p": 0.9, "wals": "134A", "partners": ["sky", "sea", "ash"],
          "attested": "Vietnamese xanh, Welsh glas, Japanese ao (before midori) and most of the world\u{2019}s languages have one word for green and blue" },
        { "key": "red-yellow", "a": "red", "b": "yellow", "p": 0.13, "wals": "135A", "partners": ["sun", "gold", "fire"],
          "attested": "a word for red that also covers yellow and orange is found in many languages with few colour terms (Berlin and Kay\u{2019}s stage II)" },
    ]))
}
/// TRIPLES, as the JS writes it.
pub fn triples_value() -> &'static Value {
    static V: OnceLock<Value> = OnceLock::new();
    V.get_or_init(|| json!([
        { "key": "black-grue", "a": "black", "pair": ["green", "blue"], "p": 0.45, "wals": "134A", "partners": ["night", "ash", "shadow"],
          "attested": "one word for black, green and blue (a \"dark-cool\" term) in 15 of WALS\u{2019}s 120 languages, many of them in New Guinea and the Americas" },
    ]))
}
fn strs(v: &Value) -> Vec<String> { v.as_array().map(|a| a.iter().map(|x| x.as_str().unwrap().to_string()).collect()).unwrap_or_default() }
fn s(v: &Value, k: &str) -> String { v[k].as_str().unwrap_or("").to_string() }
fn colexifications() -> &'static [Pair] {
    static V: OnceLock<Vec<Pair>> = OnceLock::new();
    V.get_or_init(|| colexifications_value().as_array().unwrap().iter().map(|c| Pair {
        key: s(c, "key"), a: s(c, "a"), b: s(c, "b"), p: c["p"].as_f64().unwrap(), affix: c.get("affix").map(|x| x.as_str().unwrap().to_string()),
        older: false, partners: strs(&c["partners"]), attested: s(c, "attested"),
    }).collect())
}
fn wider_pairs() -> &'static [Pair] {
    static V: OnceLock<Vec<Pair>> = OnceLock::new();
    V.get_or_init(|| WIDER_COLEX.iter().map(|c| Pair {
        key: c.key.into(), a: c.a.into(), b: c.b.into(), p: c.p, affix: None, older: c.older.unwrap_or(false),
        partners: c.partners.iter().map(|x| x.to_string()).collect(), attested: c.attested.into(),
    }).collect())
}
fn triples() -> &'static [Triple] {
    static V: OnceLock<Vec<Triple>> = OnceLock::new();
    V.get_or_init(|| triples_value().as_array().unwrap().iter().map(|t| { let p = strs(&t["pair"]); Triple {
        key: s(t, "key"), a: s(t, "a"), pair: [p[0].clone(), p[1].clone()], p: t["p"].as_f64().unwrap(), partners: strs(&t["partners"]), attested: s(t, "attested"),
    } }).collect())
}

const TURNOVER: f64 = 0.25;
fn paradigm(e: &Entry) -> bool { truthy(e.get("paradigm")) }
/// `live` by index (the entry the JS finds, by identity).
fn live_i(entries: &[Entry], g: &str) -> Option<usize> {
    entries.iter().position(|e| e.core && !e.retired() && !paradigm(e) && e.gloss == g).or_else(|| entries.iter().position(|e| !e.retired() && !paradigm(e) && e.gloss == g))
}
/// `{...e, form: A.form, ipa: A.ipa, syllables: A.syllables, class: A.class, sameWordAs: A.sameWordAs ?? A.id, colexified}`.
fn take_word(e: &Entry, a: &Entry, with: &str, key: &str) -> Entry {
    let mut n = e.clone();
    n.form = a.form.clone();
    n.ipa = a.ipa.clone();
    n.syllables = a.syllables;
    n.class = a.class.clone();
    n.rest.insert("sameWordAs".into(), id_of(a));
    n.rest.insert("colexified".into(), json!({"with": with, "key": key}));
    n
}

/// `colexifyProto(entries, rng, {streamFor})`.
pub fn colexify_proto(entries: &[Entry], rng: &mut Rng, stream_for: Option<&dyn Fn(&str) -> Rng>) -> Vec<Entry> {
    let mut out: Vec<Entry> = entries.to_vec();
    for c in colexifications() {
        let (ai, bi) = (live_i(&out, &c.a), live_i(&out, &c.b));
        let (Some(ai), Some(bi)) = (ai, bi) else { continue };
        if out[ai].pos != out[bi].pos || !rng.bool(c.p) { continue; }
        out[bi] = take_word(&out[bi], &out[ai], &c.a, &c.key);
    }
    for t in triples() {
        let (ai, gi, bi) = (live_i(&out, &t.a), live_i(&out, &t.pair[0]), live_i(&out, &t.pair[1]));
        let (Some(ai), Some(gi), Some(bi)) = (ai, gi, bi) else { continue };
        if out[ai].pos != out[gi].pos || !same_word(Some(&out[gi]), Some(&out[bi])) || !rng.bool(t.p) { continue; }
        let a = out[ai].clone();
        out[gi] = take_word(&out[gi], &a, &t.a, &t.key);
        out[bi] = take_word(&out[bi], &a, &t.a, &t.key);
    }
    if let Some(sf) = stream_for {
        for c in wider_pairs() {
            let (ai, bi) = (live_i(&out, &c.a), live_i(&out, &c.b));
            let (Some(ai), Some(bi)) = (ai, bi) else { continue };
            let (a, b) = (&out[ai], &out[bi]);
            if (!truthy(b.get("wider")) && !c.older) || a.pos != b.pos || same_word(Some(a), Some(b)) || !sf(&c.key).bool(c.p) { continue; }
            out[bi] = take_word(&out[bi], &out[ai], &c.a, &c.key);
        }
    }
    out
}

fn triple_joined(entries: &[Entry], t: &Triple) -> bool {
    let (a, g, b) = (live(entries, &t.a), live(entries, &t.pair[0]), live(entries, &t.pair[1]));
    same_word(g, b) && same_word(a, g)
}

/// planColexification's options. `wider` with `rng_for`: WIDER_COLEX, each pair on its own stream.
pub struct PlanOpts<'a> { pub from: f64, pub to: Option<f64>, pub rate: f64, pub exclude: IndexSet<String>, pub wider: bool, pub rng_for: Option<&'a dyn Fn(&str) -> Rng> }

fn shift(from: &str, attested: &str) -> Value { json!({"type": "extension", "from": from, "attested": attested}) }

/// `planColexification(state, rng, opts)`: dated events for applyReplacements.
pub fn plan_colexification(entries: &[Entry], rng: Option<&mut Rng>, o: &PlanOpts) -> Vec<Value> {
    let years = jsmath::max(0.0, o.to.unwrap_or(o.from) - o.from);
    let mut events: Vec<Value> = vec![];
    let mut shapes: Option<IndexMap<String, Shape>> = None;
    let mut own: Option<Rng> = None;
    let mut shared: Option<&mut Rng> = rng;
    let pairs = if o.wider { wider_pairs() } else { colexifications() };
    for c in pairs {
        if o.wider { own = Some((o.rng_for.expect("rngFor"))(&c.key)); }
        let (Some(a), Some(b)) = (live(entries, &c.a), live(entries, &c.b)) else { continue };
        if o.exclude.contains(&a.id) || o.exclude.contains(&b.id) { continue; }
        if o.wider && ((!truthy(b.get("wider")) && !c.older) || a.pos != b.pos || events.iter().any(|e| e["meaning"].as_str() == Some(c.b.as_str()))) { continue; }
        let joined = same_word(Some(a), Some(b));
        if joined && triples().iter().any(|t| t.pair.contains(&c.a) && t.pair.contains(&c.b) && triple_joined(entries, t)) { continue; }
        let r = TURNOVER * (if joined { 1.0 - c.p } else { (c.p * (2.0 - c.p)) / (1.0 - c.p) }) * o.rate * (years / 1000.0);
        let g: &mut Rng = if o.wider { own.as_mut().unwrap() } else { shared.as_deref_mut().expect("rng") };
        if !g.bool(1.0 - jsmath::exp(-r)) { continue; }
        let year = jsmath::round(o.from + years * g.float(0.15, 0.85));
        if !joined {
            events.push(json!({"year": year, "meaning": c.b, "from": b.id, "to": a.id, "strategy": "neighbour", "colex": c.key,
                "shift": shift(&c.a, &c.attested),
                "note": format!("the word for \"{}\" came to cover \"{}\" as well, and the old word for \"{}\" gave way", c.a, c.b, c.b)}));
            continue;
        }
        if shapes.is_none() { let refs: Vec<&Entry> = entries.iter().collect(); shapes = Some(affix_shapes(&refs)); }
        let fresh = c.affix.as_ref().and_then(|k| shapes.as_ref().unwrap().get(k));
        if o.wider && fresh.is_none() && !c.partners.iter().any(|g| live(entries, g).is_some()) { continue; }
        if let Some(f) = fresh {
            events.push(json!({"year": year, "meaning": c.b, "from": b.id, "to": null, "strategy": "fresh", "colex": c.key,
                "fresh": {"affix": f.key, "position": f.position, "morph": word_to_ipa(&f.morph)},
                "note": format!("\"{}\" got a word of its own, a {} of \"{}\"", c.b, if c.affix.as_deref() == Some("DIM") { "diminutive" } else { "augmentative" }, c.a)}));
            continue;
        }
        let Some(partner) = c.partners.iter().find_map(|g| live(entries, g)) else { continue };
        events.push(json!({"year": year, "meaning": c.b, "from": b.id, "to": null, "strategy": "compound", "colex": c.key,
            "compound": {"head": b.id, "modifier": partner.id},
            "note": format!("\"{}\" got a word of its own, \"{}-{}\"", c.b, partner.gloss, c.a)}));
    }
    if o.wider { return events; }
    let planned: IndexSet<String> = events.iter().map(|e| e["meaning"].as_str().unwrap().to_string()).collect();
    for t in triples() {
        let (Some(a), Some(g), Some(b)) = (live(entries, &t.a), live(entries, &t.pair[0]), live(entries, &t.pair[1])) else { continue };
        if !same_word(Some(g), Some(b)) || [a, g, b].iter().any(|e| o.exclude.contains(&e.id) || planned.contains(&e.gloss)) { continue; }
        let joined = same_word(Some(a), Some(g));
        let r = TURNOVER * (if joined { 1.0 - t.p } else { (t.p * (2.0 - t.p)) / (1.0 - t.p) }) * o.rate * (years / 1000.0);
        let rng = shared.as_deref_mut().expect("rng");
        if !rng.bool(1.0 - jsmath::exp(-r)) { continue; }
        let year = jsmath::round(o.from + years * rng.float(0.15, 0.85));
        if !joined {
            for x in [g, b] {
                events.push(json!({"year": year, "meaning": x.gloss, "from": x.id, "to": a.id, "strategy": "neighbour", "colex": t.key,
                    "shift": shift(&t.a, &t.attested),
                    "note": format!("the word for \"{}\" came to cover \"{}\" and \"{}\" as well, and their word gave way", t.a, t.pair[0], t.pair[1])}));
            }
            continue;
        }
        let Some(partner) = t.partners.iter().find_map(|g| live(entries, g)) else { continue };
        events.push(json!({"year": year, "meaning": t.a, "from": a.id, "to": null, "strategy": "compound", "colex": t.key,
            "compound": {"head": a.id, "modifier": partner.id},
            "note": format!("\"{}\" got a word of its own, \"{}-dark\", apart from \"{}\" and \"{}\"", t.a, partner.gloss, t.pair[0], t.pair[1])}));
    }
    events
}

/// `colexValues(entries)`: the WALS values 129A, 130A, 134A, 135A.
pub fn colex_values(entries: &[Entry]) -> Value {
    let one = |c: &Pair| -> Option<bool> { match (live(entries, &c.a), live(entries, &c.b)) { (Some(a), Some(b)) => Some(same_word(Some(a), Some(b))), _ => None } };
    let v: Vec<Option<bool>> = colexifications().iter().map(one).collect();
    let k = live(entries, "black");
    let dark = k.is_some() && (same_word(k, live(entries, "green")) || same_word(k, live(entries, "blue")));
    let pick = |x: Option<bool>, y: &str, n: &str| x.map_or(Value::Null, |b| json!(if b { y } else { n }));
    json!({
        "handArm": pick(v[0], "identical", "different"),
        "fingerHand": pick(v[1], "identical", "different"),
        "greenBlue": v[2].map_or(Value::Null, |b| json!(if dark { "other" } else if b { "green/blue" } else { "green vs. blue" })),
        "redYellow": pick(v[3], "red/yellow", "red vs. yellow"),
    })
}
