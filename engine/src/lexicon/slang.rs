//! js/engine/lexicon/slang.js: a language's swearing culture, its oaths, curses, insults, minced oaths and slang,
//! all made from its own words as it now stands. The tables are `slang_data.json`
//! (scripts/engine-parity/gen-sign-data.mjs). `say(english)` (the translator bound to the language) is a callback
//! whose answer is the translator's JSON (`{sentences, missing}`); an Err is a throw.
use super::calendar::{words_by, StateView};
use crate::features::word_to_ipa;
use crate::js::{char_at16, slice16, JsStr};
use crate::phonology::phonotactics::{repair_clusters, repair_hiatus, syllabify};
use crate::rng::Rng;
use crate::types::{truthy, Entry, Ph, PhType};
use crate::fx::{IndexMap, IndexSet};
use serde_json::{json, Map, Value};
use std::sync::OnceLock;

fn data() -> &'static Value {
    static D: OnceLock<Value> = OnceLock::new();
    D.get_or_init(|| serde_json::from_str(include_str!("slang_data.json")).expect("slang_data.json"))
}
/// `DOMAINS`
pub fn domains() -> &'static Map<String, Value> { data()["DOMAINS"].as_object().unwrap() }
/// `ARCHETYPES`
pub fn archetypes() -> &'static Vec<Value> { data()["ARCHETYPES"].as_array().unwrap() }
/// `SOURCES`
pub fn sources() -> &'static Value { &data()["SOURCES"] }
/// `USES`
pub fn uses() -> &'static Value { &data()["USES"] }

/// What slang.js reads of a state: calendar's view (entries, phonotactics, spelling, syntax) and the inventory's vowels.
pub struct SlangState<'a> {
    pub view: StateView<'a>,
    /// `state.inventory?.vowels` (None where the state has no inventory)
    pub vowels: Option<Vec<Ph>>,
}

fn pick_share<'a, T>(rng: &mut Rng, items: &'a [(T, f64)]) -> &'a T {
    let total = items.iter().fold(0.0, |a, x| a + x.1);
    let mut r = rng.float(0.0, total);
    for x in items { r -= x.1; if r < 0.0 { return &x.0; } }
    &items[items.len() - 1].0
}

fn s<'a>(v: &'a Value, k: &str) -> &'a str { v.get(k).and_then(|x| x.as_str()).unwrap_or("") }
fn tpl(v: Option<&Value>) -> String { v.map_or("undefined".into(), |v| v.js_str()) }
fn cap(text: &str) -> String { format!("{}{}", char_at16(text, 0).to_uppercase(), slice16(text, 1, None)) }

/// `swearingCulture(familySeed, langKey, {faith, tabooed})`. `faith` is `{name, year}` or None.
pub fn swearing_culture(family_seed: &dyn JsStr, lang_key: &dyn JsStr, faith: Option<&Value>, tabooed: &IndexSet<String>) -> Value {
    let base: Vec<(&Value, f64)> = archetypes().iter().map(|a| (a, a["share"].as_f64().unwrap())).collect();
    let family = *pick_share(&mut crate::derive!(family_seed.js_str(), "swearing-culture"), &base);
    let mut arch = family;
    let mut own = false;
    let mut why: Vec<String> = vec![];
    let mut rng = crate::derive!(family_seed.js_str(), lang_key.js_str(), "swearing-own");
    if rng.bool(0.25) {
        let weighted: Vec<(&Value, f64)> = archetypes().iter().map(|a| {
            let mut w = a["share"].as_f64().unwrap();
            let id = s(a, "id");
            if id == "oath" { w *= if faith.is_some() { 1.4 } else { 0.55 }; }
            if id == "disease" && tabooed.contains("disease") { w *= 1.5; }
            if id == "disease" && tabooed.contains("death") { w *= 1.3; }
            (a, w)
        }).collect();
        arch = *pick_share(&mut rng, &weighted);
        own = s(arch, "id") != s(family, "id");
    }
    let mut domains: Vec<Value> = arch["domains"].as_array().unwrap().clone();
    let id = s(arch, "id");
    if faith.is_some() && id != "oath" && tabooed.contains("god") && crate::derive!(family_seed.js_str(), lang_key.js_str(), "swearing-faith").bool(0.35) {
        domains = vec![domains[0].clone(), json!("sacred")];
        why.push("it avoids the plain word for a god, and so its second-strongest oaths are by the sacred".into());
    }
    if id == "oath" && faith.is_none() { why.push("no faith has reached it, so its oaths are by spirits and ancestors".into()); }
    if let (true, Some(f)) = (id == "oath", faith) { why.push(format!("its oaths are by the holy things of the {} faith", tpl(f.get("name")))); }
    if why.is_empty() { why.push(format!("like {}", tpl(arch.get("earth")))); }
    let text = why.join("; ");
    json!({"archetype": arch, "domains": domains, "own": own, "why": cap(&text)})
}

fn live(entries: &[Entry]) -> Vec<&Entry> { entries.iter().filter(|e| !e.retired() && !truthy(e.get("paradigm")) && !e.form.is_empty()).collect() }

/// `taboosAvoided(state)`: the domains (and meanings) the language names some other way.
pub fn taboos_avoided(entries: &[Entry]) -> IndexSet<String> {
    let live = live(entries);
    let mut out = IndexSet::default();
    for (dom, glosses) in data()["TABOO_DOMAIN"].as_object().unwrap() {
        for g in glosses.as_array().unwrap() {
            let g = g.as_str().unwrap();
            let e = live.iter().find(|x| x.gloss == g && x.core).or_else(|| live.iter().find(|x| x.gloss == g));
            if let Some(e) = e {
                if e.derived_from.is_some() || e.id.contains('~') { out.insert(dom.clone()); out.insert(g.to_string()); }
            }
        }
    }
    out
}

// ── tools over one language's words ──────────────────────────────────────────

/// toolsOf(state): the live words, the word for each meaning, and the language's way of saying and compounding.
pub struct Tools<'a> { live: Vec<&'a Entry>, by: IndexMap<&'a str, &'a Entry> }

impl<'a> Tools<'a> {
    pub fn of(st: &'a SlangState<'a>) -> Tools<'a> { Tools { live: live(st.view.entries), by: words_by(st.view.entries) } }
}

fn say(st: &SlangState, form: &[Ph]) -> Map<String, Value> {
    let mut o = Map::new();
    o.insert("form".into(), serde_json::to_value(form).unwrap());
    o.insert("ipa".into(), json!(word_to_ipa(form)));
    o.insert("spelling".into(), json!(st.view.romanisation.spell(form)));
    o
}

fn flat(syl: &[crate::phonology::phonotactics::Syll], n: usize) -> Vec<Ph> {
    syl.iter().take(n).flat_map(|x| x.onset.iter().chain(x.nucleus.iter()).chain(x.coda.iter()).cloned()).collect()
}

fn compound(st: &SlangState, a: &Entry, b: &Entry) -> Vec<Ph> {
    let pt = &st.view.pt;
    let head_final = st.view.genitive.as_deref() == Some("GenN") || st.view.adjective.as_deref() != Some("NAdj");
    let clip_to = |e: &Entry, n: usize| { let sy = syllabify(&e.form, pt); if sy.len() > n { flat(&sy, n) } else { e.form.clone() } };
    let (x, y) = if head_final { (a, b) } else { (b, a) };
    let mut joined = clip_to(x, 2);
    joined.extend(y.form.iter().cloned());
    repair_clusters(&repair_hiatus(&joined, Some(pt)), Some(pt))
}

fn with(mut o: Map<String, Value>, more: &[(&str, Value)]) -> Value {
    for (k, v) in more { o.insert(k.to_string(), v.clone()); }
    Value::Object(o)
}

const INNOCENT: [&str; 11] = ["food", "plant", "colour", "tool", "craft", "dwelling", "weather", "quantity", "time", "nature", "agriculture"];

/// `mince(state, word, seed)`: a minced oath for `word`, or None.
pub fn mince(st: &SlangState, word: &Entry, seed: &dyn JsStr, tools: &Tools) -> Option<Value> {
    let pt = &st.view.pt;
    let mut rng = crate::derive!(seed.js_str(), "mince", word.id.as_str());
    let w = &word.form;
    struct Opt { method: &'static str, weight: f64, form: Vec<Ph>, note: String }
    let mut options: Vec<Opt> = vec![];
    // (1) a harmless word that begins alike and is as long
    let sylls = syllabify(w, pt).len();
    let mut subs: Vec<(&Entry, f64)> = tools.live.iter().filter(|e| e.id != word.id && e.derived_from.is_none() && INNOCENT.contains(&e.domain.as_str()) && e.pos != "num"
        && syllabify(&e.form, pt).len() == sylls && e.form[0].ipa == w[0].ipa && e.ipa != word.ipa)
        .map(|e| {
            let hits = e.form.iter().enumerate().fold(0.0, |n, (i, s)| n + if w.get(i).map_or(false, |x| x.ipa == s.ipa) { 1.0 } else { 0.0 });
            (*e, hits / crate::jsmath::max(e.form.len() as f64, w.len() as f64))
        }).collect();
    subs.sort_by(|a, b| crate::js::ord(b.1 - a.1));
    if !subs.is_empty() && subs[0].1 >= 0.34 {
        let top: Vec<&(&Entry, f64)> = subs.iter().filter(|x| x.1 >= subs[0].1 - 0.1).take(4).collect();
        let pick = top[rng.int(0, top.len() as i64 - 1) as usize].0;
        options.push(Opt { method: "a harmless word that begins alike", weight: 0.45, form: pick.form.clone(), note: format!("which really means \"{}\"", pick.gloss) });
    }
    // (2) a different vowel in the stressed syllable
    let vowels: Vec<&Ph> = st.vowels.as_ref().map_or(vec![], |v| v.iter().filter(|v| !v.ipa.is_empty()).collect());
    if let Some(vi) = w.iter().position(|s| s.kind == PhType::V) {
        if vowels.len() > 2 {
            let alt: Vec<&Ph> = vowels.iter().filter(|v| v.ipa != w[vi].ipa).copied().collect();
            let k = rng.float(0.0, alt.len() as f64).floor() as usize;
            let pick = alt[k];
            let mut form: Vec<Ph> = w[..vi].to_vec();
            form.push(pick.clone());
            form.extend(w[vi + 1..].iter().cloned());
            let form = repair_hiatus(&form, Some(pt));
            options.push(Opt { method: "one vowel changed", weight: 0.3, form, note: format!("{} became {}, as God became gosh", w[vi].ipa, pick.ipa) });
        }
    }
    // (3) the first syllable only
    let syl = syllabify(w, pt);
    if syl.len() > 1 {
        let form = flat(&syl, 1);
        if form.len() >= 2 { options.push(Opt { method: "clipped to its first syllable", weight: 0.25, form, note: "the rest left unsaid, as Jeez for Jesus".into() }); }
    } else if w.len() >= 3 && w[w.len() - 1].kind == PhType::C {
        options.push(Opt { method: "the last sound dropped", weight: 0.25, form: w[..w.len() - 1].to_vec(), note: "the last sound left unsaid, as \"Gad\" and \"Go\" for God".into() });
    }
    if options.is_empty() { return None; }
    let items: Vec<(&Opt, f64)> = options.iter().map(|x| (x, x.weight)).collect();
    let o = *pick_share(&mut rng, &items);
    if word_to_ipa(&o.form) == word.ipa { return None; }
    let mut out = Map::new();
    out.insert("method".into(), json!(o.method));
    out.insert("note".into(), json!(o.note));
    for (k, v) in say(st, &o.form) { out.insert(k, v); }
    Some(Value::Object(out))
}

// ── what a language says ─────────────────────────────────────────────────────

fn join_field(sentences: &[Value], k: &str, skip_falsy: bool) -> String {
    sentences.iter().filter_map(|x| {
        let v = x.get(k);
        if skip_falsy && !truthy(v) { return None; }
        Some(match v { None | Some(Value::Null) => String::new(), Some(v) => v.js_str() })
    }).collect::<Vec<_>>().join(" ")
}

/// `swearing(state, culture, say, seed)`: `{culture, domains: [{id, name, rank, earth, exclamations, curses, insults, words, minced}]}`.
pub fn swearing(st: &SlangState, culture: &Value, say_en: &dyn Fn(&str) -> Result<Value, String>, seed: &dyn JsStr) -> Value {
    let tools = Tools::of(st);
    let mut out = vec![];
    for (rank, dom) in culture["domains"].as_array().unwrap().iter().enumerate() {
        let dom_k = dom.js_str();
        let t = &data()["TEMPLATES"][dom_k.as_str()];
        let grab = |kind: &str, n: usize| {
            let mut got: Vec<Value> = vec![];
            for en in t[kind].as_array().unwrap() {
                if got.len() >= n { break; }
                let en = en.as_str().unwrap();
                let r = match say_en(en) { Ok(r) => r, Err(_) => continue };
                let missing = r.get("missing").map_or(false, |m| match m { Value::Array(a) => !a.is_empty(), Value::Object(o) => truthy(o.get("size")) || truthy(o.get("length")), _ => false });
                if !truthy(Some(&r)) || missing { continue; }
                let sents = r["sentences"].as_array().cloned().unwrap_or_default();
                let sp = join_field(&sents, "spelling", false);
                if sp.is_empty() { continue; }
                got.push(json!({"english": en, "spelling": sp, "ipa": join_field(&sents, "ipa", false), "gloss": join_field(&sents, "gloss", true), "kind": kind}));
            }
            got
        };
        let n = if rank == 0 { 3 } else { 2 };
        let mut words = vec![];
        if let Some(pairs) = data()["COMPOUNDS"].get(dom_k.as_str()).and_then(|v| v.as_array()) {
            for p in pairs {
                let (a, b) = (p[0].as_str().unwrap(), p[1].as_str().unwrap());
                let (x, y) = (tools.by.get(a), tools.by.get(b));
                let (x, y) = match (x, y) { (Some(x), Some(y)) if words.len() < n => (*x, *y), _ => continue };
                let form = compound(st, x, y);
                words.push(with(say(st, &form), &[("literal", json!(format!("{}-{}", a, b))), ("how", json!("a compound of two ordinary words"))]));
            }
        }
        let mut minced = vec![];
        if let Some(heads) = data()["HEADWORDS"].get(dom_k.as_str()).and_then(|v| v.as_array()) {
            for g in heads {
                let g = g.as_str().unwrap();
                let e = match tools.by.get(g) { Some(e) if minced.len() < 2 => *e, _ => continue };
                if let Some(m) = mince(st, e, seed, &tools) {
                    let mut o = Map::new();
                    o.insert("gloss".into(), json!(g));
                    o.insert("original".into(), json!({"spelling": st.view.romanisation.spell(&e.form), "ipa": e.ipa}));
                    for (k, v) in m.as_object().unwrap() { o.insert(k.clone(), v.clone()); }
                    minced.push(Value::Object(o));
                }
            }
        }
        let d = &domains()[dom_k.as_str()];
        out.push(json!({"id": dom, "name": d["name"], "rank": rank, "earth": d["earth"], "exclamations": grab("exclamation", n), "curses": grab("curse", n),
            "insults": grab("insult", n), "words": words, "minced": minced}));
    }
    json!({"culture": culture, "domains": out})
}

// ── slang ────────────────────────────────────────────────────────────────────

/// `slang(state, seed)`: `[{form, ipa, spelling, sense, how, literal, example, kind}]`.
pub fn slang(st: &SlangState, seed: &dyn JsStr) -> Vec<Value> {
    let tools = Tools::of(st);
    let (by, live, pt) = (&tools.by, &tools.live, &st.view.pt);
    let seed = seed.js_str();
    let rng = |purpose: &str| crate::derive!(seed, "slang", purpose);
    let mut out: Vec<Value> = vec![];
    let literal_is = |out: &Vec<Value>, g: &str| out.iter().any(|x| x.get("literal").and_then(|l| l.as_str()) == Some(g));
    for m in data()["METAPHORS"].as_array().unwrap() {
        let (sense, srcs, how, example) = (m[0].as_str().unwrap(), m[1].as_array().unwrap(), &m[2], &m[3]);
        let have: Vec<&str> = srcs.iter().map(|g| g.as_str().unwrap()).filter(|g| by.contains_key(g) && !literal_is(&out, g)).collect();
        if have.is_empty() { continue; }
        let g = have[rng(&format!("metaphor-{}", sense)).float(0.0, have.len() as f64).floor() as usize];
        out.push(with(say(st, &by[g].form), &[("sense", json!(sense)), ("how", how.clone()), ("literal", json!(g)), ("example", example.clone()), ("kind", json!("metaphor"))]));
        if out.len() >= 3 { break; }
    }
    let (bad, cold, hot) = (by.get("bad"), by.get("cold"), by.get("hot"));
    if let Some(bad) = bad {
        out.push(with(say(st, &bad.form), &[("sense", json!("excellent")), ("how", json!("reversal: the word for \"bad\" turned to praise among the young")), ("literal", json!("bad")),
            ("example", json!("English bad, wicked, sick, Polish ale jazda")), ("kind", json!("reversal"))]));
    }
    let cool = if rng("cool").bool(0.5) { cold } else { hot };
    if let Some(cool) = cool {
        out.push(with(say(st, &cool.form), &[("sense", json!("fashionable, admired")), ("how", json!(format!("metaphor: \"{}\" as a mark of style", cool.gloss))), ("literal", json!(cool.gloss)),
            ("example", json!(if cool.gloss == "cold" { "English cool" } else { "English hot, Japanese atsui" })), ("kind", json!("metaphor"))]));
    }
    if let Some(bro) = by.get("brother") {
        out.push(with(say(st, &bro.form), &[("sense", json!("friend, mate")), ("how", json!("a kin term stretched to anyone close")), ("literal", json!("brother")),
            ("example", json!("English bro, Spanish hermano, Arabic akhi")), ("kind", json!("kin"))]));
    }
    if let Some(dead) = by.get("dead").or_else(|| by.get("death")).or_else(|| by.get("hell")) {
        out.push(with(say(st, &dead.form), &[("sense", json!("very, extremely (before an adjective)")),
            ("how", json!(format!("an old word of {} worn down to an intensifier", if dead.gloss == "hell" { "hell" } else { "death" }))), ("literal", json!(dead.gloss)),
            ("example", json!("English deadly, awfully, hellish; French \"mortellement\"")), ("kind", json!("intensifier"))]));
    }
    let mut candidates: Vec<&Entry> = live.iter().filter(|e| (e.pos == "n" || e.pos == "adj") && !truthy(e.get("paradigm")) && e.rank < 1500.0 && syllabify(&e.form, pt).len() >= 3).copied().collect();
    candidates.sort_by(|a, b| crate::js::ord(a.rank - b.rank));
    for e in candidates.iter().take(40) {
        if out.iter().filter(|x| x.get("kind").and_then(|k| k.as_str()) == Some("clipping")).count() >= 2 { break; }
        let syl = syllabify(&e.form, pt);
        let form = flat(&syl, 2);
        if form.len() < 3 { continue; }
        out.push(with(say(st, &form), &[("sense", json!(e.gloss)), ("how", json!(format!("clipping: \"{}\" cut to its first two syllables", st.view.romanisation.spell(&e.form)))),
            ("literal", json!(e.gloss)), ("example", json!("English info, uni, pro")), ("kind", json!("clipping"))]));
    }
    let loans: Vec<&Entry> = live.iter().filter(|e| {
        let l = match e.loan() { Some(l) if truthy(Some(l)) => l, _ => return false };
        !truthy(l.get("learned")) && !truthy(e.get("faith")) && e.derived_from.is_none() && !e.core && (e.pos == "n" || e.pos == "adj") && truthy(l.get("from"))
    }).copied().collect();
    if !loans.is_empty() {
        let l = loans[rng("borrow").float(0.0, loans.len() as f64).floor() as usize];
        let from = tpl(l.loan().unwrap().get("from"));
        out.push(with(say(st, &l.form), &[("sense", json!(format!("fashionable \"{}\", the neighbours' word", l.gloss))),
            ("how", json!(format!("borrowing: taken from {}, and kept for the young to be seen using", from))), ("literal", json!(l.gloss)),
            ("example", json!("English ciao, kudos, bling")), ("kind", json!("borrowing"))]));
    }
    out
}

