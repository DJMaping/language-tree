//! js/engine/lexicon/species.js: Andah's tamed animals and crops, a family's own where it lives at the hearth,
//! else borrowed as the species spreads (data/canon/domestication.json). Records are JSON objects, as the JS reads them.
use crate::contact::{adapt, new_entry, CState};
use crate::features::word_to_ipa;
use crate::jsmath;
use crate::lexicon::relabel::relabelled;
use crate::lexicon::roots::{class_of, generate_lexicon, Concept, LexOpts, Phonology};
use crate::phonology::phonotactics::syllabify;
use crate::rng::Rng;
use crate::types::{truthy, Entry, Rest};
use serde_json::{json, Map, Value};

/// `DOMAIN[kind] || 'plant'`.
fn domain(kind: Option<&Value>) -> &'static str {
    match kind.and_then(|k| k.as_str()) { Some("animal") => "animal", _ => "plant" }
}

/// JS `===` on two JSON values (objects and arrays are never equal: they are not the same object).
fn strict_eq(a: Option<&Value>, b: Option<&Value>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(Value::Null), Some(Value::Null)) => true,
        (Some(Value::Bool(x)), Some(Value::Bool(y))) => x == y,
        (Some(Value::Number(x)), Some(Value::Number(y))) => x.as_f64() == y.as_f64(),
        (Some(Value::String(x)), Some(Value::String(y))) => x == y,
        _ => false,
    }
}

/// `speciesOfFamily(domestication, rootId, uid)`: the family's record, by its root's id (None: undefined).
pub fn species_of_family<'a>(domestication: Option<&'a Value>, root_id: Option<&Value>, uid: Option<&Value>) -> Option<&'a Value> {
    let fams = domestication.and_then(|d| d.get("families")).filter(|f| truthy(Some(f)))?;
    let fams = fams.as_object()?;
    let keys = crate::js::object_key_order(fams.keys().map(|k| k.as_str()));
    keys.into_iter().map(|k| &fams[k]).find(|f| strict_eq(f.get("root"), root_id) || (truthy(uid) && strict_eq(f.get("root"), uid)))
}

/// `speciesConcepts(family)`: the proto's species as concepts after every other (as JSON concept objects).
pub fn species_concepts(family: Option<&Value>) -> Vec<Value> {
    let relabel = relabelled();
    let proto = family.and_then(|f| f.get("proto")).filter(|p| truthy(Some(p))).and_then(|p| p.as_array()).cloned().unwrap_or_default();
    proto.iter().filter(|s| !s.get("gloss").and_then(|g| g.as_str()).map_or(false, |g| relabel.contains(&g))).map(|s| {
        let mut sp = Map::new();
        put(&mut sp, "kind", s.get("kind"));
        put(&mut sp, "hearth", s.get("hearth"));
        sp.insert("how".into(), json!(if s.get("how").and_then(|h| h.as_str()) == Some("native") { "native" } else { "old loan" }));
        put(&mut sp, "from", s.get("from"));
        put(&mut sp, "year", s.get("year"));
        let mut c = Map::new();
        put(&mut c, "gloss", s.get("gloss"));
        c.insert("pos".into(), json!("n"));
        c.insert("domain".into(), json!(domain(s.get("kind"))));
        c.insert("core".into(), json!(false));
        c.insert("wider".into(), json!(true));
        c.insert("species".into(), Value::Object(sp));
        Value::Object(c)
    }).collect()
}

fn put(m: &mut Map<String, Value>, k: &str, v: Option<&Value>) { if let Some(v) = v { m.insert(k.into(), v.clone()); } }

/// `note(s)` with its `how` replaced by `how` where given (`{...note(s), how}` keeps the key in its place).
fn note(s: &Value, how: Option<Value>) -> Value {
    let mut m = Map::new();
    put(&mut m, "kind", s.get("kind"));
    put(&mut m, "hearth", s.get("hearth"));
    match how { Some(h) => { m.insert("how".into(), h); } None => put(&mut m, "how", s.get("how")) }
    put(&mut m, "from", s.get("from"));
    put(&mut m, "year", s.get("year"));
    Value::Object(m)
}

fn gloss_of(s: &Value) -> String { s.get("gloss").map(|g| crate::js::JsStr::js_str(g)).unwrap_or_else(|| "undefined".into()) }

/// `coinSpecies(s, state, rng, year)`: a word of its own for a species, in the language's sounds that year.
/// `phonology` is the state's inventory, phonotactics, profile and segment map (empty where it has none).
pub fn coin_species(s: &Value, phonology: &Phonology, rng: &mut Rng, year: &Value) -> Option<Entry> {
    let c = Concept { gloss: gloss_of(s), pos: "n".into(), domain: domain(s.get("kind")).into(), core: false, ..Default::default() };
    let mut made = generate_lexicon(&[c], phonology, rng, &LexOpts::default()).roots.into_iter().next()?;
    made.id = format!("species:{}", gloss_of(s));
    made.rank = 300.0 + jsmath::round(rng.float(0.0, 200.0));
    made.rest.insert("wider".into(), json!(true));
    let how = if s.get("how").and_then(|h| h.as_str()) == Some("native") { "native" } else { "named" };
    made.rest.insert("species".into(), note(s, Some(json!(how))));
    made.rest.insert("enteredAt".into(), year.clone());
    Some(made)
}

/// `borrowSpecies(s, donorState, donorId, state, rng, year)`: the species word borrowed from the lender's language
/// as it stood that year (`donor_entries` None: no such state).
pub fn borrow_species(s: &Value, donor_entries: Option<&[Entry]>, donor_id: &Value, state: &CState, rng: &mut Rng, year: &Value) -> Option<Entry> {
    let gloss = gloss_of(s);
    let w = donor_entries?.iter().find(|e| e.gloss == gloss && !e.retired() && !truthy(e.get("paradigm")))?;
    let form = adapt(&w.form, state, None);
    if form.is_empty() { return None; }
    let rank = 300.0 + jsmath::round(rng.float(0.0, 200.0));
    let did = crate::js::JsStr::js_str(donor_id);
    let mut loan = Map::new();
    loan.insert("from".into(), donor_id.clone());
    loan.insert("borrowingId".into(), json!(format!("species:{}", gloss)));
    loan.insert("kind".into(), json!("loan"));
    loan.insert("strength".into(), json!(1));
    loan.insert("year".into(), year.clone());
    loan.insert("label".into(), json!(format!("the language of the {}'s hearth", gloss)));
    loan.insert("donorForm".into(), json!(w.ipa));
    loan.insert("adapted".into(), json!(word_to_ipa(&form) != w.ipa));
    let mut rest = Rest::new();
    rest.insert("wider".into(), json!(true));
    rest.insert("loan".into(), Value::Object(loan));
    rest.insert("species".into(), note(s, None));
    rest.insert("enteredAt".into(), year.clone());
    let syl = syllabify(&form, &state.pt).len() as f64;
    let class = Some(class_of(&form, "n"));
    Some(new_entry(format!("species:{}:{}", gloss, did), form, gloss, "n".into(), domain(s.get("kind")).into(), rank, class, syl, rest))
}
