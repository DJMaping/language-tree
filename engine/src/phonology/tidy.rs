//! js/engine/phonology/tidy.js: the counter-pressure between sound changes (stranded segments, cross-product vowel
//! systems, triple segments, and reduction of frequent compounds).
//!
//! The JS returns an entry object itself when nothing changed and a new one otherwise, and callers compare by
//! identity. Here the outputs carry a `changed` flag per entry for that.
use crate::features::{consonant, vowel};
use crate::jsmath;
use crate::phonology::phonotactics::absorb_glides_opt;
use crate::types::{truthy, Entry, Features, Ph, PhType, Phoneme};
use crate::fx::{IndexMap, IndexSet};
use std::sync::Arc;

const LOAD_FLOOR: f64 = 0.0006;
const ABSOLUTE_FLOOR: f64 = 2.0;
const VOWEL_CEILING: usize = 24;
const COLLISION_BUDGET: f64 = 0.002;
const CORE_COLLISION_WEIGHT: f64 = 25.0;
const V_MARKED: [&str; 3] = ["tone", "long", "nasal"];
const C_MARKED: [&str; 5] = ["long", "aspirated", "glottalised", "labialised", "palatalised"];
const STRAY_FLOOR: f64 = 0.002;
const PLACE_ORDER: [&str; 13] = ["bilabial", "labiodental", "dental", "alveolar", "postalveolar", "retroflex", "alveolopalatal", "palatal", "velar", "labiovelar", "uvular", "pharyngeal", "glottal"];
const MANNER_ORDER: [&str; 7] = ["stop", "affricate", "fricative", "nasal", "trill", "tap", "approximant"];

fn key_of(form: &[Ph]) -> String { form.iter().map(|p| p.ipa.as_str()).collect() }
fn isv(p: &Phoneme) -> bool { p.kind == PhType::V }

/// `unmark(ph, feat)`: the phoneme with one marked feature removed.
fn unmark(ph: &Phoneme, feat: &str) -> Phoneme {
    match &ph.f {
        Features::V(v) => {
            let mut f = v.clone();
            match feat { "tone" => f.tone = None, "long" => f.long = false, "nasal" => f.nasal = false, other => { f.extra.insert(other.into(), false.into()); } }
            vowel(f)
        }
        Features::C(c) => {
            let mut f = c.clone();
            match feat { "long" => f.long = false, "aspirated" => f.aspirated = false, "glottalised" => f.glottalised = false, "labialised" => f.labialised = false, "palatalised" => f.palatalised = false, "tone" => { f.extra.insert("tone".into(), serde_json::Value::Null); } other => { f.extra.insert(other.into(), false.into()); } }
            consonant(f)
        }
    }
}

fn idx(list: &[&str], x: &str) -> f64 { list.iter().position(|p| *p == x).map_or(-1.0, |i| i as f64) }

/// `distance(a, b)` between two segments of one type.
fn distance(a: &Phoneme, b: &Phoneme) -> f64 {
    if let (Some(x), Some(y)) = (a.vow(), b.vow()) {
        return jsmath::abs(x.height - y.height)
            + 1.5 * jsmath::abs(x.back - y.back)
            + if x.round == y.round { 0.0 } else { 1.0 }
            + if x.nasal == y.nasal { 0.0 } else { 2.0 }
            + if x.long == y.long { 0.0 } else { 1.5 }
            + if x.tone.unwrap_or(0.0) == y.tone.unwrap_or(0.0) { 0.0 } else { 1.5 };
    }
    let (x, y) = (a.cons().unwrap(), b.cons().unwrap());
    // a consonant has no `nasal` key: undefined === undefined
    jsmath::abs(idx(&PLACE_ORDER, &x.place) - idx(&PLACE_ORDER, &y.place))
        + 1.5 * jsmath::abs(idx(&MANNER_ORDER, &x.manner) - idx(&MANNER_ORDER, &y.manner))
        + if x.voice == y.voice { 0.0 } else { 1.0 }
        + 0.0
        + if x.lateral == y.lateral { 0.0 } else { 3.0 }
        + if x.aspirated == y.aspirated { 0.0 } else { 1.0 }
}

fn merge_target(ph: &Phoneme, survivors: &IndexMap<String, Ph>) -> Option<Ph> {
    let marked: &[&str] = if isv(ph) { &V_MARKED } else { &C_MARKED };
    let has = |p: &Phoneme| survivors.contains_key(&p.ipa);
    for &feat in marked { let t = unmark(ph, feat); if has(&t) { return Some(Arc::new(t)); } }
    for &a in marked {
        for &b in marked {
            if a == b { continue; }
            let t = unmark(&unmark(ph, a), b);
            if has(&t) { return Some(Arc::new(t)); }
        }
    }
    let mut bare = ph.clone();
    for &feat in marked { bare = unmark(&bare, feat); }
    if has(&bare) && bare.ipa != ph.ipa { return Some(Arc::new(bare)); }
    let (mut best, mut best_d): (Option<Ph>, f64) = (None, f64::INFINITY);
    for cand in survivors.values() {
        if cand.kind != ph.kind || cand.ipa == ph.ipa { continue; }
        let d = distance(ph, cand);
        if d < best_d { best_d = d; best = Some(cand.clone()); }
    }
    best
}

fn collision_cost(entries: &[&Entry], from: &str, to: &Phoneme, form_index: &IndexMap<String, String>) -> f64 {
    let mut cost = 0.0;
    for e in entries {
        if e.retired() { continue; }
        let mut touched = false;
        let mut key = String::new();
        for ph in &e.form { if ph.ipa == from { touched = true; key += &to.ipa; } else { key += &ph.ipa; } }
        if !touched { continue; }
        let Some(clash) = form_index.get(&key) else { continue };
        if clash.is_empty() || *clash == e.id { continue; }
        cost += if e.core { CORE_COLLISION_WEIGHT } else { 1.0 };
    }
    cost
}

/// `planStrays(entries, plan)`: the sounds only a handful of the wider words have, and the older words' nearest to each.
fn plan_strays(entries: &[Entry], plan: &IndexMap<String, Ph>) -> IndexMap<String, Ph> {
    let mut survivors: IndexMap<String, Ph> = IndexMap::default();
    for e in entries.iter().filter(|e| !wider(e)) {
        for ph in &e.form { if !plan.contains_key(&ph.ipa) && !survivors.contains_key(&ph.ipa) { survivors.insert(ph.ipa.clone(), ph.clone()); } }
    }
    let mut strays: IndexMap<String, (Ph, f64)> = IndexMap::default();
    for e in entries.iter().filter(|e| wider(e)) {
        for (i, ph) in e.form.iter().enumerate() {
            if e.form[..i].iter().any(|p| p.ipa == ph.ipa) || survivors.contains_key(&ph.ipa) || plan.contains_key(&ph.ipa) { continue; }
            strays.entry(ph.ipa.clone()).or_insert_with(|| (ph.clone(), 0.0)).1 += 1.0;
        }
    }
    let floor = jsmath::max(ABSOLUTE_FLOOR, jsmath::round(entries.len() as f64 * STRAY_FLOOR));
    strays.into_iter().filter(|(_, (_, n))| *n <= floor)
        .filter_map(|(ipa, (ph, _))| merge_target(&ph, &survivors).map(|to| (ipa, to))).collect()
}

/// `planPruning(entries)`: doomed ipa -> its replacement phoneme.
pub fn plan_pruning(entries: &[&Entry]) -> IndexMap<String, Ph> {
    let mut counts: IndexMap<String, f64> = IndexMap::default();
    let mut by_ipa: IndexMap<String, Ph> = IndexMap::default();
    let mut total = 0.0;
    for e in entries {
        for ph in &e.form {
            *counts.entry(ph.ipa.clone()).or_insert(0.0) += 1.0;
            if !by_ipa.contains_key(&ph.ipa) { by_ipa.insert(ph.ipa.clone(), ph.clone()); }
            total += 1.0;
        }
    }
    if total == 0.0 { return IndexMap::default(); }
    let mut form_index: IndexMap<String, String> = IndexMap::default();
    for e in entries {
        if e.retired() { continue; }
        let k = key_of(&e.form);
        if !form_index.contains_key(&k) { form_index.insert(k, e.id.clone()); }
    }
    let floor = jsmath::max(ABSOLUTE_FLOOR, jsmath::round(total * LOAD_FLOOR));
    let mut candidates: Vec<String> = counts.iter().filter(|(_, n)| **n <= floor).map(|(k, _)| k.clone()).collect();
    let is_v = |k: &str| isv(&by_ipa[k]);
    let vowel_keys: Vec<&String> = counts.keys().filter(|k| is_v(k)).collect();
    if vowel_keys.len() > VOWEL_CEILING {
        let mut spare: Vec<&String> = vowel_keys.iter().copied().filter(|k| !candidates.contains(k)).collect();
        spare.sort_by(|a, b| crate::js::ord(counts[*a] - counts[*b]));
        for ipa in spare {
            if vowel_keys.len() - candidates.iter().filter(|c| is_v(c)).count() <= VOWEL_CEILING { break; }
            candidates.push(ipa.clone());
        }
    }
    if candidates.is_empty() { return IndexMap::default(); }
    candidates.sort_by(|a, b| crate::js::ord(counts[a] - counts[b]));
    let mut doomed: IndexSet<String> = IndexSet::default();
    let mut plan: IndexMap<String, Ph> = IndexMap::default();
    let budget = jsmath::max(1.0, jsmath::round(entries.len() as f64 * COLLISION_BUDGET));
    for ipa in &candidates {
        let mut survivors: IndexMap<String, Ph> = IndexMap::default();
        for (k, ph) in &by_ipa { if !doomed.contains(k) && k != ipa { survivors.insert(k.clone(), ph.clone()); } }
        let ph = &by_ipa[ipa];
        if !survivors.values().any(|p| p.kind == ph.kind) { continue; }
        let Some(target) = merge_target(ph, &survivors) else { continue };
        if collision_cost(entries, ipa, &target, &form_index) > budget { continue; }
        doomed.insert(ipa.clone());
        plan.insert(ipa.clone(), target);
    }
    plan
}

/// `capGeminates(form)`: None where the JS returns the input itself.
pub fn cap_geminates_opt(form: &[Ph]) -> Option<Vec<Ph>> {
    let mut f: &[Ph] = form;
    let mut sliced = false;
    if f.len() > 2 && f[0].kind == PhType::C && f[0].ipa == f[1].ipa { f = &f[1..]; sliced = true; }
    let mut run = 1;
    let mut needed = false;
    for i in 1..f.len() {
        run = if f[i].ipa == f[i - 1].ipa { run + 1 } else { 1 };
        if run >= 3 { needed = true; break; }
    }
    if !needed { return if sliced { Some(f.to_vec()) } else { None }; }
    let mut out: Vec<Ph> = vec![];
    for ph in f {
        let n = out.len();
        if n >= 2 && out[n - 1].ipa == ph.ipa && out[n - 2].ipa == ph.ipa { continue; }
        out.push(ph.clone());
    }
    Some(out)
}

/// `capGeminates(form)`.
pub fn cap_geminates(form: &[Ph]) -> Vec<Ph> { cap_geminates_opt(form).unwrap_or_else(|| form.to_vec()) }

fn eligible(e: &Entry) -> bool { !e.retired() && !truthy(e.get("paradigm")) }
fn wider(e: &Entry) -> bool { truthy(e.get("wider")) }

/// What reduceFrequent and tidyLexicon return: the entries, which of them are new objects in the JS, and the count.
#[derive(Clone, Debug)]
pub struct Reduced { pub entries: Vec<Entry>, pub changed: Vec<bool>, pub reduced: f64 }

/// `reduceFrequent(entries, {rankCutoff, maxSteps})` (JS defaults 300 and 2).
pub fn reduce_frequent(entries: &[Entry], rank_cutoff: f64, max_steps: f64) -> Reduced {
    let unchanged = || Reduced { entries: entries.to_vec(), changed: vec![false; entries.len()], reduced: 0.0 };
    let reducible = |e: &Entry| eligible(e) && e.get("compoundOf").map_or(false, |v| !v.is_null()) && !wider(e);
    let lengths: Vec<f64> = entries.iter().filter(|e| eligible(e) && !wider(e)).map(|e| e.form.len() as f64).collect();
    if lengths.len() < 20 { return unchanged(); }
    let mean = lengths.iter().fold(0.0, |a, b| a + b) / lengths.len() as f64;
    let mut taken: IndexSet<String> = IndexSet::default();
    for e in entries { if !wider(e) { taken.insert(key_of(&e.form)); } }
    let target_for = |rank: f64| mean * (0.72 + 0.28 * jsmath::min(1.0, rank / rank_cutoff));
    let mut best_rank: IndexMap<String, f64> = IndexMap::default();
    for e in entries {
        if !eligible(e) { continue; }
        let k = key_of(&e.form);
        let r = e.rank;
        match best_rank.get(&k) { Some(b) if !(r < *b) => {}, _ => { best_rank.insert(k, r); } }
    }
    let mut reduced = 0.0;
    // key -> (form decided, the entry whose form it is when unreduced)
    let mut decided: IndexMap<String, (Vec<Ph>, Option<usize>)> = IndexMap::default();
    let mut out = Vec::with_capacity(entries.len());
    let mut changed = Vec::with_capacity(entries.len());
    for (ei, e) in entries.iter().enumerate() {
        if !reducible(e) { out.push(e.clone()); changed.push(false); continue; }
        let key = key_of(&e.form);
        let rank = best_rank.get(&key).copied().unwrap_or(999.0);
        if rank >= rank_cutoff { out.push(e.clone()); changed.push(false); continue; }
        if !decided.contains_key(&key) {
            let mut form: Vec<Ph> = e.form.clone();
            let mut same = true;
            let target = target_for(rank);
            let mut step = 0.0;
            while step < max_steps && (form.len() as f64) > target {
                let mut applied = false;
                let mut i = 1;
                while i + 1 < form.len() {
                    if !isv(&form[i]) { i += 1; continue; }
                    let mut cand: Vec<Ph> = form[..i].to_vec();
                    cand.extend(form[i + 1..].iter().cloned());
                    if !cand.iter().any(|p| isv(p)) { i += 1; continue; }
                    let mut run = 0; let mut bad = false;
                    for ph in &cand { run = if ph.kind == PhType::C { run + 1 } else { 0 }; if run >= 3 { bad = true; break; } }
                    if bad { i += 1; continue; }
                    let k = key_of(&cand);
                    if taken.contains(&k) { i += 1; continue; }
                    taken.insert(k);
                    form = cand;
                    same = false;
                    reduced += 1.0;
                    applied = true;
                    break;
                }
                if !applied { break; }
                step += 1.0;
            }
            decided.insert(key.clone(), (form, if same { Some(ei) } else { None }));
        }
        let (form, origin) = &decided[&key];
        if *origin == Some(ei) { out.push(e.clone()); changed.push(false); continue; }
        let mut n = e.clone();
        n.form = form.clone();
        n.ipa = key_of(form);
        out.push(n);
        changed.push(true);
    }
    Reduced { entries: out, changed, reduced }
}

/// What tidyLexicon returns.
#[derive(Clone, Debug)]
pub struct Tidied { pub entries: Vec<Entry>, pub changed: Vec<bool>, pub merges: Vec<String> }

/// `tidyLexicon(entries)`.
pub fn tidy_lexicon(entries: &[Entry]) -> Tidied {
    let older: Vec<&Entry> = entries.iter().filter(|e| !wider(e)).collect();
    let mut plan = plan_pruning(&older);
    for (ipa, to) in plan_strays(entries, &plan) { plan.insert(ipa, to); }
    let merges = plan.iter().map(|(from, to)| format!("{} > {}", from, to.ipa)).collect();
    let mut out = Vec::with_capacity(entries.len());
    let mut changed = Vec::with_capacity(entries.len());
    for e in entries {
        let mut form: Option<Vec<Ph>> = None; // Some = a new array
        if !plan.is_empty() {
            let mut touched = false;
            let mapped: Vec<Ph> = e.form.iter().map(|ph| match plan.get(&ph.ipa) { Some(t) => { touched = true; t.clone() } None => ph.clone() }).collect();
            if touched { form = Some(mapped); }
        }
        let cur: &[Ph] = form.as_deref().unwrap_or(&e.form);
        let capped1 = cap_geminates_opt(cur);
        let c1: &[Ph] = capped1.as_deref().unwrap_or(cur);
        let capped2 = absorb_glides_opt(c1);
        if capped1.is_none() && capped2.is_none() && form.is_none() { out.push(e.clone()); changed.push(false); continue; }
        let fin: Vec<Ph> = capped2.or(capped1).or(form).unwrap();
        let mut n = e.clone();
        n.ipa = key_of(&fin);
        n.form = fin;
        out.push(n);
        changed.push(true);
    }
    Tidied { entries: out, changed, merges }
}
