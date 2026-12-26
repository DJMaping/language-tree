//! js/engine/phonology/romanise.js: the conventional spelling, kept apart from the IPA.
use crate::js;
use crate::jsmath;
use crate::types::{Ph, PhType, Phoneme};
use crate::fx::{IndexMap, IndexSet};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// PREFERENCES: base ipa -> Latin spellings, most conventional first.
pub const PREFERENCES: &[(&str, &[&str])] = &[
    ("p", &["p"]),
    ("b", &["b"]),
    ("t", &["t"]),
    ("d", &["d"]),
    ("k", &["k", "c"]),
    ("\u{261}", &["g"]),
    ("q", &["q"]),
    ("\u{294}", &["'", "q"]),
    ("k\u{361}p", &["kp"]),
    ("\u{261}\u{361}b", &["gb"]),
    ("\u{253}", &["b", "bb"]),
    ("\u{257}", &["d", "dd"]),
    ("\u{1d91}", &["dr", "rd"]),
    ("\u{284}", &["j", "dy"]),
    ("\u{260}", &["g", "gg"]),
    ("\u{29b}", &["gq", "g"]),
    ("p\u{361}\u{278}", &["pf"]),
    ("b\u{361}\u{3b2}", &["bv"]),
    ("\u{3b2}", &["v", "bh", "bv"]),
    ("\u{278}", &["f", "ph", "fh"]),
    ("t\u{32a}", &["t", "tt", "th"]),
    ("d\u{32a}", &["d", "dd"]),
    ("n\u{32a}", &["n", "nn", "nh"]),
    ("\u{288}", &["tr", "rt"]),
    ("\u{256}", &["dr", "rd"]),
    ("\u{262}", &["gq", "gg"]),
    ("f", &["f"]),
    ("v", &["v"]),
    ("\u{3b8}", &["th"]),
    ("\u{f0}", &["dh"]),
    ("s", &["s"]),
    ("z", &["z"]),
    ("\u{283}", &["sh"]),
    ("\u{292}", &["zh"]),
    ("\u{282}", &["sh", "sr"]),
    ("\u{290}", &["zh", "zr"]),
    ("\u{255}", &["x", "sy"]),
    ("\u{291}", &["j", "zy"]),
    ("\u{e7}", &["hy"]),
    ("\u{29d}", &["yh"]),
    ("x", &["kh"]),
    ("\u{263}", &["gh"]),
    ("c", &["ty", "ky", "\u{137}"]),
    ("\u{25f}", &["gy", "dy", "\u{123}"]),
    ("\u{3c7}", &["kh"]),
    ("\u{281}", &["gh"]),
    ("\u{127}", &["\u{1e25}", "hh"]),
    ("\u{295}", &["`"]),
    ("h", &["h"]),
    ("\u{266}", &["h"]),
    ("t\u{361}s", &["ts", "z"]),
    ("d\u{361}z", &["dz"]),
    ("t\u{361}\u{283}", &["ch"]),
    ("d\u{361}\u{292}", &["j"]),
    ("t\u{361}\u{255}", &["q", "ch"]),
    ("d\u{361}\u{291}", &["j", "zh"]),
    ("\u{288}\u{361}\u{282}", &["zh", "tr"]),
    ("\u{256}\u{361}\u{290}", &["dr"]),
    ("m", &["m"]),
    ("n", &["n"]),
    ("\u{272}", &["ny"]),
    ("\u{14b}", &["ng"]),
    ("\u{273}", &["nr"]),
    ("\u{274}", &["nq"]),
    ("r", &["r"]),
    ("\u{27e}", &["r"]),
    ("\u{280}", &["rr"]),
    ("\u{27b}", &["r"]),
    ("\u{27d}", &["rd"]),
    ("l", &["l"]),
    ("\u{26d}", &["lr"]),
    ("\u{28e}", &["ly"]),
    ("\u{29f}", &["lg"]),
    ("\u{26c}", &["hl"]),
    ("\u{26e}", &["dl"]),
    ("j", &["y", "j"]),
    ("w", &["w"]),
    ("\u{265}", &["yw"]),
    ("\u{270}", &["gw"]),
    ("\u{28b}", &["v"]),
    ("\u{279}", &["r"]),
    ("i", &["i", "y", "ie"]),
    ("e", &["e", "ei", "eh"]),
    ("a", &["a", "ah", "aa"]),
    ("o", &["o", "oh", "oa"]),
    ("u", &["u", "ou", "oo"]),
    ("\u{268}", &["y", "\u{131}", "ii", "yh"]),
    ("\u{289}", &["\u{fc}", "uu", "uy"]),
    ("\u{26f}", &["\u{131}", "\u{1b0}", "w", "eu"]),
    ("y", &["\u{fc}", "yu", "iu"]),
    ("\u{f8}", &["\u{f6}", "oe", "eo"]),
    ("\u{275}", &["\u{f6}", "\u{1a1}", "oe", "ue"]),
    ("\u{258}", &["\u{eb}", "\u{103}", "eh", "ee"]),
    ("\u{264}", &["\u{1a1}", "\u{eb}", "eu", "uh"]),
    ("\u{259}", &["e", "\u{eb}", "\u{103}", "a"]),
    ("\u{25b}", &["e", "\u{119}", "\u{ea}", "ae"]),
    ("\u{153}", &["\u{f6}", "\u{153}", "oe", "eu"]),
    ("\u{25c}", &["\u{eb}", "\u{103}", "ea"]),
    ("\u{28c}", &["u", "\u{16d}", "\u{e2}", "uh"]),
    ("\u{254}", &["o", "\u{1eb}", "\u{f4}", "aw"]),
    ("\u{251}", &["a", "\u{e2}", "ar"]),
    ("\u{252}", &["o", "\u{1eb}", "au"]),
    ("\u{e4}", &["a", "aa"]),
    ("\u{276}", &["ae", "oe"]),
    ("e\u{31e}", &["e", "\u{117}", "eh", "ea"]),
    ("o\u{31e}", &["o", "\u{e5}", "oh", "oa"]),
    ("\u{f8}\u{31e}", &["\u{f6}", "oe", "eo"]),
    ("\u{264}\u{31e}", &["\u{1a1}", "eu", "uh"]),
    ("\u{275}\u{31e}", &["\u{f6}", "ue", "oe"]),
];

/// The preferences for a base ipa (`PREFERENCES[base]`).
pub fn prefs(base: &str) -> Option<&'static [&'static str]> {
    PREFERENCES.iter().find(|(k, _)| *k == base).map(|(_, v)| *v)
}

/// SUPRASEGMENTAL_MARKS, the character class's source: tone letters ˥..˩, length, aspiration, ejective,
/// palatalisation, labialisation, nasalisation, and the combining creaky, advanced, voiceless, voiced, less rounded
/// and lowered marks.
pub const SUPRASEGMENTAL_SOURCE: &str = "[\u{2e5}-\u{2e9}\u{2d0}\u{2b0}\u{2bc}\u{2b2}\u{2b7}\u{303}\u{330}\u{31f}\u{325}\u{32c}\u{339}\u{31e}]";

/// Whether a character is in SUPRASEGMENTAL_MARKS (read off [`SUPRASEGMENTAL_SOURCE`]: one range, then singles).
pub fn is_suprasegmental(c: char) -> bool {
    let inner: Vec<char> = SUPRASEGMENTAL_SOURCE.chars().collect();
    let inner = &inner[1..inner.len() - 1];
    (c >= inner[0] && c <= inner[2]) || inner[3..].contains(&c)
}

pub const SOFT_LETTER: [(&str, &str); 8] = [("n", "\u{144}"), ("s", "\u{15b}"), ("z", "\u{17a}"), ("c", "\u{107}"), ("r", "\u{155}"), ("l", "\u{13a}"), ("t", "\u{165}"), ("d", "\u{10f}")];
const MOD_SPELLING: [(&str, &str); 4] = [("aspirated", "h"), ("glottalised", "'"), ("palatalised", "y"), ("labialised", "w")];
const COMBINING_TILDE: &str = "\u{303}";
const MACRON: &str = "\u{304}";
/// grave, macron, acute, circumflex
pub const TONE_MARKS_ORTHO: [&str; 4] = ["\u{300}", "\u{304}", "\u{301}", "\u{302}"];

/// `withMark(letters, mark)`: the mark after the first UTF-16 unit.
fn with_mark(letters: &str, mark: &str) -> String {
    if mark.is_empty() || letters.is_empty() { return letters.to_string(); }
    format!("{}{}{}", js::slice16(letters, 0, Some(1)), mark, js::slice16(letters, 1, None))
}

fn base_ipa(ph: &Phoneme) -> String { ph.ipa.chars().filter(|c| !is_suprasegmental(*c)).collect() }

fn mod_on(ph: &Phoneme, feat: &str) -> bool {
    ph.cons().map_or(false, |c| match feat { "aspirated" => c.aspirated, "glottalised" => c.glottalised, "palatalised" => c.palatalised, "labialised" => c.labialised, _ => false })
}

fn apply_mods(letters: &str, ph: &Phoneme) -> String {
    let mut out = letters.to_string();
    if ph.kind == PhType::C {
        for (feat, mark) in MOD_SPELLING { if mod_on(ph, feat) { out += mark; } }
    } else if ph.vow().map_or(false, |v| v.nasal) {
        out = with_mark(&out, COMBINING_TILDE);
    }
    out
}

fn complexity(ph: &Phoneme) -> f64 {
    let mut n = js::len16(&ph.ipa) as f64;
    if ph.kind == PhType::C { for (feat, _) in MOD_SPELLING { if mod_on(ph, feat) { n += 2.0; } } }
    let long = ph.vow().map_or(false, |v| v.long) || ph.cons().map_or(false, |c| c.long);
    if long { n += 1.0; }
    n
}

/// A romanisation: `{map, spell, toneMark, scheme}` without the function (spell is [`Romanisation::spell`]).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Romanisation {
    #[serde(with = "crate::js::map_entries")]
    pub map: IndexMap<String, String>,
    /// tone (a number) -> its mark, a JS Map
    #[serde(rename = "toneMark")]
    pub tone_mark: Vec<(f64, String)>,
    pub scheme: String,
}

impl Romanisation {
    /// From a state's exported romanisation (`{map: [[k, v]...], toneMark: [[t, m]...], scheme}`).
    pub fn from_value(v: &Value) -> Option<Romanisation> {
        let pairs = |x: Option<&Value>| -> Vec<(Value, Value)> {
            x.and_then(|a| a.as_array()).map(|a| a.iter().filter_map(|p| { let p = p.as_array()?; Some((p.first()?.clone(), p.get(1)?.clone())) }).collect()).unwrap_or_default()
        };
        if !v.is_object() { return None; }
        Some(Romanisation {
            map: pairs(v.get("map")).into_iter().filter_map(|(k, v)| Some((k.as_str()?.to_string(), v.as_str()?.to_string()))).collect(),
            tone_mark: pairs(v.get("toneMark")).into_iter().filter_map(|(k, v)| Some((k.as_f64()?, v.as_str()?.to_string()))).collect(),
            scheme: v.get("scheme").and_then(|s| s.as_str()).unwrap_or("default").to_string(),
        })
    }

    fn tone_mark_of(&self, t: f64) -> Option<&str> { self.tone_mark.iter().find(|(k, _)| *k == t).map(|(_, m)| m.as_str()) }

    /// `spell(word)`.
    pub fn spell(&self, word: &[Ph]) -> String {
        let mut s = String::new();
        for ph in word {
            let out = self.map.get(&ph.ipa).cloned().unwrap_or_else(|| fallback_spell(ph, &self.map));
            let tone = ph.vow().and_then(|v| v.tone).filter(|t| *t != 0.0 && !t.is_nan());
            if let Some(t) = tone {
                let mark = self.tone_mark_of(t).map(|m| m.to_string()).unwrap_or_else(|| {
                    (if t <= 2.0 { TONE_MARKS_ORTHO[0] } else if t >= 4.0 { TONE_MARKS_ORTHO[2] } else { TONE_MARKS_ORTHO[1] }).to_string()
                });
                let c0 = js::char_code_at(&mark, 0);
                if !mark.is_empty() && c0.map_or(false, |c| (0x300..=0x36f).contains(&c)) { s += &with_mark(&out, &mark); } else { s += &out; s += &mark; }
            } else {
                s += &out;
            }
        }
        s
    }
}

fn fallback_spell(ph: &Phoneme, map: &IndexMap<String, String>) -> String {
    let base = base_ipa(ph);
    if let Some(m) = map.get(&base) { return apply_mods(m, ph); }
    if let Some(p) = prefs(&base) { return apply_mods(p[0], ph); }
    ph.ipa.clone()
}

/// `buildRomanisation(inventory, {name})`.
pub fn build_romanisation(consonants: &[Ph], vowels: &[Ph], name: Option<&str>) -> Romanisation {
    let mut map: IndexMap<String, String> = IndexMap::default();
    let mut claimed: IndexSet<String> = IndexSet::default();
    let all: Vec<&Ph> = consonants.iter().chain(vowels.iter()).collect();
    let own = |ph: &Phoneme| -> f64 {
        if ph.ipa == "\u{27e}" { -1.0 } else if prefs(&base_ipa(ph)).and_then(|p| p.first()) == Some(&ph.ipa.as_str()) { 0.0 } else { 1.0 }
    };
    let mut ordered = all.clone();
    ordered.sort_by(|a, b| js::ord(js::or_cmp(complexity(a) - complexity(b), || own(a) - own(b))));

    for ph in ordered {
        let base = base_ipa(ph);
        let pv: Vec<String> = match prefs(&base) { Some(p) => p.iter().map(|s| s.to_string()).collect(), None => vec![base.clone()] };
        let mut letters: Option<String> = None;
        for p in &pv {
            let w = apply_mods(p, ph);
            if !claimed.contains(&w) { letters = Some(w); break; }
        }
        if letters.is_none() && ph.cons().map_or(false, |c| c.palatalised) {
            let mut unpal = (**ph).clone();
            if let crate::types::Features::C(c) = &mut unpal.f { c.palatalised = false; }
            let plain = apply_mods(&pv[0], &unpal);
            let soft = SOFT_LETTER.iter().find(|(k, _)| *k == plain).map(|(_, v)| v.to_string());
            letters = [Some(format!("{}j", plain)), soft, Some(format!("{}'", plain))].into_iter().flatten()
                .find(|d| !d.is_empty() && !claimed.contains(d));
        }
        if letters.is_none() {
            let base = apply_mods(&pv[0], ph);
            let devices: Vec<String> = if js::len16(&base) == 1 {
                vec![format!("{0}{0}", base), format!("{}h", base), format!("{}y", base), format!("{}w", base), format!("h{}", base), format!("{}'", base)]
            } else {
                vec![format!("{}h", base), format!("{}y", base), format!("{}w", base), format!("h{}", base), format!("{}'", base)]
            };
            letters = devices.into_iter().find(|d| !claimed.contains(d));
            if letters.is_none() {
                let mut n = 2;
                let mut cand = format!("{}{}", base, n);
                while claimed.contains(&cand) { n += 1; cand = format!("{}{}", base, n); }
                letters = Some(cand);
            }
        }
        let letters = letters.unwrap();
        claimed.insert(letters.clone());
        map.insert(ph.ipa.clone(), letters);
    }

    let vf = |p: &Ph| p.vow().cloned();
    let tonal = vowels.iter().any(|v| v.vow().map_or(false, |f| f.tone.map_or(false, |t| t != 0.0 && !t.is_nan())));
    for ph in vowels {
        let Some(f) = vf(ph) else { continue };
        if !f.long { continue; }
        let short = vowels.iter().find(|v| v.vow().map_or(false, |g| !g.long && g.height == f.height && g.back == f.back && g.round == f.round && g.nasal == f.nasal));
        if let Some(base) = short.and_then(|s| map.get(&s.ipa)).filter(|b| !b.is_empty()).cloned() {
            map.insert(ph.ipa.clone(), if js::len16(&base) == 1 || tonal { format!("{0}{0}", base) } else { with_mark(&base, MACRON) });
        }
    }
    for ph in vowels {
        let Some(f) = vf(ph) else { continue };
        if !f.nasal { continue; }
        let oral = vowels.iter().find(|v| v.vow().map_or(false, |g| !g.nasal && g.height == f.height && g.back == f.back && g.round == f.round && g.long == f.long));
        if let Some(base) = oral.and_then(|s| map.get(&s.ipa)).filter(|b| !b.is_empty()).cloned() {
            map.insert(ph.ipa.clone(), with_mark(&base, COMBINING_TILDE));
        }
    }
    let toned = |t: Option<f64>| t.map_or(false, |t| t != 0.0 && !t.is_nan());
    for ph in vowels {
        let Some(f) = vf(ph) else { continue };
        if !toned(f.tone) { continue; }
        let toneless = vowels.iter().find(|v| v.vow().map_or(false, |g| !toned(g.tone) && g.height == f.height && g.back == f.back && g.round == f.round && g.long == f.long && g.nasal == f.nasal));
        if let Some(base) = toneless.and_then(|s| map.get(&s.ipa)).filter(|b| !b.is_empty()).cloned() {
            map.insert(ph.ipa.clone(), base);
        }
    }
    let mut tones: Vec<f64> = vec![];
    for v in vowels { if let Some(t) = v.vow().and_then(|f| f.tone) { if toned(Some(t)) && !tones.contains(&t) { tones.push(t); } } }
    tones.sort_by(|a, b| js::ord(a - b));
    let tone_mark = tones.iter().enumerate().map(|(i, t)| (*t, TONE_MARKS_ORTHO.get(i).map_or_else(|| js::num_to_string(*t), |m| m.to_string()))).collect();
    Romanisation { map, tone_mark, scheme: name.filter(|n| !n.is_empty()).unwrap_or("default").to_string() }
}

// ---------------------------------------------------------------------------------------------------------------
// Frozen spelling
// ---------------------------------------------------------------------------------------------------------------

/// `spellEntry(state, entry)`: the frozen spelling if the state has one for the entry, else the current mapping's.
pub fn spell_entry(spellings: Option<&IndexMap<String, String>>, romanisation: &Romanisation, id: &str, form: &[Ph]) -> String {
    if let Some(s) = spellings.and_then(|m| m.get(id)) { return s.clone(); }
    romanisation.spell(form)
}

/// `freezeSpellings(entries, romanisation)`: id -> spelling.
pub fn freeze_spellings<'a>(entries: impl IntoIterator<Item = (&'a str, &'a [Ph])>, romanisation: &Romanisation) -> IndexMap<String, String> {
    let mut out = IndexMap::default();
    for (id, form) in entries { out.insert(id.to_string(), romanisation.spell(form)); }
    out
}

fn edit_distance(a: &str, b: &str) -> f64 {
    let (a, b) = (js::to16(a), js::to16(b));
    let (m, n) = (a.len(), b.len());
    if m == 0 { return n as f64; }
    if n == 0 { return m as f64; }
    let mut prev: Vec<f64> = (0..=n).map(|j| j as f64).collect();
    for i in 1..=m {
        let mut cur = vec![i as f64; n + 1];
        for j in 1..=n {
            cur[j] = jsmath::min(jsmath::min(prev[j] + 1.0, cur[j - 1] + 1.0), prev[j - 1] + if a[i - 1] == b[j - 1] { 0.0 } else { 1.0 });
        }
        prev = cur;
    }
    prev[n]
}

/// One entry as orthographicDepth reads it.
#[derive(Clone, Debug)]
pub struct DepthEntry { pub id: String, pub form: Vec<Ph>, pub ipa: Option<String>, pub gloss: Option<String>, pub retired: bool, pub paradigm: bool }

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DepthExample {
    pub written: String,
    pub spoken: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ipa: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gloss: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Depth { pub words: f64, pub mismatched: f64, pub depth: f64, pub mean_distance: f64, pub frozen_at: Option<f64>, pub examples: Vec<DepthExample> }

/// `orthographicDepth(state, {examples})` (JS default 8). None where the JS returns null.
pub fn orthographic_depth(romanisation: Option<&Romanisation>, phonemic: Option<&Romanisation>, spellings: Option<&IndexMap<String, String>>,
    entries: &[DepthEntry], frozen_at: Option<f64>, examples: usize) -> Option<Depth> {
    let (rom, phon) = (romanisation?, phonemic?);
    let live: Vec<&DepthEntry> = entries.iter().filter(|e| !e.retired && !e.paradigm).collect();
    if live.is_empty() { return None; }
    let (mut mismatched, mut distance) = (0.0, 0.0);
    let mut shown = vec![];
    for e in &live {
        let written = spell_entry(spellings, rom, &e.id, &e.form);
        let spoken = phon.spell(&e.form);
        if written == spoken { continue; }
        mismatched += 1.0;
        distance += edit_distance(&written, &spoken) / jsmath::max(jsmath::max(js::len16(&written) as f64, js::len16(&spoken) as f64), 1.0);
        if shown.len() < examples { shown.push(DepthExample { written, spoken, ipa: e.ipa.clone(), gloss: e.gloss.clone() }); }
    }
    Some(Depth {
        words: live.len() as f64,
        mismatched,
        depth: mismatched / live.len() as f64,
        mean_distance: if mismatched != 0.0 { distance / mismatched } else { 0.0 },
        frozen_at,
        examples: shown,
    })
}

/// `formatRomanisation(rom, inventory)`.
pub fn format_romanisation(rom: &Romanisation, consonants: &[Ph], vowels: &[Ph]) -> String {
    let mut rows = vec![];
    for ph in consonants.iter().chain(vowels.iter()) {
        if let Some(l) = rom.map.get(&ph.ipa) { if !l.is_empty() && *l != ph.ipa { rows.push(format!("{}={}", ph.ipa, l)); } }
    }
    rows.join("  ")
}
