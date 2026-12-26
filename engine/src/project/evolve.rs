//! project.js `buildProto`, `evolve` and their helpers (contactGrammar, observePhonotactics, applyLocks,
//! applyOverrides, truncateChangeSet).
use super::state::{num, Histories, PState, F};
use crate::character::infer_character;
use crate::features::{parse_word, word_to_ipa};
use crate::js::{num_to_string, JsStr};
use crate::jsmath;
use crate::lexicon::etymology::{fork_history, new_history, push_step, StepRule};
use crate::lexicon::roots::{Concept, LexOpts as RootOpts, Phonology};
use crate::lexicon::{colexify, colour, compounds, derivation, environment, numbase, replacement, roots, semantics, species, swadesh, therapy};
use crate::morphology::{analogy, articles, classifiers, erosion, evidentials, gender, grammaticalisation, incorporation, irregular, moods, paradigm, pronouns};
use crate::phonology::inventory::{generate_inventory, InvOpts};
use crate::phonology::phonotactics::{build_phonotactics, repair_clusters, repair_codas, repair_hiatus, syllabify, PtOpts, PtView};
use crate::phonology::profile::{mine_profile, ProfileOpts};
use crate::phonology::romanise::{build_romanisation, freeze_spellings, Romanisation};
use crate::phonology::tidy::{reduce_frequent, tidy_lexicon};
use crate::rng::{derive_js, Rng};
use crate::soundchange::apply::{diff_inventories, evolve_lexicon, inventory_from_lexicon, LexOpts as ApplyOpts};
use crate::syntax::drift::{apply_syntax_changes, contact_weight, core_case_distinctness, plan_syntax_change};
use crate::syntax::parameters::generate_syntax;
use crate::syntax::predication::{area_changes, generate_predication, plan_predication_change};
use crate::types::{truthy, Categories, Entry, History, Inventory, Ph, Phonotactics, Rest, Rule, Word};
use crate::fx::{IndexMap, IndexSet};
use serde_json::{json, Map, Value};
use std::borrow::Cow;
use crate::fx::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

macro_rules! rng { ($($p:expr),+ $(,)?) => { derive_js(&[$(&$p as &dyn JsStr),+]) }; }

pub const ONSET_MAX_CEILING: f64 = 4.0;
pub const CODA_MAX_CEILING: f64 = 3.0;

/// DEFAULT_CONFIG, as the JS object.
pub fn default_config() -> Map<String, Value> {
    let mut m = Map::new();
    m.insert("seed".into(), json!("default/0000"));
    m.insert("vowelLength".into(), json!(false));
    m.insert("lexiconSize".into(), json!(2700));
    m.insert("marginalCutoff".into(), json!(2));
    m.insert("withhold".into(), json!([]));
    m.insert("deriveFrom".into(), json!({}));
    m.insert("derivation".into(), json!(true));
    m
}

/// `{...a, ...b}`: b's keys over a's, a key a already has keeping its place.
pub fn spread(a: &Map<String, Value>, b: &Map<String, Value>) -> Map<String, Value> {
    let mut m = a.clone();
    for (k, v) in b { m.insert(k.clone(), v.clone()); }
    m
}

pub fn nn(v: Option<&Value>) -> Option<&Value> { v.filter(|x| !x.is_null()) }
pub fn tn(v: Option<&Value>) -> Option<&Value> { v.filter(|x| truthy(Some(x))) }
pub fn numv(v: Option<&Value>) -> Option<f64> { nn(v).map(|x| x.as_f64().unwrap_or(f64::NAN)) }
pub fn sget<'a>(v: Option<&'a Value>, k: &str) -> Option<&'a Value> { v.and_then(|x| x.get(k)) }

fn entered_at(e: &Entry) -> Option<f64> { nn(e.get("enteredAt")).map(|v| v.as_f64().unwrap_or(f64::NAN)) }
fn etruthy(e: &Entry, k: &str) -> bool { truthy(e.get(k)) }
/// Whether entry i's form is the very array of the word it is a second sense of (its phonemes the same objects).
fn shares_array(entries: &[Entry], i: usize) -> bool {
    let e = &entries[i];
    let Some(s) = tn(e.get("sameWordAs")).map(|v| v.js_str()) else { return false };
    entries.iter().any(|x| x.id == s && same_form(&x.form, &e.form))
}
fn same_form(a: &[Ph], b: &[Ph]) -> bool { a.len() == b.len() && a.iter().zip(b).all(|(x, y)| Arc::ptr_eq(x, y)) }

fn step(id: String, stage: &str, year: f64, label: &str) -> StepRule {
    StepRule { id: id.into(), stage_id: stage.into(), year, label: Some(label.into()), template: None, category: None }
}

fn segment_map_of(inv: &Inventory) -> IndexMap<String, String> {
    let mut m = IndexMap::default();
    if let Some(Value::Array(a)) = inv.rest.get("segmentMap") {
        for p in a { if let (Some(k), Some(v)) = (p.get(0).and_then(|x| x.as_str()), p.get(1).and_then(|x| x.as_str())) { m.insert(k.to_string(), v.to_string()); } }
    }
    m
}

/// The phonology `{inventory, phonotactics, profile, segmentMap: inventory.segmentMap ?? new Map()}` the coiners read.
pub struct Phon { pub inventory: Rc<Inventory>, pub pt: PtView, pub profile: Value, pub segment_map: IndexMap<String, String> }
impl Phon {
    pub fn of(inventory: Rc<Inventory>, pt: PtView, profile: Value) -> Phon {
        let segment_map = segment_map_of(&inventory);
        Phon { inventory, pt, profile, segment_map }
    }
    pub fn view(&self) -> Phonology<'_> { Phonology { inventory: &self.inventory, pt: &self.pt, profile: &self.profile, segment_map: &self.segment_map } }
}

fn concept_of(v: &Value) -> Concept {
    Concept {
        gloss: v.get("gloss").map(|g| g.js_str()).unwrap_or_else(|| "undefined".into()),
        pos: v.get("pos").map(|g| g.js_str()).unwrap_or_else(|| "undefined".into()),
        domain: v.get("domain").map(|g| g.js_str()).unwrap_or_else(|| "undefined".into()),
        core: truthy(v.get("core")),
        wider: truthy(v.get("wider")),
        rank_as: tn(v.get("rankAs")).map(|x| x.js_str()),
        species: tn(v.get("species")).cloned(),
        environment: tn(v.get("environment")).cloned(),
    }
}

fn cows(v: Vec<Cow<Entry>>) -> Vec<Entry> { v.into_iter().map(|c| c.into_owned()).collect() }

// ---------------------------------------------------------------------------------------------------------------
// buildProto
// ---------------------------------------------------------------------------------------------------------------

/// `buildProto(names, config)`.
pub fn build_proto(names: &[String], config: &Map<String, Value>) -> Result<PState, String> {
    let mut lap = Lap::new();
    let out = build_proto_(names, config);
    lap.at("buildProto");
    out
}
fn build_proto_(names: &[String], config: &Map<String, Value>) -> Result<PState, String> {
    let declared = spread(&default_config(), config);
    let seed = declared.get("seed").map(|s| s.js_str()).unwrap_or_else(|| "undefined".into());
    let reading = tn(declared.get("reading")).map(|r| r.js_str());
    let profile_t = mine_profile(names, &ProfileOpts { reading, diphthong_cutoff: None });
    let profile = serde_json::to_value(&profile_t).expect("profile");
    let character = infer_character(Some(&profile), &mut rng!(seed, "proto", "character"), &Value::Object(config.clone()));
    let mut cfg = declared.clone();
    for k in ["laryngeal", "vowelCount", "morphology", "syntax", "stress"] {
        match character.get(k) { Some(v) => { cfg.insert(k.into(), v.clone()); } None => { cfg.shift_remove(k); } }
    }
    let cfgv = Value::Object(cfg.clone());
    let strs = |v: Option<&Value>| -> Vec<String> { v.and_then(|x| x.as_array()).map(|a| a.iter().map(|x| x.js_str()).collect()).unwrap_or_default() };
    let gi = generate_inventory(&profile_t, &mut rng!(seed, "proto", "inventory"), &InvOpts {
        laryngeal: nn(cfg.get("laryngeal")).map(|x| x.js_str()),
        marginal_cutoff: numv(cfg.get("marginalCutoff")),
        vowel_count: numv(cfg.get("vowelCount")),
        vowel_length: truthy(cfg.get("vowelLength")),
        withhold: strs(cfg.get("withhold")),
        derive_from: cfg.get("deriveFrom").and_then(|d| d.as_object()).map(|o| o.iter().map(|(k, v)| (k.clone(), v.js_str())).collect()).unwrap_or_default(),
        consonant_target: numv(cfg.get("consonantTarget")),
    });
    let pt_t = build_phonotactics(&profile_t, &rng!(seed, "proto", "phonotactics"), &PtOpts {
        segment_map: Some(gi.segment_map.clone()),
        inventory_consonants: Some(gi.consonants.iter().map(|p| p.ipa.clone()).collect()),
        stress: tn(cfg.get("stress")).map(|s| s.js_str()),
        vowel_length: truthy(cfg.get("vowelLength")),
        ..Default::default()
    });
    // the inventory as the JS object: {consonants, vowels, size, band, ratio, withheld, inferred, segmentMap, notes}
    let mut rest = Rest::new();
    rest.insert("size".into(), num(gi.size));
    rest.insert("band".into(), json!(gi.band));
    rest.insert("ratio".into(), num(gi.ratio));
    rest.insert("withheld".into(), serde_json::to_value(&gi.withheld).unwrap());
    rest.insert("inferred".into(), json!(gi.inferred));
    rest.insert("segmentMap".into(), Value::Array(gi.segment_map.iter().map(|(k, v)| json!([k, v])).collect()));
    rest.insert("notes".into(), json!(gi.notes));
    let inventory = Rc::new(Inventory { consonants: gi.consonants.clone(), vowels: gi.vowels.clone(), counts: None, rest });
    let segment_map = gi.segment_map.clone();
    let pt = PtView::from(&pt_t);
    let romanisation = build_romanisation(&inventory.consonants, &inventory.vowels, None);

    let morph = character.get("morphology").cloned().unwrap_or(Value::Null);
    let kind = morph.get("type").map(|t| t.js_str()).unwrap_or_else(|| "undefined".into());
    let lex_profile = if kind == "isolating" {
        let mut p = profile.clone();
        let m = p.get("meanSyllablesPerWord").and_then(|x| x.as_f64()).filter(|x| *x != 0.0 && !x.is_nan()).unwrap_or(2.0);
        p.as_object_mut().unwrap().insert("meanSyllablesPerWord".into(), num(jsmath::min(m, 1.3)));
        p
    } else { profile.clone() };
    let lex_phon = Phonology { inventory: &inventory, pt: &pt, profile: &lex_profile, segment_map: &segment_map };
    let phonology = Phonology { inventory: &inventory, pt: &pt, profile: &profile, segment_map: &segment_map };

    let mut concepts: Vec<Concept> = swadesh::concept_list(numv(cfg.get("lexiconSize")).unwrap_or(600.0)).into_iter().map(|c| Concept {
        gloss: c.gloss.into(), pos: c.pos.into(), domain: c.domain.into(), core: c.core, wider: c.wider, rank_as: c.rank_as.map(|r| r.into()), species: None, environment: None,
    }).collect();
    for c in species::species_concepts(config_species(&cfg)) {
        let c = concept_of(&c);
        if !concepts.iter().any(|x| x.gloss == c.gloss && x.pos == c.pos) { concepts.push(c); }
    }
    for c in environment::environment_concepts(nn(cfg.get("environment"))) {
        if !concepts.iter().any(|x| x.gloss == c.gloss && x.pos == c.pos) { concepts.push(c); }
    }
    let lex_stream = |g: &str| rng!(seed, "proto", "lexicon", g);
    let lex = roots::generate_lexicon(&concepts, &lex_phon, &mut rng!(seed, "proto", "lexicon"), &RootOpts { stream_for: Some(&lex_stream), ..Default::default() });
    let mut lex_roots = compounds::compound_wider(&lex.roots, &kind, &pt, &|g: &str| rng!(seed, "proto", "compound", g));
    // the seed, and lang-config's hand-set numberBase where there is one (numbase.rs number_base_key)
    let base_key = numbase::number_base_key(&seed, declared.get("numberBase").and_then(|v| v.as_str()))?;
    let digits = numbase::compose_digits(&lex_roots, &pt, &base_key);
    let tens = compounds::compose_tens(&digits, &pt, &base_key).1;
    lex_roots = numbase::compose_hundred(&tens, &pt, &base_key);
    let mut entries: Vec<Entry> = lex_roots.clone();
    let mut affixes: Vec<Value> = vec![];
    let pools = roots::build_pools(&inventory, &profile, &segment_map);
    let item = |l: &[roots::Weighted]| l.iter().map(|x| paradigm::PoolItem { ph: x.ph.clone(), w: x.w }).collect::<Vec<_>>();
    let ppools = paradigm::Pools { onsets: item(&pools.onsets), codas: item(&pools.codas), vowels: item(&pools.vowels) };
    if truthy(cfg.get("derivation")) {
        let afx = derivation::generate_affixes(&pt, &pools, &mut rng!(seed, "proto", "affixes"), numv(character.get("suffixShare")));
        let dstream = |k: &str| rng!(seed, "proto", "derived", k);
        let derived = derivation::derive_lexemes(&lex_roots, &afx, &pt, &mut rng!(seed, "proto", "derived"), None, Some(&dstream));
        affixes = afx.iter().map(|a| a.to_value()).collect();
        entries = lex_roots.iter().cloned().chain(derived).collect();
    }
    if kind == "polysynthetic" {
        let inc = incorporation::incorporate(&lex_roots, &pt, &mut rng!(seed, "proto", "incorporation"), None);
        entries.extend(inc);
    }
    let gsys = morph.get("gender").map(|g| g.js_str()).unwrap_or_else(|| "undefined".into());
    let genders: Option<Vec<String>> = morph.get("genders").map(|g| strs(Some(g)));
    if let Some(v) = gender::assign_genders(&entries, &gsys, genders.as_deref(), truthy(morph.get("nounClassPrefix"))) { entries = cows(v); }
    entries = cows(gender::pronoun_gender(&entries, &gsys, &mut rng!(seed, "proto", "pronoun-gender")));
    let prons = pronouns::build_pronoun_system(&entries, morph.get("pronouns"), &mut rng!(seed, "proto", "pronouns"));
    entries = prons.entries;
    let cstream = |k: &str| rng!(seed, "proto", "colexify", k);
    entries = colexify::colexify_proto(&entries, &mut rng!(seed, "proto", "colexify"), Some(&cstream));
    entries = colour::colour_stage_proto(&entries, &pt, &|k: &str| rng!(seed, "proto", "colour-stage", k));
    if kind != "isolating" { entries = irregular::mark_irregulars(&entries); }
    let (art_entries, art_system) = articles::build_article_system(&entries, morph.get("articles"), &pt);
    entries = cows(art_entries);

    let built = paradigm::build_paradigms(&entries, &pt, &ppools, &mut rng!(seed, "proto", "paradigms"), &cfgv);
    let mut par = built.paradigm;
    let morphs = built.morphs.clone().flatten();
    if !built.entries.is_empty() { entries.extend(built.entries); }
    let (clf_system, clf_entries) = classifiers::build_classifier_system(&entries, morph.get("classifiers"), &pt, &mut rng!(seed, "proto", "classifiers"),
        Some(&json!(format!("{}:proto", seed))), Value::Null);
    if !clf_entries.is_empty() { entries.extend(clf_entries); }
    par.categories.rest.insert("classifiers".into(), clf_system.unwrap_or(Value::Null));
    par.categories.rest.insert("pronouns".into(), prons.system.unwrap_or(Value::Null));
    par.categories.rest.insert("articles".into(), art_system.unwrap_or(Value::Null));
    let md = moods::build_mood_system(&entries, Some(&mut par), morph.get("moods"), &ppools, &pt, Some(&kind), morphs.as_ref(), &mut rng!(seed, "proto", "moods"));
    entries = md.entries;
    par.categories.rest.insert("moods".into(), md.system.unwrap_or(Value::Null));
    let head_final = character.get("headFinal").and_then(|h| h.as_bool());
    let ev = evidentials::build_evidential_system(&entries, Some(&mut par), morph.get("evidentials"), &ppools, &pt, Some(&kind), morphs.as_ref(), head_final,
        &mut rng!(seed, "proto", "evidentials"));
    entries = ev.entries;
    par.categories.rest.insert("evidentials".into(), ev.system.unwrap_or(Value::Null));

    let syntax = generate_syntax(&mut rng!(seed, "proto", "syntax"), par.categories.cases.len() as f64, &cfgv);
    let er = erosion::erosion_report(Some(&par), &IndexMap::default(), None);
    let _ = phonology;

    let lang_id = tn(config.get("rootId")).map(|x| x.js_str()).unwrap_or_else(|| "proto".into());
    let mut st = PState::new();
    st.set("langId", F::str(&lang_id));
    st.set("isProto", F::bool(true));
    st.set("inventory", F::Inv(inventory));
    st.set("phonotactics", F::Pt(Rc::new(pt_t)));
    st.set("romanisation", F::Rom(Rc::new(romanisation)));
    st.set("profile", F::j(profile));
    st.set("affixes", F::j(Value::Array(affixes)));
    st.set("entries", F::Entries(Rc::new(entries)));
    st.set("histories", F::Hist(Rc::new(Histories::default())));
    st.set("changeSet", F::null());
    st.set("stats", F::j(lex.stats.to_value()));
    st.set("character", F::j(character));
    st.set("paradigm", F::Par(Rc::new(par)));
    let mut syntax = serde_json::to_value(&syntax).unwrap();
    // "be", "have" and the weather (syntax/predication.js), from their own stream
    if let Some(m) = syntax.as_object_mut() { generate_predication(m, &mut rng!(seed, "proto", "predication"), cfgv.get("syntax")); }
    st.set("syntax", F::j(syntax));
    st.set("erosion", F::j(er));
    Ok(st)
}

fn config_species(cfg: &Map<String, Value>) -> Option<&Value> { cfg.get("species") }

// ---------------------------------------------------------------------------------------------------------------
// evolve
// ---------------------------------------------------------------------------------------------------------------

/// A spelling convention: the language as said the year it was written down (createProject conventionAt).
pub struct Convention { pub year: f64, pub romanisation: Rc<Romanisation>, pub spellings: Rc<IndexMap<String, String>> }

#[derive(Default)]
pub struct EvOpts {
    pub loans: Vec<Entry>,
    pub present: bool,
    pub ignore_frozen: bool,
    pub orthography_frozen: bool,
    pub spellings_from: Option<Rc<Convention>>,
    /// Some where the options carry `spellingReform`
    pub spelling_reform: Option<f64>,
    /// `opts.standardisedAt` (None: undefined or null)
    pub standardised_at: Option<f64>,
    pub areal_features: Option<Vec<Value>>,
    pub syntax_rng: Option<Rng>,
    pub predication_rng: Option<Rng>,
    /// what the language takes from its area (the family config's `areas`)
    pub area: Option<Value>,
    pub areal_syntax: Vec<Value>,
    /// `settleKey`: the language's seed and roll (lexicon/settle.js)
    pub settle_key: Option<[String; 2]>,
}

fn list(cs: &Value, k: &str) -> Vec<Value> { cs.get(k).and_then(|v| v.as_array()).cloned().unwrap_or_default() }
fn cs_num(cs: &Value, k: &str) -> f64 { cs.get(k).filter(|v| !v.is_null()).map(|v| v.as_f64().unwrap_or(f64::NAN)).unwrap_or(f64::NAN) }

/// `contactGrammar(changeSet, parentState, areal)`.
fn contact_grammar(cs: &Value, parent_cats: Option<&Value>, areal: &[Value]) -> (Vec<Value>, Vec<Value>) {
    let mut articles = list(cs, "articles");
    let mut evidentials = list(cs, "evidentials");
    let Some(cats) = parent_cats else { return (articles, evidentials) };
    if areal.is_empty() { return (articles, evidentials); }
    let seed = tn(cs.get("seed")).or_else(|| tn(cs.get("childId"))).map(|v| v.js_str()).unwrap_or_else(|| "stage".into());
    let mut rng = rng!(seed, "contact-grammar");
    let arts = cats.get("articles");
    let has_def = truthy(cats.get("definite")) || (tn(sget(arts, "definite")).is_some() && sget(arts, "definite").and_then(|d| d.as_str()) != Some("none"));
    let has_indef = tn(sget(arts, "indefinite")).is_some() && sget(arts, "indefinite").and_then(|d| d.as_str()) != Some("none");
    let planned = |k: &str| articles.iter().any(|e| e.get("article").and_then(|a| a.as_str()) == Some(k));
    let mut add_a: Vec<Value> = vec![];
    let mut add_e: Vec<Value> = vec![];
    let mut def = has_def || planned("definite");
    let mut indef = has_indef || planned("indefinite");
    let mut evid = evidentials::evidential_state(cats.get("evidentials")) != "0" || !evidentials.is_empty();
    let from = cs_num(cs, "from");
    let to = cs_num(cs, "to");
    let within = |y: Option<f64>| jsmath::max(from, jsmath::min(to, y.unwrap_or(from)));
    let mut sorted: Vec<&Value> = areal.iter().collect();
    sorted.sort_by(|x, y| crate::js::ord(numv(x.get("year")).unwrap_or(0.0) - numv(y.get("year")).unwrap_or(0.0)));
    let rate = numv(cs.get("rate")).unwrap_or(1.0);
    for a in sorted {
        let Some(g) = tn(a.get("donorGrammar")) else { continue };
        let w = contact_weight(a, rate);
        let ay = numv(a.get("year"));
        let gs = |k: &str| tn(g.get(k)).map(|v| v.js_str());
        if !def && gs("definite").is_some_and(|d| d != "none") && rng.bool(jsmath::min(0.12, 0.03 * w)) {
            let mut m = Map::new();
            m.insert("kind".into(), json!("article")); m.insert("article".into(), json!("definite")); m.insert("step".into(), json!("demonstrative"));
            m.insert("from".into(), json!("none")); m.insert("year".into(), num(within(ay)));
            if let Some(d) = a.get("from") { m.insert("donor".into(), d.clone()); }
            m.insert("note".into(), json!("\"that\" came to be used to mean \"the\", as the language it lived beside had a \"the\""));
            m.insert("attested".into(), json!("Albanian, Bulgarian, Macedonian and Romanian all put \"the\" after the noun, across three branches: the Balkan sprachbund"));
            add_a.push(Value::Object(m));
            def = true;
        }
        if def && !indef && gs("indefinite").is_some_and(|d| d != "none") && rng.bool(jsmath::min(0.1, 0.02 * w)) {
            let mut m = Map::new();
            m.insert("kind".into(), json!("article")); m.insert("article".into(), json!("indefinite")); m.insert("step".into(), json!("one"));
            m.insert("from".into(), json!("none")); m.insert("year".into(), num(within(ay) + 1.0));
            if let Some(d) = a.get("from") { m.insert("donor".into(), d.clone()); }
            m.insert("note".into(), json!("\"one\" came to be used to mean \"a\", as the language it lived beside had an \"a\""));
            m.insert("attested".into(), json!("The Balkan languages use \"one\" as \"a\" alike; so do the Western European ones"));
            add_a.push(Value::Object(m));
            indef = true;
        }
        if !evid && gs("evidential").is_some_and(|d| d != "0") && rng.bool(jsmath::min(0.5, 0.2 * w)) {
            let mut m = Map::new();
            m.insert("kind".into(), json!("evidential")); m.insert("step".into(), json!("rise")); m.insert("from".into(), json!("0")); m.insert("to".into(), json!("Ip"));
            m.insert("term".into(), json!(if truthy(g.get("rep")) { "REP" } else { "INFR" })); m.insert("year".into(), num(within(ay)));
            if let Some(d) = a.get("from") { m.insert("donor".into(), d.clone()); }
            m.insert("note".into(), json!("a particle for what one has only heard or worked out grew, as the language it lived beside marked how the speaker knows"));
            m.insert("attested".into(), json!("Turkish -miş lent its hearsay sense to Balkan Slavic and Albanian (Friedman); Tariana took its evidentials from Tucano"));
            add_e.push(Value::Object(m));
            evid = true;
        }
    }
    let by_year = |x: &Value, y: &Value| crate::js::ord(cs_num(x, "year") - cs_num(y, "year"));
    if !add_a.is_empty() { articles.extend(add_a); articles.sort_by(by_year); }
    if !add_e.is_empty() { evidentials.extend(add_e); evidentials.sort_by(by_year); }
    (articles, evidentials)
}

/// `observePhonotactics(entries, parentPt)`.
fn observe_phonotactics(entries: &[&Entry], parent: &Phonotactics, ppt: &PtView) -> Phonotactics {
    let mut coda_counts: IndexMap<String, f64> = IndexMap::default();
    let mut seq_counts: IndexMap<String, f64> = IndexMap::default();
    let mut max_onset = 1.0;
    for e in entries {
        for s in syllabify(&e.form, ppt) {
            for c in &s.coda { *coda_counts.entry(c.ipa.clone()).or_insert(0.0) += 1.0; }
            max_onset = jsmath::max(max_onset, (s.appendix.as_ref().map_or(0, |a| a.len()) + s.onset.len()) as f64);
        }
        for i in 1..e.form.len() {
            let (a, b) = (&e.form[i - 1], &e.form[i]);
            if a.is_vowel() && b.is_vowel() { *seq_counts.entry(format!("{}{}", a.ipa, b.ipa)).or_insert(0.0) += 1.0; }
        }
    }
    let allowed: Vec<String> = coda_counts.iter().filter(|(_, n)| **n >= 2.0).map(|(k, _)| k.clone()).collect();
    let inherited: Vec<String> = parent.nucleus.diphthongs.iter().filter(|d| seq_counts.contains_key(*d)).cloned().collect();
    let fresh: Vec<String> = seq_counts.iter().filter(|(_, n)| **n >= 3.0).map(|(k, _)| k.clone()).collect();
    let diph: IndexSet<String> = inherited.into_iter().chain(fresh).collect();
    let mut pt = parent.clone();
    let cm = if parent.coda.max != 0.0 && !parent.coda.max.is_nan() { parent.coda.max } else { 1.0 };
    pt.coda.max = if !allowed.is_empty() { jsmath::max(1.0, cm) } else { 0.0 };
    pt.coda.allowed = allowed;
    pt.nucleus.diphthongs = diph.into_iter().collect();
    pt.onset.max = jsmath::min(jsmath::max(parent.onset.max, max_onset), ONSET_MAX_CEILING);
    pt
}

/// `truncateChangeSet(cs, year)`.
pub fn truncate_change_set(cs: &Value, year: f64) -> Value {
    let mut m = cs.as_object().cloned().unwrap_or_default();
    let up_to = |k: &str| -> Value { Value::Array(list(cs, k).into_iter().filter(|e| match numv(e.get("year")) { None => true, Some(y) => y <= year }).collect()) };
    let to = jsmath::min(numv(cs.get("to")).unwrap_or(year), year);
    m.insert("to".into(), num(to));
    for k in ["rules", "replacements", "shifts", "levellings", "grammaticalisations", "classifiers", "pronouns", "suppletions", "articles", "moods", "evidentials"] {
        m.insert(k.into(), up_to(k));
    }
    Value::Object(m)
}

pub fn rules_of(cs: &Value) -> Result<Vec<Rule>, String> {
    serde_json::from_value(cs.get("rules").cloned().unwrap_or(json!([]))).map_err(|e| format!("rules: {}", e))
}

fn ph_word(v: &Value) -> Word { serde_json::from_value::<Vec<crate::types::Phoneme>>(v.clone()).map(|w| w.into_iter().map(Arc::new).collect()).unwrap_or_default() }

/// `evolve(parentState, changeSet, opts)`.
pub fn evolve(parent: &PState, cs: &Value, opts: EvOpts) -> Result<PState, String> {
    let _sp = span("self evolve");
    let mut lap0 = Lap::new();
    let stage_id = cs.get("childId").map(|v| v.js_str()).unwrap_or_else(|| "undefined".into());
    let to = cs_num(cs, "to");
    let incoming = opts.loans;
    let pentries = parent.entries();
    let inherited: Vec<Entry> = pentries.iter().filter(|e| entered_at(e).map_or(true, |x| x <= to)).cloned().collect();
    let starting: Vec<Entry> = if incoming.is_empty() { inherited } else { inherited.into_iter().chain(incoming.iter().cloned()).collect() };
    let parent_pt_t = parent.phonotactics().expect("a parent state has phonotactics");
    let ppt = PtView::from(&*parent_pt_t);
    let rules = rules_of(cs)?;
    lap0.at("evolve: entries+rules");
    if std::env::var("ANDAH_CLONETEST").is_ok() { let t = std::time::Instant::now(); let mut n = 0; for _ in 0..20 { let c = pentries.as_ref().clone(); n += c.len(); } eprintln!("clone x20 of {} entries: {:.1} ms each", n / 20, t.elapsed().as_secs_f64() * 50.0); }
    let mut lap = Lap::new();
    let phist = parent.histories();
    lap.at("evolve: setup");
    let evolved = evolve_lexicon(&starting, &rules, &ApplyOpts { phonotactics: Some(&ppt), stage_id: Some(&stage_id), histories: phist.as_deref() })?;
    lap.at("evolve: evolveLexicon");
    let mut histories = evolved.histories;
    let stats = evolved.stats;

    let mut repair_pt = ppt.clone();
    repair_pt.has_onset = true;
    repair_pt.onset_max = Some(ONSET_MAX_CEILING);
    repair_pt.has_coda = true;
    repair_pt.coda_max = Some(jsmath::max(ppt.coda_max.filter(|x| *x != 0.0 && !x.is_nan()).unwrap_or(0.0), CODA_MAX_CEILING));
    let entries: Vec<Entry> = evolved.entries.into_iter().map(|e| {
        let after_hiatus = repair_hiatus(&e.form, Some(&ppt));
        let after_onsets = repair_clusters(&after_hiatus, Some(&repair_pt));
        let fixed = repair_codas(&after_onsets, Some(&repair_pt));
        if same_form(&fixed, &e.form) { return e; }
        if let Some(h) = histories.get_mut(&e.id) {
            push_step(h, &step(format!("{}-hiatus", stage_id), &stage_id, to, "phonotactic repair (hiatus / illegal onset)"), &e.form, &fixed, true);
        }
        let mut n = e;
        n.ipa = word_to_ipa(&fixed);
        n.form = fixed;
        n
    }).collect();

    lap.at("evolve: evolveLexicon+repair");
    let replacements = list(cs, "replacements");
    let planned = replacement::apply_replacements(&entries, &replacements, Some(&ppt))?;
    // a loan for a basic meaning that won at once
    let mut takeovers: Vec<Value> = vec![];
    let mut taken: HashSet<String> = HashSet::default();
    let basic: Vec<&Entry> = planned.iter().filter(|e| e.core && !e.retired() && !etruthy(e, "paradigm") && !etruthy(e, "sameWordAs")).collect();
    let mut loaned_now = basic.iter().filter(|e| etruthy(e, "loan")).count() as f64;
    let shared: HashSet<String> = planned.iter().filter(|e| etruthy(e, "sameWordAs") && !e.retired() && !etruthy(e, "wider")).map(|e| e.get("sameWordAs").unwrap().js_str()).collect();
    let mut inc: Vec<&Entry> = incoming.iter().collect();
    inc.sort_by(|x, y| crate::js::ord(entered_at(x).unwrap_or(0.0) - entered_at(y).unwrap_or(0.0)));
    for l in inc {
        let key = format!("{}|{}", l.gloss, l.pos);
        if !truthy(sget(l.get("loan"), "displaces")) || entered_at(l).unwrap_or(f64::NEG_INFINITY) > to || taken.contains(&key) { continue; }
        // (a dead dialect's form that took a word's place does so on the finished language: lexicon/relics.js relicWins)
        if truthy(sget(l.get("loan"), "relic")) { continue; }
        let faith = etruthy(l, "faith");
        if !faith && loaned_now >= replacement::CORE_LOAN_CEILING * basic.len() as f64 { continue; }
        let carrier = planned.iter().find(|e| !e.retired() && !etruthy(e, "paradigm") && !etruthy(e, "sameWordAs") && (e.core || (faith && etruthy(e, "wider")))
            && e.gloss == l.gloss && e.pos == l.pos && e.id != l.id);
        let Some(carrier) = carrier else { continue };
        if shared.contains(&carrier.id) || !planned.iter().any(|e| e.id == l.id && !e.retired()) { continue; }
        taken.insert(key);
        loaned_now += if etruthy(carrier, "loan") || !carrier.core { 0.0 } else { 1.0 };
        let mut m = Map::new();
        if let Some(y) = l.get("enteredAt") { m.insert("year".into(), y.clone()); }
        m.insert("meaning".into(), json!(l.gloss));
        m.insert("from".into(), json!(carrier.id));
        m.insert("to".into(), json!(l.id));
        m.insert("strategy".into(), json!("loan"));
        let label = tn(sget(l.get("loan"), "label")).map(|x| x.js_str()).unwrap_or_else(|| "the contact".into());
        m.insert("note".into(), json!(format!("a word of {} displaced the native one, as Norse egg did Old English ey", label)));
        takeovers.push(Value::Object(m));
    }
    let replaced = if !takeovers.is_empty() { replacement::apply_replacements(&planned, &takeovers, Some(&ppt))? } else { planned };

    lap.at("evolve: replacements");
    let shifts: Vec<semantics::ShiftEvent> = list(cs, "shifts").iter().map(|v| serde_json::from_value(v.clone()).map_err(|e| format!("shift: {}", e))).collect::<Result<_, _>>()?;
    let shifted = semantics::apply_shifts(&replaced, &shifts);
    // and two words for one thing: one goes, or they part ways (lexicon/settle.js)
    let shifted = match &opts.settle_key {
        Some(key) => crate::lexicon::settle::settle_pairs(shifted, cs_num(cs, "from"), cs_num(cs, "to"), key),
        None => shifted,
    };
    for e in &shifted {
        if let Some(s) = tn(e.get("sameWordAs")).map(|v| v.js_str()) {
            if !histories.contains_key(&e.id) { if let Some(h) = histories.get(&s).map(fork_history) { histories.insert(e.id.clone(), h); } }
        }
    }
    let levelling = analogy::apply_levellings(&shifted, &list(cs, "levellings"), Some(&mut histories), &stage_id);

    lap.at("evolve: shifts+levelling");
    let ppar = parent.paradigm();
    let pcats = parent.categories();
    let renewal = grammaticalisation::apply_grammaticalisation(&levelling.entries, &list(cs, "grammaticalisations"), &ppt, pcats.as_ref());
    lap.at("g: grammaticalisation");
    let cats1 = renewal.categories.clone().or_else(|| pcats.clone());
    let clf = classifiers::apply_classifiers(&renewal.entries, &list(cs, "classifiers"), &ppt, cats1.as_ref());
    lap.at("g: classifiers");
    let clf_applied = clf.applied.clone();
    let clf_categories = clf.categories.clone();
    let clf_entries: Vec<Entry> = match clf.entries { Some(v) => cows(v), None => renewal.entries.clone() };
    let cats2 = clf_categories.clone().or_else(|| renewal.categories.clone()).or_else(|| pcats.clone());
    lap.at("g: clf entries");
    let pron = pronouns::apply_pronouns(&clf_entries, &list(cs, "pronouns"), &ppt, cats2.as_ref());
    lap.at("g: pronouns");
    let supp = irregular::apply_suppletion(&pron.entries, &list(cs, "suppletions"), Some(&ppt), ppar.as_deref());
    lap.at("g: suppletion");
    let (fc_articles, fc_evidentials) = contact_grammar(cs, pcats.as_ref(), &opts.areal_syntax);
    let cats3 = pron.categories.clone().or_else(|| clf_categories.clone()).or_else(|| renewal.categories.clone()).or_else(|| pcats.clone());
    let art = articles::apply_articles(&supp.entries, &fc_articles, &ppt, cats3.as_ref());
    lap.at("g: articles");
    let art_applied = art.applied.clone();
    let art_made = art.made.clone().unwrap_or_default();
    let art_categories = art.categories.clone();
    let art_entries: Vec<Entry> = match art.entries { Some(v) => cows(v), None => supp.entries.clone() };
    let cats4 = art_categories.clone().or_else(|| pron.categories.clone()).or_else(|| clf_categories.clone()).or_else(|| renewal.categories.clone()).or_else(|| pcats.clone());
    lap.at("g: art entries");
    let md = moods::apply_moods(&art_entries, &list(cs, "moods"), &ppt, ppar.as_deref(), cats4.as_ref());
    let cats5 = md.categories.clone().or_else(|| art_categories.clone()).or_else(|| pron.categories.clone()).or_else(|| clf_categories.clone())
        .or_else(|| renewal.categories.clone()).or_else(|| pcats.clone());
    lap.at("g: moods");
    let psyntax = parent.syntax();
    let ev = evidentials::apply_evidentials(&md.entries, &fc_evidentials, &ppt, cats5.as_ref(), psyntax.as_ref());
    lap.at("g: evidentials");
    let before_grammar: HashSet<&str> = renewal.entries.iter().map(|e| e.id.as_str()).collect();
    for e in &ev.entries { if !before_grammar.contains(e.id.as_str()) { histories.shift_remove(&e.id); } }
    for id in art_made.iter().chain(md.made.iter()).chain(ev.made.iter()) { histories.shift_remove(id); }
    let classifying_entries = ev.entries;
    let classifying_categories = ev.categories.clone().or_else(|| md.categories.clone()).or_else(|| art_categories.clone()).or_else(|| pron.categories.clone())
        .or_else(|| clf_categories.clone());

    lap.at("evolve: grammar");
    let tidied = tidy_lexicon(&classifying_entries);
    let after_replacement = tidied.entries;
    fn history_for<'h>(histories: &'h mut Histories, id: &str, form: &[Ph], stage: &str) -> &'h mut History {
        if !histories.contains_key(id) { histories.insert(id.to_string(), new_history(id, form, stage)); }
        histories.get_mut(id).unwrap()
    }
    let after_grammar: HashSet<&str> = classifying_entries.iter().map(|e| e.id.as_str()).collect();
    let remade: HashSet<&str> = md.made.iter().chain(ev.made.iter()).map(|s| s.as_str()).collect();
    for ch in &pron.changed {
        if remade.contains(ch.id.as_str()) || !after_grammar.contains(ch.id.as_str()) { continue; }
        let year = numv(Some(&ch.year)).unwrap_or(to);
        let h = history_for(&mut histories, &ch.id, &ch.before, &stage_id);
        push_step(h, &step(format!("{}-pronoun", stage_id), &stage_id, year, &ch.label), &ch.before, &ch.after, true);
    }
    for ch in &supp.changed {
        let id = ch.get("id").map(|v| v.js_str()).unwrap_or_else(|| "undefined".into());
        if remade.contains(id.as_str()) || !after_grammar.contains(id.as_str()) { continue; }
        let before = ph_word(ch.get("before").unwrap_or(&Value::Null));
        let after = ph_word(ch.get("after").unwrap_or(&Value::Null));
        let year = numv(ch.get("year")).unwrap_or(to);
        let label = ch.get("label").map(|v| v.js_str()).unwrap_or_else(|| "undefined".into());
        let h = history_for(&mut histories, &id, &before, &stage_id);
        push_step(h, &step(format!("{}-pronoun", stage_id), &stage_id, year, &label), &before, &after, true);
    }
    if clf_applied.iter().any(|ev| ev.get("step").and_then(|s| s.as_str()) == Some("bound")) {
        let was: HashMap<&str, &Entry> = renewal.entries.iter().map(|e| (e.id.as_str(), e)).collect();
        let at = clf_applied.iter().find(|ev| ev.get("step").and_then(|s| s.as_str()) == Some("bound")).and_then(|ev| numv(ev.get("year"))).unwrap_or(f64::NAN);
        for e in &classifying_entries {
            let prev = if etruthy(e, "classifier") { was.get(e.id.as_str()).copied() } else { None };
            if let Some(prev) = prev {
                if !same_form(&prev.form, &e.form) {
                    let h = history_for(&mut histories, &prev.id, &prev.form, &stage_id);
                    push_step(h, &step(format!("{}-clf-bound", stage_id), &stage_id, at, "fused onto the numeral as an ending"), &prev.form, &e.form, true);
                }
            }
        }
    }
    let merge_note = if !tidied.merges.is_empty() {
        format!("marginal contrasts neutralised ({}{})", tidied.merges.iter().take(4).cloned().collect::<Vec<_>>().join(", "), if tidied.merges.len() > 4 { "…" } else { "" })
    } else { "overlong geminate or doubled glide reduced".to_string() };
    for i in 0..classifying_entries.len() {
        if !tidied.changed[i] { continue; }
        let before = &classifying_entries[i];
        let after = &after_replacement[i];
        let h = history_for(&mut histories, &before.id, &before.form, &stage_id);
        push_step(h, &step(format!("{}-tidy", stage_id), &stage_id, to, &merge_note), &before.form, &after.form, true);
    }

    // therapy
    let seed_or = tn(cs.get("seed")).map(|v| v.js_str()).unwrap_or_else(|| stage_id.clone());
    let older: Vec<Entry> = after_replacement.iter().filter(|e| !etruthy(e, "wider")).cloned().collect();
    let wider_now: Vec<Entry> = if opts.present { after_replacement.iter().filter(|e| etruthy(e, "wider") && !truthy(sget(e.get("loan"), "relic")) && !truthy(sget(e.get("faith"), "grammar"))).cloned().collect() } else { vec![] };
    lap.at("evolve: tidy");
    let therapy_events = therapy::plan_therapy(&older, &mut rng!(seed_or, "therapy"), therapy::TherapyOpts {
        year: Some(to), thorough: opts.present, wider: &wider_now, pileup: opts.present, ..Default::default()
    });
    let repaired_older = if !therapy_events.is_empty() { replacement::apply_replacements(&after_replacement, &therapy_events, Some(&ppt))? } else { after_replacement };
    let wider_therapy = therapy::plan_wider_therapy(&repaired_older, &mut rng!(seed_or, "therapy-wider"), Some(to), None);
    let repaired = if !wider_therapy.is_empty() { replacement::apply_replacements(&repaired_older, &wider_therapy, Some(&ppt))? } else { repaired_older };

    lap.at("evolve: therapy");
    let reduced = reduce_frequent(&repaired, 300.0, 2.0);
    let (gsys, gvals, gprefix) = match &ppar {
        Some(p) => (p.categories.gender.clone(), p.categories.genders.iter().map(|g| g.js_str()).collect::<Vec<_>>(), p.categories.noun_class_prefix),
        None => ("undefined".to_string(), vec![], false),
    };
    let (entries_reduced, gchanged): (Vec<Entry>, Vec<bool>) = match gender::assign_genders(&reduced.entries, &gsys, Some(&gvals), gprefix) {
        None => (reduced.entries.clone(), vec![false; reduced.entries.len()]),
        Some(v) => { let ch = v.iter().map(|c| matches!(c, Cow::Owned(_))).collect(); (cows(v), ch) }
    };
    for i in 0..repaired.len() {
        // (reduceFrequent gives a second word of one form the form it decided for the first, that word's own array
        // where it was left alone: `form === e.form` holds, and the word is itself, only where the two share one array,
        // as a second sense made on this edge shares its word's (sameWordAs); after a sound change every word has its own)
        let reduced_i = reduced.changed[i] && !(same_form(&repaired[i].form, &reduced.entries[i].form) && shares_array(&repaired, i));
        if !reduced_i && !gchanged[i] { continue; }
        let before = &repaired[i];
        let after = &entries_reduced[i];
        let h = history_for(&mut histories, &before.id, &before.form, &stage_id);
        push_step(h, &step(format!("{}-reduce", stage_id), &stage_id, to, "reduction in frequent use"), &before.form, &after.form, true);
    }
    lap.at("evolve: reduce");
    let renewed = irregular::renew_irregulars(&entries_reduced, ppar.as_deref(), Some(&ppt))?;
    let after_therapy = renewed.entries;

    lap.at("evolve: renew");
    let older_words: Vec<&Entry> = after_therapy.iter().filter(|e| !etruthy(e, "wider")).collect();
    let inventory = inventory_from_lexicon(older_words.iter().map(|e| &e.form[..]));
    let pinv = parent.inventory();
    let delta = diff_inventories(&pinv, &inventory);
    let phonotactics = observe_phonotactics(&older_words, &parent_pt_t, &ppt);

    lap.at("evolve: inventory+pt");
    let frozen = !opts.ignore_frozen && (opts.orthography_frozen || parent.truthy("orthographyFrozen"));
    let convention = if frozen { opts.spellings_from.clone() } else { None };
    let rom_now = || Rc::new(build_romanisation(&inventory.consonants, &inventory.vowels, None));
    let romanisation: F = if !frozen { F::Rom(rom_now()) } else if let Some(c) = &convention { F::Rom(c.romanisation.clone()) } else {
        parent.get("romanisation").cloned().unwrap_or(F::Undef)
    };
    let phonemic: F = if frozen { F::Rom(rom_now()) } else { romanisation.clone() };
    let spellings: F = if !frozen { F::null() } else if let Some(c) = &convention { F::Spell(c.spellings.clone()) } else {
        match parent.get("spellings") {
            Some(F::J(v)) if v.is_null() => None,
            Some(f) => Some(f.clone()),
            None => None,
        }.unwrap_or_else(|| match &romanisation {
            F::Rom(r) => F::Spell(Rc::new(freeze_spellings(after_therapy.iter().map(|e| (e.id.as_str(), &e.form[..])), r))),
            _ => F::Spell(Rc::new(IndexMap::default())),
        })
    };

    lap.at("evolve: spelling");
    let cats_for: Option<Categories> = classifying_categories.clone().or_else(|| renewal.categories.clone())
        .map(|c| serde_json::from_value(c).map_err(|e| format!("categories: {}", e))).transpose()?;
    let par = paradigm::paradigm_from_entries(&after_therapy, ppar.as_deref(), cats_for.as_ref());
    let er = par.as_ref().map(|p| erosion::erosion_report(Some(p), &histories, ppar.as_deref()));

    lap.at("evolve: paradigm");
    let mut syntax: Option<Value> = psyntax.clone();
    let mut syntax_changes: Vec<Value> = vec![];
    if let (Some(sx), Some(mut srng)) = (psyntax.as_ref(), opts.syntax_rng) {
        let cc = core_case_distinctness(par.as_ref());
        syntax_changes = plan_syntax_change(sx.as_object(), ppar.as_deref(), cc.as_ref(), &mut srng, cs_num(cs, "from"), Some(to),
            numv(cs.get("rate")).unwrap_or(1.0), &opts.areal_syntax);
        if let Some(mut prng) = opts.predication_rng {
            syntax_changes.extend(plan_predication_change(sx.as_object(), &mut prng, cs_num(cs, "from"), Some(to), numv(cs.get("rate")).unwrap_or(1.0), &opts.areal_syntax));
            let y = |v: &Value| v.get("year").and_then(|y| y.as_f64()).unwrap_or(f64::NAN);
            syntax_changes.sort_by(|a, b| y(a).partial_cmp(&y(b)).unwrap_or(std::cmp::Ordering::Equal));
        }
        syntax = apply_syntax_changes(sx.as_object(), &syntax_changes).map(Value::Object);
        let taken = area_changes(syntax.as_ref().and_then(|s| s.as_object()), opts.area.as_ref(), cs_num(cs, "from"), to, &syntax_changes);
        if !taken.is_empty() {
            syntax = apply_syntax_changes(syntax.as_ref().and_then(|s| s.as_object()), &taken).map(Value::Object);
            syntax_changes.extend(taken);
            let y = |v: &Value| v.get("year").and_then(|y| y.as_f64()).unwrap_or(f64::NAN);
            syntax_changes.sort_by(|a, b| y(a).partial_cmp(&y(b)).unwrap_or(std::cmp::Ordering::Equal));
        }
    }

    lap.at("evolve: syntax");
    let mut lap = Lap::new();
    let mut st = PState::new();
    st.set("langId", F::str(&stage_id));
    st.set("isProto", F::bool(false));
    st.set("parentId", match cs.get("parentId") { Some(v) => F::j(v.clone()), None => F::Undef });
    st.set("inventory", F::Inv(Rc::new(inventory)));
    st.set("phonotactics", F::Pt(Rc::new(phonotactics)));
    st.set("romanisation", romanisation);
    st.set("phonemicRomanisation", phonemic);
    st.set("spellings", spellings);
    st.set("orthographyFrozen", F::bool(frozen));
    let frozen_at: Value = if !frozen { Value::Null } else if let Some(c) = &convention { num(c.year) } else {
        match parent.num_of("orthographyFrozenAt") { Some(x) => num(x), None => opts.standardised_at.map(num).unwrap_or(Value::Null) }
    };
    st.set("orthographyFrozenAt", F::j(frozen_at));
    st.set("spellingReform", F::j(if frozen { opts.spelling_reform.map(num).unwrap_or(Value::Null) } else { Value::Null }));
    st.set("profile", parent.get("profile").cloned().unwrap_or(F::Undef));
    st.set("affixes", parent.get("affixes").cloned().unwrap_or(F::Undef));
    st.set("entries", F::Entries(Rc::new(after_therapy)));
    st.set("histories", F::Hist(Rc::new(histories)));
    st.set("entriesReplaced", F::num(replacements.len() as f64));
    st.set("changeSet", F::j(cs.clone()));
    st.set("delta", F::j(json!({"lost": delta.lost, "gained": delta.gained, "kept": delta.kept})));
    st.set("stats", F::j(json!({"changed": stats.changed, "unchanged": stats.unchanged, "sites": stats.sites,
        "byRule": stats.by_rule.iter().map(|(k, v)| json!([k, v])).collect::<Vec<_>>()})));
    st.set("paradigm", match par { Some(p) => F::Par(Rc::new(p)), None => F::null() });
    st.set("erosion", F::j(er.unwrap_or(Value::Null)));
    st.set("levellings", F::j(Value::Array(levelling.applied)));
    st.set("grammaticalisations", F::j(Value::Array(renewal.applied.clone())));
    st.set("classifierChanges", F::j(Value::Array(clf_applied)));
    st.set("pronounChanges", F::j(Value::Array(pron.applied.clone())));
    st.set("suppletions", F::j(Value::Array(supp.applied.clone())));
    st.set("articleChanges", F::j(Value::Array(art_applied)));
    st.set("moodChanges", F::j(Value::Array(md.applied.clone())));
    st.set("evidentialChanges", F::j(Value::Array(ev.applied.clone())));
    st.set("irregularRenewals", F::j(if !renewed.made.is_empty() || !renewed.dropped.is_empty() {
        json!({"made": renewed.made, "dropped": renewed.dropped})
    } else { Value::Null }));
    st.set("entriesShifted", F::num(shifts.len() as f64));
    st.set("syntax", F::j(syntax.unwrap_or(Value::Null)));
    st.set("syntaxChanges", F::j(Value::Array(syntax_changes)));
    lap.at("evolve: state fields");
    st.set("loansReceived", F::Entries(Rc::new(incoming)));
    st.set("arealFeatures", F::j(Value::Array(opts.areal_features.unwrap_or_default())));
    lap.at("evolve: loansReceived");
    Ok(st)
}

// ---------------------------------------------------------------------------------------------------------------
// Locks and overrides
// ---------------------------------------------------------------------------------------------------------------

/// `applyLocks(state, node, year)`: None where the node has no locks (the state itself).
pub fn apply_locks(state: PState, locks: Option<&Map<String, Value>>, node_id: &str, year: f64) -> PState {
    let Some(locks) = locks.filter(|l| !l.is_empty()) else { return state };
    let mut histories: Histories = state.histories().map(|h| (*h).clone()).unwrap_or_default();
    let mut misses: Vec<Value> = vec![];
    let orig = state.entries();
    let mut entries: Option<Vec<Entry>> = None;
    for (gloss, ipa) in locks {
        let cur: &Vec<Entry> = entries.as_ref().unwrap_or(&orig);
        let Some(i) = cur.iter().position(|e| &e.gloss == gloss && !e.retired() && !etruthy(e, "paradigm")) else { misses.push(json!(gloss)); continue };
        let entry = cur[i].clone();
        let ipa_s = ipa.js_str();
        if Some(entry.ipa.as_str()) == ipa.as_str() && etruthy(&entry, "locked") { continue; }
        let form: Word = match parse_word(&ipa_s) { Ok(w) => w.into_iter().map(Arc::new).collect(), Err(_) => { misses.push(json!(gloss)); continue } };
        let mut history = match histories.get(&entry.id) { Some(h) => fork_history(h), None => new_history(&entry.id, &entry.form, node_id) };
        push_step(&mut history, &step(format!("{}-lock", node_id), node_id, year, "form fixed by DJ (locked)"), &entry.form, &form, true);
        histories.insert(entry.id.clone(), history);
        let list = entries.get_or_insert_with(|| (*orig).clone());
        let mut n = entry;
        n.form = form;
        n.ipa = ipa_s;
        n.rest.insert("locked".into(), json!(true));
        list[i] = n;
    }
    let mut st = state;
    if let Some(e) = entries { st.set("entries", F::Entries(Rc::new(e))); }
    st.set("histories", F::Hist(Rc::new(histories)));
    st.set("lockMisses", F::j(Value::Array(misses)));
    st
}

/// `applyOverrides(state, overlay)`.
pub fn apply_overrides(state: &mut PState, overlay: Option<&Value>) {
    let Some(overlay) = overlay.filter(|o| truthy(Some(o))) else { return };
    if let Some(ov) = tn(overlay.get("overrides")) {
        let list: Vec<Entry> = state.entries().iter().map(|e| match tn(ov.get(&e.id)) {
            Some(o) => {
                let mut n = e.clone();
                n.form = ph_word(o.get("form").unwrap_or(&Value::Null));
                n.ipa = nn(o.get("ipa")).map(|x| x.js_str()).unwrap_or_else(|| e.ipa.clone());
                n.rest.insert("overridden".into(), json!(true));
                match o.get("reason") { Some(r) => { n.rest.insert("overrideReason".into(), r.clone()); } None => { n.rest.shift_remove("overrideReason"); } }
                n
            }
            None => e.clone(),
        }).collect();
        state.set("entries", F::Entries(Rc::new(list)));
    }
    if let Some(go) = tn(overlay.get("glossOverrides")) {
        let list: Vec<Entry> = state.entries().iter().map(|e| match tn(go.get(&e.id)) {
            Some(g) => { let mut n = e.clone(); n.gloss = g.js_str(); n.rest.insert("glossOverridden".into(), json!(true)); n }
            None => e.clone(),
        }).collect();
        state.set("entries", F::Entries(Rc::new(list)));
    }
    if let Some(y) = nn(overlay.get("orthographyFrozenAt")) { state.set("orthographyFrozenAt", F::j(y.clone())); }
}

pub fn num_str(x: f64) -> String { num_to_string(x) }

// ---------------------------------------------------------------------------------------------------------------
// Where the time goes (ANDAH_PROFILE=1: `derive` prints it)
// ---------------------------------------------------------------------------------------------------------------

thread_local! {
    pub static PROFILE: std::cell::RefCell<IndexMap<&'static str, (f64, usize)>> = std::cell::RefCell::new(IndexMap::default());
    static PROFILING: bool = std::env::var("ANDAH_PROFILE").is_ok_and(|v| !v.is_empty());
}
pub struct Lap { t: Option<std::time::Instant> }
impl Lap {
    pub fn new() -> Lap { Lap { t: if PROFILING.with(|p| *p) { Some(std::time::Instant::now()) } else { None } } }
    pub fn at(&mut self, name: &'static str) {
        let Some(t) = self.t else { return };
        let d = t.elapsed().as_secs_f64();
        PROFILE.with(|p| { let mut p = p.borrow_mut(); let e = p.entry(name).or_insert((0.0, 0)); e.0 += d; e.1 += 1; });
        self.t = Some(std::time::Instant::now());
    }
}
impl Default for Lap { fn default() -> Self { Lap::new() } }
thread_local! { static STACK: std::cell::RefCell<Vec<(std::time::Instant, f64)>> = const { std::cell::RefCell::new(Vec::new()) }; }
/// Self time under a name (time inside nested spans is charged to them), when profiling.
pub struct Span { name: &'static str, on: bool }
pub fn span(name: &'static str) -> Span {
    let on = PROFILING.with(|p| *p);
    if on { STACK.with(|s| s.borrow_mut().push((std::time::Instant::now(), 0.0))); }
    Span { name, on }
}
impl Drop for Span {
    fn drop(&mut self) {
        if !self.on { return; }
        let (t, kids) = STACK.with(|s| s.borrow_mut().pop().unwrap());
        let d = t.elapsed().as_secs_f64();
        STACK.with(|s| if let Some(top) = s.borrow_mut().last_mut() { top.1 += d; });
        let name = self.name;
        PROFILE.with(|p| { let mut p = p.borrow_mut(); let e = p.entry(name).or_insert((0.0, 0)); e.0 += d - kids; e.1 += 1; });
    }
}
/// Count an occurrence under a name (shown by print_profile when profiling).
pub fn count(name: &'static str) {
    if !PROFILING.with(|p| *p) { return; }
    PROFILE.with(|p| { let mut p = p.borrow_mut(); let e = p.entry(name).or_insert((0.0, 0)); e.1 += 1; });
}
pub fn print_profile() {
    PROFILE.with(|p| for (k, (t, n)) in p.borrow().iter() { eprintln!("{:<32} {:>8.2} s {:>6}x", k, t, n); });
}
