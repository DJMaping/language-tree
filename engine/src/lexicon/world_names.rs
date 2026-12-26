//! People's names, naming customs and place names asked of the world by language id: the adapter between the
//! project's states and what lexicon/{people,naming,placenames} read.
use crate::fx::HashMap;
use crate::js::JsStr;
use crate::lexicon::calendar::StateView;
use crate::lexicon::names::{Edge, NameState, Node, Project};
use crate::lexicon::naming::{self, CustomsOpts, NamingModel};
use crate::lexicon::people::{self, NamingCustoms, PeopleOpts, Person};
use crate::lexicon::names::{coin_at, generate_names, identify_language, CoinedName, Identified, Name};
use crate::lexicon::placenames::{entry_id, make_place_names, Founder, FormId, PlaceNames, PlaceOpts};
use crate::project::state::{PState, F};
use crate::project::world::World;
use crate::phonology::phonotactics::PtView;
use crate::phonology::romanise::Romanisation;
use crate::project::Project as Family;
use crate::types::{truthy, Entry, Ph, Phoneme, Rule};
use serde_json::{json, Value};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

fn name_state(st: &PState) -> Result<NameState, String> {
    let romanisation = st.romanisation().ok_or("a state with no romanisation")?;
    Ok(NameState {
        lang_id: st.str_of("langId").unwrap_or_default(),
        node_name: st.jv("node").and_then(|n| n["name"].as_str()).map(String::from),
        entries: st.entries().as_ref().clone(),
        phonotactics: st.pt(),
        romanisation: (*romanisation).clone(),
        spellings: st.spellings().map(|s| (*s).clone()),
        inventory: (*st.inventory()).clone(),
        syntax: st.syntax().unwrap_or(Value::Null),
        paradigm_type: st.categories().and_then(|c| c["type"].as_str().map(String::from)),
        affixes: st.json("affixes").and_then(|a| a.as_array().cloned()).unwrap_or_default(),
        change_set_rules: match st.change_set() {
            Some(cs) => Some(serde_json::from_value::<Vec<Rule>>(cs["rules"].clone()).map_err(|e| format!("rules: {e}"))?),
            None => None,
        },
        founding: match st.get("founding") { Some(F::State(f)) => Some(Rc::new(name_state(f)?)), _ => None },
        form_ids: None,
    })
}

/// One family's project, as the name modules read it. What it could not make is kept in `failed` (the trait
/// answers None), and reported once the call is done.
struct Names {
    family: Rc<Family>,
    states: RefCell<HashMap<String, Option<Rc<NameState>>>>,
    failed: RefCell<Option<String>>,
}

impl Names {
    fn keep(&self, key: String, make: impl FnOnce() -> Result<Option<Rc<PState>>, String>) -> Option<Rc<NameState>> {
        if let Some(s) = self.states.borrow().get(&key) { return s.clone(); }
        let made = make().and_then(|s| s.map(|s| name_state(&s).map(Rc::new)).transpose()).unwrap_or_else(|e| {
            self.failed.borrow_mut().get_or_insert(e);
            None
        });
        self.states.borrow_mut().insert(key, made.clone());
        made
    }
}

impl Project for Names {
    fn state_of(&self, id: &str) -> Option<Rc<NameState>> { self.keep(id.to_string(), || self.family.state_of(id)) }
    fn node_of(&self, id: &str) -> Option<Node> {
        let n = self.family.node(id)?;
        Some(Node { id: id.to_string(), parent_id: n["parentId"].as_str().map(String::from), born: n["born"].as_f64().unwrap_or(f64::NAN),
            name: n["name"].as_str().map(String::from) })
    }
    fn change_set_of(&self, id: &str) -> Option<Rc<Edge>> {
        let c = self.family.change_set_of(id)?;
        let rules = serde_json::from_value(c["rules"].clone()).unwrap_or_else(|e| {
            self.failed.borrow_mut().get_or_insert(format!("rules of {id}: {e}"));
            vec![]
        });
        Some(Rc::new(Edge { child_id: c["childId"].as_str().unwrap_or("").to_string(), rules }))
    }
    fn has_lineage_at_year(&self) -> bool { true }
    fn lineage_at_year(&self, id: &str, year: f64) -> Option<Rc<NameState>> {
        self.keep(format!("{id}@{year}"), || self.family.lineage_at_year(id, year))
    }
}

fn state_in(w: &World, id: &str, year: f64) -> Result<Rc<PState>, String> {
    w.state_in_world(id, year)?.ok_or_else(|| format!("no language {id:?} to read in {year}"))
}

fn view<'a>(st: &'a PState, entries: &'a [crate::types::Entry]) -> Result<StateView<'a>, String> {
    let syntax = st.syntax().unwrap_or(Value::Null);
    let word = |k: &str| syntax[k].as_str().map(String::from);
    Ok(StateView {
        entries, pt: st.pt(), romanisation: (*st.romanisation().ok_or("a state with no romanisation")?).clone(),
        adjective: word("adjective"), genitive: word("genitive"),
    })
}

/// The customs of a language's people in `year`: `namingCustoms` of its family with its own history (customsOf) laid
/// over it, as the People's names view merges them.
pub fn customs(w: &World, model: &NamingModel, id: &str, year: f64) -> Result<Value, String> {
    let seed_of = |lang: &str| -> Value {
        let Some((key, root)) = w.family_of_lang(lang) else { return json!(lang) };
        w.configs.get(&root).or_else(|| w.configs.get(&key)).and_then(|c| c.get("seed")).filter(|s| !s.is_null()).cloned().unwrap_or_else(|| json!(root))
    };
    let possessor_first = |lang: &str| state_in(w, lang, year).ok().and_then(|s| s.syntax()).map_or(false, |s| s["genitive"] == "GenN");
    let state = state_in(w, id, year)?;
    let node = w.node(id).ok_or("no such language")?;
    let lang_key = node.get("uid").filter(|u| !u.is_null()).cloned().unwrap_or_else(|| json!(id));
    let genitive = state.syntax().and_then(|s| s["genitive"].as_str().map(String::from));
    let family_seed = seed_of(id);
    let family_seed: &dyn JsStr = &family_seed;
    let mut merged = people::naming_customs(family_seed, &lang_key, genitive.as_deref()).to_value();
    if let Some(own) = naming::customs_of(model, id, year, &CustomsOpts { seed_of: &seed_of, possessor_first: &possessor_first, contact: true }) {
        for (k, v) in own.to_value().as_object().into_iter().flatten() { merged[k] = v.clone(); }
    }
    Ok(merged)
}

/// `makePeople` on a language as it stood in `year`.
pub fn people_of(w: &World, id: &str, year: f64, customs: &Value, count: f64, sex: Option<&str>, seed: &str) -> Result<Vec<Person>, String> {
    let st = state_in(w, id, year)?;
    let entries = st.entries();
    let opts = PeopleOpts { count: Some(count), sex: sex.map(String::from), year: Some(year), seed: Some(seed.to_string()) };
    people::make_people(&view(&st, &entries)?, &NamingCustoms::from_value(customs), &opts)
}

/// Who founds a town: `count` people of the stage it was coined in, seeded with `seed` then that stage's id.
pub struct Founders<'a> { pub customs: &'a Value, pub count: f64, pub year: f64, pub seed: &'a str }

fn founders_at(st: &Rc<NameState>, f: &Founders) -> Result<Vec<Founder>, String> {
    let sv = StateView {
        entries: &st.entries, pt: st.phonotactics.clone(), romanisation: st.romanisation.clone(),
        adjective: st.syntax_str("adjective").map(String::from), genitive: st.syntax_str("genitive").map(String::from),
    };
    let opts = PeopleOpts { count: Some(f.count), sex: None, year: Some(f.year), seed: Some(format!("{}{}", f.seed, st.lang_id)) };
    Ok(people::make_people(&sv, &NamingCustoms::from_value(f.customs), &opts)?
        .into_iter()
        .filter(|p| !p.given.form.is_empty())
        .map(|p| Founder { form_id: p.given.entry.map_or(FormId::Fresh, |i| entry_id(st, i)), form: p.given.form, spelling: p.given.spelling, family: p.family.map(|n| (n.spelling, n.ipa)) })
        .collect())
}

// ---------------------------------------------------------------------------------------------------------------
// The same, on states the caller holds (the app's, which it may have read back without the world deriving them)

fn ph(v: &Value) -> Result<Ph, String> { serde_json::from_value::<Phoneme>(v.clone()).map(Arc::new).map_err(|e| format!("phoneme: {e}")) }

/// A state as js/rust.js sends it: the parts names read, each entry's `form` as indices into `phonemes`.
pub fn state_from(v: &Value, founding: Option<Rc<NameState>>) -> Result<NameState, String> {
    let phonemes = v["phonemes"].as_array().into_iter().flatten().map(ph).collect::<Result<Vec<Ph>, _>>()?;
    let entries = v["entries"].as_array().ok_or("a state with no entries")?.iter().map(|e| {
        let at = e["form"].as_array().cloned().unwrap_or_default();
        let mut raw = e.clone();
        raw["form"] = json!([]);
        let mut entry: Entry = serde_json::from_value(raw).map_err(|x| format!("entry: {x}"))?;
        entry.form = at.iter().map(|i| phonemes.get(i.as_u64().unwrap_or(u64::MAX) as usize).cloned().ok_or("a sound not in the table")).collect::<Result<_, _>>()?;
        Ok(entry)
    }).collect::<Result<Vec<Entry>, String>>()?;
    Ok(NameState {
        lang_id: v["langId"].as_str().unwrap_or("").to_string(),
        node_name: v["nodeName"].as_str().map(String::from),
        entries,
        phonotactics: PtView::from_value(&v["phonotactics"]),
        romanisation: Romanisation::from_value(&v["romanisation"]).ok_or("a state with no romanisation")?,
        spellings: v["spellings"].as_array().map(|a| a.iter().map(|p| (p[0].as_str().unwrap_or("").to_string(), p[1].as_str().unwrap_or("").to_string())).collect()),
        inventory: serde_json::from_value(v["inventory"].clone()).map_err(|e| format!("inventory: {e}"))?,
        syntax: v["syntax"].clone(),
        paradigm_type: v["paradigmType"].as_str().map(String::from),
        affixes: v["affixes"].as_array().cloned().unwrap_or_default(),
        change_set_rules: match &v["changeSetRules"] { Value::Null => None, r => Some(serde_json::from_value(r.clone()).map_err(|e| format!("rules: {e}"))?) },
        founding,
        form_ids: None,
    })
}

/// A project of states and sound changes handed over beforehand: a language's line, and what was coined along it.
/// `project` is `{ nodes: [{id, parentId, born, name}], states: {id: key}, at: {"id@year": key}, changes: {id: {childId, rules}} }`.
pub struct Supplied {
    nodes: HashMap<String, Node>,
    states: HashMap<String, Rc<NameState>>,
    at: HashMap<String, Rc<NameState>>,
    changes: HashMap<String, Rc<Edge>>,
}

impl Supplied {
    pub fn new(p: &Value, held: &dyn Fn(u64) -> Option<Rc<NameState>>) -> Result<Supplied, String> {
        let states = |k: &str| -> Result<HashMap<String, Rc<NameState>>, String> {
            p[k].as_object().into_iter().flatten().map(|(id, key)| Ok((id.clone(), key.as_u64().and_then(held).ok_or_else(|| format!("state {id} not loaded"))?))).collect()
        };
        let nodes = p["nodes"].as_array().into_iter().flatten().map(|n| {
            let id = n["id"].as_str().unwrap_or("").to_string();
            (id.clone(), Node { id, parent_id: n["parentId"].as_str().map(String::from), born: n["born"].as_f64().unwrap_or(f64::NAN), name: n["name"].as_str().map(String::from) })
        }).collect();
        let changes = p["changes"].as_object().into_iter().flatten().map(|(id, c)| {
            let rules = serde_json::from_value(c["rules"].clone()).map_err(|e| format!("rules of {id}: {e}"))?;
            Ok((id.clone(), Rc::new(Edge { child_id: c["childId"].as_str().unwrap_or("").to_string(), rules })))
        }).collect::<Result<_, String>>()?;
        Ok(Supplied { nodes, states: states("states")?, at: states("at")?, changes })
    }
}

impl Project for Supplied {
    fn state_of(&self, id: &str) -> Option<Rc<NameState>> { self.states.get(id).cloned() }
    fn node_of(&self, id: &str) -> Option<Node> { self.nodes.get(id).cloned() }
    fn change_set_of(&self, id: &str) -> Option<Rc<Edge>> { self.changes.get(id).cloned() }
    fn has_lineage_at_year(&self) -> bool { true }
    fn lineage_at_year(&self, id: &str, year: f64) -> Option<Rc<NameState>> { self.at.get(&format!("{id}@{year}")).cloned() }
}

fn people_view(st: &NameState) -> StateView<'_> {
    StateView {
        entries: &st.entries, pt: st.phonotactics.clone(), romanisation: st.romanisation.clone(),
        adjective: st.syntax_str("adjective").map(String::from), genitive: st.syntax_str("genitive").map(String::from),
    }
}

pub fn people_in(st: &NameState, customs: &Value, count: f64, sex: Option<&str>, year: f64, seed: &str) -> Result<Vec<Person>, String> {
    let opts = PeopleOpts { count: Some(count), sex: sex.map(String::from), year: Some(year), seed: Some(seed.to_string()) };
    people::make_people(&people_view(st), &NamingCustoms::from_value(customs), &opts)
}

pub fn places_in(project: &dyn Project, id: &str, seed: &[&str], count: f64, real: &Value, country: Option<&str>, founders: Option<Founders>) -> Result<PlaceNames, String> {
    let mut rng = crate::rng::derive(seed);
    let mut taken = Default::default();
    let failed: RefCell<Option<String>> = RefCell::default();
    let at = |st: &Rc<NameState>| match founders.as_ref().map(|f| founders_at(st, f)) {
        Some(Ok(list)) => list,
        Some(Err(e)) => { failed.borrow_mut().get_or_insert(e); vec![] }
        None => vec![],
    };
    let made = make_place_names(project, id, &mut rng, PlaceOpts {
        count, real: Some(real).filter(|r| truthy(Some(*r))), taken: &mut taken, country,
        founders_at: founders.is_some().then_some(&at as &dyn Fn(&Rc<NameState>) -> Vec<Founder>), transfers: None, named_like: None,
    })?;
    match failed.into_inner() { Some(e) => Err(e), None => Ok(made) }
}

/// `namingCustoms` of the family with the language's own history laid over it, from the chart alone: `seeds` and
/// `genitive` are by language id. Err("need a,b") names the languages whose word order it has not been told.
pub fn customs_from(model: &NamingModel, chart: &[Value], seeds: &Value, genitive: &Value, id: &str, year: f64) -> Result<Value, Vec<String>> {
    let need: RefCell<Vec<String>> = RefCell::default();
    let seed_of = |lang: &str| -> Value { seeds.get(lang).filter(|s| !s.is_null()).cloned().unwrap_or_else(|| json!(lang)) };
    let possessor_first = |lang: &str| match genitive.get(lang) {
        Some(g) => g == "GenN",
        None => { let mut n = need.borrow_mut(); if !n.iter().any(|x| x == lang) { n.push(lang.to_string()); } false }
    };
    let own = naming::customs_of(model, id, year, &CustomsOpts { seed_of: &seed_of, possessor_first: &possessor_first, contact: true });
    let own_genitive = genitive.get(id).and_then(|g| g.as_str());
    if genitive.get(id).is_none() { possessor_first(id); }
    let missing = need.into_inner();
    if !missing.is_empty() { return Err(missing); }
    let lang_key = chart.iter().find(|l| l["id"] == id).and_then(|l| l.get("uid")).filter(|u| !u.is_null()).cloned().unwrap_or_else(|| json!(id));
    let family_seed = seed_of(id);
    let family_seed: &dyn JsStr = &family_seed;
    let mut merged = people::naming_customs(family_seed, &lang_key, own_genitive).to_value();
    if let Some(own) = own {
        for (k, v) in own.to_value().as_object().into_iter().flatten() { merged[k] = v.clone(); }
    }
    Ok(merged)
}

/// What a build of many countries adds: names already taken (grown by the call), a colony's homelands, a habit to follow.
pub struct Across<'a> { pub taken: &'a mut crate::fx::IndexMap<String, String>, pub transfers: Option<&'a Value>, pub named_like: Option<&'a str> }

/// `makePlaceNames` for one language: `count` of its town names, biggest first. `real` is data/real-toponymy.json.
pub fn places(w: &World, id: &str, seed: &[&str], count: f64, real: &Value, country: Option<&str>, founders: Option<Founders>, across: Across) -> Result<PlaceNames, String> {
    let family = w.project_in_world(id).ok_or_else(|| format!("no language {id:?}"))?;
    let names = Names { family, states: RefCell::default(), failed: RefCell::default() };
    let mut rng = crate::rng::derive(seed);
    let failed: RefCell<Option<String>> = RefCell::default();
    let at = |st: &Rc<NameState>| match founders.as_ref().map(|f| founders_at(st, f)) {
        Some(Ok(list)) => list,
        Some(Err(e)) => { failed.borrow_mut().get_or_insert(e); vec![] }
        None => vec![],
    };
    let made = make_place_names(&names, id, &mut rng, PlaceOpts {
        count, real: Some(real).filter(|r| truthy(Some(*r))), taken: across.taken, country,
        founders_at: founders.is_some().then_some(&at as &dyn Fn(&Rc<NameState>) -> Vec<Founder>), transfers: across.transfers, named_like: across.named_like,
    })?;
    match names.failed.into_inner().or(failed.into_inner()) { Some(e) => Err(e), None => Ok(made) }
}

/// A language's family as the name functions walk it.
fn family_names(w: &World, id: &str) -> Result<Names, String> {
    let family = w.project_in_world(id).ok_or_else(|| format!("no language {id:?}"))?;
    Ok(Names { family, states: RefCell::default(), failed: RefCell::default() })
}
fn checked<T>(names: &Names, v: T) -> Result<T, String> { match names.failed.borrow_mut().take() { Some(e) => Err(e), None => Ok(v) } }

/// `generateNames` for one language from one stream.
pub fn generated(w: &World, id: &str, seed: &[&str], count: f64, kind: Option<&str>) -> Result<Vec<Name>, String> {
    let names = family_names(w, id)?;
    let state = names.state_of(id);
    let mut rng = crate::rng::derive(seed);
    let out = state.map_or(vec![], |st| generate_names(&st, &mut rng, count, kind, None));
    checked(&names, out)
}

/// Up to `count` names coined in `ancestor` and inherited into `id`, from one stream (six draws a name at most).
pub fn coined(w: &World, id: &str, ancestor: &str, seed: &[&str], count: usize, kind: Option<&str>) -> Result<Vec<CoinedName>, String> {
    let names = family_names(w, id)?;
    let mut rng = crate::rng::derive(seed);
    let mut out = vec![];
    for _ in 0..count * 6 {
        if out.len() >= count { break; }
        if let Some(n) = coin_at(&names, id, ancestor, &mut rng, kind, None)? { out.push(n); }
    }
    checked(&names, out)
}

/// `identifyLanguage` among one family's languages.
pub fn identify(w: &World, text: &str, ids: &[String]) -> Result<Vec<Identified>, String> {
    let Some(first) = ids.first() else { return Ok(vec![]) };
    let names = family_names(w, first)?;
    let out = identify_language(text, &names, ids).0;
    checked(&names, out)
}
