//! js/engine/script/adopt.js: a script invented from a language's own words (pictures read for their sound), and a
//! script taken up by another language (each sign read by the first sound of the borrower's own word for it).
//!
//! Stages and signs are JS objects whose key order shows in the output, so they are kept as JSON (`Value`, an
//! insertion-ordered map); glyphs go through [`Glyph`] where they are changed.
use super::evolve::{distinguish, drift, mirror as mirror_glyph};
use super::obj::{js_string, Sign};
use super::pictograms::{drawable, pictogram};
use super::strokes::{fit, glyph, Glyph, Stroke, P};
use crate::features::{MANNERS, PLACES};
use crate::js::{char_at16, ord, to16};
use crate::jsmath;
use crate::phonology::phonotactics::{syllabify, PtView};
use crate::rng::Rng;
use crate::types::{truthy, Features, Ph, PhType, Phoneme};
use serde_json::{json, Map, Value};
use crate::fx::{HashMap, HashSet};
use std::sync::Arc;

// ---------------------------------------------------------------------------------------------------------------
// The part of a language state the scripts read
// ---------------------------------------------------------------------------------------------------------------

/// An entry as the scripts read it (`gloss`, `form`, `core`, `retired`, `paradigm`, `sameWordAs`, `rank`, ...).
#[derive(Clone, Debug)]
pub struct SEntry {
    pub id: String,
    pub gloss: Option<String>,
    pub ipa: Option<String>,
    pub form: Vec<Ph>,
    pub core: bool,
    /// `e.rank` (None: undefined or null)
    pub rank: Option<f64>,
    pub retired: bool,
    pub paradigm: bool,
    pub same_word_as: bool,
    /// `e.domain` (None: undefined or null)
    pub domain: Option<String>,
}

/// `{langId, inventory: {consonants, vowels}, phonotactics, entries}`.
#[derive(Clone, Debug)]
pub struct SState {
    pub lang_id: String,
    /// `state.inventory` exists
    pub has_inventory: bool,
    pub consonants: Vec<Ph>,
    pub vowels: Vec<Ph>,
    /// None: `state.phonotactics` is undefined (the default is used)
    pub pt: Option<PtView>,
    pub entries: Vec<SEntry>,
}

impl SState {
    pub fn from_state(s: &crate::types::LangState) -> SState {
        SState {
            lang_id: s.lang_id.clone(), has_inventory: true, consonants: s.inventory.consonants.clone(), vowels: s.inventory.vowels.clone(),
            pt: Some(PtView::from_value(&serde_json::to_value(&s.phonotactics).expect("phonotactics"))),
            entries: s.entries.iter().map(|e| SEntry {
                id: e.id.clone(), gloss: Some(e.gloss.clone()), ipa: Some(e.ipa.clone()), form: e.form.clone(), core: e.core, rank: Some(e.rank),
                retired: e.retired(), paradigm: truthy(e.get("paradigm")), same_word_as: truthy(e.get("sameWordAs")), domain: Some(e.domain.clone()),
            }).collect(),
        }
    }
    /// The pt `syllabify(form, state.phonotactics)` uses.
    pub fn pt(&self) -> PtView { self.pt.clone().unwrap_or_else(PtView::default_pt) }
}

// ---------------------------------------------------------------------------------------------------------------
// Small JS helpers
// ---------------------------------------------------------------------------------------------------------------

/// `/[˥-˩ːʰʼ̞̃]/gu` removed.
pub fn base(ipa: &str) -> String {
    ipa.chars().filter(|&c| !(('\u{2E5}'..='\u{2E9}').contains(&c) || matches!(c, 'ː' | 'ʰ' | 'ʼ' | '\u{31E}' | '\u{303}'))).collect()
}

/// `s.replace(/[^\w:]/g, '_')` (no u flag: every UTF-16 unit outside `[A-Za-z0-9_:]` + `extra` is one `_`).
pub fn sanitize(s: &str, extra: &str) -> String {
    let ok: Vec<u16> = to16(extra);
    let out: Vec<u16> = to16(s).into_iter().map(|u| if (u < 128 && ((u as u8).is_ascii_alphanumeric() || u == b'_' as u16)) || ok.contains(&u) { u } else { b'_' as u16 }).collect();
    String::from_utf16_lossy(&out)
}

/// A JS object: `{k: v, ...}`, an undefined value (None) left out.
pub fn obj(pairs: Vec<(&str, Option<Value>)>) -> Value {
    let mut m = Map::new();
    for (k, v) in pairs { if let Some(v) = v { m.insert(k.to_string(), v); } }
    Value::Object(m)
}

/// `o?.[k]` on JSON (None for undefined)
pub fn at<'a>(o: Option<&'a Value>, k: &str) -> Option<&'a Value> { o.and_then(|o| o.get(k)) }
/// `o?.[k]` when it is a string
pub fn at_str<'a>(o: Option<&'a Value>, k: &str) -> Option<&'a str> { at(o, k).and_then(|v| v.as_str()) }
/// JS truthiness of `o?.[k]`
pub fn at_truthy(o: Option<&Value>, k: &str) -> bool { truthy(at(o, k)) }
/// `a ?? b` on JSON (null and undefined fall through)
pub fn nn<'a>(a: Option<&'a Value>) -> Option<&'a Value> { a.filter(|v| !v.is_null()) }
/// `a || b` on JSON: the first truthy, else the last one (as JS gives it)
pub fn or_chain(vals: &[Option<Value>]) -> Option<Value> {
    for (i, v) in vals.iter().enumerate() { if truthy(v.as_ref()) || i == vals.len() - 1 { return v.clone(); } }
    None
}
fn s(v: &str) -> Value { Value::String(v.to_string()) }

// ---------------------------------------------------------------------------------------------------------------
// firstSyllable, wordFor
// ---------------------------------------------------------------------------------------------------------------

/// `{onset, vowel, cv}`
#[derive(Clone, Debug, PartialEq)]
pub struct FirstSyl { pub onset: Vec<String>, pub vowel: Option<String>, pub cv: String }
impl FirstSyl {
    pub fn to_value(&self) -> Value { json!({"onset": self.onset, "vowel": self.vowel, "cv": self.cv}) }
}

/// The first syllable of a word as a CV string, from its phonemes.
pub fn first_syllable<T: std::borrow::Borrow<Phoneme>>(form: &[T]) -> FirstSyl {
    let vowel = form.iter().map(|p| p.borrow()).find(|p| p.kind == PhType::V);
    let mut onset = vec![];
    for p in form.iter().map(|p| p.borrow()) { if p.kind == PhType::V { break; } onset.push(base(&p.ipa)); }
    let cv = format!("{}{}", onset.last().cloned().unwrap_or_default(), vowel.map(|v| base(&v.ipa)).unwrap_or_default());
    FirstSyl { onset, vowel: vowel.map(|v| base(&v.ipa)), cv }
}

/// The word a language has for a concept, live and its own.
pub fn word_for<'a>(state: &'a SState, concept: &str) -> Option<&'a SEntry> {
    let g = |e: &SEntry| e.gloss.as_deref() == Some(concept);
    state.entries.iter().find(|e| g(e) && e.core && !e.retired && !e.paradigm && !e.same_word_as)
        .or_else(|| state.entries.iter().find(|e| g(e) && !e.retired && !e.paradigm))
}

// ---------------------------------------------------------------------------------------------------------------
// inventScript
// ---------------------------------------------------------------------------------------------------------------

/// inventScript's options (name and year as given: None is undefined).
#[derive(Clone, Debug)]
pub struct InventOpts {
    pub id: Value, pub name: Option<Value>, pub year: Option<Value>, pub ductus: Value, pub direction: Value,
    pub max_signs: f64, pub frame: Value, pub vary: f64, pub by_use: bool,
}
impl InventOpts {
    pub fn from_value(v: &Value) -> InventOpts {
        let d = |k: &str, def: Value| v.get(k).cloned().unwrap_or(def);
        InventOpts {
            id: v.get("id").cloned().unwrap_or(Value::Null), name: v.get("name").cloned(), year: v.get("year").cloned(),
            ductus: d("ductus", s("painted")), direction: d("direction", s("ttb")), max_signs: v.get("maxSigns").and_then(|x| x.as_f64()).unwrap_or(96.0),
            frame: d("frame", Value::Null), vary: v.get("vary").and_then(|x| x.as_f64()).unwrap_or(0.02), by_use: truthy(v.get("byUse")),
        }
    }
}

/// Invent a script from a language's own words: a sign for each drawable concept the language has a word for.
pub fn invent_script(o: &InventOpts, state: &SState, rng: &mut Rng) -> Value {
    let mut signs: Vec<Value> = vec![];
    let mut order: Vec<&str> = drawable();
    if o.by_use {
        let rank = |c: &str| word_for(state, c).and_then(|w| w.rank).unwrap_or(9999.0);
        order.sort_by(|a, b| ord(rank(a) - rank(b)));
    }
    let framed = |g: Glyph| -> Glyph {
        if o.frame.as_str() != Some("round") { return g; }
        let inner = fit(&g, 0.26, 0.74);
        let ring = Stroke::pcc(vec![[0.5, 0.1], [0.82, 0.16], [0.9, 0.5], [0.82, 0.84], [0.5, 0.9], [0.18, 0.84], [0.1, 0.5], [0.18, 0.16]], true, true);
        let mut st = vec![ring];
        st.extend(inner.strokes);
        Glyph::new(st)
    };
    let id = js_string(Some(&o.id));
    for concept in order {
        if signs.len() as f64 >= o.max_signs { break; }
        let Some(w) = word_for(state, concept) else { continue };
        let Some(pic) = pictogram(concept) else { continue };
        let pic = framed(drift(&pic, rng, o.vary));
        let syl = first_syllable(&w.form);
        let key: String = concept.chars().filter(|c| c.is_ascii_lowercase()).collect();
        signs.push(obj(vec![
            ("id", Some(s(&format!("{}:{}", id, key)))), ("concept", Some(s(concept))), ("word", w.ipa.clone().map(Value::String)), ("wordGloss", Some(s(concept))),
            ("value", Some(json!({"word": concept, "syllable": syl.cv, "onset": syl.onset.last().filter(|x| !x.is_empty()), "vowel": syl.vowel}))),
            ("glyph", Some(pic.to_value())), ("from", Some(Value::Null)),
        ]));
    }
    let n = signs.len();
    obj(vec![
        ("id", Some(o.id.clone())), ("name", o.name.clone()), ("year", o.year.clone()), ("language", Some(s(&state.lang_id))), ("type", Some(s("pictographic"))),
        ("direction", Some(o.direction.clone())), ("ductus", Some(o.ductus.clone())), ("signs", Some(Value::Array(signs))), ("parent", Some(Value::Null)), ("invented", Some(json!(true))),
        ("changes", Some(json!([obj(vec![("year", o.year.clone()), ("kind", Some(s("invention"))), ("note", Some(s(&format!("{} signs drawn as pictures of the words they stand for", n)))),
            ("analogue", Some(s("Sumerian, Egyptian and Chinese writing each began as pictures of words: the Sumerian head, mouth, water and grain; the Egyptian owl, hand and reed")))])]))),
    ])
}

// ---------------------------------------------------------------------------------------------------------------
// adoptScript
// ---------------------------------------------------------------------------------------------------------------

/// adoptScript's options. `ductus` None is undefined (the donor's then); `direction` None or null is null.
#[derive(Clone, Debug)]
pub struct AdoptOpts { pub id: Value, pub name: Option<Value>, pub year: Option<Value>, pub ductus: Option<Value>, pub direction: Option<Value>, pub reform: bool, pub kind: Option<Value> }
impl AdoptOpts {
    pub fn from_value(v: &Value) -> AdoptOpts {
        AdoptOpts {
            id: v.get("id").cloned().unwrap_or(Value::Null), name: v.get("name").cloned(), year: v.get("year").cloned(), ductus: v.get("ductus").cloned(),
            direction: v.get("direction").cloned(), reform: truthy(v.get("reform")), kind: v.get("kind").cloned(),
        }
    }
}

struct Cand { di: usize, word: Value, acrophony: bool, sound: Option<String>, vowel_initial: bool }

fn sv(sign: &Value) -> Option<&str> { at_str(sign.get("value"), "sound") }
fn sound_eq(sign: &Value, x: &str) -> bool { sv(sign) == Some(x) }

/// A language takes up a script: the donor's signs keep their shapes and take the values the borrower's sounds and
/// words give them.
pub fn adopt_script(o: &AdoptOpts, donor: &Value, state: &SState, rng: &mut Rng) -> Result<Value, String> {
    let id = js_string(Some(&o.id));
    let mut taken_ids: HashMap<String, usize> = HashMap::default();
    let mut uniq = |b: String| { let n = taken_ids.get(&b).copied().unwrap_or(0) + 1; taken_ids.insert(b.clone(), n); if n == 1 { b } else { format!("{}~{}", b, n) } };
    let mut cons: Vec<String> = vec![];
    for c in &state.consonants { let b = base(&c.ipa); if !cons.contains(&b) { cons.push(b); } }
    let mut vows: Vec<String> = vec![];
    for v in &state.vowels { let b = base(&v.ipa); if !vows.contains(&b) { vows.push(b); } }
    let kind: String = match &o.kind { Some(k) if truthy(Some(k)) => js_string(Some(k)), _ => script_kind(state, &cons, &vows).to_string() };
    let direction = o.direction.clone().unwrap_or(Value::Null);
    let ddir = donor.get("direction");
    let turn: Option<&str> = if direction.as_str() == Some("boustrophedon") || !truthy(Some(&direction)) || Some(&direction) == ddir { None }
        else if is_horizontal(Some(&direction)) != is_horizontal(ddir) { Some("rotate") } else { Some("mirror") };
    let prep = |g: Option<&Value>| -> Result<Option<Value>, String> {
        if turn == Some("mirror") {
            let g = g.filter(|g| g.is_object()).ok_or_else(|| "Cannot read properties of undefined (reading 'strokes')".to_string())?;
            Ok(Some(mirror_glyph(&Glyph::from_value(g)).to_value()))
        } else { Ok(g.cloned()) }
    };
    let empty = vec![];
    let dsigns: &Vec<Value> = donor.get("signs").and_then(|x| x.as_array()).unwrap_or(&empty);
    let did = |i: usize| js_string(dsigns[i].get("id"));

    // 1. each donor sign's value for this borrower
    let candidates: Vec<Cand> = dsigns.iter().enumerate().map(|(di, sg)| {
        let w = if truthy(sg.get("concept")) { sg.get("concept").and_then(|c| c.as_str()).and_then(|c| word_for(state, c)) } else { None };
        let syl = w.map(|w| first_syllable(&w.form));
        let sound = match &syl {
            Some(syl) => if !syl.onset.is_empty() { syl.onset.last().cloned() } else { syl.vowel.clone() },
            None => {
                let v = sg.get("value");
                let onset = at(v, "onset").filter(|x| truthy(Some(x))).map(|x| js_string(Some(x)));
                let first = onset.or_else(|| at_str(v, "syllable").filter(|x| !x.is_empty()).map(|x| char_at16(x, 0)));
                nearest_sound(first.as_deref(), &cons)
            }
        };
        Cand { di, word: w.and_then(|w| w.ipa.clone()).map(Value::String).unwrap_or(Value::Null), acrophony: w.is_some(), sound, vowel_initial: syl.as_ref().map_or(false, |s| s.onset.is_empty()) }
    }).collect();

    let mut signs: Vec<Value> = vec![];
    let mut used: HashSet<String> = HashSet::default();
    let mut take = |c: &Cand, value: Value, origin: String, signs: &mut Vec<Value>, used: &mut HashSet<String>| -> Result<(), String> {
        let d = &dsigns[c.di];
        used.insert(js_string(d.get("id")));
        let key = or_chain(&[value.get("sound").cloned(), value.get("syllable").cloned(), value.get("word").cloned()]);
        let sid = uniq(sanitize(&format!("{}:{}", id, js_string(key.as_ref())), ":"));
        signs.push(obj(vec![
            ("id", Some(s(&sid))), ("concept", Some(nn(d.get("concept")).cloned().unwrap_or(Value::Null))), ("word", Some(c.word.clone())), ("value", Some(value)),
            ("glyph", prep(d.get("glyph"))?), ("from", d.get("id").cloned()), ("origin", Some(s(&origin))),
        ]));
        Ok(())
    };
    let need: Vec<String> = if kind == "abjad" { cons.clone() } else { cons.iter().chain(vows.iter()).cloned().collect() };
    // 2. a sign for each sound, the first sign whose first sound it is
    for sound in &need {
        let Some(c) = candidates.iter().find(|x| !used.contains(&did(x.di)) && x.sound.as_deref() == Some(sound.as_str())) else { continue };
        let value = json!({"sound": sound, "kind": if cons.contains(sound) { "C" } else { "V" }, "syllable": if kind == "abugida" { Value::String(format!("{}{}", sound, vows.first().map_or("undefined", |v| v.as_str()))) } else { Value::Null }});
        let d = &dsigns[c.di];
        let origin = if c.acrophony { format!("the first sound of {}'s own word for {}, {}", state.lang_id, js_string(d.get("concept")), js_string(Some(&c.word))) }
            else { let v = d.get("value"); format!("the donor's sign for {}", js_string(or_chain(&[at(v, "syllable").cloned(), at(v, "word").cloned()]).as_ref())) };
        take(c, value, origin, &mut signs, &mut used)?;
    }
    // 3. spare signs go to the vowels (Greek), or are dropped
    let spare: Vec<usize> = (0..candidates.len()).filter(|&i| !used.contains(&did(candidates[i].di))).collect();
    let missing_v: Vec<String> = if kind == "abjad" { vec![] } else { vows.iter().filter(|v| !signs.iter().any(|s| sound_eq(s, v))).cloned().collect() };
    for v in &missing_v {
        let Some(&ci) = spare.iter().find(|&&i| { let x = &candidates[i]; !used.contains(&did(x.di)) && (x.vowel_initial || !x.sound.as_ref().map_or(false, |s| cons.contains(s))) }) else { break };
        let c = &candidates[ci];
        let d = &dsigns[c.di];
        let what = match nn(d.get("concept")) { Some(x) => js_string(Some(x)), None => js_string(at(d.get("value"), "syllable")) };
        take(c, json!({"sound": v, "kind": "V"}), format!("a spare sign ({}, a sound this language lacks) put to a vowel, as Greek did with the Phoenician letters it did not need", what), &mut signs, &mut used)?;
    }
    // the donor's order
    let mut order: HashMap<String, f64> = HashMap::default();
    for (i, x) in dsigns.iter().enumerate() { order.insert(js_string(x.get("id")), i as f64); }
    let ofrom = |x: &Value| order.get(&js_string(x.get("from"))).copied().unwrap_or(f64::NAN);
    signs.sort_by(|a, b| ord(ofrom(a) - ofrom(b)));
    let dropped: Vec<Value> = candidates.iter().filter(|x| !used.contains(&did(x.di))).map(|x| {
        let d = &dsigns[x.di];
        let v = d.get("value");
        let was = nn(at(v, "sound")).or_else(|| nn(at(v, "syllable"))).or_else(|| nn(at(v, "word"))).cloned().unwrap_or(Value::Null);
        json!({"from": d.get("id").cloned().unwrap_or(Value::Null), "concept": nn(d.get("concept")).cloned().unwrap_or(Value::Null), "was": was})
    }).collect();
    // 4. sounds still without a sign
    let mut made: Vec<usize> = vec![];
    let mut features: HashMap<String, Ph> = HashMap::default();
    for p in state.consonants.iter().chain(state.vowels.iter()) { features.insert(base(&p.ipa), p.clone()); }
    let mut taken: HashSet<String> = HashSet::default();
    let glide_for = |v: &str, signs: &[Value]| -> Option<(usize, f64)> {
        let p = features.get(v)?;
        let (back3, round, h_le2) = match &p.f { Features::V(f) => (f.back == 3.0, f.round, f.height <= 2.0), Features::C(_) => (false, false, false) };
        let want: [&str; 4] = if back3 || round { ["w", "ʋ", "v", ""] } else if h_le2 { ["j", "ʝ", "ç", ""] } else { ["ʔ", "h", "ʕ", "ħ"] };
        for g in want.iter().filter(|g| !g.is_empty()) { if let Some(i) = signs.iter().position(|x| sound_eq(x, g)) { return Some((i, 0.5)); } }
        None
    };
    let mut missing: Vec<(String, (usize, f64))> = need.iter().filter(|sound| !signs.iter().any(|s| sound_eq(s, sound)))
        .filter_map(|sound| {
            let near = (if vows.contains(sound) { glide_for(sound, &signs) } else { None }).or_else(|| nearest_sign(sound, &signs, &features));
            near.map(|n| (sound.clone(), n))
        }).collect();
    missing.sort_by(|a, b| ord(a.1 .1 - b.1 .1));
    for (sound, (ni, _)) in &missing {
        let near_id = js_string(signs[*ni].get("id"));
        let options: Vec<usize> = (0..MARKS.len()).filter(|i| !taken.contains(&format!("{}|{}", near_id, i))).collect();
        if options.is_empty() { continue; }
        let mi = options[rng.pick_index(options.len()).unwrap()];
        taken.insert(format!("{}|{}", near_id, mi));
        let near_sound = sv(&signs[*ni]).map(|x| x.to_string());
        let glide = vows.contains(sound) && near_sound.as_ref().map_or(false, |x| cons.contains(x));
        let ng = signs[*ni].get("glyph").filter(|g| g.is_object()).ok_or_else(|| "Cannot read properties of undefined (reading 'strokes')".to_string())?;
        let g = mark_apply(mi, &Glyph::from_value(ng));
        let ns = js_string(signs[*ni].get("value").and_then(|v| v.get("sound")));
        let origin = if glide { format!("split from {} with {}, the glide nearest this vowel (Phoenician waw gave Greek Υ and Latin U, V, W and Y)", ns, MARKS[mi]) }
            else { format!("{} with {}, for a sound the script had no sign for", ns, MARKS[mi]) };
        let sid = uniq(sanitize(&format!("{}:{}", id, sound), ":"));
        let sign = obj(vec![
            ("id", Some(s(&sid))), ("concept", Some(Value::Null)), ("word", Some(Value::Null)), ("value", Some(json!({"sound": sound, "kind": if cons.contains(sound) { "C" } else { "V" }}))),
            ("glyph", Some(g.to_value())), ("from", Some(nn(signs[*ni].get("from")).cloned().unwrap_or(Value::Null))), ("splitFrom", signs[*ni].get("id").cloned()),
            ("origin", Some(s(&origin))), ("made", Some(json!(true))), ("split", if glide { Some(json!(true)) } else { None }),
        ]);
        signs.push(sign);
        made.push(signs.len() - 1);
    }
    // 5. every sign told from every other
    let typed: Vec<Sign> = signs.iter().map(Sign::from_value).collect();
    let distinct = distinguish(&typed, rng, 0.9)?;
    let mut marks = Map::new();
    if kind == "abugida" {
        let places = ["above", "below", "after", "before"];
        for (i, v) in vows.iter().enumerate() {
            if Some(v) == vows.first() { continue; }
            let own = distinct.iter().find(|x| x.value_of("sound").and_then(|s| s.as_str()) == Some(v.as_str()));
            let at = places[i % places.len()];
            let g = match own {
                Some(o) => shrink(o.glyph.as_ref().ok_or_else(|| "Cannot read properties of undefined (reading 'strokes')".to_string())?, at),
                None => glyph(&[Stroke::lit(match at { "above" => vec![[0.35, 0.08], [0.65, 0.08]], "below" => vec![[0.35, 0.95], [0.65, 0.95]], _ => vec![[0.93, 0.3], [0.93, 0.7]] }, &[])]),
            };
            marks.insert(v.clone(), json!({"glyph": g.to_value(), "at": at, "from": own.and_then(|o| nn(o.get("id")).cloned()).unwrap_or(Value::Null)}));
        }
    }
    let year = o.year.clone();
    let ch = |kind: &str, note: String, analogue: &str| obj(vec![("year", year.clone()), ("kind", Some(s(kind))), ("note", Some(s(&note))), ("analogue", Some(s(analogue)))]);
    let mut changes = vec![];
    let dname = js_string(donor.get("name"));
    if o.reform { changes.push(ch("reform", format!("the {} fixed by the state: a sign for each sound, every sign told from every other", kind), "the Qin standardisation of the Chinese script (221 BC); the dots that tell the Arabic letters apart (7th century)")); }
    else {
        let firsts = signs.iter().filter(|x| x.get("origin").and_then(|o| o.as_str()).map_or(false, |o| o.starts_with("the first sound"))).count();
        changes.push(ch("adoption", format!("taken up from {}: each sign read by the first sound of this language's own word for its picture ({} of {})", dname, firsts, signs.len()), "Semitic scribes read the Egyptian ox as ʔalp and the house as bet: the first alphabet (c. 1800 BC)"));
    }
    if turn == Some("mirror") { changes.push(ch("mirror", format!("written {} where {} ran {}: the signs turned over", label(Some(&direction)), dname, label(ddir)), "Greek, written left to right, mirrored the Phoenician letters, written right to left")); }
    if turn == Some("rotate") { changes.push(ch("rotate", format!("written {} where {} ran {}: the signs turned a quarter", label(Some(&direction)), dname, label(ddir)), "cuneiform signs turned a quarter when the tablets did; Mongolian turned the Uyghur letters to run down the page")); }
    if !dropped.is_empty() {
        let names: Vec<String> = dropped.iter().map(|d| nn(d.get("was")).or_else(|| nn(d.get("concept"))).cloned()).filter(|x| truthy(x.as_ref())).take(8).map(|x| js_string(x.as_ref())).collect();
        changes.push(ch("letters-lost", format!("{} of the donor's signs fell out of use, their sounds not this language's: {}{}", dropped.len(), names.join(" "), if dropped.len() > 8 { " …" } else { "" }), "Greek dropped san and koppa; Latin dropped Z and took it back for Greek loans"));
    }
    let splits: Vec<usize> = made.iter().copied().filter(|&i| truthy(signs[i].get("split"))).collect();
    if !splits.is_empty() {
        let list: Vec<String> = splits.iter().map(|&i| {
            let from = signs[i].get("from");
            let f = signs.iter().find(|x| x.get("id") == from && from.is_some()).and_then(|x| x.get("value")).and_then(|v| v.get("sound"));
            format!("{} from {}", js_string(signs[i]["value"].get("sound")), js_string(f))
        }).collect();
        changes.push(ch("splits", format!("{} vowel letters split from the glides nearest them: {}", splits.len(), list.join(", ")), "Phoenician waw became Greek Υ beside Ϝ, and Latin U, V, W and Y; yod became Greek Ι and Latin I and J"));
    }
    if made.len() > splits.len() {
        let list: Vec<String> = made.iter().filter(|&&i| !truthy(signs[i].get("split"))).map(|&i| js_string(signs[i]["value"].get("sound"))).collect();
        changes.push(ch("new-signs", format!("{} signs made for sounds the script lacked: {}", made.len() - splits.len(), list.join(" ")), "Old English þ and ð, Czech č and š, Cyrillic ж and ш"));
    }
    let fresh = distinct.iter().filter(|x| x.get("markedAt").and_then(|m| m.as_str()) == Some("now")).count();
    if fresh > 0 { changes.push(ch("marks", format!("{} signs took a dot or bar to be told from another", fresh), "the Arabic dots; Hebrew shin and sin")); }
    let out_signs: Vec<Value> = distinct.iter().map(|x| { let mut v = x.to_value(); v.as_object_mut().unwrap().shift_remove("markedAt"); v }).collect();
    let dirv = if truthy(Some(&direction)) { Some(direction.clone()) } else { ddir.cloned() };
    let ductus = match &o.ductus { Some(d) => Some(d.clone()), None => donor.get("ductus").cloned() };
    Ok(obj(vec![
        ("id", Some(o.id.clone())), ("name", o.name.clone()), ("year", o.year.clone()), ("language", Some(s(&state.lang_id))), ("type", Some(s(&kind))),
        ("direction", dirv), ("ductus", ductus), ("signs", Some(Value::Array(out_signs))), ("parent", donor.get("id").cloned()), ("invented", Some(json!(false))),
        ("changes", Some(Value::Array(changes))), ("dropped", Some(Value::Array(dropped))),
        ("inherent", if kind == "abugida" { vows.first().map(|v| s(v)) } else { Some(Value::Null) }),
        ("marks", Some(if kind == "abugida" { Value::Object(marks) } else { Value::Null })),
    ]))
}

/// A sign made small for a vowel mark: a third of the size, set above, below, after or before.
pub fn shrink(g: &Glyph, at: &str) -> Glyph {
    let k = 0.36;
    let (dx, dy) = match at { "above" => (0.32, -0.08), "below" => (0.32, 0.72), "after" => (0.72, 0.32), _ => (-0.08, 0.32) };
    Glyph::new(g.strokes.iter().filter(|s| !s.headline()).map(|s| s.with_pts(s.pts.iter().map(|&[x, y]| [dx + x * k, dy + y * k]).collect())).collect())
}

/// abugida, abjad or alphabet, from the language's sounds and syllables.
pub fn script_kind(state: &SState, cons: &[String], vows: &[String]) -> &'static str {
    let pt = state.pt();
    let (mut open, mut n) = (0.0, 0.0);
    for e in state.entries.iter().filter(|e| e.core && !e.retired && !e.paradigm && !e.form.is_empty()).take(300) {
        for s in syllabify(&e.form, &pt) { n += 1.0; if s.coda.is_empty() { open += 1.0; } }
    }
    let open_share = if n != 0.0 { open / n } else { 1.0 };
    if vows.len() <= 5 && open_share >= 0.85 { return "abugida"; }
    if cons.len() >= 20 && vows.len() <= 4 { return "abjad"; }
    "alphabet"
}

fn is_horizontal(d: Option<&Value>) -> bool { matches!(d.and_then(|d| d.as_str()), Some("ltr" | "rtl" | "boustrophedon")) }
fn label(d: Option<&Value>) -> String {
    match d.and_then(|d| d.as_str()) {
        Some("ltr") => "left to right".into(), Some("rtl") => "right to left".into(), Some("ttb") => "top to bottom".into(), Some("boustrophedon") => "as the ox ploughs".into(),
        _ => js_string(d),
    }
}

/// The nearest of the borrower's consonants to a sound the donor wrote.
fn nearest_sound(ipa: Option<&str>, cons: &[String]) -> Option<String> {
    let ipa = ipa.filter(|x| !x.is_empty())?;
    if cons.iter().any(|c| c == ipa) { return Some(ipa.to_string()); }
    let (mut best, mut bd) = (None, f64::INFINITY);
    for c in cons { let d = sound_dist(ipa, c); if d < bd { bd = d; best = Some(c.clone()); } }
    best
}
fn nearest_sign(sound: &str, signs: &[Value], features: &HashMap<String, Ph>) -> Option<(usize, f64)> {
    let (mut best, mut bd) = (None, f64::INFINITY);
    let a = features.get(sound);
    for (i, s) in signs.iter().enumerate() {
        let Some(snd) = sv(s).filter(|x| !x.is_empty()) else { continue };
        if truthy(s.get("made")) { continue; }
        let b = features.get(snd);
        let d = match (a, b) { (Some(a), Some(b)) => feature_dist(a, b), _ => sound_dist(sound, snd) };
        if d < bd { bd = d; best = Some(i); }
    }
    best.map(|i| (i, bd))
}

fn idx(list: &[&str], x: &str) -> f64 { list.iter().position(|y| *y == x).map_or(-1.0, |i| i as f64) }
/// The engine's own features: the distance contact.js uses when a borrower hears a foreign sound.
pub fn feature_dist(a: &Phoneme, b: &Phoneme) -> f64 {
    if a.kind != b.kind { return 100.0; }
    match (&a.f, &b.f) {
        (Features::V(x), Features::V(y)) => jsmath::abs(x.height - y.height) * 1.4 + jsmath::abs(x.back - y.back) * 1.2 + if x.round == y.round { 0.0 } else { 1.0 },
        (Features::C(x), Features::C(y)) => {
            jsmath::abs(idx(&PLACES, &x.place) - idx(&PLACES, &y.place)) * 0.8 + jsmath::abs(idx(&MANNERS, &x.manner) - idx(&MANNERS, &y.manner)) * 1.3
                + (if x.voice == y.voice { 0.0 } else { 1.1 }) + (if x.lateral == y.lateral { 0.0 } else { 1.5 }) + (if x.aspirated == y.aspirated { 0.0 } else { 0.5 })
                + (if x.palatalised == y.palatalised { 0.0 } else { 0.4 }) + (if x.labialised == y.labialised { 0.0 } else { 0.4 }) + (if x.glottalised == y.glottalised { 0.0 } else { 0.6 })
        }
        // a type that disagrees with its features: what JS reads off them (undefined arithmetic is NaN)
        _ => f64::NAN,
    }
}
const ROWS: [&str; 7] = ["pbmɸβfvʋ", "tdnszθðɾrlɬɮ", "ʈɖɳʂʐɭ", "tʃdʒʃʒɕʑcɟɲçʝj", "kɡŋxɣwɰ", "qɢɴχʁ", "ħʕhɦʔ"];
const VROWS: [&str; 4] = ["iyɨʉɯu", "eøɘɵɤo", "ɛœɜɞʌɔ", "aɶäɑɒ"];
/// A rough distance between two IPA symbols: by the letters' rows in a small table.
pub fn sound_dist(a: &str, b: &str) -> f64 {
    if a == b { return 0.0; }
    let row = |x: &str, rows: &[&str]| rows.iter().position(|r| r.chars().any(|ch| x.contains(ch))).map_or(-1.0, |i| i as f64);
    let (ra, rb) = (row(a, &ROWS), row(b, &ROWS));
    if ra >= 0.0 && rb >= 0.0 { return jsmath::abs(ra - rb) + 0.5; }
    let (va, vb) = (row(a, &VROWS), row(b, &VROWS));
    if va >= 0.0 && vb >= 0.0 { return jsmath::abs(va - vb) + 0.5; }
    6.0
}

// ---------------------------------------------------------------------------------------------------------------
// MARKS
// ---------------------------------------------------------------------------------------------------------------

/// The labels of the ways a script makes a new letter from an old one, in order.
pub const MARKS: [&str; 12] = ["a dot above", "a dot below", "a bar above", "a bar below", "a stroke through", "a tail", "a hook", "a second stroke beside it", "the sign doubled", "an ascender", "a descender", "a ring above"];

fn dot(cx: f64, cy: f64) -> Stroke { Stroke::pcc(vec![[cx - 0.035, cy], [cx, cy - 0.035], [cx + 0.035, cy], [cx, cy + 0.035]], true, true) }
fn line(pts: Vec<P>) -> Stroke { Stroke::lit(pts, &[]) }
fn curve(pts: Vec<P>) -> Stroke { Stroke::lit(pts, &[("curve", json!(true))]) }
fn moved(g: &Glyph, f: impl Fn(P) -> P) -> Vec<Stroke> { g.strokes.iter().map(|s| s.with_pts(s.pts.iter().map(|&p| f(p)).collect())).collect() }

/// `MARKS[i].apply(g)`
pub fn mark_apply(i: usize, g: &Glyph) -> Glyph {
    let with = |extra: Vec<Stroke>| { let mut st = g.strokes.clone(); st.extend(extra); glyph(&st) };
    match i {
        0 => with(vec![dot(0.5, 0.05)]),
        1 => with(vec![dot(0.5, 0.95)]),
        2 => with(vec![line(vec![[0.25, 0.04], [0.75, 0.04]])]),
        3 => with(vec![line(vec![[0.25, 0.96], [0.75, 0.96]])]),
        4 => with(vec![line(vec![[0.2, 0.62], [0.8, 0.38]])]),
        5 => with(vec![curve(vec![[0.55, 0.9], [0.7, 0.98], [0.82, 0.92]])]),
        6 => with(vec![curve(vec![[0.88, 0.7], [0.96, 0.82], [0.86, 0.95]])]),
        7 => { let mut st = moved(g, |[x, y]| [x * 0.8, y]); st.push(line(vec![[0.92, 0.15], [0.92, 0.85]])); glyph(&st) }
        8 => { let mut st = moved(g, |[x, y]| [0.05 + x * 0.5, y]); st.extend(moved(g, |[x, y]| [0.45 + x * 0.5, y])); glyph(&st) }
        9 => { let mut st = moved(g, |[x, y]| [x, 0.3 + y * 0.7]); st.push(line(vec![[0.5, 0.02], [0.5, 0.3]])); glyph(&st) }
        10 => { let mut st = moved(g, |[x, y]| [x, y * 0.7]); st.push(line(vec![[0.5, 0.7], [0.5, 0.98]])); glyph(&st) }
        _ => with(vec![Stroke::pcc(vec![[0.44, 0.06], [0.5, 0.0], [0.56, 0.06], [0.5, 0.12]], true, true)]),
    }
}
/// The index of a mark by its label.
pub fn mark_index(label: &str) -> Option<usize> { MARKS.iter().position(|m| *m == label) }

#[allow(dead_code)]
fn _ph(p: Phoneme) -> Ph { Arc::new(p) }
