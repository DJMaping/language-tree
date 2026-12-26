//! js/engine/phonology/phonemes.js: which consonants of a lexicon contrast (complementary distribution).
use crate::js::cmp16;
use crate::jsmath;
use crate::types::{ConsF, Entry, Ph, PhType, Phoneme};
use crate::fx::IndexMap;

const PLACES: [&str; 13] = ["bilabial", "labiodental", "dental", "alveolar", "postalveolar", "alveolopalatal", "retroflex", "palatal", "velar", "labiovelar", "uvular", "pharyngeal", "glottal"];
const OBSTRUENT: [&str; 3] = ["stop", "affricate", "fricative"];
const PALATAL_FROM: [&str; 3] = ["dental", "alveolar", "velar"];
const PALATAL_TO: [&str; 3] = ["postalveolar", "alveolopalatal", "palatal"];
const MANNER_PAIRS: [&str; 6] = ["stop|tap", "tap|stop", "fricative|approximant", "approximant|fricative", "trill|tap", "tap|trill"];
const OVERLAP_SHARE: f64 = 0.03;
const ALPHA: f64 = 0.05;

fn secondary(f: &ConsF) -> [bool; 6] { [f.voice, f.aspirated, f.glottalised, f.palatalised, f.labialised, f.long] }

fn place_index(p: &str) -> isize { PLACES.iter().position(|x| *x == p).map_or(-1, |i| i as isize) }

/// `alike(a, b)`: whether b could be a conditioned variant of a.
pub fn alike(a: &Phoneme, b: &Phoneme) -> bool {
    let (Some(fa), Some(fb)) = (a.cons(), b.cons()) else { return false };
    if fa.lateral != fb.lateral { return false; }
    let (sa, sb) = (secondary(fa), secondary(fb));
    if fa.manner == "nasal" || fb.manner == "nasal" {
        return fa.manner == fb.manner && sa == sb;
    }
    let sec = (0..6).filter(|&k| sa[k] != sb[k]).count();
    let manner = fa.manner != fb.manner;
    if manner && !((OBSTRUENT.contains(&fa.manner.as_str()) && OBSTRUENT.contains(&fb.manner.as_str()))
        || MANNER_PAIRS.contains(&format!("{}|{}", fa.manner, fb.manner).as_str())) { return false; }
    if fa.place == fb.place {
        let steps = sec + manner as usize;
        return (1..=2).contains(&steps);
    }
    if sec > 0 { return false; }
    let (pa, pb) = (fa.place.as_str(), fb.place.as_str());
    let palatal = (PALATAL_FROM.contains(&pa) && PALATAL_TO.contains(&pb)) || (PALATAL_FROM.contains(&pb) && PALATAL_TO.contains(&pa));
    let debuccal = (pa == "glottal" || pb == "glottal") && fa.manner == "fricative" && fb.manner == "fricative";
    let near = !manner && (place_index(pa) - place_index(pb)).abs() == 1;
    let mut ms = [fa.manner.as_str(), fb.manner.as_str()];
    ms.sort_by(|x, y| cmp16(x, y));
    let affricated = palatal && (!manner || ms.join("|") == "affricate|stop");
    affricated || debuccal || near
}

fn place_of(form: &[Ph], i: usize) -> String {
    let l = if i > 0 { form.get(i - 1) } else { None };
    let r = form.get(i + 1);
    let left = match l {
        None => '#',
        Some(p) if p.kind == PhType::V => 'V',
        Some(p) => if p.cons().map_or(false, |c| c.manner == "nasal") { 'N' } else { 'C' },
    };
    let right = match r {
        None => '#',
        Some(p) => match p.vow() { Some(v) => if v.back == 1.0 && v.height <= 4.0 { 'F' } else { 'V' }, None => 'C' },
    };
    format!("{}{}", left, right)
}

/// An allophone: the phoneme it belongs to and the places it was found in.
#[derive(Clone, Debug, PartialEq)]
pub struct Allophone { pub of: String, pub places: Vec<String> }

/// `phonemicConsonants(entries)`: one phoneme per contrasting sound (its commonest realisation) and the allophones
/// (a JS Map, insertion-ordered).
pub fn phonemic_consonants(entries: &[Entry]) -> (Vec<Ph>, IndexMap<String, Allophone>) {
    phonemic_consonants_of(entries.iter().map(|e| (e.retired(), e.form.as_slice())))
}

/// The same over (retired, form) pairs: what the JS reads of each entry.
pub fn phonemic_consonants_of<'a>(entries: impl IntoIterator<Item = (bool, &'a [Ph])>) -> (Vec<Ph>, IndexMap<String, Allophone>) {
    let mut count: IndexMap<String, f64> = IndexMap::default();
    let mut places: IndexMap<String, IndexMap<String, f64>> = IndexMap::default();
    let mut ph_of: IndexMap<String, Ph> = IndexMap::default();
    let mut all: IndexMap<String, f64> = IndexMap::default();
    let mut total = 0.0;
    for (retired, form) in entries {
        if retired { continue; }
        for i in 0..form.len() {
            let ph = &form[i];
            if ph.kind != PhType::C { continue; }
            let w = place_of(form, i);
            if !count.contains_key(&ph.ipa) { count.insert(ph.ipa.clone(), 0.0); places.insert(ph.ipa.clone(), IndexMap::default()); ph_of.insert(ph.ipa.clone(), ph.clone()); }
            *count.get_mut(&ph.ipa).unwrap() += 1.0;
            *places.get_mut(&ph.ipa).unwrap().entry(w.clone()).or_insert(0.0) += 1.0;
            *all.entry(w).or_insert(0.0) += 1.0;
            total += 1.0;
        }
    }
    let share = |set: &IndexMap<String, f64>| -> f64 {
        let mut s = 0.0;
        for w in set.keys() { s += all.get(w).copied().unwrap_or(0.0); }
        s / jsmath::max(1.0, total)
    };
    let mut order: Vec<String> = count.keys().cloned().collect();
    order.sort_by(|a, b| {
        let d = count[b] - count[a];
        if d != 0.0 { crate::js::ord(d) } else if cmp16(a, b) == std::cmp::Ordering::Less { std::cmp::Ordering::Less } else { std::cmp::Ordering::Greater }
    });
    let mut phonemes: Vec<String> = vec![];
    let mut group: IndexMap<String, IndexMap<String, f64>> = IndexMap::default();
    let mut group_count: IndexMap<String, f64> = IndexMap::default();
    let mut allophones: IndexMap<String, Allophone> = IndexMap::default();
    for b in &order {
        let pb = &places[b];
        let nb = count[b];
        let mut host: Option<String> = None;
        for a in &phonemes {
            if !alike(&ph_of[a], &ph_of[b]) { continue; }
            let pa = &group[a];
            let na = group_count[a];
            let (mut meet_b, mut meet_a) = (0.0, 0.0);
            for (w, n) in pb { if let Some(x) = pa.get(w) { meet_b += n; meet_a += x; } }
            if meet_b > OVERLAP_SHARE * nb || meet_a > OVERLAP_SHARE * na { continue; }
            if jsmath::pow(1.0 - share(pb), na) > ALPHA || jsmath::pow(1.0 - share(pa), nb) > ALPHA { continue; }
            host = Some(a.clone());
            break;
        }
        match host {
            None => {
                phonemes.push(b.clone());
                group.insert(b.clone(), pb.clone());
                group_count.insert(b.clone(), nb);
            }
            Some(h) => {
                let g = group.get_mut(&h).unwrap();
                for (w, n) in pb { *g.entry(w.clone()).or_insert(0.0) += n; }
                *group_count.get_mut(&h).unwrap() += nb;
                allophones.insert(b.clone(), Allophone { of: h, places: pb.keys().cloned().collect() });
            }
        }
    }
    (phonemes.iter().map(|x| ph_of[x].clone()).collect(), allophones)
}
