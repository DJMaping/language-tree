//! js/engine/morphology/type-measure.js: a language's morphological type measured from what it now is (WALS 20A-22A
//! as scripts/build-earth.js reads them), and the morphology chapters the paradigms answer (26A, 66A, 67A, 69A,
//! 101A, 102A). The state is passed as the pieces it reads.
use crate::features::word_to_ipa_stressed;
use crate::js;
use crate::morphology::paradigm::{is_irregular_class, is_mood_cell, slot_of, stem_tail};
use crate::types::{truthy, Cell, Entry, InflectionClass, Paradigm, Ph, Syntax};
use crate::fx::{IndexMap, IndexSet};
use serde::Serialize;
use serde_json::Value;

/// The parts of a state type-measure reads: `state.paradigm`, `state.entries`, `state.syntax`.
#[derive(Clone, Copy)]
pub struct MState<'a> { pub paradigm: Option<&'a Paradigm>, pub entries: &'a [Entry], pub syntax: Option<&'a Syntax> }

fn key(f: Option<&[Ph]>) -> String { f.map_or(String::new(), word_to_ipa_stressed) }

/// mainClass's result: the class and its exemplar's stem.
pub struct Main<'a> { pub cls: &'a str, pub c: &'a InflectionClass, pub stem: &'a [Ph] }

/// mainClass: the largest regular class of a part of speech, with its exemplar's stem.
fn main_class<'a>(st: &MState<'a>, pos: &str) -> Option<Main<'a>> {
    let mut best: Option<(&str, &InflectionClass)> = None;
    for (cls, c) in st.paradigm.map(|p| p.classes.iter()).into_iter().flatten() {
        if c.pos != pos || is_irregular_class(cls) || c.cells.is_empty() { continue; }
        if best.map_or(true, |(_, b)| c.members > b.members) { best = Some((cls, c)); }
    }
    let (cls, c) = best?;
    let ex = c.exemplar_id.as_deref()?;
    let stem = st.entries.iter().find(|e| e.id == ex)?;
    Some(Main { cls, c, stem: &stem.form })
}

/// What subjectAgreement returns.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Agreement { pub subject: bool, pub rich: bool }

/// `subjectAgreement(state)`: whether the verb tells its persons apart, and well enough to name its subject.
pub fn subject_agreement(st: &MState) -> Agreement {
    let v = main_class(st, "v");
    let prs: Vec<String> = v.as_ref().map(|v| v.c.cells.iter().filter(|(k, _)| slot_of(k) == "PRS" && !k.contains('>')).map(|(_, x)| key(Some(&x.form))).collect()).unwrap_or_default();
    let distinct = prs.iter().collect::<IndexSet<_>>().len();
    Agreement { subject: v.is_some() && distinct > 1, rich: v.is_some() && distinct > 1 && distinct as f64 >= 0.75 * prs.len() as f64 }
}

const TENSE_SLOTS: [&str; 3] = ["PST", "REM", "FUT"];
const PERSONS: [&str; 6] = ["3SG", "1SG", "2SG", "1PL", "2PL", "3PL"];

fn form_of<'a>(cells: &'a IndexMap<String, Cell>, k: &str) -> Option<&'a [Ph]> { cells.get(k).map(|c| c.form.as_slice()) }

/// tensePairs: each person's (base, slot) forms, where the verb has both.
fn tense_pairs<'a>(cells: &'a IndexMap<String, Cell>, slot: &str, base: &str) -> Vec<(&'a [Ph], &'a [Ph])> {
    PERSONS.iter().filter_map(|p| {
        let a = form_of(cells, &format!("{}.{}", base, p))?;
        let b = form_of(cells, &format!("{}.{}", slot, p))?;
        if a.is_empty() || b.is_empty() { None } else { Some((a, b)) }
    }).collect()
}

/// The non-mood slots of a verb's cells other than the present, in first-seen order.
fn slots_of(cells: &IndexMap<String, Cell>, no_object: bool) -> Vec<String> {
    let mut s: IndexSet<String> = IndexSet::default();
    for k in cells.keys() { if !is_mood_cell(k) && !(no_object && k.contains('>')) { s.insert(slot_of(k).to_string()); } }
    s.into_iter().filter(|x| x != "PRS").collect()
}

fn values_of(v: &Value) -> Vec<&Value> {
    match v { Value::Object(o) => o.values().collect(), Value::Array(a) => a.iter().collect(), _ => vec![] }
}

/// `verbSynthesis(state)`: the categories one verb form carries (WALS 22A, the engine's coarser set).
pub fn verb_synthesis(st: &MState) -> f64 {
    let v = main_class(st, "v");
    let mut n = 0.0;
    if let Some(v) = &v {
        let cells = &v.c.cells;
        let forms = |pred: &dyn Fn(&str) -> bool| -> usize { cells.iter().filter(|(k, _)| pred(k)).map(|(_, x)| key(Some(&x.form))).collect::<IndexSet<_>>().len() };
        let slots = slots_of(cells, false);
        let differs = |s: &str| tense_pairs(cells, s, "PRS").iter().any(|(a, b)| key(Some(a)) != key(Some(b)));
        if slots.iter().any(|s| TENSE_SLOTS.contains(&s.as_str()) && differs(s)) { n += 1.0; }
        if slots.iter().any(|s| !TENSE_SLOTS.contains(&s.as_str()) && differs(s)) { n += 1.0; }
        if forms(&|k| slot_of(k) == "PRS" && !k.contains('>')) > 1 { n += 1.0; }
        if cells.keys().any(|k| k.contains('>')) { n += 1.0; }
        let imp = cells.get("IMP.2SG").is_some_and(|c| key(Some(&c.form)) != key(form_of(cells, "PRS.2SG")));
        if imp || cells.keys().any(|k| slot_of(k) == "IRR") { n += 1.0; }
    }
    if let Some(s) = st.syntax {
        if s.negation == "prefix" || s.negation == "suffix" { n += 1.0; }
        if s.polar == "verb-suffix" { n += 1.0; }
    }
    let terms = st.paradigm.and_then(|p| p.categories.rest.get("evidentials")).and_then(|e| e.get("terms")).filter(|t| truthy(Some(t)));
    let nfh = v.as_ref().is_some_and(|v| v.c.cells.keys().any(|k| slot_of(k) == "NFH"));
    if nfh || terms.is_some_and(|t| values_of(t).iter().any(|x| x.get("coding").and_then(|c| c.as_str()) == Some("affix"))) { n += 1.0; }
    if st.entries.iter().any(|e| truthy(e.get("compoundOf").and_then(|c| c.get("incorporated"))) && !e.retired()) { n += 1.0; }
    n
}

/// `String(x)` of a part that may be missing.
fn part(p: &[&str], i: usize) -> String { p.get(i).map_or("undefined".to_string(), |s| s.to_string()) }

/// check: is the a-category's marker one ending across the b-cells (Some(false)), or fused (Some(true))?
fn check(m: &Main, a: usize, b: usize) -> Option<bool> {
    let cells = &m.c.cells;
    let mut tails: IndexMap<&str, Vec<u16>> = IndexMap::default();
    for (k, x) in cells {
        if is_mood_cell(k) || k.contains('>') { continue; }
        let t: String = stem_tail(m.stem, &x.form).iter().map(|p| p.ipa.as_str()).collect();
        tails.insert(k, js::to16(&t));
    }
    let parts: Vec<Vec<&str>> = tails.keys().map(|k| k.split('.').collect()).collect();
    let a_vals: Vec<String> = parts.iter().map(|p| part(p, a)).collect::<IndexSet<_>>().into_iter().collect();
    let b_vals: Vec<String> = parts.iter().map(|p| part(p, b)).collect::<IndexSet<_>>().into_iter().collect();
    if a_vals.len() < 2 || b_vals.len() < 2 { return None; }
    let (mut separable, mut total) = (0.0f64, 0.0f64);
    let base = &a_vals[0];
    for av in &a_vals[1..] {
        let mut diffs: IndexMap<String, f64> = IndexMap::default();
        for bv in &b_vals {
            let cell_of = |x: &str| if a == 0 { format!("{}.{}", x, bv) } else { format!("{}.{}", bv, x) };
            let (Some(t0), Some(t1)) = (tails.get(cell_of(base).as_str()), tails.get(cell_of(av).as_str())) else { continue };
            total += 1.0;
            let mut i = 0;
            while i < t0.len() && i < t1.len() && t0[t0.len() - 1 - i] == t1[t1.len() - 1 - i] { i += 1; }
            let d = format!("{}>{}", js::from16(&t0[..t0.len() - i]), js::from16(&t1[..t1.len() - i]));
            *diffs.entry(d).or_insert(0.0) += 1.0;
        }
        separable += diffs.values().fold(0.0, |m, v| crate::jsmath::max(m, *v));
    }
    if total != 0.0 { Some(separable / total < 0.5) } else { None }
}

/// `cumulativeExponence(state)`: does one noun ending carry case and number together (WALS 21A)?
pub fn cumulative_exponence(st: &MState) -> bool {
    match main_class(st, "n") { Some(n) => check(&n, 1, 0) == Some(true), None => false }
}

/// sideOf: where an affix sits, read off a form against its base.
fn side_of(base: &[Ph], form: &[Ph], consonants_only: bool) -> Option<&'static str> {
    if base.is_empty() || form.is_empty() || key(Some(base)) == key(Some(form)) { return None; }
    let mut p = 0;
    while p < base.len() && p < form.len() && base[p].ipa == form[p].ipa { p += 1; }
    let mut s = 0;
    while s < base.len() && s < form.len() && base[base.len() - 1 - s].ipa == form[form.len() - 1 - s].ipa { s += 1; }
    let half = base.len().div_ceil(2);
    if p >= s && p >= half { return Some("suffix"); }
    if s > p && s >= half { return Some("prefix"); }
    if consonants_only { return None; }
    let cons = |f: &[Ph]| -> Vec<Ph> { f.iter().filter(|x| x.kind != crate::types::PhType::V).cloned().collect() };
    let (bc, fc) = (cons(base), cons(form));
    let join = |f: &[Ph]| f.iter().map(|x| x.ipa.as_str()).collect::<Vec<_>>().join(",");
    if bc.len() < 2 || fc.is_empty() || join(&bc) == join(&fc) { return None; }
    side_of(&bc, &fc, true)
}

fn dominant(sides: &[&'static str]) -> Option<&'static str> {
    if sides.is_empty() { return None; }
    let p = sides.iter().filter(|x| **x == "prefix").count() as f64 / sides.len() as f64;
    Some(if p >= 0.75 { "prefix" } else if p <= 0.25 { "suffix" } else { "mixed" })
}

/// What morphologyChapters returns.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Chapters {
    pub affixation: &'static str,
    pub past_tense: &'static str,
    pub future_tense: &'static str,
    pub tense_position: &'static str,
    pub subject_expression: &'static str,
    pub person_marking: &'static str,
}

/// `morphologyChapters(state)`.
pub fn morphology_chapters(st: &MState) -> Chapters {
    let cats = st.paradigm.map(|p| &p.categories);
    let v = main_class(st, "v");
    let n = main_class(st, "n");
    let empty = IndexMap::default();
    let cells = v.as_ref().map_or(&empty, |v| &v.c.cells);
    let slots = slots_of(cells, true);
    let distinct = |s: &str| tense_pairs(cells, s, "PRS").iter().any(|(a, b)| key(Some(a)) != key(Some(b)));
    let side_of_slot = |s: &str| -> Option<&'static str> {
        let sides: Vec<&'static str> = tense_pairs(cells, s, "PRS").iter().filter(|(a, b)| key(Some(a)) != key(Some(b))).filter_map(|(a, b)| side_of(a, b, false)).collect();
        dominant(&sides)
    };
    let sides_found: Vec<&'static str> = slots.iter().filter(|s| distinct(s)).filter_map(|s| side_of_slot(s)).collect();
    let mut tense_sides: IndexSet<&'static str> = IndexSet::default();
    for s in &sides_found { if *s == "mixed" { tense_sides.insert("prefix"); tense_sides.insert("suffix"); } else { tense_sides.insert(s); } }
    let pasts: Vec<&str> = ["PST", "REM"].into_iter().filter(|s| slots.iter().any(|x| x == s) && distinct(s)).collect();
    let tense_position = if tense_sides.is_empty() { "none" } else if tense_sides.len() > 1 { "mixed" } else if tense_sides.contains("prefix") { "prefixes" } else { "suffixes" };
    let Agreement { subject, rich } = subject_agreement(st);
    let subj = cats.and_then(|c| c.rest.get("pronouns")).and_then(|p| p.get("subject"));
    let clitic: Option<&Value> = if subj.and_then(|s| s.get("stage")).and_then(|s| s.as_str()) == Some("clitic") { subj.and_then(|s| s.get("host")) } else { None };
    let clitic_is = |h: &str| clitic.and_then(|c| c.as_str()) == Some(h);
    let absolutive = cats.is_some_and(|c| c.agreement == "absolutive");
    let object = v.is_some() && cells.keys().any(|k| k.contains('>'));
    let not_isolating = cats.map_or(true, |c| c.kind != "isolating");
    Chapters {
        affixation: affixation_of(st, v.as_ref(), n.as_ref(), &tense_sides),
        past_tense: if pasts.is_empty() { "no past tense" }
            else if pasts.len() == 2 && tense_pairs(cells, "REM", "PST").iter().any(|(a, b)| key(Some(a)) != key(Some(b))) { "present, 2-3 remoteness distinctions" }
            else { "present, no remoteness distinctions" },
        future_tense: if slots.iter().any(|s| s == "FUT") && distinct("FUT") { "inflectional future" } else { "no inflectional future" },
        tense_position,
        subject_expression: if clitic_is("second") { "subject clitics" } else if clitic_is("aux") { "pronouns in another position" }
            else if rich { if absolutive { "mixed" } else { "subject affixes on verb" } }
            else if subject || not_isolating || truthy(clitic) { "obligatory pronouns" } else { "optional pronouns" },
        person_marking: if subject && object { "both A and P" } else if subject { if absolutive { "only the P argument" } else { "only the A argument" } }
            else if object { "only the P argument" } else { "no person marking" },
    }
}

type Pair<'a> = (Option<&'a [Ph]>, Option<&'a [Ph]>);

/// affixationOf: WALS 26A as Dryer computed it, by kinds of inflection weighted.
fn affixation_of(st: &MState, v: Option<&Main>, n: Option<&Main>, tense_sides: &IndexSet<&'static str>) -> &'static str {
    let (mut pre, mut suf) = (0.0f64, 0.0f64);
    let mut add = |w: f64, side: Option<&str>| match side {
        Some("prefix") => pre += w,
        Some("suffix") => suf += w,
        Some("mixed") => { pre += w / 2.0; suf += w / 2.0; }
        _ => {}
    };
    let side_among = |pairs: Vec<Pair>| -> Option<&'static str> {
        let s: Vec<&'static str> = pairs.into_iter().filter_map(|(a, b)| {
            let (a, b) = (a.filter(|x| !x.is_empty())?, b.filter(|x| !x.is_empty())?);
            if key(Some(a)) == key(Some(b)) { return None; }
            side_of(a, b, false)
        }).collect();
        dominant(&s)
    };
    if let Some(n) = n {
        let nc = &n.c.cells;
        let keys: Vec<&String> = nc.keys().filter(|k| !is_mood_cell(k)).collect();
        let cases: Vec<String> = keys.iter().map(|k| part(&k.split('.').collect::<Vec<_>>(), 0)).collect::<IndexSet<_>>().into_iter().filter(|c| c != "DEF").collect();
        let nums: Vec<String> = keys.iter().map(|k| part(&k.split('.').collect::<Vec<_>>(), 1)).collect::<IndexSet<_>>().into_iter().collect();
        let f = |c: &str, x: &str| form_of(nc, &format!("{}.{}", c, x));
        let c0 = cases.first().cloned().unwrap_or_else(|| "undefined".into());
        let n0 = nums.first().cloned().unwrap_or_else(|| "undefined".into());
        add(2.0, side_among(cases.iter().skip(1).map(|c| (f(&c0, &n0), f(c, &n0))).collect()));
        add(1.0, side_among(nums.iter().skip(1).map(|x| (f(&c0, &n0), f(&c0, x))).collect()));
        add(1.0, side_among(nums.iter().map(|x| (f(&c0, x), f("DEF", x))).collect()));
    }
    if let Some(v) = v {
        let vc = &v.c.cells;
        let prs: Vec<&String> = vc.keys().filter(|k| slot_of(k) == "PRS" && !k.contains('>')).collect();
        add(2.0, side_among(prs.iter().skip(1).map(|k| (form_of(vc, prs[0]), form_of(vc, k))).collect()));
        if !tense_sides.is_empty() { add(2.0, Some(if tense_sides.len() > 1 { "mixed" } else { tense_sides[0] })); }
        let mut by_subject: IndexMap<String, Vec<&String>> = IndexMap::default();
        for k in vc.keys().filter(|k| slot_of(k) == "PRS" && k.contains('>')) {
            let s = k.split('.').nth(1).expect("Cannot read properties of undefined (reading 'split')").split('>').next().unwrap().to_string();
            by_subject.entry(s).or_default().push(k);
        }
        add(1.0, side_among(by_subject.values().flat_map(|ks| ks.iter().skip(1).map(|k| (form_of(vc, ks[0]), form_of(vc, k))).collect::<Vec<_>>()).collect()));
    }
    if let Some(s) = st.syntax {
        if s.negation == "prefix" || s.negation == "suffix" { add(1.0, Some(s.negation.as_str())); }
        if s.polar == "verb-suffix" { add(1.0, Some("suffix")); }
    }
    let total = pre + suf;
    if total <= 2.0 { return "little affixation"; }
    if suf / total > 0.8 { "strongly suffixing" } else if suf / total > 0.6 { "weakly suffixing" }
    else if pre / total > 0.8 { "strongly prefixing" } else if pre / total > 0.6 { "weakly prefixing" } else { "equal prefixing and suffixing" }
}

/// `morphologyValue(state)`: the type WALS would give the language.
pub fn morphology_value(st: &MState) -> &'static str {
    let s = verb_synthesis(st);
    if s <= 1.0 { return "isolating"; }
    if s >= 6.0 { return "polysynthetic"; }
    if cumulative_exponence(st) { "fusional" } else { "agglutinative" }
}

/// For the parity harness: the class mainClass picks, `(cls, stem ipa)`.
pub fn main_class_of(st: &MState, pos: &str) -> Option<(String, String)> {
    main_class(st, pos).map(|m| (m.cls.to_string(), m.stem.iter().map(|p| p.ipa.as_str()).collect::<String>()))
}
