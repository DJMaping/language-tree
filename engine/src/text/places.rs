//! js/engine/text/places.js: canon place names read in a language (by its own spelling, a letter it never writes
//! heard as its nearest sound), and which language a name looks like (letter and sound trigrams, bits per symbol).
use crate::contact::nearest;
use crate::features::{from_ipa, parse_word};
use crate::js::{self, JsStr};
use crate::jsmath;
use crate::phonology::phonotactics::{syllabify, PtView};
use crate::types::{truthy, Inventory, Ph, PhType};
use crate::unicode;
use crate::fx::IndexMap;
use serde_json::{json, Map, Value};
use std::sync::Arc;

/// `STATE_ALIAS`: sheet name -> atlas name.
pub const STATE_ALIAS: &[(&str, &str)] = &[("Praesy", "Praesyu"), ("Yihnurga", "Yihnurda")];

/// `ENGLISH`: the English words in canon names and the meanings they are put into.
pub const ENGLISH: &[(&str, &[&str])] = &[
    ("new", &["new"]), ("old", &["old"]), ("port", &["harbour", "port"]), ("fort", &["fortress", "fort", "castle"]),
    ("saint", &["holy"]), ("st", &["holy"]), ("east", &["east"]), ("west", &["west"]), ("north", &["north"]), ("south", &["south"]),
    ("upper", &["upper", "above", "up"]), ("lower", &["lower", "below", "down"]), ("lake", &["lake"]), ("mount", &["mountain"]),
    ("cape", &["cape"]), ("bay", &["bay"]), ("city", &["city", "town"]), ("island", &["island"]), ("islands", &["island"]),
    ("the", &[]), ("of", &[]),
];
const ADJECTIVES: &[&str] = &["new", "old", "saint", "st", "east", "west", "north", "south", "upper", "lower"];

fn english(key: &str) -> Option<&'static [&'static str]> { ENGLISH.iter().find(|(k, _)| *k == key).map(|x| x.1) }

/// `ENGLISH` and `STATE_ALIAS` as the JS objects.
pub fn tables_value() -> Value {
    json!({
        "STATE_ALIAS": Value::Object(STATE_ALIAS.iter().map(|(k, v)| (k.to_string(), json!(v))).collect()),
        "ENGLISH": Value::Object(ENGLISH.iter().map(|(k, v)| (k.to_string(), json!(v))).collect()),
    })
}

/// `plain(s)`: lower case, accents off (NFD, U+0300-036F dropped).
pub fn plain(s: &str) -> String {
    unicode::nfd(s).chars().filter(|c| !('\u{300}'..='\u{36f}').contains(c)).collect::<String>().to_lowercase()
}

fn is_line_terminator(c: char) -> bool { matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}') }

/// `nameWords(name)`: a parenthetical note dropped, split at spaces and hyphens, only words with a letter.
pub fn name_words(name: &str) -> Vec<String> {
    // replace(/\(.*?\)/g, ' ')
    let cs: Vec<char> = name.chars().collect();
    let mut s = String::new();
    let mut i = 0;
    while i < cs.len() {
        if cs[i] == '(' {
            let mut j = i + 1;
            while j < cs.len() && cs[j] != ')' && !is_line_terminator(cs[j]) { j += 1; }
            if j < cs.len() && cs[j] == ')' { s.push(' '); i = j + 1; continue; }
        }
        s.push(cs[i]);
        i += 1;
    }
    s.split(|c: char| js::is_js_space(c) || c == '-' || c == '–').map(|w| js::trim(w).to_string()).filter(|w| w.chars().any(unicode::is_letter)).collect()
}

/// `readerJson(state)`: what the build keeps of a language to read names with.
#[derive(Clone, Debug)]
pub struct ReaderJson { pub letters: Vec<(String, String)>, pub sounds: Vec<String>, pub pt: Option<Value>, pub adjective: Value }

impl ReaderJson {
    pub fn to_value(&self) -> Value {
        let mut m = Map::new();
        m.insert("letters".into(), Value::Array(self.letters.iter().map(|(l, i)| json!([l, i])).collect()));
        m.insert("sounds".into(), json!(self.sounds));
        if let Some(pt) = &self.pt { m.insert("pt".into(), pt.clone()); }
        m.insert("adjective".into(), self.adjective.clone());
        Value::Object(m)
    }
    pub fn from_value(v: &Value) -> ReaderJson {
        ReaderJson {
            letters: v.get("letters").and_then(|l| l.as_array()).map(|a| a.iter().map(|p| (p[0].js_str(), p[1].js_str())).collect()).unwrap_or_default(),
            sounds: v.get("sounds").and_then(|l| l.as_array()).map(|a| a.iter().map(|x| x.js_str()).collect()).unwrap_or_default(),
            pt: v.get("pt").cloned(),
            adjective: v.get("adjective").cloned().unwrap_or(Value::Null),
        }
    }
}

/// A romanisation's `map` (ipa -> letters) from its JSON: `[[ipa, letters], ...]` (a Map) or an object.
fn rom_map(rom: &Value) -> IndexMap<String, Value> {
    match rom.get("map") {
        Some(Value::Array(a)) => a.iter().filter_map(|p| Some((p.get(0)?.js_str(), p.get(1).cloned().unwrap_or(Value::Null)))).collect(),
        Some(Value::Object(o)) => o.iter().map(|(k, v)| (k.clone(), v.clone())).collect(),
        _ => IndexMap::default(),
    }
}

/// `readerJson(state)` from the pieces it reads: the romanisations (`phonemicRomanisation || romanisation`), the
/// inventory, the phonotactics as the JS object, and the syntax's `adjective` (None: no syntax).
pub fn reader_json(romanisation: &Value, phonemic: &Value, inventory: &Inventory, phonotactics: Option<&Value>, adjective: Option<&Value>) -> ReaderJson {
    let rom = if truthy(Some(phonemic)) { phonemic } else { romanisation };
    let map = rom_map(rom);
    let sounds: Vec<&Ph> = inventory.consonants.iter().chain(inventory.vowels.iter()).collect();
    let plainness = |ph: &Ph| -> f64 {
        match &ph.f {
            crate::types::Features::V(f) => (if f.tone.map_or(false, |t| t != 0.0 && !t.is_nan()) { 2.0 } else { 0.0 }) + (if f.long { 1.0 } else { 0.0 }) + (if f.nasal { 1.0 } else { 0.0 }),
            crate::types::Features::C(f) => (if f.long { 1.0 } else { 0.0 }) + (if f.aspirated || f.glottalised { 1.0 } else { 0.0 }),
        }
    };
    let mut sorted = sounds.clone();
    sorted.sort_by(|a, b| js::ord(plainness(a) - plainness(b)));
    let mut by_letters: IndexMap<String, String> = IndexMap::default();
    for ph in sorted {
        let Some(letters) = map.get(&ph.ipa).filter(|l| truthy(Some(l))) else { continue };
        let key = unicode::nfc(&letters.js_str()).to_lowercase();
        if !by_letters.contains_key(&key) { by_letters.insert(key, ph.ipa.clone()); }
    }
    ReaderJson {
        letters: by_letters.into_iter().collect(),
        sounds: sounds.iter().map(|ph| ph.ipa.clone()).collect(),
        pt: phonotactics.cloned(),
        adjective: adjective.cloned().filter(|a| !a.is_null()).unwrap_or(Value::Null),
    }
}

/// `readerFrom(json)`: the spelling longest first, the sounds as phonemes.
pub struct Reader {
    pub letters: IndexMap<String, String>,
    pub longest: usize,
    pub by_ipa: IndexMap<String, Ph>,
    pub inventory: Inventory,
    /// `json.pt` (None: absent).
    pub pt: Option<Value>,
    pub adjective: Value,
}

fn first_ph(ipa: &str) -> Option<Ph> { parse_word(ipa).ok().and_then(|v| v.into_iter().next()).map(Arc::new) }

pub fn reader_from(json: &ReaderJson) -> Reader {
    let sounds: Vec<Ph> = json.sounds.iter().filter_map(|ipa| first_ph(ipa)).collect();
    let mut letters = IndexMap::default();
    for (l, i) in &json.letters { letters.insert(l.clone(), i.clone()); }
    let longest = json.letters.iter().map(|(l, _)| l.chars().count()).fold(1, usize::max);
    let mut by_ipa = IndexMap::default();
    for ph in &sounds { by_ipa.insert(ph.ipa.clone(), ph.clone()); }
    let inventory = Inventory {
        consonants: sounds.iter().filter(|p| p.kind == PhType::C).cloned().collect(),
        vowels: sounds.iter().filter(|p| p.kind == PhType::V).cloned().collect(),
        counts: None, rest: Default::default(),
    };
    Reader { letters, longest, by_ipa, inventory, pt: json.pt.clone(), adjective: json.adjective.clone() }
}

/// `LATIN`: the common Latin values, longest first.
const LATIN: &[(&str, &str)] = &[("tch", "t͡ʃ"), ("sch", "ʃ"), ("sh", "ʃ"), ("ch", "t͡ʃ"), ("zh", "ʒ"), ("th", "θ"), ("dh", "ð"), ("kh", "x"), ("gh", "ɣ"),
    ("ng", "ŋ"), ("ny", "ɲ"), ("nj", "ɲ"), ("ph", "f"), ("ts", "t͡s"), ("tz", "t͡s"), ("dz", "d͡z"), ("dj", "d͡ʒ"), ("qu", "kw"), ("ck", "k"),
    ("a", "a"), ("b", "b"), ("c", "k"), ("d", "d"), ("e", "e"), ("f", "f"), ("g", "ɡ"), ("h", "h"), ("i", "i"), ("j", "d͡ʒ"), ("k", "k"),
    ("l", "l"), ("m", "m"), ("n", "n"), ("o", "o"), ("p", "p"), ("q", "q"), ("r", "r"), ("s", "s"), ("t", "t"), ("u", "u"), ("v", "v"),
    ("w", "w"), ("x", "x"), ("z", "z"), ("ø", "ø"), ("æ", "æ"), ("œ", "œ"), ("ð", "ð"), ("þ", "θ"), ("ß", "s"), ("ł", "w"), ("'", "ʔ")];
fn is_vowel_letter(s: &str) -> bool { s.chars().any(|c| "aeiouyøæœ".contains(c)) }
const ONE_SOUND: &[&str] = &["sh", "ch", "zh", "th", "dh", "kh", "gh", "ph"];

/// `latinSounds(chunk, next, reader)`.
fn latin_sounds(chunk: &str, next: Option<&str>, reader: &Reader) -> Vec<Ph> {
    let mut ipa = LATIN.iter().find(|(l, _)| *l == chunk).map(|x| x.1);
    if chunk == "y" { ipa = Some(if next.map_or(false, |n| !n.is_empty() && is_vowel_letter(n)) { "j" } else { "i" }); }
    let Some(ipa) = ipa else { return vec![] };
    let segs: Vec<Ph> = match parse_word(ipa) { Ok(v) => v.into_iter().map(Arc::new).collect(), Err(_) => from_ipa(ipa).into_iter().map(Arc::new).collect() };
    segs.iter().map(|ph| reader.by_ipa.get(&ph.ipa).cloned().unwrap_or_else(|| nearest(ph, &reader.inventory))).collect()
}

fn join(cs: &[char], a: usize, b: usize) -> String { let b = b.min(cs.len()); if a >= b { String::new() } else { cs[a..b].iter().collect() } }

/// `readWord(word, reader)`: its sounds, and the letters the language does not write.
pub fn read_word(word: &str, reader: &Reader) -> (Vec<Ph>, Vec<String>) {
    let nfc = unicode::nfc(word).to_lowercase();
    let flat = plain(word);
    let chars: Vec<char> = nfc.chars().collect();
    let flat_chars: Vec<char> = flat.chars().collect();
    let mut out: Vec<Ph> = vec![];
    let mut foreign: Vec<String> = vec![];
    let same = chars.len() == flat_chars.len();
    let src = if same { &chars } else { &flat_chars };
    let mut i = 0usize;
    while i < src.len() {
        let mut hit: Option<(usize, Option<Ph>)> = None;
        let pair = join(&flat_chars, i, i + 2);
        let one_sound = ONE_SOUND.contains(&pair.as_str()) && !reader.letters.contains_key(&pair);
        if !one_sound {
            let mut n = reader.longest.min(src.len() - i);
            while n >= 1 && hit.is_none() {
                let chunk = join(src, i, i + n);
                let flat_chunk = if same { join(&flat_chars, i, i + n) } else { chunk.clone() };
                if let Some(ipa) = reader.letters.get(&chunk).or_else(|| reader.letters.get(&flat_chunk)) {
                    let ph = reader.by_ipa.get(ipa).cloned().or_else(|| first_ph(ipa));
                    hit = Some((n, ph));
                }
                n -= 1;
            }
        }
        let at = |k: isize| -> String { if k < 0 || k as usize >= src.len() { String::new() } else { src[k as usize].to_string() } };
        let lone = matches!(&hit, Some((1, Some(ph))) if src[i] == 'y' && ph.kind == PhType::C)
            && !is_vowel_letter(&at(i as isize + 1)) && !is_vowel_letter(&at(i as isize - 1));
        if let Some((n, Some(ph))) = &hit {
            if !lone { out.push(ph.clone()); i += n; continue; }
        }
        let fl = &flat_chars;
        let mut n = 3usize;
        while n > 1 && !LATIN.iter().any(|(l, _)| *l == join(fl, i, i + n)) { n -= 1; }
        let chunk = join(fl, i, i + n);
        if !chunk.chars().any(|c| unicode::is_letter(c) || c == '\'') { i += n; continue; }
        if n == 1 && i > 0 && fl.get(i - 1).map(|c| c.to_string()) == Some(chunk.clone()) && !out.is_empty() { i += 1; continue; }
        let next = fl.get(i + n).map(|c| c.to_string());
        let segs = latin_sounds(&chunk, next.as_deref(), reader);
        if !segs.is_empty() { out.extend(segs); foreign.push(join(src, i, i + n)); }
        i += n;
    }
    (out, foreign)
}

/// One part of a read name: a word read, or an English word put into the language's own.
#[derive(Clone, Debug)]
pub struct Part { pub text: String, pub form: Vec<Ph>, pub foreign: Vec<String>, pub translated: Option<String>, pub adjective: Option<bool> }

impl Part {
    pub fn to_value(&self) -> Value {
        let mut m = Map::new();
        m.insert("text".into(), json!(self.text));
        m.insert("form".into(), serde_json::to_value(&self.form).unwrap());
        m.insert("foreign".into(), json!(self.foreign));
        if let Some(t) = &self.translated { m.insert("translated".into(), json!(t)); }
        if let Some(a) = self.adjective { m.insert("adjective".into(), json!(a)); }
        Value::Object(m)
    }
}

/// `readName`'s result.
pub struct ReadName { pub parts: Vec<Part>, pub ipa: String, pub foreign: Vec<String> }
impl ReadName {
    pub fn to_value(&self) -> Value {
        json!({"parts": self.parts.iter().map(|p| p.to_value()).collect::<Vec<_>>(), "ipa": self.ipa, "foreign": self.foreign})
    }
}

/// `readName(name, reader, wordFor)`: each word read, an English word put into the language's own word for it
/// (`word_for(gloss)`: a phoneme array, or None), set after the noun where the language puts adjectives after.
pub fn read_name(name: &str, reader: &Reader, word_for: Option<&dyn Fn(&str) -> Option<Vec<Ph>>>) -> ReadName {
    let words = name_words(name);
    let mut parts: Vec<Part> = vec![];
    for w in &words {
        let key: String = plain(w).chars().filter(|c| c.is_ascii_lowercase()).collect();
        if let Some(glosses) = english(&key).filter(|_| words.len() > 1) {
            if glosses.is_empty() { continue; }
            let form = word_for.and_then(|wf| { let all: Vec<Option<Vec<Ph>>> = glosses.iter().map(|g| wf(g)).collect(); all.into_iter().flatten().next() });
            if let Some(form) = form {
                parts.push(Part { text: w.clone(), form, foreign: vec![], translated: Some(glosses[0].to_string()), adjective: Some(ADJECTIVES.contains(&key.as_str())) });
                continue;
            }
        }
        let (form, foreign) = read_word(w, reader);
        parts.push(Part { text: w.clone(), form, foreign, translated: None, adjective: None });
    }
    if reader.adjective.as_str() == Some("NAdj") && !parts.is_empty() {
        let adj = |p: &Part| p.adjective == Some(true);
        let mut i = 0;
        while i + 1 < parts.len() {
            if adj(&parts[i]) && !adj(&parts[i + 1]) { parts.swap(i, i + 1); i += 1; }
            i += 1;
        }
    }
    let ipa = parts.iter().map(|p| p.form.iter().map(|ph| ph.ipa.as_str()).collect::<String>()).collect::<Vec<_>>().join(" ");
    let foreign = parts.iter().flat_map(|p| p.foreign.iter().cloned()).collect();
    ReadName { parts, ipa, foreign }
}

/// `syllableBreaks(parts, reader, syllabify)`: syllables of a read name that break the language's own rules.
pub fn syllable_breaks(parts: &[Part], reader: &Reader) -> f64 {
    let lim = |k: &str| -> f64 {
        match reader.pt.as_ref().and_then(|p| p.get(k)).and_then(|o| o.get("max")) { None | Some(Value::Null) => 9.0, Some(v) => v.as_f64().unwrap_or(f64::NAN) }
    };
    let (omax, cmax) = (lim("onset"), lim("coda"));
    // syllabify(form, pt): an absent pt is the default; a null one throws (the part is skipped)
    let pt = match &reader.pt { None => Some(PtView::default_pt()), Some(Value::Null) => None, Some(v) => Some(PtView::from_value(v)) };
    let mut n = 0.0;
    for p in parts {
        if p.translated.as_ref().map_or(false, |t| !t.is_empty()) || p.form.is_empty() { continue; }
        let Some(pt) = &pt else { continue };
        for s in syllabify(&p.form, pt) {
            if (s.onset.len() as f64) > omax || (s.coda.len() as f64) > cmax { n += 1.0; }
        }
    }
    n
}

// ---------------------------------------------------------------------------------------------------------------
// Trigram models
// ---------------------------------------------------------------------------------------------------------------

const SEP: char = '\u{1}';

/// `ngramModel(seqs)`: counts of trigrams, bigrams, single symbols and their contexts; `own` the held-out words'
/// bits (soundModel).
#[derive(Clone, Debug, Default)]
pub struct Model {
    pub tri: IndexMap<String, f64>,
    pub bi: IndexMap<String, f64>,
    pub uni: IndexMap<String, f64>,
    pub ctx2: IndexMap<String, f64>,
    pub ctx1: IndexMap<String, f64>,
    pub total: f64,
    pub own: Option<Vec<f64>>,
}

fn add(m: &mut IndexMap<String, f64>, k: String) { *m.entry(k).or_insert(0.0) += 1.0; }
fn k2(a: &str, b: &str) -> String { format!("{}{}{}", a, SEP, b) }
fn k3(a: &str, b: &str, c: &str) -> String { format!("{}{}{}{}{}", a, SEP, b, SEP, c) }
fn framed(seq: &[String]) -> Vec<&str> {
    let mut cs: Vec<&str> = vec!["^", "^"];
    cs.extend(seq.iter().map(|s| s.as_str()));
    cs.push("$");
    cs
}

pub fn ngram_model(seqs: &[Vec<String>]) -> Model {
    let mut m = Model::default();
    for seq in seqs {
        if seq.is_empty() { continue; }
        let cs = framed(seq);
        for i in 2..cs.len() {
            add(&mut m.tri, k3(cs[i - 2], cs[i - 1], cs[i]));
            add(&mut m.ctx2, k2(cs[i - 2], cs[i - 1]));
            add(&mut m.bi, k2(cs[i - 1], cs[i]));
            add(&mut m.ctx1, cs[i - 1].to_string());
            add(&mut m.uni, cs[i].to_string());
            m.total += 1.0;
        }
    }
    m
}

/// `x || Infinity` for a count.
fn or_inf(x: Option<&f64>) -> f64 { match x { Some(v) if *v != 0.0 && !v.is_nan() => *v, _ => f64::INFINITY } }
fn or0(x: Option<&f64>) -> f64 { match x { Some(v) if !v.is_nan() => *v, _ => 0.0 } }

/// `ngramBits(model, seqs, floor)`: bits per symbol (None for no symbols).
pub fn ngram_bits(model: &Model, seqs: &[Vec<String>], floor: f64) -> Option<f64> {
    let (l3, l2, l1, l0) = (0.6, 0.25, 0.12, 0.03);
    let (mut bits, mut n) = (0.0, 0.0);
    for seq in seqs {
        if seq.is_empty() { continue; }
        let cs = framed(seq);
        for i in 2..cs.len() {
            let (a, b, c) = (cs[i - 2], cs[i - 1], cs[i]);
            let p3 = or0(model.tri.get(&k3(a, b, c))) / or_inf(model.ctx2.get(&k2(a, b)));
            let p2 = or0(model.bi.get(&k2(b, c))) / or_inf(model.ctx1.get(b));
            let p1 = or0(model.uni.get(c)) / (if model.total != 0.0 && !model.total.is_nan() { model.total } else { f64::INFINITY });
            bits -= jsmath::log2(l3 * p3 + l2 * p2 + l1 * p1 + l0 * floor);
            n += 1.0;
        }
    }
    if n != 0.0 { Some(bits / n) } else { None }
}

pub const FLOOR: f64 = 1.0 / 40.0;

/// `lettersOf(w)`: accents off, only letters and apostrophes, as code points.
pub fn letters_of(w: &str) -> Vec<String> { plain(w).chars().filter(|c| unicode::is_letter(*c) || *c == '\'').map(|c| c.to_string()).collect() }

/// `trigramModel(spellings)`.
pub fn trigram_model(spellings: &[String]) -> Model {
    let seqs: Vec<Vec<String>> = spellings.iter().flat_map(|s| s.split(|c: char| js::is_js_space(c) || c == '-').map(|x| x.to_string()).collect::<Vec<_>>())
        .map(|w| letters_of(&w)).filter(|cs| cs.len() > 1).collect();
    ngram_model(&seqs)
}

fn not_english(words: &[String]) -> Vec<&String> {
    words.iter().filter(|w| { let k: String = plain(w).chars().filter(|c| c.is_ascii_lowercase()).collect(); !(english(&k).is_some() && words.len() > 1) }).collect()
}

/// `bitsPerLetter(model, name)`.
pub fn bits_per_letter(model: &Model, name: &str) -> Option<f64> {
    let words = name_words(name);
    let seqs: Vec<Vec<String>> = not_english(&words).into_iter().map(|w| letters_of(w)).collect();
    ngram_bits(model, &seqs, FLOOR)
}

/// `soundModel(forms)`: sound trigrams, every seventh word held out and its bits kept, sorted (`own`).
pub fn sound_model(forms: &[Vec<Ph>]) -> Model {
    let seqs: Vec<Vec<String>> = forms.iter().map(|f| f.iter().map(|ph| ph.ipa.clone()).collect::<Vec<_>>()).filter(|x| !x.is_empty()).collect();
    let train: Vec<Vec<String>> = seqs.iter().enumerate().filter(|(i, _)| i % 7 != 0).map(|(_, s)| s.clone()).collect();
    let mut model = ngram_model(&train);
    let mut own: Vec<f64> = seqs.iter().enumerate().filter(|(i, _)| i % 7 == 0).map(|(_, sq)| ngram_bits(&model, std::slice::from_ref(sq), FLOOR).unwrap_or(f64::NAN)).collect();
    own.sort_by(|a, b| js::ord(a - b));
    model.own = Some(own);
    model
}

/// `typicality(model, parts)`: `(bits, share)`, None where nothing was read or the model has no own words.
pub fn typicality(model: &Model, parts: &[Part]) -> Option<(f64, f64)> {
    let seqs: Vec<Vec<String>> = parts.iter().filter(|p| !p.translated.as_ref().map_or(false, |t| !t.is_empty()) && !p.form.is_empty())
        .map(|p| p.form.iter().map(|ph| ph.ipa.clone()).collect()).collect();
    let bits = ngram_bits(model, &seqs, FLOOR)?;
    let own = model.own.as_ref().filter(|o| !o.is_empty())?;
    let (mut lo, mut hi) = (0usize, own.len());
    while lo < hi { let mid = (lo + hi) >> 1; if own[mid] <= bits { lo = mid + 1; } else { hi = mid; } }
    Some((bits, (own.len() - lo) as f64 / own.len() as f64))
}

/// An insertion-ordered map written as a JS object (array-index keys first).
fn as_object(m: &IndexMap<String, f64>) -> Value {
    let keys = js::object_key_order(m.keys().map(|k| k.as_str()));
    Value::Object(keys.into_iter().map(|k| (k.to_string(), json!(m[k]))).collect())
}

/// `pairsJson(model)`: `{b, u, t}`.
pub fn pairs_json(model: &Model) -> Value {
    let mut b: IndexMap<String, f64> = IndexMap::default();
    for (k, v) in &model.bi { b.insert(k.replacen(SEP, "", 1), *v); }
    json!({"b": as_object(&b), "u": as_object(&model.uni), "t": model.total})
}

/// A JS value as a number for `x || 0` / `x || Infinity`.
fn vnum(v: Option<&Value>) -> Option<f64> { v.and_then(|x| x.as_f64()) }

/// `pairBits(pairs, name)` on `pairsJson`'s JSON (its `ctx` used where it has one).
pub fn pair_bits(pairs: &Value, name: &str) -> Option<f64> {
    let words = name_words(name);
    let words = not_english(&words);
    let ctx: Value = if truthy(pairs.get("ctx")) { pairs["ctx"].clone() } else {
        let mut m: IndexMap<String, f64> = IndexMap::default();
        if let Some(b) = pairs.get("b").and_then(|b| b.as_object()) {
            for k in js::object_key_order(b.keys().map(|k| k.as_str())) {
                let a = k.chars().next().map(|c| c.to_string()).unwrap_or_else(|| "undefined".into());
                let e = m.entry(a).or_insert(0.0);
                *e += b[k].as_f64().unwrap_or(f64::NAN);
            }
        }
        as_object(&m)
    };
    let get = |o: Option<&Value>, k: &str| vnum(o.and_then(|o| o.get(k)));
    let t = match vnum(pairs.get("t")) { Some(x) if x != 0.0 && !x.is_nan() => x, _ => f64::INFINITY };
    let (mut bits, mut n) = (0.0, 0.0);
    for w in words {
        let mut cs: Vec<String> = vec!["^".into()];
        cs.extend(letters_of(w));
        cs.push("$".into());
        for i in 1..cs.len() {
            let p2 = or0(get(pairs.get("b"), &format!("{}{}", cs[i - 1], cs[i])).as_ref()) / or_inf(get(Some(&ctx), &cs[i - 1]).as_ref());
            let p1 = or0(get(pairs.get("u"), &cs[i]).as_ref()) / t;
            bits -= jsmath::log2(0.7 * p2 + 0.25 * p1 + 0.05 / 40.0);
            n += 1.0;
        }
    }
    if n != 0.0 { Some(bits / n) } else { None }
}

fn pairs_of(m: &IndexMap<String, f64>) -> Value { Value::Array(m.iter().map(|(k, v)| json!([k, v])).collect()) }

/// `modelToJson(model)`.
pub fn model_to_json(model: &Model) -> Value {
    let mut m = Map::new();
    m.insert("tri".into(), pairs_of(&model.tri));
    m.insert("bi".into(), pairs_of(&model.bi));
    m.insert("uni".into(), pairs_of(&model.uni));
    m.insert("total".into(), json!(model.total));
    if let Some(own) = &model.own { m.insert("own".into(), json!(own)); }
    Value::Object(m)
}

/// The whole model as JSON (its contexts too), for the parity.
pub fn model_value(model: &Model) -> Value {
    let mut m = Map::new();
    m.insert("tri".into(), pairs_of(&model.tri));
    m.insert("bi".into(), pairs_of(&model.bi));
    m.insert("uni".into(), pairs_of(&model.uni));
    m.insert("ctx2".into(), pairs_of(&model.ctx2));
    m.insert("ctx1".into(), pairs_of(&model.ctx1));
    m.insert("total".into(), json!(model.total));
    if let Some(own) = &model.own { m.insert("own".into(), json!(own)); }
    Value::Object(m)
}

fn map_of(v: Option<&Value>) -> IndexMap<String, f64> {
    let mut m = IndexMap::default();
    if let Some(a) = v.and_then(|x| x.as_array()) { for p in a { m.insert(p[0].js_str(), p[1].as_f64().unwrap_or(f64::NAN)); } }
    m
}

/// `modelFromJson(j)`: the contexts counted again.
pub fn model_from_json(j: &Value) -> Model {
    let (tri, bi, uni) = (map_of(j.get("tri")), map_of(j.get("bi")), map_of(j.get("uni")));
    let mut ctx2: IndexMap<String, f64> = IndexMap::default();
    let mut ctx1: IndexMap<String, f64> = IndexMap::default();
    for (k, v) in &tri {
        let c = match k.rfind(SEP) { Some(i) => k[..i].to_string(), None => js::slice16(k, 0, Some(-1)) };
        *ctx2.entry(c).or_insert(0.0) += v;
    }
    for (k, v) in &bi {
        let c = match k.find(SEP) { Some(i) => k[..i].to_string(), None => js::slice16(k, 0, Some(-1)) };
        *ctx1.entry(c).or_insert(0.0) += v;
    }
    let own = j.get("own").filter(|o| truthy(Some(o))).map(|o| o.as_array().map(|a| a.iter().map(|x| x.as_f64().unwrap_or(f64::NAN)).collect()).unwrap_or_default());
    Model { tri, bi, uni, ctx2, ctx1, total: j.get("total").and_then(|t| t.as_f64()).unwrap_or(f64::NAN), own }
}

/// `wordsWithNames(state, words)` with the state's reader made: each proper name read in the language's sounds.
/// `words` are translate.js word objects.
pub fn words_with_names(reader: &Reader, words: &[Value]) -> Vec<Value> {
    if !words.iter().any(|w| truthy(w.get("proper"))) { return words.to_vec(); }
    words.iter().flat_map(|w| {
        if truthy(w.get("proper")) {
            let spelling = w.get("spelling").map_or("undefined".to_string(), |s| s.js_str());
            read_name(&spelling, reader, None).parts.into_iter().filter(|p| !p.form.is_empty()).map(|p| {
                let mut o = w.as_object().cloned().unwrap_or_default();
                o.insert("form".into(), serde_json::to_value(&p.form).unwrap());
                Value::Object(o)
            }).collect::<Vec<_>>()
        } else { vec![w.clone()] }
    }).collect()
}
