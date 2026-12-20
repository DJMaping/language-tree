//! js/engine/features.js: the distinctive-feature system (phonemes as feature bundles, their IPA, matching,
//! feature deltas). Ported line for line; the JS is the reference.
use crate::js::{self, str_to_num};
use crate::jsmath;
use crate::types::{ConsF, Features, Ph, PhType, Phoneme, VowF};
use serde_json::{Map, Value};
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

pub const PLACES: [&str; 13] = [
    "bilabial", "labiodental", "dental", "alveolar", "postalveolar", "retroflex", "alveolopalatal", "palatal", "velar",
    "labiovelar", "uvular", "pharyngeal", "glottal",
];
pub const MANNERS: [&str; 7] = ["stop", "affricate", "fricative", "nasal", "trill", "tap", "approximant"];

/// SONORITY[k] (`?? 1` for an unknown manner is the caller's).
pub fn sonority(k: &str) -> Option<f64> {
    Some(match k {
        "stop" => 1.0, "affricate" => 2.0, "fricative" => 3.0, "nasal" => 4.0, "trill" | "tap" => 5.0,
        "lateral" => 6.0, "approximant" => 7.0, "vowel" => 10.0, _ => return None,
    })
}

type Row = &'static [(&'static str, [Option<&'static str>; 2])];

/// C_TABLE: place -> manner -> [voiceless, voiced], in the JS object's key order.
const C_TABLE: &[(&str, Row)] = &[
    ("bilabial", &[("stop", [Some("p"), Some("b")]), ("affricate", [Some("p͡ɸ"), Some("b͡β")]), ("fricative", [Some("ɸ"), Some("β")]), ("nasal", [None, Some("m")]), ("trill", [None, Some("ʙ")])]),
    ("labiodental", &[("fricative", [Some("f"), Some("v")]), ("nasal", [None, Some("ɱ")]), ("approximant", [None, Some("ʋ")])]),
    ("dental", &[("stop", [Some("t̪"), Some("d̪")]), ("affricate", [Some("t̪͡θ"), Some("d̪͡ð")]), ("fricative", [Some("θ"), Some("ð")]), ("nasal", [None, Some("n̪")])]),
    ("alveolar", &[("stop", [Some("t"), Some("d")]), ("affricate", [Some("t͡s"), Some("d͡z")]), ("fricative", [Some("s"), Some("z")]), ("nasal", [None, Some("n")]), ("trill", [None, Some("r")]), ("tap", [None, Some("ɾ")]), ("approximant", [None, Some("ɹ")])]),
    ("postalveolar", &[("affricate", [Some("t͡ʃ"), Some("d͡ʒ")]), ("fricative", [Some("ʃ"), Some("ʒ")])]),
    ("retroflex", &[("stop", [Some("ʈ"), Some("ɖ")]), ("affricate", [Some("ʈ͡ʂ"), Some("ɖ͡ʐ")]), ("fricative", [Some("ʂ"), Some("ʐ")]), ("nasal", [None, Some("ɳ")]), ("tap", [None, Some("ɽ")]), ("approximant", [None, Some("ɻ")])]),
    ("alveolopalatal", &[("affricate", [Some("t͡ɕ"), Some("d͡ʑ")]), ("fricative", [Some("ɕ"), Some("ʑ")])]),
    ("palatal", &[("stop", [Some("c"), Some("ɟ")]), ("affricate", [Some("c͡ç"), Some("ɟ͡ʝ")]), ("fricative", [Some("ç"), Some("ʝ")]), ("nasal", [None, Some("ɲ")]), ("approximant", [None, Some("j")])]),
    ("velar", &[("stop", [Some("k"), Some("ɡ")]), ("affricate", [Some("k͡x"), Some("ɡ͡ɣ")]), ("fricative", [Some("x"), Some("ɣ")]), ("nasal", [None, Some("ŋ")]), ("approximant", [None, Some("ɰ")])]),
    ("labiovelar", &[("stop", [Some("k͡p"), Some("ɡ͡b")]), ("approximant", [None, Some("w")])]),
    ("uvular", &[("stop", [Some("q"), Some("ɢ")]), ("affricate", [Some("q͡χ"), Some("ɢ͡ʁ")]), ("fricative", [Some("χ"), Some("ʁ")]), ("nasal", [None, Some("ɴ")]), ("trill", [None, Some("ʀ")])]),
    ("pharyngeal", &[("fricative", [Some("ħ"), Some("ʕ")])]),
    ("glottal", &[("stop", [Some("ʔ"), None]), ("fricative", [Some("h"), Some("ɦ")])]),
];

const C_LATERAL: &[(&str, Row)] = &[
    ("alveolar", &[("fricative", [Some("ɬ"), Some("ɮ")]), ("affricate", [Some("t͡ɬ"), Some("d͡ɮ")]), ("approximant", [None, Some("l")])]),
    ("retroflex", &[("approximant", [None, Some("ɭ")])]),
    ("palatal", &[("approximant", [None, Some("ʎ")])]),
    ("velar", &[("approximant", [None, Some("ʟ")])]),
];

/// V_TABLE "h,b,r" -> IPA, in key order.
const V_TABLE: &[(&str, &str)] = &[
    ("1,1,0", "i"), ("1,1,1", "y"), ("1,2,0", "ɨ"), ("1,2,1", "ʉ"), ("1,3,0", "ɯ"), ("1,3,1", "u"),
    ("2,1,0", "e"), ("2,1,1", "ø"), ("2,2,0", "ɘ"), ("2,2,1", "ɵ"), ("2,3,0", "ɤ"), ("2,3,1", "o"),
    ("3,1,0", "e̞"), ("3,1,1", "ø̞"), ("3,2,0", "ə"), ("3,2,1", "ɵ̞"), ("3,3,0", "ɤ̞"), ("3,3,1", "o̞"),
    ("4,1,0", "ɛ"), ("4,1,1", "œ"), ("4,2,0", "ɜ"), ("4,2,1", "ɞ"), ("4,3,0", "ʌ"), ("4,3,1", "ɔ"),
    ("5,1,0", "a"), ("5,1,1", "ɶ"), ("5,2,0", "ä"), ("5,2,1", "ɒ̈"), ("5,3,0", "ɑ"), ("5,3,1", "ɒ"),
];

const MOD_ASPIRATED: &str = "ʰ";
const MOD_GLOTTALISED: &str = "ʼ";
const MOD_PALATALISED: &str = "ʲ";
const MOD_LABIALISED: &str = "ʷ";
const MOD_NASALISED: &str = "\u{303}";
const MOD_LONG: &str = "ː";

/// TONE_MARKS 1..5 (Chao letters, low to high).
pub const TONE_MARKS: [(u8, &str); 5] = [(1, "˩"), (2, "˨"), (3, "˧"), (4, "˦"), (5, "˥")];

fn tone_mark(t: f64) -> Option<&'static str> { TONE_MARKS.iter().find(|(k, _)| *k as f64 == t).map(|(_, m)| *m) }

const IMPLOSIVE: [(&str, &str); 6] = [("bilabial", "ɓ"), ("alveolar", "ɗ"), ("retroflex", "ᶑ"), ("palatal", "ʄ"), ("velar", "ɠ"), ("uvular", "ʛ")];

fn implosive(place: &str) -> Option<&'static str> { IMPLOSIVE.iter().find(|(p, _)| *p == place).map(|(_, s)| *s) }

fn row(table: &'static [(&'static str, Row)], place: &str) -> Option<Row> { table.iter().find(|(p, _)| *p == place).map(|(_, r)| *r) }
fn pair(table: &'static [(&'static str, Row)], place: &str, manner: &str) -> Option<[Option<&'static str>; 2]> {
    row(table, place)?.iter().find(|(m, _)| *m == manner).map(|(_, p)| *p)
}

fn render_consonant(f: &ConsF) -> String {
    if f.glottalised && f.voice && f.manner == "stop" && !f.lateral {
        if let Some(sym) = implosive(&f.place) {
            let mut s = sym.to_string();
            if f.palatalised { s += MOD_PALATALISED; }
            if f.labialised { s += MOD_LABIALISED; }
            if f.long { s += MOD_LONG; }
            return s;
        }
    }
    let table = if f.lateral { C_LATERAL } else { C_TABLE };
    let p = pair(table, &f.place, &f.manner);
    let mut base: Option<String> = p.and_then(|p| p[if f.voice { 1 } else { 0 }]).map(String::from);
    if base.is_none() {
        if let Some(p) = p {
            // pair[other] + diacritic: `undefined + '̬'` would be "undefined̬" in JS, but snapConsonant never leaves a
            // row with both slots empty
            let other = p[if f.voice { 0 } else { 1 }].unwrap_or("undefined");
            base = Some(format!("{}{}", other, if f.voice { "\u{32c}" } else { "\u{325}" }));
        }
    }
    let mut s = base.unwrap_or_else(|| "?".into());
    if f.aspirated { s += MOD_ASPIRATED; }
    if f.glottalised { s += MOD_GLOTTALISED; }
    if f.palatalised { s += MOD_PALATALISED; }
    if f.labialised { s += MOD_LABIALISED; }
    if f.long { s += MOD_LONG; }
    s
}

fn clamp(n: f64, lo: f64, hi: f64) -> f64 { if n < lo { lo } else if n > hi { hi } else { n } }

fn render_vowel(f: &VowF) -> String {
    let h = clamp(jsmath::round(f.height), 1.0, 5.0);
    let b = clamp(jsmath::round(f.back), 1.0, 3.0);
    let key = format!("{},{},{}", js::num_to_string(h), js::num_to_string(b), if f.round { 1 } else { 0 });
    let mut s = V_TABLE.iter().find(|(k, _)| *k == key).map(|(_, v)| v.to_string()).unwrap_or_else(|| "?".into());
    if f.nasal { s += MOD_NASALISED; }
    if f.long { s += MOD_LONG; }
    if let Some(t) = f.tone { if t != 0.0 && !t.is_nan() { s += tone_mark(t).unwrap_or(""); } }
    s
}

fn snap_consonant(mut f: ConsF) -> ConsF {
    if f.aspirated && f.manner != "stop" && f.manner != "affricate" { f.aspirated = false; }
    if f.glottalised && f.manner != "stop" && f.manner != "affricate" { f.glottalised = false; }
    if f.palatalised && (f.place == "palatal" || f.place == "alveolopalatal") { f.palatalised = false; }
    if f.palatalised && (f.place == "glottal" || f.place == "pharyngeal") {
        if f.place == "glottal" && f.manner == "fricative" { f.palatalised = false; f.place = "palatal".into(); } else { f.palatalised = false; }
    }
    if f.labialised && (f.place == "bilabial" || f.place == "labiodental" || f.place == "labiovelar") { f.labialised = false; }

    let table = if f.lateral { C_LATERAL } else { C_TABLE };
    let articulable = |place: &str, manner: &str| pair(table, place, manner).is_some();
    if let Some(p) = pair(table, &f.place, &f.manner) {
        let (want, other) = (p[if f.voice { 1 } else { 0 }], p[if f.voice { 0 } else { 1 }]);
        if want.is_none() && other.is_some() { f.voice = !f.voice; }
        return f;
    }
    let idx = PLACES.iter().position(|p| *p == f.place).map_or(-1, |i| i as isize);
    for d in 1..PLACES.len() as isize {
        for cand in [idx - d, idx + d] {
            if cand >= 0 && (cand as usize) < PLACES.len() && articulable(PLACES[cand as usize], &f.manner) {
                f.place = PLACES[cand as usize].into();
                return f;
            }
        }
    }
    let fallback = match f.manner.as_str() { "trill" => "tap", "tap" => "approximant", "affricate" => "fricative", "approximant" => "fricative", _ => "fricative" };
    if fallback != f.manner { f.manner = fallback.into(); return snap_consonant(f); }
    f.lateral = false;
    f.place = "alveolar".into();
    f.manner = "fricative".into();
    f
}

/// `consonant(spec)`: pass `ConsF { .., ..ConsF::default() }` for `{...DEFAULT_C, ...spec}`.
pub fn consonant(spec: ConsF) -> Phoneme {
    let f = snap_consonant(spec);
    let ipa = render_consonant(&f);
    Phoneme { id: ipa.clone(), ipa, kind: PhType::C, f: Features::C(f), inferred: None }
}

/// `vowel(spec)`: pass `VowF { .., ..VowF::default() }`.
pub fn vowel(spec: VowF) -> Phoneme {
    let mut f = spec;
    f.height = clamp(f.height, 1.0, 5.0);
    f.back = clamp(f.back, 1.0, 3.0);
    if let Some(t) = f.tone { if t != 0.0 { f.tone = Some(clamp(jsmath::round(t), 1.0, 5.0)); } }
    let ipa = render_vowel(&f);
    Phoneme { id: ipa.clone(), ipa, kind: PhType::V, f: Features::V(f), inferred: None }
}

pub fn is_vowel(ph: Option<&Phoneme>) -> bool { ph.map_or(false, |p| p.kind == PhType::V) }
pub fn is_consonant(ph: Option<&Phoneme>) -> bool { ph.map_or(false, |p| p.kind == PhType::C) }

/// `sonorityOf(ph)` (0 for none).
pub fn sonority_of(ph: Option<&Phoneme>) -> f64 {
    let Some(ph) = ph else { return 0.0 };
    match &ph.f {
        Features::V(_) => 10.0,
        Features::C(c) => if c.lateral { 6.0 } else { sonority(&c.manner).unwrap_or(1.0) },
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Reading IPA back in
// ---------------------------------------------------------------------------------------------------------------

#[derive(Clone, Debug)]
enum Rev { C { place: &'static str, manner: &'static str, voice: bool, lateral: bool, glottalised: bool }, V { h: f64, b: f64, round: bool } }

fn reverse() -> &'static HashMap<&'static str, Rev> {
    static R: OnceLock<HashMap<&'static str, Rev>> = OnceLock::new();
    R.get_or_init(|| {
        let mut m: HashMap<&'static str, Rev> = HashMap::new();
        for (table, lateral) in [(C_TABLE, false), (C_LATERAL, true)] {
            for (place, row) in table.iter() {
                for (manner, pair) in row.iter() {
                    for (i, sym) in pair.iter().enumerate() {
                        if let Some(sym) = sym { m.entry(sym).or_insert(Rev::C { place, manner, voice: i == 1, lateral, glottalised: false }); }
                    }
                }
            }
        }
        for (place, sym) in IMPLOSIVE.iter() { m.entry(sym).or_insert(Rev::C { place, manner: "stop", voice: true, lateral: false, glottalised: true }); }
        for (key, sym) in V_TABLE.iter() {
            let p: Vec<f64> = key.split(',').map(|x| x.parse().unwrap()).collect();
            m.entry(sym).or_insert(Rev::V { h: p[0], b: p[1], round: p[2] != 0.0 });
        }
        m
    })
}

/// `fromIpa(sym)`: one segment, or None.
pub fn from_ipa(sym: &str) -> Option<Phoneme> {
    if sym.is_empty() { return None; }
    let mut rest = sym;
    let (mut asp, mut glo, mut pal, mut lab, mut nas, mut long) = (false, false, false, false, false, false);
    let mut tone: Option<f64> = None;
    let mut changed = true;
    while changed {
        changed = false;
        for (mark, key) in [(MOD_LONG, 0), (MOD_LABIALISED, 1), (MOD_PALATALISED, 2), (MOD_GLOTTALISED, 3), (MOD_ASPIRATED, 4), (MOD_NASALISED, 5)] {
            if let Some(r) = rest.strip_suffix(mark) {
                match key { 0 => long = true, 1 => lab = true, 2 => pal = true, 3 => glo = true, 4 => asp = true, _ => nas = true }
                rest = r;
                changed = true;
            }
        }
        for (t, mark) in TONE_MARKS {
            if let Some(r) = rest.strip_suffix(mark) { tone = Some(t as f64); rest = r; changed = true; }
        }
    }
    let mut forced: Option<bool> = None;
    if let Some(r) = rest.strip_suffix('\u{32c}') { forced = Some(true); rest = r; }
    else if let Some(r) = rest.strip_suffix('\u{325}') { forced = Some(false); rest = r; }
    match reverse().get(rest)? {
        Rev::C { place, manner, voice, lateral, glottalised } => Some(consonant(ConsF {
            place: place.to_string(), manner: manner.to_string(), voice: forced.unwrap_or(*voice), lateral: *lateral,
            aspirated: asp, glottalised: glo || *glottalised, palatalised: pal, labialised: lab, long, extra: Default::default(),
        })),
        Rev::V { h, b, round } => Some(vowel(VowF { height: *h, back: *b, round: *round, nasal: nas, long, tone, ..VowF::default() })),
    }
}

/// `parseWord(str)`: Err carries the JS error message.
pub fn parse_word(s: &str) -> Result<Vec<Phoneme>, String> {
    let orig = s;
    let s: Vec<u16> = js::to16(&s.chars().filter(|c| !js::is_js_space(*c)).collect::<String>());
    let mut out = vec![];
    let mut i = 0usize;
    let mut pending = 0.0;
    let (pri, sec, dot) = ('ˈ' as u16, 'ˌ' as u16, '.' as u16);
    while i < s.len() {
        if s[i] == pri { pending = 1.0; i += 1; continue; }
        if s[i] == sec { pending = 2.0; i += 1; continue; }
        if s[i] == dot { i += 1; continue; }
        let mut matched = None;
        let mut len = 6.min(s.len() - i);
        while len >= 1 {
            if let Some(ph) = from_ipa(&js::from16(&s[i..i + len])) { matched = Some((ph, len)); break; }
            len -= 1;
        }
        let Some((mut ph, len)) = matched else {
            let end = (i + 3).min(s.len());
            return Err(format!("parseWord: unrecognised IPA at index {} of \"{}\" (\"{}…\")", i, orig, js::from16(&s[i..end])));
        };
        if pending != 0.0 {
            if let Features::V(v) = &ph.f { ph = vowel(VowF { stress: pending, ..v.clone() }); pending = 0.0; }
        }
        out.push(ph);
        i += len;
    }
    Ok(out)
}

/// `wordToIpaStressed(word)`.
pub fn word_to_ipa_stressed(word: &[Ph]) -> String {
    let mut mark_at: Vec<(usize, &str)> = vec![];
    for i in 0..word.len() {
        let Some(v) = word[i].vow() else { continue };
        if v.stress == 0.0 || v.stress.is_nan() { continue; }
        let mut start = i;
        while start > 0 && word[start - 1].kind == PhType::C {
            let cand = &word[start - 1..i];
            let rising = (1..cand.len()).all(|k| sonority_of(Some(&cand[k])) > sonority_of(Some(&cand[k - 1])));
            if !rising { break; }
            start -= 1;
        }
        if !mark_at.iter().any(|(s, _)| *s == start) { mark_at.push((start, if v.stress == 1.0 { "ˈ" } else { "ˌ" })); }
    }
    let mut out = String::new();
    for (i, ph) in word.iter().enumerate() {
        if let Some((_, m)) = mark_at.iter().find(|(s, _)| *s == i) { out += m; }
        out += &ph.ipa;
    }
    out
}

/// `wordToIpa(word)`.
pub fn word_to_ipa(word: &[Ph]) -> String { word.iter().map(|p| p.ipa.as_str()).collect() }

// ---------------------------------------------------------------------------------------------------------------
// Matching
// ---------------------------------------------------------------------------------------------------------------

/// A feature value as JS sees `ph.f[key]`.
#[derive(Clone, Debug, PartialEq)]
pub enum FVal { Undefined, Null, Bool(bool), Num(f64), Str(String) }

impl FVal {
    fn from_value(v: &Value) -> FVal {
        match v {
            Value::Null => FVal::Null,
            Value::Bool(b) => FVal::Bool(*b),
            Value::Number(n) => FVal::Num(n.as_f64().unwrap()),
            Value::String(s) => FVal::Str(s.clone()),
            _ => FVal::Str("[object]".into()), // objects/arrays are never feature values
        }
    }
    /// ToNumber for relational comparison.
    fn to_num(&self) -> f64 {
        match self { FVal::Undefined => f64::NAN, FVal::Null => 0.0, FVal::Bool(b) => *b as u8 as f64, FVal::Num(n) => *n, FVal::Str(s) => str_to_num(s) }
    }
}

/// `ph.f[key]`.
pub fn feature(ph: &Phoneme, key: &str) -> FVal {
    match &ph.f {
        Features::C(c) => match key {
            "place" => FVal::Str(c.place.clone()), "manner" => FVal::Str(c.manner.clone()), "voice" => FVal::Bool(c.voice),
            "lateral" => FVal::Bool(c.lateral), "aspirated" => FVal::Bool(c.aspirated), "glottalised" => FVal::Bool(c.glottalised),
            "palatalised" => FVal::Bool(c.palatalised), "labialised" => FVal::Bool(c.labialised), "long" => FVal::Bool(c.long),
            k => c.extra.get(k).map_or(FVal::Undefined, FVal::from_value),
        },
        Features::V(v) => match key {
            "height" => FVal::Num(v.height), "back" => FVal::Num(v.back), "round" => FVal::Bool(v.round), "nasal" => FVal::Bool(v.nasal),
            "long" => FVal::Bool(v.long), "tone" => v.tone.map_or(FVal::Null, FVal::Num), "stress" => FVal::Num(v.stress),
            k => v.extra.get(k).map_or(FVal::Undefined, FVal::from_value),
        },
    }
}

/// `have === want` (strict).
fn strict_eq(have: &FVal, want: &Value) -> bool {
    match (have, want) {
        (FVal::Null, Value::Null) => true,
        (FVal::Bool(a), Value::Bool(b)) => a == b,
        (FVal::Num(a), Value::Number(b)) => *a == b.as_f64().unwrap(),
        (FVal::Str(a), Value::String(b)) => a == b,
        _ => false,
    }
}

/// JS `a >= b` / `a <= b` between a feature value and a JSON number/string/bool.
fn rel(have: &FVal, want: &Value, ge: bool) -> bool {
    if let (FVal::Str(a), Value::String(b)) = (have, want) {
        let o = js::cmp16(a, b);
        return if ge { o != std::cmp::Ordering::Less } else { o != std::cmp::Ordering::Greater };
    }
    let a = have.to_num();
    let b = FVal::from_value(want).to_num();
    if ge { a >= b } else { a <= b }
}

fn value_matches(have: &FVal, want: Option<&Value>) -> bool {
    let Some(want) = want else { return true };
    match want {
        Value::Object(o) => {
            if o.contains_key("not") { return !value_matches(have, o.get("not")); }
            if let Some(m) = o.get("min") { if !rel(have, m, true) { return false; } }
            if let Some(m) = o.get("max") { if !rel(have, m, false) { return false; } }
            true
        }
        // includes: SameValueZero (NaN never in JSON)
        Value::Array(a) => a.iter().any(|w| strict_eq(have, w)),
        w => strict_eq(have, w),
    }
}

fn as_list(v: &Value) -> Vec<&Value> { if let Value::Array(a) = v { a.iter().collect() } else { vec![v] } }

/// `matches(ph, m)` for a matcher object (`{type, is, class, any, <feature>: value | [values] | {not|min|max}}`).
pub fn matches(ph: Option<&Phoneme>, m: &Value) -> bool {
    let Some(ph) = ph else { return false };
    let Some(m) = m.as_object() else { return false };
    if let Some(any) = m.get("any") {
        // `if (m.any)`: truthy; an array's .some
        if crate::types::truthy(Some(any)) {
            return any.as_array().map_or(false, |a| a.iter().any(|sub| matches(Some(ph), sub)));
        }
    }
    if let Some(is) = m.get("is") {
        if !as_list(is).iter().any(|x| x.as_str() == Some(&ph.ipa)) { return false; }
    }
    if let Some(class) = m.get("class") {
        let mut hit = false;
        for c in as_list(class) {
            let name = match c { Value::String(s) => s.clone(), other => js::JsStr::js_str(other) };
            if in_class(ph, &name).unwrap_or_else(|e| panic!("{}", e)) { hit = true; break; }
        }
        if !hit { return false; }
    }
    if let Some(t) = m.get("type") {
        let have = match ph.kind { PhType::C => "C", PhType::V => "V" };
        if t.as_str() != Some(have) { return false; }
    }
    for (key, want) in m {
        if matches!(key.as_str(), "type" | "is" | "class" | "any") { continue; }
        if !value_matches(&feature(ph, key), Some(want)) { return false; }
    }
    true
}

// ---------------------------------------------------------------------------------------------------------------
// `matches` compiled: the same tests in the same order, the matcher read once instead of at every segment
// ---------------------------------------------------------------------------------------------------------------

/// A feature value as JS sees `ph.f[key]`, borrowed.
#[derive(Clone, Copy, Debug)]
enum FValR<'a> { Undefined, Null, Bool(bool), Num(f64), Str(&'a str) }

impl<'a> FValR<'a> {
    fn of_value(v: &'a Value) -> FValR<'a> {
        match v {
            Value::Null => FValR::Null,
            Value::Bool(b) => FValR::Bool(*b),
            Value::Number(n) => FValR::Num(n.as_f64().unwrap()),
            Value::String(s) => FValR::Str(s),
            _ => FValR::Str("[object]"),
        }
    }
    fn to_num(self) -> f64 {
        match self { FValR::Undefined => f64::NAN, FValR::Null => 0.0, FValR::Bool(b) => b as u8 as f64, FValR::Num(n) => n, FValR::Str(s) => str_to_num(s) }
    }
}

/// A feature key, resolved once (an unknown one reads the phoneme's extra features).
#[derive(Clone, Debug)]
enum FKey { Place, Manner, Voice, Lateral, Aspirated, Glottalised, Palatalised, Labialised, Long, Height, Back, Round, Nasal, Tone, Stress, Other }

impl FKey {
    fn of(k: &str) -> FKey {
        match k {
            "place" => FKey::Place, "manner" => FKey::Manner, "voice" => FKey::Voice, "lateral" => FKey::Lateral, "aspirated" => FKey::Aspirated,
            "glottalised" => FKey::Glottalised, "palatalised" => FKey::Palatalised, "labialised" => FKey::Labialised, "long" => FKey::Long,
            "height" => FKey::Height, "back" => FKey::Back, "round" => FKey::Round, "nasal" => FKey::Nasal, "tone" => FKey::Tone, "stress" => FKey::Stress,
            _ => FKey::Other,
        }
    }
}

/// `feature(ph, key)` borrowed: the same answers.
fn feature_r<'a>(ph: &'a Phoneme, key: &FKey, name: &str) -> FValR<'a> {
    match &ph.f {
        Features::C(c) => match key {
            FKey::Place => FValR::Str(&c.place), FKey::Manner => FValR::Str(&c.manner), FKey::Voice => FValR::Bool(c.voice),
            FKey::Lateral => FValR::Bool(c.lateral), FKey::Aspirated => FValR::Bool(c.aspirated), FKey::Glottalised => FValR::Bool(c.glottalised),
            FKey::Palatalised => FValR::Bool(c.palatalised), FKey::Labialised => FValR::Bool(c.labialised), FKey::Long => FValR::Bool(c.long),
            _ => c.extra.get(name).map_or(FValR::Undefined, FValR::of_value),
        },
        Features::V(v) => match key {
            FKey::Height => FValR::Num(v.height), FKey::Back => FValR::Num(v.back), FKey::Round => FValR::Bool(v.round), FKey::Nasal => FValR::Bool(v.nasal),
            FKey::Long => FValR::Bool(v.long), FKey::Tone => v.tone.map_or(FValR::Null, FValR::Num), FKey::Stress => FValR::Num(v.stress),
            _ => v.extra.get(name).map_or(FValR::Undefined, FValR::of_value),
        },
    }
}

fn strict_eq_r(have: FValR, want: &Value) -> bool {
    match (have, want) {
        (FValR::Null, Value::Null) => true,
        (FValR::Bool(a), Value::Bool(b)) => a == *b,
        (FValR::Num(a), Value::Number(b)) => a == b.as_f64().unwrap(),
        (FValR::Str(a), Value::String(b)) => a == b,
        _ => false,
    }
}

fn rel_r(have: FValR, want: &Value, ge: bool) -> bool {
    if let (FValR::Str(a), Value::String(b)) = (have, want) {
        let o = js::cmp16(a, b);
        return if ge { o != std::cmp::Ordering::Less } else { o != std::cmp::Ordering::Greater };
    }
    let a = have.to_num();
    let b = FValR::of_value(want).to_num();
    if ge { a >= b } else { a <= b }
}

fn value_matches_r(have: FValR, want: &Value) -> bool {
    match want {
        Value::Object(o) => {
            if let Some(n) = o.get("not") { return !value_matches_r(have, n); }
            if let Some(m) = o.get("min") { if !rel_r(have, m, true) { return false; } }
            if let Some(m) = o.get("max") { if !rel_r(have, m, false) { return false; } }
            true
        }
        Value::Array(a) => a.iter().any(|w| strict_eq_r(have, w)),
        w => strict_eq_r(have, w),
    }
}

/// [`matches`] with its matcher read once: `Matcher::of(m).test(ph) == matches(ph, m)`, an unknown class panicking
/// at the same point.
#[derive(Clone, Debug)]
pub enum Matcher {
    /// not an object, or an `any` that is truthy but not an array
    False,
    /// a truthy `any` array: the rest of the matcher is not read
    Any(Vec<Matcher>),
    Obj {
        is: Option<Vec<Option<String>>>,
        class: Option<Vec<String>>,
        ty: Option<Option<String>>,
        feats: Vec<(FKeyName, Value)>,
    },
}

/// A feature key and its name.
#[derive(Clone, Debug)]
pub struct FKeyName { key: FKey, name: String }

impl Matcher {
    pub fn of(m: &Value) -> Matcher {
        let Some(o) = m.as_object() else { return Matcher::False };
        Matcher::of_obj(o, &[])
    }
    /// The matcher without the keys in `skip` (as if they were removed from the object).
    pub fn of_obj(o: &Map<String, Value>, skip: &[&str]) -> Matcher {
        let get = |k: &str| if skip.contains(&k) { None } else { o.get(k) };
        if let Some(any) = get("any") {
            if crate::types::truthy(Some(any)) {
                return match any.as_array() { Some(a) => Matcher::Any(a.iter().map(Matcher::of).collect()), None => Matcher::False };
            }
        }
        let list = |v: &Value| -> Vec<Value> { if let Value::Array(a) = v { a.clone() } else { vec![v.clone()] } };
        let is = get("is").map(|v| list(v).iter().map(|x| x.as_str().map(|s| s.to_string())).collect());
        let class = get("class").map(|v| list(v).iter().map(|c| match c { Value::String(s) => s.clone(), other => js::JsStr::js_str(other) }).collect());
        let ty = get("type").map(|t| t.as_str().map(|s| s.to_string()));
        let mut feats = Vec::new();
        for (key, want) in o {
            if skip.contains(&key.as_str()) || matches!(key.as_str(), "type" | "is" | "class" | "any") { continue; }
            feats.push((FKeyName { key: FKey::of(key), name: key.clone() }, want.clone()));
        }
        Matcher::Obj { is, class, ty, feats }
    }
    pub fn test(&self, ph: Option<&Phoneme>) -> bool {
        let Some(ph) = ph else { return false };
        match self {
            Matcher::False => false,
            Matcher::Any(subs) => subs.iter().any(|s| s.test(Some(ph))),
            Matcher::Obj { is, class, ty, feats } => {
                if let Some(is) = is {
                    if !is.iter().any(|x| x.as_deref() == Some(ph.ipa.as_str())) { return false; }
                }
                if let Some(class) = class {
                    let mut hit = false;
                    for name in class {
                        if in_class(ph, name).unwrap_or_else(|e| panic!("{}", e)) { hit = true; break; }
                    }
                    if !hit { return false; }
                }
                if let Some(t) = ty {
                    let have = match ph.kind { PhType::C => "C", PhType::V => "V" };
                    if t.as_deref() != Some(have) { return false; }
                }
                for (k, want) in feats {
                    if !value_matches_r(feature_r(ph, &k.key, &k.name), want) { return false; }
                }
                true
            }
        }
    }
}

pub const NATURAL_CLASSES: [&str; 25] = [
    "vowel", "consonant", "obstruent", "sonorant", "stop", "fricative", "affricate", "nasal", "liquid", "lateral", "rhotic",
    "glide", "voiced", "voiceless", "coronal", "labial", "dorsal", "guttural", "sibilant", "frontVowel", "backVowel",
    "highVowel", "lowVowel", "roundVowel", "longVowel",
];

/// `inClass(ph, name)`: Err for an unknown class (the JS throws `Unknown natural class "x"`).
pub fn in_class(ph: &Phoneme, name: &str) -> Result<bool, String> {
    let c = ph.cons();
    let v = ph.vow();
    let manner_in = |ms: &[&str]| c.map_or(false, |c| ms.contains(&c.manner.as_str()));
    let place_in = |ps: &[&str]| c.map_or(false, |c| ps.contains(&c.place.as_str()));
    Ok(match name {
        "vowel" => v.is_some(),
        "consonant" => c.is_some(),
        "obstruent" => manner_in(&["stop", "affricate", "fricative"]),
        "sonorant" => v.is_some() || manner_in(&["nasal", "trill", "tap", "approximant"]),
        "stop" => manner_in(&["stop"]),
        "fricative" => manner_in(&["fricative"]),
        "affricate" => manner_in(&["affricate"]),
        "nasal" => manner_in(&["nasal"]),
        "liquid" => c.map_or(false, |c| c.lateral || ["trill", "tap"].contains(&c.manner.as_str())),
        "lateral" => c.map_or(false, |c| c.lateral),
        "rhotic" => c.map_or(false, |c| !c.lateral && ["trill", "tap"].contains(&c.manner.as_str())),
        "glide" => c.map_or(false, |c| c.manner == "approximant" && !c.lateral),
        "voiced" => v.is_some() || c.map_or(false, |c| c.voice),
        "voiceless" => c.map_or(false, |c| !c.voice),
        "coronal" => place_in(&["dental", "alveolar", "postalveolar", "retroflex", "alveolopalatal"]),
        "labial" => place_in(&["bilabial", "labiodental"]),
        "dorsal" => place_in(&["palatal", "velar", "labiovelar", "uvular"]),
        "guttural" => place_in(&["uvular", "pharyngeal", "glottal"]),
        "sibilant" => c.map_or(false, |c| ["alveolar", "postalveolar", "retroflex", "alveolopalatal"].contains(&c.place.as_str())
            && ["fricative", "affricate"].contains(&c.manner.as_str()) && !c.lateral),
        "frontVowel" => v.map_or(false, |v| v.back == 1.0),
        "backVowel" => v.map_or(false, |v| v.back == 3.0),
        "highVowel" => v.map_or(false, |v| v.height <= 2.0),
        "lowVowel" => v.map_or(false, |v| v.height >= 4.0),
        "roundVowel" => v.map_or(false, |v| v.round),
        "longVowel" => v.map_or(false, |v| v.long),
        _ => return Err(format!("Unknown natural class \"{}\"", name)),
    })
}

// ---------------------------------------------------------------------------------------------------------------
// Transformation
// ---------------------------------------------------------------------------------------------------------------

/// JS truthiness of a feature value (for the boolean features a delta may have set to a non-boolean).
fn truthy_v(v: Option<&Value>) -> Option<bool> { v.map(|x| crate::types::truthy(Some(x))) }

fn num_of(v: Option<&Value>) -> f64 {
    match v { None => f64::NAN, Some(x) => FVal::from_value(x).to_num() }
}

/// `applyDelta(ph, delta)`. Values may be absolute or relative strings ("+1", "-0.5") for numeric features.
/// Booleans a delta sets to a non-boolean are taken by truthiness (the JS would keep the raw value).
pub fn apply_delta(ph: &Phoneme, delta: Option<&Value>) -> Phoneme {
    let Some(d) = delta.and_then(|d| d.as_object()) else { return ph.clone() };
    if delta.map_or(true, |d| !crate::types::truthy(Some(d))) { return ph.clone(); }
    let mut f: Map<String, Value> = match serde_json::to_value(&ph.f).unwrap() { Value::Object(m) => m, _ => unreachable!() };
    for (key, val) in d {
        let rel = val.as_str().filter(|s| is_relative(s));
        if let Some(s) = rel {
            let cur = num_of(f.get(key));
            let base = if cur == 0.0 || cur.is_nan() { 0.0 } else { cur };
            f.insert(key.clone(), num_value(base + str_to_num(s)));
        } else {
            f.insert(key.clone(), val.clone());
        }
    }
    let want = d.get("type").and_then(|t| t.as_str()).filter(|t| !t.is_empty()).unwrap_or(match ph.kind { PhType::C => "C", PhType::V => "V" });
    // `x ?? d`: only null/undefined fall back
    let g = |k: &str| f.get(k).filter(|v| !v.is_null());
    if want == "V" {
        return vowel(VowF {
            height: g("height").map_or(5.0, |v| num_of(Some(v))),
            back: g("back").map_or(2.0, |v| num_of(Some(v))),
            round: truthy_v(g("round")).unwrap_or(false),
            nasal: truthy_v(g("nasal")).unwrap_or(false),
            long: truthy_v(g("long")).unwrap_or(false),
            tone: g("tone").map(|v| num_of(Some(v))),
            stress: g("stress").map_or(0.0, |v| num_of(Some(v))),
            extra: Default::default(),
        });
    }
    let s = |k: &str, d: &str| g(k).map_or(d.to_string(), |v| js::JsStr::js_str(v));
    consonant(ConsF {
        place: s("place", "alveolar"), manner: s("manner", "stop"), voice: truthy_v(g("voice")).unwrap_or(false),
        lateral: truthy_v(g("lateral")).unwrap_or(false), aspirated: truthy_v(g("aspirated")).unwrap_or(false),
        glottalised: truthy_v(g("glottalised")).unwrap_or(false), palatalised: truthy_v(g("palatalised")).unwrap_or(false),
        labialised: truthy_v(g("labialised")).unwrap_or(false), long: truthy_v(g("long")).unwrap_or(false), extra: Default::default(),
    })
}

/// `/^[+-]\d+(\.\d+)?$/`
fn is_relative(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() < 2 || !(b[0] == b'+' || b[0] == b'-') { return false; }
    let r = &s[1..];
    let (i, f) = match r.split_once('.') { Some((i, f)) => (i, Some(f)), None => (r, None) };
    !i.is_empty() && i.bytes().all(|c| c.is_ascii_digit()) && f.map_or(true, |f| !f.is_empty() && f.bytes().all(|c| c.is_ascii_digit()))
}

fn num_value(x: f64) -> Value { serde_json::Number::from_f64(x).map_or(Value::Null, Value::Number) }

/// `describe(ph)`.
pub fn describe(ph: Option<&Phoneme>) -> String {
    let Some(ph) = ph else { return "∅".into() };
    match &ph.f {
        Features::V(v) => {
            let h = ["", "close", "close-mid", "mid", "open-mid", "open"][clamp(jsmath::round(v.height), 1.0, 5.0) as usize];
            let b = ["", "front", "central", "back"][clamp(jsmath::round(v.back), 1.0, 3.0) as usize];
            let bits = [if v.long { "long" } else { "" }, if v.nasal { "nasal" } else { "" }, h, b, if v.round { "rounded" } else { "unrounded" }, "vowel"];
            bits.iter().filter(|s| !s.is_empty()).copied().collect::<Vec<_>>().join(" ")
        }
        Features::C(c) => {
            let bits = [if c.long { "long" } else { "" }, if c.aspirated { "aspirated" } else { "" }, if c.glottalised { "ejective" } else { "" },
                if c.palatalised { "palatalised" } else { "" }, if c.labialised { "labialised" } else { "" },
                if c.voice { "voiced" } else { "voiceless" }, c.place.as_str(), if c.lateral { "lateral" } else { "" }, c.manner.as_str()];
            bits.iter().filter(|s| !s.is_empty()).copied().collect::<Vec<_>>().join(" ")
        }
    }
}

/// An `Arc` for a word.
pub fn ph(p: Phoneme) -> Ph { Arc::new(p) }
