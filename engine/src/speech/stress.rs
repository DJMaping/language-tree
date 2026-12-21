//! js/engine/speech/stress.js: the IPA a voice says, with each word's stress marked by the language's rule.
use crate::features::{parse_word, word_to_ipa_stressed};
use crate::js;
use crate::phonology::phonotactics::{mark_stress, PtView};
use crate::types::{Ph, PhType};
use crate::unicode::{is_mark, nfd};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// The vowel letters a syllable's mark may end on (after NFD and dropping marks).
pub const VOWEL_END: &str = "aeiouy\u{f8}\u{153}\u{25b}\u{254}\u{259}\u{25c}\u{250}\u{251}\u{252}\u{e6}\u{26a}\u{28a}\u{28c}\u{268}\u{26f}\u{264}\u{275}\u{258}\u{289}\u{25e}\u{276}";

fn is_sep_char(c: char) -> bool { matches!(c, '|' | '\u{2016}' | '?' | '!' | '.' | ',') }

/// `String(ipa).split(/(\s+|[|‖?!.,]+)/)`: the pieces and the separators between them, in order.
fn split_keep(s: &str) -> Vec<String> {
    let cs: Vec<char> = s.chars().collect();
    let mut out = vec![];
    let mut last = 0;
    let mut i = 0;
    while i < cs.len() {
        let space = js::is_js_space(cs[i]);
        if space || is_sep_char(cs[i]) {
            let mut j = i;
            while j < cs.len() && (if space { js::is_js_space(cs[j]) } else { is_sep_char(cs[j]) }) { j += 1; }
            out.push(cs[last..i].iter().collect());
            out.push(cs[i..j].iter().collect());
            last = j;
            i = j;
        } else { i += 1; }
    }
    out.push(cs[last..].iter().collect());
    out
}

fn ends_on_vowel(a: &str) -> bool {
    let bare: String = nfd(a).chars().filter(|c| !is_mark(*c)).collect();
    bare.chars().last().map_or(false, |c| VOWEL_END.contains(c))
}

/// `.replace(/([ˈˌ][^ˈˌ]*?)[ˈˌ]/g, (m, a) => ends on a vowel ? a : m)`: of two marks in one syllable, the second goes.
fn one_mark_per_syllable(s: &str) -> String {
    let is_m = |c: char| c == '\u{2c8}' || c == '\u{2cc}';
    let cs: Vec<char> = s.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < cs.len() {
        if is_m(cs[i]) {
            if let Some(q) = (i + 1..cs.len()).find(|&k| is_m(cs[k])) {
                let a: String = cs[i..q].iter().collect();
                if ends_on_vowel(&a) { out += &a; } else { out += &a; out.push(cs[q]); }
                i = q + 1;
                continue;
            }
        }
        out.push(cs[i]);
        i += 1;
    }
    out
}

fn stress_word(w: &str, pt: &PtView) -> String {
    if w.is_empty() || w.chars().all(|c| js::is_js_space(c) || is_sep_char(c)) || w.contains('\u{2c8}') || w.contains('\u{2cc}') { return w.to_string(); }
    let Ok(segs) = parse_word(w) else { return w.to_string() };
    if segs.iter().filter(|p| p.kind == PhType::V).count() < 2 { return w.to_string(); }
    let segs: Vec<Ph> = segs.into_iter().map(Arc::new).collect();
    one_mark_per_syllable(&word_to_ipa_stressed(&mark_stress(&segs, pt, true)))
}

static CACHE: Mutex<Option<HashMap<String, String>>> = Mutex::new(None);

/// `withStress(state, ipa)`: `lang_id` and `pt` are the state's; a missing phonotactics returns the IPA unchanged.
/// Results are cached by `langId|ipa` exactly as the JS caches them (cleared past 5000), so a state whose
/// phonotactics changed under the same id answers from the cache, as in the app.
pub fn with_stress(lang_id: Option<&str>, pt: Option<&PtView>, ipa: &str) -> String {
    let Some(pt) = pt else { return ipa.to_string() };
    if ipa.is_empty() { return ipa.to_string(); }
    let key = format!("{}|{}", lang_id.unwrap_or("undefined"), ipa);
    if let Some(hit) = CACHE.lock().unwrap().as_ref().and_then(|c| c.get(&key)) { return hit.clone(); }
    let out: String = split_keep(ipa).iter().map(|w| stress_word(w, pt)).collect();
    let mut guard = CACHE.lock().unwrap();
    let c = guard.get_or_insert_with(HashMap::new);
    if c.len() > 5000 { c.clear(); }
    c.insert(key, out.clone());
    out
}
