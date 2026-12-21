//! js/engine/lexicon/register.js: the colloquial register (fast speech on the head of the frequency curve), the
//! formal register (the learned words beside their everyday ones), and dialects that the latest changes missed.
use crate::features::word_to_ipa;
use crate::js::JsStr;
use crate::lexicon::names::{flag, NameState, Project};
use crate::phonology::phonotactics::{assign_stress, is_legal_coda, is_legal_onset, repair_clusters, repair_hiatus, syllabify, PtView, Syll};
use crate::rng::Rng;
use crate::soundchange::apply::{evolve_word, WordCtx};
use crate::types::{Entry, Inventory, Ph, PhType};
use serde_json::Value;

// ---------------------------------------------------------------------------------------------------------------
// The colloquial register
// ---------------------------------------------------------------------------------------------------------------

/// `entry.rank || 999`
fn rank_or(e: &Entry) -> f64 { if e.rank == 0.0 || e.rank.is_nan() { 999.0 } else { e.rank } }

/// `reductionChance(entry)`: steeply frequency-weighted.
fn reduction_chance(e: &Entry) -> f64 {
    let r = rank_or(e);
    if r <= 30.0 { 0.85 } else if r <= 100.0 { 0.55 } else if r <= 250.0 { 0.25 } else if r <= 500.0 { 0.08 } else { 0.0 }
}

/// One fast-speech process: the form after it, its name and a note.
#[derive(Clone, Debug)]
struct Reduced { form: Vec<Ph>, process: &'static str, note: &'static str }

fn stressed(form: &[Ph], pt: &PtView) -> Vec<Syll> {
    let mut s = syllabify(form, pt);
    assign_stress(&mut s, pt.stress_rule.as_deref().unwrap_or("penultimate"));
    s
}

/// An unstressed medial vowel dropped, where what is left is still pronounceable.
fn syncope(form: &[Ph], pt: &PtView, rng: &mut Rng) -> Option<Reduced> {
    let sylls = stressed(form, pt);
    if sylls.len() < 3 { return None; }
    let candidates: Vec<usize> = (1..sylls.len() - 1).filter(|&i| sylls[i].stress != 1.0 && sylls[i].nucleus.len() == 1 && sylls[i].coda.is_empty()).collect();
    if candidates.is_empty() { return None; }
    let target = *rng.pick(&candidates).unwrap();
    let mut out: Vec<Ph> = Vec::new();
    for (i, s) in sylls.iter().enumerate() {
        out.extend(s.onset.iter().cloned());
        if i != target { out.extend(s.nucleus.iter().cloned()); }
        out.extend(s.coda.iter().cloned());
    }
    for s in syllabify(&out, pt) {
        let onset: Vec<Ph> = s.appendix.iter().flatten().chain(s.onset.iter()).cloned().collect();
        if !onset.is_empty() && !is_legal_onset(&onset, pt) { return None; }
        if !s.coda.is_empty() && !is_legal_coda(&s.coda, pt) { return None; }
    }
    Some(Reduced { form: out, process: "syncope", note: "an unstressed medial vowel dropped in casual speech — English \"camera\" → \"cam'ra\", \"every\" → \"ev'ry\"" })
}

/// The last consonant of a final cluster dropped.
fn final_cluster_reduction(form: &[Ph], pt: &PtView) -> Option<Reduced> {
    if form.len() < 3 { return None; }
    let (last, prev) = (&form[form.len() - 1], &form[form.len() - 2]);
    if last.kind == PhType::V || prev.kind == PhType::V { return None; }
    let out = form[..form.len() - 1].to_vec();
    if !is_legal_coda(&[prev.clone()], pt) { return None; }
    Some(Reduced { form: out, process: "cluster reduction", note: "the last consonant of a final cluster dropped — English \"next day\" → \"nex' day\", \"old man\" → \"ol' man\"" })
}

fn long(p: &Ph) -> bool { p.vow().map_or(false, |v| v.long) || p.cons().map_or(false, |c| c.long) }
fn toned(p: &Ph) -> bool { p.vow().and_then(|v| v.tone).map_or(false, |t| t != 0.0 && !t.is_nan()) }

/// Unstressed vowels centralised towards schwa, where the language has one.
fn centralise(form: &[Ph], pt: &PtView, inv: &Inventory) -> Option<Reduced> {
    let schwa = inv.vowels.iter().find(|v| v.ipa == "ə")
        .or_else(|| inv.vowels.iter().find(|v| v.vow().map_or(false, |f| f.back == 2.0 && f.height == 3.0) && !long(v) && !toned(v)))?;
    let sylls = stressed(form, pt);
    if sylls.len() < 2 { return None; }
    let mut changed = false;
    let mut out: Vec<Ph> = Vec::new();
    for s in &sylls {
        out.extend(s.onset.iter().cloned());
        if s.stress != 1.0 && s.nucleus.len() == 1 && s.nucleus[0].ipa != schwa.ipa && !long(&s.nucleus[0]) && !toned(&s.nucleus[0]) {
            out.push(schwa.clone());
            changed = true;
        } else {
            out.extend(s.nucleus.iter().cloned());
        }
        out.extend(s.coda.iter().cloned());
    }
    if !changed { return None; }
    Some(Reduced { form: out, process: "vowel reduction", note: "unstressed vowels centralised towards schwa, which is what gives a stress-timed language its rhythm" })
}

/// One word's casual form.
#[derive(Clone, Debug)]
pub struct Colloquial {
    pub id: String,
    pub gloss: String,
    pub careful: String,
    pub casual: String,
    pub careful_spelling: String,
    pub casual_spelling: String,
    pub rank: f64,
    /// `[{process, note}]`
    pub processes: Vec<(String, String)>,
}

/// `colloquialForms(state, rng, {limit})`: the words that have a distinct casual form.
pub fn colloquial_forms(state: &NameState, rng: &mut Rng, limit: usize) -> Vec<Colloquial> {
    let pt = &state.phonotactics;
    let mut pool: Vec<&Entry> = state.entries.iter().filter(|e| !flag(e, "paradigm") && !flag(e, "retired")).collect();
    pool.sort_by(|a, b| crate::js::ord(rank_or(a) - rank_or(b)));
    pool.truncate(limit);
    let mut out = Vec::new();
    for e in pool {
        let p = reduction_chance(e);
        if p <= 0.0 || !rng.bool(p) { continue; }
        let mut applied: Vec<(String, String)> = Vec::new();
        let mut form = e.form.clone();
        for step in 0..3 {
            let r = match step { 0 => syncope(&form, pt, rng), 1 => final_cluster_reduction(&form, pt), _ => centralise(&form, pt, &state.inventory) };
            let Some(r) = r else { continue };
            form = r.form;
            applied.push((r.process.into(), r.note.into()));
        }
        if applied.is_empty() || word_to_ipa(&form) == e.ipa { continue; }
        out.push(Colloquial {
            id: e.id.clone(), gloss: e.gloss.clone(), careful: e.ipa.clone(), casual: word_to_ipa(&form),
            careful_spelling: state.romanisation.spell(&e.form), casual_spelling: state.romanisation.spell(&form),
            rank: e.rank, processes: applied,
        });
    }
    out
}

// ---------------------------------------------------------------------------------------------------------------
// The formal register
// ---------------------------------------------------------------------------------------------------------------

/// A learned word beside the everyday word for the same meaning.
#[derive(Clone, Debug)]
pub struct FormalPair {
    pub gloss: String,
    pub formal: String,
    pub formal_spelling: String,
    pub everyday: Option<String>,
    pub everyday_spelling: Option<String>,
    /// `e.loan?.classicalSource ?? e.loan?.from ?? null`
    pub source: Value,
    /// `e.loan?.year ?? null`
    pub borrowed_at: Value,
}

fn loan_field<'a>(e: &'a Entry, k: &str) -> Option<&'a Value> { e.rest.get("loan").and_then(|l| l.get(k)).filter(|v| !v.is_null()) }
fn is_formal(e: &Entry) -> bool { e.rest.get("register").and_then(|r| r.as_str()) == Some("formal") || crate::types::truthy(loan_field(e, "learned")) }

/// `formalRegister(state)`.
pub fn formal_register(state: &NameState) -> Vec<FormalPair> {
    let mut by_gloss: crate::fx::IndexMap<&str, &Entry> = crate::fx::IndexMap::default();
    for e in &state.entries {
        if flag(e, "paradigm") || flag(e, "retired") || is_formal(e) { continue; }
        by_gloss.entry(&e.gloss).or_insert(e);
    }
    state.entries.iter().filter(|e| is_formal(e)).map(|e| {
        let ev = by_gloss.get(e.gloss.as_str());
        FormalPair {
            gloss: e.gloss.clone(),
            formal: e.ipa.clone(),
            formal_spelling: state.romanisation.spell(&e.form),
            everyday: ev.map(|x| x.ipa.clone()),
            everyday_spelling: ev.map(|x| state.romanisation.spell(&x.form)),
            source: loan_field(e, "classicalSource").or_else(|| loan_field(e, "from")).cloned().unwrap_or(Value::Null),
            borrowed_at: loan_field(e, "year").cloned().unwrap_or(Value::Null),
        }
    }).filter(|p| p.everyday.as_deref().map_or(false, |x| !x.is_empty() && x != p.formal)).collect()
}

// ---------------------------------------------------------------------------------------------------------------
// Dialects
// ---------------------------------------------------------------------------------------------------------------

/// A word as the conservative dialect says it.
#[derive(Clone, Debug)]
pub struct Variant { pub id: String, pub gloss: String, pub standard: String, pub conservative: String }

/// `dialectVariants`' result. `withheld` is `[{id, label, year}]` (year NaN is null).
#[derive(Clone, Debug)]
pub struct Dialect { pub lang_id: String, pub withheld: Vec<(String, String, f64)>, pub variants: Vec<Variant>, pub share: f64, pub note: &'static str }

pub const DIALECT_NOTE: &str = "A conservative area that the most recent changes did not reach. Northern English never underwent the FOOT–STRUT split, which is why \"put\" and \"putt\" still rhyme in Manchester.";

/// `dialectVariants(project, langId, {held, limit})`. Err is what the JS throws (a rule that cannot apply).
pub fn dialect_variants(project: &dyn Project, lang_id: &str, held: usize, limit: usize) -> Result<Option<Dialect>, String> {
    let state = project.state_of(lang_id);
    let node = project.node_of(lang_id);
    let (Some(state), Some(node)) = (state, node) else { return Ok(None) };
    let Some(rules) = state.change_set_rules.as_ref() else { return Ok(None) };
    let Some(parent_id) = node.parent_id.clone() else { return Ok(None) };
    if rules.len() <= held { return Ok(None); }
    let parent = project.node_of(&parent_id);
    let born = |b: f64| if b.is_nan() { 0.0 } else { b };
    let span = born(node.born) - parent.map_or(0.0, |p| born(p.born));
    if span < 400.0 { return Ok(None); }
    let kept = &rules[..rules.len() - held];
    let withheld = &rules[rules.len() - held..];
    let parent_state = match project.state_of(&node.id).and_then(|s| s.founding.clone()) { Some(f) => Some(f), None => project.state_of(&parent_id) };
    let Some(ps) = parent_state else { return Ok(None) };
    let mut variants = Vec::new();
    let pool: Vec<&Entry> = ps.entries.iter().filter(|e| !flag(e, "paradigm")).take(limit).collect();
    for e in &pool {
        let entered = e.rest.get("enteredAt").filter(|v| !v.is_null()).map(|v| v.as_f64().unwrap_or_else(|| crate::js::str_to_num(&v.js_str())));
        let ctx = WordCtx { root_id: Some(&e.id), rank: e.rank, domain: Some(&e.domain), pos: Some(&e.pos), entered_at: entered,
            phonotactics: Some(&ps.phonotactics), stage_id: Some(lang_id), ..Default::default() };
        let conservative = evolve_word(&e.form, kept, &ctx)?;
        let Some(standard) = state.entries.iter().find(|x| x.id == e.id) else { continue };
        let c_ipa = word_to_ipa(&repair_clusters(&repair_hiatus(&conservative.segments, Some(&ps.phonotactics)), Some(&ps.phonotactics)));
        if c_ipa == standard.ipa { continue; }
        variants.push(Variant { id: e.id.clone(), gloss: standard.gloss.clone(), standard: standard.ipa.clone(), conservative: c_ipa });
    }
    let share = if pool.is_empty() { 0.0 } else { variants.len() as f64 / pool.len() as f64 };
    Ok(Some(Dialect {
        lang_id: lang_id.to_string(),
        withheld: withheld.iter().map(|r| (r.id.clone(), r.label.clone(), r.year)).collect(),
        variants, share, note: DIALECT_NOTE,
    }))
}

/// `formatRegisters(colloquial, formal, {limit})`: the CLI block.
pub fn format_registers(colloquial: &[Colloquial], formal: &[FormalPair], limit: usize) -> String {
    let mut l: Vec<String> = Vec::new();
    if !formal.is_empty() {
        l.push(format!("Formal register — {} learned words with an everyday equivalent:", formal.len()));
        for p in formal.iter().take(limit) {
            let tail = if !p.borrowed_at.is_null() { format!("   (taken from {} c.{})", p.source.js_str(), p.borrowed_at.js_str()) } else { String::new() };
            l.push(format!("   \"{}\"   formal {}  /  everyday {}{}", p.gloss, p.formal, p.everyday.as_deref().unwrap_or("null"), tail));
        }
    }
    if !colloquial.is_empty() {
        if !l.is_empty() { l.push(String::new()); }
        l.push(format!("Casual speech — {} words with a reduced form:", colloquial.len()));
        for c in colloquial.iter().take(limit) {
            l.push(format!("   \"{}\"   {} → {}   ({})", c.gloss, c.careful, c.casual, c.processes.iter().map(|p| p.0.as_str()).collect::<Vec<_>>().join(", ")));
        }
    }
    if l.is_empty() { "(no register variation)".into() } else { l.join("\n") }
}

