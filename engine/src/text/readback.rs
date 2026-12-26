//! Reading back (31 Oct 2026): the translator's other way round. Text in a language, as its spelling
//! writes it, read word by word into what each word is (king.NOM.SG, see-PST.3SG), with the other readings where a
//! spelling is shared, and the sentence said back in plain English word by word, in the language's own order.
//!
//!   read_back(state, text) -> { sentences: [{ text, words: [{ word, readings, name, clause }], english }] }
//!
//! Every form the language has is known by spelling: each word's own, and
//! each cell of its paradigm made as the translator makes it (sentence.js
//! inflect, the class the translator would give it), so a translation reads
//! back to the words it was made of. An affix the translator fuses on (a "not"
//! before the verb, a question ending, an article on the noun) is taken off
//! where the rest is a word. A word it does not know stays as written; one with
//! a capital is taken for a name.
use crate::js::{len16, trim, JsStr};
use crate::morphology::grammaticalisation::reduce;
use crate::text::translate::re::{re, rl1, test};
use crate::text::translate::render::{class_for, class_for_of, complementiser_for, inflect_with, relative_strategy, short_gloss};
use crate::text::translate::state::TState;
use crate::text::translate::words::{english_past, english_plural};
use crate::types::{truthy, Entry};
use crate::unicode::{nfc, nfd};
use crate::fx::IndexMap;
use serde_json::{json, Value};
use std::rc::Rc;

/// (one way of writing each accented letter)
fn lower(s: &str) -> String { nfc(s).to_lowercase() }

const GRAMMAR_POS: &[&str] = &["pron", "dem", "conj", "adp", "part", "interrog", "quant", "num", "art", "neg", "clf"];
const COMMONEST: &[&str] = &["be", "have", "do", "say", "go", "come", "make", "give", "take", "see", "know", "become", "can", "want", "live", "find", "hold", "win"];

/// An entry as a reading carries it: the JSON it is, and what the reading reads of it.
#[derive(Debug)]
pub struct REntry {
    pub json: Value,
    pub id: String,
    pub gloss: String,
    pub pos: String,
    pub core: bool,
    pub zipf: f64,
    pub derived: bool,
    pub wider: bool,
    pub article: Option<String>,
    pub mood: Option<String>,
    pub evidential: Option<String>,
    pub classifier: Option<String>,
    pub month: Option<String>,
}
fn tstr(v: Option<&Value>) -> Option<String> { if truthy(v) { Some(v.unwrap().js_str()) } else { None } }
impl REntry {
    pub fn of(json: Value) -> REntry {
        let g = |k: &str| json.get(k);
        REntry {
            id: g("id").map(|x| x.js_str()).unwrap_or_else(|| "undefined".into()),
            gloss: g("gloss").map(|x| x.js_str()).unwrap_or_else(|| "undefined".into()),
            pos: g("pos").map(|x| x.js_str()).unwrap_or_else(|| "undefined".into()),
            core: truthy(g("core")),
            zipf: g("zipf").and_then(|z| z.as_f64()).unwrap_or(0.0),
            derived: truthy(g("derivedFrom")),
            wider: truthy(g("wider")),
            article: tstr(g("article")),
            mood: tstr(g("mood")),
            evidential: tstr(g("evidential")),
            classifier: tstr(g("classifier")),
            month: tstr(g("month")),
            json,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Reading {
    pub entry: Rc<REntry>,
    pub cell: Option<String>,
    pub inflected: bool,
    pub gloss: Option<String>,
    pub english: Option<String>,
    pub affix: Option<Rc<REntry>>,
}
impl Reading {
    fn new(entry: Rc<REntry>, cell: Option<String>, inflected: bool) -> Reading { Reading { entry, cell, inflected, gloss: None, english: None, affix: None } }
    pub fn to_json(&self) -> Value {
        let mut o = serde_json::Map::new();
        o.insert("entry".into(), self.entry.json.clone());
        o.insert("cell".into(), self.cell.as_ref().map_or(Value::Null, |c| json!(c)));
        o.insert("inflected".into(), json!(self.inflected));
        if let Some(g) = &self.gloss { o.insert("gloss".into(), json!(g)); }
        if let Some(e) = &self.english { o.insert("english".into(), json!(e)); }
        if let Some(a) = &self.affix { o.insert("affix".into(), a.json.clone()); }
        Value::Object(o)
    }
}

/// The grammar's markers: articles, classifiers, moods, evidentials, "not" and the question ending.
fn marker(e: &REntry) -> bool { e.article.is_some() || e.mood.is_some() || e.evidential.is_some() || e.classifier.is_some() || e.gloss == "not" || e.gloss == "question particle" }
fn marker_entry(e: &Entry) -> bool {
    ["article", "mood", "evidential", "classifier"].iter().any(|k| truthy(e.get(k))) || e.gloss == "not" || e.gloss == "question particle"
}

fn likelihood(r: &Reading) -> f64 {
    let e = &r.entry;
    let cell = r.cell.as_deref().unwrap_or("");
    let mut x = if marker(e) { 4.0 } else { 0.0 };
    x += if GRAMMAR_POS.contains(&e.pos.as_str()) { 2.0 } else { 0.0 };
    x += if e.core { 1.0 } else { 0.0 };
    x += if e.pos == "v" && COMMONEST.contains(&e.gloss.as_str()) { if e.gloss == "be" { 3.0 } else { 1.5 } } else { 0.0 };
    x += if r.inflected { 1.0 } else { 0.0 };
    x += if !r.inflected { if r.cell.as_deref().is_some_and(|c| !c.is_empty()) { -0.1 } else { 0.0 } } else if cell.ends_with("3SG") { 0.2 } else if cell.ends_with("3PL") { 0.15 } else { 0.0 };
    x += f64::min(0.6, e.zipf * 100.0);
    x -= if e.derived || e.id.contains('+') { 1.0 } else { 0.0 };
    x -= if e.id.starts_with("loan:") { 0.5 } else { 0.0 };
    x -= if e.wider { 0.2 } else { 0.0 };
    x
}
fn by_likelihood(a: &Reading, b: &Reading) -> std::cmp::Ordering { crate::js::ord(likelihood(b) - likelihood(a)) }

fn person_of(r: &Reading) -> Option<&'static str> {
    if r.entry.pos == "pron" {
        return match r.entry.gloss.as_str() {
            "I" => Some("1SG"), "we" | "we (inclusive)" => Some("1PL"), "you (sg)" | "you (polite)" => Some("2SG"), "you (pl)" => Some("2PL"),
            "he" | "she" | "it" => Some("3SG"), "they" => Some("3PL"), _ => None,
        };
    }
    if r.entry.pos == "n" { return Some(if test(r"(^|\.)PL$", r.cell.as_deref().unwrap_or("")) { "3PL" } else { "3SG" }); }
    None
}
/// A verb in a form that says who and when ("see-PST.3SG").
fn finite(r: Option<&Reading>) -> bool { r.is_some_and(|r| r.entry.pos == "v" && test(r"\d(SG|PL)|^IMP|^PROH", r.cell.as_deref().unwrap_or(""))) }

/// Every spelled form of the language -> its readings, and the bound words the translator fuses on.
#[derive(Debug, Default)]
pub struct FormIndex { pub forms: IndexMap<String, Vec<Reading>>, pub bound: Vec<(Rc<REntry>, String)> }

/// `formIndex(state)`, kept per state.
pub fn form_index(st: &TState) -> Rc<FormIndex> {
    if let Some(ix) = st.index.borrow().as_ref() { return ix.clone(); }
    let classes = st.paradigm.as_ref().map(|p| &p.classes);
    let cells_of = |cls: &Option<String>| -> Vec<String> {
        let key = cls.clone().unwrap_or_else(|| "null".into());
        classes.and_then(|c| c.get(&key)).map(|c| c.cells.keys().cloned().collect()).unwrap_or_default()
    };
    // inflect finds the class's exemplar among the entries: give it only those
    let exemplars: Vec<Entry> = classes.map(|cs| cs.values().filter_map(|c| c.exemplar_id.as_deref().and_then(|x| st.entries.iter().find(|e| e.id == x)).cloned()).collect()).unwrap_or_default();
    let lite = crate::text::sentence::SState { paradigm: st.paradigm.as_ref(), entries: &exemplars, phonotactics: Some(&st.pt), romanisation: &st.rom, syntax: st.syntax.as_ref() };
    let clitic = st.cat("pronouns").and_then(|p| p.get("subject")).and_then(|s| s.get("stage")).and_then(|s| s.as_str()) == Some("clitic");
    let mut forms: IndexMap<String, Vec<Reading>> = IndexMap::default();
    let mut add = |spelling: &str, reading: Reading| {
        if spelling.is_empty() { return; }
        let k = lower(spelling);
        let list = forms.entry(k).or_default();
        if !list.iter().any(|r| r.entry.id == reading.entry.id && r.cell == reading.cell) { list.push(reading); }
    };
    let rents: Vec<Rc<REntry>> = (0..st.raw.len()).map(|i| Rc::new(REntry::of(st.json(i)))).collect();
    for (i, e) in st.entries.iter().enumerate() {
        if e.retired() || (truthy(e.get("paradigm")) && !marker_entry(e)) || e.form.is_empty() { continue; }
        let base = st.spell_entry(e);
        add(&base, Reading::new(rents[i].clone(), None, false));
        let cls = if e.gloss == "who" || e.gloss == "which" { class_for_of(st, &e.class, "pron") } else { class_for(st, e) };
        for cell in cells_of(&cls) {
            let f = inflect_with(&lite, e, cls.clone(), Some(&cell)).unwrap_or_default();
            if f.is_empty() { continue; }
            let sp = st.spell(&f);
            add(&sp, Reading::new(rents[i].clone(), Some(cell.clone()), lower(&sp) != lower(&base)));
            if clitic && e.pos == "pron" && test(r"^(NOM|ABS)\.", &cell) && f.len() > 1 { add(&st.spell(&reduce(&f, "prefix")), Reading::new(rents[i].clone(), Some(cell.clone()), true)); }
        }
        if clitic && e.pos == "pron" && e.form.len() > 1 { add(&st.spell(&reduce(&e.form, "prefix")), Reading::new(rents[i].clone(), None, true)); }
    }
    // the months, as the calendar names them and the translator declines them (as "moon" is)
    let moon = st.entries.iter().position(|e| e.gloss == "moon" && !e.retired() && !truthy(e.get("paradigm")));
    for (i, m) in st.months().iter().enumerate() {
        let Some(mi) = moon else { continue };
        if m.missing() { continue; }
        let moon_e = &st.entries[mi];
        let form = m.form.clone().unwrap();
        let spelling = m.said.as_ref().map(|s| s.spelling.clone()).unwrap_or_default();
        let english = m.english.clone().unwrap_or_else(|| "undefined".into());
        let mut j = st.json(mi);
        if let Value::Object(o) = &mut j {
            o.insert("id".into(), json!(format!("month:{}", i + 1)));
            o.insert("gloss".into(), json!(format!("{} ({})", english, m.meaning)));
            o.insert("form".into(), serde_json::to_value(&form).unwrap());
            o.insert("month".into(), json!(english));
            o.insert("core".into(), json!(true));
        }
        let re_ = Rc::new(REntry::of(j));
        let mut te = moon_e.clone();
        te.id = format!("month:{}", i + 1);
        te.gloss = format!("{} ({})", english, m.meaning);
        te.form = form;
        te.core = true;
        add(&spelling, Reading::new(re_.clone(), None, false));
        let cls = class_for(st, moon_e);
        for cell in cells_of(&cls) {
            let f = inflect_with(&lite, &te, cls.clone(), Some(&cell)).unwrap_or_default();
            if !f.is_empty() { let sp = st.spell(&f); add(&sp, Reading::new(re_.clone(), Some(cell.clone()), lower(&sp) != lower(&spelling))); }
        }
    }
    for list in forms.values_mut() { list.sort_by(by_likelihood); }
    let mut bound = vec![];
    for (i, e) in st.entries.iter().enumerate() {
        if e.retired() || e.form.is_empty() || !marker_entry(e) { continue; }
        let mut seen: Vec<String> = vec![];
        for s in [lower(&st.spell_entry(e)), lower(&st.spell(&e.form))] { if !seen.contains(&s) { seen.push(s); } }
        for s in seen { if len16(&s) >= 1 { bound.push((rents[i].clone(), s)); } }
    }
    let out = Rc::new(FormIndex { forms, bound });
    *st.index.borrow_mut() = Some(out.clone());
    out
}

/// What a reading is called, the Leipzig way: "king.NOM.SG", "see-PST.3SG".
pub fn reading_gloss(r: &Reading) -> String {
    let e = &r.entry;
    let g = if let Some(a) = &e.article { a.clone() } else if let Some(m) = &e.mood { m.clone() } else if let Some(v) = &e.evidential { v.clone() }
        else if let Some(c) = &e.classifier { if c == "GEN" { "CLF".into() } else { format!("CLF.{}", c) } }
        else if e.gloss == "question particle" { "Q".into() } else if e.gloss == "not" { "NEG".into() } else { short_gloss(&e.gloss) };
    match r.cell.as_deref().filter(|c| !c.is_empty()) { Some(c) => format!("{}{}{}", g, if r.inflected { "-" } else { "." }, c), None => g }
}

/// A reading in plain English: "went", "kings", "will see".
fn plain_english(r: &Reading) -> String {
    let e = &r.entry;
    if let Some(m) = &e.month { return m.clone(); }
    let g = rl1(&short_gloss(&e.gloss), r"\s*\(.*\)$", "");
    if let Some(a) = &e.article { return if a == "DEF" { "the".into() } else { "a".into() }; }
    if e.gloss == "question particle" { return "?".into(); }
    if e.classifier.is_some() { return String::new(); }
    if e.evidential.is_some() || e.mood.is_some() { return re(r#"\("([^"]+)"\)"#).captures(&e.gloss).map(|c| c.get(1).to_string()).unwrap_or_default(); }
    let cell = r.cell.as_deref().unwrap_or("");
    if e.pos == "v" {
        if g == "be" && test(r"^(PRS|PST|REM|PFV)\.", cell) {
            return if cell.starts_with("PRS") { if cell.ends_with("1SG") { "am" } else if cell.ends_with("3SG") { "is" } else { "are" } } else if test(r"(1|3)SG$", cell) { "was" } else { "were" }.into();
        }
        if cell == "PRS.3SG" {
            return if g == "have" { "has".into() } else if test(r"(s|x|z|ch|sh|o)$", &g) { format!("{}es", g) } else if test(r"[^aeiou]y$", &g) { format!("{}ies", crate::js::slice16(&g, 0, Some(-1))) } else { format!("{}s", g) };
        }
        if test(r"^PST|^REM|^PFV", cell) { return english_past(&g); }
        if cell.starts_with("FUT") { return format!("will {}", g); }
        if cell.starts_with("PRF") { return format!("has {}", english_past(&g)); }
        if cell.starts_with("PROG") { return format!("{}ing", rl1(&g, "e$", "")); }
        if test(r"^IMP|^PROH", cell) { return format!("{}{}!", if cell.starts_with("PROH") { "don't " } else { "" }, g); }
        return g;
    }
    if (e.pos == "n" || e.pos == "pron") && test(r"(^|\.)PL$", cell) && e.pos == "n" { return english_plural(&g); }
    g
}

/// `s.normalize('NFD').replace(/[aeiouy]\p{M}*$/iu, '').normalize('NFC')`
fn last_vowel(s: &str) -> String { nfc(&rl1(&nfd(s), r"(?i)[aeiouy]\p{M}*$", "")) }
fn first_vowel(s: &str) -> String { nfc(&rl1(&nfd(s), r"(?i)^[aeiouy]\p{M}*", "")) }

/// One word: its readings, whole or with a bound word taken off.
fn read_word(word: &str, index: &FormIndex) -> Vec<Reading> {
    let k = lower(word);
    if let Some(whole) = index.forms.get(&k) {
        return whole.iter().map(|r| { let mut x = r.clone(); x.gloss = Some(reading_gloss(r)); x.english = Some(plain_english(r)); x }).collect();
    }
    let uniq = |a: String, b: String| -> Vec<String> { let mut v = vec![a]; if !v.contains(&b) { v.push(b); } v.into_iter().filter(|p| !p.is_empty()).collect() };
    let klen = len16(&k);
    for (be_, bs) in &index.bound {
        if klen <= len16(bs) + 1 { continue; }
        let pres = uniq(bs.clone(), last_vowel(bs));
        let posts = uniq(bs.clone(), first_vowel(bs));
        let pre = pres.iter().find_map(|p| if k.starts_with(p.as_str()) { index.forms.get(&k[p.len()..]) } else { None });
        let post = posts.iter().find_map(|p| if k.ends_with(p.as_str()) { index.forms.get(&k[..k.len() - p.len()]) } else { None });
        let bare = Reading::new(be_.clone(), None, false);
        let bg = reading_gloss(&bare);
        let be = if be_.evidential.is_some() || be_.mood.is_some() { format!("({})", plain_english(&bare)) } else { plain_english(&bare) };
        if let Some(pre) = pre {
            return pre.iter().map(|r| { let mut x = r.clone(); x.gloss = Some(format!("{}-{}", bg, reading_gloss(r))); x.english = Some(format!("{} {}", be, plain_english(r))); x.affix = Some(be_.clone()); x }).collect();
        }
        if let Some(post) = post {
            return post.iter().map(|r| { let mut x = r.clone(); x.gloss = Some(format!("{}-{}", reading_gloss(r), bg)); x.english = Some(format!("{} {}", plain_english(r), be)); x.affix = Some(be_.clone()); x }).collect();
        }
    }
    vec![]
}

#[derive(Clone, Debug, PartialEq)]
struct Join { side: &'static str, after: &'static str, english: &'static str, comp: bool }

/// The words that open a clause within a sentence's clause, or close one.
fn joiners(st: &TState) -> IndexMap<String, Join> {
    let rel = relative_strategy(st);
    let comp = complementiser_for(st);
    let mut out = IndexMap::default();
    let marker = rel.get("marker");
    let before = rel.get("before").truthy();
    let gs: Vec<String> = if marker.as_str() == Some("pronoun") { vec!["who".into(), "which".into()] } else if marker.truthy() { vec![crate::text::translate::render::vs(&marker)] } else { vec![] };
    for g in gs {
        let english = if g == "who" { "who" } else if g == "where" || g == "place" { "where" } else { "which" };
        out.insert(g, Join { side: if before { "ends" } else { "starts" }, after: "n", english, comp: false });
    }
    let cw = comp.get("word");
    if cw.truthy() { out.insert(crate::text::translate::render::vs(&cw), Join { side: if comp.get("final").truthy() { "ends" } else { "starts" }, after: "v", english: "that", comp: true }); }
    out
}
fn nominal(r: Option<&Reading>) -> bool { r.is_some_and(|r| r.entry.pos == "n" || r.entry.pos == "pron") }

struct RWord { word: String, readings: Vec<Reading>, name: bool, clause: usize, nominal: bool, join: Option<&'static str> }
impl RWord {
    fn top(&self) -> Option<&Reading> { self.readings.first() }
    fn to_json(&self) -> Value {
        let mut o = serde_json::Map::new();
        o.insert("word".into(), json!(self.word));
        o.insert("readings".into(), Value::Array(self.readings.iter().map(|r| r.to_json()).collect()));
        o.insert("name".into(), json!(self.name));
        o.insert("clause".into(), json!(self.clause));
        if self.nominal { o.insert("nominal".into(), json!(true)); }
        if let Some(j) = self.join { o.insert("join".into(), json!(j)); }
        Value::Object(o)
    }
    /// `w.readings = [r, ...w.readings.filter((x) => x !== r)]`
    fn front(&mut self, i: usize) { let r = self.readings.remove(i); self.readings.insert(0, r); }
}

/// `(?:[^.!?]|\.(?=\d))+[.!?]?` matches, in order.
fn sentence_parts(text: &str) -> Vec<String> {
    let cs: Vec<char> = text.chars().collect();
    let mut out = vec![];
    let mut i = 0;
    while i < cs.len() {
        let start = i;
        while i < cs.len() && (!matches!(cs[i], '.' | '!' | '?') || (cs[i] == '.' && i + 1 < cs.len() && cs[i + 1].is_ascii_digit())) { i += 1; }
        if i == start { i += 1; continue; }
        if i < cs.len() && matches!(cs[i], '.' | '!' | '?') { i += 1; }
        out.push(cs[start..i].iter().collect());
    }
    out
}

/// Text in the language -> its sentences read word by word.
pub fn read_back(st: &TState, text: &str) -> Value {
    let index = form_index(st);
    let mut sentences: Vec<Value> = vec![];
    let tok_re = re(r"[\p{L}\p{M}'’ʼ]+(?:-[\p{L}\p{M}'’ʼ]+)*|\d[\d.,–-]*\d|\d|,");
    let order = st.syn("order").unwrap_or("SVO").to_string();
    for part in sentence_parts(text) {
        let trimmed = trim(&part).to_string();
        if trimmed.is_empty() { continue; }
        let norm = nfc(&trimmed);
        let tokens: Vec<String> = tok_re.captures_all(&norm).iter().map(|c| c.whole().to_string()).collect();
        let mut words: Vec<RWord> = vec![];
        let mut clause = 0usize;
        for word in tokens {
            if word == "," { clause += 1; continue; }
            let readings = read_word(&word.replace('’', "'"), &index);
            let name = readings.is_empty() && test(r"^[\p{Lu}\d]", &word);
            words.push(RWord { word, readings, name, clause, nominal: false, join: None });
        }
        let digit = |w: &str| test(r"^\d", w);
        // a number's word beside another (twice over, for runs of them)
        for _ in 0..2 {
            for i in 0..words.len() {
                let w = &words[i];
                if w.top().is_some_and(|r| r.entry.pos == "num") || !w.readings.iter().any(|r| r.entry.pos == "num" && r.affix.is_none()) { continue; }
                let near = [i.checked_sub(1), Some(i + 1)].iter().any(|j| j.and_then(|j| words.get(j)).is_some_and(|x| x.clause == w.clause && (x.top().is_some_and(|r| r.entry.pos == "num") || digit(&x.word))));
                if !near { continue; }
                let at = w.readings.iter().position(|x| x.entry.pos == "num" && x.affix.is_none()).unwrap();
                words[i].front(at);
            }
        }
        let asking = trimmed.ends_with('?');
        let marks = joiners(st);
        let number_near = |words: &Vec<RWord>, i: usize| [i.checked_sub(1), Some(i + 1)].iter().any(|j| j.and_then(|j| words.get(j)).is_some_and(|x| x.top().is_some_and(|r| r.entry.pos == "num") || digit(&x.word)));
        let unlikely = |words: &Vec<RWord>, r: &Reading, i: usize| (r.entry.pos == "interrog" && !asking && i > 0 && !marks.contains_key(&r.entry.gloss)) || (r.entry.classifier.is_some() && !number_near(words, i));
        for i in 0..words.len() {
            if words[i].readings.len() < 2 || !unlikely(&words, &words[i].readings[0], i) { continue; }
            let at = words[i].readings.iter().position(|x| !unlikely(&words, x, i));
            if let Some(at) = at { words[i].front(at); }
        }
        // the word on the noun's side of an article is of its noun phrase, not a verb
        let art_after = st.syn("demonstrative") == Some("NDem");
        for i in 0..words.len() {
            if !words[i].top().is_some_and(|r| r.entry.article.is_some()) { continue; }
            let ni = if art_after { i.checked_sub(1) } else { Some(i + 1) };
            let Some(ni) = ni.filter(|&n| n < words.len()) else { continue };
            if words[ni].clause != words[i].clause || !finite(words[ni].top()) { continue; }
            if let Some(at) = words[ni].readings.iter().position(|x| x.entry.pos != "v") { words[ni].front(at); words[ni].nominal = true; }
        }
        // the relative clause's marker and the complementiser
        let joins = joiners(st);
        for i in 0..words.len() {
            let Some((jk, j)) = words[i].readings.iter().find_map(|r| joins.get_key_value(&r.entry.gloss)) else { continue };
            let (jk, j) = (jk.clone(), j.clone());
            let bi = if j.side == "starts" { i.checked_sub(1) } else { Some(i + 1) };
            let Some(bi) = bi.filter(|&b| b < words.len()) else { continue };
            if words[bi].clause != words[i].clause { continue; }
            let top = words[bi].top();
            if if j.after == "n" { !nominal(top) } else { !(finite(top) || top.is_some_and(|t| t.entry.pos == "v")) } { continue; }
            let at = words[i].readings.iter().position(|x| x.entry.gloss == jk).unwrap();
            let r = words[i].readings[at].clone();
            let mut x = r.clone();
            if j.comp { x.cell = None; }
            x.gloss = Some(if j.comp { "COMP".into() } else { reading_gloss(&r) });
            x.english = Some(j.english.into());
            words[i].join = Some(j.side);
            words[i].readings.remove(at);
            words[i].readings.insert(0, x);
        }
        // each clause has a verb
        let mut parts: Vec<Vec<usize>> = vec![];
        for k in 0..=clause {
            let mut cur: Vec<usize> = vec![];
            for (wi, w) in words.iter().enumerate() {
                if w.clause != k { continue; }
                if w.join == Some("starts") && !cur.is_empty() { parts.push(std::mem::take(&mut cur)); }
                cur.push(wi);
                if w.join == Some("ends") { parts.push(std::mem::take(&mut cur)); }
            }
            if !cur.is_empty() { parts.push(cur); }
        }
        let verb_late = test("^(SOV|OSV|OVS)$", &order);
        for mine in &parts {
            if mine.iter().any(|&w| finite(words[w].top()) && words[w].top().unwrap().inflected) { continue; }
            let n = mine.len();
            let at = |pos: usize| if n > 1 { pos as f64 / (n - 1) as f64 } else { 0.0 };
            let place = |pos: usize| 0.6 * if verb_late { at(pos) } else { 1.0 - at(pos) };
            let weigh = |pos: usize, ri: usize| -> f64 {
                let w = &words[mine[pos]];
                let r = &w.readings[ri];
                let top = &w.readings[0];
                let opening = pos == 0 && top.entry.pos == "conj";
                let giving = if ri == 0 { 0.0 } else { 0.5 * f64::max(0.0, likelihood(top) - likelihood(r)) };
                let grammar = if ri != 0 && GRAMMAR_POS.contains(&top.entry.pos.as_str()) { 1.5 } else { 0.0 };
                likelihood(r) + (if r.entry.id == top.entry.id { 0.5 } else { 0.0 }) + place(pos) - (if opening { 10.0 } else { 0.0 }) - giving - grammar
            };
            let mut cands: Vec<(usize, usize)> = vec![];
            for (pos, &wi) in mine.iter().enumerate() {
                let w = &words[wi];
                if w.join.is_some() || w.nominal || w.top().is_some_and(|r| marker(&r.entry)) { continue; }
                let mut rs: Vec<usize> = (0..w.readings.len()).filter(|&ri| finite(Some(&w.readings[ri])) || (ri == 0 && w.readings[ri].entry.pos == "v")).collect();
                rs.sort_by(|&a, &b| crate::js::ord(weigh(pos, b) - weigh(pos, a)));
                if let Some(&r) = rs.first() { cands.push((pos, r)); }
            }
            cands.sort_by(|a, b| crate::js::ord(weigh(b.0, b.1) - weigh(a.0, a.1)));
            if let Some(&(pos, ri)) = cands.first() { words[mine[pos]].front(ri); }
        }
        // a word that is also a conjunction, opening a clause between two verbs with no other joining word, joins them ("and", not "with")
        for i in 0..words.len() {
            let w = &words[i];
            let Some(top) = w.top() else { continue };
            if w.join.is_some() || top.entry.pos == "conj" || top.entry.pos == "v" || !(i > 0 && words[i - 1].clause != w.clause) { continue; }
            let Some(at) = w.readings.iter().position(|x| x.entry.pos == "conj" && x.cell.as_deref().map_or(true, |c| c.is_empty())) else { continue };
            let Some(vb) = (0..i).rev().find(|&j| finite(words[j].top())) else { continue };
            let Some(va) = (i + 1..words.len()).find(|&j| finite(words[j].top())) else { continue };
            if (vb + 1..va).any(|j| j != i && (words[j].join.is_some() || words[j].top().is_some_and(|r| r.entry.pos == "conj"))) { continue; }
            words[i].front(at);
        }
        // a verb agrees with its subject
        let verb_first = order.starts_with('V');
        for mine in &parts {
            let Some(vp) = mine.iter().position(|&w| finite(words[w].top())) else { continue };
            let side: Vec<usize> = if verb_first { mine[vp + 1..].to_vec() } else { mine[..vp].to_vec() };
            let beside = if verb_first { side.first().copied() } else { side.last().copied() };
            let subj = side.iter().copied().find(|&wi| {
                let w = &words[wi];
                let Some(r) = w.top() else { return false };
                let cell = r.cell.as_deref();
                nominal(Some(r)) && w.join.is_none() && (r.entry.pos == "pron" || test(r"^(NOM|ABS|ERG)\.", cell.unwrap_or(""))
                    || (Some(wi) == beside && (cell.map_or(true, |c| c.is_empty()) || test(r"^(SG|PL)$|^DEF\.", cell.unwrap()))))
            });
            let Some(person) = subj.and_then(|s| person_of(words[s].top().unwrap())) else { continue };
            let v = &words[mine[vp]];
            let top = &v.readings[0];
            if top.cell.as_deref().unwrap_or("").ends_with(person) { continue; }
            let agree: Vec<usize> = (0..v.readings.len()).filter(|&ri| finite(Some(&v.readings[ri])) && v.readings[ri].cell.as_deref().unwrap_or("").ends_with(person)).collect();
            let pick = agree.iter().copied().find(|&ri| v.readings[ri].entry.id == top.entry.id).or_else(|| agree.iter().copied().find(|&ri| likelihood(top) - likelihood(&v.readings[ri]) < 3.0));
            if let Some(p) = pick { words[mine[vp]].front(p); }
        }
        let english: String = words.iter().map(|w| match w.top() { Some(r) => r.english.clone().unwrap_or_else(|| "undefined".into()), None => if w.name { w.word.clone() } else { format!("⟨{}⟩", w.word) } })
            .filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ");
        let english = rl1(&english, r" \?$", "?");
        let tail = if test("[!?]$", &trimmed) && !test("[!?]$", &english) { crate::js::slice16(&trimmed, -1, None) } else { String::new() };
        let collapsed = crate::text::translate::re::rl(&english, r"\s+", " ");
        sentences.push(json!({ "text": trimmed, "words": words.iter().map(|w| w.to_json()).collect::<Vec<_>>(), "english": format!("{}{}", trim(&collapsed), tail) }));
    }
    json!({ "sentences": sentences })
}
