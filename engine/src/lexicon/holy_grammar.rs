//! js/engine/lexicon/holy-grammar.js: the written grammar a holy language lends its believers' language (learned
//! connectives, the scriptures' plurals and affixes on its words, formal word-order calques, an absolute clause).
use crate::contact::{adapt, new_entry, CState};
use crate::features::word_to_ipa;
use crate::js::JsStr;
use crate::jsmath;
use crate::lexicon::roots::class_of;
use crate::phonology::phonotactics::{syllabify, PtView};
use crate::phonology::romanise::Romanisation;
use crate::rng::Rng;
use crate::text::sentence::{inflect, SState};
use crate::types::{truthy, Entry, Paradigm, Rest};
use crate::fx::IndexMap;
use serde_json::{json, Map, Value};

/// `CONNECTIVES`, `LEARNED_PLURAL`, `CALQUE`, `ABSOLUTE`.
pub const CONNECTIVES: &[(&str, f64)] = &[
    ("but", 0.3), ("because", 0.2), ("if", 0.15), ("or", 0.12), ("although", 0.12),
    ("and", 0.08), ("than", 0.05), ("until", 0.05), ("unless", 0.05),
];
pub const LEARNED_PLURAL: f64 = 0.15;
pub const CALQUE: f64 = 0.3;
pub const ABSOLUTE: f64 = 0.15;

fn calque_what(k: &str, d: &str) -> &'static str {
    match k {
        "genitive" => if d == "NGen" { "the possessed noun first, joined to its possessor" } else { "the possessor before the noun" },
        "relative" => if d == "NRel" { "relative clauses after the noun, opened by a word" } else { "relative clauses before the noun" },
        _ => if d == "initial" { "a word for \"that\" opening a said or known clause" } else { "a word for \"that\" closing the clause" },
    }
}
const CALQUES: &[(&str, &str)] = &[
    ("genitive", "Ottoman Turkish wrote Persian ezafe phrases (devlet-i aliyye) against Turkish possessor-first order (Kerslake 1998; Yağmur 2025); Urdu formal names and titles (Mirza-e-Ghalib)"),
    ("relative", "Ottoman Turkish ki-clauses after the noun, after Persian (Kerslake 1998); English relative \"which\" clauses shaped on Latin qui"),
    ("complementiser", "Turkish ki \"that\", from Persian, opening its clause where Turkish clauses end in -dIğI"),
];

/// The holy language as frozen: what holyGrammar reads of it.
pub struct Sacred<'a> {
    pub lang_id: Option<Value>,
    pub entries: &'a [Entry],
    pub paradigm: Option<&'a Paradigm>,
    pub pt: PtView,
    pub romanisation: Option<&'a Romanisation>,
    pub syntax: Option<&'a Value>,
}

/// `holyGrammar`'s result: `{ loans, constructions, words }`.
pub struct Holy { pub loans: Vec<Entry>, pub constructions: Vec<Value>, pub words: Vec<Entry> }

fn rt(e: &Entry, k: &str) -> bool { truthy(e.get(k)) }

/// `holyGrammar(faith, sacred, recipient, year, faithWords, rngFor)`. `rec` is the believer's state then (its sounds),
/// with its paradigm and syntax beside it.
#[allow(clippy::too_many_arguments)]
pub fn holy_grammar(faith: &str, sacred: Option<&Sacred>, rec: &CState, rec_paradigm: Option<&Paradigm>, rec_syntax: Option<&Value>, year: f64,
    faith_words: Vec<Entry>, rng_for: &dyn Fn(&[&str]) -> Rng) -> Holy {
    let yv = crate::project::state::num(year);
    let Some(sacred) = sacred.filter(|s| !s.entries.is_empty()) else { return Holy { loans: vec![], constructions: vec![], words: faith_words } };
    if rec.entries.is_empty() { return Holy { loans: vec![], constructions: vec![], words: faith_words }; }
    let mut loans = vec![];
    let mut constructions = vec![];
    let live: Vec<&Entry> = rec.entries.iter().copied().filter(|e| !e.retired() && !rt(e, "paradigm")).collect();
    let mut forms: crate::fx::IndexSet<String> = live.iter().map(|e| e.ipa.clone()).collect();
    let sacred_id = sacred.lang_id.clone().filter(|v| !v.is_null()).unwrap_or(Value::Null);
    // 1. connectives
    for &(gloss, p) in CONNECTIVES {
        if !rng_for(&["connective", gloss]).bool(p) { continue; }
        let w = sacred.entries.iter().find(|e| e.gloss == gloss && e.pos == "conj" && !e.retired() && !rt(e, "paradigm"));
        let mine = live.iter().find(|e| e.gloss == gloss && e.pos == "conj");
        let (Some(w), Some(_)) = (w.filter(|w| !w.form.is_empty()), mine) else { continue };
        let form = adapt(&w.form, rec, None);
        if form.is_empty() { continue; }
        let ipa = word_to_ipa(&form);
        if forms.contains(&ipa) { continue; }
        forms.insert(ipa.clone());
        let mut loan = Map::new();
        loan.insert("from".into(), sacred_id.clone());
        loan.insert("borrowingId".into(), json!(format!("faith:{}:grammar", faith)));
        loan.insert("kind".into(), json!("loan"));
        loan.insert("learned".into(), json!(true));
        loan.insert("strength".into(), json!(1));
        loan.insert("year".into(), yv.clone());
        loan.insert("label".into(), json!(format!("the {} scriptures' written style", faith)));
        loan.insert("donorForm".into(), json!(w.ipa));
        loan.insert("adapted".into(), json!(ipa != w.ipa));
        loan.insert("grammar".into(), json!("connective"));
        let mut rest = Rest::new();
        rest.insert("register".into(), json!("formal"));
        rest.insert("wider".into(), json!(true));
        rest.insert("loan".into(), Value::Object(loan));
        rest.insert("faith".into(), json!({"name": faith, "year": yv, "sacred": sacred_id, "grammar": true}));
        rest.insert("enteredAt".into(), yv.clone());
        let syl = syllabify(&form, &rec.pt).len() as f64;
        let class = Some(class_of(&form, "conj"));
        let mut e = new_entry(format!("faith:{}:grammar:{}|conj", faith, gloss), form, gloss.into(), "conj".into(), "grammar".into(),
            jsmath::max(150.0, w.rank), class, syl, rest);
        let order = ["id", "form", "ipa", "gloss", "pos", "domain", "core", "register", "rank", "zipf", "class", "syllables", "irregular", "derivedFrom",
            "wider", "loan", "faith", "enteredAt"];
        e.key_order = crate::js::KeyOrder(Some(order.iter().map(|s| s.to_string()).collect::<Vec<_>>().into()));
        loans.push(e);
        constructions.push(json!({"kind": "connective", "gloss": gloss, "form": ipa, "year": yv, "faith": faith,
            "note": format!("a written \"{}\" from the {} scriptures, beside the language's own", gloss, faith),
            "attested": "Turkish ama, fakat, lâkin \"but\" and ve \"and\" from Arabic; Swahili lakini; Russian ibo \"for\" from Church Slavonic (Matras 2009: but > or > and)"}));
    }
    // 2. plurals and affixes
    let dc = sacred.paradigm.map(|p| &p.categories);
    let rc = rec_paradigm.map(|p| &p.categories);
    let plurals = dc.is_some_and(|c| c.numbers.iter().any(|n| n == "PL")) && rc.is_some_and(|c| c.numbers.iter().any(|n| n == "PL"));
    let mut affixes: IndexMap<String, Vec<String>> = IndexMap::default();
    let words: Vec<Entry> = faith_words.into_iter().map(|l| {
        let Some(w) = sacred.entries.iter().find(|e| e.gloss == l.gloss && e.pos == l.pos && !e.retired() && !rt(e, "paradigm")) else { return l };
        let mut loan: Option<Map<String, Value>> = None;
        let base = || l.loan().and_then(|v| v.as_object()).cloned().unwrap_or_default();
        if let Some(df) = w.derived_from.as_ref().filter(|d| !d.affix.is_empty()) {
            let mut m = base();
            m.insert("donorAffix".into(), json!(df.affix));
            loan = Some(m);
            affixes.entry(df.affix.clone()).or_default().push(l.gloss.clone());
        }
        if plurals && l.pos == "n" && rng_for(&["plural", &l.gloss]).bool(LEARNED_PLURAL) {
            let cls = match &w.class { Some(Some(c)) => sacred.paradigm.and_then(|p| p.classes.get(c)), _ => None };
            let cells: Vec<&String> = cls.map(|c| c.cells.keys().filter(|k| k.split('.').last() == Some("PL")).collect()).unwrap_or_default();
            let first = dc.and_then(|c| c.cases.first());
            let cell = cells.iter().find(|c| c.as_str() == "PL").or_else(|| cells.iter().find(|c| Some(&c.split('.').next().unwrap_or("").to_string()) == first)).or(cells.first());
            let pl = match (cell, sacred.romanisation) {
                (Some(cell), Some(rom)) => {
                    let st = SState { paradigm: sacred.paradigm, entries: sacred.entries, phonotactics: Some(&sacred.pt), romanisation: rom, syntax: None };
                    inflect(Some(w), Some(cell), &st)
                }
                _ => None,
            };
            if let Some(pl) = pl.filter(|p| !p.is_empty() && word_to_ipa(p) != w.ipa) {
                let adapted = adapt(&pl, rec, None);
                if !adapted.is_empty() {
                    let mut m = loan.take().unwrap_or_else(base);
                    m.insert("learnedPlural".into(), json!({"ipa": word_to_ipa(&adapted), "donorIpa": word_to_ipa(&pl), "register": "written"}));
                    loan = Some(m);
                    constructions.push(json!({"kind": "plural", "gloss": l.gloss, "form": word_to_ipa(&adapted), "year": yv, "faith": faith,
                        "note": format!("\"{}\" keeps the {} scriptures' plural in writing", l.gloss, faith),
                        "attested": "Persian and Urdu Arabic plurals (ketāb, kotob), mostly in writing (Encyclopaedia Iranica); English data, criteria, alumni"}));
                }
            }
        }
        match loan {
            None => l,
            Some(m) => { let mut n = l; n.rest.insert("loan".into(), Value::Object(m)); n }
        }
    }).collect();
    for (affix, glosses) in &affixes {
        if glosses.len() < 2 { continue; }
        constructions.push(json!({"kind": "affix", "affix": affix, "words": glosses, "year": yv, "faith": faith, "productive": false,
            "note": format!("the {} scriptures' \"{}\" in {} of their words; not yet used on the language's own", faith, affix, glosses.len()),
            "attested": "English -ity and -ment arrived inside French and Latin loans and grew productive only later (Dalton-Puffer 1996)"}));
    }
    // 3. formal word order
    for &(k, attested) in CALQUES {
        let d = sacred.syntax.and_then(|s| s.get(k)).filter(|v| truthy(Some(v)));
        let r = rec_syntax.and_then(|s| s.get(k)).filter(|v| truthy(Some(v)));
        let (Some(d), Some(r)) = (d, r) else { continue };
        if d == r || d.as_str() == Some("mixed") || !rng_for(&["calque", k]).bool(CALQUE) { continue; }
        let ds = d.as_str().unwrap_or("");
        constructions.push(json!({"kind": "order", "parameter": k, "everyday": r, "formal": d, "year": yv, "faith": faith, "register": "written",
            "note": format!("formal writing has {}, after the {} scriptures; speech keeps {}", calque_what(k, ds), faith, r.js_str()),
            "attested": attested}));
    }
    if dc.is_some_and(|c| c.cases.len() >= 3) && rng_for(&["absolute"]).bool(ABSOLUTE) {
        constructions.push(json!({"kind": "absolute", "year": yv, "faith": faith, "register": "written",
            "note": format!("an absolute participle clause (\"the prayers said, they left\") in formal writing, after the {} scriptures' case-marked one", faith),
            "attested": "English absolute clauses after the Latin ablative absolute; the Old Russian dative absolute after Church Slavonic and Greek"}));
    }
    Holy { loans, constructions, words }
}
