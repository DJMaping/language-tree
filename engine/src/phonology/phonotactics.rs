//! js/engine/phonology/phonotactics.js: syllable structure, stress, and the repairs that keep words sayable.
//!
//! The JS functions take any object shaped like a phonotactics (a built one, `DEFAULT_PT`, profile.js's mining
//! pt with `coda.allowed: null` and no stress, Lastnu's from lastnu.json), reading each key with `?.`, `??` and
//! `||`. [`PtView`] carries exactly what they read, with JS's absent/null/value distinctions: build one from a
//! state's [`Phonotactics`] (`PtView::from(&pt)`) or from any JSON (`PtView::from_value`).
use crate::features::{consonant, parse_word, sonority_of, vowel};
use crate::js;
use crate::jsmath;
use crate::rng::{derive, Rng};
use crate::types::{Coda, ConsF, Nucleus, Onset, Ph, PhType, Phoneme, Phonotactics, Rest, VowF};
use crate::fx::{IndexMap, IndexSet};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::sync::{Arc, OnceLock};

// ---------------------------------------------------------------------------------------------------------------
// Stress systems
// ---------------------------------------------------------------------------------------------------------------

/// STRESS_RULES: key, label, note.
pub const STRESS_RULES: [(&str, &str, &str); 6] = [
    ("initial", "fixed initial", "Stress always on the first syllable. Erodes suffixes; drives loss of case marking and a shift to analytic syntax. (Proto-Germanic, Finnish, Hungarian, Czech.)"),
    ("final", "fixed final", "Stress always on the last syllable. Protects suffixes, erodes initial and medial syllables. (French, Persian, Turkish.)"),
    ("penultimate", "fixed penultimate", "Stress on the second-to-last syllable. Erodes the final syllable but shelters the stem. (Polish, Swahili, Quechua.)"),
    ("antepenultimate", "fixed antepenultimate", "Stress on the third-to-last syllable. Rare as a fixed rule; produces long unstressed tails that erode fast. (Macedonian.)"),
    ("moraicTrochee", "weight-sensitive (moraic trochee)", "Stress the penult if it is heavy (long vowel or closed), otherwise the antepenult \u{2014} the Latin Rule. Because stress then depends on syllable weight, a sound change that alters weight moves the stress, and paradigms fracture into irregular classes instead of levelling. (Latin, Classical Arabic.)"),
    ("iambic", "weight-sensitive iamb", "Stress the second mora of a foot built from the left. Tends to lengthen stressed vowels and reduce or delete the unstressed ones between feet. (Many Algonquian and Australian languages.)"),
];

/// `STRESS_RULES[key]` as `{label, note}`.
pub fn stress_rule(key: &str) -> Option<(&'static str, &'static str)> {
    STRESS_RULES.iter().find(|(k, _, _)| *k == key).map(|(_, l, n)| (*l, *n))
}

/// STRESS_RULES as the JS object (for the parity table check).
pub fn stress_rules_value() -> Value {
    let mut m = serde_json::Map::new();
    for (k, l, n) in STRESS_RULES { m.insert(k.into(), json!({"label": l, "note": n})); }
    Value::Object(m)
}

// ---------------------------------------------------------------------------------------------------------------
// What the functions read of a phonotactics
// ---------------------------------------------------------------------------------------------------------------

/// The keys of a phonotactics object the functions here read. `None` is an absent (or null) key.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PtView {
    /// `pt.onset` exists at all (`pt.onset.max` on a missing onset throws in JS).
    pub has_onset: bool,
    pub onset_max: Option<f64>,
    pub sonority_min_distance: Option<f64>,
    pub onset_licensed: Option<Vec<String>>,
    /// `forbidden` entries (only strings can equal an ipa).
    pub forbidden: Option<Vec<Value>>,
    /// `pt.onset.repair` when truthy.
    pub repair: Option<String>,
    pub diphthongs: Option<Vec<String>>,
    /// `pt.nucleus.longVowels === false`.
    pub long_vowels_false: bool,
    /// `pt.nucleus.epentheticVowel` when truthy (a string).
    pub epenthetic_vowel: Option<String>,
    pub has_coda: bool,
    /// `pt.coda.max` as a number (None when absent, null or not a number).
    pub coda_max: Option<f64>,
    /// `pt.coda.allowed`: None when null/absent; an empty list is still a list (truthy in JS).
    pub coda_allowed: Option<Vec<String>>,
    pub coda_licensed: Option<Vec<String>>,
    /// `pt.stress.rule` when truthy.
    pub stress_rule: Option<String>,
}

fn strs(v: Option<&Value>) -> Option<Vec<String>> {
    match v {
        Some(Value::Array(a)) => Some(a.iter().map(|x| match x { Value::String(s) => s.clone(), other => js::JsStr::js_str(other) }).collect()),
        _ => None,
    }
}
fn num(v: Option<&Value>) -> Option<f64> { v.and_then(|x| x.as_f64()) }
fn truthy_str(v: Option<&Value>) -> Option<String> {
    match v { Some(Value::String(s)) if !s.is_empty() => Some(s.clone()), _ => None }
}

impl PtView {
    /// From any JSON object shaped like a phonotactics (JS's optional chaining on every read).
    pub fn from_value(v: &Value) -> PtView {
        let o = v.get("onset").filter(|x| x.is_object());
        let n = v.get("nucleus").filter(|x| x.is_object());
        let c = v.get("coda").filter(|x| x.is_object());
        PtView {
            has_onset: o.is_some(),
            onset_max: o.and_then(|o| num(o.get("max"))),
            sonority_min_distance: o.and_then(|o| num(o.get("sonorityMinDistance"))),
            onset_licensed: o.and_then(|o| strs(o.get("licensedExceptions"))),
            forbidden: o.and_then(|o| o.get("forbidden")).and_then(|f| f.as_array().cloned()),
            repair: o.and_then(|o| truthy_str(o.get("repair"))),
            diphthongs: n.and_then(|n| strs(n.get("diphthongs"))),
            long_vowels_false: n.and_then(|n| n.get("longVowels")) == Some(&Value::Bool(false)),
            epenthetic_vowel: n.and_then(|n| truthy_str(n.get("epentheticVowel"))),
            has_coda: c.is_some(),
            coda_max: c.and_then(|c| num(c.get("max"))),
            coda_allowed: c.and_then(|c| strs(c.get("allowed"))),
            coda_licensed: c.and_then(|c| strs(c.get("licensedExceptions"))),
            stress_rule: v.get("stress").and_then(|s| truthy_str(s.get("rule"))),
        }
    }

    /// DEFAULT_PT as the JS object.
    pub fn default_pt_value() -> Value {
        json!({"onset": {"max": 2, "sonorityMinDistance": 1, "licensedExceptions": [], "forbidden": []},
            "nucleus": {"diphthongs": [], "longVowels": false}, "coda": {"max": 1, "allowed": null, "licensedExceptions": []},
            "syllabification": "onset-maximisation", "stress": {"rule": "penultimate"}})
    }

    /// DEFAULT_PT.
    pub fn default_pt() -> PtView {
        PtView {
            has_onset: true, onset_max: Some(2.0), sonority_min_distance: Some(1.0), onset_licensed: Some(vec![]), forbidden: Some(vec![]),
            repair: None, diphthongs: Some(vec![]), long_vowels_false: true, epenthetic_vowel: None,
            has_coda: true, coda_max: Some(1.0), coda_allowed: None, coda_licensed: Some(vec![]), stress_rule: Some("penultimate".into()),
        }
    }
}

impl From<&Phonotactics> for PtView {
    fn from(pt: &Phonotactics) -> PtView {
        PtView {
            has_onset: true,
            onset_max: Some(pt.onset.max),
            sonority_min_distance: Some(pt.onset.sonority_min_distance),
            onset_licensed: Some(pt.onset.licensed_exceptions.clone()),
            forbidden: Some(pt.onset.forbidden.clone()),
            repair: if pt.onset.repair.is_empty() { None } else { Some(pt.onset.repair.clone()) },
            diphthongs: Some(pt.nucleus.diphthongs.clone()),
            long_vowels_false: !pt.nucleus.long_vowels,
            epenthetic_vowel: truthy_str(pt.nucleus.rest.get("epentheticVowel")),
            has_coda: true,
            coda_max: Some(pt.coda.max),
            coda_allowed: Some(pt.coda.allowed.clone()),
            coda_licensed: Some(pt.coda.licensed_exceptions.clone()),
            stress_rule: truthy_str(pt.stress.get("rule")),
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Feature reads as JS does them (`ph.f.x` is undefined for a key the other type lacks)
// ---------------------------------------------------------------------------------------------------------------

fn c_lateral(p: &Phoneme) -> bool { p.cons().map_or(false, |c| c.lateral) }
fn manner(p: &Phoneme) -> Option<&str> { p.cons().map(|c| c.manner.as_str()) }
fn v_nasal(p: &Phoneme) -> bool { p.vow().map_or(false, |v| v.nasal) }
fn v_long(p: &Phoneme) -> bool { p.vow().map_or(false, |v| v.long) || p.cons().map_or(false, |c| c.long) }
fn v_stress_truthy(p: &Phoneme) -> bool { p.vow().map_or(false, |v| v.stress != 0.0 && !v.stress.is_nan()) }
fn isv(p: &Phoneme) -> bool { p.kind == PhType::V }

fn ipa_join(xs: &[Ph]) -> String { xs.iter().map(|p| p.ipa.as_str()).collect() }

// ---------------------------------------------------------------------------------------------------------------
// Syllabification
// ---------------------------------------------------------------------------------------------------------------

/// `isLegalOnset(cluster, pt)`.
pub fn is_legal_onset(cluster: &[Ph], pt: &PtView) -> bool {
    if cluster.is_empty() { return true; }
    if let Some(max) = pt.onset_max { if (cluster.len() as f64) > max { return false; } }
    if cluster.len() == 1 {
        return !pt.forbidden.as_ref().map_or(false, |f| f.iter().any(|x| x.as_str() == Some(cluster[0].ipa.as_str())));
    }
    let key = ipa_join(cluster);
    if pt.onset_licensed.as_ref().map_or(false, |l| l.iter().any(|x| *x == key)) { return true; }
    let min = pt.sonority_min_distance.unwrap_or(1.0);
    for i in 1..cluster.len() {
        let rise = sonority_of(Some(&cluster[i])) - sonority_of(Some(&cluster[i - 1]));
        if rise < min { return false; }
        if same_sonority_class(&cluster[i - 1], &cluster[i]) { return false; }
    }
    true
}

/// Liquid-with-liquid, nasal-with-nasal, glide-with-glide. (`ph.f?.nasal` is a vowel feature: a consonant's is
/// undefined, so two nasal consonants do not count as one class, as in the JS.)
fn same_sonority_class(a: &Phoneme, b: &Phoneme) -> bool {
    let cls = |ph: &Phoneme| -> Option<&'static str> {
        let m = manner(ph);
        if c_lateral(ph) || m == Some("trill") || m == Some("tap") { return Some("liquid"); }
        if v_nasal(ph) { return Some("nasal"); }
        if m == Some("approximant") { return Some("glide"); }
        None
    };
    let ca = cls(a);
    ca.is_some() && ca == cls(b)
}

/// `isLegalCoda(cluster, pt)`.
pub fn is_legal_coda(cluster: &[Ph], pt: &PtView) -> bool {
    if cluster.is_empty() { return true; }
    if let Some(max) = pt.coda_max { if (cluster.len() as f64) > max { return false; } }
    if let Some(allowed) = &pt.coda_allowed {
        if cluster.iter().any(|c| !allowed.iter().any(|a| *a == c.ipa)) {
            let key = ipa_join(cluster);
            if !pt.coda_licensed.as_ref().map_or(false, |l| l.iter().any(|x| *x == key)) { return false; }
        }
    }
    for i in 1..cluster.len() {
        if sonority_of(Some(&cluster[i])) > sonority_of(Some(&cluster[i - 1])) { return false; }
    }
    true
}

/// A syllable: `{onset, nucleus, coda, stress}` plus `appendix` on a first syllable with extrasyllabic segments.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Syll {
    pub onset: Vec<Ph>,
    pub nucleus: Vec<Ph>,
    pub coda: Vec<Ph>,
    pub stress: f64,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub appendix: Option<Vec<Ph>>,
}

/// `syllabify(phonemes, pt)` (pass `&PtView::default_pt()` for the JS default).
pub fn syllabify(phonemes: &[Ph], pt: &PtView) -> Vec<Syll> {
    let empty = vec![];
    let diphthongs = pt.diphthongs.as_ref().unwrap_or(&empty);
    let mut nuclei: Vec<Vec<usize>> = vec![];
    let mut i = 0;
    while i < phonemes.len() {
        if !isv(&phonemes[i]) { i += 1; continue; }
        let next = phonemes.get(i + 1);
        if let Some(next) = next.filter(|n| isv(n)) {
            let k = format!("{}{}", phonemes[i].ipa, next.ipa);
            if diphthongs.iter().any(|d| *d == k) {
                nuclei.push(vec![i, i + 1]);
                i += 2;
                continue;
            }
        }
        nuclei.push(vec![i]);
        i += 1;
    }
    if nuclei.is_empty() { return vec![Syll { onset: phonemes.to_vec(), nucleus: vec![], coda: vec![], stress: 0.0, appendix: None }]; }

    let mut sylls: Vec<Syll> = vec![];
    let mut appendix: Vec<Ph> = vec![];
    for n in 0..nuclei.len() {
        let first = nuclei[n][0];
        let prev_last: isize = if n == 0 { -1 } else { *nuclei[n - 1].last().unwrap() as isize };
        let between = &phonemes[(prev_last + 1) as usize..first];
        let mut split = between.len();
        while split > 0 && is_legal_onset(&between[split - 1..], pt) { split -= 1; }
        let onset = between[split..].to_vec();
        let leftover = between[..split].to_vec();
        if n > 0 {
            sylls.last_mut().unwrap().coda = leftover;
        } else if !leftover.is_empty() {
            appendix = leftover;
        }
        sylls.push(Syll { onset, nucleus: nuclei[n].iter().map(|&i| phonemes[i].clone()).collect(), coda: vec![], stress: 0.0, appendix: None });
    }
    let last = *nuclei.last().unwrap().last().unwrap();
    sylls.last_mut().unwrap().coda = phonemes[last + 1..].to_vec();
    if !appendix.is_empty() { sylls[0].appendix = Some(appendix); }
    sylls
}

/// `weightOf(syll)` in morae.
pub fn weight_of(s: &Syll) -> f64 {
    let mut morae = 0.0;
    for v in &s.nucleus { morae += if v_long(v) { 2.0 } else { 1.0 }; }
    if !s.coda.is_empty() { morae += 1.0; }
    morae
}
pub fn is_heavy(s: &Syll) -> bool { weight_of(s) >= 2.0 }

/// `assignStress(sylls, rule)` in place.
pub fn assign_stress(sylls: &mut [Syll], rule: &str) {
    if sylls.is_empty() { return; }
    for s in sylls.iter_mut() { s.stress = 0.0; }
    let n = sylls.len() as isize;
    let idx: isize = match rule {
        "initial" => 0,
        "final" => n - 1,
        "antepenultimate" => (n - 3).max(0),
        "moraicTrochee" => if n <= 2 { 0 } else if is_heavy(&sylls[(n - 2) as usize]) { n - 2 } else { n - 3 },
        "iambic" => {
            let mut idx = 1.min(n - 1);
            for i in 0..n { if is_heavy(&sylls[i as usize]) { idx = i; break; } }
            idx
        }
        _ => (n - 2).max(0),
    };
    sylls[idx as usize].stress = 1.0;
    if n >= 4 {
        let mut i = idx - 2;
        while i >= 0 { let s = &mut sylls[i as usize]; if s.stress == 0.0 || s.stress.is_nan() { s.stress = 2.0; } i -= 2; }
        let mut i = idx + 2;
        while i < n - 1 { let s = &mut sylls[i as usize]; if s.stress == 0.0 || s.stress.is_nan() { s.stress = 2.0; } i += 2; }
    }
}

/// `markStress(segments, pt, {force})`. Returns None where the JS returns the input itself (a lexical accent).
pub fn mark_stress_opt(segments: &[Ph], pt: &PtView, force: bool) -> Option<Vec<Ph>> {
    if !force && segments.iter().any(|p| isv(p) && v_stress_truthy(p)) { return None; }
    let mut sylls = syllabify(segments, pt);
    assign_stress(&mut sylls, pt.stress_rule.as_deref().unwrap_or("penultimate"));
    let mut out = Vec::with_capacity(segments.len());
    let mut seen = 0usize;
    for ph in segments {
        let Some(v) = ph.vow() else { out.push(ph.clone()); continue };
        let syll = sylls.get(syllable_index_of_nucleus(&sylls, seen));
        out.push(Arc::new(vowel(VowF { stress: syll.map_or(0.0, |s| s.stress), ..v.clone() })));
        seen += 1;
    }
    Some(out)
}

/// `markStress(segments, pt, {force})`.
pub fn mark_stress(segments: &[Ph], pt: &PtView, force: bool) -> Vec<Ph> {
    mark_stress_opt(segments, pt, force).unwrap_or_else(|| segments.to_vec())
}

fn syllable_index_of_nucleus(sylls: &[Syll], ord: usize) -> usize {
    let mut count = 0;
    for (i, s) in sylls.iter().enumerate() {
        count += s.nucleus.len();
        if ord < count { return i; }
    }
    sylls.len().wrapping_sub(1)
}

// ---------------------------------------------------------------------------------------------------------------
// Repairs
// ---------------------------------------------------------------------------------------------------------------

fn glide(palatal: bool) -> Ph {
    static J: OnceLock<Ph> = OnceLock::new();
    static W: OnceLock<Ph> = OnceLock::new();
    let mk = |place: &str| Arc::new(consonant(ConsF { place: place.into(), manner: "approximant".into(), voice: true, ..ConsF::default() }));
    if palatal { J.get_or_init(|| mk("palatal")).clone() } else { W.get_or_init(|| mk("labiovelar")).clone() }
}
fn trill() -> Ph {
    static T: OnceLock<Ph> = OnceLock::new();
    T.get_or_init(|| Arc::new(consonant(ConsF { place: "alveolar".into(), manner: "trill".into(), voice: true, ..ConsF::default() }))).clone()
}
/// `a.f.round || a.f.back === 3` picks /w/, else /j/.
fn glide_after(a: &Phoneme) -> Ph {
    let w = a.vow().map_or(false, |v| v.round || v.back == 3.0);
    glide(!w)
}

/// `repairHiatus(segments, pt)` (pt may be absent: `None`).
pub fn repair_hiatus(segments: &[Ph], pt: Option<&PtView>) -> Vec<Ph> {
    let empty = vec![];
    let licensed: &Vec<String> = pt.and_then(|p| p.diphthongs.as_ref()).unwrap_or(&empty);
    let lic = |a: &str, b: &str| { let k = format!("{}{}", a, b); licensed.iter().any(|d| *d == k) };
    let licenses_length = !pt.map_or(false, |p| p.long_vowels_false);
    let mut out: Vec<Ph> = absorb_glides(segments);
    if out.len() >= 2 && out.iter().all(|p| isv(p)) && !(out.len() == 2 && lic(&out[0].ipa, &out[1].ipa)) {
        let a = out[0].clone();
        let mut r = vec![a.clone(), glide_after(&a)];
        r.extend(out[1..].iter().cloned());
        return r;
    }
    for _pass in 0..4 {
        let mut changed = false;
        let mut next: Vec<Ph> = vec![];
        let mut i = 0;
        while i < out.len() {
            let a = &out[i];
            let b = out.get(i + 1);
            let Some(b) = b.filter(|b| isv(a) && isv(b) && !lic(&a.ipa, &b.ipa)) else { next.push(a.clone()); i += 1; continue };
            let (av, bv) = (a.vow().unwrap(), b.vow().unwrap());
            if a.ipa == b.ipa {
                next.push(if licenses_length { Arc::new(vowel(VowF { long: true, ..av.clone() })) } else { a.clone() });
                i += 1;
            } else if av.height <= 1.0 {
                next.push(glide_after(a));
            } else {
                let a_str = av.stress != 0.0 && !av.stress.is_nan();
                let b_str = bv.stress != 0.0 && !bv.stress.is_nan();
                let drop_first = !(a_str && !b_str);
                next.push(if drop_first { b.clone() } else { a.clone() });
                i += 1;
            }
            changed = true;
            i += 1;
        }
        out = next;
        if !changed { break; }
    }
    out
}

/// `absorbGlides(segs)`: None when nothing changes (the JS returns the input itself).
pub fn absorb_glides_opt(segs: &[Ph]) -> Option<Vec<Ph>> {
    let mut out: Vec<Ph> = Vec::with_capacity(segs.len());
    for i in 0..segs.len() {
        let b = &segs[i];
        if let Some(a) = out.last() {
            if let (Some(af), Some(_)) = (a.cons(), b.cons()) {
                let j = b.ipa == "j" && (af.palatalised || af.place == "palatal" || af.place == "alveolopalatal");
                let w = b.ipa == "w" && (af.labialised || af.place == "labiovelar");
                let geminate = a.ipa == b.ipa && i >= 2 && segs[i - 2].kind == PhType::V && segs.get(i + 1).map_or(false, |x| x.kind == PhType::V);
                if (j || w) && !geminate { continue; }
                if b.ipa == "h" && af.aspirated { continue; }
                let rhotic = |x: &str| x == "\u{27e}" || x == "r";
                if rhotic(&a.ipa) && rhotic(&b.ipa) && (a.ipa == "\u{27e}" || b.ipa == "\u{27e}") { *out.last_mut().unwrap() = trill(); continue; }
            }
        }
        out.push(b.clone());
    }
    if out.len() == segs.len() { None } else { Some(out) }
}

/// `absorbGlides(segs)`.
pub fn absorb_glides(segs: &[Ph]) -> Vec<Ph> { absorb_glides_opt(segs).unwrap_or_else(|| segs.to_vec()) }

fn longest_legal_suffix(pre: &[Ph], pt: &PtView) -> usize {
    for i in 0..pre.len() { if is_legal_onset(&pre[i..], pt) { return i; } }
    pre.len()
}

/// `repairClusters(segments, pt)`: None when unchanged (the JS returns the input itself).
pub fn repair_clusters_opt(segments: &[Ph], pt: Option<&PtView>) -> Option<Vec<Ph>> {
    let mode = pt.and_then(|p| p.repair.clone()).unwrap_or_else(|| "none".into());
    if mode == "none" { return None; }
    let pt = pt.unwrap();
    let sylls = syllabify(segments, pt);
    let mut changed = false;
    let mut out: Vec<Ph> = vec![];
    let filler = || -> Ph {
        match &pt.epenthetic_vowel {
            Some(e) => Arc::new(parse_word(e).unwrap_or_else(|m| panic!("{}", m)).into_iter().next().expect("epenthetic vowel")),
            None => Arc::new(vowel(VowF { height: 3.0, back: 2.0, ..VowF::default() })),
        }
    };
    for s in &sylls {
        let mut pre: Vec<Ph> = s.appendix.clone().unwrap_or_default();
        pre.extend(s.onset.iter().cloned());
        if pre.len() <= 1 || is_legal_onset(&pre, pt) {
            out.extend(pre); out.extend(s.nucleus.iter().cloned()); out.extend(s.coda.iter().cloned());
            continue;
        }
        changed = true;
        let cut = longest_legal_suffix(&pre, pt);
        let head = &pre[..cut];
        let tail = &pre[cut..];
        if mode == "epenthesis" {
            let mut rest: &[Ph] = head;
            let mut guard = 0;
            while !rest.is_empty() && { let g = guard; guard += 1; g < 12 } {
                let om = pt.onset_max.filter(|m| *m != 0.0 && !m.is_nan()).unwrap_or(1.0);
                let mut take = jsmath::min(rest.len() as f64, jsmath::max(1.0, om));
                let end = |t: f64| (t.trunc().max(0.0) as usize).min(rest.len());
                while take > 1.0 && !is_legal_onset(&rest[..end(take)], pt) { take -= 1.0; }
                out.extend(rest[..end(take)].iter().cloned());
                out.push(filler());
                rest = &rest[end(take)..];
            }
        }
        out.extend(tail.iter().cloned()); out.extend(s.nucleus.iter().cloned()); out.extend(s.coda.iter().cloned());
    }
    if changed { Some(out) } else { None }
}

/// `repairClusters(segments, pt)`.
pub fn repair_clusters(segments: &[Ph], pt: Option<&PtView>) -> Vec<Ph> { repair_clusters_opt(segments, pt).unwrap_or_else(|| segments.to_vec()) }

/// `repairCodas(segments, pt)`: None when unchanged.
pub fn repair_codas_opt(segments: &[Ph], pt: Option<&PtView>) -> Option<Vec<Ph>> {
    let pt = pt?;
    let max = pt.coda_max?;
    if !(max.is_finite() && max.trunc() == max) { return None; }
    let sylls = syllabify(segments, pt);
    let mut changed = false;
    let mut out = vec![];
    for s in &sylls {
        let mut coda: &[Ph] = &s.coda;
        while (coda.len() as f64) > max || (coda.len() > 1 && !is_legal_coda(coda, pt)) {
            coda = &coda[..coda.len() - 1];
            changed = true;
        }
        if let Some(a) = &s.appendix { out.extend(a.iter().cloned()); }
        out.extend(s.onset.iter().cloned()); out.extend(s.nucleus.iter().cloned()); out.extend(coda.iter().cloned());
    }
    if changed { Some(out) } else { None }
}

/// `repairCodas(segments, pt)`.
pub fn repair_codas(segments: &[Ph], pt: Option<&PtView>) -> Vec<Ph> { repair_codas_opt(segments, pt).unwrap_or_else(|| segments.to_vec()) }

/// `flatten(sylls)`.
pub fn flatten(sylls: &[Syll]) -> Vec<Ph> {
    let mut out = vec![];
    for s in sylls {
        if let Some(a) = &s.appendix { out.extend(a.iter().cloned()); }
        out.extend(s.onset.iter().cloned()); out.extend(s.nucleus.iter().cloned()); out.extend(s.coda.iter().cloned());
    }
    out
}

/// `shapeOf(syll)`: "CVC", "CCV", "V"...
pub fn shape_of(s: &Syll) -> String {
    "C".repeat(s.appendix.as_ref().map_or(0, |a| a.len()) + s.onset.len()) + &"V".repeat(s.nucleus.len()) + &"C".repeat(s.coda.len())
}

// ---------------------------------------------------------------------------------------------------------------
// Building a phonotactics spec from a mined profile
// ---------------------------------------------------------------------------------------------------------------

/// buildPhonotactics' options (None = not given, so the JS default applies).
#[derive(Clone, Debug, Default)]
pub struct PtOpts {
    pub segment_map: Option<IndexMap<String, String>>,
    pub cluster_cutoff: Option<f64>,
    pub coda_cutoff: Option<f64>,
    pub diphthong_cutoff: Option<f64>,
    /// `opts.inventory.consonants` ipas.
    pub inventory_consonants: Option<Vec<String>>,
    /// `opts.stress` when truthy.
    pub stress: Option<String>,
    /// `!!opts.vowelLength`.
    pub vowel_length: bool,
}

/// `buildPhonotactics(profile, rng, opts)`. Only `rng.seedLabel` is read (the repair habit comes from its own stream).
pub fn build_phonotactics(profile: &crate::phonology::profile::Profile, rng: &Rng, opts: &PtOpts) -> Phonotactics {
    let mut notes: Vec<String> = vec![];
    let empty = IndexMap::default();
    let map = opts.segment_map.as_ref().unwrap_or(&empty);
    let tr = |ipa: &str| -> String { map.get(ipa).filter(|s| !s.is_empty()).cloned().unwrap_or_else(|| ipa.to_string()) };
    let tr_seq = |key: &str| -> String {
        match parse_word(key) { Ok(w) => w.iter().map(|ph| tr(&ph.ipa)).collect(), Err(_) => key.to_string() }
    };
    let cluster_cutoff = opts.cluster_cutoff.unwrap_or(2.0);
    let cluster_evidence: Vec<_> = profile.onset_clusters.iter().filter(|c| c.count >= cluster_cutoff).collect();
    let max_onset = if !cluster_evidence.is_empty() { 2.0 } else { 1.0 };
    if cluster_evidence.is_empty() && !profile.onset_clusters.is_empty() {
        notes.push(format!("Onset clusters attested only once each ({}) \u{2014} treated as later innovations; the proto has simple onsets.",
            profile.onset_clusters.iter().map(|c| c.key.as_str()).collect::<Vec<_>>().join(" ")));
    }
    let coda_cutoff = opts.coda_cutoff.unwrap_or(2.0);
    let kept: Option<IndexSet<&str>> = opts.inventory_consonants.as_ref().map(|c| c.iter().map(|s| s.as_str()).collect());
    let in_inventory = |key: &str| -> bool {
        let Some(kept) = &kept else { return true };
        match parse_word(key) { Ok(w) => w.iter().all(|ph| ph.kind != PhType::C || kept.contains(ph.ipa.as_str())), Err(_) => true }
    };
    let mut seen: IndexSet<String> = IndexSet::default();
    for c in profile.codas.iter().filter(|c| c.count >= coda_cutoff) { seen.insert(tr(&c.key)); }
    let coda_allowed: Vec<String> = seen.into_iter().filter(|k| in_inventory(k)).collect();
    let coda_dropped: Vec<&str> = profile.codas.iter().filter(|c| c.count < coda_cutoff).map(|c| c.key.as_str()).collect();
    if !coda_dropped.is_empty() {
        notes.push(format!("Codas attested <{}\u{d7} withheld from the proto: {}", js::num_to_string(coda_cutoff), coda_dropped.join(" ")));
    }
    let diph_cutoff = opts.diphthong_cutoff.unwrap_or(3.0);
    let diphthongs: Vec<String> = profile.vowel_sequences.iter().filter(|v| v.count >= diph_cutoff).map(|v| v.key.clone()).collect();
    let stress_rule_key = opts.stress.clone().unwrap_or_else(|| "penultimate".into());
    let repair = if derive(&[&rng.label, "onset-repair"]).bool(0.6) { "epenthesis" } else { "deletion" };

    let mut stress = serde_json::Map::new();
    stress.insert("rule".into(), json!(stress_rule_key));
    if let Some((l, n)) = stress_rule(&stress_rule_key) { stress.insert("label".into(), json!(l)); stress.insert("note".into(), json!(n)); }

    let licensed: Vec<String> = cluster_evidence.iter().map(|c| tr_seq(&c.key)).filter(|k| in_inventory(k)).collect();
    let has_coda = !coda_allowed.is_empty();
    Phonotactics {
        syllable: "(C)".repeat(max_onset as usize) + "V" + &"(C)".repeat(if has_coda { 1 } else { 0 }),
        onset: Onset { max: max_onset, sonority_min_distance: 1.0, licensed_exceptions: licensed, forbidden: vec![], repair: repair.into(), rest: Rest::new(), key_order: Default::default() },
        nucleus: Nucleus { diphthongs, long_vowels: opts.vowel_length, rest: Rest::new() },
        coda: Coda { max: if has_coda { 1.0 } else { 0.0 }, allowed: coda_allowed, licensed_exceptions: vec![], rest: Rest::new() },
        syllabification: "onset-maximisation".into(),
        stress: Value::Object(stress),
        open_syllable_rate: open_rate(profile),
        notes,
        rest: Rest::new(),
    }
}

fn open_rate(profile: &crate::phonology::profile::Profile) -> f64 {
    let t: f64 = profile.syllable_shapes.iter().fold(0.0, |a, s| a + s.count);
    let total = if t == 0.0 || t.is_nan() { 1.0 } else { t };
    let open = profile.syllable_shapes.iter().filter(|s| !s.key.ends_with('C')).fold(0.0, |a, s| a + s.count);
    open / total
}

/// `formatPhonotactics(pt)`.
pub fn format_phonotactics(pt: &Phonotactics) -> String {
    let mut l: Vec<String> = vec![];
    let sv = |k: &str| -> String { match pt.stress.get(k) { None => "undefined".into(), Some(v) => js::JsStr::js_str(v) } };
    l.push(format!("Syllable template: {}", pt.syllable));
    l.push(format!("Onset:   max {}{}", js::num_to_string(pt.onset.max),
        if !pt.onset.licensed_exceptions.is_empty() { format!(", licensed clusters {}", pt.onset.licensed_exceptions.join(" ")) } else { " (simple onsets only)".into() }));
    l.push(format!("Nucleus: {}{}", if !pt.nucleus.diphthongs.is_empty() { format!("diphthongs {}", pt.nucleus.diphthongs.join(" ")) } else { "monophthongs only".into() },
        if pt.nucleus.long_vowels { ", contrastive length" } else { "" }));
    l.push(format!("Coda:    {}", if pt.coda.max == 0.0 { "none \u{2014} fully open syllables".to_string() } else { format!("max {}, allowed {}", js::num_to_string(pt.coda.max), pt.coda.allowed.join(" ")) }));
    l.push(format!("Open syllables: {}% of the corpus", js::to_fixed(pt.open_syllable_rate * 100.0, 0)));
    l.push(format!("Stress:  {}", sv("label")));
    l.push(format!("         {}", sv("note")));
    if !pt.notes.is_empty() { l.push(String::new()); l.extend(pt.notes.iter().cloned()); }
    l.join("\n")
}
