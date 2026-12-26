//! Rendering (translate.js lines 2432-3332): an analysis said in one language, word by word, with its endings, its
//! order, its articles, classifiers, moods and evidentials.
//!
//! The analysis is the JS objects as they are (`V`); the words made are `W`, objects of their own that are changed in
//! place and compared by identity as the JS's are (`words.indexOf(head)`, `front.includes(w)`).
use super::data::{eng, Prep};
use crate::jo;
use super::lex::DERIVED;
use super::re::{capitalised as capitalised_words, rf1, rl, rl1, test};
use super::state::TState;
use super::v::{Arr, Obj, V};
use super::words::read_gloss;
use crate::features::word_to_ipa;
use crate::js::{num_to_string, JsStr};
use crate::lexicon::calendar::Named;
use crate::morphology::classifiers::{by_id, classifier_of, classifier_word};
use crate::morphology::evidentials::{choose_term, describe_evidentials};
use crate::morphology::grammaticalisation::reduce;
use crate::morphology::moods::{cell_label, command_cell, describe_moods, irrealis_cell, prohibitive_form};
use crate::morphology::paradigm::is_mood_cell;
use crate::morphology::{articles::describe_articles, pronouns::describe_pronouns};
use crate::phonology::phonotactics::repair_hiatus;
use crate::rng::derive;
use crate::syntax::parameters::order_of;
use crate::text::sentence::inflect;
use crate::types::{truthy, DerivedFrom, Entry, Ph};
use crate::fx::{IndexMap, IndexSet};
use serde_json::Value;
use std::cell::RefCell;
use std::rc::Rc;

// ---------------------------------------------------------------------------------------------------------------
// The words made
// ---------------------------------------------------------------------------------------------------------------

/// A word as the translator makes it: `{ form, ipa, spelling, gloss, entryId, ... }`, `form` first (every way of
/// making one sets it first, and every copy spreads from one).
#[derive(Clone, Debug)]
pub struct W(pub Rc<RefCell<WD>>);
#[derive(Clone, Debug, Default)]
pub struct WD { pub form: Option<Vec<Ph>>, pub m: IndexMap<String, V> }

impl W {
    fn new(form: Option<Vec<Ph>>, kv: Vec<(&str, V)>) -> W {
        let mut m = IndexMap::default();
        for (k, v) in kv { m.insert(k.to_string(), v); }
        W(Rc::new(RefCell::new(WD { form, m })))
    }
    pub fn get(&self, k: &str) -> V { self.0.borrow().m.get(k).cloned().unwrap_or(V::U) }
    pub fn set(&self, k: &str, v: impl Into<V>) {
        let v = v.into();
        let mut d = self.0.borrow_mut();
        if let Some(x) = d.m.get_mut(k) { *x = v; } else { d.m.insert(k.to_string(), v); }
    }
    /// `w.gloss` as the string it is.
    pub fn gloss(&self) -> String { vs(&self.get("gloss")) }
    pub fn spelling(&self) -> String { vs(&self.get("spelling")) }
    pub fn ipa(&self) -> String { vs(&self.get("ipa")) }
    pub fn form(&self) -> Option<Vec<Ph>> { self.0.borrow().form.clone() }
    /// `w.form` (an array, even an empty one, is truthy)
    pub fn has_form(&self) -> bool { self.0.borrow().form.is_some() }
    pub fn set_form(&self, f: Option<Vec<Ph>>) { self.0.borrow_mut().form = f; }
    /// `{ ...w }`
    pub fn spread(&self) -> W { W(Rc::new(RefCell::new(self.0.borrow().clone()))) }
    pub fn same(&self, o: &W) -> bool { Rc::ptr_eq(&self.0, &o.0) }
    pub fn to_json(&self) -> Value {
        let d = self.0.borrow();
        let mut m = serde_json::Map::new();
        m.insert("form".into(), match &d.form { Some(f) => serde_json::to_value(f).unwrap(), None => Value::Null });
        for (k, v) in &d.m { if !v.is_undef() { m.insert(k.clone(), v.to_json()); } }
        Value::Object(m)
    }
}
fn index_of(ws: &[W], w: &W) -> Option<usize> { ws.iter().position(|x| x.same(w)) }
fn includes(ws: &[W], w: &W) -> bool { index_of(ws, w).is_some() }

// ---------------------------------------------------------------------------------------------------------------
// Little JS helpers
// ---------------------------------------------------------------------------------------------------------------

/// `${v}`
pub fn vs(v: &V) -> String {
    match v {
        V::U => "undefined".into(),
        V::Null => "null".into(),
        V::B(b) => b.to_string(),
        V::N(n) => num_to_string(*n),
        V::S(s) => s.to_string(),
        V::A(a) => a.items().iter().map(|x| if x.is_nullish() { String::new() } else { vs(x) }).collect::<Vec<_>>().join(","),
        V::O(_) => "[object Object]".into(),
    }
}
fn jv(v: &Value) -> V { V::from_json(v) }
fn nn(v: Option<&Value>) -> Option<&Value> { v.filter(|x| !x.is_null()) }
fn jget<'a>(v: Option<&'a Value>, k: &str) -> Option<&'a Value> { nn(v.and_then(|x| x.get(k))) }
fn jstr<'a>(v: Option<&'a Value>) -> Option<&'a str> { v.and_then(|x| x.as_str()) }
fn jt(v: Option<&Value>) -> bool { truthy(v) }
fn jlen(v: Option<&Value>) -> usize { v.and_then(|x| x.as_array()).map_or(0, |a| a.len()) }
fn jincludes(v: Option<&Value>, s: &str) -> bool { v.and_then(|x| x.as_array()).is_some_and(|a| a.iter().any(|x| x.as_str() == Some(s))) }
/// `String(x)` of a JSON value that may be absent (undefined)
fn jsv(v: Option<&Value>) -> String { match v { None => "undefined".into(), Some(x) => x.js_str() } }
fn strs(v: &V) -> Vec<String> { v.arr().map(|a| a.items().iter().map(vs).collect()).unwrap_or_default() }

/// `s[0].toUpperCase() + s.slice(1)`, by UTF-16 unit.
fn capitalise_first(s: &str) -> String {
    let u = crate::js::to16(s);
    if u.is_empty() { return String::new(); }
    let first = crate::js::from16(&u[..1]);
    let up: String = if (0xD800..=0xDFFF).contains(&u[0]) { first } else { first.to_uppercase() };
    up + &crate::js::from16(&u[1..])
}

fn prep_of(prep: &V) -> Prep {
    if let Some(p) = prep.as_str().and_then(|p| eng().preps.get(p)) { return p.clone(); }
    Prep { cases: vec![], adp: if prep.is_nullish() { None } else { Some(vs(prep)) }, motion_cases: None }
}
/// A Prep's adp as the JS value (a string, or null; `{cases: [], adp: undefined}` where the prep was undefined)
fn prep_adp(prep: &V, p: &Prep) -> V {
    match &p.adp { Some(a) => V::s(a), None => if prep.as_str().is_some_and(|x| eng().preps.contains_key(x)) { V::Null } else { prep.clone() } }
}

// ---------------------------------------------------------------------------------------------------------------
// Options
// ---------------------------------------------------------------------------------------------------------------

#[derive(Clone)]
struct Opts {
    missing: Rc<RefCell<IndexSet<String>>>,
    /// `{ last }`, shared by every copy; None where a relative clause set it null
    discourse: Option<Rc<RefCell<Option<String>>>>,
    polite: bool,
    we: String,
    addressee: String,
    evidence: String,
    transitive: bool,
    cases: Option<Vec<String>>,
    adp: V,
}
impl Opts {
    fn miss(&self, g: &str) { self.missing.borrow_mut().insert(g.to_string()); }
    fn with_adp(&self, adp: V) -> Opts { let mut o = self.clone(); o.adp = adp; o }
    fn with_cases(&self, cases: Option<Vec<String>>, adp: V) -> Opts { let mut o = self.clone(); o.cases = cases; o.adp = adp; o }
}

// ---------------------------------------------------------------------------------------------------------------
// Glosses, pronouns, the lexicon
// ---------------------------------------------------------------------------------------------------------------

/// A gloss as Leipzig glossing writes it: "you.SG", not "you (sg)"; "man", not "man (human)".
pub fn short_gloss(g: &str) -> String {
    if let Some(s) = eng().short.get(g) { return s.clone(); }
    rl1(g, r"\s*\([^)]*\)$", "")
}

struct Pron { gloss: String, shown: String, person: String }

/// Which pronoun the language uses (morphology/pronouns.js).
fn pronoun_for(st: &TState, pron: &V, opts: &Opts) -> Pron {
    let sys = st.cat("pronouns");
    let pg = vs(&pron.get("gloss"));
    let mut gloss = pg.clone();
    let mut shown = short_gloss(&pg);
    let mut person = match eng().person_of.get(&pg).filter(|x| !x.is_empty()) {
        Some(p) => p.clone(),
        None => { let p = pron.get("person"); if p.truthy() { vs(&p) } else { "3SG".into() } }
    };
    if gloss == "we" && jt(jget(sys, "clusivity")) {
        let incl = opts.we == "inclusive" || (opts.we != "exclusive" && pron.get("inclusive").truthy());
        if incl { gloss = "we (inclusive)".into(); shown = "we.INCL".into(); } else { shown = "we.EXCL".into(); }
    }
    if gloss == "you (sg)" && opts.polite && jt(jget(sys, "polite")) {
        gloss = "you (polite)".into();
        shown = "you.POL".into();
        person = jsv(jget(sys, "polite").and_then(|p| p.get("person")));
    }
    Pron { gloss, shown, person }
}

fn paradigm_flag(e: &Entry) -> bool { truthy(e.get("paradigm")) }

/// `lookup(state, gloss, pos)`: the entry a meaning is said with (or a word coined for it).
pub fn lookup(st: &TState, gloss: &str, pos: Option<&str>) -> Option<Rc<Entry>> {
    let mut gloss = gloss.to_string();
    if let Some(earth) = read_gloss(&gloss) { if !st.by_gloss.contains_key(&gloss) { gloss = earth.to_string(); } }
    let empty = vec![];
    let list = st.by_gloss.get(&gloss).unwrap_or(&empty);
    let find = |f: &dyn Fn(&Entry) -> bool| list.iter().find(|&&i| f(&st.entries[i])).map(|&i| st.rc[i].clone());
    if let Some(pos) = pos {
        let own = find(&|e| e.pos == pos && e.core && !e.retired() && !paradigm_flag(e)).or_else(|| find(&|e| e.pos == pos && !e.retired() && !paradigm_flag(e)));
        if own.is_some() { return own; }
    }
    find(&|e| e.core && !e.retired() && !paradigm_flag(e))
        .or_else(|| find(&|e| !e.retired() && !paradigm_flag(e)))
        .or_else(|| find(&|e| !paradigm_flag(e)))
        .or_else(|| coin_derived(st, &gloss))
}
/// lookup of a JS value: a gloss that is no string finds nothing.
fn lookup_v(st: &TState, g: &V, pos: Option<&str>) -> Option<Rc<Entry>> { g.as_str().and_then(|g| lookup(st, g, pos)) }

/// The shape an affix has in the language now.
fn affix_shape(st: &TState, key: &str) -> Option<(String, Vec<Ph>)> {
    if let Some(s) = st.shapes.borrow().get(key) { return s.clone(); }
    let ipa = |xs: &[Ph]| xs.iter().map(|p| p.ipa.as_str()).collect::<Vec<_>>().join("|");
    let mut tally: IndexMap<String, ((String, Vec<Ph>), usize)> = IndexMap::default();
    for d in &st.entries {
        let Some(df) = &d.derived_from else { continue };
        if df.affix != key || d.retired() || paradigm_flag(d) || d.form.is_empty() { continue; }
        let Some(&bi) = st.id_index.get(&df.base) else { continue };
        let b = &st.entries[bi];
        if b.form.is_empty() || b.form.len() >= d.form.len() { continue; }
        let shape = if ipa(&d.form[..b.form.len()]) == ipa(&b.form) { ("suffix".to_string(), d.form[b.form.len()..].to_vec()) }
            else if ipa(&d.form[d.form.len() - b.form.len()..]) == ipa(&b.form) { ("prefix".to_string(), d.form[..d.form.len() - b.form.len()].to_vec()) }
            else { continue };
        let k = format!("{}:{}", shape.0, ipa(&shape.1));
        let n = tally.get(&k).map_or(0, |x| x.1) + 1;
        if let Some(x) = tally.get_mut(&k) { *x = (shape, n); } else { tally.insert(k, (shape, n)); }
    }
    let mut vals: Vec<&((String, Vec<Ph>), usize)> = tally.values().collect();
    vals.sort_by(|a, b| b.1.cmp(&a.1));
    let best = vals.first().map(|x| x.0.clone());
    st.shapes.borrow_mut().insert(key.to_string(), best.clone());
    best
}

/// A word the language never made, made now as it makes such words (english.js SUFFIXES).
fn coin_derived(st: &TState, gloss: &str) -> Option<Rc<Entry>> {
    let how = DERIVED.with(|d| d.borrow().get(gloss).cloned())?;
    if let Some(c) = st.coined.borrow().get(gloss) { return c.clone(); }
    st.coined.borrow_mut().insert(gloss.to_string(), None);
    let base = lookup(st, &how.base, None);
    let mut made = None;
    if let Some(base) = base.filter(|b| !b.form.is_empty()) {
        let shape = if how.affix == "CONV" { None } else { affix_shape(st, &how.affix) };
        let form = match shape {
            None => base.form.clone(),
            Some((pos, segs)) => {
                let all: Vec<Ph> = if pos == "prefix" { segs.iter().chain(base.form.iter()).cloned().collect() } else { base.form.iter().chain(segs.iter()).cloned().collect() };
                repair_hiatus(&all, Some(&st.pt))
            }
        };
        let mut e = (*base).clone();
        e.id = format!("coined:{}", gloss);
        e.gloss = gloss.to_string();
        e.pos = how.pos.clone();
        e.ipa = word_to_ipa(&form);
        e.form = form;
        e.class = None;
        e.core = false;
        e.rest.insert("coined".into(), Value::Bool(true));
        e.derived_from = Some(DerivedFrom { base: base.id.clone(), affix: how.affix.clone(), rest: Default::default() });
        made = Some(Rc::new(e));
    }
    st.coined.borrow_mut().insert(gloss.to_string(), made.clone());
    made
}

/// The class key JS reads `classes[entry.class]` with.
fn class_key(c: &Option<Option<String>>) -> String { match c { Some(Some(c)) => c.clone(), Some(None) => "null".into(), None => "undefined".into() } }

/// `classFor` of an entry's class and part of speech.
pub fn class_for_of(st: &TState, class: &Option<Option<String>>, pos: &str) -> Option<String> {
    let classes = st.paradigm.as_ref().map(|p| &p.classes);
    let key = class_key(class);
    if classes.is_some_and(|c| c.contains_key(&key)) { return Some(key); }
    if pos == "pron" && jt(st.cat("nounClassPrefix")) { return None; }
    let kind = if pos == "v" { "v" } else if pos == "n" || pos == "pron" { "n" } else { return None };
    let classes = classes?;
    let mut best: Option<&String> = None;
    for (k, c) in classes {
        if crate::js::char_at16(k, 0) != kind { continue; }
        if best.is_none() || c.members > classes[best.unwrap()].members { best = Some(k); }
    }
    best.cloned()
}

/// The inflection class a word follows.
pub fn class_for(st: &TState, entry: &Entry) -> Option<String> { class_for_of(st, &entry.class, &entry.pos) }

/// The cell names a word's class actually has.
fn cells_of<'a>(st: &'a TState, entry: &Entry) -> Option<&'a IndexMap<String, crate::types::Cell>> {
    let cls = class_for(st, entry)?;
    st.paradigm.as_ref()?.classes.get(&cls).map(|c| &c.cells)
}
fn has_cell(st: &TState, entry: &Entry, cell: &str) -> bool { cells_of(st, entry).is_some_and(|c| c.contains_key(cell)) }

/// The class `inflect` sees: as sentence.js reads it (a non-empty string).
fn eff_class(c: &Option<Option<String>>) -> Option<&str> { match c { Some(Some(c)) if !c.is_empty() => Some(c), _ => None } }

/// `inflect({ ...entry, class }, cell, state)`
pub(crate) fn inflect_with(ss: &crate::text::sentence::SState, entry: &Entry, cls: Option<String>, cell: Option<&str>) -> Option<Vec<Ph>> {
    if eff_class(&entry.class) == cls.as_deref().filter(|c| !c.is_empty()) { return inflect(Some(entry), cell, ss); }
    let mut e = entry.clone();
    e.class = Some(cls);
    inflect(Some(&e), cell, ss)
}
pub(crate) fn inflect_as(st: &TState, entry: &Entry, cls: Option<String>, cell: Option<&str>) -> Option<Vec<Ph>> { inflect_with(&st.sstate(), entry, cls, cell) }

/// One word, inflected for a cell where it has one.
fn make_word(st: &TState, entry: &Entry, cell: Option<&str>, gloss: &str, verb: bool) -> W {
    let cell = cell.filter(|c| !c.is_empty());
    let known = cell.is_some_and(|c| has_cell(st, entry, c));
    let form = if known { inflect_as(st, entry, class_for(st, entry), cell).unwrap_or_default() } else { entry.form.clone() };
    let ipa = word_to_ipa(&form);
    let inflected = known && ipa != entry.ipa;
    let spelling = if inflected { st.spell(&form) } else { let s = st.spell_entry(entry); if s.is_empty() { st.spell(&form) } else { s } };
    let g = if known {
        let c = cell.unwrap();
        let sg = short_gloss(gloss);
        let base = if test(r"\.(SG|PL)$", c) { rl1(&sg, r"\.(SG|PL)$", "") } else { sg };
        format!("{}{}{}", base, if inflected { "-" } else { "." }, c)
    } else { short_gloss(gloss) };
    let mut kv: Vec<(&str, V)> = vec![("ipa", V::from(ipa)), ("spelling", V::from(spelling)), ("gloss", V::from(g)), ("entryId", V::s(&entry.id))];
    if verb { kv.push(("verb", V::B(true))); }
    W::new(Some(form), kv)
}
fn foreign(w: &str) -> W {
    let t = format!("⟨{}⟩", w);
    W::new(None, vec![("ipa", V::from(t.clone())), ("spelling", V::from(t.clone())), ("gloss", V::from(t)), ("missing", V::B(true))])
}
fn capitalised(w: &str) -> String { capitalised_words(w) }
fn proper(w: &str) -> W {
    W::new(None, vec![("ipa", V::s(w)), ("spelling", V::from(capitalised(w))), ("gloss", V::from(capitalised(w))), ("proper", V::B(true))])
}

/// Fuse two forms into one word (an affix).
fn fuse(st: &TState, a: &W, b: &W, gloss: &str) -> W {
    let mut all = a.form().unwrap_or_default();
    all.extend(b.form().unwrap_or_default());
    let form = repair_hiatus(&all, Some(&st.pt));
    let r = b.spread();
    r.set("ipa", word_to_ipa(&form));
    r.set("spelling", st.spell(&form));
    r.set("gloss", gloss);
    r.set_form(Some(form));
    r
}

/// The case for a relation, if this language has it in this word's class.
fn case_for(st: &TState, entry: &Entry, wanted: &[String], number: &str) -> Option<String> {
    let cells = cells_of(st, entry);
    for c in wanted {
        let k = format!("{}.{}", c, number);
        if cells.is_some_and(|m| m.contains_key(&k)) { return Some(k); }
    }
    None
}

/// The classifier a noun is counted with, as a word.
fn classifier_for(st: &TState, entry: &Entry) -> Option<W> {
    let sys = st.cat("classifiers").filter(|s| jt(Some(s)))?;
    let bi = by_id(&st.entries);
    let cls = classifier_of(Some(entry), Some(sys), Some(&bi))?;
    if cls == "SELF" { return None; }
    let w = classifier_word(&st.entries, cls).or_else(|| classifier_word(&st.entries, "GEN"))?;
    let sp = { let s = st.spell_entry(w); if s.is_empty() { st.spell(&w.form) } else { s } };
    let c = w.get("classifier");
    let gloss = if jstr(c) == Some("GEN") { "CLF".to_string() } else { format!("CLF.{}", jsv(c)) };
    Some(W::new(Some(w.form.clone()), vec![("ipa", V::s(&w.ipa)), ("spelling", V::from(sp)), ("gloss", V::from(gloss)), ("entryId", V::s(&w.id))]))
}

// ---------------------------------------------------------------------------------------------------------------
// Relative clauses
// ---------------------------------------------------------------------------------------------------------------

/// How a language makes a relative clause: `{ before, marker[, resumptive] }`. Kept per state.
pub fn relative_strategy(st: &TState) -> Obj {
    if let Some(o) = st.rel_strategy.borrow().as_ref() { return o.clone(); }
    let before = order_of(st.syntax.as_ref(), "relative").as_deref() == Some("RelN");
    let mut r = derive(&[&st.lang_id, "relative-clause"]);
    let x = r.float(0.0, 1.0);
    let y = r.float(0.0, 1.0);
    let has = |g: &str| lookup(st, g, None).is_some();
    let cases_n = jlen(st.cat("cases"));
    let how = if before {
        let marker: V = if (cases_n > 0 || jlen(st.cat("tenses")) > 0) && x < 0.75 { V::Null } else if has("that") { V::s("that") } else { V::Null };
        jo!("before": before, "marker": marker)
    } else if cases_n >= 2 && has("who") && has("which") {
        jo!("before": before, "marker": "pronoun")
    } else {
        let src = if x < 0.55 { "that" } else if x < 0.7 { "where" } else if x < 0.8 { "place" } else { "which" };
        let marker: V = if has(src) { V::s(src) } else if has("that") { V::s("that") } else { V::Null };
        let order = st.syn("order");
        jo!("before": before, "marker": marker, "resumptive": order == Some("VSO") || order == Some("VOS") || y < 0.25)
    };
    *st.rel_strategy.borrow_mut() = Some(how.clone());
    how
}

/// People, for "who" against "which" and "he" against "it" where English said "that".
fn is_person(st: &TState, np: &V) -> bool {
    let pron = np.get("pron");
    if pron.truthy() { let g = pron.get("gloss"); return !(g.as_str() == Some("it") || g.as_str() == Some("they")); }
    if np.get("proper").truthy() { return false; }
    let head = np.get("head");
    let e = lookup_v(st, &head, Some("n"));
    let h = head.as_str();
    h.is_some_and(|h| eng().s.people.contains(h)) || e.is_some_and(|e| eng().s.people_domains.contains(&e.domain))
        || test("^one who ", h.unwrap_or(""))
}

fn empty_np() -> Obj {
    jo!("det": V::Null, "num": V::Null, "quant": V::Null, "adjs": Arr::new(), "head": V::Null, "pron": V::Null, "possessor": V::Null, "plural": false,
        "and": V::Null, "proper": V::Null)
}
/// `{ ...c, obliques: [...c.obliques], interjections: [], link: null }`
fn clause_copy(c: &V) -> Obj {
    let o = match c.obj() { Some(o) => o.spread(), None => Obj::new() };
    o.set("obliques", Arr::from(c.get("obliques").arr().map(|a| a.items()).unwrap_or_default()));
    o.set("interjections", Arr::new());
    o.set("link", V::Null);
    o
}

/// A relative clause in the language: its words, with its relative word, on the side of the noun they go.
fn render_relative(st: &TState, np: &V, outer: &Opts) -> Vec<W> {
    let mut opts = outer.clone();
    opts.discourse = None;
    opts.adp = V::Null;
    opts.cases = None;
    opts.transitive = false;
    let r = np.get("rel");
    let how = relative_strategy(st);
    let c = clause_copy(&r.get("clause"));
    let human = { let h = r.get("human"); if h.is_nullish() { is_person(st, np) } else { h.truthy() } };
    let empty = empty_np();
    let stand = empty.spread();
    stand.set("head", np.get("head"));
    stand.set("pron", np.get("pron"));
    stand.set("proper", np.get("proper"));
    stand.set("plural", np.get("plural"));
    let back = empty.spread();
    back.set("pron", if np.get("plural").truthy() { jo!("gloss": "they", "person": "3PL") } else { jo!("gloss": if human { "he" } else { "it" }, "person": "3SG") });
    let pronoun = how.get("marker").as_str() == Some("pronoun");
    let rel_gloss = if r.get("word").as_str() == Some("where") { "where" } else if human { "who" } else { "which" };
    let rel_np = empty.spread();
    rel_np.set("head", rel_gloss);
    rel_np.set("plural", np.get("plural"));
    rel_np.set("relPronoun", true);
    let mut marker: Vec<W> = vec![];
    let as_rel = |ws: Vec<W>| -> Vec<W> {
        ws.iter().map(|m| { let x = m.spread(); x.set("gloss", rl1(&m.gloss(), "^(who|which|where)", "REL")); x }).collect()
    };
    let gap = r.get("gap");
    let gap = gap.as_str().unwrap_or("");
    let resumptive = how.get("resumptive").truthy();
    if gap == "subject" { c.set("subject", stand.clone()); c.set("subjectShared", true); }
    else if gap == "object" {
        if resumptive && !pronoun { c.set("object", back.clone()); } else { c.set("object", stand.clone()); c.set("objectGap", true); }
    } else if gap == "oblique" && resumptive && !pronoun {
        c.arr("obliques").push(jo!("prep": r.get("prep"), "np": back.clone()));
    } else if gap == "possessor" && pronoun {
        let owned_key = vs(&r.get("owned"));
        let owned = match c.get(&owned_key).obj() { Some(o) => o.spread(), None => Obj::new() };
        owned.set("possessor", rel_np.clone());
        let mut o2 = opts.clone();
        o2.transitive = owned_key == "subject" && c.get("object").truthy();
        marker = as_rel(render_np(st, &V::O(owned.clone()), &owned_key, &o2));
        if owned_key == "subject" { c.set("subject", owned); c.set("subjectShared", true); } else { c.set("object", owned); c.set("objectGap", true); }
    }
    let mut words = render_clause(st, &c, &opts);
    for m in r.get("more").arr().map(|a| a.items()).unwrap_or_default() {
        let mc = clause_copy(&m.get("clause"));
        if m.get("gap").as_str() == Some("subject") { mc.set("subject", stand.clone()); mc.set("subjectShared", true); }
        else { mc.set("object", stand.clone()); mc.set("objectGap", true); }
        let link = m.get("link");
        let le = lookup_v(st, &link, None);
        if let Some(le) = le { words.push(make_word(st, &le, None, &vs(&link), false)); }
        words.extend(render_clause(st, &mc, &opts));
    }
    if pronoun && gap != "possessor" {
        if gap == "subject" { let mut o2 = opts.clone(); o2.transitive = c.get("object").truthy(); marker = render_np(st, &V::O(rel_np.clone()), "subject", &o2); }
        else if gap == "object" { marker = render_np(st, &V::O(rel_np.clone()), "object", &opts); }
        else if rel_gloss == "where" { marker = lookup(st, "where", None).map(|e| vec![make_word(st, &e, None, "REL", false)]).unwrap_or_default(); }
        else {
            let prep = r.get("prep");
            let p = prep_of(&prep);
            let adp = prep_adp(&prep, &p);
            marker = render_np(st, &V::O(rel_np.clone()), "oblique", &opts.with_cases(Some(p.cases.clone()), adp));
        }
        marker = as_rel(marker);
    } else if !pronoun && how.get("marker").truthy() {
        if let Some(e) = lookup_v(st, &how.get("marker"), None) { marker = vec![make_word(st, &e, None, "REL", false)]; }
    }
    if how.get("before").truthy() { words.extend(marker); words } else { marker.extend(words); marker }
}

// ---------------------------------------------------------------------------------------------------------------
// Noun phrases
// ---------------------------------------------------------------------------------------------------------------

fn month_of<'a>(st: &'a TState, m: &V) -> Option<&'a Named> {
    let n = m.num()?;
    if n.fract() != 0.0 || n < 1.0 { return None; }
    st.months().get(n as usize - 1)
}

/// A noun phrase in a role: its words, in order.
fn render_np(st: &TState, npv: &V, role: &str, opts: &Opts) -> Vec<W> {
    let Some(_) = npv.obj() else { return vec![] };
    let np = npv;
    let syn = |k: &str| st.syn(k);
    let erg = jstr(st.cat("alignment")) == Some("erg-abs");
    let numbers_v = st.cat("numbers");
    let numbers_has = |x: &str| match numbers_v.filter(|v| jt(Some(v))) { Some(v) => jincludes(Some(v), x), None => x == "SG" };
    let sys = st.cat("classifiers").filter(|s| jt(Some(s)));
    let counted = sys.is_some() && np.get("num").truthy();
    let number = if np.get("plural").truthy() && !counted {
        if np.get("num").as_str() == Some("two") && numbers_has("DU") { "DU" } else if numbers_has("PL") { "PL" } else { "SG" }
    } else { "SG" };
    let sv = |x: &[&str]| -> Vec<String> { x.iter().map(|s| s.to_string()).collect() };
    let wanted: Vec<String> = match role {
        "subject" => if erg { if opts.transitive { sv(&["ERG"]) } else { sv(&["ABS"]) } } else { sv(&["NOM"]) },
        "object" => if erg { sv(&["ABS"]) } else { sv(&["ACC"]) },
        "recipient" => sv(&["DAT"]),
        "possessor" => sv(&["GEN"]),
        "predicate" => if erg { sv(&["ABS"]) } else { sv(&["NOM"]) },
        _ => opts.cases.clone().unwrap_or_default(),
    };

    let mut words: Vec<W> = vec![];
    let pron_v = np.get("pron");
    let pr = if pron_v.truthy() { Some(pronoun_for(st, &pron_v, opts)) } else { None };
    let head_gloss: V = match &pr { Some(p) => V::s(&p.gloss), None => np.get("head") };
    let head_number = match &pr { Some(p) => if test("PL$", &p.person) && numbers_has("PL") { "PL" } else { "SG" }, None => number };
    let mut month_used = false;
    if np.get("proper").truthy() && !head_gloss.truthy() {
        words.push(proper(&vs(&np.get("proper"))));
    } else if np.get("unknown").truthy() {
        words.push(foreign(&vs(&np.get("unknown"))));
    } else if head_gloss.truthy() {
        let hg = vs(&head_gloss);
        let mut e: Option<Rc<Entry>> = lookup(st, &hg, None);
        if let Some(x) = &e { if np.get("relPronoun").truthy() { let mut y = (**x).clone(); y.pos = "pron".into(); e = Some(Rc::new(y)); } }
        let month = if e.is_some() && np.get("month").truthy() { month_of(st, &np.get("month")) } else { None };
        if let (Some(m), Some(x)) = (month, &e) {
            if !m.missing() {
                let mut y = (**x).clone();
                y.id = format!("month:{}", vs(&np.get("month")));
                y.form = m.form.clone().unwrap();
                y.ipa = m.said.as_ref().map(|s| s.ipa.clone()).unwrap_or_default();
                y.gloss = m.meaning.replace(' ', ".");
                e = Some(Rc::new(y));
                month_used = true;
            }
        }
        match e {
            None => { opts.miss(&hg); words.push(foreign(&hg)); }
            Some(e) => {
                let mut cell = case_for(st, &e, &wanted, head_number);
                let adp_needed: V = if cell.is_none() { opts.adp.clone() } else { V::B(false) };
                if cell.is_none() { cell = case_for(st, &e, &[if erg { "ABS".to_string() } else { "NOM".to_string() }], head_number); }
                if !pron_v.truthy() && np.get("det").as_str() == Some("def") && jt(st.cat("definite")) && (cell.is_none() || test(r"^(NOM|ABS)\.", cell.as_deref().unwrap())) {
                    let def = format!("DEF.{}", head_number);
                    if has_cell(st, &e, &def) { cell = Some(def); }
                }
                let g = match &pr { Some(p) => p.shown.clone(), None => if month_used { e.gloss.clone() } else { hg.clone() } };
                let w = make_word(st, &e, cell.as_deref(), &g, false);
                w.set("head", true);
                w.set("adpNeeded", adp_needed);
                words.push(w);
            }
        }
    }
    let head: Option<W> = words.first().cloned();
    let genders = st.cat("genders");
    let head_entry: Option<&Entry> = head.as_ref().and_then(|h| { let id = h.get("entryId"); if id.truthy() { st.id_index.get(id.st()).map(|&i| &st.entries[i]) } else { None } });
    let gender: Option<String> = if jlen(genders) > 0 {
        head_entry.and_then(|he| he.get("gender").filter(|g| truthy(Some(g)))).filter(|g| genders.and_then(|a| a.as_array()).is_some_and(|a| a.contains(g))).map(|g| g.js_str())
    } else { None };
    if let (Some(gd), Some(h)) = (&gender, &head) {
        if !pron_v.truthy() { let g = h.gloss(); h.set("gloss", rf1(&g, r"^([^-.]+)", |c| format!("{}({})", c.get(1), gd))); }
    }
    let mut mods: Vec<W> = vec![];
    for a in strs(&np.get("adjs")) {
        let e = lookup(st, &a, None);
        let agree = gender.as_ref().map(|g| format!("{}.{}", g, head_number));
        mods.push(match e { Some(e) => make_word(st, &e, agree.as_deref(), &a, false), None => { opts.miss(&a); foreign(&a) } });
    }
    let word = |g: &str| -> W { match lookup(st, g, None) { Some(e) => make_word(st, &e, None, g, false), None => { opts.miss(g); foreign(g) } } };
    let clf: Option<W> = if sys.is_some() && head_entry.is_some() && !pron_v.truthy() { classifier_for(st, head_entry.unwrap()) } else { None };
    let arts = st.cat("articles");
    let article_word = |tag: &str| -> Option<W> {
        st.entries.iter().find(|x| x.get("article").and_then(|a| a.as_str()) == Some(tag) && !x.retired()).map(|e| make_word(st, e, None, tag, false))
    };
    let det = np.get("det");
    let indef_art: Option<&Value> = if det.as_str() == Some("indef") && !np.get("num").truthy() && !pron_v.truthy() { arts.and_then(|a| a.get("indefinite")) } else { None };
    let def_art: Option<&Value> = if det.as_str() == Some("def") && !np.get("dem").truthy() && !pron_v.truthy() && !np.get("proper").truthy() { arts.and_then(|a| a.get("definite")) } else { None };
    let ia = jstr(indef_art);
    let num: V = {
        let n = np.get("num");
        if !n.is_nullish() { n } else if det.as_str() == Some("indef")
            && ((jstr(jget(sys, "use")) == Some("obligatory") && clf.is_some() && ia != Some("word") && ia != Some("affix")) || ia == Some("one")) { V::s("one") } else { V::Null }
    };
    let mut num_group: Vec<W> = vec![];
    if ia == Some("word") { if let Some(a) = article_word("INDF") { num_group.push(a); } }
    if ia == Some("affix") && head.as_ref().is_some_and(|h| h.has_form()) {
        let h = head.as_ref().unwrap();
        if let Some(a) = article_word("INDF").filter(|a| a.has_form()) {
            let after = syn("numeral") == Some("NNum");
            let f = if after { fuse(st, h, &a, &format!("{}-INDF", h.gloss())) } else { fuse(st, &a, h, &format!("INDF-{}", h.gloss())) };
            h.set_form(f.form());
            h.set("ipa", f.get("ipa"));
            h.set("spelling", f.get("spelling"));
            h.set("gloss", f.get("gloss"));
        }
    }
    if np.get("howMany").truthy() { num_group.push(word("how")); }
    if np.get("approx").truthy() { num_group.push(word(&vs(&np.get("approx")))); }
    if np.get("quant").truthy() { num_group.push(word(&vs(&np.get("quant")))); }
    let num_words = |parts: &[String]| -> Vec<W> {
        if parts.len() > 1 && lookup(st, &parts.join(" "), None).is_none() { parts.iter().map(|p| word(p)).collect() } else { vec![word(&parts.join(" "))] }
    };
    if num.truthy() {
        let np_parts = np.get("numParts");
        let parts: Vec<String> = if np.get("num").same(&num) && np_parts.truthy() { strs(&np_parts) } else { vec![vs(&num)] };
        let ns = num_words(&parts);
        let n = ns.last().unwrap().clone();
        let lead: Vec<W> = ns[..ns.len() - 1].to_vec();
        match &clf {
            None => num_group.extend(ns.iter().cloned()),
            Some(clf) => {
                let clf_num = jstr(jget(sys, "order")) == Some("clf-num");
                if jt(jget(sys, "bound")) && n.has_form() && clf.has_form() {
                    if clf_num {
                        num_group.push(fuse(st, clf, &ns[0], &format!("{}-{}", clf.gloss(), ns[0].gloss())));
                        num_group.extend(ns[1..].iter().cloned());
                    } else {
                        num_group.extend(lead.iter().cloned());
                        num_group.push(fuse(st, &n, clf, &format!("{}-{}", n.gloss(), clf.gloss())));
                    }
                } else if clf_num { num_group.push(clf.clone()); num_group.extend(ns.iter().cloned()); }
                else { num_group.extend(ns.iter().cloned()); num_group.push(clf.clone()); }
            }
        }
    }
    let dem_after = syn("demonstrative") == Some("NDem");
    let num_after = syn("numeral") == Some("NNum");
    let adj_after = order_of(st.syntax.as_ref(), "adjective").as_deref() == Some("NAdj");
    let def_by_clf = clf.is_some() && jt(jget(sys, "definite")) && det.as_str() == Some("def") && !num.truthy() && !np.get("dem").truthy() && !np.get("possessor").truthy();
    let mut dem_group: Vec<W> = vec![];
    let da = jstr(def_art);
    if !def_by_clf && da == Some("word") { if let Some(a) = article_word("DEF") { dem_group = vec![a]; } }
    else if !def_by_clf && da == Some("demonstrative") { if let Some(e) = lookup(st, "that", None) { dem_group = vec![make_word(st, &e, None, "DEF", false)]; } }
    if np.get("whDet").truthy() { dem_group = vec![word(&vs(&np.get("whDet")))]; }
    if np.get("dem").truthy() {
        let d = word(&vs(&np.get("dem")));
        dem_group = match &clf {
            Some(c) if jt(jget(sys, "withDem")) && !num.truthy() => if dem_after { vec![c.clone(), d] } else { vec![d, c.clone()] },
            _ => vec![d],
        };
    }
    let def_clf: Vec<W> = if def_by_clf { vec![clf.clone().unwrap()] } else { vec![] };
    let mut ws: Vec<W> = vec![];
    if !dem_after { ws.extend(dem_group.iter().cloned()); }
    if !num_after { ws.extend(num_group.iter().cloned()); }
    if !adj_after { ws.extend(mods.iter().cloned()); }
    ws.extend(def_clf);
    if let Some(h) = &head { ws.push(h.clone()); }
    if adj_after { ws.extend(mods.iter().cloned()); }
    if num_after { ws.extend(num_group.iter().cloned()); }
    if dem_after { ws.extend(dem_group.iter().cloned()); }
    let mut words = ws;
    if np.get("proper").truthy() && head_gloss.truthy() && !pron_v.truthy() {
        if let Some(h) = &head { if let Some(at) = index_of(&words, h) { words.insert(at, proper(&vs(&np.get("proper")))); } }
    }
    if np.get("day").truthy() {
        let d = num_words(&strs(&np.get("day")));
        if num_after { words.extend(d); } else { let mut x = d; x.extend(words); words = x; }
    }
    if np.get("year").truthy() {
        let n = num_words(&strs(&np.get("year")));
        if np.get("head").as_str() == Some("year") {
            if num_after { words.extend(n); } else { let mut x = n; x.extend(words); words = x; }
        } else {
            let y = word("year");
            if num_after { words.push(y); words.extend(n); } else { words.extend(n); words.push(y); }
        }
    }
    let ngen = order_of(st.syntax.as_ref(), "genitive").as_deref() == Some("NGen");
    if np.get("possessor").truthy() {
        let owner = render_np(st, &np.get("possessor"), "possessor", &opts.with_adp(V::B(false)));
        if ngen { words.extend(owner); } else { let mut x = owner; x.extend(words); words = x; }
    }
    let pp = np.get("pp");
    if pp.truthy() {
        let prep = pp.get("prep");
        let p = prep_of(&prep);
        let adp = prep_adp(&prep, &p);
        let pw = render_np(st, &pp.get("np"), "oblique", &opts.with_cases(Some(p.cases.clone()), adp));
        if ngen { words.extend(pw); } else { let mut x = pw; x.extend(words); words = x; }
    }
    if np.get("rel").truthy() {
        let rc = render_relative(st, np, opts);
        if relative_strategy(st).get("before").truthy() { let mut x = rc; x.extend(words); words = x; } else { words.extend(rc); }
    }
    if np.get("score").truthy() { words.push(proper(&vs(&np.get("score")))); }
    if np.get("label").truthy() { words.push(proper(&vs(&np.get("label")))); }
    if np.get("appos").truthy() { words.extend(render_np(st, &np.get("appos"), role, &opts.with_adp(V::Null))); }
    if np.get("and").truthy() {
        let link = { let l = np.get("andLink"); if l.is_nullish() { "and".to_string() } else { vs(&l) } };
        let and_e = lookup(st, &link, None);
        let other = render_np(st, &np.get("and"), role, &opts.with_adp(V::B(false)));
        if let Some(e) = and_e { words.push(make_word(st, &e, None, &link, false)); }
        words.extend(other);
    }
    let lone_num = !np.get("head").truthy() && !pron_v.truthy() && !np.get("proper").truthy() && !np.get("unknown").truthy() && np.get("num").truthy();
    let name = np.get("proper").truthy() && !np.get("head").truthy() && !pron_v.truthy();
    if (head.as_ref().is_some_and(|h| h.get("adpNeeded").truthy()) || lone_num || name) && opts.adp.truthy() {
        if let Some(e) = lookup(st, &vs(&opts.adp), None) {
            let adp = make_word(st, &e, None, &vs(&opts.adp), false);
            if order_of(st.syntax.as_ref(), "adposition").as_deref() == Some("postposition") { words.push(adp); } else { words.insert(0, adp); }
        }
    }
    words
}

// ---------------------------------------------------------------------------------------------------------------
// Verbs and clauses
// ---------------------------------------------------------------------------------------------------------------

/// Is the evidence a clause wants said only in words in this language?
fn unsaid_for(st: &TState, c: &V) -> bool {
    let Some(term) = choose_term(st.cats(), &vs(&c.get("evidence"))) else { return true };
    if term.get("coding").and_then(|x| x.as_str()) == Some("tense") { let t = c.get("tense"); return !(t.as_str() == Some("PST") || t.as_str() == Some("PRF")); }
    false
}

/// The person of a coordinated subject.
fn coordinated_person(st: &TState, np: &V, opts: &Opts) -> String {
    let mut persons: Vec<String> = vec![];
    let mut x = np.clone();
    while x.truthy() {
        let p = x.get("pron");
        persons.push(if p.truthy() { pronoun_for(st, &p, opts).person } else { "3SG".into() });
        x = x.get("and");
    }
    if persons.iter().any(|p| p.starts_with('1')) { "1PL".into() } else if persons.iter().any(|p| p.starts_with('2')) { "2PL".into() } else { "3PL".into() }
}

struct VerbOut { words: Vec<W>, incorporated: bool, drop_subject: bool, evid_particle: Option<(W, String)> }

/// The verb, inflected for tense and person, with its negation and question marking.
fn render_verb(st: &TState, c: &V, opts: &Opts) -> VerbOut {
    let syn = |k: &str| st.syn(k);
    let mut words: Vec<W> = vec![];
    let gv = c.get("verb");
    if !gv.truthy() { return VerbOut { words, incorporated: false, drop_subject: false, evid_particle: None }; }
    let mut gloss = vs(&gv);
    let mut e = lookup(st, &gloss, Some("v"));
    // an adjective as the verb takes the productive verb's endings
    if c.get("adjVerb").truthy() { if let Some(a) = &e { let mut a = (**a).clone(); a.pos = "v".into(); a.class = None; e = Some(Rc::new(a)); } }
    let mut incorporated = false;
    let object = c.get("object");
    if e.is_some() && object.get("head").truthy() && !c.get("objectGap").truthy() && object.get("adjs").arr().map_or(0, |a| a.len()) == 0
        && !object.get("possessor").truthy() && !object.get("num").truthy() {
        let obj_e = lookup_v(st, &object.get("head"), None);
        if let Some(obj_e) = obj_e {
            let eid = e.as_ref().unwrap().id.clone();
            let inc = st.entries.iter().enumerate().find(|(_, x)| {
                let co = x.get("compoundOf");
                jt(jget(co, "incorporated")) && jstr(co.and_then(|c| c.get("head"))) == Some(eid.as_str()) && jstr(co.and_then(|c| c.get("modifier"))) == Some(obj_e.id.as_str()) && !x.retired()
            }).map(|(i, _)| st.rc[i].clone());
            if let Some(inc) = inc { gloss = rl(&inc.gloss, r"\s+", "."); e = Some(inc); incorporated = true; }
        }
    }
    let Some(e) = e else { opts.miss(&gloss); return VerbOut { words: vec![foreign(&gloss)], incorporated, drop_subject: false, evid_particle: None } };
    let tenses = st.cat("tenses");
    let th = |t: &str| jincludes(tenses, t);
    let ct = c.get("tense");
    let tense: &str = match ct.as_str() {
        Some("FUT") => if th("FUT") { "FUT" } else { "PRS" },
        Some("PRF") => if th("PRF") { "PRF" } else if th("PFV") { "PFV" } else if th("PST") { "PST" } else { "PRS" },
        Some("PROG") => if th("PROG") { "PROG" } else { "PRS" },
        Some("PST") => if th("PST") { "PST" } else if th("REM") { "REM" } else if th("PFV") { "PFV" } else if th("PRF") { "PRF" } else { "PRS" },
        _ => "PRS",
    };
    let polite: Option<&Value> = if opts.polite { jget(st.cat("pronouns"), "polite").filter(|p| jt(Some(p))) } else { None };
    let subject = c.get("subject");
    let subj_person: String = if c.get("imperative").truthy() {
        match polite.and_then(|p| nn(p.get("person"))) { Some(p) => p.js_str(), None => "2SG".into() }
    } else if subject.get("and").truthy() && !subject.get("oneThing").truthy() { coordinated_person(st, &subject, opts) }
    else if subject.get("pron").truthy() { pronoun_for(st, &subject.get("pron"), opts).person }
    else if subject.get("plural").truthy() { "3PL".into() } else { "3SG".into() };
    let obj_person: Option<String> = if object.get("pron").truthy() { Some(pronoun_for(st, &object.get("pron"), opts).person) } else if object.truthy() { Some("3SG".into()) } else { None };
    let cats = st.cats();
    let cls = class_for(st, &e);
    let cls_s = cls.clone().unwrap_or_else(|| "null".into());
    let gs = st.gstate();
    let absolutive = jstr(st.cat("agreement")) == Some("absolutive") && obj_person.is_some() && !incorporated;
    let agree = if absolutive { obj_person.clone().unwrap() } else { subj_person.clone() };
    let mut cell: Option<String> = None;
    let mood = { let m = c.get("mood"); if m.truthy() { vs(&m) } else { "IND".into() } };
    let addressee = { let a = c.get("addressee"); if a.truthy() { vs(&a) } else if opts.addressee == "several" { "PL".into() } else { "SG".into() } };
    let mut pre: Vec<W> = vec![];
    let mut post: Vec<W> = vec![];
    let mut proh: Option<Value> = None;
    let mut drop_subject = false;
    let hort_word = || st.entries.iter().find(|x| x.get("mood").and_then(|m| m.as_str()) == Some("HORT") && !x.retired()).map(|h| make_word(st, h, None, "HORT", false));
    let has = |x: &str| has_cell(st, &e, x);
    if mood == "IMP" || mood == "PROH" {
        if mood == "PROH" {
            let p = prohibitive_form(&gs, &cls_s, Some(&addressee), polite);
            cell = p.get("cell").and_then(|x| x.as_str()).map(|s| s.to_string());
            proh = Some(p);
        } else { cell = command_cell(&gs, &cls_s, &addressee, polite); }
        if let Some(p) = polite {
            if jsv(p.get("person")).starts_with('3') {
                if let Some(pw) = lookup(st, "you (polite)", None) { post.push(make_word(st, &pw, None, "you.POL", false)); }
            }
        }
    } else if mood == "HORT" || mood == "JUSS" || mood == "OPT" {
        let person = if mood == "HORT" { "1PL".to_string() } else { subj_person.clone() };
        cell = irrealis_cell(&gs, &cls_s, &person);
        if cell.is_some() && mood == "HORT" { drop_subject = true; }
        if cell.is_none() {
            if let Some(h) = hort_word() { if syn("auxiliary") == Some("VAux") { post.push(h); } else { pre.push(h); } }
            let k = format!("PRS.{}", person);
            cell = if has(&k) { Some(k) } else { None };
        }
    } else if mood == "IRR" && jstr(jget(jget(cats, "moods"), "irrealis").and_then(|i| i.get("series"))) == Some("SBJV") && irrealis_cell(&gs, &cls_s, &subj_person).is_some() {
        cell = irrealis_cell(&gs, &cls_s, &subj_person);
    } else {
        let t = if mood == "IRR" { if th("FUT") { "FUT" } else { "PRS" } } else { tense };
        let trans = match &obj_person {
            Some(op) if !incorporated && !test("PL$", &subj_person) && !test("PL$", op) => Some(format!("{}.{}>{}", t, subj_person, op)),
            _ => None,
        };
        if trans.as_ref().is_some_and(|x| has(x)) { cell = trans; }
        else if has(&format!("{}.{}", t, agree)) { cell = Some(format!("{}.{}", t, agree)); }
        else if has(&format!("PRS.{}", agree)) { cell = Some(format!("PRS.{}", agree)); }
        let sp = subject.get("pron");
        if cell.is_some() && !absolutive && sp.truthy() && !subject.get("and").truthy() && !(opts.polite && test("^you", &vs(&sp.get("gloss"))))
            && opts.discourse.as_ref().is_some_and(|d| *d.borrow() == subject_key(c)) && st.rich() { drop_subject = true; }
    }
    if c.get("infinitive").truthy() { cell = None; }
    let mut verb = make_word(st, &e, cell.as_deref(), &gloss, true);
    if let Some(cl) = &cell {
        if cl.contains('>') { verb.set("objectOnVerb", true); }
        if is_mood_cell(cl) { let g = verb.gloss(); verb.set("gloss", g.replacen(cl.as_str(), &cell_label(cats, cl), 1)); }
    }
    let prs_agree = format!("PRS.{}", agree);
    if mood == "IND" && cell.as_deref() == Some(prs_agree.as_str()) && tense != "PRS" { let g = verb.gloss(); verb.set("gloss", g.replacen(&prs_agree, &format!("{}.{}", tense, agree), 1)); }
    let neg_c = c.get("neg").truthy();
    let special_neg = proh.as_ref().is_some_and(|p| jstr(p.get("neg")) != Some("normal"));
    let not_e = if neg_c && !special_neg { lookup(st, "not", None) } else { None };
    let not = not_e.as_ref().map(|n| make_word(st, n, None, "not", false));
    let neg: Option<String> = if neg_c && !special_neg { Some(syn("negation").filter(|x| !x.is_empty()).unwrap_or("before").to_string()) } else { None };
    if neg_c && !special_neg && not.is_none() { opts.miss("not"); }
    if special_neg {
        let p = proh.as_ref().unwrap();
        let m = st.entries.iter().find(|x| x.get("mood").and_then(|m| m.as_str()) == Some("PROH") && !x.retired());
        let pw = m.map(|m| make_word(st, m, None, "PROH", false));
        let strategy = p.get("strategy").filter(|x| jt(Some(x))).map(|x| x.js_str());
        let where_ = if jstr(p.get("neg")) == Some("auxiliary") { "before".to_string() } else { strategy.or_else(|| syn("negation").filter(|x| !x.is_empty()).map(|s| s.to_string())).unwrap_or_else(|| "before".into()) };
        if let Some(pw) = pw {
            if where_ == "prefix" { verb = fuse(st, &pw, &verb, &format!("PROH-{}", verb.gloss())); }
            else if where_ == "suffix" { verb = fuse(st, &verb, &pw, &format!("{}-PROH", verb.gloss())); }
            else if where_ == "after" { post.insert(0, pw); }
            else { pre.insert(0, pw); }
        }
    }
    let negs = neg.as_deref();
    if let Some(n) = &not { if negs == Some("prefix") { verb = fuse(st, n, &verb, &format!("NEG-{}", verb.gloss())); } }
    if let Some(n) = &not { if negs == Some("suffix") { verb = fuse(st, &verb, n, &format!("{}-NEG", verb.gloss())); } }
    let mut neg_verb: Option<W> = None;
    if not.is_some() && negs == Some("aux") && cell.as_ref().is_some_and(|cl| has(cl)) {
        let cl = cell.as_deref().unwrap();
        let mut ne = (**not_e.as_ref().unwrap()).clone();
        ne.pos = "v".into();
        ne.class = Some(cls.clone());
        let nv = make_word(st, &ne, Some(cl), "NEG", false);
        nv.set("verb", true);
        if is_mood_cell(cl) { let g = nv.gloss(); nv.set("gloss", g.replacen(cl, &cell_label(cats, cl), 1)); }
        if mood == "IND" && cl == prs_agree && tense != "PRS" { let g = nv.gloss(); nv.set("gloss", g.replacen(&prs_agree, &format!("{}.{}", tense, agree), 1)); }
        neg_verb = Some(nv);
        verb = make_word(st, &e, None, &gloss, false);
        verb.set("gloss", format!("{}.CNG", short_gloss(&gloss)));
    }
    let mut evid_particle: Option<(W, String)> = None;
    if mood == "IND" && !c.get("question").truthy() && !c.get("infinitive").truthy() {
        let ce = c.get("evidence");
        let wanted: Option<String> = if ce.truthy() { Some(vs(&ce)) } else if !opts.evidence.is_empty() && opts.evidence != "auto" { Some(opts.evidence.clone()) } else { None };
        let term = wanted.as_ref().and_then(|w| choose_term(cats, w));
        let auto = if wanted.is_none() { choose_term(cats, "seen") } else { None };
        let use_ = term.clone().or_else(|| auto.filter(|a| jstr(a.get("coding")) == Some("affix") && tense == "PST"));
        if let Some(u) = use_ {
            let label = u.get("term").map(|t| t.js_str()).unwrap_or_else(|| "undefined".into());
            let coding = jstr(u.get("coding"));
            if coding == Some("particle") || coding == Some("affix") {
                let marker = u.get("marker");
                let m = st.entries.iter().find(|x| marker.is_some_and(|mk| mk.as_str() == Some(x.id.as_str())) && !x.retired());
                let mw = m.map(|m| make_word(st, m, None, &label, false));
                if let (Some(mw), Some(m)) = (&mw, m) {
                    if coding == Some("affix") {
                        verb = if jstr(m.get("bound")) == Some("prefix") { fuse(st, mw, &verb, &format!("{}-{}", label, verb.gloss())) } else { fuse(st, &verb, mw, &format!("{}-{}", verb.gloss(), label)) };
                    } else {
                        let pos = u.get("position").filter(|p| jt(Some(p))).map(|p| p.js_str()).unwrap_or_else(|| "final".into());
                        evid_particle = Some((mw.clone(), pos));
                    }
                }
            } else if coding == Some("tense") && (tense == "PST" || tense == "PRF" || tense == "PFV") && !jt(u.get("byContrast")) {
                let nfh = format!("{}.{}", jsv(u.get("slot")), subj_person);
                if has(&nfh) {
                    verb = make_word(st, &e, Some(&nfh), &gloss, true).spread();
                    let g = verb.gloss();
                    verb.set("gloss", g.replacen(&nfh, &format!("NFH.{}", subj_person), 1));
                }
            } else if coding == Some("modal") {
                let irr = format!("IRR.{}", subj_person);
                if has(&irr) {
                    verb = make_word(st, &e, Some(&irr), &gloss, true).spread();
                    let g = verb.gloss();
                    verb.set("gloss", g.replacen(&irr, &format!("SBJV.{}.REP", subj_person), 1));
                }
            }
        }
    }
    let q_e = if c.get("question").truthy() { lookup(st, "question particle", None) } else { None };
    if let Some(q) = &q_e {
        if syn("polar") == Some("verb-suffix") {
            if let Some(nv) = &neg_verb {
                let f = fuse(st, nv, &make_word(st, q, None, "Q", false), &format!("{}-Q", nv.gloss()));
                f.set("verb", true);
                neg_verb = Some(f);
            } else {
                verb = fuse(st, &verb, &make_word(st, q, None, "Q", false), &format!("{}-Q", verb.gloss()));
            }
        }
    }
    words.extend(pre);
    if let Some(n) = &not { if negs == Some("before") || (negs == Some("aux") && neg_verb.is_none()) { words.push(n.clone()); } }
    if let Some(n) = &not { if negs == Some("double") { words.push(n.clone()); } }
    let vaux = syn("auxiliary") == Some("VAux");
    if let Some(nv) = &neg_verb { if !vaux { words.push(nv.clone()); } }
    words.push(verb.clone());
    if let Some(nv) = &neg_verb { if vaux { words.push(nv.clone()); } }
    if let Some(n) = &not { if negs == Some("after") { words.push(n.clone()); } }
    if not.is_some() && negs == Some("double") {
        if let Some(nothing) = lookup(st, "nothing", None) { words.push(make_word(st, &nothing, None, "NEG2", false)); }
    }
    words.extend(post);
    for g in [c.get("complement"), c.get("complement2")] {
        if !g.truthy() { continue; }
        let g = vs(&g);
        let ce = lookup(st, &g, None);
        words.push(match ce { Some(ce) => make_word(st, &ce, None, &g, false), None => { opts.miss(&g); foreign(&g) } });
    }
    VerbOut { words, incorporated, drop_subject, evid_particle }
}

fn slots(order: Option<&str>) -> [&'static str; 4] {
    match order {
        Some("SOV") => ["S", "O", "X", "V"],
        Some("VSO") => ["V", "S", "O", "X"],
        Some("VOS") => ["V", "O", "X", "S"],
        Some("OVS") => ["O", "X", "V", "S"],
        Some("OSV") => ["O", "X", "S", "V"],
        _ => ["S", "V", "O", "X"],
    }
}

/// Who a clause is about, for the pronouns of the next one.
fn subject_key(c: &V) -> Option<String> {
    let s = c.get("subject");
    if !s.truthy() || c.get("imperative").truthy() { return None; }
    if s.get("pron").truthy() && !s.get("and").truthy() { Some(format!("pron:{}", vs(&s.get("pron").get("gloss")))) } else { Some("np".into()) }
}

/// One clause in one language: its words in order.
const WEATHER_ADJS: [&str; 10] = ["cold", "hot", "warm", "cool", "windy", "dark", "cloudy", "sunny", "wet", "dry"];
fn weather_noun(verb: &str) -> Option<&'static str> {
    match verb { "rain (v)" | "rain" => Some("rain"), "snow (v)" | "snow" => Some("snow"), "thunder (v)" => Some("thunder"), "hail (v)" => Some("hail"), _ => None }
}
fn bare_np(head: &str) -> Obj {
    jo!("det": "def", "num": V::Null, "quant": V::Null, "adjs": Arr::default(), "head": head, "pron": V::Null, "possessor": V::Null, "plural": false, "and": V::Null, "proper": V::Null)
}
fn has_thing(np: &V) -> bool { np.truthy() && ["head", "pron", "proper", "unknown"].iter().any(|k| np.get(k).truthy()) }
/// `{ ...c, k: v, ... }`
fn with(c: &Obj, set: &[(&str, V)]) -> Obj { let o = c.spread(); for (k, v) in set { o.set(k, v.clone()); } o }

/// A clause of being, having or weather recast as this language says it (translate.js `recast`).
fn recast(st: &TState, c: &Obj) -> Obj {
    let syn = |k: &str| st.syn(k).filter(|v| !v.is_empty());
    let cv = V::O(c.clone());
    let subject = cv.get("subject");
    let verb = cv.get("verb");
    let verb_s = verb.as_str().unwrap_or("").to_string();
    let it_subject = subject.get("pron").get("gloss").as_str() == Some("it") && !subject.get("and").truthy() && !cv.get("object").truthy();
    let present = cv.get("tense").as_str() == Some("PRS");
    let mood = cv.get("mood");
    let indicative = (!mood.truthy() || mood.as_str() == Some("IND")) && !cv.get("imperative").truthy() && !cv.get("infinitive").truthy();
    let person = subject.get("pron").get("person");
    let third = !subject.get("pron").truthy() || !person.truthy() || vs(&person).starts_with('3');
    let copula_for = || -> Option<&'static str> {
        if !present || !indicative { return None; }
        match syn("copula") { Some("zero") => Some("zero"), Some("zero-third") if third => Some("zero"), Some("pronoun") => Some("pronoun"), _ => None }
    };
    let with_copula = |k: Obj| -> Obj { match copula_for() { Some(cp) => with(&k, &[("copula", V::s(cp))]), None => k } };
    let has = |g: &str| lookup(st, g, None).is_some();

    // "it rains"
    if let Some(noun) = weather_noun(&verb_s) {
        if it_subject && indicative {
            if let Some(w) = syn("weather").filter(|w| *w != "dummy") {
                if w == "bare" { return with(c, &[("subject", V::Null)]); }
                if !has(noun) { return c.clone(); }
                if w == "sky" { return if has("sky") { with(c, &[("subject", V::O(bare_np("sky")))]) } else { c.clone() }; }
                if w == "cognate" { return with(c, &[("subject", V::O(bare_np(noun)))]); }
                let v = if w == "falls" && noun != "thunder" { "fall" } else { "come" };
                return if has(v) { with(c, &[("subject", V::O(bare_np(noun))), ("verb", V::s(v))]) } else { c.clone() };
            }
        }
    }

    // "there is a house"
    let obliques = cv.get("obliques").arr().map(|a| a.items()).unwrap_or_default();
    let locative = syn("locative").filter(|l| *l != "be");
    if cv.get("existential").truthy() {
        if syn("existential") == Some("have") { return with(c, &[("verb", V::s("have")), ("subject", V::Null), ("object", subject.clone()), ("existential", V::B(false))]); }
        return match locative { Some(l) if !obliques.is_empty() && has(l) => with(c, &[("verb", V::s(l))]), _ => c.clone() };
    }

    // "I have a dog"
    let object = cv.get("object");
    if verb_s == "have" && indicative && has_thing(&subject) && has_thing(&object) && !cv.get("objectGap").truthy() && !cv.get("complement").truthy()
        && !cv.get("wh").truthy() && !cv.get("predicate").truthy() && !cv.get("said").truthy() {
        if let Some(p) = syn("possession").filter(|p| *p != "have") {
            if p == "comitative" {
                let mut ob = vec![V::O(jo!("prep": "with", "np": object.clone()))];
                ob.extend(obliques.iter().cloned());
                return with(c, &[("verb", V::s("be")), ("object", V::Null), ("obliques", V::A(Arr(Rc::new(RefCell::new(ob)))))]);
            }
            if p == "genitive" {
                if object.get("possessor").truthy() || !object.get("head").truthy() { return c.clone(); }
                let owned = with(object.obj().expect("an object"), &[("det", V::Null), ("possessor", subject.clone())]);
                return with_copula(with(c, &[("verb", V::s("be")), ("object", V::Null), ("subject", V::O(owned))]));
            }
            let front = if p == "topic" { jo!("np": subject.clone(), "role": "subject", "cases": "NOM,ABS", "adp": V::Null) }
                else { jo!("np": subject.clone(), "role": "oblique", "cases": "LOC,DAT", "adp": "at") };
            return with_copula(with(c, &[("verb", V::s("be")), ("object", V::Null), ("subject", object.clone()), ("front", V::O(front))]));
        }
    }

    if verb_s != "be" { return c.clone(); }
    let adj = cv.get("predicate").get("adj");
    let mut c = c.clone();
    // "it is cold"
    if adj.truthy() && it_subject && adj.as_str().is_some_and(|a| WEATHER_ADJS.contains(&a)) && indicative {
        if let Some(w) = syn("weather").filter(|w| *w != "dummy") {
            let subject = if w == "sky" && has("sky") { V::O(bare_np("sky")) } else { V::Null };
            c = with(&c, &[("subject", subject)]);
        }
    }
    if adj.truthy() || cv.get("predicate").get("np").truthy() {
        if adj.truthy() && syn("adjectivePredicate") == Some("verbal") && indicative && !cv.get("wh").truthy() && adj.as_str().is_some_and(&has) {
            return with(&c, &[("verb", adj.clone()), ("adjVerb", V::B(true))]);
        }
        return with_copula(c);
    }
    // being somewhere
    let adverbs = cv.get("adverbs").arr().map(|a| a.items()).unwrap_or_default();
    if !obliques.is_empty() || cv.get("wh").as_str() == Some("where") || adverbs.iter().any(|a| a.as_str() == Some("here") || a.as_str() == Some("there")) {
        if let Some(l) = locative { return if has(l) { with(&c, &[("verb", V::s(l))]) } else { c }; }
        return with_copula(c);
    }
    c
}

/// A clause said with no verb "be": nothing, or a pronoun for it, with "not" and a question ending as words.
fn render_copula(st: &TState, c: &V, opts: &Opts) -> VerbOut {
    let mut words: Vec<W> = vec![];
    let mut say = |gloss: &str, shown: &str, verb: bool| match lookup(st, gloss, None) { Some(e) => words.push(make_word(st, &e, None, shown, verb)), None => opts.miss(gloss) };
    if c.get("neg").truthy() { say("not", "not", false); }
    if c.get("copula").as_str() == Some("pronoun") { say("that", "COP", true); }
    if c.get("question").truthy() && st.syn("polar") == Some("verb-suffix") { say("question particle", "Q", false); }
    VerbOut { words, incorporated: false, drop_subject: false, evid_particle: None }
}

fn render_clause(st: &TState, c: &Obj, opts_in: &Opts) -> Vec<W> {
    let c = &recast(st, c);
    let cv = V::O(c.clone());

    let c = &cv;
    let mut opts = opts_in.clone();
    if c.get("hortative").truthy() && (opts.we.is_empty() || opts.we == "auto") { opts.we = "inclusive".into(); }
    let opts = &opts;
    let syn = |k: &str| st.syn(k);
    let transitive = c.get("object").truthy();
    let v = if c.get("copula").truthy() { render_copula(st, c, opts) } else { render_verb(st, c, opts) };
    let mut s_words: Vec<W> = if c.get("imperative").truthy() || c.get("subjectShared").truthy() || v.drop_subject { vec![] } else {
        let mut o = opts.clone();
        o.transitive = transitive;
        render_np(st, &c.get("subject"), "subject", &o)
    };
    let sub = jget(st.cat("pronouns"), "subject");
    let mut second_position: Option<W> = None;
    let subject = c.get("subject");
    if jstr(jget(sub, "stage")) == Some("clitic") && subject.get("pron").truthy() && !subject.get("and").truthy() && s_words.len() == 1
        && s_words[0].form().is_some_and(|f| f.len() > 1) {
        let form = reduce(&s_words[0].form().unwrap(), "prefix");
        let cl = s_words[0].spread();
        cl.set("ipa", word_to_ipa(&form));
        cl.set("spelling", st.spell(&form));
        cl.set("gloss", format!("{}=", s_words[0].gloss()));
        cl.set_form(Some(form));
        let host = sub.and_then(|s| s.get("host"));
        cl.set("clitic", host.map_or(V::U, jv));
        if jstr(host) == Some("second") { second_position = Some(cl); s_words = vec![]; } else { s_words = vec![cl]; }
    }
    let o_words: Vec<W> = if v.incorporated || c.get("objectGap").truthy() { vec![] } else { render_np(st, &c.get("object"), "object", opts) };
    let mut p_words: Vec<W> = vec![];
    let predicate = c.get("predicate");
    if predicate.get("adj").truthy() {
        let say = |g: &V| -> W { let g = vs(g); match lookup(st, &g, None) { Some(e) => make_word(st, &e, None, &g, false), None => { opts.miss(&g); foreign(&g) } } };
        if c.get("veryPredicate").truthy() { p_words.push(say(&V::s("very"))); }
        // an adjective that is the verb is said there, its "very" still beside it
        if !c.get("adjVerb").truthy() { p_words.push(say(&predicate.get("adj"))); }
        for m in predicate.get("more").arr().map(|a| a.items()).unwrap_or_default() {
            let a = say(&m.get("link"));
            let b = say(&m.get("adj"));
            p_words.push(a);
            p_words.push(b);
        }
    } else if predicate.get("np").truthy() { p_words = render_np(st, &predicate.get("np"), "predicate", opts); }
    let mut x_words: Vec<W> = vec![];
    if c.get("recipient").truthy() {
        x_words.extend(render_np(st, &c.get("recipient"), "oblique", &opts.with_cases(Some(vec!["DAT".into(), "ALL".into()]), V::s("towards"))));
    }
    for ob in c.get("obliques").arr().map(|a| a.items()).unwrap_or_default() {
        let prep = ob.get("prep");
        let np = ob.get("np");
        let join = ob.get("join");
        let p = prep_of(&prep);
        let je = if join.truthy() { lookup_v(st, &join, None) } else { None };
        if let Some(je) = je { x_words.push(make_word(st, &je, None, &vs(&join), false)); }
        let cases: Option<Vec<String>> = if prep.as_str() == Some("to") && c.get("verb").as_str().is_some_and(|vb| eng().s.motion.contains(vb)) { p.motion_cases.clone() }
            else if prep.as_str() == Some("with") && np.get("pron").truthy() { Some(vec!["COM".into(), "INS".into()]) } else { Some(p.cases.clone()) };
        let adp = prep_adp(&prep, &p);
        x_words.extend(render_np(st, &np, "oblique", &opts.with_cases(cases, adp)));
    }
    // but where the word that opens it comes first in a verb-last language, it is put after the verb that says (Persian ke, Hindi ki)
    let mut after: Vec<W> = vec![];
    if let Some(said) = c.get("said").obj() {
        let how = complementiser_for(st);
        let order = st.syntax_json.get("order").and_then(|o| o.as_str()).unwrap_or("").to_string();
        let out = how.get("word").truthy() && !how.get("final").truthy() && !said.get("wh").truthy() && matches!(order.as_str(), "SOV" | "OSV" | "OVS");
        if out { after = render_clause(st, said, opts); } else { x_words.extend(render_clause(st, said, opts)); }
    }
    for sc in c.get("scores").arr().map(|a| a.items()).unwrap_or_default() { x_words.push(proper(&vs(&sc))); }
    if let Some(purpose) = c.get("purpose").obj() {
        let pw = render_clause(st, purpose, opts);
        let fe = if c.get("purposeKind").as_str() == Some("purpose") { lookup(st, "for", None) } else { None };
        let f = fe.map(|fe| make_word(st, &fe, None, "for", false));
        match f {
            Some(f) => if order_of(st.syntax.as_ref(), "adposition").as_deref() == Some("postposition") { x_words.extend(pw); x_words.push(f); } else { x_words.push(f); x_words.extend(pw); },
            None => x_words.extend(pw),
        }
    }
    let adverbs: Vec<W> = c.get("adverbs").arr().map(|a| a.items()).unwrap_or_default().iter().map(|w| {
        let w = vs(w);
        match lookup(st, &w, None) { Some(e) => make_word(st, &e, None, &w, false), None => { opts.miss(&w); foreign(&w) } }
    }).collect();
    let mut words: Vec<W> = vec![];
    for k in slots(syn("order")) {
        match k {
            "S" => words.extend(s_words.iter().cloned()),
            "V" => words.extend(v.words.iter().cloned()),
            "O" => { words.extend(o_words.iter().cloned()); words.extend(p_words.iter().cloned()); }
            _ => words.extend(x_words.iter().cloned()),
        }
    }
    let mut wh_front: Vec<W> = vec![];
    let wh = c.get("wh");
    let wh_np = c.get("whNP");
    if wh.truthy() && wh_np.truthy() {
        let front: Vec<W> = if c.get("object").same(&wh_np) { o_words.clone() } else if predicate.get("np").same(&wh_np) { p_words.clone() } else if subject.same(&wh_np) { s_words.clone() } else { vec![] };
        if syn("question") != Some("final") && !front.is_empty() { words.retain(|w| !includes(&front, w)); wh_front = front; }
    } else if wh.truthy() {
        let whg = vs(&wh);
        let w = match lookup(st, &whg, None) { Some(e) => make_word(st, &e, None, &whg, false), None => { opts.miss(&whg); foreign(&whg) } };
        let wa = c.get("whAdj");
        let with_adj: Vec<W> = if wa.truthy() && predicate.get("adj").same(&wa) { p_words.clone() } else { vec![] };
        if syn("question") == Some("final") { words.push(w); }
        else { wh_front = vec![w]; wh_front.extend(with_adj.iter().cloned()); words.retain(|x| !includes(&with_adj, x)); }
    }
    let mut all = wh_front;
    all.extend(adverbs);
    // "at me", "as for me": the possessor first
    let front = c.get("front");
    if front.truthy() {
        let cases: Vec<String> = vs(&front.get("cases")).split(',').map(String::from).collect();
        all.extend(render_np(st, &front.get("np"), &vs(&front.get("role")), &opts.with_cases(Some(cases), front.get("adp"))));
    }
    all.extend(words);
    let mut words = all;
    if let Some((word, position)) = &v.evid_particle {
        if position == "initial" { words.insert(0, word.clone()); }
        else if position == "second" && words.len() > 1 { words.insert(1, word.clone()); }
        else { words.push(word.clone()); }
    }
    if c.get("question").truthy() {
        let q = lookup(st, "question particle", None).map(|e| make_word(st, &e, None, "Q", false));
        let polar = syn("polar");
        if polar == Some("particle-final") && q.is_some() { words.push(q.unwrap()); }
        else if polar == Some("particle-initial") && q.is_some() { words.insert(0, q.unwrap()); }
        else if polar == Some("particle-second") && q.is_some() { let at = words.len().min(1); words.insert(at, q.unwrap()); }
        else if polar == Some("inversion") {
            if let Some(vi) = words.iter().position(|w| w.get("verb").truthy()) { if vi > 0 { let w = words.remove(vi); words.insert(0, w); } }
        }
    }
    let mut pre: Vec<W> = vec![];
    for g in c.get("interjections").arr().map(|a| a.items()).unwrap_or_default() {
        let g = vs(&g);
        pre.push(match lookup(st, &g, None) { Some(e) => make_word(st, &e, None, &g, false), None => { opts.miss(&g); foreign(&g) } });
    }
    let mut post: Vec<W> = vec![];
    let link = c.get("link");
    if c.get("comp").truthy() && !wh.truthy() {
        let how = complementiser_for(st);
        let hw = how.get("word");
        let e = if hw.truthy() { lookup_v(st, &hw, None) } else { None };
        if let Some(e) = e { let w = make_word(st, &e, None, "COMP", false); if how.get("final").truthy() { post.push(w); } else { pre.push(w); } }
    } else if link.truthy() && !c.get("comp").truthy() {
        let lg = vs(&link);
        let target = eng().link_words.get(&lg).cloned().unwrap_or_else(|| lg.clone());
        if let Some(e) = lookup(st, &target, None) { pre.push(make_word(st, &e, None, &lg, false)); }
    }
    if let Some(sp) = second_position { if words.is_empty() { words = vec![sp]; } else { words.insert(1, sp); } }
    if let Some(d) = &opts.discourse { if !c.get("imperative").truthy() { *d.borrow_mut() = subject_key(c); } }
    pre.extend(words);
    pre.extend(post);
    pre.extend(after);
    pre
}

/// How a language marks what is said or thought: `{ final, word }`. Kept per state.
pub fn complementiser_for(st: &TState) -> Obj {
    if let Some(o) = st.comp_strategy.borrow().as_ref() { return o.clone(); }
    let fin = order_of(st.syntax.as_ref(), "complementiser").as_deref() == Some("final");
    let x = derive(&[&st.lang_id, "complementiser"]).float(0.0, 1.0);
    let word = if fin { if x < 0.5 { Some("say") } else if x < 0.8 { Some("that") } else { None } } else if x < 0.55 { Some("that") } else if x < 0.8 { Some("say") } else { None };
    let word = word.filter(|w| lookup(st, w, None).is_some());
    let how = jo!("final": fin, "word": word);
    *st.comp_strategy.borrow_mut() = Some(how.clone());
    how
}

// ---------------------------------------------------------------------------------------------------------------
// Translating
// ---------------------------------------------------------------------------------------------------------------

fn frame(pron_gloss: &str, person: &str, verb: &str) -> Obj {
    let subject = jo!("det": V::Null, "num": V::Null, "quant": V::Null, "adjs": Arr::new(), "head": V::Null, "pron": jo!("gloss": pron_gloss, "person": person),
        "possessor": V::Null, "plural": false, "and": V::Null, "proper": V::Null);
    jo!("link": V::Null, "subject": subject, "object": V::Null, "recipient": V::Null, "predicate": V::Null, "obliques": Arr::new(), "adverbs": Arr::new(),
        "verb": verb, "tense": "PRS", "neg": false, "question": false, "wh": V::Null, "imperative": false, "interjections": Arr::new(), "complement": V::Null)
}

/// Translate an analysis into one language: `{ sentences: [{ english, spelling, ipa, gloss, words }], missing }` as JSON.
pub fn translate_value(st: &TState, analysis: &Obj, options: &Obj) -> Value {
    let missing: Rc<RefCell<IndexSet<String>>> = Rc::new(RefCell::new(strs(&analysis.get("missing")).into_iter().collect()));
    let discourse = Rc::new(RefCell::new(None));
    let opt_s = |k: &str, d: &str| { let v = options.get(k); if v.truthy() { vs(&v) } else { d.to_string() } };
    let mut sentences: Vec<Value> = vec![];
    for s in analysis.get("sentences").arr().map(|a| a.items()).unwrap_or_default() {
        let ctx = Opts { missing: missing.clone(), discourse: Some(discourse.clone()), polite: options.get("polite").truthy(), we: opt_s("we", "auto"),
            addressee: opt_s("addressee", "auto"), evidence: opt_s("evidence", "auto"), transitive: false, cases: None, adp: V::U };
        let cls: Vec<V> = s.get("clauses").arr().map(|a| a.items()).unwrap_or_default();
        let mut clauses: Vec<Vec<W>> = cls.iter().map(|c| render_clause(st, c.obj().expect("a clause"), &ctx)).collect();
        let unsaid = cls.iter().any(|c| c.get("evidence").truthy()) && !clauses.is_empty() && cls.iter().all(|c| !c.get("evidence").truthy() || unsaid_for(st, c));
        if unsaid {
            let kind = cls.iter().find(|c| c.get("evidence").truthy()).unwrap().get("evidence");
            let f = if kind.as_str() == Some("reported") { frame("they", "3PL", "say") } else { frame("it", "3SG", "seem") };
            clauses.insert(0, render_clause(st, &f, &ctx));
        }
        let voc = s.get("vocative");
        if voc.truthy() {
            let vw = render_np(st, &voc, "oblique", &ctx.with_cases(Some(vec!["VOC".into(), "NOM".into(), "ABS".into()]), V::Null));
            if !vw.is_empty() {
                let at = s.get("vocativeAt");
                if at.as_str() == Some("end") { clauses.push(vw); }
                else if at.as_str() == Some("second") && !clauses.is_empty() { clauses.insert(1, vw); }
                else { clauses.insert(0, vw); }
            }
        }
        let words: Vec<Value> = clauses.iter().flatten().map(|w| w.to_json()).collect();
        let spelling = clauses.iter().map(|ws| ws.iter().map(|w| w.spelling()).collect::<Vec<_>>().join(" ")).filter(|x| !x.is_empty()).collect::<Vec<_>>().join(", ");
        let english = vs(&s.get("english"));
        let spelling = if spelling.is_empty() { String::new() } else {
            format!("{}{}", capitalise_first(&spelling), if s.get("question").truthy() { "?" } else if english.ends_with('!') { "!" } else { "." })
        };
        let mut o = serde_json::Map::new();
        o.insert("english".into(), s.get("english").to_json());
        o.insert("spelling".into(), Value::String(spelling));
        o.insert("ipa".into(), Value::String(clauses.iter().map(|ws| ws.iter().map(|w| w.ipa()).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join(" | ")));
        o.insert("gloss".into(), Value::String(clauses.iter().map(|ws| ws.iter().map(|w| w.gloss()).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join(" | ")));
        o.insert("words".into(), Value::Array(words));
        sentences.push(Value::Object(o));
    }
    let miss: Vec<Value> = missing.borrow().iter().filter(|w| !test("^[A-Z]", w)).map(|w| Value::String(w.clone())).collect();
    serde_json::json!({ "sentences": sentences, "missing": miss })
}

/// `translate(state, analysis, options)`
pub fn translate(st: &TState, analysis: &Obj, options: &Obj) -> Obj {
    V::from_json(&translate_value(st, analysis, options)).obj().cloned().unwrap()
}

/// `translate(state, english, options)`: the English analysed first.
pub fn translate_text(st: &TState, text: &str, options: &Obj) -> Obj { translate(st, &super::analyse::analyse_english(text), options) }

/// How this language does the things a translation shows, for the panel.
pub fn grammar_notes(st: &TState) -> Vec<String> {
    let s = |k: &str| st.syntax_json.get(k);
    let ss = |k: &str| jstr(s(k));
    let cats = st.cats();
    let cat = |k: &str| st.cat(k);
    let mut notes: Vec<String> = vec![];
    notes.push(format!("word order {}", if s("dominant") == Some(&Value::Bool(false)) { format!("free ({} commonest)", jsv(s("order"))) } else { jsv(s("order")) }));
    notes.push(match ss("adjective") { Some("mixed") => "adjectives before or after the noun", Some("NAdj") => "adjectives after the noun", _ => "adjectives before the noun" }.into());
    notes.push(match ss("genitive") { Some("mixed") => "possessor before or after the noun", Some("NGen") => "possessor after the noun", _ => "possessor before the noun" }.into());
    let cases: Vec<String> = cat("cases").and_then(|c| c.as_array()).map(|a| a.iter().map(|x| x.js_str()).collect()).unwrap_or_default();
    notes.push(if !cases.is_empty() { format!("{} ({})", if cases.len() == 1 { "one case".to_string() } else { format!("{} cases", cases.len()) }, cases.join(", ")) } else { "no cases".into() });
    notes.push(match ss("adposition") { Some("mixed") => "adpositions before and after", Some("postposition") => "postpositions", _ => "prepositions" }.into());
    let tenses: Vec<String> = cat("tenses").and_then(|c| c.as_array()).map(|a| a.iter().map(|x| x.js_str()).collect()).unwrap_or_default();
    if !tenses.is_empty() { notes.push(format!("verb forms: {}", tenses.join(", "))); } else { notes.push("no verb endings".into()); }
    if tenses.iter().any(|t| t == "REM") { notes.push("a recent past (PST) and a remote one (REM)".into()); }
    if jstr(cat("personPosition")) == Some("prefix") {
        notes.push(format!("person markers before the verb stem{}", if jstr(cat("tensePosition")) == Some("prefix") { ", tense after them" } else { ", tense after the stem" }));
    }
    if jstr(cat("agreement")) == Some("absolutive") { notes.push("the verb agrees with the absolutive: an intransitive verb with its subject, a transitive one with its object".into()); }
    if st.rich() && !jt(jget(cat("pronouns"), "subject")) && jstr(cat("agreement")) != Some("absolutive") { notes.push("a pronoun subject the verb already names is left unsaid".into()); }
    let rel = relative_strategy(st);
    let rel_word = |g: &str| -> String {
        match lookup(st, g, None) {
            Some(e) => format!("\"{}\" (its {})", st.spell_entry(&e), if g == "place" { "word for \"place\"".to_string() } else { format!("\"{}\"", g) }),
            None => String::new(),
        }
    };
    let before = rel.get("before").truthy();
    let marker = rel.get("marker");
    let how = if marker.as_str() == Some("pronoun") { "with a relative pronoun in the case of its gap (its \"who\" and \"which\")".to_string() }
        else if marker.truthy() { format!("with {}{}{}", rel_word(&vs(&marker)), if before { " after them" } else { " first" }, if rel.get("resumptive").truthy() { " and a pronoun where an object is left" } else { "" }) }
        else { "with nothing to mark them but the gap".into() };
    notes.push(format!("relative clauses {} the noun, {}", if before { "before" } else { "after" }, how));
    let comp = complementiser_for(st);
    let cw = comp.get("word");
    notes.push(format!("what is said or thought {}", if cw.truthy() { format!("{} by {}", if comp.get("final").truthy() { "closed" } else { "opened" }, rel_word(&vs(&cw))) } else { "set beside the verb with no word to mark it".into() }));
    notes.push("no passive: \"the king was killed\" is said \"they killed the king\"".into());
    if ss("numeral") == Some("NNum") { notes.push("numerals after the noun".into()); }
    if ss("demonstrative") == Some("NDem") { notes.push("\"this\" and \"that\" after the noun".into()); }
    notes.push(describe_articles(cats));
    notes.extend(crate::syntax::predication::describe_predication(st.syntax_json.as_object()));
    let md = describe_moods(cats);
    if !md.is_empty() { notes.push(md); }
    let ev = describe_evidentials(cats);
    if !ev.is_empty() { notes.push(format!("{} (English does not say how the speaker knows: a plain statement is read as first-hand)", ev)); }
    let prn = describe_pronouns(cat("pronouns"));
    if !prn.is_empty() { notes.push(prn); }
    if let Some(clf) = cat("classifiers").filter(|c| jt(Some(c))) {
        notes.push(format!("{} numeral classifiers ({}){}{}{}", jsv(clf.get("use")), jlen(clf.get("classes")), if jt(clf.get("bound")) { " as endings on the numeral" } else { "" },
            if jt(clf.get("withDem")) { ", with \"this\" and \"that\" too" } else { "" }, if jt(clf.get("definite")) { ", alone for \"the\"" } else { "" }));
    }
    notes
}
