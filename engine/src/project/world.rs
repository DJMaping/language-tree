//! scripts/world.js: every family's project, and any language of any family as it stood in a year. A family's full
//! project asks its donors in other families of the world (one step of contact: a donor is derived in its own
//! family's donor project, without that family's foreign contact).
use super::evolve::{nn, numv, tn};
use super::state::{PState, F};
use super::{Inputs, Project, Resolver};
use crate::features::parse_word;
use crate::js::JsStr;
use crate::phonology::romanise::build_romanisation;
use crate::types::{Entry, Inventory, Ph};
use serde_json::{json, Map, Value};
use std::cell::RefCell;
use crate::fx::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::rc::{Rc, Weak};
use std::sync::Arc;

/// Reads a data file by its path in the repository (`data/languages.json`): the disk, or what a host handed in.
pub type Reader = Rc<dyn Fn(&str) -> Option<String>>;

/// What the native build takes from its environment, and a host hands in.
#[derive(Default, Clone)]
pub struct WorldOpts {
    /// ANDAH_NO_CACHE: nothing kept is read or written.
    pub no_cache: bool,
    /// ANDAH_CACHE_STAMPS: `{ engine, families: { key: fingerprint } }` (scripts/fingerprint.js), without which no store is read.
    pub stamps: Option<Rc<Value>>,
}

pub struct World {
    pub root: PathBuf,
    read: Reader,
    opts: WorldOpts,
    pub doc: Value,
    pub configs: Map<String, Value>,
    by_id: HashMap<String, usize>,
    evidence: Value,
    pinned: HashSet<String>,
    pub inputs: Inputs,
    full: RefCell<HashMap<String, Rc<Project>>>,
    donors: RefCell<HashMap<String, Rc<Project>>>,
    in_flight: RefCell<HashSet<String>>,
    store_files: RefCell<HashMap<String, Option<Rc<Value>>>>,
    own_files: RefCell<HashMap<String, Option<Rc<Value>>>>,
    /// per family, once this world shares its sound changes with others ([`World::give_edges`])
    shared: RefCell<Option<HashMap<String, super::SharedEdges>>>,
    lastnu_cache: RefCell<Option<Rc<PState>>>,
    me: RefCell<Weak<World>>,
}

fn read_json(read: &Reader, rel: &str) -> Option<Value> { serde_json::from_str(&read(rel)?).ok() }

impl World {
    /// `worldOf()`, reading the data files under `root` (the repository).
    pub fn load(root: &Path) -> Rc<World> {
        // ANDAH_CHART: another chart in place of data/languages.json, as scripts/world.js
        let chart = std::env::var("ANDAH_CHART").ok().filter(|p| !p.is_empty());
        let base = root.to_path_buf();
        let read: Reader = Rc::new(move |rel: &str| {
            if rel == "data/languages.json" { if let Some(c) = &chart { return std::fs::read_to_string(c).ok(); } }
            std::fs::read_to_string(base.join(rel)).ok()
        });
        let opts = WorldOpts {
            no_cache: std::env::var("ANDAH_NO_CACHE").is_ok_and(|v| !v.is_empty()),
            stamps: std::env::var("ANDAH_CACHE_STAMPS").ok().and_then(|p| std::fs::read_to_string(p).ok()).and_then(|t| serde_json::from_str::<Value>(&t).ok()).map(Rc::new),
        };
        Self::load_with(root, read, opts)
    }

    /// A world from data files a host hands in (the app's WebAssembly), the same files `load` reads from disk.
    pub fn load_with(root: &Path, read: Reader, opts: WorldOpts) -> Rc<World> {
        let doc = read_json(&read, "data/languages.json").unwrap_or_else(|| json!({"languages": []}));
        let configs = read_json(&read, "data/lang-config.json").and_then(|v| v.as_object().cloned()).unwrap_or_default();
        let langs = doc["languages"].as_array().cloned().unwrap_or_default();
        let by_id = langs.iter().enumerate().map(|(i, l)| (l.get("id").map(|v| v.js_str()).unwrap_or_default(), i)).collect();
        let evidence = read_json(&read, "data/evidence.json").and_then(|e| e.get("families").cloned()).filter(|v| !v.is_null()).unwrap_or(json!({}));
        let pinned = read_json(&read, "data/lang/index.json").and_then(|i| i.get("pinned").and_then(|p| p.as_array()).cloned()).unwrap_or_default()
            .iter().map(|v| v.js_str()).collect();
        let environment = read_json(&read, "data/canon/environment.json").map(|env| {
            let mut m = env.as_object().cloned().unwrap_or_default();
            if let Some(g) = read_json(&read, "data/history/ground.json") { m.insert("ground".into(), g.get("languages").filter(|v| truthy(v)).cloned().unwrap_or(json!({}))); }
            if let Some(p) = read_json(&read, "data/history/positions.json") { m.insert("positions".into(), p.get("languages").filter(|v| truthy(v)).cloned().unwrap_or(json!({}))); }
            Value::Object(m)
        });
        let inputs = Inputs {
            lastnu: read_json(&read, "data/lastnu.json").filter(|v| !v.is_null()).map(Rc::new),
            contact: read_json(&read, "data/history/contact.json").filter(|v| !v.is_null()).map(Rc::new),
            contact_typology: read_json(&read, "data/history/contact-typology.json").and_then(|v| nn(v.get("languages")).cloned()).map(Rc::new),
            domestication: read_json(&read, "data/canon/domestication.json").filter(|v| !v.is_null()).map(Rc::new),
            environment: environment.map(Rc::new),
            faiths: read_json(&read, "data/history/script-history.json").and_then(|v| nn(v.get("faiths")).cloned()).map(Rc::new),
            dialects: read_json(&read, "data/history/dialects.json").filter(|v| !v.is_null()).map(Rc::new),
            trade_words: Default::default(),
        };
        let w = Rc::new(World {
            root: root.to_path_buf(), read, opts, doc, configs, by_id, evidence, pinned, inputs,
            full: Default::default(), donors: Default::default(), in_flight: Default::default(), store_files: Default::default(), own_files: Default::default(), shared: Default::default(), lastnu_cache: Default::default(), me: Default::default(),
        });
        *w.me.borrow_mut() = Rc::downgrade(&w);
        w
    }

    fn langs(&self) -> &Vec<Value> { self.doc["languages"].as_array().expect("languages") }
    pub fn node(&self, id: &str) -> Option<&Value> { self.by_id.get(id).map(|&i| &self.langs()[i]) }
    pub fn root_of<'a>(&'a self, l: &'a Value) -> &'a Value {
        let mut c = l;
        let mut seen = 0;
        while let Some(p) = tn(c.get("parentId")).and_then(|p| self.node(&p.js_str())) { c = p; seen += 1; if seen > 10_000 { break; } }
        c
    }
    fn root_id_of(&self, l: &Value) -> String { self.root_of(l).get("id").map(|v| v.js_str()).unwrap_or_default() }

    /// A config key's root (the key is a root's id, or a renamed root's `uid`).
    pub fn root_of_key(&self, key: &str) -> Option<String> {
        let n = self.node(key).or_else(|| self.langs().iter().find(|l| l.get("uid").and_then(|u| u.as_str()) == Some(key)))?;
        Some(self.root_id_of(n))
    }
    /// `familyOfLang(langId)`: its config key and its root.
    pub fn family_of_lang(&self, lang_id: &str) -> Option<(String, String)> {
        let node = self.node(lang_id)?;
        let root = self.root_of(node);
        let rid = root.get("id").map(|v| v.js_str()).unwrap_or_default();
        let key = if self.configs.contains_key(&rid) { rid.clone() } else {
            let uid = root.get("uid").map(|v| v.js_str())?;
            if self.configs.contains_key(&uid) { uid } else { return None }
        };
        Some((key, rid))
    }
    /// The config keys, as the parity export orders them by default (smallest family first).
    pub fn family_keys(&self) -> Vec<String> {
        let mut keys: Vec<String> = self.configs.keys().filter(|k| !k.starts_with('_') && self.root_of_key(k).is_some()).cloned().collect();
        let size = |k: &str| { let r = self.root_of_key(k).unwrap(); self.langs().iter().filter(|l| self.root_id_of(l) == r).count() };
        keys.sort_by(|a, b| size(a).cmp(&size(b)).then_with(|| crate::js::cmp16(a, b)));
        keys
    }
    pub fn tree_of(&self, root_id: &str) -> Vec<Value> { self.langs().iter().filter(|l| self.root_id_of(l) == root_id).cloned().collect() }

    fn sidecar_of(&self, key: &str) -> Value {
        if self.pinned.contains(key) { read_json(&self.read, &format!("data/lang/{}.lang.json", key)).unwrap_or(json!({})) } else { json!({}) }
    }

    /// A new project of a family (`createProject` as world.js calls it), asking `resolve` for foreign donors.
    pub fn make_project(&self, key: &str, root_id: &str, resolve: Option<Resolver>) -> Project {
        let tree = self.tree_of(root_id);
        let names: Vec<String> = tree.iter().map(|l| l.get("name").map(|n| n.js_str()).unwrap_or_else(|| "undefined".into())).collect();
        let mut config = self.configs.get(key).and_then(|c| c.as_object()).cloned().unwrap_or_default();
        config.insert("rootId".into(), json!(root_id));
        config.insert("presentYear".into(), self.doc["config"].get("presentYear").cloned().unwrap_or(Value::Null));
        if self.doc["config"].get("presentYear").is_none() { config.shift_remove("presentYear"); }
        let borrowings = self.doc.get("borrowings").and_then(|b| b.as_array()).cloned().unwrap_or_default();
        let cities: Vec<String> = self.evidence.get(key).and_then(|e| e.get("cities")).and_then(|c| c.as_array()).map(|a| a.iter().map(|x| x.js_str()).collect()).unwrap_or_default();
        Project::new(tree, names, &config, self.sidecar_of(key), &borrowings, cities, resolve, self.inputs.clone())
    }

    /// `projectOfFamily(fam, full)`.
    pub fn project_of_family(&self, key: &str, root_id: &str, full: bool) -> Rc<Project> {
        let cache = if full { &self.full } else { &self.donors };
        if let Some(p) = cache.borrow().get(key) { return p.clone(); }
        let resolve = if full { Some(self.donors_for(root_id)) } else { None };
        let p = Rc::new(self.make_project(key, root_id, resolve));
        p.use_stores(self.stores_of(key, full));
        if let Some(s) = self.shared.borrow_mut().as_mut() { p.share_edges(s.entry(key.to_string()).or_default().clone()); }
        cache.borrow_mut().insert(key.to_string(), p.clone());
        p
    }

    /// A family's stores (data/cache/changesets/<family>.json, scripts/cs-cache.js readFamilyCache): its sound changes
    /// while the engine is the one they were made by, its contact while the family's fingerprint holds too. The
    /// engine's and the families' fingerprints are scripts/fingerprint.js's, handed in as ANDAH_CACHE_STAMPS (a file:
    /// `{ engine, families: { key: fingerprint } }`); without it, or with ANDAH_NO_CACHE, nothing is reused.
    fn stores_of(&self, key: &str, full: bool) -> Option<super::cache::Stored> {
        if self.opts.no_cache { return None; }
        let stamps = self.stamps()?;
        let file = self.store_file(key)?;
        if file.get("engine") != stamps.get("engine") { return None; }
        let fp_ok = full && stamps.get("families").and_then(|f| f.get(key)).is_some_and(|fp| file.get("fingerprint") == Some(fp));
        let edges = file.clone();
        let events = if fp_ok { Some(file) } else { None };
        // Rust's own (relics, modern words, a donor project's contact): kept while the whole world and this build are
        let own = self.own_file(key).and_then(|o| o.get(if full { "full" } else { "donor" }).cloned());
        Some(Rc::new(move |k: &str, kind: &str| match kind {
            "edge" => edges.get("edges").and_then(|e| e.get(k)).cloned(),
            "own" => own.as_ref().and_then(|o| o.get(k)).cloned(),
            _ => events.as_ref().and_then(|f| f.get("events")).and_then(|e| e.get(k)).cloned(),
        }))
    }

    /// The stamp Rust's own store is kept under: every family's fingerprint and the engine's (ANDAH_CACHE_STAMPS), and
    /// this build of the Rust engine. A change anywhere makes it anew: the trade languages that lend modern words, and a
    /// dialect's relics, reach beyond what one family's fingerprint covers.
    fn world_stamp(&self) -> Option<String> {
        let s = self.stamps()?;
        Some(format!("{}.{}", super::cache::sign(&crate::js::stringify(&s)), env!("ANDAH_RUST_STAMP")))
    }

    fn own_file(&self, key: &str) -> Option<Rc<Value>> {
        let w = self.world_stamp()?;
        if let Some(f) = self.own_files.borrow().get(key) { return f.clone(); }
        let f = read_json(&self.read, &format!("data/cache/rust/{}.json", key)).filter(|f| f.get("world").and_then(|v| v.as_str()) == Some(w.as_str())).map(Rc::new);
        self.own_files.borrow_mut().insert(key.to_string(), f.clone());
        f
    }

    fn stamps(&self) -> Option<Rc<Value>> { self.opts.stamps.clone() }

    /// data/cache/changesets/<family>.json, read once for the full project and the donor project alike.
    fn store_file(&self, key: &str) -> Option<Rc<Value>> {
        if let Some(f) = self.store_files.borrow().get(key) { return f.clone(); }
        let mut lap = super::evolve::Lap::new();
        let f = read_json(&self.read, &format!("data/cache/changesets/{}.json", key)).map(Rc::new);
        lap.at("cache: read file");
        self.store_files.borrow_mut().insert(key.to_string(), f.clone());
        f
    }

    /// What this run put in Rust's own store, added to what is kept: each family's file as it should now be
    /// (data/cache/rust/<family>.json), for the families that gained something.
    pub fn own_updates(&self) -> Vec<(String, Value)> {
        if self.opts.no_cache { return vec![]; }
        let Some(world) = self.world_stamp() else { return vec![] };
        let mut keys: Vec<String> = self.full.borrow().keys().chain(self.donors.borrow().keys()).cloned().collect();
        keys.sort(); keys.dedup();
        let mut res = vec![];
        for key in keys {
            let full = self.full.borrow().get(&key).map(|p| p.generated_own()).unwrap_or_default();
            let donor = self.donors.borrow().get(&key).map(|p| p.generated_own()).unwrap_or_default();
            if full.is_empty() && donor.is_empty() { continue; }
            let old = self.own_file(&key);
            let mut out = json!({"world": world, "full": old.as_ref().and_then(|o| o.get("full").cloned()).unwrap_or(json!({})),
                "donor": old.as_ref().and_then(|o| o.get("donor").cloned()).unwrap_or(json!({}))});
            for (k, v) in full { out["full"].as_object_mut().unwrap().insert(k, v); }
            for (k, v) in donor { out["donor"].as_object_mut().unwrap().insert(k, v); }
            res.push((key, out));
        }
        res
    }

    /// The sound changes, contact and species this world worked out afresh, per family, in the shape the JS engine
    /// keeps them (data/cache/changesets/<family>.json, scripts/cs-cache.js; PUT /api/cache/changesets): `{ key: {
    /// edges, events } }`. Edges from the full and the donor projects alike (a sound change is the same whichever
    /// asked for it); events only from the full project, whose contact is the one the store keeps. Only while the
    /// stamps hold, as the stores are read.
    pub fn store_updates(&self) -> Vec<(String, Value)> {
        if self.opts.no_cache || self.stamps().is_none() { return vec![]; }
        let mut keys: Vec<String> = self.full.borrow().keys().chain(self.donors.borrow().keys()).cloned().collect();
        keys.sort(); keys.dedup();
        let mut res = vec![];
        for key in keys {
            let mut edges = Map::new();
            if let Some(p) = self.donors.borrow().get(&key) { if let Value::Object(m) = p.generated_edges() { edges.extend(m); } }
            if let Some(p) = self.full.borrow().get(&key) { if let Value::Object(m) = p.generated_edges() { edges.extend(m); } }
            let events = self.full.borrow().get(&key).map(|p| p.generated_events()).unwrap_or(json!({}));
            if edges.is_empty() && events.as_object().is_none_or(|m| m.is_empty()) { continue; }
            res.push((key, json!({ "edges": Value::Object(edges), "events": events })));
        }
        res
    }

    /// Sound changes other worlds of the same chart made (`[[family, key, { sig, cs }]]`, as `fresh_edges` gives them;
    /// each is used only for the very edge its signature names). To be called, if with none, before anything is
    /// derived: from then on this world notes its own for the others.
    pub fn give_edges(&self, all: &Value) -> Result<(), String> {
        let mut shared = self.shared.borrow_mut();
        let shared = shared.get_or_insert_with(Default::default);
        for x in all.as_array().ok_or("edges: a list")? {
            let (Some(fam), Some(key)) = (x[0].as_str(), x[1].as_str()) else { return Err("edges: [family, key, edge]".into()) };
            shared.entry(fam.to_string()).or_default().borrow_mut().entry(key.to_string()).or_default().push(x[2].clone());
        }
        Ok(())
    }
    /// Those this world made since last asked.
    pub fn fresh_edges(&self) -> Value {
        let mut out = vec![];
        for projects in [&self.donors, &self.full] {
            for (fam, p) in projects.borrow().iter() { out.extend(p.take_fresh_edges().into_iter().map(|(k, v)| json!([fam, k, v]))); }
        }
        Value::Array(out)
    }

    /// Writes `own_updates` to disk (native).
    pub fn save_stores(&self) {
        for (key, out) in self.own_updates() {
            let dir = self.root.join("data/cache/rust");
            let _ = std::fs::create_dir_all(&dir);
            let tmp = dir.join(format!("{}.json.tmp", key));
            if std::fs::write(&tmp, serde_json::to_string(&out).unwrap()).is_ok() { let _ = std::fs::rename(&tmp, dir.join(format!("{}.json", key))); }
        }
    }

    /// `donorsFor(rootId)`: any language of another family as it stood in a year, from its donor project.
    pub fn donors_for(&self, root_id: &str) -> Resolver {
        let me = self.me.borrow().clone();
        let root_id = root_id.to_string();
        Rc::new(move |lang_id: &str, year: f64| {
            let Some(w) = me.upgrade() else { return Ok(None) };
            let Some((key, rid)) = w.family_of_lang(lang_id) else { return Ok(None) };
            if rid == root_id { return Ok(None); }
            let flight = format!("{}@{}", lang_id, crate::js::num_to_string(year));
            if w.in_flight.borrow().contains(&flight) { return Ok(None); }
            w.in_flight.borrow_mut().insert(flight.clone());
            let p = w.project_of_family(&key, &rid, false);
            let out = p.lineage_at_year(lang_id, year);
            w.in_flight.borrow_mut().remove(&flight);
            out
        })
    }

    /// `projectInWorld(langId)`.
    pub fn project_in_world(&self, lang_id: &str) -> Option<Rc<Project>> {
        let (key, rid) = self.family_of_lang(lang_id)?;
        Some(self.project_of_family(&key, &rid, true))
    }

    /// Lets go of a family's full project (every state it holds): a build done with one family makes room for the next.
    /// What it worked out for the stores goes with it, so save those first.
    pub fn release_family(&self, lang_id: &str) {
        if let Some((key, _)) = self.family_of_lang(lang_id) { self.full.borrow_mut().remove(&key); }
    }

    /// `stateInWorld(langId, year)`; Lastnu as it was built.
    pub fn state_in_world(&self, lang_id: &str, year: f64) -> Result<Option<Rc<PState>>, String> {
        if lang_id == "lastnu" { return Ok(self.lastnu_state()); }
        match self.project_in_world(lang_id) { Some(p) => p.lineage_at_year(lang_id, year), None => Ok(None) }
    }

    /// A language's state at the end of its life (the project's `stateOf`), or Lastnu.
    pub fn end_state(&self, lang_id: &str) -> Result<Option<Rc<PState>>, String> {
        if lang_id == "lastnu" { return Ok(self.lastnu_state()); }
        match self.project_in_world(lang_id) { Some(p) => p.state_of(lang_id), None => Ok(None) }
    }

    /// `lastnuState()` (world.js): Lastnu as scripts/build-lastnu.js built it.
    pub fn lastnu_state(&self) -> Option<Rc<PState>> {
        if let Some(s) = self.lastnu_cache.borrow().as_ref() { return Some(s.clone()); }
        let l = self.inputs.lastnu.as_ref()?.get("language").filter(|v| truthy(v))?.clone();
        let parse = |ipa: &Value| -> Vec<Ph> { parse_word(&ipa.js_str()).map(|w| w.into_iter().map(Arc::new).collect()).unwrap_or_default() };
        let list = |k: &str| -> Vec<Ph> { l.get(k).and_then(|v| v.as_array()).into_iter().flatten().flat_map(|x| parse(x)).collect() };
        let inventory = Inventory { consonants: list("consonants"), vowels: list("vowels"), counts: None, rest: Default::default() };
        let romanisation = Rc::new(build_romanisation(&inventory.consonants, &inventory.vowels, None));
        let entries: Vec<Value> = l.get("entries").and_then(|v| v.as_array()).cloned().unwrap_or_default();
        let mut by_id: HashMap<String, (String, String)> = HashMap::default();
        let mut out: Vec<Entry> = vec![];
        for e in &entries {
            let mut m = e.as_object().cloned().unwrap_or_default();
            let ipa = m.get("ipa").cloned().unwrap_or(Value::Null);
            m.insert("form".into(), serde_json::to_value(parse(&ipa)).unwrap());
            for (k, v) in [("retired", json!(false)), ("paradigm", json!(false)), ("wider", json!(false)), ("irregular", json!(false)), ("derivedFrom", Value::Null)] { m.insert(k.into(), v); }
            by_id.insert(m.get("id").map(|v| v.js_str()).unwrap_or_default(), (m.get("gloss").map(|v| v.js_str()).unwrap_or_default(), ipa.js_str()));
            match serde_json::from_value::<Entry>(Value::Object(m)) { Ok(x) => out.push(x), Err(_) => continue }
        }
        let classes: Map<String, Value> = l["paradigm"]["classes"].as_object().cloned().unwrap_or_default().into_iter().map(|(k, c)| {
            let mut m = c.as_object().cloned().unwrap_or_default();
            let ex = c.get("exemplarId").map(|v| v.js_str()).and_then(|id| by_id.get(&id).cloned());
            m.insert("exemplarGloss".into(), json!(ex.as_ref().map(|x| x.0.clone()).unwrap_or_default()));
            m.insert("exemplarForm".into(), json!(ex.as_ref().map(|x| x.1.clone()).unwrap_or_default()));
            let cells: Map<String, Value> = c.get("cells").and_then(|v| v.as_object()).cloned().unwrap_or_default().into_iter()
                .map(|(cell, ipa)| (cell, json!({"form": serde_json::to_value(parse(&ipa)).unwrap(), "ipa": ipa}))).collect();
            m.insert("cells".into(), Value::Object(cells));
            (k, Value::Object(m))
        }).collect();
        let mut st = PState::new();
        st.set("langId", F::str("lastnu"));
        st.set("isProto", F::bool(false));
        st.set("parentId", F::null());
        st.set("node", F::null());
        st.set("inventory", F::Inv(Rc::new(inventory)));
        st.set("phonotactics", F::j(l.get("phonotactics").cloned().unwrap_or(Value::Null)));
        st.set("romanisation", F::Rom(romanisation.clone()));
        st.set("phonemicRomanisation", F::Rom(romanisation));
        st.set("spellings", F::null());
        st.set("orthographyFrozen", F::bool(false));
        st.set("entries", F::Entries(Rc::new(out)));
        st.set("histories", F::Hist(Rc::new(Default::default())));
        st.set("paradigm", F::j(json!({"categories": l["paradigm"]["categories"].clone(), "classes": classes})));
        st.set("syntax", F::j(l.get("syntax").cloned().unwrap_or(Value::Null)));
        st.set("changeSet", F::null());
        st.set("stats", F::null());
        st.set("constructed", F::bool(true));
        let st = Rc::new(st);
        *self.lastnu_cache.borrow_mut() = Some(st.clone());
        let _ = numv;
        Some(st)
    }
}

fn truthy(v: &Value) -> bool { crate::types::truthy(Some(v)) }
