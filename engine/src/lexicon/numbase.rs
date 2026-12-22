//! js/engine/lexicon/numbase.js: numeral bases (decimal, vigesimal, quinary digits) at the proto, read off the words
//! as WALS 131A reads them, and a vigesimal language turning decimal under contact.
use crate::features::word_to_ipa;
use crate::js::JsStr;
use crate::jsmath;
use crate::lexicon::roots::class_of;
use crate::phonology::phonotactics::{repair_hiatus, syllabify, PtView};
use crate::rng::{hash_string, Rng};
use crate::types::{truthy, Entry, Ph};
use crate::fx::{IndexMap, IndexSet};
use serde_json::{json, Value};

pub const EARTH_131A: &[(&str, f64)] = &[("decimal", 125.0), ("hybrid vigesimal-decimal", 22.0), ("pure vigesimal", 20.0), ("other base", 5.0), ("extended body-part", 4.0), ("restricted", 20.0)];
const PURE: f64 = 20.0 / 42.0;
const OTHER: f64 = 5.0 / 130.0;
pub const SHIFT: f64 = 0.15;

/// A hand-set base rides on the key as `<seed>|base:<base>` (numbase.js `numberBaseKey`).
const SET: &str = "|base:";
const BASES: [&str; 4] = ["decimal", "hybrid", "pure", "quinary"];
/// `numberBaseKey(cfg)`: the seed, and lang-config's `numberBase` where one is set (DJ, 21 Dec 2026: Alzuria-Ayuman counts in fives).
pub fn number_base_key(seed: &str, number_base: Option<&str>) -> Result<String, String> {
    match number_base {
        None => Ok(seed.to_string()),
        Some(b) if BASES.contains(&b) => Ok(format!("{}{}{}", seed, SET, b)),
        Some(b) => Err(format!("numberBase must be one of {}: got {}", BASES.join(", "), b)),
    }
}

/// `familyBase(baseKey)` (`base_key` as `String(baseKey)`): 'decimal', 'hybrid', 'pure' or 'quinary'.
pub fn family_base(base_key: &str) -> &'static str {
    if let Some(at) = base_key.find(SET) {
        let b = &base_key[at + SET.len()..];
        if let Some(&known) = BASES.iter().find(|&&x| x == b) { return known; }
    }
    if (hash_string(&format!("{}:number-base", base_key)) % 1000) < 210 {
        return if ((hash_string(&format!("{}:number-base-pure", base_key)) % 1000) as f64) < PURE * 1000.0 { "pure" } else { "hybrid" };
    }
    if ((hash_string(&format!("{}:number-base-other", base_key)) % 1000) as f64) < OTHER * 1000.0 { "quinary" } else { "decimal" }
}

fn stem(p: &Entry, pt: &PtView) -> Vec<Ph> {
    let syl = syllabify(&p.form, pt);
    if syl.len() > 2 { crate::lexicon::compounds::first_syllables(&syl, 2) } else { p.form.clone() }
}
fn build(r: &Entry, parts: &[&Entry], pt: &PtView, label: &str) -> Entry {
    let n = parts.len();
    let mut joined: Vec<Ph> = vec![];
    for (i, p) in parts.iter().enumerate() { if i == n - 1 { joined.extend(p.form.iter().cloned()); } else { joined.extend(stem(p, pt)); } }
    let form = repair_hiatus(&joined, Some(pt));
    let mut e = r.clone();
    e.ipa = word_to_ipa(&form);
    e.class = Some(class_of(&form, &r.pos));
    e.syllables = Some(syllabify(&form, pt).len() as f64);
    e.form = form;
    let last = parts[n - 1];
    let modifier_gloss = parts[..n - 1].iter().map(|p| p.gloss.as_str()).collect::<Vec<_>>().join(" ");
    e.rest.insert("compoundOf".into(), json!({"head": last.id, "headGloss": last.gloss, "modifier": parts[0].id, "modifierGloss": modifier_gloss, "year": null, "numeral": label}));
    e
}
/// Last-wins `new Map(roots.map((r) => [r.gloss, r]))`.
fn by_gloss(roots: &[Entry]) -> IndexMap<&str, usize> {
    let mut m = IndexMap::default();
    for (i, r) in roots.iter().enumerate() { m.insert(r.gloss.as_str(), i); }
    m
}

/// `composeDigits(roots, pt, baseKey)`: a quinary-decimal family's six to nine as "five one" to "five four".
pub fn compose_digits(roots: &[Entry], pt: &PtView, base_key: &str) -> Vec<Entry> {
    if family_base(base_key) != "quinary" { return roots.to_vec(); }
    let by = by_gloss(roots);
    let five = by.get("five").map(|&i| &roots[i]);
    roots.iter().map(|r| {
        let u = match r.gloss.as_str() { "six" => "one", "seven" => "two", "eight" => "three", "nine" => "four", _ => return r.clone() };
        let (Some(five), Some(&ui)) = (five, by.get(u)) else { return r.clone() };
        if r.pos != five.pos { return r.clone(); }
        build(r, &[five, &roots[ui]], pt, &format!("five {}", u))
    }).collect()
}

/// `composeHundred(roots, pt, baseKey)`: a pure vigesimal family's hundred as "five twenty".
pub fn compose_hundred(roots: &[Entry], pt: &PtView, base_key: &str) -> Vec<Entry> {
    if family_base(base_key) != "pure" { return roots.to_vec(); }
    let by = by_gloss(roots);
    let (five, twenty) = (by.get("five").copied(), by.get("twenty").copied());
    roots.iter().enumerate().map(|(i, r)| match (r.gloss == "hundred", five, twenty) {
        (true, Some(f), Some(t)) if i != t => build(r, &[&roots[f], &roots[t]], pt, "five twenty"),
        _ => r.clone(),
    }).collect()
}

fn paradigm(e: &Entry) -> bool { truthy(e.get("paradigm")) }
/// `live(entries, g)`: the core word first, else any.
pub(crate) fn live<'a>(entries: &'a [Entry], g: &str) -> Option<&'a Entry> {
    entries.iter().find(|e| e.core && !e.retired() && !paradigm(e) && e.gloss == g).or_else(|| entries.iter().find(|e| !e.retired() && !paradigm(e) && e.gloss == g))
}
fn said(entries: &[Entry], g: &str) -> String {
    match live(entries, g).and_then(|e| e.get("compoundOf")).filter(|c| truthy(Some(c))) {
        Some(c) => match c.get("numeral").filter(|n| !n.is_null()) {
            Some(n) => n.js_str(),
            None => format!("{} {}", c.get("modifierGloss").map_or("undefined".into(), |v| v.js_str()), c.get("headGloss").map_or("undefined".into(), |v| v.js_str())),
        },
        None => String::new(),
    }
}

/// `numberBaseOf(entries)`.
pub fn number_base_of(entries: &[Entry]) -> &'static str {
    let vig = ["forty", "thirty", "eighty"].iter().any(|g| said(entries, g).contains("twenty"));
    if vig { return if said(entries, "hundred").contains("twenty") { "pure vigesimal" } else { "hybrid vigesimal-decimal" }; }
    "decimal"
}

/// `quinaryDigits(entries)`.
pub fn quinary_digits(entries: &[Entry]) -> bool { said(entries, "six").starts_with("five ") || said(entries, "seven").starts_with("five ") }

const TENS: [(&str, &str); 7] = [("thirty", "three"), ("forty", "four"), ("fifty", "five"), ("sixty", "six"), ("seventy", "seven"), ("eighty", "eight"), ("ninety", "nine")];

/// planBaseShift's options (`to` None is `to ?? from`).
pub struct ShiftOpts { pub from: f64, pub to: Option<f64>, pub rate: f64, pub wear: f64, pub exclude: IndexSet<String> }

/// `planBaseShift(state, rng, {from, to, rate, wear, exclude})`: replacement events.
pub fn plan_base_shift(entries: &[Entry], rng: &mut Rng, o: &ShiftOpts) -> Vec<Value> {
    let base = number_base_of(entries);
    if !base.contains("vigesimal") || o.wear == 0.0 || o.wear.is_nan() { return vec![]; }
    let years = jsmath::max(0.0, o.to.unwrap_or(o.from) - o.from);
    let p = 1.0 - jsmath::exp(-SHIFT * jsmath::min(1.0, o.wear) * o.rate * (years / 1000.0));
    if !rng.bool(p) { return vec![]; }
    let year = jsmath::round(o.from + years * rng.float(0.2, 0.9));
    let Some(ten) = live(entries, "ten") else { return vec![] };
    let mut events = vec![];
    for (g, d) in TENS {
        let (Some(e), Some(digit)) = (live(entries, g), live(entries, d)) else { continue };
        if o.exclude.contains(&e.id) { continue; }
        let c = e.get("compoundOf").filter(|c| !c.is_null());
        let text = match c.and_then(|c| c.get("numeral")).filter(|n| !n.is_null()) {
            Some(n) => n.js_str(),
            None => c.and_then(|c| c.get("modifierGloss")).filter(|n| !n.is_null()).map_or(String::new(), |v| v.js_str()),
        };
        if !text.contains("twenty") { continue; }
        events.push(json!({
            "year": year, "meaning": g, "from": e.id, "to": null, "strategy": "compound", "numberBase": "decimal",
            "compound": {"head": ten.id, "modifier": digit.id},
            "note": format!("\"{}\" counted by tens, \"{} ten\", in place of twenties, under contact (as Irish and Scottish Gaelic and Belgian French did)", g, d),
        }));
    }
    events
}
