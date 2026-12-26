//! js/engine/morphology/moods.js: commands, "don't", "let's" and wishes (WALS 70A, 71A, 73A). The forms are
//! paradigm cells (IMP.2SG, IMP.2PL, IRR.<person>) and words ("mood:PROH:...", "mood:HORT:..."); each lifetime's
//! changes are chains walked every 250 years.
//!
//! The mood system (`categories.moods`) is a JSON object, as the JS spreads it and compares its JSON.
use crate::features::{word_to_ipa, word_to_ipa_stressed};
use crate::js::{stringify, JsStr, KeyOrder};
use crate::jsmath;
use crate::morphology::articles::weakened;
use crate::morphology::grammaticalisation::{affix_position, cat, cat3, get, get_str, grammar_entry, has_para, jstr, obj, reduce, GState};
use crate::morphology::paradigm::{cell_id_of, is_irregular_class, is_paradigm_entry, make_ending, parse_cell_id, slot_of, split_around, split_form, stem_tail, Morphs, Pools};
use crate::phonology::phonotactics::{repair_hiatus, PtView};
use crate::rng::Rng;
use crate::types::{truthy, Cell, Entry, Paradigm, Ph, Rest, Word};
use crate::fx::IndexMap;
use serde_json::{json, Map, Value};

pub const IMPERATIVE_VALUES: [&str; 5] = ["second singular and plural", "number-neutral", "second singular only", "second plural only", "none"];
pub const PROHIBITIVE_VALUES: [&str; 4] = ["normal imperative + normal negative", "normal imperative + special negative", "special imperative + normal negative", "special imperative + special negative"];

type W = &'static [(&'static str, f64)];
const PROTO_IMP_OV: W = &[("B", 0.628), ("N", 0.199), ("S", 0.044), ("P", 0.004), ("Z", 0.125)];
const PROTO_IMP_VO: W = &[("B", 0.575), ("N", 0.126), ("S", 0.102), ("P", 0.012), ("Z", 0.186)];
fn proto_proh(cls: &str) -> W {
    match cls { "OV" => &[("NN", 0.23), ("NS", 0.41), ("SN", 0.049), ("SS", 0.311)], "VO" => &[("NN", 0.306), ("NS", 0.3), ("SN", 0.14), ("SS", 0.253)], _ => &[("NN", 0.234), ("NS", 0.766)] }
}
fn proto_irr(cls: &str) -> W {
    match cls { "OV" => &[("none", 0.42), ("H", 0.09), ("O", 0.22), ("J", 0.27)], "VO" => &[("none", 0.48), ("H", 0.32), ("O", 0.04), ("J", 0.16)], _ => &[("none", 0.53), ("H", 0.47)] }
}

fn rates_imperative(mc: &str, now: &str) -> W {
    match (mc, now) {
        ("OV", "B") => &[("N", 0.078), ("S", 0.039), ("Z", 0.023)], ("OV", "N") => &[("Z", 0.031), ("B", 0.246)], ("OV", "S") => &[("Z", 0.031), ("B", 0.557)],
        ("OV", "P") => &[("Z", 0.031), ("B", 0.612)], ("OV", "Z") => &[("B", 0.441), ("N", 0.186), ("S", 0.041)],
        ("VO", "B") => &[("N", 0.074), ("S", 0.037), ("Z", 0.022)], ("VO", "N") => &[("Z", 0.03), ("B", 0.338)], ("VO", "S") => &[("Z", 0.03), ("B", 0.209)],
        ("VO", "P") => &[("Z", 0.03), ("B", 0.177)], ("VO", "Z") => &[("B", 0.258), ("N", 0.075), ("S", 0.062)],
        _ => &[],
    }
}
fn rates_prohibitive(c: &str, now: &str) -> W {
    match (c, now) {
        ("OV", "NN") => &[("NS", 0.313), ("SN", 0.058)], ("OV", "NS") => &[("NN", 0.175), ("SS", 0.205)], ("OV", "SN") => &[("SS", 1.114), ("NN", 0.27)], ("OV", "SS") => &[("SN", 0.175), ("NS", 0.27)],
        ("VO", "NN") => &[("NS", 0.153), ("SN", 0.11)], ("VO", "NS") => &[("NN", 0.156), ("SS", 0.202)], ("VO", "SN") => &[("SS", 0.282), ("NN", 0.24)], ("VO", "SS") => &[("SN", 0.156), ("NS", 0.24)],
        ("isolating", "NN") => &[("NS", 0.553)], ("isolating", "NS") => &[("NN", 0.169)],
        _ => &[],
    }
}
fn rates_irrealis(c: &str, now: &str) -> W {
    match (c, now) {
        ("VAux", "none") | ("AuxV", "none") => &[("H", 0.113), ("J", 0.013)],
        ("VAux", "H") => &[("none", 0.129), ("O", 0.921)], ("AuxV", "H") => &[("none", 0.129), ("O", 0.023)],
        ("VAux", "O") | ("AuxV", "O") => &[("J", 0.064), ("none", 0.132)],
        ("VAux", "J") | ("AuxV", "J") => &[("none", 0.066)],
        ("isolating", "none") => &[("H", 0.113)], ("isolating", "H") => &[("none", 0.129)],
        _ => &[],
    }
}
const STEP: f64 = 250.0;
const P_KEEP: f64 = 0.5;

pub struct ProhSource { pub key: &'static str, pub glosses: &'static [&'static str], pub weight: f64, pub neg: &'static str, pub attested: &'static str }
pub const PROHIBITIVE_SOURCES: &[ProhSource] = &[
    ProhSource { key: "not+want", glosses: &["not", "want"], weight: 0.4, neg: "particle", attested: "Mandarin bi\u{e9} from b\u{f9} y\u{e0}o \"not want\"; Latin n\u{14d}l\u{12b} \"be unwilling\"" },
    ProhSource { key: "not+good", glosses: &["not", "good"], weight: 0.15, neg: "particle", attested: "a \"not good\" turned \"don't\" is common in Southeast Asia (Vietnamese \u{111}\u{1eeb}ng beside kh\u{f4}ng)" },
    ProhSource { key: "stop", glosses: &["stop"], weight: 0.3, neg: "auxiliary", attested: "Welsh paid \u{e2} \"stop\", Finnish \u{e4}l\u{e4}, a negative verb" },
    ProhSource { key: "leave", glosses: &["leave"], weight: 0.15, neg: "auxiliary", attested: "a verb of leaving or ceasing put before the verb is a common source of prohibitions (van der Auwera)" },
];
pub struct HortSource { pub gloss: &'static str, pub weight: f64, pub attested: &'static str }
pub const HORTATIVE_SOURCES: &[HortSource] = &[
    HortSource { gloss: "leave", weight: 0.4, attested: "English let's, from let \"leave, allow\"; Russian pust' from \"let go\"" },
    HortSource { gloss: "give", weight: 0.25, attested: "Russian davaj \"give\" in davaj pojd\u{eb}m \"let's go\"; Breton" },
    HortSource { gloss: "want", weight: 0.2, attested: "Greek as from \u{e1}f\u{113}se \"leave\"; a verb of wanting is the other common source" },
    HortSource { gloss: "go", weight: 0.15, attested: "Spanish vamos a, Hebrew bo, \"come, go\" used for \"let's\"" },
];

/// The tables as the JS objects (for the parity export).
pub fn tables_value() -> Value {
    json!({
        "PROHIBITIVE_SOURCES": PROHIBITIVE_SOURCES.iter().map(|s| json!({"key": s.key, "glosses": s.glosses, "weight": s.weight, "neg": s.neg, "attested": s.attested})).collect::<Vec<_>>(),
        "HORTATIVE_SOURCES": HORTATIVE_SOURCES.iter().map(|s| json!({"gloss": s.gloss, "weight": s.weight, "attested": s.attested})).collect::<Vec<_>>(),
        "IMPERATIVE_VALUES": IMPERATIVE_VALUES, "PROHIBITIVE_VALUES": PROHIBITIVE_VALUES,
    })
}

// --- the state, read and labelled --------------------------------------------------------------------------------

/// `verbPersons(cats)`: the persons without object agreement.
fn verb_persons(cats: Option<&Value>) -> Vec<String> {
    get(cats, "persons").and_then(|p| p.as_array()).map(|a| a.iter().map(|x| x.js_str()).filter(|p| !p.contains('>')).collect()).unwrap_or_default()
}
/// `moodClass(cats, syntax)`.
pub fn mood_class(cats: Option<&Value>, syntax: Option<&Value>) -> &'static str {
    if get_str(cats, "type") == Some("isolating") { "isolating" } else if truthy(get(syntax, "headFinal")) { "OV" } else { "VO" }
}
fn aux_class(cats: Option<&Value>, syntax: Option<&Value>) -> &'static str {
    if get_str(cats, "type") == Some("isolating") { "isolating" } else if get_str(syntax, "auxiliary") == Some("VAux") { "VAux" } else { "AuxV" }
}
/// `imperativeState(imp)`.
pub fn imperative_state(imp: Option<&Value>) -> &'static str {
    let Some(imp) = imp.filter(|i| truthy(Some(i))) else { return "Z" };
    let (sg, pl) = (get_str(Some(imp), "sg"), get_str(Some(imp), "pl"));
    if sg == Some("own") && pl == Some("own") { "B" } else if sg == Some("own") && pl == Some("sg") { "N" } else if sg == Some("own") { "S" } else if pl == Some("own") { "P" } else { "Z" }
}
/// `prohibitiveState(p)`.
pub fn prohibitive_state(p: Option<&Value>) -> String {
    let p = p.filter(|p| truthy(Some(p)));
    let verb = get(p, "verb");
    let neg = get(p, "neg");
    format!("{}{}", if truthy(verb) && verb.and_then(|v| v.as_str()) != Some("imperative") { "S" } else { "N" },
        if truthy(neg) && neg.and_then(|v| v.as_str()) != Some("normal") { "S" } else { "N" })
}
/// `irrealisState(i)`.
pub fn irrealis_state(i: Option<&Value>) -> &'static str {
    match get_str(i, "series") { Some("OPT") => "O", Some("SBJV") => "J", _ => if truthy(get(i, "hortative")) { "H" } else { "none" } }
}

fn declared_imperative(k: &str) -> Option<&'static str> {
    match k { "both" => Some("B"), "number-neutral" => Some("N"), "2sg" => Some("S"), "2pl" => Some("P"), "none" => Some("Z"), _ => None }
}
fn declared_irrealis(k: &str) -> Option<&'static str> {
    match k { "none" => Some("none"), "hortative" => Some("H"), "optative" => Some("O"), "subjunctive" => Some("J"), _ => None }
}

/// The UTF-16 unit `s[i]` of a string value (None: undefined).
fn char16(v: &Value, i: usize) -> Option<String> { v.as_str().and_then(|s| crate::js::char_code_at(s, i)).map(|c| crate::js::from16(&[c])) }

/// `drawMoodSpec(rng, {type, order}, declared)`: `{spec, reason}`.
pub fn draw_mood_spec(rng: &mut Rng, kind: Option<&str>, order: Option<&str>, declared: &Value) -> Value {
    let head_final = matches!(order.unwrap_or(""), "SOV" | "OSV" | "OVS");
    let cls = if kind == Some("isolating") { "isolating" } else if head_final { "OV" } else { "VO" };
    let mut pick = |w: W| -> &'static str { rng.pick_weighted(w, |k| k.1).unwrap().0 };
    let imp = pick(if head_final { PROTO_IMP_OV } else { PROTO_IMP_VO });
    let proh = pick(proto_proh(cls));
    let irr = pick(proto_irr(cls));
    let key = |k: &str| declared.get(k).map(|v| v.js_str()).unwrap_or_else(|| "undefined".into());
    let imperative = if kind == Some("isolating") { "Z" } else { declared_imperative(&key("imperative")).unwrap_or(imp) };
    let prohibitive: Value = match declared.get("prohibitive").filter(|v| !v.is_null()) {
        Some(v) => v.clone(),
        None => json!(if kind == Some("isolating") && proh.starts_with('S') { format!("N{}", &proh[1..2]) } else { proh.to_string() }),
    };
    let irrealis = declared_irrealis(&key("irrealis")).unwrap_or(irr);
    let label = match imperative {
        "B" => "commands for one and for several", "N" => "one command form for one or several", "S" => "a command form for one; several are told with the present",
        "P" => "a command form for several only", _ => "no command form of its own",
    };
    let p1 = if char16(&prohibitive, 1).as_deref() == Some("S") { "\"don't\" with a word of its own" } else { "\"don't\" with the ordinary \"not\"" };
    let w = match irrealis { "none" => "no wish form", "H" => "a word for \"let\"", "O" => "an optative", _ => "a subjunctive" };
    let reason = [label, p1, w].join("; ");
    json!({"spec": {"imperative": imperative, "prohibitive": prohibitive, "irrealis": irrealis}, "reason": reason})
}

// --- forms ------------------------------------------------------------------------------------------------------

/// `live(entries, gloss, pos)`.
fn live<'a>(entries: &'a [Entry], gloss: &str, pos: Option<&str>) -> Option<&'a Entry> {
    entries.iter().find(|e| e.gloss == gloss && pos.map_or(true, |p| e.pos == p) && !e.retired() && !has_para(e) && !e.form.is_empty())
}

/// class -> cell -> index into `out`, over the verb paradigm entries.
fn verb_table(out: &[Entry]) -> IndexMap<String, IndexMap<String, usize>> {
    let mut t: IndexMap<String, IndexMap<String, usize>> = IndexMap::default();
    for (i, e) in out.iter().enumerate() {
        if !is_paradigm_entry(e) { continue; }
        let (cls, cell) = parse_cell_id(&e.id);
        let cls = cls.unwrap_or("");
        if !cls.starts_with('v') { continue; }
        t.entry(cls.to_string()).or_default().insert(cell.unwrap_or("undefined").to_string(), i);
    }
    t
}

/// `sameForm(a, b)` (an empty form is still a form).
pub fn same_form(a: Option<&[Ph]>, b: Option<&[Ph]>) -> bool {
    match (a, b) { (Some(a), Some(b)) => word_to_ipa_stressed(a) == word_to_ipa_stressed(b), _ => false }
}

fn rest_of(cell: &str) -> String { cell.split('.').skip(1).collect::<Vec<_>>().join(".") }

/// `dedicated(cellMap, cell, form)` over (name, form) pairs.
fn dedicated<'a>(cells: impl Iterator<Item = (&'a str, &'a [Ph])>, cell: &str, form: &[Ph]) -> bool {
    let pn = rest_of(cell);
    let suffix = format!(".{}", pn);
    for (name, f) in cells {
        if name == cell || !name.ends_with(&suffix) || name.contains('>') { continue; }
        if slot_of(name) == slot_of(cell) { continue; }
        if same_form(Some(f), Some(form)) { return false; }
    }
    true
}

fn mood_cell_entry(cls: &str, cell: &str, form: Word, stem: &Entry, pt: &PtView) -> Entry {
    let mut rest = Rest::new();
    rest.insert("paradigm".into(), json!({"cls": cls, "cell": cell, "stem": stem.id, "stemGloss": stem.gloss}));
    grammar_entry(cell_id_of(cls, cell), form, format!("{}.{}", stem.gloss, cell), "v", true, jsmath::max(1.0, stem.rank), Some(Some(cls.into())), pt, stem.irregular, rest)
}

/// `makeMoodWord(kind, form, sources, pt, year, attested)`: a word of the mood system.
pub fn make_mood_word(kind: &str, form: Word, sources: &[&Entry], pt: &PtView, year: Value, attested: &str) -> Entry {
    let src = sources[sources.len() - 1];
    let glosses: Vec<&str> = sources.iter().map(|s| s.gloss.as_str()).collect();
    let mut rest = Rest::new();
    rest.insert("mood".into(), json!(kind));
    rest.insert("builtFrom".into(), json!(glosses));
    rest.insert("paradigm".into(), json!({"cls": "mood", "cell": kind, "stem": src.id, "stemGloss": src.gloss}));
    rest.insert("grammaticalisedFrom".into(), json!({"lexeme": src.id, "gloss": glosses.join(" + "), "year": year,
        "cline": if kind == "PROH" { "prohibitive" } else { "hortative" }, "attested": attested}));
    let id = format!("mood:{}:{}", kind, sources.iter().map(|s| s.id.as_str()).collect::<Vec<_>>().join("+"));
    let gloss = if kind == "PROH" { "prohibitive (\"don't\")" } else { "hortative (\"let\")" };
    grammar_entry(id, form, gloss.into(), "part", false, jsmath::max(1.0, src.rank), None, pt, false, rest)
}

fn pick_prohibitive_source<'a>(entries: &'a [Entry], rng: &mut Rng) -> Option<(&'static ProhSource, Vec<&'a Entry>)> {
    let avail: Vec<(&ProhSource, Vec<&Entry>)> = PROHIBITIVE_SOURCES.iter()
        .map(|s| (s, s.glosses.iter().map(|g| live(entries, g, None)).collect::<Vec<_>>()))
        .filter(|(_, w)| w.iter().all(|x| x.is_some()))
        .map(|(s, w)| (s, w.into_iter().map(|x| x.unwrap()).collect()))
        .collect();
    if avail.is_empty() { return None; }
    let i = rng.pick_weighted_index(avail.len(), |i| avail[i].0.weight).unwrap();
    Some(avail.into_iter().nth(i).unwrap())
}
fn prohibitive_word(s: &ProhSource, words: &[&Entry], pt: &PtView, year: Value) -> Entry {
    let form = if s.neg == "particle" { repair_hiatus(&words.iter().flat_map(|w| weakened(&w.form, pt)).collect::<Vec<_>>(), Some(pt)) } else { words[0].form.clone() };
    make_mood_word("PROH", form, words, pt, year, s.attested)
}
fn pick_hortative_source<'a>(entries: &'a [Entry], rng: &mut Rng) -> Option<(&'static HortSource, &'a Entry)> {
    let avail: Vec<(&HortSource, &Entry)> = HORTATIVE_SOURCES.iter().filter_map(|s| live(entries, s.gloss, Some("v")).map(|w| (s, w))).collect();
    if avail.is_empty() { return None; }
    let i = rng.pick_weighted_index(avail.len(), |i| avail[i].0.weight).unwrap();
    Some(avail[i])
}

/// One class's (or the shared) morph set.
#[derive(Clone)]
struct MSet { imp_sg: Word, imp_pl: Word, imp_pl_is_person: bool, irr: Word, irr_cells: Option<IndexMap<String, Word>> }

/// What buildMoodSystem returns: the entries, and the system (None: null).
pub struct MoodBuilt { pub entries: Vec<Entry>, pub system: Option<Value> }

/// `buildMoodSystem(entries, paradigm, spec, {pools, phonotactics, type, morphs, rng})`. Writes the new cells into
/// `paradigm.classes[cls].cells` as the JS does.
#[allow(clippy::too_many_arguments)]
pub fn build_mood_system(entries: &[Entry], paradigm: Option<&mut Paradigm>, spec: Option<&Value>, pools: &Pools, pt: &PtView, kind: Option<&str>, morphs: Option<&Morphs>, rng: &mut Rng) -> MoodBuilt {
    let (Some(spec), Some(paradigm)) = (spec.filter(|s| truthy(Some(s))), paradigm) else { return MoodBuilt { entries: entries.to_vec(), system: None } };
    let mut out: Vec<Entry> = entries.to_vec();
    let mut by_id: IndexMap<&str, &Entry> = IndexMap::default();
    for e in entries { by_id.insert(&e.id, e); }
    let verb_classes: Vec<String> = paradigm.classes.iter().filter(|(_, c)| c.pos == "v").map(|(k, _)| k.clone()).collect();
    let persons: Vec<String> = paradigm.categories.persons.iter().filter(|p| !p.contains('>')).cloned().collect();
    let isolating = kind == Some("isolating") || verb_classes.is_empty() || persons.is_empty();
    let spec_imp = jstr(spec.get("imperative"));
    let spec_irr = jstr(spec.get("irrealis"));
    let imp: String = if isolating { "Z".into() } else { spec_imp };
    let irr: String = if isolating && (spec_irr == "O" || spec_irr == "J") { "H".into() } else { spec_irr };
    let want_irr = !isolating && (irr == "O" || irr == "J");
    let shared = morphs.is_some();
    let prefix_persons = paradigm.categories.person_position == "prefix";
    let person_morph = |p: &str| morphs.and_then(|m| m.person.get(p));
    let mut sets: IndexMap<String, MSet> = IndexMap::default();
    let mut imperative: Option<Map<String, Value>> = if isolating { None } else { Some(obj(json!({"sg": "indicative", "pl": "indicative"}))) };

    for cls in &verb_classes {
        let ex_id = paradigm.classes[cls].exemplar_id.clone();
        let Some(stem_e) = ex_id.as_deref().and_then(|x| by_id.get(x).copied()).filter(|e| !e.form.is_empty()) else { continue };
        let stem = stem_e.form.clone();
        // setFor(cls, c)
        let set = {
            let base = stem_e.get("baseClass").filter(|b| truthy(Some(b))).map(|b| b.js_str());
            let key = if shared { "*".to_string() } else if is_irregular_class(cls) && base.as_ref().is_some_and(|b| sets.contains_key(b)) { base.unwrap() } else { cls.clone() };
            if let Some(s) = sets.get(&key) { s.clone() } else {
                let tense_morphs: Vec<String> = morphs.map(|m| m.tense.values().map(|x| word_to_ipa(x)).collect()).unwrap_or_default();
                let mut irr_morph = make_ending(pools, rng, false);
                let mut t = 0;
                while t < 12 && tense_morphs.contains(&word_to_ipa(&irr_morph)) { irr_morph = make_ending(pools, rng, false); t += 1; }
                let imp_sg = if rng.bool(0.65) { vec![] } else { make_ending(pools, rng, false) };
                let (imp_pl, is_person) = match person_morph("2PL") {
                    Some(pm) if rng.bool(0.5) => (pm.clone(), true),
                    _ => (make_ending(pools, rng, false), false),
                };
                let irr_cells = if shared { None } else {
                    let mut m = IndexMap::default();
                    for p in &persons { let e = make_ending(pools, rng, false); m.insert(p.clone(), e); }
                    Some(m)
                };
                let s = MSet { imp_sg, imp_pl, imp_pl_is_person: is_person, irr: irr_morph, irr_cells };
                sets.insert(key, s.clone());
                s
            }
        };
        let mut cell_map: IndexMap<String, Word> = IndexMap::default();
        for e in entries.iter().filter(|e| is_paradigm_entry(e) && parse_cell_id(&e.id).0 == Some(cls.as_str())) {
            cell_map.insert(parse_cell_id(&e.id).1.unwrap_or("undefined").to_string(), e.form.clone());
        }
        let c = paradigm.classes.get_mut(cls).unwrap();
        let mut add = |out: &mut Vec<Entry>, cell_map: &mut IndexMap<String, Word>, cell: &str, form: Word| {
            let e = mood_cell_entry(cls, cell, form.clone(), stem_e, pt);
            let ending = if prefix_persons {
                let around = split_around(Some(&stem), Some(&form), false);
                if !around.pre.is_empty() { format!("{}-\u{2026}-{}", word_to_ipa(&around.pre), word_to_ipa(&around.post)) } else { word_to_ipa(&stem_tail(&stem, &form)) }
            } else { word_to_ipa(&stem_tail(&stem, &form)) };
            let mut rest = Rest::new();
            rest.insert("ending".into(), json!(ending));
            c.cells.insert(cell.to_string(), Cell { ipa: e.ipa.clone(), key: Some(word_to_ipa_stressed(&form)), form: form.clone(), rest,
                key_order: KeyOrder(Some(vec!["ending".to_string(), "form".into(), "ipa".into(), "key".into()].into())) });
            out.push(e);
            cell_map.insert(cell.to_string(), form);
        };
        if want_irr {
            for p in &persons {
                let empty: Word = vec![];
                let person = person_morph(p).unwrap_or(&empty);
                let form = match &set.irr_cells {
                    Some(ic) => cat(&stem, ic.get(p).unwrap()),
                    None => if prefix_persons { cat3(person, &stem, &set.irr) } else { cat3(&stem, &set.irr, person) },
                };
                add(&mut out, &mut cell_map, &format!("IRR.{}", p), repair_hiatus(&form, Some(pt)));
            }
        }
        if !isolating && imp != "Z" {
            let ded = |cm: &IndexMap<String, Word>, cell: &str, f: &[Ph]| dedicated(cm.iter().map(|(k, v)| (k.as_str(), v.as_slice())), cell, f);
            let mut sg = repair_hiatus(&cat(&stem, &set.imp_sg), Some(pt));
            let mut t = 0;
            while t < 12 && !ded(&cell_map, "IMP.2SG", &sg) { sg = repair_hiatus(&cat(&stem, &make_ending(pools, rng, false)), Some(pt)); t += 1; }
            if imp != "P" { add(&mut out, &mut cell_map, "IMP.2SG", sg.clone()); }
            if imp == "B" || imp == "P" {
                let mut pl = repair_hiatus(&if prefix_persons && set.imp_pl_is_person { cat(&set.imp_pl, &sg) } else { cat(&sg, &set.imp_pl) }, Some(pt));
                let mut t = 0;
                while t < 12 && (!ded(&cell_map, "IMP.2PL", &pl) || same_form(Some(&pl), Some(&sg))) { pl = repair_hiatus(&cat(&sg, &make_ending(pools, rng, false)), Some(pt)); t += 1; }
                add(&mut out, &mut cell_map, "IMP.2PL", pl);
            }
        }
    }
    if let Some(im) = imperative.as_mut() {
        let sg = if imp == "B" || imp == "N" || imp == "S" { "own" } else { "indicative" };
        let pl = if imp == "B" || imp == "P" { "own" } else if imp == "N" { "sg" } else { "indicative" };
        im.insert("sg".into(), json!(sg));
        im.insert("pl".into(), json!(pl));
    }
    let mut prohibitive = obj(json!({"neg": "normal", "marker": null, "verb": "imperative", "strategy": null}));
    let sp = spec.get("prohibitive").cloned().unwrap_or(Value::Null);
    if char16(&sp, 1).as_deref() == Some("S") {
        if let Some((s, words)) = pick_prohibitive_source(&out, rng) {
            let w = prohibitive_word(s, &words, pt, Value::Null);
            prohibitive.insert("neg".into(), json!(s.neg));
            prohibitive.insert("marker".into(), json!(w.id));
            out.push(w);
        }
    }
    if char16(&sp, 0).as_deref() == Some("S") && !isolating {
        let v = special_verb(&out, Some(paradigm), want_irr, imperative.as_ref());
        prohibitive.insert("verb".into(), json!(v));
    }
    let mut hortative = Value::Null;
    if irr == "H" {
        if let Some((s, word)) = pick_hortative_source(&out, rng) {
            let w = make_mood_word("HORT", weakened(&word.form, pt), &[word], pt, Value::Null, s.attested);
            hortative = json!(w.id);
            out.push(w);
        }
    }
    let series = if want_irr { json!(if irr == "O" { "OPT" } else { "SBJV" }) } else { Value::Null };
    let system = json!({"imperative": imperative.map(Value::Object).unwrap_or(Value::Null), "prohibitive": Value::Object(prohibitive), "irrealis": {"series": series, "hortative": hortative}});
    MoodBuilt { entries: out, system: Some(system) }
}

/// `specialVerb(entries, paradigm, hasIrr, imperative)`.
fn special_verb(entries: &[Entry], paradigm: Option<&Paradigm>, has_irr: bool, imperative: Option<&Map<String, Value>>) -> &'static str {
    if has_irr { return "irrealis"; }
    let Some(imperative) = imperative else { return "imperative" };
    let (mut bare_differs, mut total) = (0usize, 0usize);
    for c in paradigm.map(|p| p.classes.values()).into_iter().flatten() {
        if c.pos != "v" { continue; }
        let stem = entries.iter().find(|e| c.exemplar_id.as_deref() == Some(e.id.as_str()));
        let cmd = c.cells.get("IMP.2SG").map(|x| &x.form);
        let (Some(stem), Some(cmd)) = (stem, cmd) else { continue };
        total += 1;
        if !same_form(Some(&stem.form), Some(cmd)) { bare_differs += 1; }
    }
    if imperative.get("sg").and_then(|s| s.as_str()) != Some("own") { return "bare"; }
    if total > 0 && bare_differs as f64 / total as f64 > 0.5 { return "bare"; }
    "indicative"
}

// --- change -----------------------------------------------------------------------------------------------------

fn note(step: &str) -> (&'static str, &'static str) {
    match step {
        "plural-levelled" => ("the plural command form fell out of use; one form serves for one or several", "Swedish kommen! has given way to kom! for everyone"),
        "plural-from-indicative" => ("several people are told what to do with the ordinary present", "German singt! is the present \"you (pl) sing\""),
        "imp-levelled" => ("the command form fell together with the present and is gone", "English \"sing!\" is the bare verb, as \"you sing\" is"),
        "plural-renewed" => ("a new plural command was built on the singular", "Russian idi \"go!\", idi-te \"go! (pl)\""),
        "imp-renewed" => ("a command form of its own grew up again", "Icelandic far\u{f0}u \"go!\" from far \u{fe}\u{fa} \"go you\""),
        "proh-renewed" => ("a word of its own came into use for \"don't\"", "Mandarin bi\u{e9} from b\u{f9} y\u{e0}o \"not want\""),
        "proh-levelled" => ("\"don't\" came to be said with the ordinary \"not\"", "Late Latin non with the subjunctive replaced n\u{113}"),
        "proh-verb" => ("the verb in a prohibition changed form", "Spanish no cantes takes the subjunctive, Latin n\u{113} cant\u{113}s did too"),
        "proh-retained" => ("when \"not\" was renewed, the old word stayed on in \"don't\"", "Greek mi beside dhen, Hungarian ne beside nem"),
        "hort-rise" => ("a word for \"let\" came into use", "English let's, Russian pust'"),
        "hort-lost" => ("the word for \"let\" fell out of use", "a hortative particle can simply be dropped for the plain verb"),
        "irr-bond" => ("the \"let\" word bonded to the verb as an ending: an optative", "the Turkish optative -(y)A and the Mongolic ones grew from words after the verb"),
        "irr-generalised" => ("the optative widened into a subjunctive", "Greek: the optative gave way to the subjunctive, which took over its wishes"),
        "opt-lost" => ("the optative fell out of use", "the Ancient Greek optative is gone from Modern Greek"),
        "sbjv-lost" => ("the subjunctive fell together with the indicative", "English \"if I were\" is nearly the last of it"),
        "sbjv-rise" => ("a word for \"if\" or \"that\" bonded to the verb: a subjunctive", "Greek na from h\u{ed}na \"so that\"; Romanian s\u{103}"),
        _ => ("", ""),
    }
}

/// `planMoods(state, rng, {from, to, rate, replacements})`.
pub fn plan_moods(st: &GState, rng: &mut Rng, from: f64, to: Option<f64>, rate: f64, replacements: &[Value]) -> Vec<Value> {
    let cats = st.categories;
    let Some(moods) = get(cats, "moods").filter(|m| truthy(Some(m))) else { return vec![] };
    let years = jsmath::max(0.0, to.unwrap_or(from) - from);
    let mc = mood_class(cats, st.syntax);
    let ac = aux_class(cats, st.syntax);
    let isolating = mc == "isolating";
    let entries = st.entries;
    let mut imp: String = imperative_state(moods.get("imperative")).into();
    let mut proh: String = prohibitive_state(moods.get("prohibitive"));
    let mut irr: String = irrealis_state(moods.get("irrealis")).into();
    let mut events: Vec<Value> = vec![];
    let push = |events: &mut Vec<Value>, system: &str, step: &str, from_s: &str, to_s: &str, year: Value, extra: Vec<(&str, Value)>| {
        let (n, a) = note(step);
        let mut m = obj(json!({"kind": "mood", "system": system, "step": step, "from": from_s, "to": to_s, "year": year, "note": n, "attested": a}));
        for (k, v) in extra { m.insert(k.into(), v); }
        events.push(Value::Object(m));
    };
    let not_rep = replacements.iter().find(|r| get_str(Some(r), "gloss") == Some("not") || get_str(Some(r), "fromGloss") == Some("not") || get_str(Some(r), "meaning") == Some("not"));
    if let Some(nr) = not_rep {
        if proh.as_bytes().get(1) == Some(&b'N') && rng.bool(P_KEEP) {
            if let Some(old) = live(entries, "not", None) {
                let to_s = format!("{}S", &proh[..1]);
                let year = nr.get("year").filter(|y| !y.is_null()).cloned().unwrap_or_else(|| json!(jsmath::round(from + years / 2.0)));
                push(&mut events, "prohibitive", "proh-retained", &proh.clone(), &to_s, year, vec![("sourceId", json!(old.id))]);
                proh = to_s;
            }
        }
    }
    let mut t = 0.0;
    while t < years {
        let dt = jsmath::min(STEP, years - t);
        let k = (dt / 1000.0) * rate;
        let year = jsmath::round(from + t + dt * rng.float(0.2, 0.8));
        let walk = |rng: &mut Rng, table: W| -> Option<&'static str> {
            let r = rng.next();
            let mut acc = 0.0;
            for (next, p) in table { acc += p * k; if r < acc { return Some(next); } }
            None
        };
        if !isolating {
            if let Some(next) = walk(rng, rates_imperative(mc, &imp)) {
                let step = if next == "Z" { "imp-levelled" } else if imp == "B" { if next == "N" { "plural-levelled" } else { "plural-from-indicative" } }
                    else if (imp == "N" || imp == "S") && next == "B" { "plural-renewed" } else { "imp-renewed" };
                let via = if step == "plural-renewed" { json!(if rng.bool(0.6) { "person" } else { "pronoun" }) } else if step == "imp-levelled" && rng.bool(0.5) { json!("irrealis") } else { Value::Null };
                push(&mut events, "imperative", step, &imp, next, json!(year), vec![("via", via)]);
                imp = next.into();
            }
        }
        {
            let table = rates_prohibitive(if isolating { "isolating" } else { mc }, &proh);
            if let Some(next) = walk(rng, table) {
                let neg_change = next.as_bytes()[1] != proh.as_bytes()[1];
                if neg_change && next.as_bytes()[1] == b'S' {
                    if let Some((s, words)) = pick_prohibitive_source(entries, rng) {
                        push(&mut events, "prohibitive", "proh-renewed", &proh, next, json!(year), vec![("source", json!(s.key)), ("sourceIds", json!(words.iter().map(|w| w.id.as_str()).collect::<Vec<_>>()))]);
                        proh = next.into();
                    }
                } else if neg_change { push(&mut events, "prohibitive", "proh-levelled", &proh, next, json!(year), vec![]); proh = next.into(); }
                else { push(&mut events, "prohibitive", "proh-verb", &proh, next, json!(year), vec![]); proh = next.into(); }
            }
        }
        {
            if let Some(next) = walk(rng, rates_irrealis(ac, &irr)) {
                let step = if next == "H" { "hort-rise" } else if next == "O" { "irr-bond" } else if next == "J" { if irr == "O" { "irr-generalised" } else { "sbjv-rise" } }
                    else if irr == "H" { "hort-lost" } else if irr == "O" { "opt-lost" } else { "sbjv-lost" };
                let mut extra = vec![];
                let mut skip = false;
                if step == "hort-rise" { match pick_hortative_source(entries, rng) { Some((_, w)) => extra.push(("sourceId", json!(w.id))), None => skip = true } }
                if !skip && step == "sbjv-rise" { match live(entries, "if", None) { Some(w) => extra.push(("sourceId", json!(w.id))), None => skip = true } }
                if !skip {
                    push(&mut events, "irrealis", step, &irr, next, json!(year), extra);
                    irr = next.into();
                }
            }
        }
        t += STEP;
    }
    events
}

/// What applyMoods returns. `categories` None is null.
pub struct MoodApplied { pub entries: Vec<Entry>, pub applied: Vec<Value>, pub made: Vec<String>, pub categories: Option<Value> }

fn mood_is(e: &Entry, k: &str) -> bool { e.get("mood").and_then(|m| m.as_str()) == Some(k) }
fn set_k(m: &mut Value, k: &str, v: Value) { if let Value::Object(o) = m { o.insert(k.into(), v); } }

/// `applyMoods(entries, events, {phonotactics, paradigm, categories})`.
pub fn apply_moods(entries: &[Entry], events: &[Value], pt: &PtView, paradigm: Option<&Paradigm>, categories: Option<&Value>) -> MoodApplied {
    let Some(moods0) = get(categories, "moods").filter(|m| truthy(Some(m))) else {
        return MoodApplied { entries: entries.to_vec(), applied: vec![], made: vec![], categories: None };
    };
    let mut out: Vec<Entry> = entries.to_vec();
    let mut replaced = false;
    let spread = |v: Option<&Value>| -> Value { Value::Object(v.and_then(|x| x.as_object()).cloned().unwrap_or_default()) };
    let mut m_imp: Value = match moods0.get("imperative").filter(|i| truthy(Some(i))) {
        Some(i) => spread(Some(i)),
        None => if get_str(categories, "type") != Some("isolating") { json!({"sg": "indicative", "pl": "indicative"}) } else { Value::Null },
    };
    let mut m_proh: Value = spread(moods0.get("prohibitive"));
    let mut m_irr: Value = spread(moods0.get("irrealis"));
    let mut applied: Vec<Value> = vec![];
    let mut made: Vec<String> = vec![];
    let persons = verb_persons(categories);
    let prefix_persons = get_str(categories, "personPosition") == Some("prefix");
    let ex_id = |cls: &str| paradigm.and_then(|p| p.classes.get(cls)).and_then(|c| c.exemplar_id.clone());

    fn drop_cells(out: &mut Vec<Entry>, replaced: &mut bool, pred: impl Fn(&str) -> bool) {
        out.retain(|e| !(is_paradigm_entry(e) && parse_cell_id(&e.id).0.unwrap_or("").starts_with('v') && pred(parse_cell_id(&e.id).1.unwrap_or("undefined"))));
        *replaced = true;
    }
    let pronoun_tail = |out: &[Entry], gloss: &str| -> Word { live(out, gloss, Some("pron")).map(|w| reduce(&w.form, "suffix")).unwrap_or_default() };
    let marker_2pl = |out: &[Entry], stem: &Entry, cell_map: &IndexMap<String, Entry>| -> (Word, Word) {
        let pl = cell_map.get("PRS.2PL").map(|e| e.form.clone()).unwrap_or_else(|| stem.form.clone());
        let mut cut = (vec![], stem_tail(&stem.form, &pl));
        if prefix_persons && cell_map.contains_key("PRS.2PL") {
            let cells: IndexMap<String, Cell> = cell_map.iter().map(|(k, e)| (k.clone(), Cell { form: e.form.clone(), ipa: e.ipa.clone(), key: None, rest: Rest::new(), key_order: Default::default() })).collect();
            if let Some(s) = split_form(Some(&stem.form), Some(&cells), "PRS.2PL") { cut = (s.pre, s.post); }
        }
        if !cut.0.is_empty() || !cut.1.is_empty() { cut } else { (vec![], pronoun_tail(out, "you (pl)")) }
    };
    let plural = |sg: &[Ph], mk: &(Word, Word)| -> Option<Word> { if !mk.0.is_empty() || !mk.1.is_empty() { Some(repair_hiatus(&cat3(&mk.0, sg, &mk.1), Some(pt))) } else { None } };
    // addCells(make, extra): the cells made for each verb class with a stem
    let add_cells = |out: &mut Vec<Entry>, replaced: &mut bool, made: &mut Vec<String>, make: &dyn Fn(&[Entry], &str, &IndexMap<String, Entry>, &Entry) -> Vec<(String, Option<Word>)>, extra: Option<Value>| -> usize {
        let table = verb_table(out);
        let mut fresh: Vec<Entry> = vec![];
        for (cls, cells) in &table {
            let cell_map: IndexMap<String, Entry> = cells.iter().map(|(k, &i)| (k.clone(), out[i].clone())).collect();
            let eid = ex_id(cls);
            let Some(stem) = out.iter().find(|e| eid.as_deref() == Some(e.id.as_str())).filter(|e| !e.form.is_empty()) else { continue };
            for (cell, form) in make(out, cls, &cell_map, stem) {
                let Some(form) = form.filter(|f| !f.is_empty()) else { continue };
                if cell_map.contains_key(&cell) { continue; }
                let mut e = mood_cell_entry(cls, &cell, form, stem, pt);
                if let Some(Value::Object(x)) = &extra { for (k, v) in x { e.rest.insert(k.clone(), v.clone()); } }
                fresh.push(e);
            }
        }
        let n = fresh.len();
        made.extend(fresh.iter().map(|e| e.id.clone()));
        out.extend(fresh);
        *replaced = true;
        n
    };

    for ev in events {
        let mut ok = true;
        let system = get_str(Some(ev), "system");
        let step = get_str(Some(ev), "step").unwrap_or("");
        let ev_to = jstr(ev.get("to"));
        match system {
            Some("imperative") => {
                if !truthy(Some(&m_imp)) { continue; }
                if step == "plural-levelled" || step == "plural-from-indicative" {
                    drop_cells(&mut out, &mut replaced, |c| c == "IMP.2PL");
                    set_k(&mut m_imp, "pl", json!(if step == "plural-levelled" { "sg" } else { "indicative" }));
                } else if step == "imp-levelled" {
                    drop_cells(&mut out, &mut replaced, |c| slot_of(c) == "IMP");
                    let via = if get_str(Some(ev), "via") == Some("irrealis") && get_str(Some(&m_irr), "series") == Some("SBJV") { "irrealis" } else { "indicative" };
                    m_imp = json!({"sg": via, "pl": via});
                } else if step == "plural-renewed" {
                    let by_person = get_str(Some(ev), "via") == Some("person");
                    let n = add_cells(&mut out, &mut replaced, &mut made, &|out, _cls, cm, stem| {
                        let Some(sg) = cm.get("IMP.2SG").map(|e| e.form.clone()) else { return vec![] };
                        let yp = pronoun_tail(out, "you (pl)");
                        let mk = if by_person || yp.is_empty() { marker_2pl(out, stem, cm) } else { (vec![], yp) };
                        vec![("IMP.2PL".into(), plural(&sg, &mk))]
                    }, None);
                    if n == 0 { ok = false; } else { set_k(&mut m_imp, "pl", json!("own")); }
                } else if step == "imp-renewed" {
                    let want_sg = ev_to != "P";
                    let want_pl = ev_to == "B" || ev_to == "P";
                    let n = add_cells(&mut out, &mut replaced, &mut made, &|out, _cls, cm, stem| {
                        let sg = match cm.get("IMP.2SG") {
                            Some(e) => e.form.clone(),
                            None => if dedicated(cm.iter().map(|(k, e)| (k.as_str(), e.form.as_slice())), "IMP.2SG", &stem.form) { stem.form.clone() }
                                else { repair_hiatus(&cat(&stem.form, &pronoun_tail(out, "you (sg)")), Some(pt)) },
                        };
                        let mut cells = vec![];
                        if want_sg { cells.push(("IMP.2SG".to_string(), Some(sg.clone()))); }
                        if want_pl { cells.push(("IMP.2PL".to_string(), plural(&sg, &marker_2pl(out, stem, cm)))); }
                        cells
                    }, None);
                    if n == 0 { ok = false; } else {
                        if want_sg { set_k(&mut m_imp, "sg", json!("own")); }
                        let pl = if want_pl { "own" } else if ev_to == "N" { "sg" } else if get_str(Some(&m_imp), "pl") == Some("own") { "own" } else { "indicative" };
                        set_k(&mut m_imp, "pl", json!(pl));
                    }
                } else { continue; }
            }
            Some("prohibitive") => {
                if step == "proh-renewed" {
                    let ids: Vec<String> = ev.get("sourceIds").and_then(|s| s.as_array()).map(|a| a.iter().map(|x| jstr(Some(x))).collect()).unwrap_or_default();
                    let words: Vec<&Entry> = ids.iter().filter_map(|id| out.iter().find(|e| e.id == *id)).filter(|e| !e.form.is_empty()).collect();
                    let src = get_str(Some(ev), "source");
                    let Some(s) = PROHIBITIVE_SOURCES.iter().find(|x| Some(x.key) == src) else { continue };
                    if words.len() != s.glosses.len() { continue; }
                    let w = prohibitive_word(s, &words, pt, ev.get("year").cloned().unwrap_or(Value::Null));
                    out.retain(|e| !mood_is(e, "PROH"));
                    replaced = true;
                    set_k(&mut m_proh, "neg", json!(s.neg));
                    set_k(&mut m_proh, "marker", json!(w.id));
                    made.push(w.id.clone());
                    out.push(w);
                } else if step == "proh-retained" {
                    let sid = ev.get("sourceId").and_then(|s| s.as_str());
                    let Some(old) = out.iter().find(|e| Some(e.id.as_str()) == sid).filter(|e| !e.form.is_empty()) else { continue };
                    let w = make_mood_word("PROH", old.form.clone(), &[old], pt, ev.get("year").cloned().unwrap_or(Value::Null), note("proh-retained").1);
                    out.retain(|e| !mood_is(e, "PROH"));
                    replaced = true;
                    set_k(&mut m_proh, "neg", json!("retained"));
                    set_k(&mut m_proh, "marker", json!(w.id));
                    made.push(w.id.clone());
                    out.push(w);
                } else if step == "proh-levelled" {
                    out.retain(|e| !mood_is(e, "PROH"));
                    replaced = true;
                    set_k(&mut m_proh, "neg", json!("normal"));
                    set_k(&mut m_proh, "marker", Value::Null);
                    set_k(&mut m_proh, "strategy", Value::Null);
                } else if step == "proh-verb" {
                    let v = if ev_to.starts_with('N') { "imperative" } else {
                        special_verb(&out, paradigm, truthy(get(Some(&m_irr), "series")), m_imp.as_object())
                    };
                    set_k(&mut m_proh, "verb", json!(v));
                    if v == "imperative" { continue; }
                } else { continue; }
            }
            Some("irrealis") => {
                if step == "hort-rise" {
                    let sid = ev.get("sourceId").and_then(|s| s.as_str());
                    let Some(src) = out.iter().find(|e| Some(e.id.as_str()) == sid && !e.retired()).filter(|e| !e.form.is_empty()) else { continue };
                    let h = HORTATIVE_SOURCES.iter().find(|s| s.gloss == src.gloss);
                    let w = make_mood_word("HORT", weakened(&src.form, pt), &[src], pt, ev.get("year").cloned().unwrap_or(Value::Null), h.map_or("", |h| h.attested));
                    out.retain(|e| !mood_is(e, "HORT"));
                    replaced = true;
                    set_k(&mut m_irr, "hortative", json!(w.id));
                    made.push(w.id.clone());
                    out.push(w);
                } else if step == "hort-lost" {
                    out.retain(|e| !mood_is(e, "HORT"));
                    replaced = true;
                    set_k(&mut m_irr, "hortative", Value::Null);
                } else if step == "irr-bond" || step == "sbjv-rise" {
                    let src = if step == "irr-bond" { out.iter().find(|e| mood_is(e, "HORT")) } else {
                        let sid = ev.get("sourceId").and_then(|s| s.as_str());
                        out.iter().find(|e| Some(e.id.as_str()) == sid)
                    };
                    let Some(src) = src.filter(|s| !s.form.is_empty()) else { continue };
                    if persons.is_empty() { continue; }
                    let position = affix_position(Some(pt));
                    let morph = reduce(&src.form, position);
                    let mut gf = Map::new();
                    gf.insert("lexeme".into(), json!(src.id));
                    gf.insert("gloss".into(), json!(src.gloss));
                    if let Some(y) = ev.get("year") { gf.insert("year".into(), y.clone()); }
                    gf.insert("cline".into(), json!(if step == "irr-bond" { "optative-from-hortative" } else { "subjunctive-from-subordinator" }));
                    if let Some(a) = ev.get("attested") { gf.insert("attested".into(), a.clone()); }
                    let extra = json!({"grammaticalisedFrom": Value::Object(gf)});
                    let persons_c = persons.clone();
                    let n = add_cells(&mut out, &mut replaced, &mut made, &|_out, _cls, cm, _stem| {
                        persons_c.iter().map(|p| {
                            let base = cm.get(&format!("PRS.{}", p)).map(|e| e.form.clone());
                            (format!("IRR.{}", p), base.map(|b| repair_hiatus(&if position == "suffix" { cat(&b, &morph) } else { cat(&morph, &b) }, Some(pt))))
                        }).collect()
                    }, Some(extra));
                    if n == 0 { continue; }
                    if step == "irr-bond" { out.retain(|e| !mood_is(e, "HORT")); set_k(&mut m_irr, "hortative", Value::Null); }
                    set_k(&mut m_irr, "series", json!(if step == "irr-bond" { "OPT" } else { "SBJV" }));
                } else if step == "irr-generalised" {
                    if get_str(Some(&m_irr), "series") != Some("OPT") { continue; }
                    set_k(&mut m_irr, "series", json!("SBJV"));
                } else if step == "opt-lost" || step == "sbjv-lost" {
                    drop_cells(&mut out, &mut replaced, |c| slot_of(c) == "IRR");
                    set_k(&mut m_irr, "series", Value::Null);
                    if get_str(Some(&m_proh), "verb") == Some("irrealis") { let v = special_verb(&out, paradigm, false, m_imp.as_object()); set_k(&mut m_proh, "verb", json!(v)); }
                    if truthy(Some(&m_imp)) && get_str(Some(&m_imp), "sg") == Some("irrealis") { set_k(&mut m_imp, "sg", json!("indicative")); }
                    if truthy(Some(&m_imp)) && get_str(Some(&m_imp), "pl") == Some("irrealis") { set_k(&mut m_imp, "pl", json!("indicative")); }
                } else { continue; }
            }
            _ => continue,
        }
        if ok { applied.push(ev.clone()); }
    }

    // --- sync ---
    let year = events.last().map(|e| e.get("year").cloned());
    let merged = |applied: &mut Vec<Value>, system: &str, n: String| {
        let mut m = Map::new();
        m.insert("kind".into(), json!("mood"));
        m.insert("system".into(), json!(system));
        m.insert("step".into(), json!("merged"));
        match &year { None => { m.insert("year".into(), Value::Null); } Some(Some(y)) => { m.insert("year".into(), y.clone()); } Some(None) => {} }
        m.insert("note".into(), json!(n));
        m.insert("attested".into(), json!("a form worn into another by sound change is lost"));
        applied.push(Value::Object(m));
    };
    let table = verb_table(&out);
    let regular: Vec<IndexMap<String, Entry>> = table.iter().filter(|(cls, _)| !is_irregular_class(cls))
        .map(|(_, cm)| cm.iter().map(|(k, &i)| (k.clone(), out[i].clone())).collect()).collect();
    let everywhere = |pred: &dyn Fn(&IndexMap<String, Entry>) -> bool| !regular.is_empty() && regular.iter().all(pred);
    if truthy(Some(&m_imp)) {
        let partner_of = |cm: &IndexMap<String, Entry>, cell: &str| -> Option<String> {
            let e = cm.get(cell)?;
            for (name, x) in cm {
                if name != cell && slot_of(name) != "IMP" && rest_of(name) == rest_of(cell) && same_form(Some(&x.form), Some(&e.form)) { return Some(slot_of(name).to_string()); }
            }
            None
        };
        for cell in ["IMP.2SG", "IMP.2PL"] {
            if !regular.iter().any(|cm| cm.contains_key(cell)) { continue; }
            if everywhere(&|cm| !cm.contains_key(cell) || partner_of(cm, cell).is_some()) {
                let via = if regular.iter().map(|cm| partner_of(cm, cell)).find(|p| p.as_ref().is_some_and(|s| !s.is_empty())).flatten().as_deref() == Some("IRR") { "irrealis" } else { "indicative" };
                drop_cells(&mut out, &mut replaced, |c| c == cell);
                set_k(&mut m_imp, if cell == "IMP.2SG" { "sg" } else { "pl" }, json!(via));
                merged(&mut applied, "imperative", format!("the {} command form fell together with another form", if cell == "IMP.2SG" { "singular" } else { "plural" }));
            }
        }
        if regular.iter().any(|cm| cm.contains_key("IMP.2PL")) && everywhere(&|cm| !cm.contains_key("IMP.2PL") || same_form(Some(&cm["IMP.2PL"].form), cm.get("IMP.2SG").map(|e| e.form.as_slice()))) {
            drop_cells(&mut out, &mut replaced, |c| c == "IMP.2PL");
            set_k(&mut m_imp, "pl", json!("sg"));
            merged(&mut applied, "imperative", "the plural command form fell together with the singular".into());
        }
    }
    if truthy(get(Some(&m_irr), "series")) && everywhere(&|cm| persons.iter().all(|p| {
        let irr = cm.get(&format!("IRR.{}", p));
        irr.is_none() || same_form(Some(&irr.unwrap().form), cm.get(&format!("PRS.{}", p)).map(|e| e.form.as_slice()))
    })) {
        drop_cells(&mut out, &mut replaced, |c| slot_of(c) == "IRR");
        set_k(&mut m_irr, "series", Value::Null);
        if get_str(Some(&m_proh), "verb") == Some("irrealis") { let v = special_verb(&out, paradigm, false, m_imp.as_object()); set_k(&mut m_proh, "verb", json!(v)); }
        merged(&mut applied, "irrealis", "the irrealis fell together with the present".into());
    }
    for kind in ["PROH", "HORT"] {
        let Some(i) = out.iter().position(|e| mood_is(e, kind)) else { continue };
        if out[i].form.is_empty() {
            out.remove(i);
            replaced = true;
            if kind == "PROH" { set_k(&mut m_proh, "neg", json!("normal")); set_k(&mut m_proh, "marker", Value::Null); } else { set_k(&mut m_irr, "hortative", Value::Null); }
            merged(&mut applied, if kind == "PROH" { "prohibitive" } else { "irrealis" }, format!("the {} word wore away to nothing", if kind == "PROH" { "\"don't\"" } else { "\"let\"" }));
        }
    }
    if let Some(p) = out.iter().find(|e| mood_is(e, "PROH")) { if get_str(Some(&m_proh), "neg") != Some("normal") { set_k(&mut m_proh, "marker", json!(p.id)); } }
    let hort = out.iter().find(|e| mood_is(e, "HORT")).map(|e| json!(e.id)).unwrap_or(Value::Null);
    set_k(&mut m_irr, "hortative", hort);
    let m = json!({"imperative": m_imp, "prohibitive": m_proh, "irrealis": m_irr});
    let mut orig = Map::new();
    for k in ["imperative", "prohibitive", "irrealis"] { if let Some(v) = moods0.get(k) { orig.insert(k.into(), v.clone()); } }
    let same = stringify(&m) == stringify(&Value::Object(orig));
    if applied.is_empty() && same && !replaced { return MoodApplied { entries: entries.to_vec(), applied, made, categories: None }; }
    let categories = if same { None } else {
        let mut c = obj(categories.cloned().unwrap_or(Value::Null));
        c.insert("moods".into(), m);
        Some(Value::Object(c))
    };
    MoodApplied { entries: out, applied, made, categories }
}

// --- reading the forms ------------------------------------------------------------------------------------------

fn cells_of<'a>(st: &GState<'a>, cls: &str) -> Option<&'a IndexMap<String, Cell>> { st.paradigm.and_then(|p| p.classes.get(cls)).map(|c| &c.cells) }
fn cell_form<'a>(st: &GState<'a>, cls: &str, cell: &str) -> Option<&'a [Ph]> { cells_of(st, cls).and_then(|c| c.get(cell)).map(|c| c.form.as_slice()) }
fn has_cell(st: &GState, cls: &str, cell: &str) -> bool { cells_of(st, cls).is_some_and(|c| c.contains_key(cell)) }

/// The largest regular verb class.
fn main_verb_class(st: &GState) -> Option<String> {
    let p = st.paradigm?;
    let mut best: Option<&String> = None;
    for (cls, c) in &p.classes {
        if c.pos != "v" || is_irregular_class(cls) { continue; }
        if best.map_or(true, |b| c.members > p.classes[b].members) { best = Some(cls); }
    }
    best.cloned()
}

/// `commandCell(state, cls, {addressee, polite})`: the cell a command uses (None: the bare verb, null).
pub fn command_cell(st: &GState, cls: &str, addressee: &str, polite: Option<&Value>) -> Option<String> {
    let m = get(st.categories, "moods");
    let has = |c: &str| has_cell(st, cls, c);
    let polite = polite.filter(|p| truthy(Some(p)));
    if let Some(pol) = polite {
        let person = jstr(pol.get("person"));
        if person.starts_with('3') {
            for c in [format!("IRR.{}", person), format!("PRS.{}", person)] { if has(&c) { return Some(c); } }
        }
    }
    let pl = addressee == "PL" || polite.is_some_and(|p| get_str(Some(p), "person") == Some("2PL"));
    let n = if pl { "PL" } else { "SG" };
    let Some(imp) = get(m, "imperative").filter(|i| truthy(Some(i))) else {
        let c = format!("PRS.2{}", n);
        return if has(&c) { Some(c) } else { None };
    };
    let via = get_str(Some(imp), if pl { "pl" } else { "sg" });
    let want = if pl { match via { Some("own") => "IMP.2PL", Some("sg") => "IMP.2SG", Some("irrealis") => "IRR.2PL", _ => "PRS.2PL" } }
        else { match via { Some("own") => "IMP.2SG", Some("irrealis") => "IRR.2SG", _ => "PRS.2SG" } };
    if has(want) { return Some(want.into()); }
    for c in [if pl { "IMP.2PL" } else { "IMP.2SG" }, if pl { "PRS.2PL" } else { "PRS.2SG" }] { if has(c) { return Some(c.into()); } }
    None
}

/// `prohibitiveForm(state, cls, opts)`: `{cell, neg, marker, strategy[, verb]}` as the JS object.
pub fn prohibitive_form(st: &GState, cls: &str, addressee: Option<&str>, polite: Option<&Value>) -> Value {
    let m = get(st.categories, "moods");
    let default = json!({"neg": "normal", "verb": "imperative"});
    let p = get(m, "prohibitive").filter(|p| truthy(Some(p))).unwrap_or(&default);
    let pl = addressee == Some("PL");
    let command = command_cell(st, cls, addressee.unwrap_or("SG"), polite);
    let result = |cell: Option<String>, verb: Option<&str>| -> Value {
        let mut o = Map::new();
        o.insert("cell".into(), cell.map_or(Value::Null, |c| json!(c)));
        for k in ["neg", "marker", "strategy"] { if let Some(v) = p.get(k) { o.insert(k.into(), v.clone()); } }
        if let Some(v) = verb { o.insert("verb".into(), json!(v)); }
        Value::Object(o)
    };
    let pverb = p.get("verb");
    if pverb.and_then(|v| v.as_str()) == Some("imperative") { return result(command, None); }
    let n = if pl { "PL" } else { "SG" };
    let ex = st.paradigm.and_then(|p| p.classes.get(cls)).and_then(|c| c.exemplar_id.as_deref());
    let stem_form = st.entries.iter().find(|e| ex == Some(e.id.as_str())).map(|e| e.form.as_slice());
    let form_of = |c: Option<&str>| -> Option<&[Ph]> { match c { Some(c) if !c.is_empty() => cell_form(st, cls, c), _ => stem_form } };
    let cmd_form = form_of(command.as_deref());
    // options: irrealis / bare (null) / indicative, undefined where the cell is missing
    let irr_c = format!("IRR.2{}", n);
    let prs_c = format!("PRS.2{}", n);
    let option = |k: &str| -> Option<Option<String>> {
        match k {
            "irrealis" => if has_cell(st, cls, &irr_c) { Some(Some(irr_c.clone())) } else { None },
            "bare" => Some(None),
            "indicative" => if has_cell(st, cls, &prs_c) { Some(Some(prs_c.clone())) } else { None },
            _ => None,
        }
    };
    let mut order: Vec<String> = vec![];
    let first = pverb.map(|v| v.js_str());
    for k in [first.as_deref(), Some("irrealis"), Some("bare"), Some("indicative")] {
        let Some(k) = k else { continue };
        if order.iter().any(|x| x == k) || option(k).is_none() { continue; }
        order.push(k.to_string());
    }
    for k in &order {
        let c = option(k).unwrap();
        let f = form_of(c.as_deref());
        if f.is_some_and(|f| !f.is_empty()) && !same_form(f, cmd_form) { return result(c, Some(k)); }
    }
    result(command, None)
}

/// `irrealisCell(state, cls, person)`.
pub fn irrealis_cell(st: &GState, cls: &str, person: &str) -> Option<String> {
    let c = format!("IRR.{}", person);
    if has_cell(st, cls, &c) { Some(c) } else { None }
}

/// `cellLabel(cats, cell)`: IMP, OPT.3SG, SBJV.2SG.
pub fn cell_label(cats: Option<&Value>, cell: &str) -> String {
    let slot = slot_of(cell);
    let rest = rest_of(cell);
    let moods = get(cats, "moods");
    if slot == "IMP" {
        return if get_str(get(moods, "imperative"), "pl") == Some("sg") { "IMP".into() } else if rest == "2PL" { "IMP.PL".into() } else { "IMP.SG".into() };
    }
    if slot == "IRR" { return format!("{}.{}", if get_str(get(moods, "irrealis"), "series") == Some("OPT") { "OPT" } else { "SBJV" }, rest); }
    cell.into()
}

/// `imperativeValue(state)`: WALS 70A.
pub fn imperative_value(st: &GState) -> &'static str {
    let Some(imp) = get(get(st.categories, "moods"), "imperative").filter(|i| truthy(Some(i))) else { return "none" };
    let mut weights: IndexMap<&str, f64> = IndexMap::default();
    for (cls, c) in st.paradigm.map(|p| p.classes.iter()).into_iter().flatten() {
        if c.pos != "v" || is_irregular_class(cls) { continue; }
        let it = || c.cells.iter().map(|(k, v)| (k.as_str(), v.form.as_slice()));
        let sg = c.cells.get("IMP.2SG");
        let pl = c.cells.get("IMP.2PL");
        let sg_d = sg.is_some_and(|s| dedicated(it(), "IMP.2SG", &s.form));
        let pl_d = pl.is_some_and(|p| dedicated(it(), "IMP.2PL", &p.form) && !same_form(Some(&p.form), sg.map(|s| s.form.as_slice())));
        let v = if sg_d && pl_d { IMPERATIVE_VALUES[0] } else if sg_d && get_str(Some(imp), "pl") == Some("sg") { IMPERATIVE_VALUES[1] } else if sg_d { IMPERATIVE_VALUES[2] } else if pl_d { IMPERATIVE_VALUES[3] } else { IMPERATIVE_VALUES[4] };
        *weights.entry(v).or_insert(0.0) += jsmath::max(1.0, c.members);
    }
    if weights.is_empty() { return "none"; }
    let mut w: Vec<(&str, f64)> = weights.into_iter().collect();
    w.sort_by(|a, b| crate::js::ord(b.1 - a.1));
    w[0].0
}

/// `prohibitiveValue(state)`: WALS 71A.
pub fn prohibitive_value(st: &GState) -> &'static str {
    let Some(p) = get(get(st.categories, "moods"), "prohibitive").filter(|p| truthy(Some(p))) else { return PROHIBITIVE_VALUES[0] };
    let neg = p.get("neg");
    let marker_id = p.get("marker");
    let marker = st.entries.iter().find(|e| marker_id.and_then(|m| m.as_str()) == Some(e.id.as_str()));
    let not = live(st.entries, "not", None);
    let special_neg = neg.and_then(|n| n.as_str()) != Some("normal") && marker.is_some_and(|m| !m.form.is_empty())
        && (neg.and_then(|n| n.as_str()) == Some("retained") || not.is_none() || !same_form(Some(&marker.unwrap().form), Some(&not.unwrap().form)));
    let mut special = false;
    let cls = main_verb_class(st);
    if let Some(cls) = cls.as_deref() {
        if p.get("verb").and_then(|v| v.as_str()) != Some("imperative") {
            let ex = st.paradigm.and_then(|p| p.classes.get(cls)).and_then(|c| c.exemplar_id.as_deref());
            let stem_form = st.entries.iter().find(|e| ex == Some(e.id.as_str())).map(|e| e.form.as_slice());
            let cmd = command_cell(st, cls, "SG", None);
            let cmd_form = match cmd.as_deref() { Some(c) if !c.is_empty() => cell_form(st, cls, c), _ => stem_form };
            let pf = prohibitive_form(st, cls, None, None);
            let pr_form = match pf.get("cell").and_then(|c| c.as_str()) { Some(c) if !c.is_empty() => cell_form(st, cls, c), _ => stem_form };
            special = cmd_form.is_some() && pr_form.is_some() && !same_form(cmd_form, pr_form);
        }
    }
    PROHIBITIVE_VALUES[(if special { 2 } else { 0 }) + (if special_neg { 1 } else { 0 })]
}

/// `optativeValue(state)`: WALS 73A.
pub fn optative_value(st: &GState) -> &'static str {
    if get_str(get(get(st.categories, "moods"), "irrealis"), "series") != Some("OPT") { return "absent"; }
    let Some(cls) = main_verb_class(st) else { return "absent" };
    let present = verb_persons(st.categories).iter().any(|p| {
        cell_form(st, &cls, &format!("IRR.{}", p)).is_some_and(|f| !same_form(Some(f), cell_form(st, &cls, &format!("PRS.{}", p))))
    });
    if present { "present" } else { "absent" }
}

/// `moodValues(state)`.
pub fn mood_values(st: &GState) -> Value { json!({"imperative": imperative_value(st), "prohibitive": prohibitive_value(st), "optative": optative_value(st)}) }

/// `describeMoods(cats)`: one line for notes and the panel.
pub fn describe_moods(cats: Option<&Value>) -> String {
    let Some(m) = get(cats, "moods").filter(|m| truthy(Some(m))) else { return String::new() };
    let imp = imperative_state(m.get("imperative"));
    let mut parts: Vec<&str> = vec![match imp {
        "B" => "commands for one and for several", "N" => "one command form for one or several", "S" => "a command form for one, the present for several",
        "P" => "a command form for several only", _ => "commands with the ordinary verb",
    }];
    let neg = get_str(m.get("prohibitive"), "neg");
    parts.push(match neg { Some("normal") => "\"don't\" with \"not\"", Some("auxiliary") => "\"don't\" with a verb of its own", Some("retained") => "\"don't\" with the old word for \"not\"", _ => "\"don't\" with a word of its own" });
    if get_str(m.get("prohibitive"), "verb") == Some("irrealis") { parts.push("the subjunctive after \"don't\""); }
    let irr = m.get("irrealis");
    if get_str(irr, "series") == Some("OPT") { parts.push("an optative for wishes"); }
    else if get_str(irr, "series") == Some("SBJV") { parts.push("a subjunctive"); }
    else if truthy(get(irr, "hortative")) { parts.push("a word for \"let\""); }
    parts.join(", ")
}
