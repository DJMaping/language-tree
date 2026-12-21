//! js/engine/lexicon/replacement.js: lexical replacement (which core meanings get a new word, and from where:
//! a loan, a derivative, a fresh diminutive, a semantic neighbour, a taboo circumlocution, a compound), applied as
//! dated events. Events are JSON objects, as the JS writes them and as other planners (colour, numbase, colexify,
//! therapy) add theirs.
use crate::features::{parse_word, word_to_ipa};
use crate::js::{self, JsStr};
use crate::jsmath;
use crate::lexicon::roots::class_of;
use crate::lexicon::semantics::shifts_into;
use crate::morphology::paradigm::is_irregular_class;
use crate::phonology::phonotactics::{repair_hiatus, syllabify, PtView};
use crate::rng::{zipf_weight, Rng};
use crate::types::{truthy, Entry, Ph};
use crate::fx::{IndexMap, IndexSet};
use serde_json::{json, Map, Value};
use crate::fx::HashMap;
use std::sync::Arc;

const CLOSED_CLASS: [&str; 9] = ["num", "pron", "dem", "interrog", "quant", "neg", "conj", "part", "adp"];
const TABOO_PRONE: [&str; 15] = ["bear", "wolf", "snake", "die", "kill", "blood", "corpse", "sickness", "left (side)", "god", "spirit", "curse", "moon", "fire", "fear"];
const REPLACEMENT_RATE: f64 = 0.38;
/// How fast each closed class goes against an open-class word of the same frequency (Pagel, Atkinson & Meade 2007).
const CLASS_RATE: [(&str, f64); 9] = [("num", 0.5), ("pron", 0.5), ("dem", 0.5), ("interrog", 0.5), ("neg", 0.5), ("quant", 0.8), ("part", 1.0), ("adp", 1.2), ("conj", 1.2)];
fn class_rate(pos: &str) -> f64 { CLASS_RATE.iter().find(|(k, _)| *k == pos).map_or(0.5, |x| x.1) }
/// The roads a closed-class word is renewed by besides a loan: a content word takes on the job (Heine & Kuteva 2002).
const RENEWAL_SOURCES: &[(&str, &[(&str, &str)])] = &[
    ("in", &[("belly", "BELLY > in (Heine & Kuteva 2002): Chalcatongo Mixtec \"belly\" is \"in, under\"; Hungarian -ban \"in\" < bél \"gut\"")]),
    ("with", &[("take", "TAKE > instrumental \"with\" (Heine & Kuteva 2002): Yoruba fi, Akan de \"take\" also mean \"with\"; Mandarin 拿 ná \"take\" is \"with (a tool)\"")]),
    ("and", &[("with", "COMITATIVE > \"and\" (Heine & Kuteva 2002): Swahili na and Mandarin 跟 gēn, 和 hé are both \"with\" and \"and\"")]),
    ("behind", &[("back", "BACK > behind (Heine & Kuteva 2002): Hausa bāya \"back\" is also \"behind\"; English \"back of\"")]),
    ("before", &[("face", "FACE > in front of (Heine & Kuteva 2002): Hebrew lifnei \"before\" < panim \"face\"; Mixtec \"face\" is \"in front of\"")]),
    ("above", &[("head", "HEAD > on, above (Heine & Kuteva 2002): Mixtec \"head\" is \"on top of\"; Ewe ta \"head\" is \"on\""), ("top", "TOP > above: English atop")]),
    ("between", &[("middle", "MIDDLE > between: English amid < Old English on middan \"in the middle\"; German inmitten")]),
    ("from", &[("leave", "LEAVE > from (Heine & Kuteva 2002): Mandarin 離 lí \"leave\" is \"(away) from\"")]),
    ("I", &[("servant", "SERVANT > \"I\" (Heine & Kuteva 2002): Malay saya < sahaya \"servant\", Vietnamese tôi \"servant, subject\", Japanese boku \"manservant\""), ("slave", "SLAVE > \"I\": Classical Chinese 僕 pú \"servant\", Thai kha \"slave\" in khâaphacâw")]),
    ("he", &[("that", "DEMONSTRATIVE > third person (Heine & Kuteva 2002): Latin ille \"that\" gave French il, Italian egli")]),
    ("they", &[("that", "DEMONSTRATIVE > third person: Latin illi \"those\" gave French ils, Italian loro < illorum")]),
    ("someone", &[("man (human)", "PERSON > \"someone, one\" (Heine & Kuteva 2002): French on < homo \"man\", German man"), ("people", "PEOPLE > \"someone\": Swahili watu \"people\" for \"they, one\"")]),
    ("self", &[("head", "HEAD > reflexive (Heine & Kuteva 2002): Basque bere burua \"his head\" is \"himself\"; Fula hoore")]),
    ("all", &[("whole", "WHOLE > all: Latin totus \"whole\" displaced omnis \"all\" (French tout, Italian tutto, Spanish todo)")]),
];
/// REINFORCEMENT: a closed-class word strengthened with a word beside it until the pair is one word.
const REINFORCERS: &[(&str, &str)] = &[("this", "here"), ("that", "there"), ("we", "other"), ("you (pl)", "other"), ("where", "from")];
const TABOO_RATE: f64 = 2.0;
const KINSHIP_RATE: f64 = 0.5;
const LOAN_PULL: f64 = 3.0;
const LOAN_TAKE: f64 = 0.6;
pub const CORE_LOAN_CEILING: f64 = 0.2;
const FRESH_AFFIXES: [&str; 4] = ["DIM", "AUG", "INTENS", "ADJDIM"];
const SAME_MEANING_AFFIXES: [&str; 5] = ["DIM", "AUG", "COLL", "INTENS", "ADJDIM"];

fn closed(pos: &str) -> bool { CLOSED_CLASS.contains(&pos) }
fn paradigm(e: &Entry) -> bool { truthy(e.get("paradigm")) }
fn wider(e: &Entry) -> bool { truthy(e.get("wider")) }

/// `regularClass(e)`: a word's class for a new word built on it, never another word's own paradigm.
fn regular_class(e: &Entry) -> Option<Option<String>> {
    match &e.class {
        Some(Some(c)) if !c.is_empty() && is_irregular_class(c) => match e.get("baseClass").filter(|b| !b.is_null()) {
            Some(b) => Some(Some(b.js_str())),
            None => Some(class_of(&e.form, &e.pos)),
        },
        other => other.clone(),
    }
}

/// `replacementCount(coreCount, years, rate)`.
pub fn replacement_count(core_count: f64, years: f64, rate: f64) -> f64 {
    jsmath::max(0.0, jsmath::round(core_count * REPLACEMENT_RATE * (years / 1000.0) * rate))
}

/// One living affix's shape: `{key, position, morph, n}`.
#[derive(Clone, Debug)]
pub struct Shape { pub key: String, pub position: &'static str, pub morph: Vec<Ph>, pub n: f64 }
impl Shape {
    pub fn to_value(&self) -> Value { json!({"key": self.key, "position": self.position, "morph": serde_json::to_value(&self.morph).unwrap(), "n": self.n}) }
}

/// `affixShapes(entries)`: affix key -> its commonest shape now (seen at least twice).
pub fn affix_shapes(entries: &[&Entry]) -> IndexMap<String, Shape> {
    let mut by_id: HashMap<&str, &Entry> = HashMap::default();
    for e in entries { by_id.insert(e.id.as_str(), e); }
    let mut tally: IndexMap<String, Shape> = IndexMap::default();
    for d in entries {
        let Some(df) = &d.derived_from else { continue };
        let key = df.affix.as_str();
        if !FRESH_AFFIXES.contains(&key) || d.retired() || wider(d) { continue; }
        let Some(base) = by_id.get(df.base.as_str()) else { continue };
        let (bl, dl) = (base.form.len(), d.form.len());
        if bl >= dl { continue; }
        let same = |a: &[Ph], b: &[Ph]| a.len() == b.len() && a.iter().zip(b.iter()).all(|(x, y)| x.ipa == y.ipa);
        let (position, morph): (&'static str, Vec<Ph>) = if same(&d.form[..bl], &base.form) { ("suffix", d.form[bl..].to_vec()) }
            else if same(&d.form[dl - bl..], &base.form) { ("prefix", d.form[..dl - bl].to_vec()) }
            else { continue };
        if morph.is_empty() || !morph.iter().any(|x| x.kind == crate::types::PhType::V) { continue; }
        let k = format!("{}|{}|{}", key, position, word_to_ipa(&morph));
        tally.entry(k).or_insert_with(|| Shape { key: key.to_string(), position, morph, n: 0.0 }).n += 1.0;
    }
    let mut all: Vec<&Shape> = tally.values().collect();
    all.sort_by(|a, b| js::ord(b.n - a.n));
    let mut out: IndexMap<String, Shape> = IndexMap::default();
    for t in all { if t.n >= 2.0 && !out.contains_key(&t.key) { out.insert(t.key.clone(), t.clone()); } }
    out
}

fn note_of(strategy: &str) -> Option<&'static str> {
    Some(match strategy {
        "fresh" => "a diminutive coined from the word displaced it — Latin auris \"ear\" by auricula \"little ear\", sol \"sun\" by soliculum (French oreille, soleil)",
        "compound" => "a transparent compound displaced the simplex — Mandarin 目 mù \"eye\" gave way to 眼睛 yǎnjīng; German builds Handschuh rather than borrowing a word for glove",
        "derivative" => "a derived form displaced its own base — Latin auris \"ear\" gave way to auricula \"little ear\" (French oreille)",
        "loan" => "a borrowed word displaced the native one — Old English niman \"take\" gave way to Norse taka",
        "neighbour" => "a semantic neighbour broadened into the slot — Latin caput \"head\" gave way to testa \"pot\" (French tête)",
        "grammaticalised" => "a content word took on the job beside its own meaning — Latin ille \"that\" became French il \"he\"; Malay sahaya \"servant\" became saya \"I\"",
        "reinforced" => "the word was strengthened with another until the pair was one word — Latin ecce ille \"behold that\" gave Old French cil; Spanish nos otros \"we others\" became nosotros \"we\"",
        "taboo" => "the word was avoided and a circumlocution took over — PIE \"bear\" became \"the brown one\" in Germanic, \"honey-eater\" in Slavic",
        _ => return None,
    })
}

/// planReplacements' options (`to` None is `to ?? from`).
#[derive(Clone, Debug)]
pub struct PlanOpts { pub from: f64, pub to: Option<f64>, pub rate: f64, pub count: Option<f64> }

/// `e.sameWordAs ?? e.id`, as a JS value.
fn word_of(e: &Entry) -> Value { e.get("sameWordAs").filter(|v| !v.is_null()).cloned().unwrap_or_else(|| json!(e.id)) }

/// `planReplacements(parentState, rng, {from, to, rate, count})`: dated events.
pub fn plan_replacements(entries: &[Entry], rng: &mut Rng, o: &PlanOpts) -> Vec<Value> {
    let live: Vec<&Entry> = entries.iter().filter(|e| !e.retired() && !paradigm(e)).collect();
    let core: Vec<&Entry> = live.iter().copied().filter(|e| e.core).collect();
    if core.is_empty() { return vec![]; }
    let mut by_gloss: HashMap<&str, &Entry> = HashMap::default();
    for e in &live { by_gloss.entry(e.gloss.as_str()).or_insert(e); }
    let mut form_words: HashMap<&str, IndexSet<String>> = HashMap::default();
    for e in &live { form_words.entry(e.ipa.as_str()).or_default().insert(js::stringify(&word_of(e))); }
    let ambiguity_of = |e: &Entry| -> f64 { jsmath::max(0.0, form_words.get(e.ipa.as_str()).map_or(1.0, |s| if s.is_empty() { 1.0 } else { s.len() as f64 }) - 1.0) };
    let mut derivatives_of: HashMap<&str, Vec<&Entry>> = HashMap::default();
    for e in &live { if let Some(df) = &e.derived_from { derivatives_of.entry(df.base.as_str()).or_default().push(e); } }
    let loans: Vec<&Entry> = live.iter().copied().filter(|e| truthy(e.get("loan")) && !e.core && !truthy(e.get("replaced"))).collect();
    let borrowed_for: IndexSet<String> = loans.iter().map(|e| format!("{}|{}", e.gloss, e.pos)).collect();
    let shared_words: Vec<Value> = live.iter().filter(|e| truthy(e.get("sameWordAs"))).map(|e| e.get("sameWordAs").unwrap().clone()).collect();
    let shared = |id: &str| shared_words.iter().any(|v| v.as_str() == Some(id));
    let core_now: Vec<&Entry> = live.iter().copied().filter(|e| e.core && !paradigm(e) && !truthy(e.get("sameWordAs"))).collect();
    let loaned = core_now.iter().filter(|e| truthy(e.get("loan"))).count() as f64;
    let room = jsmath::max(0.0, 1.0 - (if !core_now.is_empty() { loaned / core_now.len() as f64 } else { 0.0 }) / CORE_LOAN_CEILING);
    let shapes = affix_shapes(&live);
    let mut events: Vec<Value> = vec![];
    let mut used: IndexSet<String> = IndexSet::default();
    let span = jsmath::max(1.0, o.to.unwrap_or(o.from) - o.from);

    let hazard = |e: &Entry| -> f64 {
        let mut h = REPLACEMENT_RATE * jsmath::max(0.15, 1.0 - zipf_weight(e.rank, 1.0, 2.7) * 2.2);
        if closed(&e.pos) { h *= class_rate(&e.pos); }
        if TABOO_PRONE.contains(&e.gloss.as_str()) { h *= TABOO_RATE; }
        if e.domain == "kinship" && e.pos == "n" { h *= KINSHIP_RATE; }
        if borrowed_for.contains(&format!("{}|{}", e.gloss, e.pos)) && !truthy(e.get("sameWordAs")) && !shared(&e.id) { h *= 1.0 + (LOAN_PULL - 1.0) * room; }
        h * (1.0 + 0.55 * jsmath::min(4.0, ambiguity_of(e)))
    };
    let queue: Vec<&Entry> = match o.count {
        Some(count) => {
            let mut queue = vec![];
            let mut pool: Vec<&Entry> = core.clone();
            while (queue.len() as f64) < count && !pool.is_empty() {
                let Some(t) = rng.pick_weighted_index(pool.len(), |i| hazard(pool[i])) else { break };
                queue.push(pool[t]);
                pool.remove(t);
            }
            queue
        }
        None => core.iter().copied().filter(|e| rng.bool(1.0 - jsmath::exp(-hazard(e) * (span / 1000.0) * o.rate))).collect(),
    };
    let n = queue.len() as f64;
    if n <= 0.0 { return vec![]; }

    for target in queue {
        if used.contains(&target.id) { continue; }
        let derivs: Vec<&Entry> = derivatives_of.get(target.id.as_str()).map(|v| v.iter().copied().filter(|d| !used.contains(&d.id) && !d.core && d.pos == target.pos
            && d.derived_from.as_ref().map_or(false, |df| SAME_MEANING_AFFIXES.contains(&df.affix.as_str()))).collect()).unwrap_or_default();
        let into = shifts_into(&target.gloss);
        let neighbours: Vec<(crate::lexicon::semantics::Path, &Entry)> = if closed(&target.pos) { vec![] } else {
            into.iter().filter_map(|p| by_gloss.get(p.from).map(|e| (*p, *e)))
                .filter(|(_, e)| e.id != target.id && !used.contains(&e.id) && !e.core && !closed(&e.pos) && e.pos == target.pos).collect()
        };
        let paths: IndexSet<&str> = into.iter().map(|p| p.from).collect();
        let available_loans: Vec<&Entry> = if !rng.bool(room) { vec![] } else {
            loans.iter().copied().filter(|e| !used.contains(&e.id) && e.pos == target.pos && (e.gloss == target.gloss || paths.contains(e.gloss.as_str()))).collect()
        };
        let components_of = |id: &str| -> Vec<String> { id.split(|c| c == ':' || c == '+').filter(|x| !x.is_empty() && *x != "cmp").map(|x| x.to_string()).collect() };
        let target_parts: IndexSet<String> = components_of(&target.id).into_iter().collect();
        let disjoint = |e: &Entry| !components_of(&e.id).iter().any(|x| target_parts.contains(x));
        let amb = ambiguity_of(target);
        let rank = target.rank;
        let base_budget = if rank < 100.0 { 2.0 } else if rank < 300.0 { 3.0 } else { 4.0 };
        let max_compound_syllables = base_budget + if amb >= 8.0 { 2.0 } else if amb >= 3.0 { 1.0 } else { 0.0 };
        let reinforceable = !closed(&target.pos) || amb >= 1.0;
        let partners: Vec<&Entry> = if !reinforceable { vec![] } else {
            live.iter().copied().filter(|e| e.id != target.id && e.pos == target.pos && e.derived_from.is_none() && !e.retired() && disjoint(e)
                && (e.syllables.unwrap_or(1.0) + target.syllables.unwrap_or(1.0)) <= max_compound_syllables
                && (e.domain == target.domain || into.iter().any(|p| p.from == e.gloss))).collect()
        };
        // a closed-class word's own roads (RENEWAL_SOURCES, REINFORCERS): the first the language has, no draw
        let renewal: Option<(&str, &str, &Entry)> = if !closed(&target.pos) { None } else {
            RENEWAL_SOURCES.iter().find(|(g, _)| *g == target.gloss).map_or(&[][..], |x| x.1).iter()
                .filter_map(|(f, a)| by_gloss.get(f).map(|e| (*f, *a, *e)))
                .find(|(_, _, e)| e.id != target.id && !used.contains(&e.id) && !truthy(e.get("sameWordAs")) && !paradigm(e)
                    && e.ipa != target.ipa && target.get("sameWordAs").and_then(|v| v.as_str()) != Some(e.id.as_str()))
        };
        let reinforcer: Option<&Entry> = if closed(&target.pos) { REINFORCERS.iter().find(|(g, _)| *g == target.gloss).and_then(|(_, w)| by_gloss.get(w).copied()) } else { None };
        let reinforce_with: Option<&Entry> = reinforcer.filter(|r| r.id != target.id && !used.contains(&r.id) && disjoint(r)
            && (r.syllables.unwrap_or(1.0) + target.syllables.unwrap_or(1.0)) <= max_compound_syllables + 1.0);
        let mut strategy: Option<&str> = None;
        let mut source: Option<&Entry> = None;
        let mut path: Option<crate::lexicon::semantics::Path> = None;
        let mut partner: Option<&Entry> = None;
        let roll = rng.next();
        let p_derivative = 0.34 + 0.62 * (1.0 - jsmath::exp(-amb / 6.0));
        let fresh: Option<&Shape> = if derivs.is_empty() && !target.derived_from.as_ref().map_or(false, |df| FRESH_AFFIXES.contains(&df.affix.as_str())) {
            match target.pos.as_str() {
                "n" => { let k = if rng.bool(0.85) { "DIM" } else { "AUG" }; shapes.get(k).or_else(|| shapes.get("DIM")) }
                "v" => shapes.get("INTENS"),
                "adj" => shapes.get("ADJDIM"),
                _ => None,
            }
        } else { None };
        let own_loans: Vec<&Entry> = if truthy(target.get("sameWordAs")) || shared(&target.id) { vec![] } else { available_loans.iter().copied().filter(|e| e.gloss == target.gloss).collect() };
        if !own_loans.is_empty() && roll < LOAN_TAKE { strategy = Some("loan"); source = rng.pick(&own_loans).copied(); }
        else if !derivs.is_empty() && roll < p_derivative { strategy = Some("derivative"); source = rng.pick(&derivs).copied(); }
        else if fresh.is_some() && roll < p_derivative * 0.5 { strategy = Some("fresh"); }
        else if !available_loans.is_empty() && roll < p_derivative + 0.21 { strategy = Some("loan"); source = rng.pick(&available_loans).copied(); }
        else if let Some((f, a, e)) = renewal {
            strategy = Some("neighbour"); source = Some(e);
            path = Some(crate::lexicon::semantics::Path { from: f, to: "", kind: "grammaticalisation", attested: a });
        } else if let Some(rw) = reinforce_with { strategy = Some("compound"); partner = Some(rw); }
        else if TABOO_PRONE.contains(&target.gloss.as_str()) && !derivs.is_empty() { strategy = Some("taboo"); source = rng.pick(&derivs).copied(); }
        else if !neighbours.is_empty() {
            let (p, e) = *rng.pick(&neighbours).unwrap();
            strategy = Some("neighbour"); source = Some(e); path = Some(p);
        } else if !derivs.is_empty() { strategy = Some("derivative"); source = rng.pick(&derivs).copied(); }
        else if fresh.is_some() && rng.bool(0.6) { strategy = Some("fresh"); }
        else if !partners.is_empty() {
            strategy = Some("compound");
            partner = rng.pick_weighted(&partners, |e| zipf_weight(e.rank, 1.0, 2.7)).copied();
        }
        if source.is_none() && partner.is_none() && strategy != Some("fresh") { continue; }
        used.insert(target.id.clone());
        if let Some(s) = source { used.insert(s.id.clone()); }
        let mut ev = Map::new();
        ev.insert("year".into(), json!(jsmath::round(o.from + ((events.len() as f64 + 0.5) / n) * span)));
        ev.insert("meaning".into(), json!(target.gloss));
        ev.insert("from".into(), json!(target.id));
        ev.insert("to".into(), source.map_or(Value::Null, |s| json!(s.id)));
        ev.insert("compound".into(), partner.map_or(Value::Null, |p| json!({"head": target.id, "modifier": p.id})));
        ev.insert("fresh".into(), if strategy == Some("fresh") { let f = fresh.unwrap(); json!({"affix": f.key, "position": f.position, "morph": word_to_ipa(&f.morph)}) } else { Value::Null });
        ev.insert("strategy".into(), strategy.map_or(Value::Null, |s| json!(s)));
        ev.insert("shift".into(), path.map_or(Value::Null, |p| json!({"type": p.kind, "from": p.from, "attested": p.attested})));
        // a content word that took on a closed-class job keeps its own meaning beside it, as a word of the new class
        let gram = path.is_some_and(|p| p.kind == "grammaticalisation");
        if gram { ev.insert("grammatical".into(), json!({"pos": target.pos, "domain": target.domain})); }
        let a = ambiguity_of(target);
        if a != 0.0 && !a.is_nan() { ev.insert("ambiguity".into(), json!(a)); }
        let reinforced = partner.is_some() && match (partner, reinforce_with) { (Some(p), Some(r)) => std::ptr::eq(p, r), _ => false };
        let note = if gram { note_of("grammaticalised") } else if reinforced { note_of("reinforced") } else { strategy.and_then(note_of) };
        if let Some(note) = note { ev.insert("note".into(), json!(note)); }
        events.push(Value::Object(ev));
    }
    events
}

/// A key new to an entry that keeps its own key order goes after every key it has, as a JS spread puts it.
fn append_key(e: &mut Entry, k: &str) {
    let Some(o) = &e.key_order.0 else { return };
    if o.iter().any(|x| x == k) { return; }
    let mut v: Vec<String> = o.to_vec();
    for rk in e.rest.keys() { if !v.contains(rk) { v.push(rk.clone()); } }
    v.push(k.to_string());
    e.key_order = crate::js::KeyOrder(Some(v.into()));
}

fn s_of(v: Option<&Value>) -> String { v.map_or("undefined".to_string(), |x| x.js_str()) }
/// A key the JS sets to `undefined`: it keeps its place in the object (a later value lands there) but is not
/// written. Held as this marker while applyReplacements runs, and dropped before it returns.
const UNDEF: &str = "\u{0}undefined\u{0}";
fn undef() -> Value { json!(UNDEF) }
fn is_undef(v: &Value) -> bool { v.as_str() == Some(UNDEF) }
fn put(e: &mut Entry, k: &str, v: Option<Value>) { e.rest.insert(k.into(), v.unwrap_or_else(undef)); }
/// A value read from an entry, the marker read as absent.
fn def(v: Option<&Value>) -> Option<&Value> { v.filter(|x| !is_undef(x)) }

/// `applyReplacements(entries, events, phonotactics)`. Err: the message the JS throws (a fresh affix's morph that
/// does not parse).
pub fn apply_replacements(entries: &[Entry], events: &[Value], pt: Option<&PtView>) -> Result<Vec<Entry>, String> {
    if events.is_empty() { return Ok(entries.to_vec()); }
    let mut out: Vec<Entry> = entries.to_vec();
    // `byId`: id -> the index of the object it holds in `out` (last wins, as the Map is built)
    let mut by_id: HashMap<String, usize> = HashMap::default();
    for (i, e) in entries.iter().enumerate() { by_id.insert(e.id.clone(), i); }
    let key = |v: Option<&Value>| -> Option<String> { v.and_then(|x| x.as_str()).map(|s| s.to_string()) };
    for ev in events {
        let from_i: Option<usize> = key(ev.get("from")).and_then(|k| by_id.get(&k).copied());
        let strategy = ev.get("strategy").and_then(|s| s.as_str());
        let meaning = s_of(ev.get("meaning"));
        let year = ev.get("year").cloned();
        let with_year = |mut m: Map<String, Value>| { if let Some(y) = &year { m.insert("year".into(), y.clone()); } m };
        let retire = |out: &mut Vec<Entry>, i: usize, replaced_by: &str| {
            let mut e = out[i].clone();
            e.gloss = format!("{} (archaic)", meaning);
            e.rest.insert("retired".into(), json!(true));
            put(&mut e, "retiredGloss", ev.get("meaning").cloned());
            e.rest.insert("replacedBy".into(), json!(replaced_by));
            e.rank = jsmath::max(e.rank, 400.0);
            out[i] = e;
        };
        if strategy == Some("compound") && truthy(ev.get("compound")) {
            let c = &ev["compound"];
            let head_i = key(c.get("head")).and_then(|k| by_id.get(&k).copied());
            let mod_i = key(c.get("modifier")).and_then(|k| by_id.get(&k).copied());
            let (Some(hi), Some(mi), Some(fi)) = (head_i, mod_i, from_i) else { continue };
            let (head, modifier) = (out[hi].clone(), out[mi].clone());
            let mut joined: Vec<Ph> = modifier.form.clone();
            joined.extend(head.form.iter().cloned());
            let form = match pt { Some(p) => repair_hiatus(&joined, Some(p)), None => joined };
            let mut made = Entry::new(crate::types::EntryData {
                id: format!("cmp:{}+{}", s_of(c.get("modifier")), s_of(c.get("head"))),
                ipa: word_to_ipa(&form), gloss: meaning.clone(), pos: head.pos.clone(), domain: head.domain.clone(), core: true, rank: head.rank, zipf: Some(0.0),
                class: regular_class(&head), syllables: Some(match pt { Some(p) => syllabify(&form, p).len() as f64, None => head.syllables.unwrap_or(1.0) }),
                shape: None, stress_index: None, irregular: false, derived_from: None, rest: Default::default(), key_order: Default::default(), form,
            });
            made.rest.insert("compoundOf".into(), Value::Object(with_year(json_map(&[("head", c.get("head").cloned()), ("headGloss", Some(json!(head.gloss))), ("modifier", c.get("modifier").cloned()), ("modifierGloss", Some(json!(modifier.gloss)))]))));
            made.rest.insert("replaced".into(), Value::Object(with_year(json_map(&[("of", ev.get("from").cloned()), ("strategy", Some(json!("compound")))]))));
            let from_wider = wider(&out[fi]);
            let from_core = out[fi].core;
            retire(&mut out, fi, &made.id);
            by_id.insert(key(ev.get("from")).unwrap(), fi);
            if from_wider { made.rest.insert("wider".into(), json!(true)); }
            // and a word rebuilt for a clash (therapy.js planTherapy, planWiderTherapy) is no more basic than it was
            if truthy(ev.get("therapeutic")) { made.core = from_core; }
            by_id.insert(made.id.clone(), out.len());
            out.push(made);
            continue;
        }
        if strategy == Some("fresh") && truthy(ev.get("fresh")) {
            let Some(fi) = from_i else { continue };
            let fr = &ev["fresh"];
            let affix = s_of(fr.get("affix"));
            let position = fr.get("position").and_then(|p| p.as_str());
            let now = { let refs: Vec<&Entry> = out.iter().collect(); affix_shapes(&refs).get(&affix).cloned() };
            let morph: Vec<Ph> = match now.filter(|n| Some(n.position) == position) {
                Some(n) => n.morph,
                None => parse_word(&s_of(fr.get("morph")))?.into_iter().map(Arc::new).collect(),
            };
            let from_e = out[fi].clone();
            let joined: Vec<Ph> = if position == Some("prefix") { morph.iter().chain(from_e.form.iter()).cloned().collect() } else { from_e.form.iter().chain(morph.iter()).cloned().collect() };
            let form = match pt { Some(p) => repair_hiatus(&joined, Some(p)), None => joined };
            let mut made = Entry::new(crate::types::EntryData {
                id: format!("{}+{}@{}", s_of(ev.get("from")), affix, s_of(ev.get("year"))),
                ipa: word_to_ipa(&form), gloss: meaning.clone(), pos: from_e.pos.clone(), domain: from_e.domain.clone(), core: true, rank: from_e.rank, zipf: Some(0.0),
                class: regular_class(&from_e), syllables: Some(match pt { Some(p) => syllabify(&form, p).len() as f64, None => from_e.syllables.unwrap_or(1.0) }),
                shape: None, stress_index: None, irregular: false,
                derived_from: Some(crate::types::DerivedFrom { base: s_of(ev.get("from")), affix: affix.clone(), rest: { let mut r = crate::types::Rest::new(); if let Some(y) = &year { r.insert("year".into(), y.clone()); } r } }),
                rest: Default::default(), key_order: Default::default(), form,
            });
            made.rest.insert("replaced".into(), Value::Object(with_year(json_map(&[("of", ev.get("from").cloned()), ("strategy", Some(json!("fresh")))]))));
            let from_wider = wider(&from_e);
            retire(&mut out, fi, &made.id);
            by_id.insert(key(ev.get("from")).unwrap(), fi);
            if from_wider { made.rest.insert("wider".into(), json!(true)); }
            by_id.insert(made.id.clone(), out.len());
            out.push(made);
            continue;
        }
        let to_i: Option<usize> = key(ev.get("to")).and_then(|k| by_id.get(&k).copied());
        let (Some(i), Some(tj)) = (from_i, to_i) else { continue };
        let from_e = out[i].clone();
        let to_e = out[tj].clone();
        let mut j = tj;
        let mut to: String = key(ev.get("to")).unwrap();
        let wider_sense = wider(&from_e) && !wider(&to_e);
        if strategy == Some("neighbour") && (wider_sense || truthy(ev.get("grammatical")) || !out.iter().enumerate().any(|(k, x)| k != tj && !x.retired() && !paradigm(x) && x.gloss == to_e.gloss
            && !(truthy(x.get("loan")) && !truthy(x.get("loan").and_then(|l| l.get("displaces"))))
            // (a dead dialect's form is no other carrier: it takes a word's place only on the finished language, lexicon/relics.js relicWins)
            && !truthy(x.get("loan").and_then(|l| l.get("relic"))))) {
            to = format!("{}~{}", to_e.id, meaning);
            if by_id.contains_key(&to) { continue; }
            let mut copy = to_e.clone();
            copy.id = to.clone();
            copy.rest.insert("sameWordAs".into(), json!(to_e.id));
            out.push(copy);
            j = out.len() - 1;
        }
        retire(&mut out, i, &to);
        let mut b = out[j].clone();
        b.gloss = meaning.clone();
        b.core = true;
        b.rest.insert("formerGloss".into(), json!(to_e.gloss));
        put(&mut b, "alsoMeans", if strategy == Some("neighbour") { Some(json!(to_e.gloss)) } else { None });
        b.rest.insert("replaced".into(), Value::Object(with_year(json_map(&[("of", ev.get("from").cloned()), ("strategy", ev.get("strategy").cloned())]))));
        let shift = ev.get("shift").filter(|s| truthy(Some(s)));
        put(&mut b, "glossHistory", match shift {
            Some(sh) => {
                let mut h: Vec<Value> = def(to_e.get("glossHistory")).filter(|g| truthy(Some(g))).and_then(|g| g.as_array()).cloned().unwrap_or_default();
                h.push(Value::Object(json_map(&[("gloss", Some(json!(to_e.gloss))), ("until", year.clone()), ("type", sh.get("type").cloned()), ("attested", sh.get("attested").cloned())])));
                Some(Value::Array(h))
            }
            None => to_e.get("glossHistory").cloned(),
        });
        put(&mut b, "shifted", match shift {
            Some(sh) => Some(Value::Object(json_map(&[("from", Some(json!(to_e.gloss))), ("type", sh.get("type").cloned()), ("year", year.clone()), ("attested", sh.get("attested").cloned())]))),
            None => to_e.get("shifted").cloned(),
        });
        b.rank = jsmath::min(to_e.rank, from_e.rank);
        if wider_sense { b.rest.insert("wider".into(), json!(true)); b.core = from_e.core; b.rank = from_e.rank; }
        if !wider_sense && wider(&from_e) { b.core = from_e.core; }
        // the new sense is a word of the class it joined ("back" as "behind" is an adposition)
        if let Some(g) = ev.get("grammatical").filter(|g| truthy(Some(g))) {
            let pos = s_of(g.get("pos"));
            b.domain = s_of(g.get("domain"));
            // (an entry read in its own key order without a class, Lastnu's, gets it last, as the JS spread appends it)
            if b.class.is_none() { append_key(&mut b, "class"); }
            b.class = Some(class_of(&to_e.form, &pos));
            b.pos = pos;
            b.irregular = false;
        }
        out[j] = b;
        by_id.insert(key(ev.get("from")).unwrap(), i);
        by_id.insert(to, j);
    }
    // A key the JS set to `undefined` keeps its place in the object through every later spread (JSON leaves it out):
    // the entry's key order remembers the slot, so a value set there later (another call, a later stage) lands in it.
    for e in out.iter_mut() {
        if !e.rest.values().any(is_undef) { continue; }
        let keys: Vec<String> = match serde_json::to_value(&*e) { Ok(Value::Object(m)) => m.keys().cloned().collect(), _ => vec![] };
        e.key_order = crate::js::KeyOrder(Some(keys.into()));
        e.rest.retain(|_, v| !is_undef(v));
    }
    Ok(out)
}
/// An object of the keys whose values are defined (an undefined value drops its key from the JSON).
fn json_map(kv: &[(&str, Option<Value>)]) -> Map<String, Value> {
    let mut m = Map::new();
    for (k, v) in kv { if let Some(v) = v { m.insert(k.to_string(), v.clone()); } }
    m
}

/// `formatReplacements(events, entries)`.
pub fn format_replacements(events: &[Value], entries: &[Entry]) -> String {
    if events.is_empty() { return String::new(); }
    let mut by_id: HashMap<&str, &Entry> = HashMap::default();
    for e in entries { by_id.insert(e.id.as_str(), e); }
    events.iter().map(|ev| {
        let to = ev.get("to").and_then(|t| t.as_str()).and_then(|t| by_id.get(t));
        let y = s_of(ev.get("year"));
        let pad = 5usize.saturating_sub(js::len16(&y));
        format!("  c.{}{}  \"{}\" → {}   ({})", " ".repeat(pad), y, s_of(ev.get("meaning")), match to { Some(e) => e.ipa.clone(), None => s_of(ev.get("to")) }, s_of(ev.get("strategy")))
    }).collect::<Vec<_>>().join("\n")
}
