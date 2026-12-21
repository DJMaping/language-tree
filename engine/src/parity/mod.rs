//! The parity harness. A JS exporter (scripts/engine-parity/export-<module>.mjs) runs a module on fixed inputs and
//! writes `{module, cases: [{fn, args, out}]}`; here each case is recomputed and its JSON compared with the JS's,
//! byte for byte (both written as JSON.stringify writes). A thrown JS error is `out: {"$throw": message}`.
//!
//! To add a module: write its exporter, add `parity/<module>.rs` with `pub fn eval(f: &str, args: &[Value]) ->
//! Result<Value, String>` (Err = the JS threw that message), and list it in `MODULES` and `eval` below.
use crate::js::stringify;
use serde_json::{json, Value};

mod features;
mod phonemes;
mod rng;
// --- text/translate, text/readback (export-translate.mjs)
mod translate;
mod types;
// --- script (js/engine/script/*): one module for all ten ---
mod script;

// phonology + speech (phonotactics, profile, inventory, romanise, tidy, stress, synth, unicode)
mod phonology;

// morphology/gender, syntax/parameters, text/{english, name-meanings, phrasebook, texts}
mod gender;
mod parameters;
mod english;
mod name_meanings;
mod phrasebook;
mod texts;
mod pack;

// --- soundchange/rule, soundchange/catalogue, lexicon/* (one block)
mod lexutil;
mod etymology;
mod rule;
mod catalogue;
mod semantics;
mod tables;
mod idioms;
mod therapy;
mod doublets;
// lexicon/{roots, compounds, derivation, environment, calendar, people}, morphology/incorporation
mod lexicon;
// --- script/{adopt, write, adapt, use} ---
mod script_write;
// lexicon/{naming, numbase, colour, replacement, colexify}, morphology/irregular
mod lexrep;
// --- morphology/{paradigm, articles, classifiers, erosion, type-measure}, syntax/drift, text/sentence
mod morphology;
// --- soundchange/apply, export/lexurgy, lexicon/{names,register,toponyms,placenames}
mod apply;
mod lexurgy;
mod projmock;
mod names;
mod register;
mod toponyms;
mod placenames;
// --- morphology/{grammaticalisation, analogy, moods, evidentials, pronouns}, character
mod grammar;
// --- soundchange/generate, lexicon/dialects (export-generate.mjs)
mod generate;
// --- lexicon/colonial (export-colonial.mjs)
mod colonial;
// --- contact, lexicon/{modern, faith, species}, text/places (export-contact.mjs)
mod contact;
// --- project (export-project.mjs: its own runner, project::run_file) ---
pub mod project;
// --- sign (js/engine/sign/*; export-signs.mjs) ---
mod sign;
// --- lexicon/slang, text/proto-texts (export-slang.mjs) ---
mod slang;
// --- text/proverbs, text/poetry (export-verse.mjs) ---
mod verse;
// --- contact/pidgin (export-pidgin.mjs) ---
mod pidgin;
// --- lexicon/{academy, court, calendar oldMonths}, text/{land-sayings, lessons} (export-living.mjs) ---
mod living;

pub const MODULES: &[&str] = &["rng", "features", "phonemes", "types", "script",
    // phonology + speech
    "phonotactics", "profile", "inventory", "romanise", "tidy", "stress", "synth", "unicode",
    // morphology/gender, syntax/parameters, text/{english, name-meanings, phrasebook, texts}
    "gender",
    "parameters",
    "english",
    "name-meanings",
    "phrasebook",
    "texts",
    // --- soundchange/rule, soundchange/catalogue, lexicon/*
    "etymology",
    "rule",
    "catalogue",
    "semantics",
    "swadesh",
    "wider",
    "relabel",
    "idioms",
    "therapy",
    "doublets",
    // --- morphology/{paradigm, articles, classifiers, erosion, type-measure}, syntax/drift, text/sentence
    "paradigm", "articles", "classifiers", "erosion", "type-measure", "drift", "sentence",
    "learned",
    // lexicon/{roots, compounds, derivation, environment, calendar, people}, morphology/incorporation
    "roots", "compounds", "derivation", "environment", "incorporation", "calendar", "people",
    // script/{adopt, write, adapt, use}
    "script-write",
    // --- soundchange/apply, export/lexurgy, lexicon/{names,register,toponyms,placenames}
    "apply",
    "lexurgy",
    "names",
    "register",
    "toponyms",
    "placenames",
    // lexicon/{naming, numbase, colour, replacement, colexify}, morphology/irregular (export-replacement.mjs)
    "naming", "numbase", "colour", "replacement", "colexify", "irregular",
    // export/formats (export-formats.mjs)
    "formats",
    // --- morphology/{grammaticalisation, analogy, moods, evidentials, pronouns}, character
    "grammaticalisation", "analogy", "moods", "evidentials", "pronouns", "character",
    // --- soundchange/generate, lexicon/dialects (export-generate.mjs)
    "generate",
    // --- lexicon/colonial (export-colonial.mjs)
    "colonial",
    // --- contact, lexicon/{modern, faith, species}, text/places (export-contact.mjs)
    "contact", "modern", "faith", "species", "places",
    // --- text/translate, text/readback over every living language (export-translate.mjs)
    "translate",
    // --- sign (js/engine/sign/*; export-signs.mjs)
    "sign",
    // --- lexicon/slang, text/proto-texts (export-slang.mjs)
    "slang", "proto-texts",
    // --- text/proverbs, text/poetry (export-verse.mjs)
    "proverbs", "poetry",
    // --- contact/pidgin (export-pidgin.mjs)
    "pidgin",
    // --- lexicon/{academy, court}, text/{land-sayings, lessons} (export-living.mjs)
    "living",
];

fn eval(module: &str, f: &str, args: &[Value], want: &Value) -> Result<Value, String> {
    match module {
        "types" => types::eval_case(f, want),
        "rng" => rng::eval(f, args),
        "features" => features::eval(f, args),
        "phonemes" => phonemes::eval(f, args),
        "script" => script::eval(f, args),
        // phonology + speech
        "phonotactics" => phonology::phonotactics(f, args),
        "profile" => phonology::profile(f, args),
        "inventory" => phonology::inventory(f, args),
        "romanise" => phonology::romanise(f, args),
        "tidy" => phonology::tidy(f, args),
        "stress" => phonology::stress(f, args),
        "synth" => phonology::synth(f, args),
        "unicode" => phonology::unicode(f, args),
        // morphology/gender, syntax/parameters, text/{english, name-meanings, phrasebook, texts}
        "gender" => gender::eval(f, args),
        "parameters" => parameters::eval(f, args),
        "english" => english::eval(f, args),
        "name-meanings" => name_meanings::eval(f, args),
        "phrasebook" => phrasebook::eval(f, args),
        "texts" => texts::eval(f, args),
        // --- soundchange/rule, soundchange/catalogue, lexicon/*
        "etymology" => etymology::eval(f, args),
        "rule" => rule::eval(f, args),
        "catalogue" => catalogue::eval(f, args),
        "semantics" => semantics::eval(f, args),
        "swadesh" => tables::swadesh(f, args),
        "wider" => tables::wider(f, args),
        "relabel" => tables::relabel(f, args),
        "idioms" => idioms::eval(f, args),
        "therapy" => therapy::eval(f, args),
        "doublets" => doublets::doublets(f, args),
        "learned" => doublets::learned(f, args),
        // lexicon/{roots, compounds, derivation, environment, calendar, people}, morphology/incorporation
        "roots" | "compounds" | "derivation" | "environment" | "incorporation" | "calendar" | "people" => lexicon::eval(module, f, args),
        // script/{adopt, write, adapt, use}
        "script-write" => script_write::eval(f, args),
        // lexicon/{naming, numbase, colour, replacement, colexify}, morphology/irregular
        "naming" | "numbase" | "colour" | "replacement" | "colexify" | "irregular" => lexrep::eval(module, f, args),
        // export/formats
        "formats" => lexrep::formats(f, args),
        // --- morphology/{paradigm, articles, classifiers, erosion, type-measure}, syntax/drift, text/sentence
        "paradigm" => morphology::paradigm(f, args),
        "articles" => morphology::articles(f, args),
        "classifiers" => morphology::classifiers(f, args),
        "erosion" => morphology::erosion(f, args),
        "type-measure" => morphology::type_measure(f, args),
        "drift" => morphology::drift(f, args),
        "sentence" => morphology::sentence(f, args),
        // --- soundchange/apply, export/lexurgy, lexicon/{names,register,toponyms,placenames}
        "apply" => apply::eval(f, args),
        "lexurgy" => lexurgy::eval(f, args),
        "names" => names::eval(f, args),
        "register" => register::eval(f, args),
        "toponyms" => toponyms::eval(f, args),
        "placenames" => placenames::eval(f, args),
        // --- morphology/{grammaticalisation, analogy, moods, evidentials, pronouns}, character
        "grammaticalisation" | "analogy" | "moods" | "evidentials" | "pronouns" | "character" => grammar::eval(module, f, args),
        // --- soundchange/generate, lexicon/dialects
        "generate" => generate::eval(f, args),
        // --- lexicon/colonial
        "colonial" => colonial::eval(f, args),
        // --- contact, lexicon/{modern, faith, species}, text/places
        "contact" | "modern" | "faith" | "species" | "places" => contact::eval(module, f, args),
        // --- text/translate, text/readback (export-translate.mjs)
        "translate" => translate::eval(f, args, want),
        // --- sign (js/engine/sign/*)
        "sign" => sign::eval(f, args),
        // --- lexicon/slang, text/proto-texts
        "slang" => slang::slang(f, args),
        "proto-texts" => slang::proto_texts(f, args),
        // --- text/proverbs, text/poetry
        "proverbs" | "poetry" => verse::eval(module, f, args),
        // --- lexicon/{academy, court}, text/{land-sayings, lessons}
        "living" => living::eval(f, args),
        // --- contact/pidgin
        "pidgin" => pidgin::eval(f, args),
        _ => panic!("unknown parity module {:?} (have {:?})", module, MODULES),
    }
}

/// Where two JSON values first differ: a path like `$.cases[3].out.f.height` and both sides there.
pub fn first_diff(a: &Value, b: &Value, path: &str) -> Option<(String, String, String)> {
    let show = |v: &Value| { let s = stringify(v); if s.len() > 160 { format!("{}…", &s[..s.char_indices().nth(160).map_or(s.len(), |x| x.0)]) } else { s } };
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => {
            let kx: Vec<&String> = x.keys().collect();
            let ky: Vec<&String> = y.keys().collect();
            for k in &kx {
                match y.get(*k) {
                    None => return Some((format!("{}.{}", path, k), show(&x[*k]), "(missing)".into())),
                    Some(v) => if let Some(d) = first_diff(&x[*k], v, &format!("{}.{}", path, k)) { return Some(d); },
                }
            }
            for k in &ky { if !x.contains_key(*k) { return Some((format!("{}.{}", path, k), "(missing)".into(), show(&y[*k]))); } }
            if kx != ky { return Some((format!("{} (key order)", path), format!("{:?}", kx), format!("{:?}", ky))); }
            None
        }
        (Value::Array(x), Value::Array(y)) => {
            for i in 0..x.len().min(y.len()) {
                if let Some(d) = first_diff(&x[i], &y[i], &format!("{}[{}]", path, i)) { return Some(d); }
            }
            if x.len() != y.len() { return Some((format!("{}.length", path), x.len().to_string(), y.len().to_string())); }
            None
        }
        _ => { let (s, t) = (stringify(a), stringify(b)); if s != t { Some((path.to_string(), s, t)) } else { None } }
    }
}

/// Run one export file; print a summary and the first differences. True when every case matches.
pub fn run_file(module: &str, file: &str, all: bool) -> bool {
    let text = std::fs::read_to_string(file).unwrap_or_else(|e| panic!("{}: {}", file, e));
    let doc: Value = serde_json::from_str(&text).expect("export is JSON");
    if let Some(m) = doc.get("module").and_then(|m| m.as_str()) { assert_eq!(m, module, "{} is an export of {}", file, m); }
    let cases = doc["cases"].as_array().expect("cases");
    // --- a phoneme table (export-morphology.mjs): args decoded, the Rust output encoded as the JS's was ---
    let table = PhTable::of(&doc);
    let (mut bad, mut shown) = (0usize, 0usize);
    let mut by_fn: indexmap::IndexMap<String, (usize, usize)> = Default::default();
    for (i, c) in cases.iter().enumerate() {
        let f = c["fn"].as_str().expect("fn");
        let args = c["args"].as_array().cloned().unwrap_or_default();
        let args: Vec<Value> = match &table { Some(t) => args.iter().map(|a| t.decode(a)).collect(), None => args };
        let got = match std::panic::catch_unwind(|| eval(module, f, &args, &c["out"])) {
            Ok(Ok(v)) => v,
            Ok(Err(msg)) => json!({ "$throw": msg }),
            Err(p) => json!({ "$panic": p.downcast_ref::<String>().cloned().or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default() }),
        };
        let got = match &table { Some(t) => t.encode(&got), None => got };
        let want = &c["out"];
        let e = by_fn.entry(f.to_string()).or_default();
        e.0 += 1;
        if stringify(want) != stringify(&got) {
            bad += 1;
            e.1 += 1;
            if all || shown < 5 {
                shown += 1;
                let (p, js, rs) = first_diff(want, &got, &format!("cases[{}].out", i)).unwrap_or_else(|| ("(text only)".into(), stringify(want), stringify(&got)));
                println!("DIFF {} {}({})\n  at {}\n  js:   {}\n  rust: {}", module, f, crate::js::stringify(&Value::Array(args.clone())).chars().take(200).collect::<String>(), p, js, rs);
            }
        }
    }
    for (f, (n, b)) in &by_fn { println!("  {:<28} {:>7} cases {:>6} differ", f, n, b); }
    println!("{}: {} cases, {} differ", module, cases.len(), bad);
    bad == 0
}

// --- a phoneme table (export-morphology.mjs) --------------------------------------------------------------------

/// A module file's `phonemes`: each phoneme once, `{"$ph": i}` in its place in the cases.
struct PhTable { list: Vec<Value>, index: std::collections::HashMap<String, usize> }
impl PhTable {
    fn of(doc: &Value) -> Option<PhTable> {
        let list = doc.get("phonemes")?.as_array()?.clone();
        let index = list.iter().enumerate().map(|(i, p)| (stringify(p), i)).collect();
        Some(PhTable { list, index })
    }
    fn decode(&self, v: &Value) -> Value {
        match v {
            Value::Array(a) => Value::Array(a.iter().map(|x| self.decode(x)).collect()),
            Value::Object(o) => {
                if o.len() == 1 { if let Some(i) = o.get("$ph").and_then(|i| i.as_u64()) { return self.list[i as usize].clone(); } }
                Value::Object(o.iter().map(|(k, x)| (k.clone(), self.decode(x))).collect())
            }
            _ => v.clone(),
        }
    }
    fn encode(&self, v: &Value) -> Value {
        match v {
            Value::Array(a) => Value::Array(a.iter().map(|x| self.encode(x)).collect()),
            Value::Object(o) => {
                let is_ph = o.get("ipa").is_some_and(|x| x.is_string()) && matches!(o.get("type").and_then(|t| t.as_str()), Some("C" | "V"))
                    && o.get("f").is_some_and(|f| f.is_object());
                if is_ph { if let Some(i) = self.index.get(&stringify(v)) { return json!({ "$ph": i }); } }
                Value::Object(o.iter().map(|(k, x)| (k.clone(), self.encode(x))).collect())
            }
            _ => v.clone(),
        }
    }
}
