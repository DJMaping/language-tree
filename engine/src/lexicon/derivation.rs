//! js/engine/lexicon/derivation.js: the derivational affixes (agent, abstract, instrument, place, diminutive...) and
//! the derived lexemes they make.
use super::roots::{class_of, pad_end16, Pools};
use crate::features::{is_vowel, word_to_ipa};
use crate::js;
use crate::jsmath;
use crate::phonology::phonotactics::{assign_stress, is_legal_coda, is_legal_onset, syllabify, PtView};
use crate::rng::Rng;
use crate::types::{DerivedFrom, Entry, Ph, Rest};
use crate::fx::IndexSet;
use serde_json::{json, Value};

// ---------------------------------------------------------------------------------------------------------------
// English inflection, for the gloss strings only
// ---------------------------------------------------------------------------------------------------------------

const VOWELS: &[u16] = &[b'a' as u16, b'e' as u16, b'i' as u16, b'o' as u16, b'u' as u16];
fn is_v16(c: u16) -> bool { VOWELS.contains(&c) }

fn verb_3sg(g: &str) -> String {
    match g { "have" => return "has".into(), "be" => return "is".into(), "do" => return "does".into(), "go" => return "goes".into(), "say" => return "says".into(), _ => {} }
    let u = js::to16(g);
    let n = u.len();
    // /[^aeiou]y$/
    if n >= 2 && u[n - 1] == b'y' as u16 && !is_v16(u[n - 2]) { return format!("{}ies", js::slice16(g, 0, Some(-1))); }
    // /(s|x|z|ch|sh|o)$/
    if ["s", "x", "z", "ch", "sh", "o"].iter().any(|e| g.ends_with(e)) { return format!("{}es", g); }
    format!("{}s", g)
}

fn verb_ing(g: &str) -> String {
    let u = js::to16(g);
    let n = u.len();
    // /[^aeiou]e$/
    if n >= 2 && u[n - 1] == b'e' as u16 && !is_v16(u[n - 2]) { return format!("{}ing", js::slice16(g, 0, Some(-1))); }
    // /^[^aeiou]*[aeiou][bdgklmnprt]$/
    if n >= 2 && "bdgklmnprt".encode_utf16().any(|c| c == u[n - 1]) && is_v16(u[n - 2]) && u[..n - 2].iter().all(|c| !is_v16(*c)) {
        return format!("{}{}ing", g, js::slice16(g, -1, None));
    }
    format!("{}ing", g)
}

fn noun_phrase(g: &str, pos: &str) -> String { if pos == "v" { verb_ing(g) } else { g.to_string() } }

/// One derivational category (DERIVATIONS), without its position and form.
#[derive(Clone, Debug)]
pub struct Derivation {
    pub key: &'static str,
    pub label: &'static str,
    /// a single word class, or several (written as an array)
    pub from: &'static [&'static str],
    pub from_array: bool,
    pub to: &'static str,
    pub productivity: f64,
    pub note: Option<&'static str>,
}

impl Derivation {
    /// `d.gloss(g, pos)`.
    pub fn gloss(&self, g: &str, pos: &str) -> String { gloss_of(self.key, g, pos) }
}

/// The gloss function of the derivation `key`.
pub fn gloss_of(key: &str, g: &str, pos: &str) -> String {
    match key {
        "AGENT" => format!("one who {}", verb_3sg(g)),
        "ABSTRACT" => if pos == "adj" { format!("{}ness", g) } else { format!("the act of {}", verb_ing(g)) },
        "INSTRUMENT" => format!("thing for {}", verb_ing(g)),
        "PLACE" => format!("place of {}", noun_phrase(g, pos)),
        "DIM" => format!("little {}", g),
        "AUG" => format!("great {}", g),
        "CAUS" => format!("cause to {}", g),
        "ADJZ" => format!("of or like {}", g),
        "PRIV" => format!("without {}", g),
        "COLL" => format!("{}s collectively", g),
        "INTENS" => format!("{} again and again", g),
        "ADJDIM" => format!("rather {}", g),
        _ => panic!("no derivation {}", key),
    }
}

pub const DERIVATIONS: &[Derivation] = &[
    Derivation { key: "AGENT", label: "agent noun", from: &["v"], from_array: false, to: "n", productivity: 0.45,
        note: Some("Verb → \"one who does it\". English -er, Latin -tor, Turkish -ci. Among the most productive derivations anywhere.") },
    Derivation { key: "ABSTRACT", label: "abstract noun", from: &["v", "adj"], from_array: true, to: "n", productivity: 0.40,
        note: Some("Quality or action as a thing. English -ness/-ity/-ing, Latin -tio.") },
    Derivation { key: "INSTRUMENT", label: "instrument noun", from: &["v"], from_array: false, to: "n", productivity: 0.22,
        note: Some("Verb → the tool. Frequently the same affix as AGENT, which is why \"cooker\" is ambiguous in English.") },
    Derivation { key: "PLACE", label: "place noun", from: &["v", "n"], from_array: true, to: "n", productivity: 0.20,
        note: Some("Locative nominal. English -ery, Latin -arium, Arabic ma-.") },
    Derivation { key: "DIM", label: "diminutive", from: &["n"], from_array: false, to: "n", productivity: 0.30,
        note: Some("Diminutives are unusually stable and unusually prone to lexicalising — Latin \"auricula\" (little ear) simply replaced \"auris\" in Romance.") },
    Derivation { key: "AUG", label: "augmentative", from: &["n"], from_array: false, to: "n", productivity: 0.14, note: None },
    Derivation { key: "CAUS", label: "causative", from: &["v"], from_array: false, to: "v", productivity: 0.35,
        note: Some("Extremely common as a derivation and a frequent source of new transitive verbs. Often fossilises into unanalysable pairs — English \"sit/set\", \"lie/lay\", \"fall/fell\".") },
    Derivation { key: "ADJZ", label: "adjectiviser", from: &["n"], from_array: false, to: "adj", productivity: 0.32, note: None },
    Derivation { key: "PRIV", label: "privative", from: &["n"], from_array: false, to: "adj", productivity: 0.18, note: None },
    Derivation { key: "COLL", label: "collective", from: &["n"], from_array: false, to: "n", productivity: 0.16, note: None },
    Derivation { key: "INTENS", label: "frequentative", from: &["v"], from_array: false, to: "v", productivity: 0.18,
        note: Some("Latin cantare \"keep singing\" from canere \"sing\", iactare from iacere \"throw\": the frequentative took over the plain verb in Romance (French chanter, jeter).") },
    Derivation { key: "ADJDIM", label: "diminutive adjective", from: &["adj"], from_array: false, to: "adj", productivity: 0.14,
        note: Some("Latin vetulus \"oldish\" from vetus \"old\" became French vieux and Italian vecchio; novellus \"newish\" became nouveau.") },
];

pub fn derivation(key: &str) -> Option<&'static Derivation> { DERIVATIONS.iter().find(|d| d.key == key) }

fn from_value(d: &Derivation) -> Value {
    if d.from_array { json!(d.from) } else { json!(d.from[0]) }
}

/// DERIVATIONS as the JS objects are written (the gloss function dropped).
pub fn derivations_value() -> Value {
    Value::Array(DERIVATIONS.iter().map(|d| {
        let mut o = json!({"key": d.key, "label": d.label, "from": from_value(d), "to": d.to, "productivity": d.productivity});
        if let Some(n) = d.note { o["note"] = json!(n); }
        o
    }).collect())
}

/// An affix: a derivation with its position and form.
#[derive(Clone, Debug)]
pub struct Affix {
    pub d: &'static Derivation,
    /// "suffix" or "prefix"
    pub position: String,
    pub form: Vec<Ph>,
    pub ipa: String,
}

impl Affix {
    pub fn to_value(&self) -> Value {
        let mut o = json!({"key": self.d.key, "label": self.d.label, "from": from_value(self.d), "to": self.d.to, "productivity": self.d.productivity});
        if let Some(n) = self.d.note { o["note"] = json!(n); }
        o["position"] = json!(self.position);
        o["form"] = serde_json::to_value(&self.form).unwrap();
        o["ipa"] = json!(self.ipa);
        o
    }
    /// From an affix as written (its derivation found by key).
    pub fn from_value(v: &Value) -> Affix {
        Affix {
            d: derivation(v["key"].as_str().expect("key")).expect("a derivation"),
            position: v["position"].as_str().unwrap_or("").to_string(),
            form: serde_json::from_value(v["form"].clone()).expect("form"),
            ipa: v["ipa"].as_str().unwrap_or("").to_string(),
        }
    }
}

fn make_affix(pools: &Pools, rng: &mut Rng, position: &str) -> Vec<Ph> {
    let vowel = rng.pick_weighted(&pools.vowels, |v| v.w).expect("a vowel").ph.clone();
    let cons = rng.pick_weighted(&pools.onsets, |o| o.w).expect("a consonant").ph.clone();
    if position == "suffix" { return if rng.bool(0.75) { vec![cons, vowel] } else { vec![vowel] }; }
    if rng.bool(0.7) { vec![cons, vowel] } else { vec![vowel] }
}

/// `generateAffixes(phonology, pools, rng, {suffixShare})` (the phonology's phonotactics is all it reads).
pub fn generate_affixes(pt: &PtView, pools: &Pools, rng: &mut Rng, suffix_share: Option<f64>) -> Vec<Affix> {
    let base = suffix_share.unwrap_or(0.7);
    let nudge = match pt.stress_rule.as_deref() { Some("final") => 0.08, Some("initial") => -0.08, _ => 0.0 };
    let p_suffix = jsmath::max(0.1, jsmath::min(0.95, base + nudge));
    let mut used: IndexSet<String> = IndexSet::default();
    DERIVATIONS.iter().map(|d| {
        let position = if rng.bool(p_suffix) { "suffix" } else { "prefix" };
        let mut form: Option<Vec<Ph>> = None;
        for _ in 0..20 {
            let cand = make_affix(pools, rng, position);
            let key = word_to_ipa(&cand);
            if !used.contains(&key) || rng.bool(0.15) { used.insert(key); form = Some(cand); break; }
        }
        let ipa = word_to_ipa(form.as_deref().unwrap_or(&[]));
        let form = match form { Some(f) => f, None => make_affix(pools, rng, position) };
        Affix { d, position: position.into(), form, ipa }
    }).collect()
}

/// `deriveLexemes(roots, affixes, phonology, sharedRng, {limit, streamFor})`.
pub fn derive_lexemes(roots: &[Entry], affixes: &[Affix], pt: &PtView, shared_rng: &mut Rng, limit: Option<f64>, stream_for: Option<&dyn Fn(&str) -> Rng>) -> Vec<Entry> {
    let limit = limit.unwrap_or(f64::INFINITY);
    let mut out: Vec<Entry> = vec![];
    let wider = |r: &Entry| crate::types::truthy(r.get("wider"));
    let mut had: IndexSet<String> = roots.iter().filter(|r| !wider(r)).map(|r| format!("{}|{}", r.gloss, r.pos)).collect();
    let stress_rule = pt.stress_rule.clone().unwrap_or_default();
    for wider_pass in [false, true] {
        for affix in affixes {
            if wider_pass && stream_for.is_none() { break; }
            let sources = affix.d.from;
            let eligible: Vec<&Entry> = roots.iter().filter(|r| sources.contains(&r.pos.as_str()) && r.derived_from.is_none() && wider(r) == wider_pass).collect();
            if !wider_pass { for r in &eligible { had.insert(format!("{}|{}", r.gloss, r.pos)); } }
            for base in eligible {
                if out.len() as f64 >= limit { break; }
                let mut own;
                let rng: &mut Rng = if wider(base) { own = stream_for.unwrap()(&format!("{}|{}", affix.d.key, base.gloss)); &mut own } else { &mut *shared_rng };
                let p = affix.d.productivity * (0.6 + 0.4 * jsmath::min(1.0, 200.0 / base.rank));
                if !rng.bool(p) { continue; }
                let form = attach(&base.form, affix, pt);
                let gloss = affix.d.gloss(&base.gloss, &base.pos);
                if wider(base) {
                    let k = format!("{}|{}", gloss, affix.d.to);
                    if had.contains(&k) { continue; }
                    had.insert(k);
                }
                let mut sylls = syllabify(&form, pt);
                assign_stress(&mut sylls, &stress_rule);
                if !wider(base) { had.insert(format!("{}|{}", gloss, affix.d.to)); }
                let rank = jsmath::round(base.rank * (1.6 + rng.next()));
                let mut rest = Rest::new();
                if wider(base) { rest.insert("wider".into(), Value::Bool(true)); }
                out.push(Entry::new(crate::types::EntryData {
                    id: format!("{}+{}", base.id, affix.d.key),
                    ipa: word_to_ipa(&form),
                    class: Some(class_of(&form, affix.d.to)),
                    form,
                    gloss,
                    pos: affix.d.to.into(),
                    domain: base.domain.clone(),
                    core: false,
                    rank,
                    zipf: None,
                    syllables: Some(sylls.len() as f64),
                    key_order: Default::default(),
                    shape: None,
                    stress_index: Some(sylls.iter().position(|s| s.stress == 1.0).map_or(-1.0, |p| p as f64)),
                    irregular: false,
                    derived_from: Some(DerivedFrom { base: base.id.clone(), affix: affix.d.key.into(), rest: Rest::new() }),
                    rest,
                }));
            }
        }
    }
    out
}

fn attach(stem: &[Ph], affix: &Affix, pt: &PtView) -> Vec<Ph> {
    if affix.position == "prefix" {
        let mut joined = affix.form.clone();
        joined.extend(stem.iter().cloned());
        return repair_join(joined, affix.form.len(), pt);
    }
    let mut joined = stem.to_vec();
    joined.extend(affix.form.iter().cloned());
    repair_join(joined, stem.len(), pt)
}

fn repair_join(mut segments: Vec<Ph>, boundary: usize, pt: &PtView) -> Vec<Ph> {
    if boundary == 0 || boundary >= segments.len() { return segments; }
    let (a, b) = (segments[boundary - 1].clone(), segments[boundary].clone());
    if a.ipa == b.ipa { segments.remove(boundary); return segments; }
    if is_vowel(Some(&a)) && is_vowel(Some(&b)) {
        let empty = vec![];
        let diphs = pt.diphthongs.as_ref().unwrap_or(&empty);
        let k = format!("{}{}", a.ipa, b.ipa);
        if !diphs.iter().any(|d| *d == k) { segments.remove(boundary - 1); return segments; }
    }
    if !is_vowel(Some(&a)) && !is_vowel(Some(&b)) {
        if !is_legal_coda(&[a.clone()], pt) || !is_legal_onset(&[b.clone()], pt) { segments.remove(boundary - 1); return segments; }
    }
    segments
}

/// `formatAffixes(affixes)`.
pub fn format_affixes(affixes: &[Affix]) -> String {
    affixes.iter().map(|a| {
        let shape = if a.position == "suffix" { format!("-{}", a.ipa) } else { format!("{}-", a.ipa) };
        format!("  {} {} {} ({}% productive)", pad_end16(a.d.key, 10), pad_end16(&shape, 8), a.d.label, js::to_fixed(a.d.productivity * 100.0, 0))
    }).collect::<Vec<_>>().join("\n")
}
