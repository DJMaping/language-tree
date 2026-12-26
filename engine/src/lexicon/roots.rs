//! js/engine/lexicon/roots.js: the proto root lexicon (frequency-weighted segment pools, Zipf's law of
//! abbreviation, inflection classes read off the stem's end).
use crate::features::{is_vowel, parse_word, word_to_ipa};
use crate::js::{self, JsStr};
use crate::jsmath;
use crate::phonology::phonotactics::{assign_stress, shape_of, syllabify, PtView};
use crate::phonology::romanise::Romanisation;
use crate::rng::{zipf_weight, Rng};
use crate::types::{Entry, Inventory, Ph, Rest};
use crate::fx::IndexMap;
use serde_json::{json, Value};
use std::sync::Arc;

/// JS `x || 0` on a number that may be absent or NaN.
fn or0(x: Option<f64>) -> f64 { match x { Some(v) if v != 0.0 && !v.is_nan() => v, _ => 0.0 } }
fn num(v: Option<&Value>) -> f64 { v.and_then(|x| x.as_f64()).unwrap_or(f64::NAN) }

// ---------------------------------------------------------------------------------------------------------------
// Segment pools
// ---------------------------------------------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct Weighted { pub ph: Ph, pub w: f64 }

/// `{onsets, codas, vowels}`: each `[{ph, w}]`.
#[derive(Clone, Debug)]
pub struct Pools { pub onsets: Vec<Weighted>, pub codas: Vec<Weighted>, pub vowels: Vec<Weighted> }

impl Pools {
    pub fn to_value(&self) -> Value {
        let list = |l: &[Weighted]| Value::Array(l.iter().map(|x| json!({"ph": serde_json::to_value(&*x.ph).unwrap(), "w": x.w})).collect());
        json!({"onsets": list(&self.onsets), "codas": list(&self.codas), "vowels": list(&self.vowels)})
    }
}

/// `buildPools(inventory, profile, segmentMap)`. `profile` is the mined profile (phonology/profile.js) as JSON.
pub fn build_pools(inventory: &Inventory, profile: &Value, segment_map: &IndexMap<String, String>) -> Pools {
    let to_proto = |ipa: &str| -> String { match segment_map.get(ipa) { Some(s) if !s.is_empty() => s.clone(), _ => ipa.to_string() } };
    let mut onset_w: IndexMap<String, f64> = IndexMap::default();
    let mut coda_w: IndexMap<String, f64> = IndexMap::default();
    let mut vowel_w: IndexMap<String, f64> = IndexMap::default();
    let arr = |k: &str| profile.get(k).and_then(|v| v.as_array()).cloned().unwrap_or_default();
    for c in arr("consonants") {
        let key = to_proto(c.get("ipa").and_then(|v| v.as_str()).unwrap_or(""));
        let o = or0(onset_w.get(&key).copied()) + num(c.get("onset"));
        onset_w.insert(key.clone(), o);
        let d = or0(coda_w.get(&key).copied()) + num(c.get("coda"));
        coda_w.insert(key, d);
    }
    for v in arr("vowels") {
        let key = to_proto(&v.get("ipa").and_then(|v| v.as_str()).unwrap_or("").replacen('ː', "", 1));
        let n = or0(vowel_w.get(&key).copied()) + num(v.get("count"));
        vowel_w.insert(key, n);
    }
    const FLOOR: f64 = 1.5;
    let vowels: Vec<&Ph> = inventory.vowels.iter().filter(|v| !v.vow().map_or(false, |f| f.long)).collect();
    Pools {
        onsets: inventory.consonants.iter().map(|ph| Weighted { ph: ph.clone(), w: or0(onset_w.get(&ph.ipa).copied()) + FLOOR }).collect(),
        codas: inventory.consonants.iter().map(|ph| Weighted { ph: ph.clone(), w: or0(coda_w.get(&ph.ipa).copied()) + FLOOR * 0.2 }).collect(),
        vowels: vowels.into_iter().map(|ph| Weighted { ph: ph.clone(), w: or0(vowel_w.get(&ph.ipa).copied()) + FLOOR }).collect(),
    }
}

/// Syllable-shape statistics read off the mined corpus.
#[derive(Clone, Debug)]
pub struct ShapeStats { pub p_onset: f64, pub p_complex_onset: f64, pub p_coda: f64, pub p_diphthong: f64, pub mean_syllables: f64 }

impl ShapeStats {
    pub fn to_value(&self) -> Value {
        json!({"pOnset": self.p_onset, "pComplexOnset": self.p_complex_onset, "pCoda": self.p_coda, "pDiphthong": self.p_diphthong, "meanSyllables": self.mean_syllables})
    }
}

/// `shapeStats(profile)`.
pub fn shape_stats(profile: &Value) -> ShapeStats {
    let shapes: Vec<(String, f64)> = profile.get("syllableShapes").and_then(|v| v.as_array()).map(|a| a.iter().map(|s| {
        (s.get("key").map(|k| k.js_str()).unwrap_or_else(|| "undefined".into()), num(s.get("count")))
    }).collect()).unwrap_or_default();
    let sum: f64 = shapes.iter().fold(0.0, |a, s| a + s.1);
    let total = if sum != 0.0 && !sum.is_nan() { sum } else { 1.0 };
    let frac = |test: &dyn Fn(&str) -> bool| shapes.iter().filter(|s| test(&s.0)).fold(0.0, |a, s| a + s.1) / total;
    let mean = num(profile.get("meanSyllablesPerWord"));
    ShapeStats {
        p_onset: frac(&|k| k.starts_with('C')),
        p_complex_onset: frac(&|k| k.starts_with("CC")),
        p_coda: frac(&|k| k.ends_with('C') && !k.chars().all(|c| c == 'C')),
        p_diphthong: frac(&|k| k.contains("VV")),
        mean_syllables: if mean != 0.0 && !mean.is_nan() { mean } else { 2.0 },
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Form generation
// ---------------------------------------------------------------------------------------------------------------

fn make_syllable(pools: &Pools, pt: &PtView, stats: &ShapeStats, rng: &mut Rng, allow_coda: bool, need_onset: bool) -> Vec<Ph> {
    let mut onset: Vec<Ph> = vec![];
    if need_onset || rng.bool(stats.p_onset) {
        let empty = vec![];
        let licensed = pt.onset_licensed.as_ref().unwrap_or(&empty);
        if pt.onset_max.map_or(false, |m| m > 1.0) && !licensed.is_empty() && rng.bool(stats.p_complex_onset / jsmath::max(stats.p_onset, 0.01)) {
            let pick = rng.pick(licensed).unwrap().clone();
            if let Ok(w) = parse_word(&pick) { onset.extend(w.into_iter().map(Arc::new)); }
        }
        if onset.is_empty() { onset.push(rng.pick_weighted(&pools.onsets, |o| o.w).expect("an onset").ph.clone()); }
    }
    let mut nucleus: Vec<Ph> = vec![];
    let empty = vec![];
    let diphs = pt.diphthongs.as_ref().unwrap_or(&empty);
    if !diphs.is_empty() && rng.bool(stats.p_diphthong) {
        let pick = rng.pick(diphs).unwrap().clone();
        if let Ok(w) = parse_word(&pick) { nucleus.extend(w.into_iter().map(Arc::new)); }
    }
    if nucleus.is_empty() { nucleus.push(rng.pick_weighted(&pools.vowels, |v| v.w).expect("a vowel").ph.clone()); }
    let mut coda: Vec<Ph> = vec![];
    if allow_coda && pt.coda_max.map_or(false, |m| m > 0.0) && rng.bool(stats.p_coda) {
        let filtered: Vec<Weighted>;
        let allowed: &[Weighted] = match &pt.coda_allowed {
            Some(a) if !a.is_empty() => { filtered = pools.codas.iter().filter(|c| a.iter().any(|x| *x == c.ph.ipa)).cloned().collect(); &filtered }
            _ => &pools.codas,
        };
        if !allowed.is_empty() { coda.push(rng.pick_weighted(allowed, |c| c.w).unwrap().ph.clone()); }
    }
    let mut out = onset;
    out.extend(nucleus);
    out.extend(coda);
    out
}

fn syllable_count(rank: f64, stats: &ShapeStats, rng: &mut Rng, wider: bool) -> f64 {
    let m = if stats.mean_syllables != 0.0 && !stats.mean_syllables.is_nan() { stats.mean_syllables } else { 2.0 };
    let mean = jsmath::max(1.4, jsmath::min(3.4, m));
    let expected = mean * (if wider { 1.5 } else { 0.7 + 0.5 * jsmath::min(1.0, rank / 400.0) });
    let lambda = jsmath::max(0.05, expected - 1.0);
    let limit = jsmath::exp(-lambda);
    let mut extra = 0.0;
    let mut p = rng.next();
    while p > limit && extra < 4.0 {
        extra += 1.0;
        p *= rng.next();
    }
    if wider { jsmath::max(2.0, 1.0 + extra) } else { 1.0 + extra }
}

/// `makeRootForm(pools, pt, stats, rng, rank, wider)`.
pub fn make_root_form(pools: &Pools, pt: &PtView, stats: &ShapeStats, rng: &mut Rng, rank: f64, wider: bool) -> Vec<Ph> {
    let n = syllable_count(rank, stats, rng, wider);
    let mut out: Vec<Ph> = vec![];
    let mut i = 0.0;
    while i < n {
        let allow_coda = if i == n - 1.0 { true } else { rng.bool(0.4) };
        let need_onset = i > 0.0 && out.last().map_or(false, |p| is_vowel(Some(p))) && rng.bool(0.92);
        out.extend(make_syllable(pools, pt, stats, rng, allow_coda, need_onset));
        i += 1.0;
    }
    out
}

// ---------------------------------------------------------------------------------------------------------------
// Inflection classes
// ---------------------------------------------------------------------------------------------------------------

/// `classOf(form, pos)`: None is null.
pub fn class_of(form: &[Ph], pos: &str) -> Option<String> {
    if !["n", "v", "adj"].contains(&pos) { return None; }
    let prefix = if pos == "v" { "v" } else if pos == "adj" { "a" } else { "n" };
    let Some(last) = form.last() else { return Some(format!("{}1", prefix)) };
    if !is_vowel(Some(last)) { return Some(format!("{}4", prefix)); }
    let f = last.vow().unwrap();
    if f.height >= 4.0 { return Some(format!("{}1", prefix)); }
    if f.back == 1.0 { return Some(format!("{}2", prefix)); }
    Some(format!("{}3", prefix))
}

pub const SUPPLETION_CANDIDATES: &[&str] = &["be", "go", "come", "do", "have", "give", "say", "eat", "see"];

// ---------------------------------------------------------------------------------------------------------------
// The lexicon
// ---------------------------------------------------------------------------------------------------------------

/// A concept (lexicon/swadesh.js conceptList, and the concepts other modules append).
#[derive(Clone, Debug, Default)]
pub struct Concept {
    pub gloss: String,
    pub pos: String,
    pub domain: String,
    pub core: bool,
    /// `concept.wider` (truthy)
    pub wider: bool,
    /// `concept.rankAs` when truthy
    pub rank_as: Option<String>,
    /// `concept.species` when truthy
    pub species: Option<Value>,
    /// `concept.environment` when truthy
    pub environment: Option<Value>,
}

impl Concept {
    /// From a concept object (JS truthiness on the optional keys).
    pub fn from_value(v: &Value) -> Concept {
        let s = |k: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
        let truthy = |k: &str| crate::types::truthy(v.get(k));
        Concept {
            gloss: s("gloss"), pos: s("pos"), domain: s("domain"), core: truthy("core"), wider: truthy("wider"),
            rank_as: if truthy("rankAs") { Some(v["rankAs"].js_str()) } else { None },
            species: if truthy("species") { Some(v["species"].clone()) } else { None },
            environment: if truthy("environment") { Some(v["environment"].clone()) } else { None },
        }
    }
}

/// What generateLexicon reads of a phonology: `{inventory, phonotactics, profile, segmentMap}`.
pub struct Phonology<'a> {
    pub inventory: &'a Inventory,
    pub pt: &'a PtView,
    pub profile: &'a Value,
    pub segment_map: &'a IndexMap<String, String>,
}

/// generateLexicon's options. `stream_for` None is "no streamFor" (every word on the main stream); a streamFor that
/// returns the main stream itself (lexicon/species.js) is the same as None.
#[derive(Default)]
pub struct LexOpts<'a> {
    pub max_retries: Option<f64>,
    pub jitter_block: Option<f64>,
    pub stream_for: Option<&'a dyn Fn(&str) -> Rng>,
}

#[derive(Clone, Debug)]
pub struct LexStats { pub homophones: f64, pub total: f64, pub by_syllables: IndexMap<String, f64>, pub by_class: IndexMap<String, f64>, pub mean_syllables: f64 }

impl LexStats {
    pub fn to_value(&self) -> Value {
        let obj = |m: &IndexMap<String, f64>| Value::Object(m.iter().map(|(k, v)| (k.clone(), json!(v))).collect());
        json!({"homophones": self.homophones, "total": self.total, "bySyllables": obj(&self.by_syllables), "byClass": obj(&self.by_class), "meanSyllables": self.mean_syllables})
    }
    pub fn from_value(v: &Value) -> LexStats {
        let obj = |k: &str| v.get(k).and_then(|x| x.as_object()).map(|o| o.iter().map(|(k, v)| (k.clone(), v.as_f64().unwrap_or(f64::NAN))).collect()).unwrap_or_default();
        LexStats { homophones: num(v.get("homophones")), total: num(v.get("total")), by_syllables: obj("bySyllables"), by_class: obj("byClass"), mean_syllables: num(v.get("meanSyllables")) }
    }
}

#[derive(Clone, Debug)]
pub struct Lexicon { pub roots: Vec<Entry>, pub stats: LexStats }

fn pad(n: usize) -> String { format!("{:0>4}", n) }

fn jitter_ranks(concepts: &[&Concept], rng: &mut Rng, block: f64) -> Vec<usize> {
    let mut out = vec![];
    let mut i = 0.0;
    while i < concepts.len() as f64 {
        let end = jsmath::min(i + block, concepts.len() as f64) as usize;
        let mut idx: Vec<usize> = (i as usize..end).collect();
        rng.shuffle_in_place(&mut idx);
        out.extend(idx);
        i += block;
    }
    out
}

/// `generateLexicon(concepts, phonology, rng, opts)`.
pub fn generate_lexicon(concepts: &[Concept], phonology: &Phonology, rng: &mut Rng, opts: &LexOpts) -> Lexicon {
    let pt = phonology.pt;
    let pools = build_pools(phonology.inventory, phonology.profile, phonology.segment_map);
    let stats = shape_stats(phonology.profile);
    let max_retries = opts.max_retries.unwrap_or(12.0);
    let block = opts.jitter_block.unwrap_or(25.0);
    let older: Vec<&Concept> = concepts.iter().filter(|c| !c.wider).collect();
    let wider: Vec<&Concept> = concepts.iter().filter(|c| c.wider).collect();
    let mut ranked: Vec<&Concept> = jitter_ranks(&older, rng, block).into_iter().map(|i| older[i]).collect();
    let w = jitter_ranks(&wider, rng, block);
    ranked.extend(w.into_iter().map(|i| wider[i]));

    let mut seen: IndexMap<String, String> = IndexMap::default();
    let mut roots: Vec<Entry> = vec![];
    let mut homophones = 0.0;
    let mut rank_of: IndexMap<&str, f64> = IndexMap::default();
    for (i, c) in ranked.iter().enumerate() { rank_of.insert(c.gloss.as_str(), (i + 1) as f64); }
    let stress_rule = pt.stress_rule.clone().unwrap_or_default();
    for (i, concept) in ranked.iter().enumerate() {
        let rank = match &concept.rank_as { Some(r) if rank_of.contains_key(r.as_str()) => rank_of[r.as_str()], _ => (i + 1) as f64 };
        let mut own;
        let word_rng: &mut Rng = match opts.stream_for { Some(f) => { own = f(&concept.gloss); &mut own } None => rng };
        let mut form: Option<Vec<Ph>> = None;
        let mut attempt = 0.0;
        while attempt <= max_retries {
            let candidate = make_root_form(&pools, pt, &stats, word_rng, rank, concept.wider);
            let key = word_to_ipa(&candidate);
            if !seen.contains_key(&key) { form = Some(candidate); seen.insert(key, format!("r{}", pad(roots.len()))); break; }
            if attempt == max_retries { form = Some(candidate); homophones += 1.0; }
            attempt += 1.0;
        }
        let form = form.expect("a form");
        let mut sylls = syllabify(&form, pt);
        assign_stress(&mut sylls, &stress_rule);
        let mut rest = Rest::new();
        if concept.wider { rest.insert("wider".into(), Value::Bool(true)); }
        if let Some(s) = &concept.species { rest.insert("species".into(), s.clone()); }
        if let Some(e) = &concept.environment { rest.insert("environment".into(), e.clone()); }
        roots.push(Entry::new(crate::types::EntryData {
            id: format!("r{}", pad(roots.len())),
            ipa: word_to_ipa(&form),
            class: Some(class_of(&form, &concept.pos)),
            form,
            gloss: concept.gloss.clone(),
            pos: concept.pos.clone(),
            domain: concept.domain.clone(),
            core: concept.core,
            rank,
            zipf: Some(zipf_weight(rank, 1.0, 2.7)),
            syllables: Some(sylls.len() as f64),
            key_order: Default::default(),
            shape: Some(sylls.iter().map(shape_of).collect::<Vec<_>>().join(".")),
            stress_index: Some(sylls.iter().position(|s| s.stress == 1.0).map_or(-1.0, |p| p as f64)),
            irregular: SUPPLETION_CANDIDATES.contains(&concept.gloss.as_str()),
            derived_from: None,
            rest,
        }));
    }
    let stats = summarise(&roots, homophones);
    Lexicon { roots, stats }
}

fn summarise(roots: &[Entry], homophones: f64) -> LexStats {
    let mut by_syll: IndexMap<String, f64> = IndexMap::default();
    let mut by_class: IndexMap<String, f64> = IndexMap::default();
    for r in roots {
        *by_syll.entry(js::num_to_string(r.syllables.unwrap_or(0.0))).or_insert(0.0) += 1.0;
        let k = match &r.class { Some(Some(c)) => c.clone(), Some(None) => "null".into(), None => "undefined".into() };
        *by_class.entry(k).or_insert(0.0) += 1.0;
    }
    let mean = roots.iter().fold(0.0, |a, r| a + r.syllables.unwrap_or(0.0)) / jsmath::max(1.0, roots.len() as f64);
    LexStats { homophones, total: roots.len() as f64, by_syllables: by_syll, by_class, mean_syllables: mean }
}

pub(crate) fn pad_start16(s: &str, w: usize) -> String { let n = js::len16(s); if n >= w { s.to_string() } else { format!("{}{}", " ".repeat(w - n), s) } }
pub(crate) fn pad_end16(s: &str, w: usize) -> String { let n = js::len16(s); if n >= w { s.to_string() } else { format!("{}{}", s, " ".repeat(w - n)) } }

/// `formatLexicon(lex, {limit, romanise})`: `romanise` is a romanisation's spell.
pub fn format_lexicon(lex: &Lexicon, limit: Option<f64>, romanise: Option<&Romanisation>) -> String {
    let s = &lex.stats;
    let mut l: Vec<String> = vec![];
    l.push(format!("{} roots — mean {} syllables; {} homophone collisions accepted", js::num_to_string(s.total), js::to_fixed(s.mean_syllables, 2), js::num_to_string(s.homophones)));
    let order = js::object_key_order(s.by_syllables.keys().map(|k| k.as_str()));
    l.push(format!("By syllable count: {}", order.iter().map(|k| format!("{}σ×{}", k, js::num_to_string(s.by_syllables[*k]))).collect::<Vec<_>>().join("  ")));
    let corder = js::object_key_order(s.by_class.keys().map(|k| k.as_str()));
    let mut pairs: Vec<(String, String)> = corder.iter().map(|k| (format!("{},{}", k, js::num_to_string(s.by_class[*k])), format!("{}×{}", k, js::num_to_string(s.by_class[*k])))).collect();
    pairs.sort_by(|a, b| js::cmp16(&a.0, &b.0));
    l.push(format!("By inflection class: {}", pairs.into_iter().map(|p| p.1).collect::<Vec<_>>().join("  ")));
    l.push(String::new());
    let lim = limit.unwrap_or(30.0);
    let n = if lim.is_nan() { 0 } else if lim < 0.0 { (lex.roots.len() as f64 + lim).max(0.0) as usize } else { jsmath::min(lim, lex.roots.len() as f64) as usize };
    for r in &lex.roots[..n.min(lex.roots.len())] {
        let rom = romanise.map(|ro| format!(" ⟨{}⟩", ro.spell(&r.form))).unwrap_or_default();
        let class = match &r.class { Some(Some(c)) => c.clone(), Some(None) => "null".into(), None => "undefined".into() };
        l.push(format!("{}{} ({}, {}){}", pad_end16(&format!("  {}. *{}{}", pad_start16(&js::num_to_string(r.rank), 3), r.ipa, rom), 30), r.gloss, r.pos, class,
            if r.irregular { " [irregular]" } else { "" }));
    }
    l.join("\n")
}
