//! js/engine/phonology/inventory.js: a proto-inventory from a mined profile, under the implicational universals.
use crate::features::{consonant, from_ipa, vowel};
use crate::js;
use crate::jsmath;
use crate::phonology::profile::Profile;
use crate::rng::Rng;
use crate::types::{ConsF, Ph, PhType, Phoneme, VowF};
use crate::fx::{IndexMap, IndexSet};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// SIZE_BANDS: small, typical, large.
pub const SIZE_BANDS: [(&str, [f64; 2]); 3] = [("small", [11.0, 19.0]), ("typical", [20.0, 37.0]), ("large", [38.0, 60.0])];

/// CANONICAL_VOWELS by size: [ipa, height, back, round].
pub const CANONICAL_VOWELS: [(u8, &[(&str, f64, f64, bool)]); 5] = [
    (3, &[("i", 1.0, 1.0, false), ("a", 5.0, 1.0, false), ("u", 1.0, 3.0, true)]),
    (4, &[("i", 1.0, 1.0, false), ("e", 2.0, 1.0, false), ("a", 5.0, 1.0, false), ("u", 1.0, 3.0, true)]),
    (5, &[("i", 1.0, 1.0, false), ("e", 2.0, 1.0, false), ("a", 5.0, 1.0, false), ("o", 2.0, 3.0, true), ("u", 1.0, 3.0, true)]),
    (6, &[("i", 1.0, 1.0, false), ("e", 2.0, 1.0, false), ("a", 5.0, 1.0, false), ("o", 2.0, 3.0, true), ("u", 1.0, 3.0, true), ("\u{259}", 3.0, 2.0, false)]),
    (7, &[("i", 1.0, 1.0, false), ("e", 2.0, 1.0, false), ("\u{25b}", 4.0, 1.0, false), ("a", 5.0, 1.0, false), ("\u{254}", 4.0, 3.0, true), ("o", 2.0, 3.0, true), ("u", 1.0, 3.0, true)]),
];

const CORE_STOP_PLACES: [&str; 3] = ["bilabial", "alveolar", "velar"];

/// CONSONANT_PRIOR: commonest first.
pub const CONSONANT_PRIOR: [(&str, f64); 35] = [
    ("m", 0.96), ("k", 0.89), ("j", 0.84), ("p", 0.83), ("w", 0.82), ("n", 0.78),
    ("t", 0.68), ("l", 0.68), ("s", 0.67), ("h", 0.63), ("\u{14b}", 0.63), ("b", 0.63),
    ("\u{261}", 0.57), ("d", 0.56), ("\u{283}", 0.45), ("r", 0.44), ("f", 0.44), ("\u{272}", 0.42),
    ("t\u{361}\u{283}", 0.40), ("\u{294}", 0.37), ("z", 0.30), ("v", 0.27), ("d\u{361}\u{292}", 0.27), ("t\u{361}s", 0.22),
    ("x", 0.18), ("\u{27e}", 0.18), ("c", 0.14), ("q", 0.14), ("\u{263}", 0.13), ("\u{3b2}", 0.10),
    ("d\u{361}z", 0.10), ("\u{292}", 0.10), ("\u{f0}", 0.05), ("\u{278}", 0.05), ("\u{3b8}", 0.04),
];

const MARGINAL_SHARE: f64 = 0.004;
const INFERRED_CEILING: f64 = 20.0;
const GLIDE_EXEMPT: [&str; 2] = ["j", "w"];
const ANCHORS: [&str; 5] = ["m", "n", "p", "t", "k"];

/// `estimateUnseen(counts)`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Unseen { pub observed: f64, pub unseen: f64, pub f1: f64, pub f2: f64, pub note: String }

pub fn estimate_unseen(counts: &[f64]) -> Unseen {
    let observed = counts.len() as f64;
    let f1 = counts.iter().filter(|&&n| n == 1.0).count() as f64;
    let f2 = counts.iter().filter(|&&n| n == 2.0).count() as f64;
    if f1 == 0.0 { return Unseen { observed, unseen: 0.0, f1, f2, note: "every segment was attested more than once \u{2014} the corpus has probably found them all".into() }; }
    let correction = if f2 > 0.0 { (f1 * f1) / (2.0 * f2) } else { (f1 * (f1 - 1.0)) / 2.0 };
    Unseen {
        observed,
        unseen: jsmath::max(0.0, jsmath::round(correction)),
        f1, f2,
        note: format!("{} segment{} attested exactly once and {} exactly twice \u{2014} Chao's estimator puts roughly {} more beyond the corpus",
            js::num_to_string(f1), if f1 == 1.0 { "" } else { "s" }, js::num_to_string(f2), js::num_to_string(jsmath::round(correction))),
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Helpers: JS feature reads (a vowel's `f.manner` is undefined)
// ---------------------------------------------------------------------------------------------------------------

fn manner(p: &Phoneme) -> Option<&str> { p.cons().map(|c| c.manner.as_str()) }
fn place(p: &Phoneme) -> Option<&str> { p.cons().map(|c| c.place.as_str()) }
fn c_voice(p: &Phoneme) -> bool { p.cons().map_or(false, |c| c.voice) }
fn c_lateral(p: &Phoneme) -> bool { p.cons().map_or(false, |c| c.lateral) }
fn c_feat(p: &Phoneme, feat: &str) -> bool {
    p.cons().map_or(false, |c| match feat { "aspirated" => c.aspirated, "glottalised" => c.glottalised, _ => false })
}
fn with_feat(f: &ConsF, feat: &str) -> ConsF {
    let mut f = f.clone();
    match feat { "aspirated" => f.aspirated = true, "glottalised" => f.glottalised = true, _ => {} }
    f
}
fn cons(place: &str, manner: &str, voice: bool) -> Phoneme { consonant(ConsF { place: place.into(), manner: manner.into(), voice, ..ConsF::default() }) }
fn inferred(p: &Phoneme) -> bool { p.inferred == Some(true) }
fn mark_inferred(p: &Phoneme) -> Phoneme { let mut q = p.clone(); q.inferred = Some(true); q }

// ---------------------------------------------------------------------------------------------------------------
// Reconstructing behind the evidence
// ---------------------------------------------------------------------------------------------------------------

/// `reconstructVoicingBehindAspiration(phonemes)`: {phonemes, notes}.
pub fn reconstruct_voicing_behind_aspiration(phonemes: &[Phoneme]) -> (Vec<Phoneme>, Vec<String>) {
    let mut out: Vec<Phoneme> = vec![];
    let mut notes = vec![];
    for ph in phonemes {
        let Some(f) = ph.cons().filter(|f| f.manner == "stop" || f.manner == "affricate") else { out.push(ph.clone()); continue };
        if f.aspirated {
            let plain = consonant(ConsF { aspirated: false, voice: false, ..f.clone() });
            notes.push(format!("{} \u{2190} *{} (aspirate reflects a plain voiceless proto-stop)", ph.ipa, plain.ipa));
            out.push(plain);
        } else if !f.voice {
            let voiced = consonant(ConsF { voice: true, ..f.clone() });
            notes.push(format!("{} \u{2190} *{} (unaspirated reflects a VOICED proto-stop, devoiced after the tone split)", ph.ipa, voiced.ipa));
            out.push(voiced);
        } else {
            out.push(ph.clone());
        }
    }
    let mut seen: IndexMap<String, Phoneme> = IndexMap::default();
    for ph in out { if !seen.contains_key(&ph.ipa) { seen.insert(ph.ipa.clone(), ph); } }
    (seen.into_values().collect(), notes)
}

// ---------------------------------------------------------------------------------------------------------------
// The universals
// ---------------------------------------------------------------------------------------------------------------

/// `enforceUniversals(consonants)`: the repaired list and the log of what fired.
pub fn enforce_universals(consonants: &[Phoneme]) -> (Vec<Phoneme>, Vec<String>) {
    let mut set: IndexMap<String, Phoneme> = IndexMap::default();
    for p in consonants { set.insert(p.ipa.clone(), p.clone()); }
    let mut log: Vec<String> = vec![];
    fn add(set: &mut IndexMap<String, Phoneme>, log: &mut Vec<String>, ph: Phoneme, why: &str) {
        if !set.contains_key(&ph.ipa) { log.push(format!("+{} \u{2014} {}", ph.ipa, why)); set.insert(ph.ipa.clone(), ph); }
    }
    let all = |set: &IndexMap<String, Phoneme>| -> Vec<Phoneme> { set.values().cloned().collect() };

    for pl in CORE_STOP_PLACES {
        let plain = cons(pl, "stop", false);
        if !set.contains_key(&plain.ipa) { add(&mut set, &mut log, plain, "voiceless stops at the three core places are near-universal"); }
    }
    for ph in all(&set) {
        if let Some(f) = ph.cons().filter(|f| f.manner == "stop" && f.voice) {
            let vl = consonant(ConsF { voice: false, ..f.clone() });
            let why = format!("a voiced stop implies its voiceless partner ({} \u{21d2} {})", ph.ipa, vl.ipa);
            add(&mut set, &mut log, vl, &why);
        }
    }
    if set.contains_key("\u{261}") {
        add(&mut set, &mut log, cons("bilabial", "stop", true), "/\u{261}/ implies /b/ \u{2014} voicing is hardest at the velum, so /\u{261}/ is the first to go and the last to appear");
        add(&mut set, &mut log, cons("alveolar", "stop", true), "/\u{261}/ implies /d/");
    }
    for ph in all(&set) {
        if let Some(f) = ph.cons().filter(|f| f.manner == "fricative" && f.voice) {
            let vl = consonant(ConsF { voice: false, ..f.clone() });
            let why = format!("a voiced fricative implies its voiceless partner ({} \u{21d2} {})", ph.ipa, vl.ipa);
            add(&mut set, &mut log, vl, &why);
        }
    }
    let nasals = all(&set).into_iter().filter(|p| p.kind == PhType::C && manner(p) == Some("nasal")).count();
    if nasals > 0 {
        add(&mut set, &mut log, cons("alveolar", "nasal", true), "any nasal system includes /n/ \u{2014} the single most common consonant on earth");
        if nasals >= 2 { add(&mut set, &mut log, cons("bilabial", "nasal", true), "a two-nasal system is /m n/"); }
    }
    if set.contains_key("\u{14b}") { add(&mut set, &mut log, cons("velar", "stop", false), "/\u{14b}/ implies a velar stop at the same place"); }
    if !set.values().any(|p| c_lateral(p) || matches!(manner(p), Some("trill") | Some("tap"))) {
        add(&mut set, &mut log, consonant(ConsF { place: "alveolar".into(), manner: "approximant".into(), voice: true, lateral: true, ..ConsF::default() }), "essentially every language has at least one liquid");
    }
    if !set.values().any(|p| manner(p) == Some("approximant") && !c_lateral(p)) {
        add(&mut set, &mut log, cons("palatal", "approximant", true), "a glide is expected; /j/ is the commonest");
    }
    for ph in all(&set) {
        if let Some(f) = ph.cons().filter(|f| f.manner == "affricate") {
            let fric = consonant(ConsF { place: f.place.clone(), manner: "fricative".into(), voice: f.voice, lateral: f.lateral, ..ConsF::default() });
            let any_sibilant = set.values().any(|p| manner(p) == Some("fricative") && place(p) == Some(f.place.as_str()));
            if !any_sibilant {
                let why = format!("an affricate implies a fricative at its place of release ({} \u{21d2} {})", ph.ipa, fric.ipa);
                add(&mut set, &mut log, fric, &why);
            }
        }
    }
    for feature in ["aspirated", "glottalised"] {
        let marked = set.values().filter(|p| manner(p) == Some("stop") && c_feat(p, feature)).count();
        if marked > 0 && marked < CORE_STOP_PLACES.len() {
            for pl in CORE_STOP_PLACES {
                let ph = consonant(with_feat(&ConsF { place: pl.into(), manner: "stop".into(), voice: false, ..ConsF::default() }, feature));
                add(&mut set, &mut log, ph, &format!("{} stops form a complete series, not a scatter", feature));
            }
        }
    }
    (set.into_values().collect(), log)
}

/// `buildVowels(size, {length, nasal})`.
pub fn build_vowels(size: f64, length: bool, nasal: bool) -> Vec<Phoneme> {
    let k = jsmath::max(3.0, jsmath::min(7.0, size));
    let spec = CANONICAL_VOWELS.iter().find(|(n, _)| *n as f64 == k).map(|(_, s)| *s).unwrap_or(CANONICAL_VOWELS[2].1);
    let base: Vec<Phoneme> = spec.iter().map(|(_, h, b, r)| vowel(VowF { height: *h, back: *b, round: *r, ..VowF::default() })).collect();
    let mut out = base.clone();
    if length { for v in &base { out.push(vowel(VowF { long: true, ..v.vow().unwrap().clone() })); } }
    if nasal { for v in &base { out.push(vowel(VowF { nasal: true, ..v.vow().unwrap().clone() })); } }
    out
}

// ---------------------------------------------------------------------------------------------------------------
// Generation
// ---------------------------------------------------------------------------------------------------------------

/// generateInventory's options (None = not given: the JS default).
#[derive(Clone, Debug, Default)]
pub struct InvOpts {
    pub laryngeal: Option<String>,
    pub marginal_cutoff: Option<f64>,
    pub vowel_count: Option<f64>,
    pub vowel_length: bool,
    pub withhold: Vec<String>,
    pub derive_from: IndexMap<String, String>,
    /// null/absent and 0 alike mean "no target" (`if (consonantTarget)`).
    pub consonant_target: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Withheld { pub ipa: String, pub count: f64, pub reason: String }

/// What generateInventory returns.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GeneratedInventory {
    pub consonants: Vec<Ph>,
    pub vowels: Vec<Ph>,
    pub size: f64,
    pub band: String,
    pub ratio: f64,
    pub withheld: Vec<Withheld>,
    pub inferred: Vec<String>,
    #[serde(with = "crate::js::map_entries")]
    pub segment_map: IndexMap<String, String>,
    pub notes: Vec<String>,
}

fn truthy(x: f64) -> bool { x != 0.0 && !x.is_nan() }

/// `generateInventory(profile, rng, opts)`. The rng is drawn from only when a consonant target is set.
pub fn generate_inventory(profile: &Profile, rng: &mut Rng, opts: &InvOpts) -> GeneratedInventory {
    let laryngeal = opts.laryngeal.clone().unwrap_or_else(|| "voicing".into());
    let marginal_cutoff = opts.marginal_cutoff.unwrap_or(2.0);
    let vowel_count = opts.vowel_count.unwrap_or_else(|| {
        let n = profile.vowels.iter().filter(|v| !v.ipa.contains('\u{2d0}')).count();
        if n == 0 { 5.0 } else { n as f64 }
    });
    let withhold = &opts.withhold;
    let derive_from = &opts.derive_from;
    let consonant_target = opts.consonant_target.filter(|t| truthy(*t));

    let mut notes: Vec<String> = vec![];
    let mut withheld: Vec<Withheld> = vec![];
    let mut unreadable: Vec<String> = vec![];
    let mut segment_map: IndexMap<String, String> = IndexMap::default();

    let ct = profile.consonants.iter().fold(0.0, |n, c| n + c.total);
    let consonant_tokens = if truthy(ct) { ct } else { 1.0 };
    let mut attested: Vec<Phoneme> = vec![];
    for c in &profile.consonants {
        if withhold.contains(&c.ipa) { withheld.push(Withheld { ipa: c.ipa.clone(), count: c.total, reason: "held for later innovation".into() }); continue; }
        if let Some(target) = derive_from.get(&c.ipa).filter(|t| !t.is_empty()) {
            if let Some(ph) = from_ipa(target) {
                attested.push(ph);
                segment_map.insert(c.ipa.clone(), target.clone());
                notes.push(format!("{} \u{2190} *{} (retroflexion/marked place treated as a daughter innovation)", c.ipa, target));
                continue;
            }
        }
        let Some(ph) = from_ipa(&c.ipa) else { unreadable.push(c.ipa.clone()); continue };
        let exempt = GLIDE_EXEMPT.contains(&c.ipa.as_str());
        if c.total <= marginal_cutoff && !exempt {
            withheld.push(Withheld { ipa: c.ipa.clone(), count: c.total, reason: format!("\u{2264}{} attestations", js::num_to_string(marginal_cutoff)) });
            continue;
        }
        if c.total / consonant_tokens < MARGINAL_SHARE && !exempt {
            withheld.push(Withheld { ipa: c.ipa.clone(), count: c.total, reason: format!("under {}% of the consonants in the names", js::to_fixed(MARGINAL_SHARE * 100.0, 1)) });
            continue;
        }
        attested.push(ph);
    }
    if !unreadable.is_empty() { notes.push(format!("\u{26a0} Unreadable segments skipped: {} \u{2014} the feature tables have no entry for these.", unreadable.join(" "))); }
    if !withheld.is_empty() {
        notes.push(format!("Withheld from the proto as later innovations: {}", withheld.iter().map(|w| format!("{}\u{d7}{} ({})", w.ipa, js::num_to_string(w.count), w.reason)).collect::<Vec<_>>().join(", ")));
    }

    if laryngeal == "voicing" {
        let before = attested.clone();
        let (ph, rnotes) = reconstruct_voicing_behind_aspiration(&attested);
        attested = ph;
        for ph in &before {
            let Some(f) = ph.cons().filter(|f| ph.kind == PhType::C && (f.manner == "stop" || f.manner == "affricate")) else { continue };
            let proto = if f.aspirated { consonant(ConsF { aspirated: false, voice: false, ..f.clone() }) }
                else if !f.voice { consonant(ConsF { voice: true, ..f.clone() }) } else { ph.clone() };
            if proto.ipa != ph.ipa { segment_map.insert(ph.ipa.clone(), proto.ipa.clone()); }
        }
        if !rnotes.is_empty() {
            notes.push("Laryngeal reconstruction (Middle-Chinese pattern, run backwards):".into());
            notes.extend(rnotes.iter().map(|n| format!("  {}", n)));
        }
    }

    let mut inferred_list: Vec<String> = vec![];
    {
        let est = estimate_unseen(&profile.consonants.iter().map(|c| c.total).collect::<Vec<_>>());
        let mut present: IndexSet<String> = attested.iter().map(|p| p.ipa.clone()).collect();
        let off_limits: IndexSet<String> = withhold.iter().cloned().chain(derive_from.keys().cloned()).collect();
        let mut to_add = est.unseen;
        let floor = SIZE_BANDS[0].1[0];
        let projected = |a: usize, t: f64| a as f64 + t + vowel_count;
        if projected(attested.len(), to_add) < floor { to_add += floor - projected(attested.len(), to_add); }
        to_add = jsmath::min(to_add, jsmath::max(0.0, INFERRED_CEILING - attested.len() as f64));
        for (ipa, _) in CONSONANT_PRIOR {
            if to_add <= 0.0 { break; }
            if present.contains(ipa) || off_limits.contains(ipa) { continue; }
            let Some(ph) = from_ipa(ipa) else { continue };
            attested.push(mark_inferred(&ph));
            inferred_list.push(ipa.to_string());
            present.insert(ipa.to_string());
            to_add -= 1.0;
        }
        if !inferred_list.is_empty() {
            notes.push(format!("Beyond the corpus: {}.", est.note));
            notes.push(format!("  Supplied from cross-linguistic frequency, marked as inferred rather than attested: {}", inferred_list.join(" ")));
            notes.push("  These are the commonest consonants on earth, and a language of this size almost certainly had them; the corpus is simply too small to show it.".into());
        }
    }

    if let Some(target) = consonant_target {
        let count_of: IndexMap<&str, f64> = profile.consonants.iter().map(|c| (c.ipa.as_str(), c.total)).collect();
        while (attested.len() as f64) > target {
            let mut k: isize = attested.iter().position(inferred).map_or(-1, |i| i as isize);
            if k < 0 {
                let mut low = f64::INFINITY;
                for (i, p) in attested.iter().enumerate() {
                    if GLIDE_EXEMPT.contains(&p.ipa.as_str()) || ANCHORS.contains(&p.ipa.as_str()) { continue; }
                    let n = count_of.get(p.ipa.as_str()).copied().unwrap_or(0.0);
                    if n < low { low = n; k = i as isize; }
                }
            }
            if k < 0 { break; }
            let gone = attested.remove(k as usize);
            if let Some(ix) = inferred_list.iter().position(|x| *x == gone.ipa) { inferred_list.remove(ix); }
            else { withheld.push(Withheld { ipa: gone.ipa.clone(), count: count_of.get(gone.ipa.as_str()).copied().unwrap_or(0.0), reason: format!("beyond the family's size ({})", js::num_to_string(target)) }); }
        }
        let mut present: IndexSet<String> = attested.iter().map(|p| p.ipa.clone()).collect();
        let off_limits: IndexSet<String> = withhold.iter().cloned().chain(derive_from.keys().cloned()).collect();
        let mut supply = |ph: Option<Phoneme>, attested: &mut Vec<Phoneme>, inferred_list: &mut Vec<String>| {
            let Some(ph) = ph else { return };
            if present.contains(&ph.ipa) || off_limits.contains(&ph.ipa) || attested.len() as f64 >= target { return; }
            present.insert(ph.ipa.clone());
            inferred_list.push(ph.ipa.clone());
            attested.push(mark_inferred(&ph));
        };
        let mut order: Vec<(&str, f64)> = CONSONANT_PRIOR.iter().map(|(ipa, p)| (*ipa, jsmath::pow(rng.float(0.0, 1.0), 1.0 / p))).collect();
        order.sort_by(|x, y| js::ord(y.1 - x.1));
        for (ipa, _) in order { supply(from_ipa(ipa), &mut attested, &mut inferred_list); }
        for feature in ["aspirated", "glottalised"] {
            let snap: Vec<Phoneme> = attested.iter().filter(|x| !c_voice(x) && matches!(manner(x), Some("stop") | Some("affricate")) && !c_feat(x, "aspirated") && !c_feat(x, "glottalised")).cloned().collect();
            for p in snap { supply(Some(consonant(with_feat(p.cons().unwrap(), feature))), &mut attested, &mut inferred_list); }
        }
        notes.push(format!("Sized to {} consonants (the family's place on Earth's spread, set in lang-config).", js::num_to_string(target)));
    }

    let (mut consonants, log) = enforce_universals(&attested);
    if let Some(target) = consonant_target {
        let count_of: IndexMap<&str, f64> = profile.consonants.iter().map(|c| (c.ipa.as_str(), c.total)).collect();
        let required: IndexSet<String> = log.iter().map(|l| js::slice16(l.split(' ').next().unwrap_or(""), 1, None)).collect();
        while (consonants.len() as f64) > target {
            let (mut k, mut low): (isize, f64) = (-1, f64::INFINITY);
            for (i, p) in consonants.iter().enumerate() {
                if required.contains(&p.ipa) || GLIDE_EXEMPT.contains(&p.ipa.as_str()) || ANCHORS.contains(&p.ipa.as_str()) { continue; }
                let n = if inferred(p) { -1.0 } else { count_of.get(p.ipa.as_str()).copied().unwrap_or(0.0) };
                if n < low { low = n; k = i as isize; }
            }
            if k < 0 { break; }
            let gone = consonants[k as usize].clone();
            let rest: Vec<Phoneme> = consonants.iter().enumerate().filter(|(i, _)| *i as isize != k).map(|(_, p)| p.clone()).collect();
            let (again, _) = enforce_universals(&rest);
            if again.len() >= consonants.len() { break; }
            consonants = again;
            if !inferred(&gone) {
                withheld.push(Withheld { ipa: gone.ipa.clone(), count: count_of.get(gone.ipa.as_str()).copied().unwrap_or(0.0), reason: format!("beyond the family's size ({}) once the universals were in", js::num_to_string(target)) });
            }
        }
    }
    if !log.is_empty() { notes.push("Universals applied:".into()); notes.extend(log.iter().map(|l| format!("  {}", l))); }

    let vowels = build_vowels(vowel_count, opts.vowel_length, false);
    let total = (consonants.len() + vowels.len()) as f64;
    let band = if total < SIZE_BANDS[1].1[0] { "small" } else if total > SIZE_BANDS[1].1[1] { "large" } else { "typical" };
    let ratio = consonants.len() as f64 / jsmath::max(1.0, vowels.len() as f64);
    if ratio > 6.0 { notes.push(format!("\u{26a0} consonant:vowel ratio {}:1 is high \u{2014} plausible but unusual", js::to_fixed(ratio, 1))); }
    if ratio < 1.5 { notes.push(format!("\u{26a0} consonant:vowel ratio {}:1 is low for a language with this syllable canon", js::to_fixed(ratio, 1))); }

    GeneratedInventory {
        consonants: sort_consonants(&consonants).into_iter().map(Arc::new).collect(),
        vowels: vowels.into_iter().map(Arc::new).collect(),
        size: total,
        band: band.into(),
        ratio,
        withheld,
        inferred: inferred_list,
        segment_map,
        notes,
    }
}

const PLACE_ORDER: [&str; 13] = ["bilabial", "labiodental", "dental", "alveolar", "postalveolar", "retroflex", "alveolopalatal", "palatal", "velar", "labiovelar", "uvular", "pharyngeal", "glottal"];
const MANNER_ORDER: [&str; 7] = ["stop", "affricate", "fricative", "nasal", "trill", "tap", "approximant"];
fn index_of(list: &[&str], x: Option<&str>) -> f64 { x.and_then(|x| list.iter().position(|p| *p == x)).map_or(-1.0, |i| i as f64) }

/// `sortConsonants(list)`: by manner, then place front to back, voiceless first, then the ipa (localeCompare).
pub fn sort_consonants(list: &[Phoneme]) -> Vec<Phoneme> {
    let mut v = list.to_vec();
    v.sort_by(|a, b| js::ord(js::or_cmp(index_of(&MANNER_ORDER, manner(a)) - index_of(&MANNER_ORDER, manner(b)), || js::or_cmp(
        index_of(&PLACE_ORDER, place(a)) - index_of(&PLACE_ORDER, place(b)), || js::or_cmp(
        (if c_voice(a) { 1.0 } else { 0.0 }) - (if c_voice(b) { 1.0 } else { 0.0 }), || js::locale_compare(&a.ipa, &b.ipa))))));
    v
}

fn pad_end(s: &str, w: usize) -> String { let n = js::len16(s); if n >= w { s.to_string() } else { format!("{}{}", s, " ".repeat(w - n)) } }

/// `formatInventory(inv)`.
pub fn format_inventory(inv: &GeneratedInventory) -> String {
    const SHORT: [(&str, &str); 13] = [("bilabial", "bilab"), ("labiodental", "labdt"), ("dental", "dent"), ("alveolar", "alv"), ("postalveolar", "postalv"), ("retroflex", "retro"),
        ("alveolopalatal", "alvpal"), ("palatal", "pal"), ("velar", "vel"), ("labiovelar", "lab-vel"), ("uvular", "uvu"), ("pharyngeal", "phar"), ("glottal", "glot")];
    let short = |p: &str| SHORT.iter().find(|(k, _)| *k == p).map_or("undefined", |(_, v)| *v);
    let mut l: Vec<String> = vec![];
    let places: Vec<&str> = PLACE_ORDER.iter().copied().filter(|p| inv.consonants.iter().any(|c| place(c) == Some(*p))).collect();
    let w = 9;
    l.push(format!("Consonants ({})", inv.consonants.len()));
    l.push(format!("           {}", places.iter().map(|p| pad_end(short(p), w)).collect::<String>()));
    let cell = |row: &Vec<&Ph>, p: &str| pad_end(&row.iter().filter(|c| place(c) == Some(p)).map(|c| c.ipa.as_str()).collect::<Vec<_>>().join(" "), w);
    for m in MANNER_ORDER {
        let row: Vec<&Ph> = inv.consonants.iter().filter(|c| manner(c) == Some(m) && !c_lateral(c)).collect();
        if row.is_empty() { continue; }
        l.push(format!("{}{}", pad_end(m, 11), places.iter().map(|p| cell(&row, p)).collect::<String>()));
    }
    let lat: Vec<&Ph> = inv.consonants.iter().filter(|c| c_lateral(c)).collect();
    if !lat.is_empty() { l.push(format!("lateral    {}", places.iter().map(|p| cell(&lat, p)).collect::<String>())); }
    l.push(String::new());
    l.push(format!("Vowels ({}): {}", inv.vowels.len(), inv.vowels.iter().map(|v| v.ipa.as_str()).collect::<Vec<_>>().join(" ")));
    l.push(format!("Total {} phonemes \u{2014} {} band; C:V ratio {}:1", js::num_to_string(inv.size), inv.band, js::to_fixed(inv.ratio, 1)));
    if !inv.notes.is_empty() { l.push(String::new()); l.extend(inv.notes.iter().cloned()); }
    l.join("\n")
}
