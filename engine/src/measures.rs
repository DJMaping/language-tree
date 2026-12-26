//! `andah-engine measures [--root DIR]`: one pass over every living language, for the maps that compare them all
//! (DJ's map ideas 9, 10 and 20 and language idea 19, 21 Dec 2026). Reads the languages, changes none.
//!
//! Writes `data/sim/measures/languages.json`:
//! - `base`: how it counts (WALS 131A's classes; "other base" is the fives of quinary digits);
//! - `colours`: how many basic colour words it has, and its Berlin and Kay stage;
//! - `bits`, `perWord`: the entropy of its syllables and the syllables of its running words, each word weighted by
//!   how common it is. Languages with more information in a syllable are spoken slower, so that all give about 39
//!   bits a second (Coupé, Oh, Dediu & Pellegrino 2019, "Different languages, similar encoding efficiency");
//! - `vowelShare`: how much of its running speech is vowels, for the climate maps (Maddieson & Coupé 2015);
//! - `kinship`, `kin`: which of Murdock's systems it sorts relatives by, and its words for them (lexicon/kinship.rs);
//!
//! `data/sim/measures/sound-changes.json`: every sound change of every language on a living one's line, for the map of one change;
//!
//! and `data/sim/measures/dead-loans.json`: for every dead language that lent words to living ones, the words.
use crate::lexicon::colour::colour_terms;
use crate::lexicon::kinship::{kin_words, system_of};
use crate::lexicon::numbase::{number_base_of, quinary_digits};
use crate::phonology::phonotactics::syllabify;
use crate::phonology::romanise::spell_entry;
use crate::project::state::hash16;
use crate::project::world::World;
use crate::types::{truthy, Entry};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

/// Words kept for one dead language in one living one, the commonest first.
const WORDS_PER_PAIR: usize = 12;
/// Languages derived in one world before it is dropped: a world keeps every state it has made, and its donors', some gigabytes a job.
const PER_JOB: usize = 12;
/// Jobs at a time: each takes some 3 to 4 GB.
const AT_ONCE: usize = 2;

fn field<'a>(l: &'a Value, k: &str) -> Option<&'a str> { l.get(k).and_then(|v| v.as_str()) }

/// The languages spoken in 1765: not ended, not diverged, and not since renamed (no stage after them).
pub fn living(langs: &[Value]) -> HashSet<String> {
    let staged: HashSet<&str> = langs.iter().filter(|l| field(l, "relation") == Some("stage")).filter_map(|l| field(l, "parentId")).collect();
    langs.iter().filter(|l| l.get("died").is_none_or(|d| d.is_null()) && !truthy(l.get("diverged")))
        .filter_map(|l| field(l, "id")).filter(|id| !staged.contains(id)).map(String::from).collect()
}

fn spoken(e: &Entry) -> bool { !e.retired() && !truthy(e.get("paradigm")) && !e.form.is_empty() }

/// The entropy (bits) of a distribution given as weights.
fn entropy(weights: impl Iterator<Item = f64>) -> f64 {
    let w: Vec<f64> = weights.filter(|x| *x > 0.0).collect();
    let n: f64 = w.iter().sum();
    if n <= 0.0 { return 0.0; }
    -w.iter().map(|x| { let p = x / n; p * p.log2() }).sum::<f64>()
}

fn round(x: f64, places: i32) -> f64 { let k = 10f64.powi(places); (x * k).round() / k }

struct Out { lang: Value, dead: Vec<(String, Value)>, changes: Vec<(String, Value)> }

fn measure(world: &World, id: &str, alive: &HashSet<String>) -> Result<Option<Out>, String> {
    let Some(st) = world.end_state(id)? else { return Ok(None) };
    let entries = st.entries();
    let pt = st.pt();
    let mut sylls: BTreeMap<String, f64> = BTreeMap::new();
    let (mut n, mut count, mut vowels, mut sounds) = (0.0, 0.0, 0.0, 0.0);
    for e in entries.iter().filter(|e| spoken(e)) {
        let w = e.zipf.unwrap_or(0.0);
        if w <= 0.0 { continue; }
        let s = syllabify(&e.form, &pt);
        n += w;
        count += w * s.len() as f64;
        for x in &s {
            let text: String = x.onset.iter().chain(&x.nucleus).chain(&x.coda).map(|p| p.ipa.as_str()).collect();
            *sylls.entry(text).or_default() += w;
        }
        for p in e.form.iter() { sounds += w; if p.is_vowel() { vowels += w; } }
    }
    let colours = colour_terms(&entries);
    let base = if quinary_digits(&entries) { "other base" } else {
        match number_base_of(&entries) { "decimal" => "decimal", "pure vigesimal" => "pure vigesimal", _ => "hybrid vigesimal-decimal" }
    };
    let (spellings, rom) = (st.spellings(), st.romanisation());
    let spell = |e: &Entry| rom.as_ref().map(|r| spell_entry(spellings.as_deref(), r, &e.id, &e.form)).unwrap_or_default();
    let mut chain: Vec<(String, f64)> = vec![];
    let mut cur = world.node(id);
    while let Some(l) = cur {
        if chain.len() > 200 { break; }
        chain.push((field(l, "id").unwrap_or_default().into(), l.get("born").and_then(|b| b.as_f64()).unwrap_or(0.0)));
        cur = field(l, "parentId").and_then(|p| world.node(p));
    }
    chain.reverse();
    // the sound changes of each language on the line, as [label, year, kind, Earth's parallel]
    let mut changes = vec![];
    for (l, _) in &chain {
        let Some(cs) = world.end_state(l)?.and_then(|s| s.change_set()) else { continue };
        let rules: Vec<Value> = cs.get("rules").and_then(|r| r.as_array()).into_iter().flatten().map(|r| json!([r["label"], r["year"], r["category"], r["analogue"]])).collect();
        changes.push((l.clone(), Value::Array(rules)));
    }
    let key = world.family_of_lang(id).map(|f| f.0).unwrap_or_default();
    let seed = world.configs.get(&key).and_then(|c| c.get("seed")).and_then(|s| s.as_str()).unwrap_or(&key).to_string();
    let present = world.doc["config"]["presentYear"].as_f64().unwrap_or(1765.0);
    let kin = system_of(&seed, &chain, present, &entries);
    let owner_first = st.jv("syntax").and_then(|s| s.get("genitive")).and_then(|g| g.as_str()) == Some("GenN");
    let lang = json!({
        "base": base, "colours": colours.terms.len(), "colourStage": colours.stage, "colourTerms": colours.terms,
        "bits": round(entropy(sylls.values().copied()), 3), "perWord": round(count / n.max(1e-12), 3), "vowelShare": round(vowels / f64::max(sounds, 1e-12), 3),
        "kinship": kin, "kin": kin_words(kin, &entries, owner_first, &spell),
    });

    // The words it has from languages now dead, but not from its own ancestors (its learned words).
    let mut line = HashSet::new();
    let mut cur = world.node(id);
    while let Some(l) = cur { if !line.insert(field(l, "id").unwrap_or_default().to_string()) { break; } cur = field(l, "parentId").and_then(|p| world.node(p)); }
    let mut by: BTreeMap<String, Vec<&Entry>> = BTreeMap::new();
    for e in entries.iter().filter(|e| spoken(e) && e.derived_from.is_none()) {
        let Some(from) = e.loan().and_then(|l| l.get("from")).and_then(|v| v.as_str()) else { continue };
        if !alive.contains(from) && !line.contains(from) { by.entry(from.to_string()).or_default().push(e); }
    }
    let dead = by.into_iter().map(|(from, mut es)| {
        es.sort_by(|a, b| a.rank.total_cmp(&b.rank).then_with(|| a.id.cmp(&b.id)));
        let mut seen = HashSet::new();
        es.retain(|e| seen.insert(e.gloss.clone()));
        let words: Vec<Value> = es.iter().take(WORDS_PER_PAIR).map(|e| {
            let l = e.loan().unwrap();
            json!([e.gloss, spell(e), e.ipa, l.get("donorForm").cloned().unwrap_or(Value::Null), l.get("year").cloned().unwrap_or(Value::Null)])
        }).collect();
        (from, json!({"to": id, "n": es.len(), "words": words}))
    }).collect();
    Ok(Some(Out { lang, dead, changes }))
}

pub fn run(root: &Path) -> Result<(), String> {
    let doc: Value = serde_json::from_str(&std::fs::read_to_string(root.join("data/languages.json")).map_err(|e| format!("data/languages.json: {e}"))?).map_err(|e| e.to_string())?;
    let alive = living(doc["languages"].as_array().ok_or("languages.json has no languages")?);
    // One world per thread (a world is not shared between threads), a family to a job, the largest first.
    let jobs: Vec<Vec<String>> = {
        let w = World::load(root);
        let mut fam: HashMap<String, Vec<String>> = HashMap::new();
        for id in &alive { if let Some((key, _)) = w.family_of_lang(id) { fam.entry(key).or_default().push(id.clone()); } }
        // sisters side by side, so that a job's languages share their ancestors
        let path = |id: &String| { let mut p = vec![id.clone()]; let mut c = w.node(id); while let Some(x) = c.and_then(|l| field(l, "parentId")) { if p.iter().any(|y| y == x) { break; } p.push(x.into()); c = w.node(x); } p.reverse(); p };
        let mut v: Vec<Vec<String>> = fam.into_values().map(|mut x| { x.sort_by_key(path); x }).collect();
        v.sort_by(|a, b| b.len().cmp(&a.len()).then_with(|| a.cmp(b)));
        v.into_iter().flat_map(|f| f.chunks(PER_JOB).map(|c| c.to_vec()).collect::<Vec<_>>()).collect()
    };
    // A world never gives all its memory back, so each job is a process of its own. What a job found is kept until
    // the whole pass is done: a pass that was stopped goes on from there.
    let parts = root.join("data/cache/measures");
    std::fs::create_dir_all(&parts).map_err(|e| e.to_string())?;
    let stamp = hash16(&doc.to_string()).0;
    let part = |job: &[String]| parts.join(format!("{}.json", hash16(&format!("{stamp}{}", job.join(","))).0));
    let next = AtomicUsize::new(0);
    let failed: Mutex<Vec<String>> = Default::default();
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(2, |n| n.get()).min(AT_ONCE) {
            s.spawn(|| loop {
                let k = next.fetch_add(1, Ordering::Relaxed);
                let Some(job) = jobs.get(k) else { break };
                let out = part(job);
                if !out.exists() {
                    let r = std::process::Command::new(&exe).arg("measures").arg("--root").arg(root).arg("--job").arg(job.join(",")).arg("--out").arg(&out).status();
                    if !r.as_ref().is_ok_and(|x| x.success()) { failed.lock().unwrap().push(format!("{}: {r:?}", job.join(", "))); }
                }
                eprintln!("  {}/{}: {} languages", k + 1, jobs.len(), job.len());
            });
        }
    });
    let failed = failed.into_inner().unwrap();
    if !failed.is_empty() { return Err(format!("{} jobs failed (run again to go on from here):\n{}", failed.len(), failed.join("\n"))); }
    let (mut langs, mut dead, mut changes) = (BTreeMap::<String, Value>::new(), BTreeMap::<String, Vec<Value>>::new(), BTreeMap::<String, Value>::new());
    for job in &jobs {
        let v: Value = std::fs::read_to_string(part(job)).map_err(|e| e.to_string()).and_then(|t| serde_json::from_str(&t).map_err(|e| e.to_string()))?;
        let all = |k: &str| v[k].as_object().cloned().unwrap_or_default();
        langs.extend(all("languages"));
        changes.extend(all("changes"));
        for (from, list) in all("dead") { dead.entry(from).or_default().extend(list.as_array().cloned().unwrap_or_default()); }
    }
    for v in dead.values_mut() { v.sort_by(|a, b| b["n"].as_u64().cmp(&a["n"].as_u64()).then_with(|| a["to"].as_str().cmp(&b["to"].as_str()))); }
    let dir = root.join("data/sim/measures");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    write(&dir.join("languages.json"), "One pass over every living language (andah-engine measures; engine/src/measures.rs says what each number is).", "languages", langs.into_iter().collect())?;
    write_changes(&dir.join("sound-changes.json"), changes)?;
    write(&dir.join("dead-loans.json"), "Words living languages took from languages now dead (andah-engine measures): each word is [meaning, spelling, IPA, the form it was borrowed from, year].", "from",
        dead.into_iter().map(|(k, v)| (k, Value::Array(v))).collect())?;
    std::fs::remove_dir_all(&parts).map_err(|e| e.to_string())
}

/// One job, in a process of its own: measures these languages and writes what it found to `out`.
pub fn run_job(root: &Path, ids: &[String], out: &Path) -> Result<(), String> {
    let world = World::load(root);
    let alive = living(world.doc["languages"].as_array().ok_or("languages.json has no languages")?);
    let (mut langs, mut dead, mut changes) = (Map::new(), BTreeMap::<String, Vec<Value>>::new(), Map::new());
    for id in ids {
        let Some(o) = measure(&world, id, &alive).map_err(|e| format!("{id}: {e}"))? else { continue };
        langs.insert(id.clone(), o.lang);
        changes.extend(o.changes);
        for (from, v) in o.dead { dead.entry(from).or_default().push(v); }
    }
    let tmp = out.with_extension("tmp");
    std::fs::write(&tmp, json!({"languages": langs, "changes": changes, "dead": dead}).to_string()).and_then(|_| std::fs::rename(&tmp, out)).map_err(|e| format!("{}: {e}", out.display()))
}

/// The changes by name, commonest first, and each language's as [which, year].
fn write_changes(path: &PathBuf, by: BTreeMap<String, Value>) -> Result<(), String> {
    let mut kinds: BTreeMap<String, (usize, Value, Value)> = BTreeMap::new();
    for r in by.values().flat_map(|v| v.as_array().into_iter().flatten()) {
        let k = kinds.entry(r[0].as_str().unwrap_or_default().into()).or_insert((0, r[2].clone(), r[3].clone()));
        k.0 += 1;
    }
    let mut order: Vec<_> = kinds.into_iter().collect();
    order.sort_by(|a, b| b.1.0.cmp(&a.1.0).then_with(|| a.0.cmp(&b.0)));
    let at: HashMap<&str, usize> = order.iter().enumerate().map(|(i, k)| (k.0.as_str(), i)).collect();
    let rows: Map<String, Value> = by.iter().map(|(id, v)| (id.clone(), Value::Array(v.as_array().into_iter().flatten().map(|r| json!([at[r[0].as_str().unwrap_or_default()], r[1]])).collect()))).collect();
    let names: Vec<Value> = order.iter().map(|(label, (n, kind, earth))| json!([label, kind, n, earth])).collect();
    write(path, &format!("The sound changes of every language on a living one's line (andah-engine measures): each language's own, as [index into changes, year]. A language also has its ancestors'. changes: {}", names.len()), "languages", rows)?;
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    std::fs::write(path, text.replacen("\"languages\": {", &format!("\"changes\": {},\n\"languages\": {{", Value::Array(names)), 1)).map_err(|e| e.to_string())
}

/// One line per key, written whole or not at all.
fn write(path: &PathBuf, readme: &str, name: &str, rows: Map<String, Value>) -> Result<(), String> {
    let body: Vec<String> = rows.iter().map(|(k, v)| format!("{}: {}", json!(k), v)).collect();
    let text = format!("{{\"_readme\": {},\n\"{}\": {{\n{}\n}}}}\n", json!(readme), name, body.join(",\n"));
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, text).and_then(|_| std::fs::rename(&tmp, path)).map_err(|e| format!("{}: {e}", path.display()))?;
    println!("wrote {} ({} rows)", path.display(), rows.len());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_renamed_or_diverged_language_is_not_living() {
        let l = vec![json!({"id": "proto", "diverged": true}), json!({"id": "old", "parentId": "proto", "relation": "branch"}), json!({"id": "new", "parentId": "old", "relation": "stage"}),
            json!({"id": "gone", "parentId": "proto", "relation": "branch", "died": 300})];
        assert_eq!(living(&l), HashSet::from(["new".to_string()]));
    }
    #[test]
    fn entropy_of_even_and_certain_choices() {
        assert_eq!(entropy([1.0, 1.0, 1.0, 1.0].into_iter()), 2.0);
        assert_eq!(entropy([3.0].into_iter()), 0.0);
    }
}
