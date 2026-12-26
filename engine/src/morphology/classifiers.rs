//! js/engine/morphology/classifiers.js: numeral classifiers. A classifier is a noun bleached into a counting word;
//! a system arises (usually one general word), turns obligatory, gains and loses classes, the general one spreads,
//! and it can fuse onto the numeral or fade. The words are lexicon entries (pos 'clf'); the system's settings sit in
//! paradigm.categories.classifiers, read and written here as JSON (`Value`), as the JS spreads and adds to it.
use crate::features::word_to_ipa;
use crate::js::{self, JsStr, KeyOrder};
use crate::jsmath;
use crate::morphology::gender::ANIMATE_GLOSSES;
use crate::phonology::phonotactics::{syllabify, PtView};
use crate::rng::Rng;
use crate::types::{truthy, Entry, Ph, Rest, Word};
use crate::fx::{IndexMap, IndexSet};
use serde_json::{json, Map, Value};
use std::borrow::Cow;

/// A class: `{label, sources, weight, attested}`.
#[derive(Clone, Copy, Debug)]
pub struct ClassifierClass { pub label: &'static str, pub sources: &'static [&'static str], pub weight: f64, pub attested: &'static str }

/// CLASSIFIER_CLASSES, in its key order.
pub const CLASSIFIER_CLASSES: &[(&str, ClassifierClass)] = &[
    ("GEN", ClassifierClass { label: "general", sources: &["thing", "piece", "fruit", "grain"], weight: 0.0,
        attested: "Mandarin \u{4e2a} g\u{e8}, once \"bamboo stalk\"; Malay buah \"fruit\"; Turkish tane \"grain\"; Vietnamese c\u{e1}i \"thing\"" }),
    ("HUM", ClassifierClass { label: "people", sources: &["person", "man (male)", "mouth", "name"], weight: 1.0,
        attested: "Thai khon and Malay orang \"person\"; Mandarin \u{53e3} k\u{01d2}u \"mouth\" for the members of a household, \u{540d} m\u{ed}ng \"name\"" }),
    ("ANI", ClassifierClass { label: "animals", sources: &["body", "tail", "head", "animal"], weight: 0.9,
        attested: "Thai tua \"body\", Malay ekor \"tail\", Mandarin \u{5934} t\u{f3}u \"head\" for cattle and pigs" }),
    ("LONG", ClassifierClass { label: "long things", sources: &["branch", "stick", "root", "rope"], weight: 0.85,
        attested: "Mandarin \u{6761} ti\u{e1}o \"twig\" and \u{6839} g\u{113}n \"root\", Japanese \u{672c} hon \"root\", Malay batang \"trunk\"" }),
    ("FLAT", ClassifierClass { label: "flat things", sources: &["leaf", "skin", "bark", "cloth"], weight: 0.75,
        attested: "Thai bai \"leaf\", Malay helai \"strand, sheet\", Mandarin \u{5f20} zh\u{101}ng \"spread out\" and \u{7247} pi\u{e0}n \"slice\"" }),
    ("ROUND", ClassifierClass { label: "small round things", sources: &["seed", "grain", "eye", "egg", "stone"], weight: 0.7,
        attested: "Malay biji \"seed\", Mandarin \u{9897} k\u{113} \"kernel\" and \u{7c92} l\u{ec} \"grain\", Thai l\u{fb}uk \"child, fruit\"" }),
    ("PLANT", ClassifierClass { label: "plants", sources: &["tree", "root", "grass"], weight: 0.45,
        attested: "Mandarin \u{68f5} k\u{113}, Thai t\u{f4}n \"trunk\", Malay pohon \"tree\"" }),
    ("TOOL", ClassifierClass { label: "tools and vehicles", sources: &["hand", "hold", "stick"], weight: 0.4,
        attested: "Mandarin \u{628a} b\u{01ce} \"grasp\" for knives, chairs and keys; Thai khan \"handle, stalk\" for carts, spoons and umbrellas" }),
    ("BLD", ClassifierClass { label: "buildings and places", sources: &["back", "house", "roof"], weight: 0.35,
        attested: "Thai l\u{103}ng \"back\" for houses; Mandarin \u{5ea7} zu\u{f2} \"seat\" for buildings, bridges and mountains" }),
];

/// `CLASSIFIER_CLASSES[cls]`
pub fn class_of(cls: &str) -> Option<&'static ClassifierClass> { CLASSIFIER_CLASSES.iter().find(|(k, _)| *k == cls).map(|(_, v)| v) }
fn cc(cls: &str) -> &'static ClassifierClass { class_of(cls).unwrap_or_else(|| panic!("Cannot read properties of undefined (reading 'label')")) }

/// CLASSIFIER_USE
pub const CLASSIFIER_USE: &[(&str, &str)] = &[
    ("optional", "optional, as Turkish tane and Persian t\u{101}"),
    ("obligatory", "obligatory, as in Mandarin, Thai and Japanese"),
];

/// CLASSIFIER_RATES: how likely a family starts with a system, by type.
pub const CLASSIFIER_RATES: &[(&str, [(&str, f64); 3])] = &[
    ("isolating", [("none", 0.3), ("optional", 0.2), ("obligatory", 0.5)]),
    ("agglutinative", [("none", 0.72), ("optional", 0.14), ("obligatory", 0.14)]),
    ("fusional", [("none", 0.78), ("optional", 0.18), ("obligatory", 0.04)]),
    ("polysynthetic", [("none", 0.84), ("optional", 0.08), ("obligatory", 0.08)]),
];
fn rates(t: &str) -> Option<[(&'static str, f64); 3]> { CLASSIFIER_RATES.iter().find(|(k, _)| *k == t).map(|(_, v)| *v) }
/// BOUND_RATE
fn bound_rate(t: &str) -> Option<f64> { match t { "isolating" => Some(0.0), "agglutinative" => Some(0.5), "polysynthetic" => Some(0.6), "fusional" => Some(0.3), _ => None } }

const COLLECTIVE: &[&str] = &["army", "crowd", "tribe", "clan", "people", "family"];
const LONG_NOUNS: &[&str] = &["stick", "rope", "rope (thick)", "spear", "road", "river", "path", "arrow", "hair", "thread", "stream",
    "street", "snake", "worm", "tail", "branch", "root", "bone", "leg", "arm", "finger", "neck", "tongue", "pole", "belt", "vine", "line"];
const FLAT_NOUNS: &[&str] = &["leaf", "skin", "bark", "cloth", "paper", "letter", "picture", "map", "blanket", "feather", "wing",
    "board", "plate", "page", "face", "door", "mat", "sail", "shield"];
const ROUND_NOUNS: &[&str] = &["egg", "fruit", "stone", "eye", "seed", "grain", "nut", "berry", "moon", "sun", "star", "heart",
    "tooth", "ball", "pearl", "drop", "bead", "bean", "pea", "apple", "wheel", "cup", "pot", "bowl", "basket", "bag", "box", "jar"];
const PLANT_NOUNS: &[&str] = &["tree", "grass", "flower", "plant", "bush", "vine", "bamboo", "reed", "crop", "forest"];
const TOOL_NOUNS: &[&str] = &["knife", "axe", "sword", "bow", "hammer", "saw", "plough", "sickle", "needle", "key", "spoon", "chair",
    "boat", "ship", "cart", "wagon", "net", "umbrella", "fan", "gun", "pen", "brush", "comb", "drum", "weapon", "tool", "oar", "loom"];
const BUILDING_NOUNS: &[&str] = &["house", "village", "city", "town", "temple", "wall", "bridge", "tower", "palace", "castle", "mountain",
    "hill", "island", "school", "shop", "market", "room", "home", "tomb", "fort", "hut", "tent", "well", "harbour", "country"];
const BORDERLINE: &[(&str, [&str; 2])] = &[
    ("fish", ["ANI", "LONG"]), ("snake", ["LONG", "ANI"]), ("worm", ["LONG", "ANI"]), ("eel", ["LONG", "ANI"]),
    ("table", ["FLAT", "ANI"]), ("bed", ["FLAT", "ANI"]), ("chair", ["TOOL", "ANI"]), ("tree", ["PLANT", "LONG"]), ("spear", ["LONG", "TOOL"]),
    ("bow", ["TOOL", "LONG"]), ("boat", ["TOOL", "LONG"]), ("ship", ["TOOL", "BLD"]), ("river", ["LONG", "BLD"]), ("road", ["LONG", "BLD"]),
    ("mountain", ["BLD", "ROUND"]), ("hill", ["BLD", "ROUND"]), ("island", ["BLD", "ROUND"]), ("cup", ["ROUND", "TOOL"]), ("pot", ["ROUND", "TOOL"]),
    ("door", ["FLAT", "TOOL"]), ("wheel", ["ROUND", "TOOL"]), ("letter", ["FLAT", "ROUND"]), ("head", ["ROUND", "ANI"]),
];
const UNITS: &[&str] = &["day", "night", "year", "month", "week", "hour", "moment", "season", "winter", "summer"];

/// The JS tables, for the parity export: COLLECTIVE .. UNITS, BORDERLINE as pairs.
pub fn tables() -> Value {
    json!({"COLLECTIVE": COLLECTIVE, "LONG_NOUNS": LONG_NOUNS, "FLAT_NOUNS": FLAT_NOUNS, "ROUND_NOUNS": ROUND_NOUNS, "PLANT_NOUNS": PLANT_NOUNS,
        "TOOL_NOUNS": TOOL_NOUNS, "BUILDING_NOUNS": BUILDING_NOUNS, "BORDERLINE": BORDERLINE.iter().map(|(k, v)| json!([k, v])).collect::<Vec<_>>(), "UNITS": UNITS,
        "BOUND_RATE": [["isolating", 0], ["agglutinative", 0.5], ["polysynthetic", 0.6], ["fusional", 0.3]],
        "RISE": RISE, "TO_OBLIGATORY": TO_OBLIGATORY, "TO_OPTIONAL": TO_OPTIONAL, "LOSE_OPTIONAL": LOSE_OPTIONAL, "GROW": GROW, "CLASS_LOSS": CLASS_LOSS,
        "MAX_CLASSES": MAX_CLASSES, "STEP": STEP})
}

/// An entry by id, as a JS Map of the lexicon gives it (the last of a repeated id).
pub type ById<'a> = IndexMap<&'a str, &'a Entry>;
pub fn by_id(entries: &[Entry]) -> ById<'_> { let mut m = IndexMap::default(); for e in entries { m.insert(e.id.as_str(), e); } m }

/// `classifierCandidates(entry, byId, depth)`: the classes a noun could take, best first ('SELF' for a unit).
pub fn classifier_candidates(entry: Option<&Entry>, by_id: Option<&ById>, depth: usize) -> Vec<&'static str> {
    let Some(entry) = entry else { return vec![] };
    if entry.pos != "n" || depth > 4 { return vec![]; }
    let head = entry.get("compoundOf").and_then(|c| c.get("head")).filter(|h| truthy(Some(h)));
    if let (Some(head), Some(by)) = (head, by_id) {
        if let Some(h) = head.as_str().and_then(|k| by.get(k)) {
            if !std::ptr::eq(*h, entry) && h.pos == "n" { return classifier_candidates(Some(h), by_id, depth + 1); }
        }
    }
    let affix = entry.derived_from.as_ref().map(|d| d.affix.as_str()).filter(|a| !a.is_empty());
    match affix {
        Some("AGENT") => return vec!["HUM"],
        Some("INSTRUMENT") => return vec!["TOOL"],
        Some("PLACE") => return vec!["BLD"],
        _ => {}
    }
    if let (Some(affix), Some(by)) = (affix, by_id) {
        let base = by.get(entry.derived_from.as_ref().unwrap().base.as_str());
        if let Some(b) = base {
            if !std::ptr::eq(*b, entry) && b.pos == "n" && ["DIM", "AUG", "COLL"].contains(&affix) { return classifier_candidates(Some(b), by_id, depth + 1); }
        }
    }
    let g = entry.gloss.as_str();
    let has = |set: &[&str]| set.contains(&g);
    if has(UNITS) { return vec!["SELF"]; }
    if let Some((_, b)) = BORDERLINE.iter().find(|(k, _)| *k == g) { return b.to_vec(); }
    if has(COLLECTIVE) { return vec![]; }
    if entry.domain == "person" || entry.domain == "kinship" || has(ANIMATE_GLOSSES) { return vec!["HUM"]; }
    if entry.domain == "animal" { return vec!["ANI"]; }
    if has(LONG_NOUNS) { return vec!["LONG"]; }
    if has(FLAT_NOUNS) { return vec!["FLAT"]; }
    if has(ROUND_NOUNS) { return vec!["ROUND"]; }
    if has(PLANT_NOUNS) || entry.domain == "plant" { return vec!["PLANT"]; }
    if has(TOOL_NOUNS) { return vec!["TOOL"]; }
    if has(BUILDING_NOUNS) { return vec!["BLD"]; }
    vec![]
}

/// The module's FNV-style hash, over code points (each by its first UTF-16 unit).
fn hash(s: &str) -> u32 {
    let mut h: u32 = 2166136261;
    for ch in s.chars() {
        let mut b = [0u16; 2];
        h ^= ch.encode_utf16(&mut b)[0] as u32;
        h = h.wrapping_mul(16777619);
    }
    h
}
fn unit(s: &str) -> f64 { (hash(s) % 100000) as f64 / 100000.0 }

/// `String(x)` of a key that may be absent (undefined).
fn tpl(v: Option<&Value>) -> String { v.map_or("undefined".into(), |x| x.js_str()) }

fn classes_of(system: &Value) -> Vec<String> { system.get("classes").and_then(|c| c.as_array()).map(|a| a.iter().map(|x| x.js_str()).collect()).unwrap_or_default() }

/// `classifierOf(entry, system, byId)`: the class a noun is counted with ('GEN', 'SELF', a class), or None.
pub fn classifier_of(entry: Option<&Entry>, system: Option<&Value>, by_id: Option<&ById>) -> Option<&'static str> {
    let system = system.filter(|s| truthy(Some(s)))?;
    let entry = entry?;
    if entry.pos != "n" { return None; }
    let cands = classifier_candidates(Some(entry), by_id, 0);
    if cands.first() == Some(&"SELF") { return Some("SELF"); }
    let seed = tpl(system.get("seed"));
    let order: Vec<&str> = if cands.len() > 1 && unit(&format!("{}|pick|{}", seed, entry.id)) < 0.35 {
        let mut o = vec![cands[1], cands[0]];
        o.extend(cands[2..].iter().copied());
        o
    } else { cands };
    let classes = classes_of(system);
    for (i, c) in order.iter().enumerate() {
        if !classes.iter().any(|x| x == c) { continue; }
        let level = system.get("erosion").and_then(|e| e.get(*c)).filter(|v| !v.is_null()).and_then(|v| v.as_f64()).unwrap_or(0.0);
        if unit(&format!("{}|erode|{}|{}", seed, entry.id, c)) < if i == 0 { level * 0.6 } else { level } { return Some("GEN"); }
        return Some(c);
    }
    Some("GEN")
}

/// `classifierWord(entries, cls)`: the live classifier word for a class.
pub fn classifier_word<'a, E: std::borrow::Borrow<Entry>>(entries: &'a [E], cls: &str) -> Option<&'a Entry> {
    entries.iter().map(|e| e.borrow()).find(|e| e.get("classifier").and_then(|c| c.as_str()) == Some(cls) && !e.retired())
}

/// firstSyllable: what a classifier keeps once it is an ending.
fn first_syllable(form: &[Ph], pt: &PtView) -> Word {
    let ss = syllabify(form, pt);
    let out: Word = match ss.first() { Some(s) => s.onset.iter().chain(s.nucleus.iter()).chain(s.coda.iter()).cloned().collect(), None => form.to_vec() };
    if !out.is_empty() { out } else { form.to_vec() }
}

/// `makeClassifier(cls, source, phonotactics, {bound, year})`: a classifier word made from a noun.
pub fn make_classifier(cls: &str, source: &Entry, pt: &PtView, bound: bool, year: Value) -> Entry {
    let form = if bound { first_syllable(&source.form, pt) } else { source.form.clone() };
    let c = cc(cls);
    let mut rest = Rest::new();
    rest.insert("classifier".into(), json!(cls));
    rest.insert("paradigm".into(), json!({"cls": "clf", "cell": format!("CLF.{}", cls), "stem": source.id, "stemGloss": source.gloss}));
    rest.insert("grammaticalisedFrom".into(), json!({"lexeme": source.id, "gloss": source.gloss, "year": year, "cline": format!("classifier-{}", cls), "attested": c.attested}));
    Entry::new(crate::types::EntryData {
        id: format!("clf:{}:{}", cls, source.id),
        ipa: word_to_ipa(&form),
        syllables: Some(syllabify(&form, pt).len() as f64),
        form,
        gloss: format!("classifier: {}", c.label),
        pos: "clf".into(),
        domain: "grammar".into(),
        core: false,
        rank: jsmath::max(1.0, source.rank),
        zipf: Some(0.0),
        class: None,
        shape: None,
        stress_index: None,
        irregular: false,
        derived_from: None,
        rest,
        key_order: KeyOrder::default(),
    })
}

/// `drawClassifierSpec(rng, type, gender, declared)`: `{spec, reason}` (spec null for none).
pub fn draw_classifier_spec(rng: &mut Rng, kind: &str, gender: Option<&str>, declared: Option<&str>) -> Value {
    let mut use_: String = declared.filter(|d| !d.is_empty()).map(|s| s.to_string()).unwrap_or_default();
    let mut reason = "set in lang-config".to_string();
    let gendered = gender.is_some_and(|g| !g.is_empty() && g != "none");
    if use_.is_empty() {
        let mut w = rates(kind).unwrap_or_else(|| rates("agglutinative").unwrap());
        if gendered { w[1].1 *= 0.15; w[2].1 *= 0.15; }
        use_ = rng.pick_weighted(&w, |k| k.1).unwrap().0.to_string();
        reason = if use_ == "none" { "no numeral classifiers, as about two languages in three".into() } else {
            format!("{} numeral classifiers, drawn at Earth's rates for a{} {} language{}", use_, if kind == "agglutinative" { "n" } else { "" }, kind,
                if gendered { " with gender" } else { "" })
        };
    }
    let order = if rng.bool(0.85) { "num-clf" } else { "clf-num" };
    let bound = rng.bool(bound_rate(kind).unwrap_or(0.3));
    let with_dem = rng.bool(0.65);
    let definite = rng.bool(0.12);
    let count = if use_ == "obligatory" { rng.int(3, 8) as f64 } else if rng.bool(0.45) { 1.0 } else { 0.0 };
    if use_ == "none" { return json!({"spec": null, "reason": reason}); }
    let obl = use_ == "obligatory";
    json!({"spec": {"use": use_, "order": order, "bound": bound, "withDem": obl && !bound && with_dem, "definite": obl && !bound && with_dem && definite, "count": count}, "reason": reason})
}

/// sourcesOf: the live lexemes a classifier can grow from, by gloss (the first of each).
fn sources_of(entries: &[Entry]) -> IndexMap<&str, &Entry> {
    let mut m = IndexMap::default();
    for e in entries {
        if e.retired() || truthy(e.get("paradigm")) || !(e.pos == "n" || e.pos == "v") { continue; }
        m.entry(e.gloss.as_str()).or_insert(e);
    }
    m
}

/// pickSource: the noun a class grows from, the commoner path first.
fn pick_source<'a>(cls: &str, by_gloss: &IndexMap<&str, &'a Entry>, used: &mut IndexSet<String>, rng: &mut Rng) -> Option<&'a Entry> {
    let avail: Vec<&Entry> = cc(cls).sources.iter().filter_map(|g| by_gloss.get(g).copied()).filter(|e| !used.contains(&e.id) && !e.form.is_empty()).collect();
    if avail.is_empty() { return None; }
    let idx = rng.pick_weighted_index(avail.len(), |i| {
        let first = avail.iter().position(|x| std::ptr::eq(*x, avail[i])).unwrap();
        1.0 / jsmath::pow(1.0 + first as f64, 1.5)
    }).unwrap();
    let e = avail[idx];
    used.insert(e.id.clone());
    Some(e)
}

/// `buildClassifierSystem(entries, spec, phonotactics, rng, {seed, year})`: the proto's classifier words and system
/// (`seed` None: no key).
pub fn build_classifier_system(entries: &[Entry], spec: Option<&Value>, pt: &PtView, rng: &mut Rng, seed: Option<&Value>, year: Value) -> (Option<Value>, Vec<Entry>) {
    let Some(spec) = spec.filter(|s| truthy(Some(s))) else { return (None, vec![]) };
    let by_gloss = sources_of(entries);
    let mut used: IndexSet<String> = IndexSet::default();
    let Some(gen) = pick_source("GEN", &by_gloss, &mut used, rng) else { return (None, vec![]) };
    let bound = truthy(spec.get("bound"));
    let mut made = vec![make_classifier("GEN", gen, pt, bound, year.clone())];
    let mut pool: Vec<&str> = CLASSIFIER_CLASSES.iter().map(|(k, _)| *k).filter(|c| *c != "GEN").collect();
    let count = spec.get("count").and_then(|c| c.as_f64()).unwrap_or(f64::NAN);
    let mut i = 0.0;
    while i < count && !pool.is_empty() {
        let cls: &str = if spec.get("use").and_then(|u| u.as_str()) == Some("optional") { "HUM" } else { rng.pick_weighted(&pool, |c| cc(c).weight).copied().unwrap() };
        // pool.splice(pool.indexOf(cls), 1): -1 takes the last
        let at = pool.iter().position(|c| *c == cls).unwrap_or(pool.len() - 1);
        pool.remove(at);
        if let Some(src) = pick_source(cls, &by_gloss, &mut used, rng) { made.push(make_classifier(cls, src, pt, bound, year.clone())); }
        i += 1.0;
    }
    let mut sys = Map::new();
    for k in ["use", "order", "bound", "withDem", "definite"] { sys.insert(k.into(), spec.get(k).cloned().unwrap_or(Value::Null)); }
    for k in ["use", "order", "bound", "withDem", "definite"] { if spec.get(k).is_none() { sys.shift_remove(k); } }
    sys.insert("classes".into(), json!(made.iter().map(|m| m.get("classifier").cloned().unwrap()).collect::<Vec<_>>()));
    sys.insert("erosion".into(), json!({}));
    if let Some(s) = seed { sys.insert("seed".into(), s.clone()); }
    sys.insert("since".into(), year);
    (Some(Value::Object(sys)), made)
}

// --- change ----------------------------------------------------------------------------------------------------

const RISE: [(&str, f64); 4] = [("isolating", 0.45), ("agglutinative", 0.035), ("polysynthetic", 0.03), ("fusional", 0.012)];
const TO_OBLIGATORY: [(&str, f64); 4] = [("isolating", 0.3), ("agglutinative", 0.08), ("polysynthetic", 0.08), ("fusional", 0.04)];
const TO_OPTIONAL: f64 = 0.06;
const LOSE_OPTIONAL: f64 = 0.07;
const GROW: [(&str, f64); 2] = [("obligatory", 1.0), ("optional", 0.2)];
const CLASS_LOSS: f64 = 0.05;
const MAX_CLASSES: f64 = 9.0;
const STEP: f64 = 250.0;
fn lookup(t: &[(&str, f64)], k: &str) -> Option<f64> { t.iter().find(|(x, _)| *x == k).map(|(_, v)| *v) }

/// The system planClassifiers carries: `{...cats.classifiers, classes}` as an ordered object, `classes` and
/// `erosion` read out.
struct Sys { obj: Map<String, Value>, classes: Vec<String> }
impl Sys {
    fn get(&self, k: &str) -> Option<&Value> { self.obj.get(k) }
    fn set(&mut self, k: &str, v: Value) { self.obj.insert(k.into(), v); }
    fn use_(&self) -> String { tpl(self.obj.get("use")) }
    fn erosion(&self, c: &str) -> f64 { self.obj.get("erosion").and_then(|e| e.get(c)).filter(|v| !v.is_null()).and_then(|v| v.as_f64()).unwrap_or(0.0) }
}

/// `planClassifiers(state, rng, {from, to, rate, key, pressure})` with `state.paradigm?.categories` and
/// `state.entries`: a lifetime's changes to the classifier system, dated events in order.
#[allow(clippy::too_many_arguments)]
pub fn plan_classifiers(categories: Option<&Value>, entries: &[Entry], rng: &mut Rng, from: f64, to: Option<f64>, rate: f64, key: &str, pressure: f64) -> Vec<Value> {
    let Some(cats) = categories.filter(|c| truthy(Some(c))) else { return vec![] };
    let years = jsmath::max(0.0, to.unwrap_or(from) - from);
    if years <= 0.0 { return vec![]; }
    let kind: String = cats.get("type").filter(|t| truthy(Some(t))).map(|t| t.js_str()).unwrap_or_else(|| "agglutinative".into());
    let by_gloss = sources_of(entries);
    let mut used: IndexSet<String> = IndexSet::default();
    // (a lexeme that is not a string never matches an id)
    for e in entries { if truthy(e.get("classifier")) && !e.retired() { if let Some(l) = e.get("grammaticalisedFrom").and_then(|g| g.get("lexeme")).and_then(|l| l.as_str()) { used.insert(l.to_string()); } } }
    let mut sys: Option<Sys> = cats.get("classifiers").filter(|c| truthy(Some(c))).map(|c| Sys { obj: c.as_object().cloned().unwrap_or_default(), classes: classes_of(c) });
    let genders = cats.get("genders").and_then(|g| g.as_array()).is_some_and(|g| !g.is_empty());
    let plural = kind != "isolating" && cats.get("numbers").and_then(|n| n.as_array()).is_some_and(|n| n.iter().any(|x| x.as_str() != Some("SG")));
    let mut events: Vec<Value> = vec![];
    let mut erosion: IndexMap<String, f64> = IndexMap::default();
    let flush = |year: f64, sys: &Option<Sys>, erosion: &mut IndexMap<String, f64>, events: &mut Vec<Value>| {
        let mut amounts = Map::new();
        for (c, a) in erosion.iter() {
            if *a > 0.005 && sys.as_ref().is_some_and(|s| s.classes.contains(c)) { amounts.insert(c.clone(), json!(js::str_to_num(&js::to_fixed(*a, 3)))); }
        }
        if !amounts.is_empty() {
            events.push(json!({"kind": "classifier", "step": "erosion", "year": year, "amounts": amounts, "note": "the general classifier spread to nouns that had taken a specific one"}));
        }
        erosion.clear();
    };

    let mut t = 0.0;
    while t < years {
        let dt = jsmath::min(STEP, years - t);
        let k = (dt / 1000.0) * rate;
        let year = jsmath::round(from + t + dt * rng.float(0.2, 0.8));
        if sys.is_none() {
            let p = lookup(&RISE, &kind).unwrap_or(0.03) * k * (if genders { 0.15 } else { 1.0 }) * (if plural { 0.5 } else { 1.0 }) * (1.0 + 4.0 * pressure);
            if !rng.bool(p) { t += STEP; continue; }
            let mut classes: Vec<Value> = vec![];
            let Some(gen) = pick_source("GEN", &by_gloss, &mut used, rng) else { t += STEP; continue };
            classes.push(json!({"cls": "GEN", "sourceId": gen.id, "sourceGloss": gen.gloss}));
            if rng.bool(0.45) {
                if let Some(h) = pick_source("HUM", &by_gloss, &mut used, rng) { classes.push(json!({"cls": "HUM", "sourceId": h.id, "sourceGloss": h.gloss})); }
            }
            let order = if rng.bool(0.85) { "num-clf" } else { "clf-num" };
            let bound = rng.bool(bound_rate(&kind).unwrap_or(0.3) * 0.5);
            let seed = format!("{}@{}", key, js::num_to_string(year));
            let note = format!("\"{}\" came into use as a word for counting things{}", gen.gloss,
                if classes.len() > 1 { format!(", and \"{}\" for counting people", classes[1]["sourceGloss"].js_str()) } else { String::new() });
            let cls_list: Vec<Value> = classes.iter().map(|c| c["cls"].clone()).collect();
            events.push(json!({"kind": "classifier", "step": "rise", "year": year, "use": "optional", "order": order, "bound": bound, "seed": seed, "classes": classes,
                "note": note,
                "attested": "Turkish tane (from \"grain\") and Persian t\u{101} are optional general classifiers; Han Chinese began counting with such words where Old Chinese mostly had not"}));
            let obj = json!({"use": "optional", "order": order, "bound": bound, "withDem": false, "definite": false, "classes": cls_list, "erosion": {}, "seed": seed, "since": year});
            sys = Some(Sys { classes: classes_of(&obj), obj: obj.as_object().unwrap().clone() });
            t += STEP;
            continue;
        }
        let s = sys.as_mut().unwrap();
        let specific: Vec<String> = s.classes.iter().filter(|c| *c != "GEN").cloned().collect();
        if s.use_() == "optional" {
            if rng.bool(lookup(&TO_OBLIGATORY, &kind).unwrap_or(0.2) * k) {
                events.push(json!({"kind": "classifier", "step": "obligatory", "year": year, "note": "a numeral could no longer stand before a noun without its classifier",
                    "attested": "Chinese classifiers, occasional in Old Chinese, were obligatory by Middle Chinese; Bengali -\u{1e6d}a and -jon, optional in Middle Bengali, are close to obligatory now"}));
                s.set("use", json!("obligatory"));
            } else if rng.bool(LOSE_OPTIONAL * k * if !specific.is_empty() { 0.5 } else { 1.5 }) {
                flush(year, &sys, &mut erosion, &mut events);
                events.push(json!({"kind": "classifier", "step": "lost", "year": year, "note": "counting words fell out of use; numerals stand before the bare noun again",
                    "attested": "an optional general classifier can simply be dropped, as Hungarian darab and English \"head\" (of cattle) are a choice, not a rule"}));
                sys = None;
                t += STEP;
                continue;
            }
        } else if rng.bool(TO_OPTIONAL * k) {
            events.push(json!({"kind": "classifier", "step": "optional", "year": year, "note": "classifiers became a choice after numerals rather than a rule",
                "attested": "colloquial Indonesian often counts without the classifiers buah and ekor that formal Malay keeps"}));
            s.set("use", json!("optional"));
        }
        let missing: Vec<&str> = CLASSIFIER_CLASSES.iter().map(|(c, _)| *c).filter(|c| *c != "GEN" && !s.classes.iter().any(|x| x == c)).collect();
        if !missing.is_empty() && (s.classes.len() as f64) < MAX_CLASSES && rng.bool(lookup(&GROW, &s.use_()).unwrap_or(0.1) * k) {
            let cls = *rng.pick_weighted(&missing, |c| cc(c).weight).unwrap();
            if let Some(src) = pick_source(cls, &by_gloss, &mut used, rng) {
                events.push(json!({"kind": "classifier", "step": "new-class", "year": year, "cls": cls, "sourceId": src.id, "sourceGloss": src.gloss,
                    "note": format!("\"{}\" became the classifier for {}", src.gloss, cc(cls).label), "attested": cc(cls).attested}));
                s.classes.push(cls.to_string());
                s.set("classes", json!(s.classes));
            }
        }
        if !specific.is_empty() {
            let worn = specific.iter().fold(0.0, |acc, c| acc + s.erosion(c) + erosion.get(c).copied().unwrap_or(0.0)) / specific.len() as f64;
            if rng.bool(CLASS_LOSS * specific.len() as f64 * k * (if s.use_() == "optional" { 1.5 } else { 1.0 }) * (1.0 + 3.0 * worn)) {
                let cls = rng.pick(&specific).unwrap().clone();
                events.push(json!({"kind": "classifier", "step": "class-lost", "year": year, "cls": cls,
                    "note": format!("the classifier for {} fell out of use; its nouns are counted with the general one", cc(&cls).label),
                    "attested": "colloquial Mandarin counts with g\u{e8} much that the written language counts with a specific classifier"}));
                s.classes.retain(|c| *c != cls);
                s.set("classes", json!(s.classes));
                erosion.shift_remove(&cls);
            }
        }
        for c in s.classes.clone() { if c != "GEN" { let v = erosion.get(&c).copied().unwrap_or(0.0) + rng.float(0.0, 0.12) * k; erosion.insert(c, v); } }
        if s.use_() == "obligatory" && !truthy(s.get("bound")) {
            if !truthy(s.get("withDem")) && rng.bool(0.2 * k) {
                events.push(json!({"kind": "classifier", "step": "with-dem", "year": year, "value": true, "note": "classifiers came into use with \"this\" and \"that\" as well as with numerals",
                    "attested": "Mandarin zh\u{e8} b\u{11b}n sh\u{16b}, \"this CLF book\""}));
                s.set("withDem", json!(true));
            } else if truthy(s.get("withDem")) && !truthy(s.get("definite")) && !truthy(cats.get("definite"))
                && !truthy(cats.get("articles").and_then(|a| a.get("definite"))) && rng.bool(0.06 * k) {
                events.push(json!({"kind": "classifier", "step": "definite", "year": year, "value": true, "note": "a classifier alone before a noun came to make it definite",
                    "attested": "Cantonese zek3 gau2, \"CLF dog\", is \"the dog\"; so in Hmong and Wenzhounese"}));
                s.set("definite", json!(true));
            }
        }
        if !truthy(s.get("bound")) && kind != "isolating" && rng.bool(0.08 * k) {
            events.push(json!({"kind": "classifier", "step": "bound", "year": year, "note": "the classifiers fused onto the numerals as endings",
                "attested": "Japanese san-bon, \"three long things\", and the Mayan numeral classifiers are endings on the numeral"}));
            s.set("bound", json!(true));
            s.set("withDem", json!(false));
            s.set("definite", json!(false));
        }
        if (t / STEP) % 2.0 == 1.0 { flush(year, &sys, &mut erosion, &mut events); }
        t += STEP;
    }
    if sys.is_some() { flush(jsmath::round(from + years * 0.95), &sys, &mut erosion, &mut events); }
    events
}

/// What applyClassifiers returns (`entries` None: the input itself; `categories` None: null).
pub struct Applied<'a> { pub entries: Option<Vec<Cow<'a, Entry>>>, pub applied: Vec<Value>, pub categories: Option<Value> }

/// `applyClassifiers(entries, events, {phonotactics, categories})`.
pub fn apply_classifiers<'a>(entries: &'a [Entry], events: &[Value], pt: &PtView, categories: Option<&Value>) -> Applied<'a> {
    if events.is_empty() { return Applied { entries: None, applied: vec![], categories: None }; }
    let mut out: Vec<Cow<Entry>> = entries.iter().map(Cow::Borrowed).collect();
    let mut sys: Option<Map<String, Value>> = categories.and_then(|c| c.get("classifiers")).filter(|c| truthy(Some(c))).map(|c| {
        let mut o = c.as_object().cloned().unwrap_or_default();
        o.insert("classes".into(), json!(classes_of(c)));
        let er = c.get("erosion").filter(|e| truthy(Some(e))).and_then(|e| e.as_object()).cloned().unwrap_or_default();
        o.insert("erosion".into(), Value::Object(er));
        o
    });
    let mut applied = vec![];
    let cls_list = |s: &Map<String, Value>| -> Vec<String> { s.get("classes").map(classes_of_arr).unwrap_or_default() };
    for ev in events {
        let step = ev.get("step").and_then(|s| s.as_str()).unwrap_or("");
        if step == "rise" {
            if sys.is_some() { continue; }
            let mut made = vec![];
            let bound = truthy(ev.get("bound"));
            for c in ev.get("classes").and_then(|c| c.as_array()).cloned().unwrap_or_default() {
                let id = tpl(c.get("sourceId"));
                if let Some(src) = out.iter().find(|e| e.id == id).filter(|e| !e.form.is_empty()) {
                    made.push(make_classifier(&tpl(c.get("cls")), src, pt, bound, ev.get("year").cloned().unwrap_or(Value::Null)));
                }
            }
            if !made.iter().any(|m| m.get("classifier").and_then(|c| c.as_str()) == Some("GEN")) { continue; }
            let classes: Vec<Value> = made.iter().map(|m| m.get("classifier").cloned().unwrap()).collect();
            out.extend(made.into_iter().map(Cow::Owned));
            let mut o = Map::new();
            for (k, v) in [("use", ev.get("use")), ("order", ev.get("order")), ("bound", ev.get("bound"))] { if let Some(v) = v { o.insert(k.into(), v.clone()); } }
            o.insert("withDem".into(), json!(false));
            o.insert("definite".into(), json!(false));
            o.insert("classes".into(), Value::Array(classes));
            o.insert("erosion".into(), json!({}));
            if let Some(v) = ev.get("seed") { o.insert("seed".into(), v.clone()); }
            if let Some(v) = ev.get("year") { o.insert("since".into(), v.clone()); }
            sys = Some(o);
        } else if sys.is_none() {
            continue;
        } else {
            let s = sys.as_mut().unwrap();
            match step {
                "new-class" => {
                    let cls = tpl(ev.get("cls"));
                    if cls_list(s).contains(&cls) { continue; }
                    let id = tpl(ev.get("sourceId"));
                    let Some(src) = out.iter().find(|e| e.id == id).filter(|e| !e.form.is_empty()) else { continue };
                    let made = make_classifier(&cls, src, pt, truthy(s.get("bound")), ev.get("year").cloned().unwrap_or(Value::Null));
                    out.push(Cow::Owned(made));
                    let mut cl = cls_list(s);
                    cl.push(cls);
                    s.insert("classes".into(), json!(cl));
                }
                "class-lost" => {
                    let cls = tpl(ev.get("cls"));
                    if cls == "GEN" || !cls_list(s).contains(&cls) { continue; }
                    out.retain(|e| e.get("classifier").and_then(|c| c.as_str()) != Some(cls.as_str()));
                    let cl: Vec<String> = cls_list(s).into_iter().filter(|c| *c != cls).collect();
                    s.insert("classes".into(), json!(cl));
                    if let Some(Value::Object(er)) = s.get_mut("erosion") { er.shift_remove(&cls); }
                }
                "erosion" => {
                    let cl = cls_list(s);
                    if let Some(Value::Object(am)) = ev.get("amounts") {
                        for (c, a) in am {
                            if !cl.contains(c) { continue; }
                            let Some(Value::Object(er)) = s.get_mut("erosion") else { continue };
                            let cur = er.get(c).filter(|v| truthy(Some(v))).and_then(|v| v.as_f64()).unwrap_or(0.0);
                            let v = jsmath::min(0.7, js::str_to_num(&js::to_fixed(cur + a.as_f64().unwrap_or(f64::NAN), 3)));
                            er.insert(c.clone(), json!(v));
                        }
                    }
                }
                "obligatory" | "optional" => { s.insert("use".into(), json!(step)); }
                "lost" => {
                    out.retain(|e| !truthy(e.get("classifier")));
                    sys = None;
                }
                "with-dem" => { s.insert("withDem".into(), json!(truthy(ev.get("value")))); }
                "definite" => { s.insert("definite".into(), json!(truthy(ev.get("value")))); }
                "bound" => {
                    s.insert("bound".into(), json!(true));
                    s.insert("withDem".into(), json!(false));
                    s.insert("definite".into(), json!(false));
                    for e in out.iter_mut() {
                        if !truthy(e.get("classifier")) { continue; }
                        let form = first_syllable(&e.form, pt);
                        if form.len() == e.form.len() { continue; }
                        let mut n = e.as_ref().clone();
                        n.ipa = word_to_ipa(&form);
                        n.form = form;
                        n.syllables = Some(1.0);
                        *e = Cow::Owned(n);
                    }
                }
                _ => continue,
            }
        }
        applied.push(ev.clone());
    }
    if applied.is_empty() { return Applied { entries: None, applied, categories: None }; }
    let mut cats: Map<String, Value> = categories.and_then(|c| c.as_object()).cloned().unwrap_or_default();
    cats.insert("classifiers".into(), sys.map_or(Value::Null, Value::Object));
    Applied { entries: Some(out), applied, categories: Some(Value::Object(cats)) }
}

fn classes_of_arr(v: &Value) -> Vec<String> { v.as_array().map(|a| a.iter().map(|x| x.js_str()).collect()).unwrap_or_default() }

/// `describeClassifiers(system, entries, spell)`: one line of the system.
pub fn describe_classifiers(system: Option<&Value>, entries: Option<&[Entry]>, spell: Option<&dyn Fn(&Entry) -> String>) -> String {
    let Some(system) = system.filter(|s| truthy(Some(s))) else { return "no numeral classifiers".into() };
    let words: Vec<String> = classes_of(system).iter().map(|c| {
        let w = entries.and_then(|es| classifier_word(es, c));
        let label = class_of(c).map_or(c.clone(), |x| x.label.to_string());
        match w { Some(w) => format!("{} {}", label, match spell { Some(sp) => sp(w), None => w.ipa.clone() }), None => label }
    }).collect();
    format!("numeral classifiers, {}{}: {}", tpl(system.get("use")), if truthy(system.get("bound")) { " (endings on the numeral)" } else { "" }, words.join(", "))
}

/// `formatClassifierChanges(events)`: the readable log.
pub fn format_classifier_changes(events: &[Value]) -> String {
    events.iter().filter(|ev| ev.get("step").and_then(|s| s.as_str()) != Some("erosion"))
        .map(|ev| format!("  c.{}  {}", crate::morphology::paradigm::pad_start(&tpl(ev.get("year")), 5), tpl(ev.get("note")))).collect::<Vec<_>>().join("\n")
}
