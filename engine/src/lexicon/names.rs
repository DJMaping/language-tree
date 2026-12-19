//! js/engine/lexicon/names.js: names coined as compounds of a language's own words, carried down the real
//! rulesets from an ancestor (they fossilise), and read back (which language does a written name look like?).
//!
//! The JS takes a `project` (js/engine/project.js, not ported) and its states duck-typed. Here that is the
//! [`Project`] trait and [`NameState`], the part of a language state that names, registers, toponyms and place
//! names read.
use crate::features::word_to_ipa;
use crate::js::len16;
use crate::jsmath;
use crate::phonology::phonotactics::{is_legal_onset, repair_clusters, repair_hiatus, syllabify, PtView, Syll};
use crate::phonology::romanise::Romanisation;
use crate::rng::Rng;
use crate::soundchange::apply::{evolve_word, WordCtx};
use crate::types::{truthy, Entry, Inventory, Ph, PhType, Rule};
use indexmap::IndexMap;
use serde_json::{json, Value};
use std::rc::Rc;

// ---------------------------------------------------------------------------------------------------------------
// The project and its states, as these modules read them
// ---------------------------------------------------------------------------------------------------------------

/// A language state as names, registers, toponyms and place names read it.
#[derive(Clone, Debug)]
pub struct NameState {
    pub lang_id: String,
    /// `state.node?.name`
    pub node_name: Option<String>,
    pub entries: Vec<Entry>,
    pub phonotactics: PtView,
    pub romanisation: Romanisation,
    /// `state.spellings` (frozen spellings), when it is a Map.
    pub spellings: Option<IndexMap<String, String>>,
    pub inventory: Inventory,
    /// `state.syntax` (null when absent).
    pub syntax: Value,
    /// `state.paradigm?.categories?.type`
    pub paradigm_type: Option<String>,
    /// `state.affixes` (`{key, form, position, ...}`), forms as phoneme arrays.
    pub affixes: Vec<Value>,
    /// `state.changeSet` when truthy: its rules.
    pub change_set_rules: Option<Vec<Rule>>,
    /// `state.founding`
    pub founding: Option<Rc<NameState>>,
    /// Each entry's form array by identity, where the state was recorded with them (a parity replay: lexicon/placenames
    /// compares one pair of arrays by identity). None: each entry's form is its own.
    pub form_ids: Option<Vec<usize>>,
}

impl NameState {
    /// `state.syntax?.[k]` as a string.
    pub fn syntax_str(&self, k: &str) -> Option<&str> { self.syntax.get(k).and_then(|v| v.as_str()) }
    /// `spellEntry(state, entry)`
    pub fn spell_entry(&self, e: &Entry) -> String { crate::phonology::romanise::spell_entry(self.spellings.as_ref(), &self.romanisation, &e.id, &e.form) }
}

/// A tree node: `{id, parentId, born, name}`. `born` NaN is undefined.
#[derive(Clone, Debug)]
pub struct Node { pub id: String, pub parent_id: Option<String>, pub born: f64, pub name: Option<String> }

/// `project.changeSetOf(id)`: the edge's child id and its ordered rules.
#[derive(Clone, Debug)]
pub struct Edge { pub child_id: String, pub rules: Vec<Rule> }

/// The part of js/engine/project.js these modules call.
pub trait Project {
    fn state_of(&self, id: &str) -> Option<Rc<NameState>>;
    fn node_of(&self, id: &str) -> Option<Node>;
    fn change_set_of(&self, id: &str) -> Option<Rc<Edge>>;
    /// `!!project.lineageAtYear`
    fn has_lineage_at_year(&self) -> bool;
    /// `project.lineageAtYear(id, year)`
    fn lineage_at_year(&self, id: &str, year: f64) -> Option<Rc<NameState>>;
}

/// `Entry.syllables <= 2`, read through serde so it holds whether the field is a number or an optional one
/// (undefined <= 2 is false, null <= 2 true).
pub fn syllables_le(e: &Entry, n: f64) -> bool {
    match serde_json::to_value(&e.syllables) { Ok(Value::Number(x)) => x.as_f64().map_or(false, |x| x <= n), Ok(Value::Null) => 0.0 <= n, _ => false }
}

/// `e.restricted`, `e.retired`, `e.paradigm` (truthy).
pub fn flag(e: &Entry, k: &str) -> bool { truthy(e.rest.get(k)) }

// ---------------------------------------------------------------------------------------------------------------
// The path a name comes down
// ---------------------------------------------------------------------------------------------------------------

/// `pathChangeSets(project, ancestorId, targetId)`: each language on the way contributes its changes up to the year
/// the next one on the path split from it.
pub fn path_change_sets(project: &dyn Project, ancestor_id: &str, target_id: &str) -> Vec<Edge> {
    project.state_of(target_id);
    let mut nodes: Vec<Node> = Vec::new();
    let mut node = project.node_of(target_id);
    while let Some(n) = node {
        if n.id == ancestor_id { break; }
        let next = n.parent_id.as_deref().and_then(|p| project.node_of(p));
        nodes.insert(0, n);
        node = next;
    }
    let mut out = Vec::new();
    for (i, n) in nodes.iter().enumerate() {
        let Some(cs) = project.change_set_of(&n.id) else { continue };
        let until = if i + 1 < nodes.len() { nodes[i + 1].born } else { f64::INFINITY };
        out.push(Edge { child_id: cs.child_id.clone(), rules: cs.rules.iter().filter(|r| r.year.is_nan() || r.year <= until).cloned().collect() });
    }
    out
}

/// `coiningState(project, ancestorId, targetId)`: the ancestor as it stood when the path to the target left it.
pub fn coining_state(project: &dyn Project, ancestor_id: &str, target_id: &str) -> Option<Rc<NameState>> {
    if ancestor_id == target_id { return project.state_of(ancestor_id); }
    if !project.has_lineage_at_year() { return project.state_of(ancestor_id); }
    let mut child = project.node_of(target_id);
    while let Some(c) = child.as_ref() {
        match c.parent_id.as_deref() { Some(p) if p != ancestor_id => child = project.node_of(p), _ => break }
    }
    match child { Some(c) => project.lineage_at_year(ancestor_id, c.born), None => project.state_of(ancestor_id) }
}

/// `wearName(form)`: a name of three syllables loses an interior unstressed vowel; one of two, a consonant at its seam.
pub fn wear_name(form: &[Ph]) -> Vec<Ph> {
    let vowel_at: Vec<usize> = form.iter().enumerate().filter(|(_, p)| p.kind == PhType::V).map(|(i, _)| i).collect();
    if vowel_at.len() >= 3 {
        for &i in vowel_at[1..vowel_at.len() - 1].iter().rev() {
            if form[i].vow().map_or(false, |v| v.stress == 1.0) { continue; }
            let cand: Vec<Ph> = form[..i].iter().chain(form[i + 1..].iter()).cloned().collect();
            let mut run = 0;
            let mut bad = false;
            for ph in &cand { run = if ph.kind == PhType::C { run + 1 } else { 0 }; if run >= 3 { bad = true; break; } }
            if !bad { return cand; }
        }
    }
    if vowel_at.len() >= 2 {
        let last = *vowel_at.last().unwrap() as isize;
        let mut i = vowel_at[0] as isize + 1;
        while i < last - 1 {
            let u = i as usize;
            if form[u].kind == PhType::C && form.get(u + 1).map_or(false, |p| p.kind == PhType::C) {
                return form[..u].iter().chain(form[u + 1..].iter()).cloned().collect();
            }
            i += 1;
        }
    }
    form.to_vec()
}

// ---------------------------------------------------------------------------------------------------------------
// What people name things after
// ---------------------------------------------------------------------------------------------------------------

/// One kind of name: the domains its head and modifier come from.
pub struct NameSource {
    pub kind: &'static str,
    pub head: &'static [&'static str],
    pub head_glosses: Option<&'static [&'static str]>,
    pub modifier: &'static [&'static str],
    pub note: &'static str,
}

pub const NAME_SOURCES: &[NameSource] = &[
    NameSource { kind: "settlement", head: &["dwelling"],
        head_glosses: Some(&["house", "village", "city", "well", "bridge", "fence", "wall", "field", "market", "temple", "garden", "road", "hill", "ford"]),
        modifier: &["nature", "colour", "quality", "plant", "animal", "space", "weather"],
        note: "Newcastle, Blackpool, Oxford — a settlement word plus a describing element" },
    NameSource { kind: "river", head: &["nature"], head_glosses: Some(&["river", "water", "stream", "spring (water)", "flow"]),
        modifier: &["colour", "quality", "animal", "space"],
        note: "River names are the most conservative layer in any toponymy — Avon is simply Brythonic for \"river\"" },
    NameSource { kind: "mountain", head: &["nature"], head_glosses: Some(&["mountain", "hill", "stone", "cliff", "top"]),
        modifier: &["colour", "quality", "weather", "space"],
        note: "Often tautological across language shift: Torpenhow Hill is hill-hill-hill-hill" },
    NameSource { kind: "region", head: &["nature", "space"], head_glosses: None, modifier: &["colour", "quality", "space", "society"],
        note: "Often the name of the people who live there, or the landscape they live in" },
    NameSource { kind: "person", head: &["quality", "animal", "religion", "war", "kinship"], head_glosses: None, modifier: &["quality", "colour", "religion"],
        note: "Bernard = \"bear-hard\"; Theodore = \"god-gift\"; the dithematic pattern is Indo-European-wide" },
];

pub fn name_source(kind: &str) -> Option<&'static NameSource> { NAME_SOURCES.iter().find(|s| s.kind == kind) }

/// `NAME_SOURCES` as the JS object (for the parity check).
pub fn name_sources_value() -> Value {
    let mut o = serde_json::Map::new();
    for s in NAME_SOURCES {
        let mut v = serde_json::Map::new();
        v.insert("head".into(), json!(s.head));
        if let Some(g) = s.head_glosses { if s.kind == "settlement" { v.insert("headGlosses".into(), json!(g)); } }
        v.insert("modifier".into(), json!(s.modifier));
        if let Some(g) = s.head_glosses { if s.kind != "settlement" { v.insert("headGlosses".into(), json!(g)); } }
        v.insert("note".into(), json!(s.note));
        o.insert(s.kind.into(), Value::Object(v));
    }
    Value::Object(o)
}

/// `elementsFor(state, domains, glosses)`: indices of the entries usable as name elements.
fn elements_for(state: &NameState, domains: &[&str], glosses: Option<&[&str]>) -> Vec<usize> {
    let restricted = glosses.filter(|g| !g.is_empty());
    let pool: Vec<usize> = state.entries.iter().enumerate().filter(|(_, e)| {
        if e.derived_from.is_some() { return false; }
        if flag(e, "retired") || flag(e, "restricted") || flag(e, "paradigm") { return false; }
        if e.pos != "n" && e.pos != "adj" { return false; }
        if let Some(g) = restricted { return g.contains(&e.gloss.as_str()); }
        domains.contains(&e.domain.as_str())
    }).map(|(i, _)| i).collect();
    let short: Vec<usize> = pool.iter().copied().filter(|&i| syllables_le(&state.entries[i], 2.0)).collect();
    if short.len() >= 4 { short } else { pool }
}

/// `compound(a, b, pt, order)`: the two forms joined, the seam repaired.
fn compound(a: &[Ph], b: &[Ph], pt: &PtView, order: &str) -> Vec<Ph> {
    let (first, second) = if order == "modifier-head" { (a, b) } else { (b, a) };
    let form: Vec<Ph> = first.iter().chain(second.iter()).cloned().collect();
    let form = repair_hiatus(&form, Some(pt));
    repair_clusters(&form, Some(pt))
}

/// `capitalise(s)`: the first UTF-16 unit upper-cased (a lone surrogate stays as it is).
pub fn capitalise(s: &str) -> String {
    let Some(c) = s.chars().next() else { return String::new() };
    if (c as u32) > 0xFFFF { return s.to_string(); }
    let mut out: String = c.to_uppercase().collect();
    out.push_str(&s[c.len_utf8()..]);
    out
}

/// A generated name: `{form, ipa, spelling, gloss, etymology, parts, kind}`.
#[derive(Clone, Debug)]
pub struct Name {
    pub form: Vec<Ph>,
    pub ipa: String,
    pub spelling: String,
    pub gloss: String,
    pub etymology: String,
    pub parts: Vec<String>,
    pub kind: String,
}

/// `generateName(state, rng, {kind, order})`.
pub fn generate_name(state: &NameState, rng: &mut Rng, kind: Option<&str>, order: Option<&str>) -> Option<Name> {
    let kind = kind.filter(|k| !k.is_empty()).unwrap_or("settlement");
    let spec = name_source(kind).unwrap_or(&NAME_SOURCES[0]);
    let pt = &state.phonotactics;
    let heads = elements_for(state, spec.head, spec.head_glosses);
    let mods = elements_for(state, spec.modifier, None);
    if heads.is_empty() { return None; }
    let head = &state.entries[*rng.pick(&heads).unwrap()];
    let simplex = rng.bool(0.28) || mods.is_empty();
    if simplex {
        return Some(Name { form: head.form.clone(), ipa: word_to_ipa(&head.form), spelling: capitalise(&state.spell_entry(head)),
            gloss: head.gloss.clone(), etymology: head.gloss.clone(), parts: vec![head.gloss.clone()], kind: kind.into() });
    }
    let order = order.filter(|o| !o.is_empty()).unwrap_or(if state.syntax_str("adjectiveOrder") == Some("NA") { "head-modifier" } else { "modifier-head" });
    let mut m = &state.entries[*rng.pick(&mods).unwrap()];
    let mut i = 0;
    while i < 6 && m.id == head.id { m = &state.entries[*rng.pick(&mods).unwrap()]; i += 1; }
    let form = compound(&m.form, &head.form, pt, order);
    let parts = if order == "modifier-head" { vec![m.gloss.clone(), head.gloss.clone()] } else { vec![head.gloss.clone(), m.gloss.clone()] };
    Some(Name {
        ipa: word_to_ipa(&form),
        spelling: capitalise(&state.romanisation.spell(&form)),
        gloss: format!("{} {}", m.gloss, head.gloss),
        etymology: format!("{}  (*{} + *{})", parts.join(" + "), word_to_ipa(&m.form), word_to_ipa(&head.form)),
        parts,
        kind: kind.into(),
        form,
    })
}

/// `generateNames(state, rng, {count, kind, order})`: n distinct names.
pub fn generate_names(state: &NameState, rng: &mut Rng, count: f64, kind: Option<&str>, order: Option<&str>) -> Vec<Name> {
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    let mut i = 0.0;
    while i < count * 12.0 && (out.len() as f64) < count {
        i += 1.0;
        let Some(name) = generate_name(state, rng, kind, order) else { continue };
        if seen.contains(&name.ipa) { continue; }
        seen.insert(name.ipa.clone());
        out.push(name);
    }
    out
}

// ---------------------------------------------------------------------------------------------------------------
// Fossilisation
// ---------------------------------------------------------------------------------------------------------------

/// One change a name went through: `{stageId, from, to}`.
#[derive(Clone, Debug, PartialEq)]
pub struct NameStep { pub stage_id: String, pub from: String, pub to: String }

/// `coinAt`'s result: the coined name, then where and as what it was coined, its modern form and its steps.
#[derive(Clone, Debug)]
pub struct CoinedName {
    pub coined: Name,
    pub coined_in: String,
    pub form: Vec<Ph>,
    pub ipa: String,
    pub spelling: String,
    pub steps: Vec<NameStep>,
    pub opaque: bool,
}

/// `coinAt(project, targetLangId, ancestorLangId, rng, opts)`. Err is what the JS throws (a rule that cannot apply).
pub fn coin_at(project: &dyn Project, target_id: &str, ancestor_id: &str, rng: &mut Rng, kind: Option<&str>, order: Option<&str>) -> Result<Option<CoinedName>, String> {
    let target = project.state_of(target_id);
    let ancestor = coining_state(project, ancestor_id, target_id);
    let (Some(target), Some(ancestor)) = (target, ancestor) else { return Ok(None) };
    let Some(coined) = generate_name(&ancestor, rng, kind, order) else { return Ok(None) };
    let chain = path_change_sets(project, ancestor_id, target_id);
    let mut form = coined.form.clone();
    let mut steps = Vec::new();
    let root = format!("name:{}", coined.ipa);
    for cs in &chain {
        let ctx = WordCtx { root_id: Some(&root), rank: 400.0, phonotactics: Some(&ancestor.phonotactics), stage_id: Some(&cs.child_id), ..Default::default() };
        let res = evolve_word(&form, &cs.rules, &ctx)?;
        let next = repair_hiatus(&res.segments, Some(&ancestor.phonotactics));
        let next = repair_clusters(&wear_name(&next), Some(&ancestor.phonotactics));
        if word_to_ipa(&next) != word_to_ipa(&form) { steps.push(NameStep { stage_id: cs.child_id.clone(), from: word_to_ipa(&form), to: word_to_ipa(&next) }); }
        form = next;
    }
    Ok(Some(CoinedName {
        coined_in: ancestor.node_name.clone().unwrap_or_else(|| ancestor_id.to_string()),
        ipa: word_to_ipa(&form),
        spelling: capitalise(&target.romanisation.spell(&form)),
        opaque: steps.len() >= 2,
        steps,
        form,
        coined,
    }))
}

// ---------------------------------------------------------------------------------------------------------------
// Reading a name back
// ---------------------------------------------------------------------------------------------------------------

/// `scoreName`'s result. `full` false is the early return for a name with nothing readable (its own key order).
#[derive(Clone, Debug)]
pub struct NameScore {
    pub full: bool,
    pub score: f64,
    pub typicality: f64,
    pub coverage: f64,
    pub illegal: f64,
    pub segments: Vec<Ph>,
    pub ipa: String,
    pub unreadable: Vec<String>,
    pub syllables: f64,
    pub reasons: Vec<String>,
}

/// `/[^a-zà-ÿʼ'̀-ͯ]/g` removed (UTF-16 units: an astral character goes too).
fn keep_name_char(c: char) -> bool {
    matches!(c, 'a'..='z' | '\u{e0}'..='\u{ff}' | '\u{2bc}' | '\'' | '\u{300}'..='\u{36f}')
}

fn unique_join(xs: &[String]) -> String {
    let mut seen: Vec<&String> = Vec::new();
    for x in xs { if !seen.contains(&x) { seen.push(x); } }
    seen.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(" ")
}

/// `scoreName(text, state)`: how well a written name fits a language.
pub fn score_name(text: &str, state: &NameState) -> NameScore {
    let mut inverse: Vec<(&String, &String)> = state.romanisation.map.iter().map(|(ipa, letters)| (letters, ipa)).collect();
    inverse.sort_by(|a, b| (len16(b.0) as i64).cmp(&(len16(a.0) as i64)));
    let clean: String = text.to_lowercase().chars().filter(|c| keep_name_char(*c)).collect();
    let mut segments: Vec<Ph> = Vec::new();
    let mut unreadable: Vec<String> = Vec::new();
    // every kept character is in the BMP: UTF-16 positions are char positions
    let chars: Vec<char> = clean.chars().collect();
    let all: Vec<&Ph> = state.inventory.consonants.iter().chain(state.inventory.vowels.iter()).collect();
    let mut i = 0;
    while i < chars.len() {
        let rest: String = chars[i..].iter().collect();
        let hit = inverse.iter().find(|(l, _)| !l.is_empty() && rest.starts_with(l.as_str()));
        let Some((letters, ipa)) = hit else { unreadable.push(chars[i].to_string()); i += 1; continue };
        match all.iter().find(|p| &p.ipa == *ipa) { Some(p) => segments.push((*p).clone()), None => unreadable.push((*letters).clone()) }
        i += len16(letters);
    }
    if segments.is_empty() {
        return NameScore { full: false, score: 0.0, typicality: 0.0, coverage: 0.0, illegal: 0.0, segments: vec![], ipa: String::new(), unreadable, syllables: 0.0, reasons: vec!["nothing readable".into()] };
    }
    let mut reasons = Vec::new();
    let counts = state.inventory.counts.as_ref();
    let total = match counts { Some(c) if !c.is_empty() => c.values().fold(0.0, |a, b| a + b), _ => 0.0 };
    const FLOOR: f64 = 1e-4;
    let n = segments.len() as f64;
    let mut log_sum = 0.0;
    let mut foreign: Vec<String> = Vec::new();
    for ph in &segments {
        let p = if total != 0.0 { counts.and_then(|c| c.get(&ph.ipa)).copied().filter(|x| *x != 0.0 && !x.is_nan()).unwrap_or(0.0) / total } else { 1.0 / n };
        if p == 0.0 || p.is_nan() { foreign.push(ph.ipa.clone()); }
        log_sum += jsmath::log(jsmath::max(p, FLOOR));
    }
    let best = if total != 0.0 { jsmath::log(counts.unwrap().values().fold(f64::NEG_INFINITY, |a, b| jsmath::max(a, *b)) / total) } else { 0.0 };
    let mut typicality = jsmath::exp(log_sum / n - best);
    typicality = jsmath::max(0.0, jsmath::min(1.0, typicality));
    if !foreign.is_empty() { reasons.push(format!("not in the inventory: {}", unique_join(&foreign))); }
    let coverage = n / (n + unreadable.len() as f64);
    if !unreadable.is_empty() { reasons.push(format!("{} unspellable: {}", unreadable.len(), unique_join(&unreadable))); }
    let pt = &state.phonotactics;
    let sylls: Vec<Syll> = syllabify(&segments, pt);
    let mut illegal = 0.0;
    let diphs: Vec<String> = pt.diphthongs.clone().unwrap_or_default();
    for s in &sylls {
        let onset: Vec<Ph> = s.appendix.iter().flatten().chain(s.onset.iter()).cloned().collect();
        if onset.len() as f64 > pt.onset_max.unwrap_or(2.0) || !is_legal_onset(&onset, pt) { illegal += 1.0; }
        if let Some(allowed) = &pt.coda_allowed { if s.coda.iter().any(|c| !allowed.contains(&c.ipa)) { illegal += 1.0; } }
        if s.nucleus.len() > 1 && !diphs.contains(&word_to_ipa(&s.nucleus)) { illegal += 1.0; }
    }
    if illegal > 0.0 { reasons.push(format!("{} syllable(s) break the phonotactics", crate::js::num_to_string(illegal))); }
    let score = coverage * typicality * jsmath::pow(0.6, illegal);
    NameScore { full: true, score, typicality, coverage, illegal, ipa: word_to_ipa(&segments), segments, unreadable, syllables: sylls.len() as f64, reasons }
}

/// One row of `identifyLanguage`: `{langId, name, ...score}`.
#[derive(Clone, Debug)]
pub struct Identified { pub lang_id: String, pub name: String, pub score: NameScore }

/// `identifyLanguage(text, project, langIds)`: `{ranked, verdict}`.
pub fn identify_language(text: &str, project: &dyn Project, lang_ids: &[String]) -> (Vec<Identified>, String) {
    let mut scored: Vec<Identified> = lang_ids.iter().filter_map(|id| {
        let state = project.state_of(id)?;
        let r = score_name(text, &state);
        Some(Identified { lang_id: id.clone(), name: state.node_name.clone().unwrap_or_else(|| id.clone()), score: r })
    }).collect();
    scored.sort_by(|a, b| crate::js::ord(b.score.score - a.score.score));
    let verdict = match scored.first() {
        Some(b) if !(b.score.score < 0.12) => format!("Best fit: {}", b.name),
        _ => "No language here can produce this name natively — it looks borrowed, or inherited from a substrate.".into(),
    };
    (scored, verdict)
}

