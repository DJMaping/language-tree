//! js/engine/morphology/gender.js: grammatical gender and noun classes. A noun gets its gender by meaning where
//! meaning is clear and otherwise by form; compounds take their head's, derivatives their affix's; he, she and it are
//! one word or several.
use crate::rng::Rng;
use crate::types::Entry;
use crate::fx::IndexMap;
use std::borrow::Cow;
use serde_json::Value;

/// A gender system: `{label, values}` (the first value is the default).
#[derive(Clone, Copy, Debug)]
pub struct GenderSystem { pub label: &'static str, pub values: &'static [&'static str] }

/// GENDER_SYSTEMS, in its key order.
pub const GENDER_SYSTEMS: &[(&str, GenderSystem)] = &[
    ("none", GenderSystem { label: "no gender", values: &[] }),
    ("sex2", GenderSystem { label: "masculine and feminine", values: &["M", "F"] }),
    ("sex3", GenderSystem { label: "masculine, feminine and neuter", values: &["M", "F", "N"] }),
    ("animacy", GenderSystem { label: "animate and inanimate", values: &["AN", "IN"] }),
    ("classes", GenderSystem { label: "noun classes", values: &["HUM", "ANI", "PLA", "THG", "MAS", "ABS", "LNG", "RND"] }),
];

/// `GENDER_SYSTEMS[system]`
pub fn gender_system(system: &str) -> Option<&'static GenderSystem> { GENDER_SYSTEMS.iter().find(|(k, _)| *k == system).map(|(_, s)| s) }

/// GENDER_LABELS: labels for the panel and the gloss.
pub const GENDER_LABELS: &[(&str, &str)] = &[
    ("M", "masculine"), ("F", "feminine"), ("N", "neuter"), ("AN", "animate"), ("IN", "inanimate"),
    ("HUM", "human class"), ("ANI", "animal class"), ("PLA", "plant class"), ("THG", "thing class"),
    ("MAS", "mass and liquid class"), ("ABS", "abstract class"), ("LNG", "long-thing class"), ("RND", "round-thing class"),
];

/// GENDER_RATES: how likely each system is, by the family's morphological type.
pub const GENDER_RATES: &[(&str, &[(&str, f64)])] = &[
    ("isolating", &[("none", 0.95), ("animacy", 0.05)]),
    ("agglutinative", &[("none", 0.66), ("sex2", 0.04), ("sex3", 0.06), ("animacy", 0.04), ("classes", 0.2)]),
    ("fusional", &[("none", 0.2), ("sex2", 0.22), ("sex3", 0.54), ("animacy", 0.04)]),
    ("polysynthetic", &[("none", 0.5), ("animacy", 0.28), ("sex2", 0.04), ("sex3", 0.06), ("classes", 0.12)]),
];

const FEMALE: &[&str] = &["woman", "mother", "wife", "sister", "daughter", "grandmother", "aunt", "queen", "widow", "girl"];
const MALE: &[&str] = &["man (male)", "father", "husband", "brother", "son", "grandfather", "uncle", "king", "boy", "lord"];
const ANIMATE_DOMAINS: &[&str] = &["person", "kinship", "animal"];
/// ANIMATE_GLOSSES
pub const ANIMATE_GLOSSES: &[&str] = &["god", "spirit", "soul", "warrior", "thief", "judge", "messenger", "merchant", "smith", "farmer", "shepherd",
    "hunter", "fisherman", "weaver", "potter", "builder", "singer", "healer", "teacher", "chief", "king", "queen", "lord", "servant", "priest",
    "elder", "guest", "stranger", "enemy", "friend", "slave", "neighbour", "people", "crowd", "tribe", "clan", "orphan", "student", "soldier",
    "person", "baby", "army"];
/// Bantu-like class by meaning; what fits none goes by form.
const CLASS_OF_DOMAIN: &[(&str, &str)] = &[
    ("person", "HUM"), ("kinship", "HUM"), ("animal", "ANI"), ("plant", "PLA"), ("agriculture", "PLA"), ("tool", "THG"), ("craft", "THG"), ("dwelling", "THG"),
    ("war", "THG"), ("trade", "THG"), ("food", "MAS"), ("weather", "MAS"), ("nature", "MAS"), ("cognition", "ABS"), ("religion", "ABS"), ("speech", "ABS"),
    ("society", "ABS"), ("time", "ABS"), ("quality", "ABS"), ("body", "RND"), ("space", "LNG"), ("colour", "ABS"),
];
const LONG_THINGS: &[&str] = &["stick", "snake", "rope", "rope (thick)", "spear", "road", "river", "tree", "path", "arrow", "hair", "neck", "leg", "tail", "worm", "thread", "bridge", "stream"];
const ROUND_THINGS: &[&str] = &["egg", "fruit", "stone", "eye", "head", "moon", "sun", "nut", "berry", "seed", "breast", "knee", "pot", "cup", "wheel", "shell"];

fn has(set: &[&str], s: &str) -> bool { set.contains(&s) }

/// The module's FNV-style hash: over code points, each taken by its first UTF-16 unit (`ch.charCodeAt(0)`).
fn hash(s: &str) -> u32 {
    let mut h: u32 = 2166136261;
    for ch in s.chars() {
        let mut b = [0u16; 2];
        let unit = ch.encode_utf16(&mut b)[0];
        h ^= unit as u32;
        h = h.wrapping_mul(16777619);
    }
    h
}

/// `GENDER_SYSTEMS[system]?.values || []`
pub fn default_values(system: &str) -> Vec<String> {
    gender_system(system).map(|s| s.values.iter().map(|v| v.to_string()).collect()).unwrap_or_default()
}

fn includes(values: &[String], v: &str) -> bool { values.iter().any(|x| x == v) }

/// `entry.gender`, where it is a string.
fn gender_field(e: &Entry) -> Option<&str> { e.get("gender").and_then(|g| g.as_str()) }

/// By form: a word ending in a low or front vowel leans feminine, as Latin -a does.
fn by_form(entry: &Entry, values: &[String]) -> Option<String> {
    let last = entry.form.last();
    let u = (hash(&format!("gender|{}", entry.id)) % 1000) as f64 / 1000.0;
    if includes(values, "F") {
        if let Some(v) = last.and_then(|p| p.vow()) {
            if v.height >= 4.0 || v.back == 1.0 { return Some(if u < 0.8 { "F" } else { "M" }.into()); }
        }
    }
    if includes(values, "N") && last.is_some_and(|p| p.is_consonant()) { return Some(if u < 0.45 { "N" } else { "M" }.into()); }
    if includes(values, "N") { return Some(if u < 0.25 { "N" } else if u < 0.45 { "F" } else { "M" }.into()); }
    if u < 0.3 && includes(values, "F") { Some("F".into()) } else { values.first().cloned() }
}

/// `new Map(entries.map((e) => [e.id, e]))`: a repeated id keeps its first place and its last entry.
pub fn by_id(entries: &[Entry]) -> IndexMap<&str, &Entry> {
    let mut m = IndexMap::default();
    for e in entries { m.insert(e.id.as_str(), e); }
    m
}

/// `genderOf(entry, system, byId, values)`: one noun's gender in a system, from its meaning, its make-up and its form
/// (None for a system with no values, or a word that is not a noun). `values` None is the system's own.
pub fn gender_of(entry: &Entry, system: &str, by_id: Option<&IndexMap<&str, &Entry>>, values: Option<&[String]>) -> Option<String> {
    let own;
    let values = match values { Some(v) => v, None => { own = default_values(system); &own[..] } };
    if values.is_empty() || entry.pos != "n" { return None; }
    if let Some(g) = gender_field(entry) { if !g.is_empty() && includes(values, g) { return Some(g.to_string()); } }
    let gloss = entry.gloss.as_str();
    // a person's sex outranks everything else (das Mädchen is the famous exception)
    if includes(values, "F") && has(FEMALE, gloss) { return Some("F".into()); }
    if includes(values, "M") && has(MALE, gloss) { return Some("M".into()); }
    // a compound takes its head's gender
    let head_id = entry.get("compoundOf").and_then(|c| c.get("head")).filter(|h| crate::types::truthy(Some(h)));
    if let (Some(head_id), Some(by)) = (head_id, by_id) {
        if let Some(head) = by_key(by, head_id) {
            if !std::ptr::eq(head, entry) { return gender_of(head, system, Some(by), Some(values)); }
        }
    }
    // a derivative by its affix, as -chen makes German neuters and -tio Latin feminines
    if let (Some(df), Some(by)) = (entry.derived_from.as_ref().filter(|d| !d.affix.is_empty()), by_id) {
        let affix = df.affix.as_str();
        let base = by.get(df.base.as_str()).copied();
        if affix == "DIM" && includes(values, "N") { return Some("N".into()); }
        if (affix == "DIM" || affix == "AUG" || affix == "COLL") && base.is_some_and(|b| b.pos == "n") { return gender_of(base.unwrap(), system, Some(by), Some(values)); }
        if affix == "AGENT" { return Some(if includes(values, "HUM") { "HUM" } else if includes(values, "AN") { "AN" } else { "M" }.into()); }
        if affix == "ABSTRACT" {
            return if includes(values, "ABS") { Some("ABS".into()) } else if includes(values, "F") { Some("F".into()) }
                else if includes(values, "IN") { Some("IN".into()) } else { values.first().cloned() };
        }
        if affix == "INSTRUMENT" || affix == "PLACE" {
            return Some(if includes(values, "N") { "N" } else if includes(values, "THG") { "THG" } else if includes(values, "IN") { "IN" } else { "M" }.into());
        }
    }
    if system == "sex2" || system == "sex3" {
        if has(FEMALE, gloss) { return Some("F".into()); }
        if has(MALE, gloss) { return Some("M".into()); }
        if has(ANIMATE_GLOSSES, gloss) || entry.domain == "person" || entry.domain == "kinship" { return Some("M".into()); }
        return by_form(entry, values);
    }
    if system == "animacy" {
        return Some(if has(ANIMATE_DOMAINS, &entry.domain) || has(ANIMATE_GLOSSES, gloss) { "AN" } else { "IN" }.into());
    }
    if system == "classes" {
        let c = if has(ANIMATE_GLOSSES, gloss) { Some("HUM") } else if has(LONG_THINGS, gloss) { Some("LNG") } else if has(ROUND_THINGS, gloss) { Some("RND") }
            else { CLASS_OF_DOMAIN.iter().find(|(d, _)| *d == entry.domain).map(|(_, c)| *c) };
        return match c {
            Some(c) if includes(values, c) => Some(c.to_string()),
            _ => Some(values[hash(&format!("class|{}", entry.id)) as usize % values.len()].clone()),
        };
    }
    None
}

/// `byId.get(key)` for a JSON key (`String(key)`, as a Map of string ids only matches a string).
fn by_key<'a>(by: &IndexMap<&str, &'a Entry>, key: &Value) -> Option<&'a Entry> { key.as_str().and_then(|k| by.get(k).copied()) }

/// `nounClassOf(g)`: where the class is marked on the noun, a noun's class is its declension ("nHUM").
pub fn noun_class_of(g: Option<&str>) -> Option<String> { g.filter(|g| !g.is_empty()).map(|g| format!("n{}", g)) }

/// `genderOfClass(cls)`: the noun class a declension is, if it is one.
pub fn gender_of_class(cls: Option<&str>) -> Option<String> {
    let g = cls.filter(|c| c.starts_with('n')).map(|c| &c[1..])?;
    if g.is_empty() { return None; }
    if gender_system("classes").unwrap().values.contains(&g) { Some(g.to_string()) } else { None }
}

/// `/^[vna]x\d+$/.test(String(cls))`: a class of one (a common word's own paradigm).
fn own_paradigm(cls: &Option<Option<String>>) -> bool {
    let Some(Some(c)) = cls else { return false };
    let b = c.as_bytes();
    b.len() >= 3 && matches!(b[0], b'v' | b'n' | b'a') && b[1] == b'x' && b[2..].iter().all(|x| x.is_ascii_digit())
}

/// `assignGenders(entries, system, values, {classPrefix})`: every noun without a gender given one, and where the
/// class is marked on the noun its declension too. None where nothing changed (the JS returns `entries` itself); else
/// each word Borrowed where the JS keeps the same object, Owned where it makes a new one.
pub fn assign_genders<'a>(entries: &'a [Entry], system: &str, values: Option<&[String]>, class_prefix: bool) -> Option<Vec<Cow<'a, Entry>>> {
    let own;
    let values = match values { Some(v) => v, None => { own = default_values(system); &own[..] } };
    if values.is_empty() { return None; }
    let by = by_id(entries);
    let mut changed = false;
    let out: Vec<Cow<Entry>> = entries.iter().map(|e| {
        if e.pos != "n" || crate::types::truthy(e.get("paradigm")) { return Cow::Borrowed(e); }
        let g = gender_of(e, system, Some(&by), Some(values));
        let cls: Option<Option<String>> = if class_prefix && g.as_deref().is_some_and(|g| !g.is_empty()) && !own_paradigm(&e.class) {
            Some(noun_class_of(g.as_deref()))
        } else { e.class.clone() };
        // `g === e.gender && cls === e.class` (an absent gender is undefined, never equal to null)
        let same_g = match (e.get("gender"), &g) { (Some(Value::String(a)), Some(b)) => a == b, (Some(Value::Null), None) => true, _ => false };
        if same_g && cls == e.class { return Cow::Borrowed(e); }
        changed = true;
        let mut n = e.clone();
        n.rest.insert("gender".into(), g.map_or(Value::Null, Value::String));
        n.class = cls;
        Cow::Owned(n)
    }).collect();
    if changed { Some(out) } else { None }
}

/// `pronounGender(entries, system, rng)`: he, she and it as one word or several. Where "she" or "it" is the same
/// word as "he", it takes his form (sameWordAs). Each word Borrowed where the JS keeps the same object.
pub fn pronoun_gender<'a>(entries: &'a [Entry], system: &str, rng: &mut Rng) -> Vec<Cow<'a, Entry>> {
    let Some(he) = entries.iter().find(|e| e.gloss == "he" && e.pos == "pron") else { return entries.iter().map(Cow::Borrowed).collect() };
    let sex = system == "sex2" || system == "sex3";
    let she_own = if sex { rng.bool(0.95) } else { rng.bool(0.12) };
    let it_own = if system == "sex3" { rng.bool(0.9) } else if system == "animacy" { rng.bool(0.7) } else if system == "classes" { rng.bool(0.6) } else { she_own && rng.bool(0.6) };
    let same = |e: &Entry| {
        let mut n = e.clone();
        n.form = he.form.clone();
        n.ipa = he.ipa.clone();
        n.syllables = he.syllables;
        n.rest.insert("sameWordAs".into(), Value::String(he.id.clone()));
        n.class = he.class.clone();
        Cow::Owned(n)
    };
    entries.iter().map(|e| {
        if e.pos != "pron" { return Cow::Borrowed(e); }
        if e.gloss == "she" && !she_own { return same(e); }
        if e.gloss == "it" && !it_own { return same(e); }
        Cow::Borrowed(e)
    }).collect()
}

/// `genderValues(system, count)`: the values a system has, trimmed to `count` for a noun-class system.
pub fn gender_values(system: &str, count: Option<f64>) -> Vec<String> {
    let v = default_values(system);
    match count {
        Some(c) if system == "classes" && c != 0.0 && !c.is_nan() => {
            // v.slice(0, count)
            let c = c.trunc();
            let n = if c < 0.0 { (v.len() as f64 + c).max(0.0) } else { c.min(v.len() as f64) };
            v[..n as usize].to_vec()
        }
        _ => v,
    }
}
