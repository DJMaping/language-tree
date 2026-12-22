//! js/engine/script/write.js: writing a word in a script (which signs, in which order, with which marks), and
//! laying a written word or phrase out as SVG.
//!
//! The stage is the JSON object as data/scripts.json (or the build) has it. A written sign refers to its sign by
//! index into `stage.signs`.
use super::adopt::{base, first_syllable};
use super::joining::forms_of_word;
use super::obj::js_string;
use super::strokes::hydrated_path;
use crate::features::{parse_word, MANNERS, PLACES};
use crate::js::{num_to_string, to16, to_fixed};
use crate::jsmath;
use crate::phonology::phonotactics::{syllabify, PtView};
use crate::types::{truthy, Features, Ph, PhType, Phoneme};
use crate::fx::IndexMap;
use serde_json::{json, Map, Value};
use std::cell::{OnceCell, RefCell};
use crate::fx::HashMap;
use std::sync::Arc;

/// One written sign: `{sign, reading, bare?, mark?, capital?}` (keys in that order).
#[derive(Clone, Debug, PartialEq)]
pub struct W { pub sign: Option<usize>, pub reading: String, pub bare: bool, pub mark: Option<String>, pub capital: bool }
impl W {
    fn new(sign: Option<usize>, reading: &str) -> W { W { sign, reading: reading.to_string(), bare: false, mark: None, capital: false } }
    /// As JSON, the sign as its index.
    pub fn to_value(&self) -> Value {
        let mut m = Map::new();
        m.insert("sign".into(), self.sign.map_or(Value::Null, |i| json!(i)));
        m.insert("reading".into(), json!(self.reading));
        if self.bare { m.insert("bare".into(), json!(true)); }
        if let Some(k) = &self.mark { m.insert("mark".into(), json!(k)); }
        if self.capital { m.insert("capital".into(), json!(true)); }
        Value::Object(m)
    }
}

fn key_of(v: &Value) -> String { match v { Value::String(s) => s.clone(), other => js_string(Some(other)) } }

/// A stage made ready for writing: the maps `writeWord` builds from its signs (built once here; the JS builds the
/// same maps on every call), and the logographic sound-signs (the JS keeps them per stage).
pub struct StageCtx<'a> {
    pub stage: &'a Value,
    pub signs: &'a [Value],
    by_sound: IndexMap<String, usize>,
    by_syllable: IndexMap<String, usize>,
    by_word: IndexMap<String, usize>,
    by_id: IndexMap<String, usize>,
    sound_signs: OnceCell<IndexMap<String, usize>>,
}

const NO_SIGNS: &[Value] = &[];

impl<'a> StageCtx<'a> {
    pub fn new(stage: &'a Value) -> StageCtx<'a> {
        let signs: &[Value] = stage.get("signs").and_then(|x| x.as_array()).map(|a| a.as_slice()).unwrap_or(NO_SIGNS);
        let index = |k: &str| { let mut m = IndexMap::default(); for (i, s) in signs.iter().enumerate() { if let Some(v) = s.get("value").and_then(|v| v.get(k)).filter(|v| truthy(Some(v))) { m.insert(key_of(v), i); } } m };
        let mut by_id = IndexMap::default();
        for (i, s) in signs.iter().enumerate() { by_id.insert(js_string(s.get("id")), i); }
        StageCtx { stage, signs, by_sound: index("sound"), by_syllable: index("syllable"), by_word: index("word"), by_id, sound_signs: OnceCell::new() }
    }
    fn typ(&self) -> Option<&str> { self.stage.get("type").and_then(|t| t.as_str()) }
    fn sign_value(&self, i: usize, k: &str) -> Option<&Value> { self.signs[i].get("value").and_then(|v| v.get(k)) }
    fn sound_signs(&self) -> &IndexMap<String, usize> {
        self.sound_signs.get_or_init(|| {
            let mut m = IndexMap::default();
            for (i, s) in self.signs.iter().enumerate() {
                let v = s.get("value");
                let Some(reading) = v.and_then(|v| v.get("reading")).filter(|r| truthy(Some(r))) else { continue };
                if truthy(v.and_then(|v| v.get("archaic"))) { continue; }
                let Ok(p) = parse_word(&js_string(Some(reading))) else { continue };
                let f = first_syllable(&p).cv;
                if !m.contains_key(&f) { m.insert(f, i); }
            }
            m
        })
    }
}

/// The signs for a word. `form` is the word's phonemes; `concept` its gloss, for a word-sign; `pt` the phonotactics
/// (None: the default). `capital` sets the first sign in its capital form where the script has two cases.
pub fn write_word(cx: &StageCtx, form: &[Ph], concept: Option<&str>, pt: Option<&PtView>, capital: bool, domain: Option<&str>) -> Vec<W> {
    let concept = concept.filter(|c| !c.is_empty());
    let stage = cx.stage;
    let mut out: Vec<W> = vec![];
    let default_pt = PtView::default_pt();
    let pt = pt.unwrap_or(&default_pt);
    match cx.typ() {
        Some("hieroglyphic") => {
            let by_id = &cx.by_id;
            let mark = stage.get("logoMark").filter(|m| m.is_string()).and_then(|m| by_id.get(m.as_str().unwrap()).copied());
            let own = concept.and_then(|c| (0..cx.signs.len()).find(|&i| cx.sign_value(i, "word").and_then(|w| w.as_str()) == Some(c)));
            if let Some(own) = own {
                let mut v = vec![W::new(Some(own), "word")];
                if let Some(m) = mark { v.push(W::new(Some(m), "stroke")); }
                return v;
            }
            let mut cons: IndexMap<String, usize> = IndexMap::default();
            if let Some(cs) = stage.get("consonantSigns").and_then(|c| c.as_object()) {
                for (c, id) in cs { if let Some(&i) = by_id.get(&js_string(Some(id))) { cons.insert(c.clone(), i); } }
            }
            for p in form {
                if p.kind == PhType::V { continue; }
                let c = base(&p.ipa);
                let sign = cons.get(&c).copied().or_else(|| nearest_by(&c, &cons));
                if sign.is_some() { out.push(W::new(sign, &c)); }
            }
            let det = match domain {
                Some(d) if !d.is_empty() => stage.get("determinatives").and_then(|x| x.get(d)).filter(|x| truthy(Some(x))).and_then(|id| by_id.get(&js_string(Some(id))).copied()),
                _ => None,
            };
            if let Some(d) = det { out.push(W::new(Some(d), "determinative")); }
            if out.is_empty() {
                let first = form.iter().find(|p| p.kind != PhType::V);
                if let Some((_, &any)) = cons.iter().next() { out.push(W::new(Some(any), &first.map_or("vowel".to_string(), |p| base(&p.ipa)))); }
            }
            out
        }
        Some("logographic") => {
            let sign_of = |g: &str| (0..cx.signs.len()).find(|&i| cx.sign_value(i, "word").and_then(|w| w.as_str()) == Some(g))
                .or_else(|| (0..cx.signs.len()).find(|&i| cx.signs[i].get("loans").and_then(|l| l.as_array()).map_or(false, |l| l.iter().any(|x| x.as_str() == Some(g)))));
            if let Some(own) = concept.and_then(|c| sign_of(c)) { return vec![W::new(Some(own), "word")]; }
            if let Some(parts) = concept.and_then(|c| stage.get("derived").and_then(|d| d.get(c))).filter(|p| truthy(Some(p))).and_then(|p| p.as_array()) {
                let w: Vec<Option<usize>> = parts.iter().map(|g| g.as_str().and_then(|g| sign_of(g))).collect();
                if w.iter().all(|x| x.is_some()) { return w.into_iter().map(|s| W::new(s, "word")).collect(); }
            }
            let by_syl = cx.sound_signs();
            for syl in syllabify(form, pt) {
                let segs: Vec<Ph> = syl.onset.iter().chain(syl.nucleus.iter()).chain(syl.coda.iter()).cloned().collect();
                let cv = first_syllable(&segs).cv;
                let sign = by_syl.get(&cv).copied().or_else(|| nearest_by(&cv, by_syl));
                if sign.is_some() { out.push(W::new(sign, &cv)); }
            }
            out
        }
        Some(t @ ("pictographic" | "logosyllabic")) => {
            if let Some(c) = concept { if let Some(&i) = cx.by_word.get(c) { return vec![W::new(Some(i), "word")]; } }
            if t == "pictographic" { return vec![]; }
            for syl in syllabify(form, pt) {
                let segs: Vec<Ph> = syl.onset.iter().chain(syl.nucleus.iter()).chain(syl.coda.iter()).cloned().collect();
                let cv = first_syllable(&segs).cv;
                let sign = cx.by_syllable.get(&cv).copied().or_else(|| nearest_by(&cv, &cx.by_syllable));
                if sign.is_some() { out.push(W::new(sign, &cv)); }
            }
            out
        }
        t => {
            let sounds: Vec<(String, bool)> = form.iter().map(|p| (base(&p.ipa), p.kind == PhType::V)).collect();
            let by_sound = &cx.by_sound;
            let spell = |ipa: &str| -> Vec<W> {
                let parts = if by_sound.contains_key(ipa) { None } else { stage.get("digraphs").and_then(|d| d.get(&strip(ipa))).filter(|x| truthy(Some(x))) };
                match parts {
                    Some(p) => p.as_array().map(|a| a.iter().map(|q| { let q = js_string(Some(q)); W::new(by_sound.get(&q).copied().or_else(|| nearest_by(&q, by_sound)), ipa) }).collect()).unwrap_or_default(),
                    None => vec![W::new(by_sound.get(ipa).copied().or_else(|| nearest_by(ipa, by_sound)), ipa)],
                }
            };
            if t == Some("abjad") {
                for (ipa, vowel) in &sounds { if !vowel { out.extend(spell(ipa)); } }
            } else if t == Some("abugida") {
                let inherent = stage.get("inherent");
                for i in 0..sounds.len() {
                    let (ipa, vowel) = &sounds[i];
                    if *vowel {
                        if i > 0 && !sounds[i - 1].1 && !out.is_empty() {
                            if inherent.and_then(|x| x.as_str()) != Some(ipa.as_str()) { let n = out.len() - 1; out[n].mark = Some(ipa.clone()); }
                            continue;
                        }
                        out.push(W::new(by_sound.get(ipa).copied().or_else(|| nearest_by(ipa, by_sound)), ipa));
                    } else {
                        let next = sounds.get(i + 1);
                        let mut w = W::new(by_sound.get(ipa).copied().or_else(|| nearest_by(ipa, by_sound)), ipa);
                        w.bare = next.map_or(true, |n| !n.1);
                        out.push(w);
                    }
                }
            } else {
                for (ipa, _) in &sounds { out.extend(spell(ipa)); }
            }
            out.retain(|x| x.sign.is_some());
            if capital && !out.is_empty() && truthy(cx.signs[out[0].sign.unwrap()].get("upperPath")) { out[0].capital = true; }
            out
        }
    }
}

/// `/[ʲʷʰʼ̃ː]/gu` removed.
pub fn strip(s: &str) -> String { s.chars().filter(|c| !matches!(c, 'ʲ' | 'ʷ' | 'ʰ' | 'ʼ' | '\u{303}' | 'ː')).collect() }

fn fold_char(c: char) -> &'static str {
    match c {
        'ɓ' => "b", 'ɗ' => "d", 'ɠ' => "ɡ", 'ɖ' => "d", 'ʈ' => "t", 'ɳ' => "n", 'ɲ' => "n", 'ŋ' => "n", 'ɴ' => "n", 'ʃ' => "s", 'ʒ' => "z", 'ɕ' => "s", 'ʑ' => "z", 'ʂ' => "s", 'ʐ' => "z",
        'ɸ' => "f", 'β' => "v", 'θ' => "t", 'ð' => "d", 'x' => "k", 'ɣ' => "ɡ", 'χ' => "k", 'ʁ' => "r", 'q' => "k", 'ɢ' => "ɡ", 'ħ' => "h", 'ʕ' => "h", 'ʔ' => "h", 'c' => "k", 'ɟ' => "ɡ",
        'ç' => "h", 'ʝ' => "j", 'ɾ' => "r", 'ɬ' => "l", 'ɭ' => "l", 'ʎ' => "l", 'ɥ' => "j", 'ɰ' => "w", 'ʋ' => "v", 'ɹ' => "r", 'g' => "ɡ", 'f' => "p", 'v' => "b", 'z' => "s", 'b' => "p", 'd' => "t", 'ɡ' => "k",
        'ɨ' => "i", 'ʉ' => "u", 'ɯ' => "u", 'y' => "i", 'ø' => "o", 'ɘ' => "e", 'ɵ' => "o", 'ɤ' => "o", 'ə' => "a", 'ɛ' => "e", 'œ' => "o", 'ɜ' => "e", 'ʌ' => "o", 'ɔ' => "o", 'ɑ' => "a", 'ɒ' => "o",
        'ä' => "a", 'ɶ' => "a", 'e' => "i", 'o' => "u",
        _ => "",
    }
}
fn fold(s: &str, depth: usize) -> String {
    let mut out = strip(s);
    for _ in 0..depth { out = out.chars().map(|ch| { let f = fold_char(ch); if f.is_empty() { ch.to_string() } else { f.to_string() } }).collect(); }
    out
}

/// The sign whose value is nearest the sound wanted.
pub fn nearest_by(key: &str, map: &IndexMap<String, usize>) -> Option<usize> {
    if key.is_empty() { return None; }
    let plain = strip(key);
    if let Some(&i) = map.get(&plain) { return Some(i); }
    for depth in [1, 2, 3] {
        let folded = fold(key, depth);
        for (k, &sign) in map { if fold(k, depth) == folded { return Some(sign); } }
    }
    let (mut best, mut score) = (None, -1.0);
    let folded = fold(key, 2);
    let f0 = to16(&folded).first().copied();
    for (k, &sign) in map {
        let mut n = 0.0;
        let fk = fold(k, 2);
        for ch in folded.chars() { if fk.contains(ch) { n += 1.0; } }
        if to16(&fk).first().copied() == f0 { n += 2.0; }
        if n > score { score = n; best = Some(sign); }
    }
    if score > 0.0 { best } else { nearest_by_sound(key, map) }
}

thread_local! { static SEGS: RefCell<HashMap<String, Option<Vec<Phoneme>>>> = RefCell::new(HashMap::default()); }
fn segs_of(s: &str) -> Option<Vec<Phoneme>> {
    SEGS.with(|c| {
        if let Some(v) = c.borrow().get(s) { return v.clone(); }
        let p = parse_word(s).ok().filter(|p| !p.is_empty());
        c.borrow_mut().insert(s.to_string(), p.clone());
        p
    })
}
fn pidx(list: &[&str], x: &str) -> f64 { list.iter().position(|y| *y == x).map_or(-1.0, |i| i as f64) }
fn seg_distance(a: &Phoneme, b: &Phoneme) -> f64 {
    if a.kind != b.kind { return f64::INFINITY; }
    match (&a.f, &b.f) {
        (Features::V(f), Features::V(g)) => jsmath::abs(f.height - g.height) + jsmath::abs(f.back - g.back) + if f.round != g.round { 1.0 } else { 0.0 },
        (Features::C(f), Features::C(g)) => {
            let place = 0.4 * jsmath::abs(pidx(&PLACES, &f.place) - pidx(&PLACES, &g.place));
            let manner = if f.manner == g.manner { 0.0 } else { 2.0 + 0.8 * jsmath::abs(pidx(&MANNERS, &f.manner) - pidx(&MANNERS, &g.manner)) };
            place + manner + (if f.voice != g.voice { 0.5 } else { 0.0 }) + (if f.lateral != g.lateral { 0.5 } else { 0.0 })
        }
        _ => f64::NAN,
    }
}
fn nearest_by_sound(key: &str, map: &IndexMap<String, usize>) -> Option<usize> {
    let want = segs_of(key)?;
    let (mut best, mut low) = (None, f64::INFINITY);
    for (k, &sign) in map {
        let Some(have) = segs_of(k) else { continue };
        if have.len() != want.len() { continue; }
        let mut d = 0.0;
        let mut i = 0;
        while i < want.len() && d < low { d += seg_distance(&want[i], &have[i]); i += 1; }
        if d < low { low = d; best = Some(sign); }
    }
    best
}

// ---------------------------------------------------------------------------------------------------------------
// Layout and SVG
// ---------------------------------------------------------------------------------------------------------------

/// A box `{x0, x1, y0, y1}` (a missing side is NaN and a null one 0, as undefined and null are in JS arithmetic).
#[derive(Clone, Copy, Debug)]
pub struct BoxV { pub x0: f64, pub x1: f64, pub y0: f64, pub y1: f64 }
impl BoxV {
    fn of(v: &Value) -> BoxV { let g = |k: &str| match v.get(k) { Some(Value::Null) => 0.0, x => x.and_then(|x| x.as_f64()).unwrap_or(f64::NAN) }; BoxV { x0: g("x0"), x1: g("x1"), y0: g("y0"), y1: g("y1") } }
    const DEFAULT: BoxV = BoxV { x0: 0.12, x1: 0.88, y0: 0.12, y1: 0.88 };
    const DEFAULT_X: BoxV = BoxV { x0: 0.12, x1: 0.88, y0: f64::NAN, y1: f64::NAN };
}
fn truthy_box(v: Option<&Value>) -> Option<BoxV> { v.filter(|v| truthy(Some(v))).map(BoxV::of) }

/// An item of a laid-out phrase: a dot between words, or a sign (word `word`, letter `li`).
#[derive(Clone, Debug)]
pub struct Item { pub dot: bool, pub at: f64, pub word: usize, pub li: usize, pub bx: Option<BoxV>, pub path: Option<String> }

pub struct Layout { pub items: Vec<Item>, pub headlines: Vec<String>, pub k: f64, pub w: f64, pub h: f64, total: f64, vertical: bool, rtl: bool, size: f64 }
impl Layout {
    /// `place(item)`: its top-left corner.
    pub fn place(&self, it: &Item) -> (f64, f64) {
        let size = self.size;
        if it.dot { return (if self.vertical { size / 2.0 } else { it.at }, if self.vertical { it.at } else { size * 0.5 }); }
        let pos = if self.rtl { self.total - it.at - it.bx.map_or(size, |bx| (bx.x1 + bx.x0) * size) } else { it.at };
        (if self.vertical { 0.0 } else { pos }, if self.vertical { it.at } else { 0.0 })
    }
}

fn sign_path(stage: &Value, sign: &Value) -> Option<String> {
    if let Some(p) = sign.get("path") { return Some(js_string(Some(p))); }
    // a word-sign stage is hydrated (use.js loadScripts): its path drawn from `d` on first use
    if truthy(stage.get("logographic")) { if let Some(d) = sign.get("d").filter(|d| truthy(Some(d))) { return hydrated_path(&js_string(Some(d)), &js_string(stage.get("ductus"))).ok(); } }
    None
}

/// Where each sign of a written word or phrase goes. `words`: the phrase's words (one word is a phrase of one).
pub fn layout_written(stage: &Value, words: &[Vec<W>], size: f64, gap: f64) -> Layout {
    let signs: &[Value] = stage.get("signs").and_then(|x| x.as_array()).map(|a| a.as_slice()).unwrap_or(NO_SIGNS);
    let sg = |w: &W| &signs[w.sign.expect("a written sign")];
    let dir = stage.get("direction").and_then(|d| d.as_str());
    let vertical = dir == Some("ttb");
    let rtl = dir == Some("rtl");
    let k = size / 100.0;
    let mut items: Vec<Item> = vec![];
    let mut pen = 0.0;
    let sep = stage.get("separator").filter(|s| truthy(Some(s))).map(|s| js_string(Some(s))).unwrap_or_else(|| "none".into());
    let joining = truthy(stage.get("joining"));
    let joined = joining && words.iter().any(|word| word.iter().any(|w| truthy(sg(w).get("forms"))));
    let marks = stage.get("marks");
    for (wi, word) in words.iter().enumerate() {
        let places: Option<Vec<&str>> = if joined { Some(forms_of_word(&word.iter().map(|w| sg(w).get("joins")).collect::<Vec<_>>())) } else { None };
        if wi > 0 {
            if sep == "space" { pen += size * 0.45; }
            else if sep == "dot" { items.push(Item { dot: true, at: pen + size * 0.12, word: wi, li: 0, bx: None, path: None }); pen += size * 0.3; }
            else { pen += size * gap; }
        }
        for (li, w) in word.iter().enumerate() {
            let sign = sg(w);
            let form = places.as_ref().and_then(|p| sign.get("forms").and_then(|f| f.get(p[li]))).filter(|f| truthy(Some(f)));
            let bx = form.and_then(|f| truthy_box(f.get("box")))
                .or_else(|| if w.capital { truthy_box(sign.get("upperBox")) } else { None })
                .or_else(|| truthy_box(sign.get("box")))
                .unwrap_or(BoxV::DEFAULT);
            let (lead, extent) = if vertical { (bx.y0, bx.y1 - bx.y0) } else { (bx.x0, bx.x1 - bx.x0) };
            let at_mark = |place: &str| w.mark.as_ref().map_or(false, |m| marks.and_then(|ms| ms.get(m)).and_then(|x| x.get("at")).and_then(|a| a.as_str()) == Some(place));
            let before = if at_mark("before") && !vertical { size * 0.22 } else { 0.0 };
            let after = if at_mark("after") && !vertical { size * 0.22 } else { 0.0 };
            pen += before;
            let path = match form {
                Some(f) => f.get("path").map(|p| js_string(Some(p))),
                None => if w.capital && truthy(sign.get("upperPath")) { Some(js_string(sign.get("upperPath"))) } else { sign_path(stage, sign) },
            };
            items.push(Item { dot: false, at: pen - lead * size, word: wi, li, bx: Some(bx), path });
            pen += extent * size + after + size * (if joining && !vertical { if joined { -0.01 } else { -0.02 } } else if joined { -0.01 } else { gap });
        }
    }
    let total = jsmath::max(1.0, pen - size * gap + size * 0.1);
    let mut headlines: Vec<String> = vec![];
    let item_sign = |it: &Item| sg(&words[it.word][it.li]);
    if truthy(stage.get("style").and_then(|s| s.get("headline"))) && !vertical {
        let (mut x0, mut x1): (Option<f64>, f64) = (None, 0.0);
        let mut own = None;
        'find: for it in items.iter().filter(|it| !it.dot) {
            if let Some(st) = item_sign(it).get("strokes").filter(|s| truthy(Some(s))).and_then(|s| s.as_array()) {
                for t in st { if truthy(t.get("headline")) { own = Some(t); break 'find; } }
            }
        }
        let hy = match own { Some(t) => t["pts"][0][1].as_f64().unwrap_or(f64::NAN) - 0.0225, None => 0.1 };
        let flush = |x0: &mut Option<f64>, x1: f64, headlines: &mut Vec<String>| {
            if let Some(a) = *x0 {
                headlines.push(format!("<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"/>", to_fixed(if rtl { total - x1 } else { a }, 1), to_fixed(size * hy, 1), to_fixed(x1 - a, 1), to_fixed(size * 0.045, 1)));
            }
            *x0 = None;
        };
        for it in &items {
            if it.dot { flush(&mut x0, x1, &mut headlines); continue; }
            let w = &words[it.word][it.li];
            let sign = item_sign(it);
            let bx = (if w.capital { truthy_box(sign.get("upperBox")) } else { None }).or_else(|| truthy_box(sign.get("box"))).unwrap_or(BoxV::DEFAULT_X);
            let a = it.at + bx.x0 * size - size * 0.04;
            let b = it.at + bx.x1 * size + size * 0.04;
            if x0.is_some() && a - x1 > size * 0.3 { flush(&mut x0, x1, &mut headlines); }
            if x0.is_none() { x0 = Some(a); }
            x1 = b;
        }
        flush(&mut x0, x1, &mut headlines);
    }
    if joining && vertical {
        let mut spans: IndexMap<usize, (f64, f64)> = IndexMap::default();
        for it in items.iter().filter(|it| !it.dot) {
            let sp = spans.get(&it.word).copied().unwrap_or((it.at, it.at + size));
            spans.insert(it.word, (jsmath::min(sp.0, it.at), jsmath::max(sp.1, it.at + size * 0.9)));
        }
        for (_, (a, b)) in spans { headlines.push(format!("<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"/>", to_fixed(size * 0.48, 1), to_fixed(a, 1), to_fixed(size * 0.045, 1), to_fixed(b - a, 1))); }
    }
    if joining && !vertical && !joined {
        let mut spans: IndexMap<usize, (f64, f64)> = IndexMap::default();
        for it in items.iter().filter(|it| !it.dot) {
            let bx = truthy_box(item_sign(it).get("box")).unwrap_or(BoxV::DEFAULT_X);
            let (a, b) = (it.at + bx.x0 * size, it.at + bx.x1 * size);
            let sp = spans.get(&it.word).copied().unwrap_or((a, b));
            spans.insert(it.word, (jsmath::min(sp.0, a), jsmath::max(sp.1, b)));
        }
        for (_, (a, b)) in spans { headlines.push(format!("<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"/>", to_fixed(if rtl { total - b } else { a }, 1), to_fixed(size * 0.66, 1), to_fixed(b - a, 1), to_fixed(size * 0.045, 1))); }
    }
    Layout { items, headlines, k, w: if vertical { size } else { total }, h: if vertical { total } else { size }, total, vertical, rtl, size }
}

/// The SVG for a written word or phrase.
pub fn word_svg(stage: &Value, words: &[Vec<W>], size: f64, gap: f64) -> String {
    let lay = layout_written(stage, words, size, gap);
    let vertical = stage.get("direction").and_then(|d| d.as_str()) == Some("ttb");
    let parts: Vec<String> = lay.items.iter().map(|it| {
        let (x, y) = lay.place(it);
        if it.dot { return format!("<circle cx=\"{}\" cy=\"{}\" r=\"{}\"/>", num_to_string(x), num_to_string(y), num_to_string(size * 0.05)); }
        format!("<g transform=\"translate({},{}) scale({})\"><path d=\"{}\"/>{}</g>", to_fixed(x, 1), to_fixed(y, 1), num_to_string(lay.k), it.path.as_deref().unwrap_or("undefined"), mark_path(stage, &words[it.word][it.li], vertical))
    }).collect();
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {} {}\" width=\"{}\" height=\"{}\" fill=\"currentColor\">{}{}</svg>",
        to_fixed(lay.w, 0), to_fixed(lay.h, 0), to_fixed(lay.w, 0), to_fixed(lay.h, 0), parts.join(""), lay.headlines.join(""))
}

/// The vowel mark in its place (the stage's own, else a small stroke above); a bar below a bare consonant.
fn mark_path(stage: &Value, w: &W, vertical: bool) -> String {
    let mut out = String::new();
    if let Some(mk) = w.mark.as_ref().filter(|m| !m.is_empty()) {
        let m = stage.get("marks").and_then(|ms| ms.get(mk.as_str()));
        if let Some(p) = m.and_then(|m| m.get("path")).filter(|p| truthy(Some(p))) {
            out.push_str(&format!("<path d=\"{}\" transform=\"{}\"/>", js_string(Some(p)), if vertical { "translate(100,0) rotate(90)" } else { "" }));
        } else {
            let sum: u32 = mk.chars().map(|c| { let mut b = [0u16; 2]; c.encode_utf16(&mut b)[0] as u32 }).sum();
            let shapes = ["M38,4L62,4", "M42,2L50,10L58,2", "M44,6L50,2L56,6L50,10Z", "M40,8L50,2L60,8"];
            out.push_str(&format!("<path d=\"{}\" stroke=\"currentColor\" stroke-width=\"5\" fill=\"none\" transform=\"{}\"/>", shapes[(sum % 4) as usize], if vertical { "translate(96,0) rotate(90)" } else { "" }));
        }
    }
    if w.bare { out.push_str("<path d=\"M40,97L60,97\" stroke=\"currentColor\" stroke-width=\"4\" fill=\"none\"/>"); }
    out
}

/// A word's phonemes, `parseWord`'s, as the engine passes them.
pub fn arcs(p: Vec<Phoneme>) -> Vec<Ph> { p.into_iter().map(Arc::new).collect() }
