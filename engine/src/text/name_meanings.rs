//! js/engine/text/name-meanings.js: a canon place name read in its language's sounds, split where it can be into the
//! language's own words of place ("ford of the oxen", "smoky bay"). TOPONYMIC is generated from the JS
//! (scripts/engine-parity/gen-text-data.mjs).
use crate::js::to_fixed;
use crate::jsmath;
use crate::types::{truthy, Entry, LangState, Ph, Syntax};
use crate::fx::IndexMap;

include!("name_meanings_data.rs");

const CLIP: f64 = 0.6;
const LEFT: f64 = 1.4;
const SUB: f64 = 0.9;

/// One word of a name as places.js readName gives it: `{text, form, translated?}` (the rest is not read here).
#[derive(Clone, Debug, PartialEq)]
pub struct NamePart {
    pub text: String,
    pub form: Vec<Ph>,
    /// the English gloss a word was put into the language's own word for (truthy when Some and not empty)
    pub translated: Option<String>,
}

/// One piece of a name's meaning.
#[derive(Clone, Debug, PartialEq)]
pub enum Piece<'a> {
    /// `{translated, text}`: a word put into the language's own word for it
    Translated { translated: String, text: String },
    /// `{at, len, entry, whole, diff, text}`: a word of the language, whole or its start, with `diff` sounds different
    Word { at: f64, len: f64, entry: &'a Entry, whole: bool, diff: f64, text: String },
}

impl<'a> Piece<'a> {
    pub fn entry(&self) -> Option<&'a Entry> { if let Piece::Word { entry, .. } = self { Some(entry) } else { None } }
}

/// What `nameMeaning` returns: `{pieces, score, covered}`.
#[derive(Clone, Debug, PartialEq)]
pub struct NameMeaning<'a> { pub pieces: Vec<Piece<'a>>, pub score: f64, pub covered: f64 }

/// One word of the index: `{e, ipa, core}`.
#[derive(Clone, Debug)]
pub struct Indexed<'a> { pub e: &'a Entry, pub ipa: Vec<String>, pub core: bool }

/// The language's words, by their first sound, longest first (a JS Map, in insertion order).
pub type Index<'a> = IndexMap<String, Vec<Indexed<'a>>>;

/// `s.replace(/\s*\(.*\)$/, '')`: a gloss's bracketed note at its end, and the space before it, taken off.
pub fn strip_note(s: &str) -> String {
    if !s.ends_with(')') { return s.to_string(); }
    let line_end = |c: char| matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}');
    // the first "(" with no line terminator after it and the final ")" after it
    for (j, c) in s.char_indices() {
        if c != '(' { continue; }
        if j + 1 >= s.len() || s[j + 1..].chars().any(line_end) { continue; }
        // `.*` must leave a ")" for the end: the final ")" lies after this "("
        let mut i = j;
        while let Some(p) = s[..i].chars().next_back() { if crate::js::is_js_space(p) { i -= p.len_utf8(); } else { break; } }
        return s[..i].to_string();
    }
    s.to_string()
}

/// `/^(one who|the act of|thing for|place of|of or like|without|little|great) |collectively|again and again|\(archaic\)/`
fn derived_gloss(g: &str) -> bool {
    ["one who ", "the act of ", "thing for ", "place of ", "of or like ", "without ", "little ", "great "].iter().any(|p| g.starts_with(p))
        || g.contains("collectively") || g.contains("again and again") || g.contains("(archaic)")
}

/// `indexOf(state)` (the JS caches it per state; this builds it).
pub fn index_of(entries: &[Entry]) -> Index<'_> {
    let mut by: Index = IndexMap::default();
    let mut seen = crate::fx::HashSet::default();
    for e in entries {
        let born = e.get("born");
        if e.retired() || truthy(e.get("paradigm")) || e.derived_from.is_some() || e.form.len() < 2 || !(e.pos == "n" || e.pos == "adj")
            || !TOPONYMIC.contains(&strip_note(&e.gloss).as_str()) || born.is_some_and(|b| !b.is_null())
            || (e.domain == "body" && !(e.gloss == "mouth" || e.gloss == "head"))
            || derived_gloss(&e.gloss) { continue; }
        let ipa: Vec<String> = e.form.iter().map(|p| p.ipa.clone()).collect();
        let key = format!("{}|{}", ipa.concat(), e.gloss);
        if !seen.insert(key) { continue; }
        by.entry(ipa[0].clone()).or_default().push(Indexed { e, ipa, core: e.core });
    }
    for list in by.values_mut() {
        list.sort_by(|a, b| crate::js::ord(crate::js::or_cmp(b.ipa.len() as f64 - a.ipa.len() as f64, || b.core as u8 as f64 - a.core as u8 as f64)));
    }
    by
}

/// `/[aeiouyæøœɑɒɔəɛɜɞɤɨɪʉʊʌɯɐ]/.test(ipa)`
fn is_vowel(ipa: &str) -> bool { ipa.chars().any(|c| "aeiouyæøœɑɒɔəɛɜɞɤɨɪʉʊʌɯɐ".contains(c)) }

#[derive(Clone)]
struct Best<'a> { cost: f64, pieces: Vec<(usize, usize, &'a Entry, bool, f64)> }

/// One word of a name split into words: the cheapest cover, by dynamic programming over the sounds.
fn split<'a>(sounds: &[String], by: &Index<'a>) -> Option<Best<'a>> {
    let n = sounds.len();
    let mut best: Vec<Option<Best<'a>>> = vec![None; n + 1];
    best[0] = Some(Best { cost: 0.0, pieces: vec![] });
    for i in 0..n {
        let Some(here) = best[i].clone() else { continue };
        // a sound left over (a linking vowel, an ending)
        let skip = here.cost + LEFT;
        if best[i + 1].as_ref().is_none_or(|b| skip < b.cost) { best[i + 1] = Some(Best { cost: skip, pieces: here.pieces.clone() }); }
        let Some(list) = by.get(&sounds[i]) else { continue };
        for w in list {
            let mut len = w.ipa.len().min(n - i);
            while len >= 2 {
                let whole = len == w.ipa.len();
                if len < 3 && !(whole && w.core) { len -= 1; continue; }
                let mut diff = 0.0;
                let mut k = 0;
                while k < len && diff < 2.0 { if w.ipa[k] != sounds[i + k] { diff += 1.0; } k += 1; }
                if diff > 1.0 || (diff != 0.0 && len < 4) { len -= 1; continue; }
                if !w.ipa[..len].iter().any(|p| is_vowel(p)) { len -= 1; continue; }
                let cost = here.cost + (if whole { 0.0 } else { CLIP }) + diff * SUB;
                if best[i + len].as_ref().is_none_or(|b| cost < b.cost) {
                    let mut pieces = here.pieces.clone();
                    pieces.push((i, len, w.e, whole, diff));
                    best[i + len] = Some(Best { cost, pieces });
                }
                len -= 1;
            }
        }
    }
    best.pop().flatten()
}

/// `nameMeaning(parts, state)`: what a name means in a language, if anything (None where it splits into nothing or
/// into more than three words).
pub fn name_meaning<'a>(parts: &[NamePart], state: &'a LangState) -> Option<NameMeaning<'a>> {
    name_meaning_in(parts, &index_of(&state.entries))
}

/// `nameMeaning` over an index already built (`index_of`), as the JS's cache gives it.
pub fn name_meaning_in<'a>(parts: &[NamePart], by: &Index<'a>) -> Option<NameMeaning<'a>> {
    let mut pieces: Vec<Piece<'a>> = vec![];
    let (mut sounds, mut covered, mut cost) = (0.0f64, 0.0f64, 0.0f64);
    for p in parts {
        let ipa: Vec<String> = p.form.iter().map(|ph| ph.ipa.clone()).collect();
        sounds += ipa.len() as f64;
        if let Some(t) = p.translated.as_ref().filter(|t| !t.is_empty()) {
            pieces.push(Piece::Translated { translated: t.clone(), text: p.text.clone() });
            covered += ipa.len() as f64;
            continue;
        }
        let Some(b) = split(&ipa, by) else { continue };
        cost += b.cost;
        for (at, len, entry, whole, diff) in b.pieces {
            pieces.push(Piece::Word { at: at as f64, len: len as f64, entry, whole, diff, text: ipa[at..at + len].concat() });
            covered += len as f64;
        }
    }
    if pieces.is_empty() || sounds == 0.0 { return None; }
    let words = pieces.iter().filter(|x| x.entry().is_some()).count() as f64;
    if words > 3.0 { return None; }
    let score = jsmath::max(0.0, 1.0 - cost / (sounds * LEFT) - jsmath::max(0.0, words - 2.0) * 0.25) * jsmath::pow(covered / sounds, 2.0);
    Some(NameMeaning {
        pieces,
        score: crate::js::str_to_num(&to_fixed(score, 2)),
        covered: crate::js::str_to_num(&to_fixed(covered / sounds, 2)),
    })
}

/// `meaningText(m, state)`: the meaning in English, modifier and head in English's order ("white hill").
pub fn meaning_text(m: &NameMeaning, state: &LangState) -> String { meaning_text_with(m, state.syntax.as_ref()) }

/// `meaningText` given the language's syntax.
pub fn meaning_text_with(m: &NameMeaning, syntax: Option<&Syntax>) -> String {
    let glosses: Vec<String> = m.pieces.iter().map(|x| match x {
        Piece::Translated { translated, .. } => translated.clone(),
        Piece::Word { entry, .. } => strip_note(&entry.gloss),
    }).filter(|g| !g.is_empty()).collect();
    if glosses.len() < 2 { return glosses.concat(); }
    // a language with its adjectives after the noun puts the head first ("hill white"), so English reads it backwards
    let head_first = syntax.is_some_and(|s| s.adjective == "NAdj");
    if head_first { glosses.iter().rev().cloned().collect::<Vec<_>>().join(" ") } else { glosses.join(" ") }
}
