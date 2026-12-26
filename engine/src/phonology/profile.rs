//! js/engine/phonology/profile.js: mining a phonological profile out of language names.
use crate::features::{from_ipa, parse_word};
use crate::js;
use crate::jsmath;
use crate::phonology::phonotactics::{shape_of, syllabify, PtView};
use crate::types::{Ph, PhType, Rest};
use crate::fx::{IndexMap, IndexSet};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// `{key, count}`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct KeyCount { pub key: String, pub count: f64 }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProfileConsonant { pub ipa: String, pub onset: f64, pub coda: f64, pub total: f64, pub freq: f64 }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProfileVowel { pub ipa: String, pub count: f64, pub freq: f64 }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Source { pub names: f64, pub stems: f64, pub words: f64 }

/// `{reading, score, hits}`; score is null when the reading was declared.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Detection {
    pub reading: String,
    pub score: Option<f64>,
    pub hits: IndexMap<String, f64>,
}

/// What `mineProfile` returns (a state's `profile`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub source: Source,
    pub reading: String,
    pub detection: Detection,
    pub consonants: Vec<ProfileConsonant>,
    pub vowels: Vec<ProfileVowel>,
    pub vowel_sequences: Vec<KeyCount>,
    pub onset_clusters: Vec<KeyCount>,
    pub codas: Vec<KeyCount>,
    pub syllable_shapes: Vec<KeyCount>,
    pub syllable_template: String,
    pub max_onset: f64,
    pub max_coda: f64,
    pub mean_syllables_per_word: f64,
    pub closed_word_rate: f64,
    pub written_geminates: f64,
    pub unknown_graphemes: Vec<KeyCount>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub passes: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub detected_diphthongs: Option<Vec<String>>,
    #[serde(flatten, skip_serializing_if = "IndexMap::is_empty", default)]
    pub rest: Rest,
}

// ---------------------------------------------------------------------------------------------------------------
// Stripping the English scaffolding
// ---------------------------------------------------------------------------------------------------------------

pub const QUALIFIERS: &[&str] = &[
    "proto", "pre", "old", "middle", "ancient", "early", "late", "classical",
    "modern", "common", "standard", "northern", "southern", "eastern", "western",
    "north", "south", "east", "west", "central", "high", "low", "great", "greater",
    "lesser", "upper", "lower", "new", "literary", "vulgar", "koine", "creole",
    "pidgin", "insular", "continental", "coastal", "imperial",
    "northeastern", "northwestern", "southeastern", "southwestern",
    "northeast", "northwest", "southeast", "southwest",
    "dialect", "dialects", "language", "languages", "group", "branch", "cluster",
    "variety", "varieties", "vernacular", "tongue", "speech", "family",
];
fn qualifier(t: &str) -> bool { QUALIFIERS.contains(&t) }

pub const GLOSSONYM_SUFFIXES: [&str; 5] = ["nese", "ese", "ish", "ite", "ian"];

fn is_sep(c: char) -> bool { js::is_js_space(c) || matches!(c, '-' | '\u{2013}' | '\u{2014}' | '/' | '(' | ')' | ',' | '.' | '\'') }

/// `stemsOf(name)`.
pub fn stems_of(name: &str) -> Vec<String> {
    name.to_lowercase()
        .split(is_sep)
        .filter(|t| !t.is_empty())
        .filter(|t| !qualifier(t))
        .map(strip_suffix)
        .filter(|t| js::len16(t) >= 2 && !qualifier(t))
        .collect()
}

fn strip_suffix(tok: &str) -> String {
    for suf in GLOSSONYM_SUFFIXES {
        if js::len16(tok) >= suf.len() + 3 && tok.ends_with(suf) { return tok[..tok.len() - suf.len()].to_string(); }
    }
    tok.to_string()
}

// ---------------------------------------------------------------------------------------------------------------
// Reading the romanisation
// ---------------------------------------------------------------------------------------------------------------

pub const READING_GENERIC: &[(&str, &str)] = &[
    ("ch", "t\u{361}\u{283}"), ("sh", "\u{283}"), ("zh", "\u{292}"), ("th", "\u{3b8}"), ("ph", "f"), ("kh", "x"),
    ("gh", "\u{263}"), ("ng", "\u{14b}"), ("ny", "\u{272}"), ("ts", "t\u{361}s"), ("tz", "t\u{361}s"), ("dz", "d\u{361}z"),
    ("qu", "k\u{2b7}"), ("ll", "l"), ("rr", "r"), ("ss", "s"), ("nn", "n"), ("pp", "p"),
    ("tt", "t"), ("kk", "k"), ("bb", "b"), ("dd", "d"), ("gg", "\u{261}"), ("cs", "ks"),
    ("sj", "\u{283}"),
    ("p", "p"), ("b", "b"), ("t", "t"), ("d", "d"), ("k", "k"), ("g", "\u{261}"),
    ("c", "k"), ("q", "q"), ("f", "f"), ("v", "v"), ("s", "s"), ("z", "z"),
    ("h", "h"), ("m", "m"), ("n", "n"), ("l", "l"), ("r", "r"), ("w", "w"),
    ("y", "j"), ("j", "d\u{361}\u{292}"), ("x", "ks"),
    ("a", "a"), ("e", "e"), ("i", "i"), ("o", "o"), ("u", "u"),
];

pub const READING_PINYIN: &[(&str, &str)] = &[
    ("zh", "\u{288}\u{361}\u{282}"), ("ch", "\u{288}\u{361}\u{282}\u{2b0}"), ("sh", "\u{282}"), ("ng", "\u{14b}"), ("ts", "t\u{361}s"),
    ("th", "t\u{2b0}"), ("ph", "p\u{2b0}"), ("kh", "k\u{2b0}"), ("gh", "\u{263}"),
    ("sj", "\u{255}"), ("cs", "ks"),
    ("nn", "n"), ("ss", "s"), ("ll", "l"), ("rr", "\u{27b}"), ("tt", "t"), ("kk", "k"),
    ("pp", "p\u{2b0}"), ("bb", "p"), ("dd", "t"), ("gg", "k"), ("zz", "t\u{361}s"), ("ck", "k"),
    ("aa", "a"), ("ee", "e"), ("ii", "i"), ("oo", "o"), ("uu", "u"),
    ("b", "p"), ("p", "p\u{2b0}"), ("d", "t"), ("t", "t\u{2b0}"), ("g", "k"), ("k", "k\u{2b0}"),
    ("j", "t\u{361}\u{255}"), ("q", "t\u{361}\u{255}\u{2b0}"), ("x", "\u{255}"), ("z", "t\u{361}s"), ("c", "t\u{361}s\u{2b0}"), ("s", "s"),
    ("r", "\u{27b}"), ("h", "h"), ("f", "f"), ("m", "m"), ("n", "n"), ("l", "l"),
    ("w", "w"), ("v", "v"),
    ("a", "a"), ("e", "e"), ("i", "i"), ("o", "o"), ("u", "u"),
];

/// READINGS[name] (generic for an unknown name, as `READINGS[reading] || READINGS.generic`).
pub fn table(reading: &str) -> &'static [(&'static str, &'static str)] {
    if reading == "pinyin" { READING_PINYIN } else { READING_GENERIC }
}

/// `detectReading(stems)`.
pub fn detect_reading(stems: &[String]) -> Detection {
    let text = stems.join(" ");
    let b = text.as_bytes();
    let chars: Vec<char> = text.chars().collect();
    let mut score = 0.0;
    let mut hits: IndexMap<String, f64> = IndexMap::default();
    let mut bump = |label: &str, n: f64, weight: f64| { if n != 0.0 { hits.insert(label.into(), n); score += n * weight; } };
    // two-byte literals: non-overlapping, left to right
    let lit = |alts: &[&[u8]]| -> f64 {
        let mut n = 0.0; let mut p = 0;
        while p + 1 < b.len() {
            if alts.iter().any(|a| b[p] == a[0] && b[p + 1] == a[1]) { n += 1.0; p += 2; } else { p += 1; }
        }
        n
    };
    let zh = lit(&[b"zh"]);
    let q_not_u = (0..chars.len()).filter(|&i| chars[i] == 'q' && chars.get(i + 1) != Some(&'u')).count() as f64;
    let x_nonfinal = (0..chars.len()).filter(|&i| chars[i] == 'x' && chars.get(i + 1).map_or(false, |c| !js::is_js_space(*c))).count() as f64;
    let vseq = lit(&[b"ao", b"ou", b"ia", b"iu", b"uo"]);
    let word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let ng_final = (0..chars.len()).filter(|&i| chars[i] == 'n' && chars.get(i + 1) == Some(&'g') && !chars.get(i + 2).map_or(false, |c| word(*c))).count() as f64;
    let qu = lit(&[b"qu"]);
    let hell = lit(&[b"th", b"ph", b"gh"]);
    bump("zh", zh, 3.0);
    bump("q not before u", q_not_u, 3.0);
    bump("non-final x", x_nonfinal, 2.0);
    bump("ao/ou/ia/iu/uo", vseq, 0.3);
    bump("final -ng", ng_final, 1.0);
    bump("qu (Latinate)", -qu, 3.0);
    bump("th/ph/gh (Hellenic)", -hell, 2.0);
    let dense = score / jsmath::max(1.0, stems.len() as f64) >= 0.2;
    Detection { reading: if score >= 8.0 && dense { "pinyin".into() } else { "generic".into() }, score: Some(score), hits }
}

/// `readStem(stem, reading)`: the phonemes and the unread graphemes.
pub fn read_stem(stem: &str, reading: &str) -> (Vec<Ph>, Vec<String>) {
    let t = table(reading);
    let s = js::to16(stem);
    let vowel_letters = js::to16("aeiou\u{e4}\u{f6}\u{fc}");
    let graphs: Vec<(Vec<u16>, &str, &str)> = t.iter().map(|(g, i)| (js::to16(g), *g, *i)).collect();
    let mut out: Vec<Ph> = vec![];
    let mut unknown: Vec<String> = vec![];
    let mut i = 0;
    while i < s.len() {
        let mut hit: Option<(String, usize, String)> = None; // graph, its length, ipa
        if s[i] == b'y' as u16 {
            let vow = s.get(i + 1).map_or(false, |n| vowel_letters.contains(n));
            hit = Some(("y".into(), 1, if vow { "j".into() } else { "i".into() }));
        }
        if hit.is_none() {
            for (g16, g, ipa) in &graphs {
                if s.len() >= i + g16.len() && s[i..i + g16.len()] == g16[..] { hit = Some((g.to_string(), g16.len(), ipa.to_string())); break; }
            }
        }
        let Some((graph, glen, ipa)) = hit else { unknown.push(js::from16(&s[i..i + 1])); i += 1; continue };
        match parse_word(&ipa) {
            Ok(w) => out.extend(w.into_iter().map(Arc::new)),
            Err(_) => match from_ipa(&ipa) { Some(p) => out.push(Arc::new(p)), None => unknown.push(format!("{}\u{2192}{}?", graph, ipa)) },
        }
        i += glen;
    }
    (out, unknown)
}

// ---------------------------------------------------------------------------------------------------------------
// The profile
// ---------------------------------------------------------------------------------------------------------------

/// mineProfile's options.
#[derive(Clone, Debug, Default)]
pub struct ProfileOpts {
    /// `opts.reading` when truthy (skips detection).
    pub reading: Option<String>,
    pub diphthong_cutoff: Option<f64>,
}

/// `mineProfile(names, opts)`: two passes, the second knowing the diphthongs the first found.
pub fn mine_profile(names: &[String], opts: &ProfileOpts) -> Profile {
    let first = mine_pass(names, opts, &[]);
    let cutoff = opts.diphthong_cutoff.unwrap_or(3.0);
    let diphthongs: Vec<String> = first.vowel_sequences.iter().filter(|v| v.count >= cutoff).map(|v| v.key.clone()).collect();
    let mut second = mine_pass(names, opts, &diphthongs);
    second.passes = Some(2.0);
    second.detected_diphthongs = Some(diphthongs);
    second.vowel_sequences = first.vowel_sequences;
    second
}

fn bump(m: &mut IndexMap<String, f64>, k: &str) { *m.entry(k.to_string()).or_insert(0.0) += 1.0; }

fn mine_pass(names: &[String], opts: &ProfileOpts, diphthongs: &[String]) -> Profile {
    let mut seen: IndexSet<String> = IndexSet::default();
    for n in names { for s in stems_of(n) { seen.insert(s); } }
    let stems: Vec<String> = seen.into_iter().collect();
    let detection = match &opts.reading { Some(r) => Detection { reading: r.clone(), score: None, hits: IndexMap::default() }, None => detect_reading(&stems) };
    let reading = detection.reading.clone();
    let pt = PtView {
        has_onset: true, onset_max: Some(3.0), sonority_min_distance: Some(1.0), onset_licensed: Some(vec![]), forbidden: Some(vec![]),
        diphthongs: Some(diphthongs.to_vec()), has_coda: true, coda_max: Some(3.0), coda_allowed: None, coda_licensed: Some(vec![]),
        ..PtView::default()
    };
    let mut cons: IndexMap<String, (f64, f64, f64)> = IndexMap::default();
    let mut vows: IndexMap<String, f64> = IndexMap::default();
    let mut vseq: IndexMap<String, f64> = IndexMap::default();
    let mut clusters: IndexMap<String, f64> = IndexMap::default();
    let mut codas: IndexMap<String, f64> = IndexMap::default();
    let mut shapes: IndexMap<String, f64> = IndexMap::default();
    let mut unknown_g: IndexMap<String, f64> = IndexMap::default();
    let (mut syl_total, mut geminate_hits, mut word_final_coda, mut word_count) = (0.0, 0.0, 0.0, 0.0);
    let tally = |m: &mut IndexMap<String, (f64, f64, f64)>, ph: &Ph, coda: bool| {
        let e = m.entry(ph.ipa.clone()).or_insert((0.0, 0.0, 0.0));
        if coda { e.1 += 1.0 } else { e.0 += 1.0 }
        e.2 += 1.0;
    };
    for stem in &stems {
        let (phonemes, unknown) = read_stem(stem, &reading);
        for g in &unknown { bump(&mut unknown_g, g); }
        if phonemes.is_empty() { continue; }
        word_count += 1.0;
        let u = js::to16(stem);
        let term = |c: u16| c == 0x0a || c == 0x0d || c == 0x2028 || c == 0x2029;
        if (1..u.len()).any(|i| u[i] == u[i - 1] && !term(u[i])) { geminate_hits += 1.0; }
        let sylls = syllabify(&phonemes, &pt);
        syl_total += sylls.len() as f64;
        let ns = sylls.len();
        for (si, s) in sylls.iter().enumerate() {
            bump(&mut shapes, &shape_of(s));
            for ph in &s.onset { tally(&mut cons, ph, false); }
            for ph in &s.coda { tally(&mut cons, ph, true); bump(&mut codas, &ph.ipa); }
            for ph in &s.nucleus { bump(&mut vows, &ph.ipa); }
            if s.onset.len() > 1 { bump(&mut clusters, &s.onset.iter().map(|p| p.ipa.as_str()).collect::<String>()); }
            if si == ns - 1 && !s.coda.is_empty() { word_final_coda += 1.0; }
        }
        for i in 1..phonemes.len() {
            if phonemes[i].kind == PhType::V && phonemes[i - 1].kind == PhType::V {
                bump(&mut vseq, &format!("{}{}", phonemes[i - 1].ipa, phonemes[i].ipa));
            }
        }
    }
    let ctotal = cons.values().fold(0.0, |a, v| a + v.2);
    let mut consonants: Vec<ProfileConsonant> = cons.iter().map(|(ipa, v)| ProfileConsonant { ipa: ipa.clone(), onset: v.0, coda: v.1, total: v.2, freq: v.2 / jsmath::max(1.0, ctotal) }).collect();
    consonants.sort_by(|a, b| js::ord(b.total - a.total));
    let vtotal = vows.values().fold(0.0, |a, v| a + v);
    let mut vowels: Vec<ProfileVowel> = vows.iter().map(|(ipa, c)| ProfileVowel { ipa: ipa.clone(), count: *c, freq: c / jsmath::max(1.0, vtotal) }).collect();
    vowels.sort_by(|a, b| js::ord(b.count - a.count));

    let lead = |s: &str| s.bytes().take_while(|&c| c == b'C').count() as f64;
    let trail = |s: &str| s.bytes().rev().take_while(|&c| c == b'C').count() as f64;
    let all_c = |s: &str| !s.is_empty() && s.bytes().all(|c| c == b'C');
    let max_onset = shapes.keys().fold(1.0, |m, s| jsmath::max(m, lead(s)));
    let max_coda = shapes.keys().fold(0.0, |m, s| jsmath::max(m, trail(s) - if all_c(s) { s.len() as f64 } else { 0.0 }));

    Profile {
        source: Source { names: names.len() as f64, stems: stems.len() as f64, words: word_count },
        reading,
        detection,
        consonants,
        vowels,
        vowel_sequences: sorted_entries(&vseq),
        onset_clusters: sorted_entries(&clusters),
        codas: sorted_entries(&codas),
        syllable_shapes: sorted_entries(&shapes),
        syllable_template: template(max_onset, max_coda),
        max_onset,
        max_coda: jsmath::max(0.0, max_coda),
        mean_syllables_per_word: if word_count != 0.0 { syl_total / word_count } else { 0.0 },
        closed_word_rate: if word_count != 0.0 { word_final_coda / word_count } else { 0.0 },
        written_geminates: geminate_hits,
        unknown_graphemes: sorted_entries(&unknown_g),
        passes: None,
        detected_diphthongs: None,
        rest: Rest::new(),
    }
}

fn sorted_entries(m: &IndexMap<String, f64>) -> Vec<KeyCount> {
    let mut v: Vec<KeyCount> = m.iter().map(|(k, c)| KeyCount { key: k.clone(), count: *c }).collect();
    v.sort_by(|a, b| js::ord(b.count - a.count));
    v
}

fn template(max_onset: f64, max_coda: f64) -> String {
    "(C)".repeat(jsmath::max(0.0, max_onset - 1.0) as usize) + "V" + &"(C)".repeat(jsmath::max(0.0, max_coda) as usize)
}

/// `formatProfile(p, {limit})` (JS default limit 24).
pub fn format_profile(p: &Profile, limit: usize) -> String {
    let n = js::num_to_string;
    let kc = |v: &[KeyCount], k: usize| v.iter().take(k).map(|x| format!("{}\u{d7}{}", x.key, n(x.count))).collect::<Vec<_>>().join("  ");
    let or = |s: String, d: &str| if s.is_empty() { d.to_string() } else { s };
    let mut l: Vec<String> = vec![];
    l.push(format!("Corpus: {} names \u{2192} {} distinct stems ({} readable)", n(p.source.names), n(p.source.stems), n(p.source.words)));
    let det = match p.detection.score {
        Some(s) => format!("  (score {}; {})", n(s), p.detection.hits.iter().map(|(k, v)| format!("{}\u{d7}{}", k, n(*v))).collect::<Vec<_>>().join(", ")),
        None => String::new(),
    };
    l.push(format!("Transcription read as: {}{}", p.reading, det));
    l.push(String::new());
    l.push(format!("Consonants ({}), by frequency \u{2014} onset/coda counts:", p.consonants.len()));
    l.push(format!("  {}", p.consonants.iter().take(limit).map(|c| format!("{}({}/{})", c.ipa, n(c.onset), n(c.coda))).collect::<Vec<_>>().join("  ")));
    l.push(String::new());
    l.push(format!("Vowels ({}):", p.vowels.len()));
    l.push(format!("  {}", p.vowels.iter().map(|v| format!("{}\u{d7}{}", v.ipa, n(v.count))).collect::<Vec<_>>().join("  ")));
    l.push(String::new());
    l.push(format!("Vowel sequences: {}", or(kc(&p.vowel_sequences, 14), "(none)")));
    l.push(format!("Attested codas:  {}", or(kc(&p.codas, 14), "(none \u{2014} fully open syllables)")));
    l.push(format!("Onset clusters:  {}", or(kc(&p.onset_clusters, 12), "(none \u{2014} simple onsets only)")));
    l.push(String::new());
    l.push(format!("Syllable shapes: {}", p.syllable_shapes.iter().take(10).map(|s| format!("{}\u{d7}{}", if s.key.is_empty() { "V" } else { &s.key }, n(s.count))).collect::<Vec<_>>().join("  ")));
    l.push(format!("Template: {}   max onset {}, max coda {}", p.syllable_template, n(p.max_onset), n(p.max_coda)));
    l.push(format!("Mean {} syllables/word; {}% of words end in a consonant", js::to_fixed(p.mean_syllables_per_word, 2), js::to_fixed(p.closed_word_rate * 100.0, 0)));
    if p.written_geminates != 0.0 { l.push(format!("Doubled letters in {} stems \u{2014} possible length/gemination contrast", n(p.written_geminates))); }
    if !p.unknown_graphemes.is_empty() { l.push(format!("Unread graphemes: {}", p.unknown_graphemes.iter().map(|u| format!("{}\u{d7}{}", u.key, n(u.count))).collect::<Vec<_>>().join(" "))); }
    l.join("\n")
}
