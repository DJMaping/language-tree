//! js/engine/morphology/analogy.js: analogical levelling. Stem levelling, class absorption and syncretism
//! extension, planned against a projection of the paradigm through the edge's rules and applied to the real
//! evolved lexicon, with a step in each changed cell's history.
use crate::features::{word_to_ipa, word_to_ipa_stressed};
use crate::jsmath;
use crate::lexicon::etymology::{push_step, StepRule};
use crate::morphology::grammaticalisation::{cls0, get_str, jstr, num, obj, GState};
use crate::morphology::paradigm::{is_mood_cell_entry, is_paradigm_entry, parse_cell_id, pad_end, pad_start, shared_suffix, slot_of};
use crate::rng::{zipf_weight, Rng};
use crate::soundchange::apply::{evolve_lexicon, LexOpts};
use crate::types::{truthy, Entry, History, Ph, Rule, Word};
use crate::fx::{IndexMap, IndexSet};
use serde_json::{json, Map, Value};

fn resistance(rank: f64) -> f64 { jsmath::min(0.95, zipf_weight(rank, 1.0, 2.7) * 3.0) }

fn pressure(years: f64, rate: f64) -> f64 { jsmath::max(0.0, jsmath::min(0.9, 0.38 * (years / 1000.0) * jsmath::pow(rate, 1.5))) }

fn ipa_key(form: &[Ph]) -> String { word_to_ipa_stressed(form) }

fn shared_prefix(a: &[Ph], b: &[Ph]) -> usize {
    let mut i = 0;
    while i < a.len() && i < b.len() && a[i].ipa == b[i].ipa { i += 1; }
    i
}

/// A class's cells: cell -> entry, in first-seen order.
pub type CellMap = IndexMap<String, Entry>;

/// `tableOf(entries)`: class -> cell -> entry over the non-mood paradigm entries.
fn table_of(entries: &[Entry]) -> IndexMap<String, CellMap> {
    let mut classes: IndexMap<String, CellMap> = IndexMap::default();
    for e in entries {
        if !is_paradigm_entry(e) || is_mood_cell_entry(e) { continue; }
        let (cls, cell) = parse_cell_id(&e.id);
        classes.entry(cls.unwrap_or("undefined").to_string()).or_default().insert(cell.unwrap_or("undefined").to_string(), e.clone());
    }
    classes
}

/// `analyseStem(cellMap, {quorum})`: `{stem, stemIpa, outliers, cells}`.
#[derive(Clone, Debug)]
pub struct StemAnalysis { pub stem: Word, pub stem_ipa: String, pub outliers: Vec<String>, pub cells: Vec<String> }

pub fn analyse_stem(cell_map: &CellMap, quorum: f64) -> Option<StemAnalysis> {
    let cells: Vec<String> = cell_map.keys().cloned().collect();
    if cells.len() < 3 { return None; }
    let model = cell_map.get(&cells[0])?;
    let shares: Vec<usize> = cells.iter().map(|c| shared_prefix(&model.form, &cell_map[c].form)).collect();
    let mut best = 0;
    let mut k = model.form.len();
    while k >= 1 {
        let n = shares.iter().filter(|&&s| s >= k).count();
        if n as f64 / cells.len() as f64 >= quorum { best = k; break; }
        k -= 1;
    }
    if best == 0 { return None; }
    let stem: Word = model.form[..best].to_vec();
    let outliers: Vec<String> = cells.iter().enumerate().filter(|(i, c)| shares[*i] < best && cell_map[*c].form.len() > best).map(|(_, c)| c.clone()).collect();
    Some(StemAnalysis { stem_ipa: word_to_ipa(&stem), stem, outliers, cells })
}

fn levelled(stem: &[Ph], form: &[Ph]) -> Word {
    if form.len() <= stem.len() { return stem.to_vec(); }
    stem.iter().chain(form[stem.len()..].iter()).cloned().collect()
}

/// `analyseStemRight(cellMap, {quorum})`: `{right, model, outliers, cells}`.
#[derive(Clone, Debug)]
pub struct RightAnalysis { pub right: Word, pub model: String, pub outliers: Vec<String>, pub cells: Vec<String> }

pub fn analyse_stem_right(cell_map: &CellMap, quorum: f64) -> Option<RightAnalysis> {
    let cells: Vec<String> = cell_map.keys().cloned().collect();
    if cells.len() < 3 { return None; }
    let mut best: Option<(usize, String, Vec<usize>, Word)> = None;
    for model in &cells {
        let f = &cell_map[model].form;
        let shares: Vec<usize> = cells.iter().map(|c| shared_suffix(f, &cell_map[c].form)).collect();
        let mut k = 0;
        let mut len = f.len();
        while len >= 1 {
            if shares.iter().filter(|&&s| s >= len).count() as f64 / cells.len() as f64 >= quorum { k = len; break; }
            len -= 1;
        }
        if k > 0 && best.as_ref().map_or(true, |b| k > b.0) { best = Some((k, model.clone(), shares, f.clone())); }
    }
    let (k, model, shares, f) = best?;
    let right: Word = f[f.len() - k..].to_vec();
    let outliers: Vec<String> = cells.iter().enumerate().filter(|(i, c)| shares[*i] < k && cell_map[*c].form.len() > k).map(|(_, c)| c.clone()).collect();
    Some(RightAnalysis { right, model, outliers, cells })
}

fn levelled_right(right: &[Ph], form: &[Ph]) -> Word {
    if form.len() <= right.len() { return right.to_vec(); }
    form[..form.len() - right.len()].iter().chain(right.iter()).cloned().collect()
}

fn tails_of(cell_map: &CellMap, stem: &[Ph]) -> IndexMap<String, Word> {
    cell_map.iter().map(|(cell, e)| (cell.clone(), e.form[shared_prefix(stem, &e.form)..].to_vec())).collect()
}

fn ev(pairs: Vec<(&str, Value)>) -> Map<String, Value> { pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect() }

/// `planLevellings(parentState, rules, rng, {from, to, rate})`. Err: evolveLexicon threw.
pub fn plan_levellings(st: &GState, rules: &[Rule], rng: &mut Rng, from: f64, to: Option<f64>, rate: f64) -> Result<Vec<Value>, String> {
    let cell_entries: Vec<Entry> = st.entries.iter().filter(|e| is_paradigm_entry(e) && !is_mood_cell_entry(e)).cloned().collect();
    if cell_entries.len() < 2 { return Ok(vec![]); }
    let stage = format!("{}:project", st.lang_id);
    let projected = evolve_lexicon(&cell_entries, rules, &LexOpts { phonotactics: st.phonotactics, stage_id: Some(&stage), histories: None })?.entries;
    let classes = table_of(&projected);
    if classes.is_empty() { return Ok(vec![]); }
    let prefix_verbs = get_str(st.categories, "personPosition") == Some("prefix");
    let prefix_nouns = truthy(st.categories.and_then(|c| c.get("nounClassPrefix")));
    let prefix_adjectives = get_str(st.categories, "gender") == Some("classes");
    let by_slot = |cell_map: &CellMap| -> IndexMap<String, CellMap> {
        let mut g: IndexMap<String, CellMap> = IndexMap::default();
        for (c, e) in cell_map { g.entry(slot_of(c).to_string()).or_default().insert(c.clone(), e.clone()); }
        g
    };

    let years = jsmath::max(0.0, to.unwrap_or(from) - from);
    let p = pressure(years, rate);
    if p <= 0.0 { return Ok(vec![]); }

    let mut events: Vec<Map<String, Value>> = vec![];
    let rank_of = |cell_map: &CellMap| cell_map.values().next().map_or(500.0, |e| e.rank);
    let immune = |cell_map: &CellMap| cell_map.values().any(|e| e.irregular);

    // 1. stem levelling
    for (cls, cell_map) in &classes {
        if immune(cell_map) { continue; }
        if prefix_nouns && cls0(cls) == "n" { continue; }
        if prefix_adjectives && cls0(cls) == "a" { continue; }
        if prefix_verbs && cls0(cls) == "v" {
            for (slot, group) in by_slot(cell_map) {
                let Some(a) = analyse_stem_right(&group, 0.6) else { continue };
                if a.outliers.is_empty() || a.outliers.len() as f64 > a.cells.len() as f64 * 0.5 { continue; }
                if !rng.bool(p * (1.0 - resistance(rank_of(cell_map)))) { continue; }
                events.push(ev(vec![("kind", json!("stem-right")), ("cls", json!(cls)), ("slot", json!(slot)), ("cells", json!(a.outliers)), ("model", json!(a.model)),
                    ("note", json!(format!("the {} stem was extended to the other persons of the {}, levelling an alternation sound change had introduced", a.model, slot))),
                    ("attested", json!("In the Bantu languages the stem of every person stays the same (Swahili ni-li-soma, u-li-soma, a-li-soma), though a nasal prefix alters a stem consonant in some (n-dila beside lila)"))]));
            }
            continue;
        }
        let Some(analysis) = analyse_stem(cell_map, 0.6) else { continue };
        if analysis.outliers.is_empty() { continue; }
        if analysis.outliers.len() as f64 > analysis.cells.len() as f64 * 0.5 { continue; }
        if !rng.bool(p * (1.0 - resistance(rank_of(cell_map)))) { continue; }
        events.push(ev(vec![("kind", json!("stem")), ("cls", json!(cls)), ("cells", json!(analysis.outliers)), ("model", json!(analysis.cells[0])),
            ("note", json!(format!("the {} stem was extended across the paradigm, levelling an alternation sound change had introduced", analysis.cells[0]))),
            ("attested", json!("Old English ceosan / curon, an alternation left by Verner's Law, was levelled to choose / chose"))]));
    }

    // 2. class absorption
    let mut by_pos: IndexMap<&str, Vec<(&String, &CellMap)>> = IndexMap::default();
    for (cls, cell_map) in &classes {
        let pos = if cls0(cls) == "v" { "v" } else { "n" };
        if prefix_verbs && pos == "v" { continue; }
        if prefix_nouns && pos == "n" { continue; }
        by_pos.entry(pos).or_default().push((cls, cell_map));
    }
    let size = |cls: &str| st.entries.iter().filter(|e| matches!(&e.class, Some(Some(c)) if c == cls) && !is_paradigm_entry(e)).count();
    for group in by_pos.values() {
        if group.len() < 2 { continue; }
        let mut sized: Vec<(&String, &CellMap, usize)> = group.iter().map(|(c, m)| (*c, *m, size(c))).collect();
        sized.sort_by(|a, b| b.2.cmp(&a.2));
        let dominant = (sized[0].0, sized[0].2);
        if dominant.1 == 0 { continue; }
        for g in &sized[1..] {
            if immune(g.1) { continue; }
            if g.2 as f64 >= dominant.1 as f64 * 0.5 { continue; }
            let bias = 1.0 - (g.2 as f64 / dominant.1 as f64);
            if !rng.bool(p * bias * (1.0 - resistance(rank_of(g.1)))) { continue; }
            events.push(ev(vec![("kind", json!("class")), ("cls", json!(g.0)), ("donorCls", json!(dominant.0)),
                ("note", json!(format!("class {} ({} members) took over the endings of {} ({} members)", g.0, g.2, dominant.0, dominant.1))),
                ("attested", json!("The Old English -s plural belonged to one declension and spread to nearly every English noun; children, oxen and feet are what is left of the others"))]));
        }
    }

    // 3. syncretism extension
    let class_size: IndexMap<&str, usize> = classes.keys().map(|c| (c.as_str(), size(c))).collect();
    let largest_of = |cands: &[&str]| -> String {
        let mut best = cands[0];
        for c in &cands[0..] { if class_size.get(c).copied().unwrap_or(0) > class_size.get(best).copied().unwrap_or(0) { best = c; } }
        best.to_string()
    };
    let mut names: IndexSet<&str> = IndexSet::default();
    for m in classes.values() { for k in m.keys() { names.insert(k); } }
    let cell_names: Vec<&str> = names.into_iter().collect();
    for i in 0..cell_names.len() {
        for j in i + 1..cell_names.len() {
            let (a, b) = (cell_names[i], cell_names[j]);
            let (mut merged, mut distinct): (Vec<&str>, Vec<&str>) = (vec![], vec![]);
            for (cls, cell_map) in &classes {
                let (Some(ea), Some(eb)) = (cell_map.get(a), cell_map.get(b)) else { continue };
                if ipa_key(&ea.form) == ipa_key(&eb.form) { merged.push(cls); } else { distinct.push(cls); }
            }
            if merged.is_empty() || distinct.is_empty() { continue; }
            let all: Vec<&str> = merged.iter().chain(distinct.iter()).copied().collect();
            let largest = largest_of(&all);
            let productive = merged.iter().any(|c| *c == largest);
            if !productive && (merged.len() as f64 / all.len() as f64) < 0.4 { continue; }
            for cls in &distinct {
                let cell_map = &classes[*cls];
                if immune(cell_map) { continue; }
                if !rng.bool(p * (1.0 - resistance(rank_of(cell_map)))) { continue; }
                events.push(ev(vec![("kind", json!("syncretism")), ("cls", json!(cls)), ("cells", json!([b])), ("model", json!(a)), ("heldIn", json!(merged.len())), ("outOf", json!(all.len())),
                    ("note", json!(format!("{} and {} had already fallen together in {} of {} classes{}; {} followed", a, b, merged.len(), all.len(), if productive { ", including the largest" } else { "" }, cls))),
                    ("attested", json!("Latin's case distinctions survived in some declensions long after they had merged in others, and then went the same way \u{2014} which is how six cases became none in Romance"))]));
            }
        }
    }

    let span = jsmath::max(1.0, years);
    let n = events.len() as f64;
    Ok(events.into_iter().enumerate().map(|(i, mut e)| {
        e.insert("id".into(), json!(format!("lev-{}", i + 1)));
        e.insert("year".into(), json!(jsmath::round(from + ((i as f64 + 0.5) / n) * span)));
        Value::Object(e)
    }).collect())
}

/// What applyLevellings returns.
pub struct LevApplied { pub entries: Vec<Entry>, pub applied: Vec<Value> }

/// `applyLevellings(entries, events, {histories, stageId})`: the histories given are written to (a step each).
pub fn apply_levellings(entries: &[Entry], events: &[Value], mut histories: Option<&mut IndexMap<String, History>>, stage_id: &str) -> LevApplied {
    if events.is_empty() { return LevApplied { entries: entries.to_vec(), applied: vec![] }; }
    let mut out: Vec<Entry> = entries.to_vec();
    let mut index_of: IndexMap<String, usize> = IndexMap::default();
    for (i, e) in out.iter().enumerate() { index_of.insert(e.id.clone(), i); }
    let mut applied = vec![];

    let class_table = |out: &[Entry], cls: &str| -> CellMap {
        let mut m = CellMap::default();
        for e in out {
            if !is_paradigm_entry(e) || is_mood_cell_entry(e) { continue; }
            let (c, cell) = parse_cell_id(&e.id);
            if c == Some(cls) { m.insert(cell.unwrap_or("undefined").to_string(), e.clone()); }
        }
        m
    };

    for e_v in events {
        let cls = jstr(e_v.get("cls"));
        let cell_map = class_table(&out, &cls);
        if cell_map.is_empty() { continue; }
        let mut touched = 0usize;
        let mut rewrite = |out: &mut Vec<Entry>, id: &str, form: Word, label: String| -> bool {
            let Some(&i) = index_of.get(id) else { return false };
            let before = out[i].form.clone();
            if ipa_key(&before) == ipa_key(&form) { return false; }
            let mut lv = Map::new();
            if let Some(k) = e_v.get("kind") { lv.insert("kind".into(), k.clone()); }
            if let Some(y) = e_v.get("year") { lv.insert("year".into(), y.clone()); }
            out[i].ipa = word_to_ipa(&form);
            out[i].form = form.clone();
            out[i].rest.insert("levelled".into(), Value::Object(lv));
            if let Some(h) = histories.as_deref_mut().and_then(|hs| hs.get_mut(id)) {
                let rule = StepRule { id: format!("{}-{}", stage_id, jstr(e_v.get("id"))).into(), stage_id: stage_id.into(), year: num(e_v.get("year")),
                    label: Some(label.into()), template: None, category: Some("analogy".into()) };
                push_step(h, &rule, &before, &form, true);
            }
            true
        };
        match e_v.get("kind").and_then(|k| k.as_str()) {
            Some("stem") => {
                let Some(analysis) = analyse_stem(&cell_map, 0.6) else { continue };
                for cell in &analysis.outliers {
                    let Some(e) = cell_map.get(cell) else { continue };
                    if rewrite(&mut out, &e.id, levelled(&analysis.stem, &e.form), format!("analogical levelling \u{2014} the {} stem extended to {}", analysis.cells[0], cell)) { touched += 1; }
                }
            }
            Some("stem-right") => {
                let slot = jstr(e_v.get("slot"));
                let group: CellMap = cell_map.iter().filter(|(c, _)| slot_of(c) == slot).map(|(c, e)| (c.clone(), e.clone())).collect();
                let Some(analysis) = analyse_stem_right(&group, 0.6) else { continue };
                for cell in &analysis.outliers {
                    let Some(e) = group.get(cell) else { continue };
                    if rewrite(&mut out, &e.id, levelled_right(&analysis.right, &e.form), format!("analogical levelling \u{2014} the {} stem extended to {}", analysis.model, cell)) { touched += 1; }
                }
            }
            Some("class") => {
                let donor_cls = jstr(e_v.get("donorCls"));
                let donor = class_table(&out, &donor_cls);
                let (Some(mine), Some(theirs)) = (analyse_stem(&cell_map, 0.6), analyse_stem(&donor, 0.6)) else { continue };
                let donor_tails = tails_of(&donor, &theirs.stem);
                for (cell, e) in &cell_map {
                    let Some(tail) = donor_tails.get(cell) else { continue };
                    let form: Word = mine.stem.iter().chain(tail.iter()).cloned().collect();
                    if rewrite(&mut out, &e.id, form, format!("analogical levelling \u{2014} {} took the {} ending in {}", cls, donor_cls, cell)) { touched += 1; }
                }
            }
            Some("syncretism") => {
                let model_cell = jstr(e_v.get("model"));
                let Some(model) = cell_map.get(&model_cell) else { continue };
                let cells: Vec<String> = e_v.get("cells").and_then(|c| c.as_array()).map(|a| a.iter().map(|x| jstr(Some(x))).collect()).unwrap_or_default();
                for cell in &cells {
                    let Some(e) = cell_map.get(cell) else { continue };
                    if rewrite(&mut out, &e.id, model.form.clone(), format!("analogical levelling \u{2014} {} replaced by {}, a merger already general in this language", cell, model_cell)) { touched += 1; }
                }
            }
            _ => {}
        }
        if touched > 0 {
            let mut m = obj(e_v.clone());
            m.insert("touched".into(), json!(touched));
            applied.push(Value::Object(m));
        }
    }
    LevApplied { entries: out, applied }
}

/// `formatLevellings(events)`.
pub fn format_levellings(events: &[Value]) -> String {
    events.iter().map(|e| {
        let label = match e.get("kind").and_then(|k| k.as_str()) {
            Some("stem") | Some("stem-right") => "stem levelling", Some("class") => "class absorption", Some("syncretism") => "syncretism generalised", _ => "undefined",
        };
        format!("  c.{}  {} {}\n        {}", pad_start(&jstr(e.get("year")), 5), pad_end(&jstr(e.get("cls")), 4), label, jstr(e.get("note")))
    }).collect::<Vec<_>>().join("\n")
}
