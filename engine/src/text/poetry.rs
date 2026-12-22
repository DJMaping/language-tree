//! js/engine/text/poetry.js: an old poem in a language, in the device its sounds give it (tone, length, alliteration,
//! counted syllables, beats, rhyme or parallel couplets), composed from lines the translator says. The tables are
//! `poetry_data.json` (scripts/engine-parity/gen-verse-data.mjs). `say(english)` is the translator bound to the
//! language, a callback whose answer is its JSON (`{sentences, missing}`, the words' forms as phoneme objects); an
//! Err is a throw.
use crate::js::{char_at16, num_to_string, slice16, JsStr};
use crate::jsmath;
use crate::phonology::phonotactics::{assign_stress, syllabify, PtView, Syll};
use crate::rng::Rng;
use crate::types::{truthy, Entry, Ph, Phoneme};
use crate::fx::IndexMap;
use serde_json::{json, Map, Value};
use crate::fx::HashMap;
use std::sync::{Arc, OnceLock};

fn data() -> &'static Value {
    static D: OnceLock<Value> = OnceLock::new();
    D.get_or_init(|| serde_json::from_str(include_str!("poetry_data.json")).expect("poetry_data.json"))
}
/// `DEVICES`
pub fn devices() -> &'static Map<String, Value> { data()["DEVICES"].as_object().unwrap() }
/// `SOURCES`
pub fn sources() -> &'static Value { &data()["SOURCES"] }
/// `THEMES`
pub fn themes() -> &'static Vec<Value> { data()["THEMES"].as_array().unwrap() }
/// `DYADS`
pub fn dyads() -> &'static Vec<Value> { data()["DYADS"].as_array().unwrap() }
fn num(k: &str) -> f64 { data()[k].as_f64().unwrap() }

const POOL: usize = 96;
const PAIRS_FROM: usize = 36;
const CONTENT: [&str; 4] = ["n", "v", "adj", "adv"];

fn number_word(n: usize) -> &'static str { match n { 5 => "five", 7 => "seven", 8 => "eight", 10 => "ten", _ => "twelve" } }

/// What poetry.js reads of a state: its entries and its phonotactics.
pub struct PoState<'a> { pub entries: &'a [Entry], pub pt: &'a PtView }

fn live<'a>(entries: &'a [Entry]) -> impl Iterator<Item = &'a Entry> {
    entries.iter().filter(|e| !e.retired() && !truthy(e.get("paradigm")) && !e.form.is_empty())
}
fn rule_of(st: &PoState) -> String { st.pt.stress_rule.clone().unwrap_or_else(|| "penultimate".into()) }
fn ipa_of<'a>(phs: impl Iterator<Item = &'a Ph>) -> String { phs.map(|p| p.ipa.as_str()).collect() }
fn is_v(p: &Phoneme) -> bool { p.is_vowel() }
fn long(p: &Phoneme) -> bool { p.vow().map_or(false, |v| v.long) }
fn toned(p: &Phoneme) -> bool { p.vow().and_then(|v| v.tone).map_or(false, |t| t != 0.0 && !t.is_nan()) }

/// `rhymeKey(form, pt, rule)`: a word's ending from its last stressed vowel on.
pub fn rhyme_key(form: &[Ph], pt: &PtView, rule: &str) -> String {
    let mut sylls = syllabify(form, pt);
    assign_stress(&mut sylls, rule);
    let idx = sylls.iter().position(|s| s.stress == 1.0).unwrap_or(sylls.len() - 1);
    sylls[idx..].iter().enumerate().map(|(k, s)| {
        if k == 0 { ipa_of(s.nucleus.iter().chain(s.coda.iter())) } else { ipa_of(s.onset.iter().chain(s.nucleus.iter()).chain(s.coda.iter())) }
    }).collect()
}

/// `measure(state)`.
pub struct Measures { pub words: usize, pub tone: f64, pub long: f64, pub rule: String, pub open: bool, pub distinct: usize, pub top: f64, pub chance: f64 }

impl Measures {
    pub fn to_value(&self) -> Value {
        json!({"words": self.words, "tone": crate::sign::num(self.tone), "long": crate::sign::num(self.long), "rule": self.rule, "open": self.open,
            "distinct": self.distinct, "top": crate::sign::num(self.top), "chance": crate::sign::num(self.chance)})
    }
}

pub fn measure(st: &PoState) -> Measures {
    let rule = rule_of(st);
    let content: Vec<&Entry> = live(st.entries).filter(|e| ["n", "v", "adj"].contains(&e.pos.as_str())).collect();
    let (mut t, mut l) = (0usize, 0usize);
    let mut rhymes: IndexMap<String, usize> = IndexMap::default();
    for e in &content {
        if e.form.iter().any(|p| is_v(p) && toned(p)) { t += 1; }
        if e.form.iter().any(|p| is_v(p) && long(p)) { l += 1; }
        *rhymes.entry(rhyme_key(&e.form, st.pt, &rule)).or_insert(0) += 1;
    }
    let n = if content.is_empty() { 1.0 } else { content.len() as f64 };
    let (mut top, mut chance) = (0usize, 0.0);
    for &c in rhymes.values() { if c > top { top = c; } chance += (c as f64 / n) * (c as f64 / n); }
    Measures { words: content.len(), tone: t as f64 / n, long: l as f64 / n, rule, open: !(st.pt.coda_max.map_or(false, |m| m > 0.0)), distinct: rhymes.len(), top: top as f64 / n, chance }
}

fn pct(x: f64) -> String { format!("{}%", num_to_string(jsmath::round(x * 100.0))) }

/// `deviceFor(state, seed)`.
pub struct DeviceInfo { pub device: String, pub eligible: Vec<String>, pub rhyme: bool, pub measures: Measures, pub why: Vec<String> }

pub fn device_for(st: &PoState, seed: &dyn JsStr) -> DeviceInfo {
    let m = measure(st);
    let mut why: Vec<String> = vec![];
    let mut eligible: Vec<String> = vec![];
    if m.tone >= num("TONAL_SHARE") { eligible.push("tonal".into()); why.push(format!("{} of its words carry a high tone, so pitch tells words apart and the verse can set high against toneless syllables, as Chinese regulated verse sets level against oblique tones", pct(m.tone))); }
    if m.long >= num("LONG_SHARE") { eligible.push("quantitative".into()); why.push(format!("{} of its words have a long vowel, so length tells words apart and the verse can count heavy and light syllables, as Greek, Latin and Sanskrit verse do", pct(m.long))); }
    if m.rule == "initial" { eligible.push("alliterative".into()); why.push("its stress falls on the first syllable, so a stressed syllable begins with the word\u{2019}s first sound and alliteration marks the beat, as in Old English and Old Norse verse".into()); }
    if ["final", "penultimate", "antepenultimate"].contains(&m.rule.as_str()) || m.open {
        eligible.push("syllabic".into());
        why.push(if m.open { "its syllables are all open, so the verse counts them, as Japanese waka counts 5-7-5-7-7".into() } else {
            format!("its stress is fixed ({}) and tells no words apart, so the verse counts syllables, as French and Polish verse do",
                if m.rule == "final" { "on the last syllable" } else if m.rule == "penultimate" { "on the next to last" } else { "on the third from last" })
        });
    }
    if ["moraicTrochee", "iambic"].contains(&m.rule.as_str()) { eligible.push("accentual".into()); why.push("its stress moves with the weight of the syllables, so where the beats fall is the language\u{2019}s own, and the verse counts them, as English ballad metre does".into()); }
    eligible.push("parallel".into());
    let r = &data()["RHYME"];
    let rhyme = !m.open && m.distinct as f64 >= r["distinct"].as_f64().unwrap() && m.chance <= r["chance"].as_f64().unwrap();
    why.push(if rhyme { format!("its words end in {} different ways from the last stressed vowel on, the commonest ending on {} of them, so a rhyme is a choice and can mark the lines", m.distinct, pct(m.top)) }
        else if m.open { "every syllable is open, so its words end in only a few ways and rhyme would come by chance; the verse leaves it aside, as Japanese does".into() }
        else { format!("its words end in only {} ways from the last stressed vowel on (the commonest on {} of them), so rhyme would come by chance and the verse leaves it aside", m.distinct, pct(m.top)) });
    let mut device = eligible[0].clone();
    if device != "parallel" && crate::derive!(seed.js_str(), "poetry", "parallel").bool(num("PARALLEL_SHARE")) {
        device = "parallel".into();
        why.push("like many oral traditions, its old verse is built of parallel couplets instead (its own draw)".into());
    }
    DeviceInfo { device, eligible, rhyme, measures: m, why }
}

/// `formOf(device, info)`.
#[derive(Clone)]
struct Form { lines: usize, syllables: Option<Vec<usize>>, choose: Option<Vec<usize>>, beats: Option<Vec<usize>>, halves: bool, rhymes: Vec<(usize, usize)>, text: String }

fn form_of(device: &str, info: &DeviceInfo) -> Form {
    let rhyme = info.rhyme && ["tonal", "syllabic", "accentual"].contains(&device);
    let rhymes = if rhyme { vec![(3, 1)] } else { vec![] };
    let base = Form { lines: 4, syllables: None, choose: None, beats: None, halves: false, rhymes: rhymes.clone(), text: String::new() };
    match device {
        "tonal" => Form { choose: Some(vec![5, 7]), text: format!("four lines of {{n}} syllables, the 2nd and 4th syllables of each line of unlike tone, the lines paired by opposition and joined by adhesion{}", if rhyme { ", the 2nd and 4th lines rhymed" } else { "" }), ..base },
        "quantitative" => Form { syllables: Some(vec![8, 8, 8, 8]), text: "a śloka: four quarters of eight syllables, the 5th light and the 6th heavy, the 7th heavy in the 1st and 3rd and light in the 2nd and 4th".into(), ..base },
        "alliterative" => Form { halves: true, text: "four long lines, each of two half-lines, the first stressed syllable of the second half alliterating with a stressed syllable of the first".into(), ..base },
        "syllabic" => {
            if info.measures.open { Form { lines: 5, syllables: Some(vec![5, 7, 5, 7, 7]), rhymes: vec![], text: "five lines of 5, 7, 5, 7 and 7 syllables".into(), ..base } }
            else { Form { choose: Some(vec![8, 10, 12]), text: format!("four lines of {{n}} syllables{}", if rhyme { ", the 2nd and 4th rhymed" } else { "" }), ..base } }
        }
        "accentual" => Form { beats: Some(vec![4, 3, 4, 3]), text: format!("four lines of four, three, four and three beats{}", if rhyme { ", the 2nd and 4th rhymed" } else { "" }), ..base },
        _ => Form { rhymes: vec![], text: "two couplets, each saying one thing twice in the same frame with paired words".into(), ..base },
    }
}

// ── a line's sounds ──────────────────────────────────────────────────────────

#[derive(Clone)]
struct Syl { ipa: String, stress: f64, heavy: bool, long: bool, high: bool, stave: String, word: usize, first: bool, last: bool, coda: bool, onset: bool, tail: String }

fn stave_of(y: &Syll) -> String {
    let on: Vec<&Ph> = y.appendix.iter().flatten().chain(y.onset.iter()).collect();
    if on.is_empty() { return "V".into(); }
    if on[0].ipa == "s" { if let Some(n) = on.get(1) { if ["p", "t", "k"].contains(&n.ipa.as_str()) { return format!("s{}", n.ipa); } } }
    on[0].ipa.clone()
}

fn form_of_word(w: &Value) -> Option<Vec<Ph>> {
    let a = w.get("form")?.as_array()?;
    if a.is_empty() { return None; }
    Some(a.iter().map(|p| Arc::new(serde_json::from_value::<Phoneme>(p.clone()).expect("phoneme"))).collect())
}

fn words_of(sentences: &[Value]) -> Vec<&Value> {
    sentences.iter().flat_map(|s| s.get("words").and_then(|w| w.as_array()).map(|w| w.iter().collect::<Vec<_>>()).unwrap_or_default()).collect()
}

fn phrase_syllables(st: &PoState, pos: &HashMap<&str, &str>, sentences: &[Value]) -> Vec<Syl> {
    let rule = rule_of(st);
    let mut out = vec![];
    let mut w = 0;
    for word in words_of(sentences) {
        let form = match form_of_word(word) { Some(f) => f, None => continue };
        let content = word.get("entryId").and_then(|x| x.as_str()).and_then(|id| pos.get(id)).map_or(false, |p| CONTENT.contains(p));
        let mut sylls = syllabify(&form, st.pt);
        assign_stress(&mut sylls, &rule);
        let n = sylls.len();
        for (k, y) in sylls.iter().enumerate() {
            let weight = y.nucleus.iter().fold(0.0, |a, v| a + if long(v) { 2.0 } else { 1.0 }) + if y.coda.is_empty() { 0.0 } else { 1.0 };
            out.push(Syl {
                ipa: ipa_of(y.appendix.iter().flatten().chain(y.onset.iter()).chain(y.nucleus.iter()).chain(y.coda.iter())),
                stress: if content { y.stress } else { 0.0 },
                heavy: weight >= 2.0, long: y.nucleus.iter().any(|v| long(v)), high: y.nucleus.iter().any(|v| toned(v)),
                stave: stave_of(y), word: w, first: k == 0, last: k == n - 1, coda: !y.coda.is_empty(),
                onset: y.appendix.as_ref().map_or(0, |a| a.len()) + y.onset.len() > 0,
                tail: ipa_of(y.nucleus.iter().chain(y.coda.iter())),
            });
        }
        w += 1;
    }
    out
}

struct Phrase { english: String, spelling: String, ipa: String, gloss: String, sentences: Vec<Value>, syllables: Vec<Syl>, words: usize, last_word: String }

#[derive(Clone)]
struct Line<'a> { phrases: Vec<&'a Phrase>, syllables: Vec<Syl>, breaks: Vec<usize>, rhyme: String, beats: usize, last_word: String }

fn line_of<'a>(phrases: &[&'a Phrase]) -> Line<'a> {
    let mut syl: Vec<Syl> = vec![];
    let mut breaks = vec![];
    let mut w = 0;
    for p in phrases {
        if !syl.is_empty() { breaks.push(syl.len()); }
        for y in &p.syllables { let mut y = y.clone(); y.word += w; syl.push(y); }
        w += p.words;
    }
    for i in 0..syl.len().saturating_sub(1) {
        if syl[i].last && syl[i].coda && syl[i + 1].first && !syl[i + 1].onset { syl[i].heavy = syl[i].long; }
    }
    let mut r: isize = -1;
    for i in (0..syl.len()).rev() { if syl[i].stress == 1.0 { r = i as isize; break; } }
    if r < 0 { r = syl.len() as isize - 1; }
    let rhyme = if r < 0 { String::new() } else { let r = r as usize; format!("{}{}", syl[r].tail, syl[r + 1..].iter().map(|y| y.ipa.as_str()).collect::<String>()) };
    let beats = syl.iter().filter(|y| y.stress == 1.0).count();
    Line { phrases: phrases.to_vec(), syllables: syl, breaks, rhyme, beats, last_word: phrases[phrases.len() - 1].last_word.clone() }
}

// ── composing ────────────────────────────────────────────────────────────────

fn shuffled<T: Clone>(rng: &mut Rng, arr: &[T]) -> Vec<T> {
    let mut out = arr.to_vec();
    let mut i = out.len();
    while i > 1 {
        i -= 1;
        let j = rng.int(0, i as i64) as usize;
        out.swap(i, j);
    }
    out
}

fn strip_end(s: &str) -> String { s.trim_end_matches(['.', '!', '?']).to_string() }
fn join(sentences: &[Value], k: &str, sep: &str, skip_empty: bool) -> String {
    let parts: Vec<String> = sentences.iter().map(|x| match x.get(k) { None | Some(Value::Null) => String::new(), Some(v) => v.js_str() }).collect();
    let parts: Vec<String> = if skip_empty { parts.into_iter().filter(|p| !p.is_empty()).collect() } else { parts };
    parts.join(sep)
}

fn phrase_of(st: &PoState, pos: &HashMap<&str, &str>, say: &dyn Fn(&str) -> Result<Value, String>, english: &str) -> Option<Phrase> {
    let r = say(english).ok()?;
    let sentences = r.get("sentences").and_then(|s| s.as_array()).filter(|s| !s.is_empty())?;
    if r.get("missing").map_or(false, |m| m.as_array().map_or(false, |a| !a.is_empty())) { return None; }
    let syllables = phrase_syllables(st, pos, sentences);
    if syllables.is_empty() { return None; }
    let words: Vec<&Value> = words_of(sentences).into_iter().filter(|w| w.get("form").and_then(|f| f.as_array()).map_or(false, |a| !a.is_empty())).collect();
    Some(Phrase {
        english: english.to_string(), spelling: strip_end(&join(sentences, "spelling", " ", false)), ipa: join(sentences, "ipa", " ", false),
        gloss: join(sentences, "gloss", " | ", true), sentences: sentences.clone(), syllables, words: words.len(),
        last_word: words.last().map_or(String::new(), |w| w.get("ipa").map_or(String::new(), |v| v.js_str())),
    })
}

fn theme_lines(theme: &Value, by: &IndexMap<&str, &Entry>, rng: &mut Rng) -> Vec<String> {
    let strs = |k: &str| -> Vec<String> { theme[k].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).filter(|g| by.contains_key(g.as_str())).collect() };
    let n = strs("nouns");
    let a = strs("adjs");
    let v: Vec<String> = theme["verbs"].as_array().unwrap().iter().filter(|x| by.contains_key(x[0].as_str().unwrap())).map(|x| x[1].as_str().unwrap().to_string()).collect();
    let mut out = vec![];
    for x in &n {
        for s in &v { out.push(format!("The {} {}.", x, s)); }
        for y in &a { out.push(format!("The {} is {}.", x, y)); }
    }
    for x in &n { for y in &a { for s in &v { out.push(format!("The {} {} {}.", y, x, s)); } } }
    shuffled(rng, &out)
}

fn misfit(device: &str, form: &Form, k: usize, line: &Line, done: &[Line]) -> usize {
    let mut bad = 0usize;
    let syl = &line.syllables;
    if let Some(s) = &form.syllables { bad += syl.len().abs_diff(s[k]); }
    if let Some(b) = &form.beats { bad += line.beats.abs_diff(b[k]); }
    if device == "quantitative" && syl.len() == 8 {
        let odd = k % 2 == 0;
        if syl[4].heavy { bad += 1; }
        if !syl[5].heavy { bad += 1; }
        if syl[6].heavy != odd { bad += 1; }
    }
    if device == "tonal" && syl.len() >= 4 {
        if syl[1].high == syl[3].high { bad += 1; }
        if k > 0 && done[k - 1].syllables.len() >= 2 {
            let prev = done[k - 1].syllables[1].high;
            if if k % 2 == 1 { syl[1].high == prev } else { syl[1].high != prev } { bad += 1; }
        }
    }
    if device == "alliterative" {
        let half = line.breaks[0];
        let a: Vec<&Syl> = syl[..half].iter().filter(|y| y.stress == 1.0).collect();
        let b: Vec<&Syl> = syl[half..].iter().filter(|y| y.stress == 1.0).collect();
        if a.len() < 2 { bad += 1; }
        if b.is_empty() { bad += 2; } else if !a.iter().any(|y| y.stave == b[0].stave) { bad += 2; }
    }
    for &(x, y) in &form.rhymes {
        if x == k { if let Some(d) = done.get(y) { if line.rhyme != d.rhyme || line.last_word == d.last_word { bad += 1; } } }
    }
    bad
}

fn marks_of(device: &str, line: &Line) -> Vec<&'static str> {
    line.syllables.iter().map(|y| match device {
        "quantitative" => if y.heavy { "–" } else { "⏑" },
        "tonal" => if y.high { "●" } else { "○" },
        "alliterative" | "accentual" => if y.stress == 1.0 { "/" } else { "x" },
        _ => "·",
    }).collect()
}

fn staves_of(line: &Line) -> Vec<usize> {
    let half = line.breaks.first().copied().unwrap_or(line.syllables.len());
    let first = line.syllables.iter().enumerate().skip(half).find(|(_, y)| y.stress == 1.0);
    let key = match first { None => return vec![], Some((_, y)) => y.stave.clone() };
    line.syllables.iter().enumerate().filter(|(_, y)| y.stress == 1.0 && y.stave == key).map(|(i, _)| i).collect()
}

fn lower(s: &str, i: usize) -> String { if i > 0 { format!("{}{}", char_at16(s, 0).to_lowercase(), slice16(s, 1, None)) } else { s.to_string() } }

fn line_out(device: &str, line: &Line, bad: usize) -> Map<String, Value> {
    let p = &line.phrases;
    let mut o = Map::new();
    o.insert("english".into(), json!(p.iter().enumerate().map(|(i, x)| lower(&strip_end(&x.english), i)).collect::<Vec<_>>().join(", ")));
    o.insert("spelling".into(), json!(p.iter().enumerate().map(|(i, x)| lower(&x.spelling, i)).collect::<Vec<_>>().join(if device == "alliterative" { " | " } else { ", " })));
    o.insert("ipa".into(), json!(p.iter().map(|x| x.ipa.as_str()).collect::<Vec<_>>().join(" | ")));
    o.insert("gloss".into(), json!(p.iter().map(|x| x.gloss.as_str()).collect::<Vec<_>>().join(" | ")));
    o.insert("sentences".into(), Value::Array(p.iter().flat_map(|x| x.sentences.iter().cloned()).collect()));
    o.insert("syllables".into(), json!(line.syllables.iter().map(|y| y.ipa.as_str()).collect::<Vec<_>>()));
    o.insert("marks".into(), json!(marks_of(device, line)));
    o.insert("breaks".into(), json!(line.breaks));
    o.insert("staves".into(), json!(if device == "alliterative" { staves_of(line) } else { vec![] }));
    o.insert("count".into(), json!(line.syllables.len()));
    o.insert("beats".into(), json!(line.beats));
    o.insert("rhyme".into(), json!(line.rhyme));
    o.insert("fits".into(), json!(bad == 0));
    o
}

fn compose_lines(st: &PoState, pos: &HashMap<&str, &str>, say: &dyn Fn(&str) -> Result<Value, String>, seed: &dyn JsStr, device: &str, form: &Form, by: &IndexMap<&str, &Entry>)
    -> (&'static Value, Vec<Map<String, Value>>, Option<usize>) {
    let mut trng = crate::derive!(seed.js_str(), "poetry", "theme");
    let theme = &themes()[trng.int(0, themes().len() as i64 - 1) as usize];
    let english = theme_lines(theme, by, &mut crate::derive!(seed.js_str(), "poetry", "lines", theme["id"].as_str().unwrap()));
    let mut pool: Vec<Phrase> = vec![];
    for en in &english {
        if pool.len() >= POOL { break; }
        if let Some(p) = phrase_of(st, pos, say, en) { pool.push(p); }
    }
    let mut cands: Vec<Vec<&Phrase>> = if form.halves { vec![] } else { pool.iter().map(|p| vec![p]).collect() };
    let base: Vec<&Phrase> = pool.iter().take(PAIRS_FROM).collect();
    for (i, x) in base.iter().enumerate() { for (j, y) in base.iter().enumerate() { if i != j { cands.push(vec![*x, *y]); } } }
    let mut form = form.clone();
    let mut size = None;
    if let Some(choose) = &form.choose {
        let mut most: isize = -1;
        for &n in choose {
            let c = cands.iter().filter(|x| x.iter().map(|p| p.syllables.len()).sum::<usize>() == n).count() as isize;
            if c > most { most = c; size = Some(n); }
        }
        form.syllables = Some(vec![size.unwrap(); form.lines]);
    }
    let mut done: Vec<Line> = vec![];
    let mut used: Vec<&str> = vec![];
    let mut lines = vec![];
    for k in 0..form.lines {
        let mut best: Option<Line> = None;
        let mut best_bad = usize::MAX;
        for c in &cands {
            if c.iter().any(|p| used.contains(&p.english.as_str())) { continue; }
            let line = line_of(c);
            let bad = misfit(device, &form, k, &line, &done);
            if bad < best_bad { best = Some(line); best_bad = bad; if bad == 0 { break; } }
        }
        let best = match best { Some(b) => b, None => break };
        for p in &best.phrases { used.push(p.english.as_str()); }
        lines.push(line_out(device, &best, best_bad));
        done.push(best);
    }
    (theme, lines, size)
}

fn compose_couplets(st: &PoState, pos: &HashMap<&str, &str>, say: &dyn Fn(&str) -> Result<Value, String>, seed: &dyn JsStr, by: &IndexMap<&str, &Entry>) -> Vec<Map<String, Value>> {
    let mut rng = crate::derive!(seed.js_str(), "poetry", "couplets");
    let s = |v: &Value| v.as_str().unwrap().to_string();
    let mut frames: Vec<(String, String, String, String)> = vec![];   // (a, b, line a, line b)
    for d in dyads() {
        let (a, b) = (s(&d["a"]), s(&d["b"]));
        if !by.contains_key(a.as_str()) || !by.contains_key(b.as_str()) { continue; }
        let v = &d["v"];
        if by.contains_key(v[0][0].as_str().unwrap()) && by.contains_key(v[1][0].as_str().unwrap()) {
            frames.push((a.clone(), b.clone(), format!("The {} {}.", a, s(&v[0][1])), format!("The {} {}.", b, s(&v[1][1]))));
        }
        let adj = &d["adj"];
        if by.contains_key(adj[0].as_str().unwrap()) && by.contains_key(adj[1].as_str().unwrap()) {
            frames.push((a.clone(), b.clone(), format!("The {} is {}.", a, s(&adj[0])), format!("The {} is {}.", b, s(&adj[1]))));
        }
    }
    let skel = |p: &Phrase| -> String {
        words_of(&p.sentences).iter().map(|w| {
            let content = w.get("entryId").and_then(|x| x.as_str()).and_then(|id| pos.get(id)).map_or(false, |p| CONTENT.contains(p));
            if content { "X".to_string() } else { match w.get("gloss") { None | Some(Value::Null) => String::new(), Some(g) => g.js_str() } }
        }).collect::<Vec<_>>().join(" ")
    };
    let mut lines = vec![];
    let mut used: Vec<String> = vec![];
    for (a, b, la, lb) in shuffled(&mut rng, &frames) {
        if lines.len() >= 4 { break; }
        if used.contains(&a) { continue; }
        let pa = phrase_of(st, pos, say, &la);
        let pb = phrase_of(st, pos, say, &lb);
        let (pa, pb) = match (pa, pb) { (Some(x), Some(y)) => (x, y), _ => continue };
        if skel(&pa) != skel(&pb) { continue; }
        used.push(a.clone());
        for (p, pair) in [(&pa, &a), (&pb, &b)] {
            let line = line_of(&[p]);
            let mut o = line_out("parallel", &line, 0);
            o.insert("pair".into(), json!(pair));
            lines.push(o);
        }
    }
    lines
}

/// `poem(state, say, seed, device)`.
pub fn poem(st: &PoState, say: &dyn Fn(&str) -> Result<Value, String>, seed: &dyn JsStr, device: Option<&str>) -> Value {
    let info = device_for(st, seed);
    let dev = match device { Some(d) if info.eligible.iter().any(|e| e == d) => d.to_string(), _ => info.device.clone() };
    let form = form_of(&dev, &info);
    let by = crate::lexicon::calendar::words_by(st.entries);
    let mut pos: HashMap<&str, &str> = HashMap::default();
    for e in st.entries { pos.insert(e.id.as_str(), e.pos.as_str()); }
    let (theme_id, title, mut lines, size) = if dev == "parallel" {
        (json!("parallel"), json!("Couplets"), compose_couplets(st, &pos, say, seed, &by), None)
    } else {
        let (t, l, s) = compose_lines(st, &pos, say, seed, &dev, &form, &by);
        (t["id"].clone(), t["title"].clone(), l, s)
    };
    let form_text = match size { None => form.text.clone(), Some(n) => form.text.replacen("{n}", number_word(n), 1) };
    for (k, l) in lines.iter_mut().enumerate() {
        l.insert("scheme".into(), json!(if form.rhymes.iter().any(|&(x, y)| x == k || y == k) { "a" } else { "" }));
    }
    let d = &devices()[&dev];
    let translation = lines.iter().map(|l| l["english"].as_str().unwrap().to_string()).collect::<Vec<_>>().join("\n");
    let kept = lines.iter().filter(|l| l["fits"] == Value::Bool(true)).count();
    let mut o = Map::new();
    o.insert("device".into(), json!(dev));
    o.insert("name".into(), d["name"].clone());
    o.insert("earth".into(), d["earth"].clone());
    o.insert("mark".into(), d["mark"].clone());
    o.insert("form".into(), json!(form_text));
    o.insert("why".into(), json!(info.why));
    o.insert("eligible".into(), json!(info.eligible));
    o.insert("chosen".into(), json!(info.device));
    o.insert("rhyme".into(), json!(info.rhyme));
    o.insert("measures".into(), info.measures.to_value());
    o.insert("theme".into(), theme_id);
    o.insert("title".into(), title);
    o.insert("lines".into(), Value::Array(lines.into_iter().map(Value::Object).collect()));
    o.insert("translation".into(), json!(translation));
    o.insert("kept".into(), json!(kept));
    Value::Object(o)
}
