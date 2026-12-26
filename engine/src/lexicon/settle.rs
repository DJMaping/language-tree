//! js/engine/lexicon/settle.js: two words for one thing do not stay two words for one thing. A borrowed word and the
//! native one beside it are settled within some generations: one goes, or they part ways in sense or level of speech.
use crate::jsmath;
use crate::rng::derive;
use crate::types::{truthy, Entry};
use crate::fx::{IndexMap, IndexSet};
use serde_json::{json, Value};

/// `FATE`: the native word goes, the loan goes; the rest part ways.
fn fates(kind: &str) -> (f64, f64) { match kind { "superstrate" => (0.35, 0.25), "substrate" => (0.1, 0.5), "areal" => (0.2, 0.4), _ => (0.3, 0.3) } }
/// `AT_ONCE`.
const AT_ONCE: f64 = 0.35;
const EATEN: [&str; 16] = ["cow", "bull", "ox", "calf (animal)", "pig", "boar", "sheep", "lamb", "goat", "deer", "chicken", "hen", "duck", "goose", "rabbit", "hare"];

/// `SENSES`: the narrower sense a loan takes, by its kind and field, with the Earth precedent.
fn sense_of(kind: &str, e: &Entry) -> Option<(&'static str, &'static str)> {
    let field = |d: &[&str]| e.pos == "n" && d.contains(&e.domain.as_str());
    if kind == "superstrate" && EATEN.contains(&e.gloss.as_str()) { return Some(("as meat", "English cow, pig, sheep and deer beside French beef, pork, mutton and venison")); }
    if kind == "superstrate" && field(&["dwelling"]) { return Some(("grand", "English house beside French mansion, hall beside palace")); }
    if kind == "superstrate" && field(&["craft", "tool"]) { return Some(("fine", "English stool beside French chair, board beside table: the better kind took the French word")); }
    if (kind == "loan" || kind == "areal") && field(&["dwelling", "craft", "tool", "food"]) {
        return Some(("foreign style", "Japanese to is a sliding door and doa (English door) a hinged one; gohan is rice in a bowl and raisu rice on a plate"));
    }
    None
}
/// `LEVEL`: otherwise a level of speech.
fn level_of(kind: &str) -> (&'static str, &'static str) {
    match kind {
        "superstrate" => ("formal", "English begin, hide and ask beside French commence, conceal and demand"),
        "substrate" => ("rustic", "English brock (Welsh broch) beside badger, a country word"),
        _ => ("fashionable", "Japanese torikeshi and kyanseru (English cancel), the newer word the smarter"),
    }
}

fn live(e: &Entry) -> bool { !e.retired() && !truthy(e.get("paradigm")) && !truthy(e.get("classifier")) }
fn entered(e: &Entry) -> Option<f64> { e.get("enteredAt").and_then(|v| v.as_f64()) }
/// `ordinary(e)`: a neighbour's word, taken in ordinary contact.
fn ordinary(e: &Entry) -> bool {
    let Some(l) = e.loan().filter(|l| truthy(Some(l))) else { return false };
    e.id.starts_with("loan:") && !truthy(l.get("learned")) && !truthy(l.get("displaces")) && !truthy(l.get("relic"))
        && !truthy(e.get("species")) && !truthy(e.get("faith")) && !e.core && !truthy(e.get("replaced"))
}
fn kind_of(e: &Entry) -> String { e.loan().and_then(|l| l.get("kind")).and_then(|k| k.as_str()).filter(|k| !k.is_empty()).unwrap_or("loan").to_string() }

#[derive(Clone, Copy, PartialEq)]
enum Fate { Native, Loan, Part }

/// `settlePairs(entries, { from, to, key })`: every pair whose time has come by `to`.
pub fn settle_pairs(entries: Vec<Entry>, from: f64, to: f64, key: &[String; 2]) -> Vec<Entry> {
    let mut at: IndexMap<String, Vec<usize>> = IndexMap::default();
    for (i, e) in entries.iter().enumerate() { if live(e) { at.entry(format!("{}|{}", e.gloss, e.pos)).or_default().push(i); } }
    let mut due: Vec<(usize, Fate, f64)> = vec![];
    for list in at.values() {
        if list.len() < 2 { continue; }
        for &i in list {
            let e = &entries[i];
            let Some(came) = entered(e) else { continue };
            if !ordinary(e) || truthy(e.get("settled")) || came > to { continue; }
            let mut r = derive(&[&key[0], &key[1], "settle", &e.id]);
            let (native, loan) = fates(&kind_of(e));
            let u = r.float(0.0, 1.0);
            let once = r.bool(AT_ONCE);
            let wait = 30.0 + jsmath::round(r.float(0.0, 150.0));
            let fate = if u < native { Fate::Native } else if u < native + loan { Fate::Loan } else { Fate::Part };
            let wait = if fate == Fate::Part && once { 0.0 } else { wait };
            let basic = list.iter().any(|&j| entries[j].core);
            let year = jsmath::max(from, came + wait * if basic { 3.0 } else { 1.0 });
            if year <= to { due.push((i, fate, year)); }
        }
    }
    if due.is_empty() { return entries; }
    due.sort_by(|a, b| crate::js::ord(a.2 - b.2).then_with(|| crate::js::cmp16(&entries[a.0].id, &entries[b.0].id)));
    let shared: IndexSet<String> = entries.iter().filter(|e| !e.retired()).filter_map(|e| e.get("sameWordAs").and_then(|v| v.as_str()).filter(|s| !s.is_empty()).map(|s| s.to_string())).collect();
    let mut out = entries;
    let num = crate::project::state::num;
    fn retire(e: &mut Entry, by: &str, year: Value) {
        let was = e.gloss.clone();
        e.gloss = format!("{} (archaic)", was);
        e.rest.insert("retired".into(), json!(true));
        e.rest.insert("retiredGloss".into(), json!(was));
        e.rest.insert("replacedBy".into(), json!(by));
        e.rank = jsmath::max(e.rank, 400.0);
        e.rest.insert("settled".into(), json!({"fate": "gone", "year": year}));
    }
    for (i, fate, year) in due {
        if !live(&out[i]) { continue; }
        let e = out[i].clone();
        let came = entered(&e).unwrap_or(f64::NAN);
        let rivals: Vec<usize> = at[&format!("{}|{}", e.gloss, e.pos)].iter().copied().filter(|&j| {
            let x = &out[j];
            j != i && live(x) && x.gloss == e.gloss && !truthy(x.get("register"))
                && match entered(x) { None => true, Some(y) => y < came || (y == came && crate::js::cmp16(&x.id, &e.id).is_lt()) }
        }).collect();
        if rivals.is_empty() { continue; }
        let kept = rivals.iter().any(|&j| out[j].core || shared.contains(&out[j].id));
        if fate == Fate::Loan { let by = out[rivals[0]].id.clone(); retire(&mut out[i], &by, num(year)); continue; }
        if fate == Fate::Native && !kept {
            for j in rivals { retire(&mut out[j], &e.id, num(year)); }
            out[i].rest.insert("settled".into(), json!({"fate": "won", "year": num(year)}));
            continue;
        }
        let kind = kind_of(&e);
        if let Some((sense, attested)) = sense_of(&kind, &e) {
            out[i].gloss = format!("{} ({})", e.gloss, sense);
            out[i].rest.insert("settled".into(), json!({"fate": "narrowed", "from": e.gloss, "year": num(year), "attested": attested}));
        } else {
            let (register, attested) = level_of(&kind);
            out[i].rest.insert("register".into(), json!(register));
            out[i].rest.insert("settled".into(), json!({"fate": "level", "year": num(year), "attested": attested}));
        }
    }
    out
}
