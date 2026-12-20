//! js/engine/lexicon/colonial.js: colonial varieties, the mother's language as a colony of hers speaks it.
//!
//! Colonial lag (Marckwardt 1958; its limits, Görlach 1987): each change and each word replacement the mother made
//! after the colony was founded reaches it or not, by its own draw. New-dialect formation (Trudgill 2004): the
//! colony's own changes are the mother's next candidates (`dialects::dialect_changes`). New words for a new land:
//! home names moved to new animals and trees, compounds of home words (Ramson 1966). See the JS for the sources.
use crate::features::{parse_word, ph, word_to_ipa};
use crate::lexicon::dialects::{dialect_changes, DialectChange};
use crate::phonology::phonotactics::{mark_stress, repair_hiatus, syllabify};
use crate::rng::derive;
use crate::soundchange::generate::GenState;
use crate::soundchange::rule::{apply_rule, RuleCtx};
use crate::types::{truthy, Entry, History, Ph, Rule, Word};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};

/// `COLONIAL_LAG`: the chance a change or a replacement of the mother's does NOT reach the colony.
pub const LAG_COLONY: f64 = 0.35;
pub const LAG_APART: f64 = 0.75;
const KEPT_MAX: usize = 4;

/// `NEW_LAND_COMPOUNDS`: [modifier, head, Earth example].
pub const NEW_LAND_COMPOUNDS: &[(&str, &str, &str)] = &[
    ("red", "bird", "American redbird (the cardinal), 1670s"),
    ("stone", "fish", "Australian stonefish"),
    ("back", "forest", "American backwoods, 1709"),
    ("snake", "root", "American snakeroot, 1630s"),
    ("blue", "grass", "American bluegrass, 1751"),
    ("black", "snake", "American blacksnake, 1630s"),
    ("snow", "bird", "American snowbird, 1680s"),
    ("blood", "tree", "Australian bloodwood"),
    ("earth", "nut", "American groundnut (the peanut)"),
    ("honey", "flower", "Australian honeyflower"),
];

/// `NEW_LAND_TRANSFERS`: [home word, Earth example].
pub const NEW_LAND_TRANSFERS: &[(&str, &str)] = &[
    ("bear", "Australian \"native bear\", the koala"),
    ("cat", "Australian \"native cat\", the quoll"),
    ("tiger", "Tasmanian tiger, the thylacine"),
    ("wolf", "Tasmanian wolf, the thylacine"),
    ("lion", "American mountain lion, the cougar"),
    ("buffalo", "American buffalo, the bison"),
    ("sparrow", "the American sparrows, a family of their own"),
    ("cedar", "American red cedar, a juniper"),
    ("oak", "Australian she-oak, a casuarina"),
    ("pine", "Norfolk Island pine, an araucaria"),
    ("fig", "Australian Moreton Bay fig"),
];

/// `{ name, from, independence }` (independence None for a colony still held).
#[derive(Clone, Debug)]
pub struct Colony {
    pub from: f64,
    pub independence: Option<f64>,
}

/// One of the mother's changes since the colony was founded: `{id, label, year, missed}`.
#[derive(Clone, Debug)]
pub struct Lag {
    pub id: String,
    pub label: String,
    pub year: f64,
    pub missed: bool,
}

/// The part of a variety `colonialForm` reads.
#[derive(Clone, Debug, Default)]
pub struct Variety {
    pub lag: Vec<Lag>,
    pub innovations: Vec<DialectChange>,
}

fn live(e: &Entry) -> bool { !e.retired() && !truthy(e.get("paradigm")) && !e.form.is_empty() }
fn simple(e: &Entry) -> bool { e.derived_from.is_none() && !truthy(e.get("compoundOf")) }
/// `e.replaced?.year`, and `e.replaced.of`
fn replaced_year(e: &Entry) -> Option<f64> { e.get("replaced").filter(|v| truthy(Some(v))).and_then(|r| r.get("year")).and_then(|y| y.as_f64()) }
fn replaced_of(e: &Entry) -> Option<&str> { e.get("replaced").and_then(|r| r.get("of")).and_then(|v| v.as_str()) }

/// `colonialForm(entry, history, variety, state)`: the mother's path with the changes that never reached the colony
/// left out, then its own. Err is what the JS throws (a rule that cannot be applied).
pub fn colonial_form(entry: &Entry, history: Option<&History>, variety: &Variety, state: &GenState) -> Result<(Word, String), String> {
    let pt = state.pt;
    let ctx = RuleCtx { root_id: Some(&entry.id), rank: entry.rank, domain: Some(&entry.domain), pos: Some(&entry.pos), diffusion_key: None };
    let missed: HashSet<&str> = variety.lag.iter().filter(|l| l.missed).map(|l| l.id.as_str()).collect();
    let mut rules: HashMap<&str, &Rule> = HashMap::new();
    for r in state.prev_rules { rules.insert(r.id.as_str(), r); }   // a later rule of the same id wins, as in a Map
    let parse = |s: &str| -> Option<Word> { parse_word(s).ok().map(|w| w.into_iter().map(ph).collect::<Vec<Ph>>()) };
    let mut f: Option<Word> = None;
    if let Some(h) = history {
        for s in &h.steps {
            if !s.applied { continue; }
            let Some(cur) = &f else {
                if missed.contains(s.rule_id.as_str()) {
                    match parse(&s.from) { Some(w) => f = Some(mark_stress(&w, pt, false)), None => break }
                }
                continue;
            };
            if missed.contains(s.rule_id.as_str()) { continue; }
            // where the colony's word is still what the mother's was, it goes the same way (repairs and all)
            let next = if word_to_ipa(cur) == s.from {
                parse(&s.to).map(|w| mark_stress(&w, pt, false))
            } else if let Some(rule) = rules.get(s.rule_id.as_str()) {
                let res = apply_rule(cur, rule, &ctx)?;
                if res.applied && !res.segments.is_empty() { Some(res.segments) } else { None }
            } else { None };
            if next.is_some() { f = next; }
        }
    }
    let mut form = mark_stress(f.as_deref().unwrap_or(&entry.form), pt, false);
    for c in &variety.innovations {
        let res = apply_rule(&form, &c.rule, &ctx)?;
        if res.applied && !res.segments.is_empty() { form = res.segments; }
    }
    let ipa = word_to_ipa(&form);
    Ok((form, ipa))
}

/// `colonialVariety(state, colony, seed)` as the JS returns it (a JSON object in its key order), and the variety
/// `colonialForm` reads. Err is what the JS throws.
pub fn colonial_variety(state: &GenState, histories: &HashMap<String, History>, colony: &Colony, seed: &str) -> Result<(Value, Variety), String> {
    let end = colony.independence.unwrap_or(f64::INFINITY);
    let mut lag = Vec::new();
    for r in state.prev_rules {
        if !(r.year > colony.from) { continue; }
        let p = if r.year < end { LAG_COLONY } else { LAG_APART };
        let missed = derive(&[seed, "colonial-lag", &r.id]).bool(p);
        lag.push(Lag { id: r.id.clone(), label: r.label.clone(), year: r.year, missed });
    }
    let innovations = dialect_changes(state, &format!("{}|colonial", seed), 2.0)?;
    let variety = Variety { lag, innovations };
    let form_of = |e: &Entry| colonial_form(e, histories.get(&e.id), &variety, state);
    let pt = state.pt;

    let by_id: HashMap<&str, &Entry> = { let mut m = HashMap::new(); for e in state.entries { m.insert(e.id.as_str(), e); } m };
    let core: Vec<&Entry> = state.entries.iter().filter(|e| e.core && live(e)).collect();
    let (mut n_core, mut changed) = (0.0, 0.0);
    for e in &core {
        n_core += 1.0;
        if form_of(e)?.1 != word_to_ipa(&mark_stress(&e.form, pt, false)) { changed += 1.0; }
    }
    let mut words: Vec<Value> = Vec::new();
    let to = |f: &Word| serde_json::to_value(f).expect("serialize");
    // the mother's word replaced since the colony was founded, kept there
    let mut kept: Vec<String> = Vec::new();
    let mut replaced: Vec<&Entry> = core.iter().copied().filter(|e| simple(e) && replaced_year(e).map_or(false, |y| y > colony.from)).collect();
    replaced.sort_by(|a, b| crate::js::ord(a.rank - b.rank));
    for e in replaced {
        if kept.len() >= KEPT_MAX || kept.contains(&e.gloss) { continue; }
        let mut old = replaced_of(e).and_then(|id| by_id.get(id).copied());
        while let Some(o) = old {
            match replaced_year(o) { Some(y) if y > colony.from => old = replaced_of(o).and_then(|id| by_id.get(id).copied()), _ => break }
        }
        let Some(old) = old.filter(|o| !o.form.is_empty()) else { continue };
        let year = replaced_year(e).unwrap();
        let p = if year < end { LAG_COLONY } else { LAG_APART };
        if !derive(&[seed, "colonial-keep", &e.id]).bool(p) { continue; }
        kept.push(e.gloss.clone());
        let (f, ipa) = form_of(old)?;
        words.push(json!({ "kind": "kept", "gloss": e.gloss, "id": old.id, "motherId": e.id, "year": year, "form": to(&f), "ipa": ipa, "motherIpa": word_to_ipa(&e.form) }));
    }
    // the words by meaning: a core word first, else the first of its own the language has
    let mut by_gloss: HashMap<&str, &Entry> = HashMap::new();
    for e in &core { by_gloss.entry(e.gloss.as_str()).or_insert(e); }
    for e in state.entries { if live(e) && simple(e) { by_gloss.entry(e.gloss.as_str()).or_insert(e); } }
    // a home word for a new land's animal or tree
    let movable: Vec<(&str, &str)> = NEW_LAND_TRANSFERS.iter().copied().filter(|(g, _)| by_gloss.contains_key(g)).collect();
    for (g, earth) in derive(&[seed, "colonial-transfer"]).sample(&movable, 2.0) {
        let e = by_gloss[g];
        let (f, ipa) = form_of(e)?;
        words.push(json!({ "kind": "transferred", "gloss": g, "id": e.id, "earth": earth, "form": to(&f), "ipa": ipa, "motherIpa": word_to_ipa(&e.form) }));
    }
    // compounds of home words for new things
    let can: Vec<(&str, &str, &str)> = NEW_LAND_COMPOUNDS.iter().copied().filter(|(m, h, _)| by_gloss.contains_key(m) && by_gloss.contains_key(h)).collect();
    for (m, h, earth) in derive(&[seed, "colonial-coin"]).sample(&can, 2.0) {
        let a = form_of(by_gloss[m])?.0;
        let b = form_of(by_gloss[h])?.0;
        let syl = syllabify(&a, pt);
        let first: Vec<Ph> = if syl.len() > 2 { syl[..2].iter().flat_map(|x| x.onset.iter().chain(&x.nucleus).chain(&x.coda).cloned()).collect() } else { a };
        let joined: Vec<Ph> = first.into_iter().chain(b).collect();
        let form = mark_stress(&repair_hiatus(&joined, Some(pt)), pt, false);
        words.push(json!({ "kind": "coined", "gloss": format!("{} {}", m, h), "parts": [by_gloss[m].id, by_gloss[h].id], "earth": earth, "form": to(&form), "ipa": word_to_ipa(&form) }));
    }
    let out = json!({
        "lag": variety.lag.iter().map(|l| json!({ "id": l.id, "label": l.label, "year": l.year, "missed": l.missed })).collect::<Vec<_>>(),
        "innovations": serde_json::to_value(&variety.innovations).expect("serialize"),
        "words": words,
        "core": n_core,
        "changed": changed,
    });
    Ok((out, variety))
}
