//! js/engine/morphology/grammaticalisation.js: where new morphology comes from. A content word bleaches, reduces and
//! bonds into a paradigm cell along an attested cline; and the other direction, a cell that marks nothing in any
//! class is dropped outright.
//!
//! Events and categories are JSON objects (`Value`), as the JS builds and spreads them. The state a plan reads is
//! [`GState`], the parts of `parentState` these modules read.
use crate::features::{word_to_ipa, word_to_ipa_stressed};
use crate::js::JsStr;
use crate::jsmath;
use crate::morphology::paradigm::{cell_id_of, is_irregular_class, is_mood_cell_entry, is_paradigm_entry, parse_cell_id, pad_start, stem_tail};
use crate::phonology::phonotactics::{repair_hiatus, syllabify, PtView};
use crate::rng::Rng;
use crate::soundchange::apply::{evolve_lexicon, LexOpts};
use crate::types::{truthy, Entry, Paradigm, Ph, Rest, Rule, Word};
use crate::fx::{IndexMap, IndexSet};
use serde_json::{json, Map, Value};

// ---------------------------------------------------------------------------------------------------------------
// Shared by grammaticalisation, analogy, moods, evidentials and pronouns
// ---------------------------------------------------------------------------------------------------------------

/// The parts of a language state (`parentState`, `planningState`) the plans read.
#[derive(Clone, Copy)]
pub struct GState<'a> {
    pub lang_id: &'a str,
    pub entries: &'a [Entry],
    pub paradigm: Option<&'a Paradigm>,
    /// `state.paradigm?.categories` as the JS object it is.
    pub categories: Option<&'a Value>,
    pub phonotactics: Option<&'a PtView>,
    /// `state.syntax` as the JS object it is.
    pub syntax: Option<&'a Value>,
}

/// `o?.[k]` for a JSON object, null and absent kept apart (absent = None).
pub fn get<'a>(o: Option<&'a Value>, k: &str) -> Option<&'a Value> { o.and_then(|o| o.get(k)) }
/// `o?.[k]` where null and absent read alike (`?? x`): None for both.
pub fn get_nn<'a>(o: Option<&'a Value>, k: &str) -> Option<&'a Value> { get(o, k).filter(|v| !v.is_null()) }
/// `o?.[k]` as a string, when it is one.
pub fn get_str<'a>(o: Option<&'a Value>, k: &str) -> Option<&'a str> { get(o, k).and_then(|v| v.as_str()) }
/// `String(x)` of an optional JSON value (absent is "undefined").
pub fn jstr(v: Option<&Value>) -> String { v.map_or_else(|| "undefined".into(), |v| v.js_str()) }
/// A JSON number (or NaN).
pub fn num(v: Option<&Value>) -> f64 { v.and_then(|v| v.as_f64()).unwrap_or(f64::NAN) }

/// `e.paradigm` truthy.
pub fn has_para(e: &Entry) -> bool { truthy(e.get("paradigm")) }
/// `e.form?.length` truthy.
pub fn has_form(e: &Entry) -> bool { !e.form.is_empty() }
/// The first character of a class id (`cls[0]`), "" for an empty one (undefined in JS).
pub fn cls0(cls: &str) -> &str { cls.get(..1).filter(|c| c.is_char_boundary(1)).unwrap_or("") }

/// A copy of `{a: o.a, b: o.b, ...}` with an absent key left out, as JSON.stringify leaves out undefined.
pub fn pick_keys(o: &Value, keys: &[(&str, &str)]) -> Value {
    let mut m = Map::new();
    for (to, from) in keys { if let Some(v) = o.get(*from) { m.insert((*to).into(), v.clone()); } }
    Value::Object(m)
}

/// A new grammar entry with the keys in the order the JS writes them (id, form, ipa, gloss, pos, domain, core, rank,
/// zipf, [class], syllables, irregular, derivedFrom, then `rest` in order).
#[allow(clippy::too_many_arguments)]
pub fn grammar_entry(id: String, form: Word, gloss: String, pos: &str, core: bool, rank: f64, class: Option<Option<String>>, pt: &PtView, irregular: bool, rest: Rest) -> Entry {
    Entry::new(crate::types::EntryData {
        id,
        ipa: word_to_ipa(&form),
        syllables: Some(syllabify(&form, pt).len() as f64),
        form,
        gloss,
        pos: pos.into(),
        domain: "grammar".into(),
        core,
        rank,
        zipf: Some(0.0),
        class,
        shape: None,
        stress_index: None,
        irregular,
        derived_from: None,
        rest,
        key_order: Default::default(),
    })
}

/// `[...a, ...b]`
pub fn cat(a: &[Ph], b: &[Ph]) -> Word { a.iter().chain(b.iter()).cloned().collect() }
/// `[...a, ...b, ...c]`
pub fn cat3(a: &[Ph], b: &[Ph], c: &[Ph]) -> Word { a.iter().chain(b.iter()).chain(c.iter()).cloned().collect() }

/// The Rust value of a JS object `{...}` (a Map).
pub fn obj(v: Value) -> Map<String, Value> { match v { Value::Object(m) => m, _ => Map::new() } }

// ---------------------------------------------------------------------------------------------------------------
// The clines
// ---------------------------------------------------------------------------------------------------------------

pub struct Cline {
    pub id: &'static str,
    pub sources: &'static [&'static str],
    pub pos: &'static str,
    pub axis: &'static str,
    pub cell: &'static str,
    pub label: &'static str,
    pub series: Option<&'static [(&'static str, &'static str)]>,
    pub attested: &'static str,
}

pub const CLINES: &[Cline] = &[
    Cline { id: "future-from-motion", sources: &["go", "come"], pos: "v", axis: "verbal", cell: "FUT", label: "future tense", series: None,
        attested: "English going to; French aller; Bantu -ka-; Tamil; Greek \u{3b8}\u{3b1} < \u{3b8}\u{3ad}\u{3bb}\u{3c9} \u{1f35}\u{3bd}\u{3b1}. Motion towards a goal becomes motion towards a time." },
    Cline { id: "perfect-from-possession", sources: &["have", "hold", "take"], pos: "v", axis: "verbal", cell: "PRF", label: "perfect", series: None,
        attested: "Latin habeo gave the Romance perfect AND, glued to the infinitive, the Romance future: cantare habeo \u{2192} chanterai. English have eaten; German haben; Hindi." },
    Cline { id: "completive-from-finish", sources: &["finish"], pos: "v", axis: "verbal", cell: "PFV", label: "completive aspect", series: None,
        attested: "Mandarin \u{4e86} le is \u{4e86} li\u{1ce}o \"to finish\"; Yoruba t\u{e1}n; Tok Pisin pinis < English finish." },
    Cline { id: "progressive-from-posture", sources: &["stand", "sit", "live"], pos: "v", axis: "verbal", cell: "PROG", label: "progressive aspect", series: None,
        attested: "Dutch zitten te; Irish ag; English is a-going < on going. Posture verbs are the commonest source of progressives there is." },
    Cline { id: "locative-from-body", sources: &["back", "face", "belly", "head", "side"], pos: "n", axis: "nominal", cell: "LOC", label: "locative case", series: None,
        attested: "The commonest cline on Earth: body part \u{2192} adposition \u{2192} case affix. Hausa b\u{101}ya \"back\" is also \"behind\"; Hebrew lifnei \"before\" < panim \"face\"; the Uralic and Turkic local cases go back to postposed nouns." },
    Cline { id: "instrumental-from-adposition", sources: &["with", "in", "at"], pos: "adp", axis: "nominal", cell: "INS", label: "instrumental case", series: None,
        attested: "Postpositions bond into case suffixes across Uralic, Turkic and Dravidian; the Hungarian and Finnish local cases are the standard demonstration." },
    Cline { id: "ablative-from-adposition", sources: &["from", "towards", "through"], pos: "adp", axis: "nominal", cell: "ABL", label: "ablative case", series: None,
        attested: "Same mechanism; the Indo-Aryan case systems were rebuilt this way after the Old Indo-Aryan one collapsed, which is renewal following loss." },
    Cline { id: "interior-series", sources: &["inside"], pos: "adp", axis: "nominal", cell: "INE", label: "inner local cases (in, out of, into)",
        series: Some(&[("INE", "LOC"), ("ELA", "ABL"), ("ILL", "ALL")]),
        attested: "Finnish talo-ssa, talo-sta, talo-on, \"in, out of, into the house\", an interior -s- before the old local endings; Hungarian -ban, -b\u{f3}l, -ba from b\u{e9}l \"gut, inside\"" },
    Cline { id: "definite-from-demonstrative", sources: &["that", "this"], pos: "dem", axis: "nominal", cell: "DEF", label: "definite article", series: None,
        attested: "Latin ille gave French le, Spanish el, Italian il. Where the article ends up SUFFIXED it is an extra paradigm slot exactly as modelled here: Romanian lup / lupul, Bulgarian, Albanian, Swedish hus / huset." },
];

/// CLINES as the JS objects (for the parity table).
pub fn clines_value() -> Value {
    Value::Array(CLINES.iter().map(|c| {
        let mut m = Map::new();
        m.insert("id".into(), json!(c.id));
        m.insert("sources".into(), json!(c.sources));
        m.insert("pos".into(), json!(c.pos));
        m.insert("axis".into(), json!(c.axis));
        m.insert("cell".into(), json!(c.cell));
        m.insert("label".into(), json!(c.label));
        if let Some(s) = c.series { m.insert("series".into(), series_value(s)); }
        m.insert("attested".into(), json!(c.attested));
        Value::Object(m)
    }).collect())
}

fn series_value(s: &[(&str, &str)]) -> Value { Value::Object(s.iter().map(|(k, v)| ((*k).to_string(), json!(v))).collect()) }

fn renewal_pressure(years: f64, rate: f64) -> f64 { jsmath::max(0.0, jsmath::min(0.5, 0.16 * (years / 1000.0) * rate)) }
fn loss_pressure(years: f64, rate: f64) -> f64 { jsmath::max(0.0, jsmath::min(0.7, 0.30 * (years / 1000.0) * rate)) }

fn type_renewal(t: Option<&str>) -> Option<f64> {
    match t { Some("agglutinative") => Some(1.6), Some("polysynthetic") => Some(2.0), Some("fusional") => Some(0.8), Some("isolating") => Some(0.5), _ => None }
}
fn type_loss(t: Option<&str>) -> Option<f64> {
    match t { Some("agglutinative") => Some(0.35), Some("polysynthetic") => Some(0.35), Some("fusional") => Some(1.4), Some("isolating") => Some(1.0), _ => None }
}
/// `typeOf(state)`: `state.paradigm?.categories?.type ?? null` (only a string can index the tables).
fn type_of<'a>(st: &GState<'a>) -> Option<&'a str> { get_str(st.categories, "type") }

// ---------------------------------------------------------------------------------------------------------------
// Reduction
// ---------------------------------------------------------------------------------------------------------------

/// `reduce(form, pt, position)`: a lexeme cut down to a bound morph, keeping the edge that faces the stem.
pub fn reduce(form: &[Ph], position: &str) -> Word {
    let n = form.len();
    let keep = if n <= 2 { n } else { jsmath::max(2.0, jsmath::round(n as f64 / 2.0)) as usize };
    let suffix = position == "suffix";
    let cut: Word = if suffix { form[n - keep..].to_vec() } else { form[..keep].to_vec() };
    let has_vowel = cut.iter().any(|p| p.is_vowel());
    if has_vowel || n <= 2 { return cut; }
    let i = if suffix { form.iter().rposition(|p| p.is_vowel()) } else { form.iter().position(|p| p.is_vowel()) };
    let Some(i) = i else { return cut };
    if suffix { form[i..].to_vec() } else { form[..i + 1].to_vec() }
}

/// `affixPosition(pt)`: a prefix where stress is initial, else a suffix.
pub fn affix_position(pt: Option<&PtView>) -> &'static str {
    if pt.and_then(|p| p.stress_rule.as_deref()) == Some("initial") { "prefix" } else { "suffix" }
}

/// `positionFor(state, axis)`: the side its source stood.
pub fn position_for(st: &GState, axis: &str) -> &'static str {
    if axis == "verbal" { if get_str(st.syntax, "auxiliary") == Some("AuxV") { "prefix" } else { "suffix" } } else { affix_position(st.phonotactics) }
}

// ---------------------------------------------------------------------------------------------------------------
// Planning
// ---------------------------------------------------------------------------------------------------------------

const FIRST_INFLECTION: f64 = 0.08;

/// The first live, non-paradigm entry of each gloss.
fn by_gloss<'a>(entries: &'a [Entry]) -> IndexMap<&'a str, &'a Entry> {
    let mut m: IndexMap<&str, &Entry> = IndexMap::default();
    for e in entries.iter().filter(|e| !e.retired() && !has_para(e)) { m.entry(e.gloss.as_str()).or_insert(e); }
    m
}

/// `planGrammaticalisation(parentState, rng, {from, to, rate})`.
pub fn plan_grammaticalisation(st: &GState, rng: &mut Rng, from: f64, to: Option<f64>, rate: f64) -> Vec<Value> {
    let paradigm = st.paradigm.filter(|p| !p.classes.is_empty());
    let Some(paradigm) = paradigm else { return plan_first_inflection(st, rng, from, to, rate) };
    let years = jsmath::max(0.0, to.unwrap_or(from) - from);
    if !rng.bool(jsmath::min(0.6, renewal_pressure(years, rate) * type_renewal(type_of(st)).unwrap_or(1.0))) { return vec![]; }

    let bg = by_gloss(st.entries);
    let mut existing: IndexSet<&str> = IndexSet::default();
    for c in paradigm.classes.values() { for cell in c.cells.keys() { existing.insert(cell.split('.').next().unwrap()); } }

    let agglutinating = matches!(type_of(st), Some("agglutinative" | "polysynthetic"));
    let available: Vec<&Cline> = CLINES.iter().filter(|cl| {
        if existing.contains(cl.cell) { return false; }
        if let Some(series) = cl.series {
            if !agglutinating || series.iter().any(|(c, _)| existing.contains(c))
                || series.iter().filter(|(_, b)| existing.contains(b)).count() < 2
                || position_for(st, "nominal") != "suffix" { return false; }
        }
        let has_class = paradigm.classes.values().any(|c| if cl.axis == "verbal" { c.pos == "v" } else { c.pos == "n" });
        if !has_class { return false; }
        cl.sources.iter().any(|g| bg.get(g).is_some_and(|e| e.pos == cl.pos))
    }).collect();
    if available.is_empty() { return vec![]; }

    let def = get_str(get(st.categories, "articles"), "definite");
    let free_article = matches!(def, Some("word" | "demonstrative"));
    let cline = *rng.pick_weighted(&available, |c| if c.cell == "DEF" && free_article { 2.0 } else { 1.0 }).unwrap();
    let Some(source_gloss) = cline.sources.iter().find(|g| bg.get(*g).is_some_and(|e| e.pos == cline.pos)) else { return vec![] };
    let source = bg[source_gloss];

    let mut m = Map::new();
    m.insert("id".into(), json!(format!("gram-{}", cline.id)));
    m.insert("year".into(), json!(jsmath::round(from + 0.5 * jsmath::max(1.0, years))));
    m.insert("kind".into(), json!("grammaticalisation"));
    m.insert("cline".into(), json!(cline.id));
    m.insert("cell".into(), json!(cline.cell));
    m.insert("label".into(), json!(cline.label));
    m.insert("axis".into(), json!(cline.axis));
    m.insert("position".into(), json!(position_for(st, cline.axis)));
    if let Some(s) = cline.series { m.insert("series".into(), series_value(s)); }
    m.insert("sourceId".into(), json!(source.id));
    m.insert("sourceGloss".into(), json!(source_gloss));
    m.insert("attested".into(), json!(cline.attested));
    m.insert("note".into(), json!(format!("\"{}\" bleached and bonded to the word, giving {}{}", source_gloss, if cline.series.is_some() { "" } else { "a " }, cline.label)));
    vec![Value::Object(m)]
}

fn plan_first_inflection(st: &GState, rng: &mut Rng, from: f64, to: Option<f64>, rate: f64) -> Vec<Value> {
    if type_of(st) != Some("isolating") { return vec![]; }
    let years = jsmath::max(0.0, to.unwrap_or(from) - from);
    if !rng.bool(jsmath::min(0.5, FIRST_INFLECTION * (years / 1000.0) * rate)) { return vec![]; }
    let bg = by_gloss(st.entries);
    let available: Vec<&Cline> = CLINES.iter().filter(|c| c.axis == "verbal" && c.sources.iter().any(|g| bg.get(g).is_some_and(|e| e.pos == c.pos))).collect();
    if available.is_empty() { return vec![]; }
    let cline = *rng.pick(&available).unwrap();
    let source_gloss = cline.sources.iter().find(|g| bg.get(*g).is_some_and(|e| e.pos == cline.pos)).unwrap();
    let source = bg[source_gloss];
    let mut m = Map::new();
    m.insert("id".into(), json!(format!("gram-first-{}", cline.id)));
    m.insert("year".into(), json!(jsmath::round(from + 0.5 * jsmath::max(1.0, years))));
    m.insert("kind".into(), json!("grammaticalisation"));
    m.insert("first".into(), json!(true));
    m.insert("cline".into(), json!(cline.id));
    m.insert("cell".into(), json!(cline.cell));
    m.insert("label".into(), json!(cline.label));
    m.insert("axis".into(), json!("verbal"));
    m.insert("position".into(), json!(position_for(st, "verbal")));
    m.insert("sourceId".into(), json!(source.id));
    m.insert("sourceGloss".into(), json!(source_gloss));
    m.insert("attested".into(), json!(cline.attested));
    m.insert("note".into(), json!(format!("\"{}\" bonded to the verb: the language's first ending, a {}", source_gloss, cline.label)));
    vec![Value::Object(m)]
}

pub const FIRST_PERSONS: [&str; 6] = ["1SG", "2SG", "3SG", "1PL", "2PL", "3PL"];

/// `planCategoryLoss(parentState, rules, rng, {from, to, rate, wear})`. Err: evolveLexicon threw.
pub fn plan_category_loss(st: &GState, rules: &[Rule], rng: &mut Rng, from: f64, to: Option<f64>, rate: f64, wear: f64) -> Result<Vec<Value>, String> {
    let cell_entries: Vec<Entry> = st.entries.iter().filter(|e| is_paradigm_entry(e) && !is_mood_cell_entry(e)).cloned().collect();
    if cell_entries.len() < 2 { return Ok(vec![]); }
    let stage = format!("{}:project-loss", st.lang_id);
    let projected = evolve_lexicon(&cell_entries, rules, &LexOpts { phonotactics: st.phonotactics, stage_id: Some(&stage), histories: None })?.entries;

    let mut classes: IndexMap<String, IndexMap<String, &Entry>> = IndexMap::default();
    for e in &projected {
        let (cls, cell) = parse_cell_id(&e.id);
        let (cls, cell) = (cls.unwrap_or("undefined"), cell.unwrap_or("undefined"));
        if is_irregular_class(cls) { continue; }
        classes.entry(cls.to_string()).or_default().insert(cell.to_string(), e);
    }
    if classes.is_empty() { return Ok(vec![]); }

    let years = jsmath::max(0.0, to.unwrap_or(from) - from);
    let base = loss_pressure(years, rate) * type_loss(type_of(st)).unwrap_or(1.0);
    if base <= 0.0 { return Ok(vec![]); }
    let mut nominal: IndexSet<&str> = IndexSet::default();
    for (cls, m) in &classes {
        let pos = st.paradigm.and_then(|p| p.classes.get(cls)).map(|c| c.pos.as_str());
        if matches!(pos, Some("n" | "adj")) { for c in m.keys() { nominal.insert(c); } }
    }
    let p_of = |cell: &str| jsmath::min(0.85, base * if nominal.contains(cell) { 1.0 + 1.5 * wear } else { 1.0 });

    let mut cell_names: IndexSet<&str> = IndexSet::default();
    for m in classes.values() { for k in m.keys() { cell_names.insert(k); } }
    let cell_names: Vec<&str> = cell_names.into_iter().collect();
    let mut events = vec![];
    let mut dropped: IndexSet<&str> = IndexSet::default();
    for i in 0..cell_names.len() {
        for j in i + 1..cell_names.len() {
            let (survivor, candidate) = (cell_names[i], cell_names[j]);
            if dropped.contains(candidate) { continue; }
            let (mut seen, mut identical) = (0, 0);
            for cell_map in classes.values() {
                let (Some(a), Some(b)) = (cell_map.get(survivor), cell_map.get(candidate)) else { continue };
                seen += 1;
                if word_to_ipa_stressed(&a.form) == word_to_ipa_stressed(&b.form) { identical += 1; }
            }
            if seen == 0 || identical != seen { continue; }
            let remaining = cell_names.iter().filter(|c| !dropped.contains(*c)).count();
            if remaining <= 2 { continue; }
            if !rng.bool(p_of(candidate)) { continue; }
            dropped.insert(candidate);
            let mut m = Map::new();
            m.insert("id".into(), json!(format!("drop-{}", candidate)));
            m.insert("year".into(), json!(jsmath::round(from + 0.6 * jsmath::max(1.0, years))));
            m.insert("kind".into(), json!("category-loss"));
            m.insert("cell".into(), json!(candidate));
            m.insert("mergedWith".into(), json!(survivor));
            m.insert("note".into(), json!(format!("{} had become identical to {} in every class; the language stopped marking it", candidate, survivor)));
            m.insert("attested".into(), json!("Latin's cases became homophonous class by class and were then abandoned outright, their work taken over by prepositions and word order \u{2014} Old French kept two, Modern French none"));
            events.push(Value::Object(m));
        }
    }
    Ok(events)
}

// ---------------------------------------------------------------------------------------------------------------
// Application
// ---------------------------------------------------------------------------------------------------------------

/// What applyGrammaticalisation returns. `categories` None is null.
pub struct GramApplied { pub entries: Vec<Entry>, pub applied: Vec<Value>, pub categories: Option<Value> }

/// `{lexeme, gloss, year, cline, attested}` from an event (a key the event lacks is left out).
fn gram_from(ev: &Value) -> Value { pick_keys(ev, &[("lexeme", "sourceId"), ("gloss", "sourceGloss"), ("year", "year"), ("cline", "cline"), ("attested", "attested")]) }

fn para_obj(cls: &str, cell: &str, stem: Option<&Value>, stem_gloss: Option<&Value>) -> Value {
    let mut m = Map::new();
    m.insert("cls".into(), json!(cls));
    m.insert("cell".into(), json!(cell));
    if let Some(s) = stem { m.insert("stem".into(), s.clone()); }
    if let Some(s) = stem_gloss { m.insert("stemGloss".into(), s.clone()); }
    Value::Object(m)
}

/// `e.paradigm?.[k]` (absent when the entry has no paradigm or the key).
pub fn para_get<'a>(e: &'a Entry, k: &str) -> Option<&'a Value> { e.get("paradigm").and_then(|p| p.get(k)) }

/// `{...ev, cells, morph, position}`
fn applied_ev(ev: &Value, cells: usize, morph: &[Ph], position: &str) -> Value {
    let mut m = obj(ev.clone());
    m.insert("cells".into(), json!(cells));
    m.insert("morph".into(), json!(word_to_ipa(morph)));
    m.insert("position".into(), json!(position));
    Value::Object(m)
}

/// The exemplar a grammar would print, of a class's members: median length, commonest (grammaticalisation.js and
/// pronouns.js fuseSubject).
pub fn exemplar_of<'a>(members: &[&'a Entry]) -> &'a Entry {
    let mut sylls: Vec<f64> = members.iter().map(|m| m.syllables.unwrap_or(1.0)).collect();
    sylls.sort_by(|a, b| crate::js::ord(a - b));
    let median = sylls[sylls.len() / 2];
    let pool: Vec<&Entry> = members.iter().copied().filter(|m| m.syllables.unwrap_or(1.0) == median).collect();
    let from = if !pool.is_empty() { pool } else { members.to_vec() };
    let mut b = from[0];
    for m in &from[1..] { if m.rank < b.rank { b = m; } }
    b
}

/// The working table: class -> cell -> index into `out`, over the paradigm entries, in first-seen order.
fn table_of(out: &[Entry]) -> IndexMap<String, IndexMap<String, usize>> {
    let mut m: IndexMap<String, IndexMap<String, usize>> = IndexMap::default();
    for (i, e) in out.iter().enumerate() {
        if !is_paradigm_entry(e) { continue; }
        let (cls, cell) = parse_cell_id(&e.id);
        m.entry(cls.unwrap_or("undefined").to_string()).or_default().insert(cell.unwrap_or("undefined").to_string(), i);
    }
    m
}

fn vs(v: Option<&Value>) -> Vec<Value> { v.and_then(|v| v.as_array()).cloned().unwrap_or_default() }

/// `applyGrammaticalisation(entries, events, {phonotactics, paradigm})` with `paradigm?.categories` as `categories`.
pub fn apply_grammaticalisation(entries: &[Entry], events: &[Value], pt: &PtView, categories: Option<&Value>) -> GramApplied {
    if events.is_empty() { return GramApplied { entries: entries.to_vec(), applied: vec![], categories: None }; }
    let mut out: Vec<Entry> = entries.to_vec();
    let mut applied: Vec<Value> = vec![];
    let mut added_cells: Vec<String> = vec![];
    let mut removed_cells: Vec<String> = vec![];
    let mut first_inflection: Option<Value> = None;

    for ev in events {
        let kind = get_str(Some(ev), "kind");
        let ev_cell = jstr(ev.get("cell"));
        if kind == Some("category-loss") {
            let before = out.len();
            out.retain(|e| !(is_paradigm_entry(e) && parse_cell_id(&e.id).1.unwrap_or("undefined") == ev_cell));
            if out.len() != before { applied.push(ev.clone()); removed_cells.push(ev_cell.clone()); }
            continue;
        }
        let source_id = ev.get("sourceId");
        let Some(source) = out.iter().find(|e| source_id.and_then(|s| s.as_str()) == Some(e.id.as_str()) && !e.retired()) else { continue };
        let classes = table_of(&out);
        let position: String = match get_nn(Some(ev), "position") { Some(p) => p.js_str(), None => affix_position(Some(pt)).into() };
        let morph = reduce(&source.form, &position);
        if morph.is_empty() { continue; }
        let suffix = position == "suffix";

        if truthy(ev.get("first")) {
            let mut by_cls: IndexMap<String, Vec<&Entry>> = IndexMap::default();
            for e in &out {
                let cls = match &e.class { Some(Some(c)) if !c.is_empty() => c, _ => continue };
                if e.pos != "v" || e.retired() || has_para(e) || e.derived_from.is_some() || e.form.is_empty() || truthy(e.get("wider")) { continue; }
                by_cls.entry(cls.clone()).or_default().push(e);
            }
            let mut made: Vec<Entry> = vec![];
            for (cls, members) in &by_cls {
                let ex = exemplar_of(members);
                let mk = |cell: String, form: Word| -> Entry {
                    let mut rest = Rest::new();
                    rest.insert("paradigm".into(), para_obj(cls, &cell, Some(&json!(ex.id)), Some(&json!(ex.gloss))));
                    if cell.starts_with(&format!("{}.", ev_cell)) { rest.insert("grammaticalisedFrom".into(), gram_from(ev)); }
                    grammar_entry(cell_id_of(cls, &cell), form, format!("{}.{}", ex.gloss, cell), "v", true, jsmath::max(1.0, ex.rank), Some(Some(cls.clone())), pt, false, rest)
                };
                let bonded = repair_hiatus(&if suffix { cat(&ex.form, &morph) } else { cat(&morph, &ex.form) }, Some(pt));
                for p in FIRST_PERSONS {
                    made.push(mk(format!("PRS.{}", p), ex.form.clone()));
                    made.push(mk(format!("{}.{}", ev_cell, p), bonded.clone()));
                }
            }
            if made.is_empty() { continue; }
            let n = made.len();
            out.extend(made);
            added_cells.push(ev_cell.clone());
            first_inflection = Some(ev.clone());
            applied.push(applied_ev(ev, n, &morph, &position));
            continue;
        }

        if let Some(series) = ev.get("series").filter(|s| truthy(Some(s))) {
            let mut made: Vec<Entry> = vec![];
            let series: Vec<(String, String)> = series.as_object().map(|o| o.iter().map(|(k, v)| (k.clone(), v.js_str())).collect()).unwrap_or_default();
            for (cls, cell_map) in &classes {
                if cls0(cls) != "n" { continue; }
                let unmarked = cell_map.keys().next().map(|k| k.split('.').next().unwrap().to_string());
                for (new_case, base_case) in &series {
                    for (cell, &ei) in cell_map {
                        let e = &out[ei];
                        let mut parts = cell.split('.');
                        let slot = parts.next().unwrap();
                        let num_ = parts.next().unwrap_or("undefined");
                        let base = cell_map.get(&format!("{}.{}", unmarked.as_deref().unwrap_or("undefined"), num_)).map(|&i| &out[i]);
                        let new_cell = format!("{}.{}", new_case, num_);
                        let Some(base) = base.filter(|b| !b.form.is_empty()) else { continue };
                        if slot != base_case || cell_map.contains_key(&new_cell) { continue; }
                        let form = repair_hiatus(&cat3(&base.form, &morph, &stem_tail(&base.form, &e.form)), Some(pt));
                        let stem_gloss = para_get(e, "stemGloss").filter(|v| !v.is_null()).map(|v| v.js_str()).unwrap_or_else(|| e.gloss.clone());
                        let mut rest = Rest::new();
                        rest.insert("paradigm".into(), para_obj(cls, &new_cell, para_get(e, "stem"), para_get(e, "stemGloss")));
                        rest.insert("grammaticalisedFrom".into(), gram_from(ev));
                        made.push(grammar_entry(cell_id_of(cls, &new_cell), form, format!("{}.{}", stem_gloss, new_cell), "n", true, e.rank, Some(Some(cls.clone())), pt, false, rest));
                    }
                }
            }
            if made.is_empty() { continue; }
            let n = made.len();
            let mut cells: IndexSet<String> = IndexSet::default();
            for e in &made { cells.insert(parse_cell_id(&e.id).1.unwrap_or("undefined").to_string()); }
            out.extend(made);
            added_cells.extend(cells);
            applied.push(applied_ev(ev, n, &morph, &position));
            continue;
        }

        let axis = get_str(Some(ev), "axis");
        let mut made: Vec<Entry> = vec![];
        for (cls, cell_map) in &classes {
            let c0 = cls0(cls);
            let pos = if c0 == "v" { "v" } else if c0 == "a" { "adj" } else { "n" };
            if if axis == Some("verbal") { pos != "v" } else { pos != "n" } { continue; }
            let unmarked = cell_map.keys().next().map(|k| k.split('.').next().unwrap().to_string());
            for (cell, &ei) in cell_map {
                let e = &out[ei];
                let mut parts = cell.split('.');
                let slot = parts.next().unwrap();
                let rest_parts: Vec<&str> = parts.collect();
                if Some(slot) != unmarked.as_deref() { continue; }
                let mut np = vec![ev_cell.as_str()];
                np.extend(rest_parts.iter().copied());
                let new_cell = np.join(".");
                if cell_map.contains_key(&new_cell) { continue; }
                let form = repair_hiatus(&if suffix { cat(&e.form, &morph) } else { cat(&morph, &e.form) }, Some(pt));
                let stem_gloss = para_get(e, "stemGloss").filter(|v| !v.is_null()).map(|v| v.js_str()).unwrap_or_else(|| e.gloss.clone());
                let mut rest = Rest::new();
                rest.insert("paradigm".into(), para_obj(cls, &new_cell, para_get(e, "stem"), para_get(e, "stemGloss")));
                rest.insert("grammaticalisedFrom".into(), gram_from(ev));
                made.push(grammar_entry(cell_id_of(cls, &new_cell), form, format!("{}.{}", stem_gloss, new_cell), pos, true, e.rank, Some(Some(cls.clone())), pt, false, rest));
            }
        }
        if made.is_empty() { continue; }
        let n = made.len();
        out.extend(made);
        added_cells.push(ev_cell.clone());
        applied.push(applied_ev(ev, n, &morph, &position));
    }

    let mut categories_out = None;
    if let Some(cats0) = categories.filter(|c| truthy(Some(c))) {
        if !added_cells.is_empty() || !removed_cells.is_empty() {
            let mut cats = obj(cats0.clone());
            let alive: IndexSet<String> = out.iter().filter(|e| is_paradigm_entry(e)).map(|e| parse_cell_id(&e.id).1.unwrap_or("undefined").split('.').next().unwrap().to_string()).collect();
            let strip = |list: Option<&Value>| -> Vec<Value> {
                vs(list).into_iter().filter(|c| match c.as_str() {
                    Some(s) => alive.contains(s) || !removed_cells.iter().any(|r| r.split('.').next().unwrap() == s),
                    None => true,
                }).collect()
            };
            let cases = strip(cats.get("cases"));
            cats.insert("cases".into(), Value::Array(cases));
            let tenses = strip(cats.get("tenses"));
            cats.insert("tenses".into(), Value::Array(tenses));
            if !vs(cats.get("genders")).is_empty() {
                let before = vs(cats.get("genders"));
                let now = strip(cats.get("genders"));
                cats.insert("genders".into(), Value::Array(now.clone()));
                let dead: Vec<Value> = before.into_iter().filter(|g| !now.contains(g)).collect();
                if !dead.is_empty() {
                    let mut into: IndexMap<String, String> = IndexMap::default();
                    for a in &applied {
                        if get_str(Some(a), "kind") != Some("category-loss") { continue; }
                        let g = jstr(a.get("cell")).split('.').next().unwrap().to_string();
                        let mw = a.get("mergedWith").filter(|v| truthy(Some(v))).map(|v| v.js_str()).unwrap_or_default();
                        let m = mw.split('.').next().unwrap().to_string();
                        if dead.contains(&json!(g)) && now.contains(&json!(m)) { into.insert(g, m); }
                    }
                    let ncp = truthy(cats.get("nounClassPrefix"));
                    for e in out.iter_mut() {
                        let Some(gv) = e.get("gender").cloned() else { continue };
                        if e.pos != "n" || !dead.contains(&gv) { continue; }
                        let g: Value = gv.as_str().and_then(|s| into.get(s)).map(|s| json!(s)).or_else(|| now.first().filter(|x| !x.is_null()).cloned()).unwrap_or(Value::Null);
                        let class_str = match &e.class { None => "undefined".to_string(), Some(None) => "null".into(), Some(Some(c)) => c.clone() };
                        let cls = if ncp && truthy(Some(&g)) && !is_irregular_class(&class_str) { Some(Some(format!("n{}", g.js_str()))) } else { e.class.clone() };
                        e.rest.insert("gender".into(), g);
                        e.class = cls;
                    }
                }
                if now.len() < 2 { cats.insert("genders".into(), json!([])); }
            }
            let cases: Vec<Value> = vs(cats.get("cases")).into_iter().filter(|c| c.as_str() != Some("DEF")).collect();
            cats.insert("cases".into(), Value::Array(cases));
            if alive.contains("DEF") { cats.insert("definite".into(), json!(true)); }
            if let Some(fi) = &first_inflection {
                cats.insert("tenses".into(), json!(["PRS"]));
                cats.insert("persons".into(), json!(FIRST_PERSONS));
                cats.insert("type".into(), json!("agglutinative"));
                let mut tf = Map::new();
                tf.insert("type".into(), json!("isolating"));
                if let Some(y) = fi.get("year") { tf.insert("year".into(), y.clone()); }
                if let Some(c) = fi.get("cline") { tf.insert("cline".into(), c.clone()); }
                cats.insert("typeFrom".into(), Value::Object(tf));
            }
            for a in &applied {
                if get_str(Some(a), "kind") != Some("grammaticalisation") { continue; }
                if get_str(Some(a), "cell") == Some("DEF") { cats.insert("definite".into(), json!(true)); continue; }
                let cl = get_str(Some(a), "cline");
                let key = if CLINES.iter().find(|c| Some(c.id) == cl).map(|c| c.axis) == Some("verbal") { "tenses" } else { "cases" };
                let list: Vec<String> = match a.get("series").filter(|s| truthy(Some(s))) {
                    Some(s) => s.as_object().map(|o| o.keys().filter(|x| alive.contains(*x)).cloned().collect()).unwrap_or_default(),
                    None => vec![jstr(a.get("cell"))],
                };
                for c in list {
                    let mut cur = vs(cats.get(key));
                    if !cur.contains(&json!(c)) { cur.push(json!(c)); cats.insert(key.into(), Value::Array(cur)); }
                }
            }
            categories_out = Some(Value::Object(cats));
        }
    }
    GramApplied { entries: out, applied, categories: categories_out }
}

/// `formatGrammaticalisation(events)`.
pub fn format_grammaticalisation(events: &[Value]) -> String {
    events.iter().map(|ev| {
        let year = pad_start(&jstr(ev.get("year")), 5);
        if get_str(Some(ev), "kind") == Some("category-loss") {
            format!("  c.{}  \u{2212} {} dropped\n        {}", year, jstr(ev.get("cell")), jstr(ev.get("note")))
        } else {
            let morph = ev.get("morph").filter(|m| truthy(Some(m))).map(|m| format!(" \u{2192} -{}", m.js_str())).unwrap_or_default();
            format!("  c.{}  + {} ({}) < \"{}\"{}\n        {}", year, jstr(ev.get("cell")), jstr(ev.get("label")), jstr(ev.get("sourceGloss")), morph, jstr(ev.get("note")))
        }
    }).collect::<Vec<_>>().join("\n")
}

