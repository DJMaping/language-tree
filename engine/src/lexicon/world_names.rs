//! People's names, naming customs and place names asked of the world by language id: the adapter between the
//! project's states and what lexicon/{people,naming,placenames} read.
use crate::fx::HashMap;
use crate::js::JsStr;
use crate::lexicon::calendar::StateView;
use crate::lexicon::names::{Edge, NameState, Node, Project};
use crate::lexicon::naming::{self, CustomsOpts, NamingModel};
use crate::lexicon::people::{self, NamingCustoms, PeopleOpts, Person};
use crate::lexicon::placenames::{entry_id, make_place_names, Founder, FormId, PlaceNames, PlaceOpts};
use crate::project::state::{PState, F};
use crate::project::world::World;
use crate::project::Project as Family;
use crate::types::{truthy, Rule};
use serde_json::{json, Value};
use std::cell::RefCell;
use std::rc::Rc;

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

/// Who founds a town: `count` people of the stage it was coined in, seeded `seed|<stage>`.
pub struct Founders<'a> { pub customs: &'a Value, pub count: f64, pub year: f64, pub seed: &'a str }

fn founders_at(st: &Rc<NameState>, f: &Founders) -> Result<Vec<Founder>, String> {
    let sv = StateView {
        entries: &st.entries, pt: st.phonotactics.clone(), romanisation: st.romanisation.clone(),
        adjective: st.syntax_str("adjective").map(String::from), genitive: st.syntax_str("genitive").map(String::from),
    };
    let opts = PeopleOpts { count: Some(f.count), sex: None, year: Some(f.year), seed: Some(format!("{}|{}", f.seed, st.lang_id)) };
    Ok(people::make_people(&sv, &NamingCustoms::from_value(f.customs), &opts)?
        .into_iter()
        .filter(|p| !p.given.form.is_empty())
        .map(|p| Founder { form_id: p.given.entry.map_or(FormId::Fresh, |i| entry_id(st, i)), form: p.given.form, spelling: p.given.spelling, family: p.family.map(|n| (n.spelling, n.ipa)) })
        .collect())
}

/// `makePlaceNames` for one language: `count` of its town names, biggest first. `real` is data/real-toponymy.json.
pub fn places(w: &World, id: &str, seed: &[&str], count: f64, real: &Value, country: Option<&str>, founders: Option<Founders>) -> Result<PlaceNames, String> {
    let family = w.project_in_world(id).ok_or_else(|| format!("no language {id:?}"))?;
    let names = Names { family, states: RefCell::default(), failed: RefCell::default() };
    let mut rng = crate::rng::derive(seed);
    let mut taken = Default::default();
    let failed: RefCell<Option<String>> = RefCell::default();
    let at = |st: &Rc<NameState>| match founders.as_ref().map(|f| founders_at(st, f)) {
        Some(Ok(list)) => list,
        Some(Err(e)) => { failed.borrow_mut().get_or_insert(e); vec![] }
        None => vec![],
    };
    let made = make_place_names(&names, id, &mut rng, PlaceOpts {
        count, real: Some(real).filter(|r| truthy(Some(*r))), taken: &mut taken, country,
        founders_at: founders.is_some().then_some(&at as &dyn Fn(&Rc<NameState>) -> Vec<Founder>), transfers: None, named_like: None,
    })?;
    match names.failed.into_inner().or(failed.into_inner()) { Some(e) => Err(e), None => Ok(made) }
}
