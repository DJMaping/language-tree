//! js/engine/syntax/parameters.js: word order and the features that travel with it (Greenberg, Dryer). The proto's
//! syntax is drawn ~80% coherent, scored against the head-direction expectations, and described for the panel.
use crate::js::{num_to_string, str_to_num, to_fixed};
use crate::jsmath;
use crate::rng::Rng;
use crate::types::{Rest, Syntax};
use serde_json::Value;

/// A basic constituent order: `{weight, label, headFinal, note}`.
#[derive(Clone, Copy, Debug)]
pub struct BasicOrder { pub weight: f64, pub label: &'static str, pub head_final: bool, pub note: &'static str }

/// BASIC_ORDERS (WALS 81), in its key order.
pub const BASIC_ORDERS: &[(&str, BasicOrder)] = &[
    ("SOV", BasicOrder { weight: 0.410, label: "SOV", head_final: true, note: "The commonest order on Earth: Japanese, Turkish, Hindi, Korean, Quechua, Basque, Latin." }),
    ("SVO", BasicOrder { weight: 0.353, label: "SVO", head_final: false, note: "English, Mandarin, Swahili, Indonesian, Russian, and most of Romance." }),
    ("VSO", BasicOrder { weight: 0.069, label: "VSO", head_final: false, note: "Irish, Welsh, Classical Arabic, Tagalog, Māori." }),
    ("VOS", BasicOrder { weight: 0.019, label: "VOS", head_final: false, note: "Malagasy, Fijian, and a scatter of Austronesian." }),
    ("OVS", BasicOrder { weight: 0.008, label: "OVS", head_final: true, note: "Hixkaryana and a handful of Amazonian languages. Genuinely rare." }),
    ("OSV", BasicOrder { weight: 0.003, label: "OSV", head_final: true, note: "Warao, Nadëb. The rarest order there is, and disputed at that." }),
];

/// `BASIC_ORDERS[order]`
pub fn basic_order(order: &str) -> Option<&'static BasicOrder> { BASIC_ORDERS.iter().find(|(k, _)| *k == order).map(|(_, o)| o) }

/// A correlating parameter: `{ov, vo, strength, p?: {ov, vo}, mixed?, label, note}`.
#[derive(Clone, Copy, Debug)]
pub struct Correlate {
    pub ov: &'static str,
    pub vo: &'static str,
    pub strength: f64,
    /// `p: {ov, vo}`
    pub p: Option<(f64, f64)>,
    pub mixed: Option<f64>,
    pub label: &'static str,
    pub note: &'static str,
}

/// CORRELATES, in its key order.
pub const CORRELATES: &[(&str, Correlate)] = &[
    ("adposition", Correlate {
        ov: "postposition", vo: "preposition", strength: 0.94, p: Some((0.97, 0.92)), mixed: Some(0.05),
        label: "adpositions",
        note: "The strongest correlate there is. Japanese and Turkish are postpositional, English and Thai prepositional. Persian is the well-known exception.",
    }),
    ("genitive", Correlate {
        ov: "GenN", vo: "NGen", strength: 0.80, p: Some((0.9, 0.68)), mixed: Some(0.08),
        label: "possessor and noun",
        note: "Turkish \"adam-ın ev-i\" (man-GEN house-his) against French \"la maison de l'homme\".",
    }),
    ("relative", Correlate {
        ov: "RelN", vo: "NRel", strength: 0.78, p: Some((0.54, 0.99)), mixed: Some(0.1),
        label: "relative clause and noun",
        note: "Japanese puts the clause first; English puts it second. Mandarin is SVO and puts it first, which is the standard counterexample.",
    }),
    ("complementiser", Correlate {
        ov: "final", vo: "initial", strength: 0.88, p: None, mixed: None,
        label: "complementiser",
        note: "Japanese \"to\" and Korean \"-ko\" close the clause; English \"that\" and Arabic \"anna\" open it.",
    }),
    ("auxiliary", Correlate {
        ov: "VAux", vo: "AuxV", strength: 0.85, p: None, mixed: None,
        label: "auxiliary and verb",
        note: "Auxiliaries pattern with the verb they govern, which is why they end up as suffixes in head-final languages and as particles in head-initial ones.",
    }),
    ("comparative", Correlate {
        ov: "standard-marker-adjective", vo: "adjective-marker-standard", strength: 0.76, p: None, mixed: None,
        label: "comparative",
        note: "Japanese \"Tokyo yori ookii\" (Tokyo than big) against English \"bigger than Tokyo\".",
    }),
    ("question", Correlate {
        ov: "final", vo: "initial", strength: 0.70, p: None, mixed: None,
        label: "question particle",
        note: "Japanese \"ka\" and Mandarin \"ma\" close the sentence; polar question markers in head-initial languages tend to open it.",
    }),
    ("manner", Correlate {
        ov: "AdvV", vo: "VAdv", strength: 0.66, p: None, mixed: None,
        label: "manner adverb and verb",
        note: "A weaker correlate, and one that varies inside families.",
    }),
    ("adjective", Correlate {
        ov: "AdjN", vo: "NAdj", strength: 0.35, p: Some((0.39, 0.8)), mixed: Some(0.08),
        label: "adjective and noun",
        note: "Deliberately weak. Greenberg's Universal 17 claimed a strong correlation and Dryer's larger sample did not find one — English is VO with AdjN, as are Mandarin, Russian and German.",
    }),
];

/// `CORRELATES[key]`
pub fn correlate(key: &str) -> Option<&'static Correlate> { CORRELATES.iter().find(|(k, _)| *k == key).map(|(_, c)| c) }

/// `harmonicP(spec, headFinal)`: how likely the harmonic value is, given the order.
pub fn harmonic_p(spec: &Correlate, head_final: bool) -> f64 {
    match spec.p { Some((ov, vo)) => if head_final { ov } else { vo }, None => spec.strength }
}

/// `syntax[key]` where it is a string: the parameters by name, anything else from the rest (`adpositionWas`).
pub fn param<'a>(syntax: &'a Syntax, key: &str) -> Option<&'a str> {
    Some(match key {
        "order" => &syntax.order,
        "freedom" => &syntax.freedom,
        "negation" => &syntax.negation,
        "polar" => &syntax.polar,
        "adposition" => &syntax.adposition,
        "genitive" => &syntax.genitive,
        "relative" => &syntax.relative,
        "complementiser" => &syntax.complementiser,
        "auxiliary" => &syntax.auxiliary,
        "comparative" => &syntax.comparative,
        "question" => &syntax.question,
        "manner" => &syntax.manner,
        "adjective" => &syntax.adjective,
        "numeral" => &syntax.numeral,
        "demonstrative" => &syntax.demonstrative,
        _ => return syntax.rest.get(key).and_then(|v| v.as_str()),
    })
}

/// `orderOf(syntax, key)`: a correlate's order as a sentence says it; while it is 'mixed', the older order
/// (`<key>Was`, else the head-initial one).
pub fn order_of(syntax: Option<&Syntax>, key: &str) -> Option<String> {
    let s = syntax?;
    let v = param(s, key);
    if v == Some("mixed") {
        return param(s, &format!("{}Was", key)).map(|x| x.to_string()).or_else(|| correlate(key).map(|c| c.vo.to_string()));
    }
    v.map(|x| x.to_string())
}

/// A degree of freedom: `{label, note}`.
#[derive(Clone, Copy, Debug)]
pub struct Freedom { pub label: &'static str, pub note: &'static str }

/// FREEDOM, in its key order.
pub const FREEDOM: &[(&str, Freedom)] = &[
    ("free", Freedom { label: "free", note: "Constituents may be permuted for emphasis; case marking carries the grammatical relations. Latin, Russian, Warlpiri." }),
    ("flexible", Freedom { label: "flexible", note: "A clear dominant order with common alternatives, usually pragmatically conditioned. German, Modern Greek." }),
    ("rigid", Freedom { label: "rigid", note: "Order carries the grammatical relations and is not freely permuted. English, Mandarin." }),
];

fn freedom_label(f: &str) -> Option<&'static str> { FREEDOM.iter().find(|(k, _)| *k == f).map(|(_, x)| x.label) }

const FREEDOM_SCALE: [&str; 3] = ["free", "flexible", "rigid"];

/// A negation or polar-question strategy: `{label, weight: [verb-medial or -initial, verb-final], note}`.
#[derive(Clone, Copy, Debug)]
pub struct Strategy { pub label: &'static str, pub weight: [f64; 2], pub note: &'static str }

/// AFFIXAL: the strategies that need an inflecting verb.
pub const AFFIXAL: &[&str] = &["prefix", "suffix", "verb-suffix", "aux"];

/// NEGATION (WALS 112A, 143A), in its key order.
pub const NEGATION: &[(&str, Strategy)] = &[
    ("before", Strategy { label: "a particle before the verb", weight: [0.5, 0.36], note: "English \"not\", Spanish \"no\", Mandarin 不 bù." }),
    ("after", Strategy { label: "a particle after the verb", weight: [0.12, 0.14], note: "German \"nicht\" in main clauses, colloquial French \"pas\"." }),
    ("prefix", Strategy { label: "a prefix on the verb", weight: [0.18, 0.08], note: "Swahili ha-, Czech ne-." }),
    ("suffix", Strategy { label: "a suffix on the verb", weight: [0.1, 0.36], note: "Turkish -me-, Japanese -nai." }),
    ("double", Strategy { label: "two words around the verb", weight: [0.1, 0.06], note: "French \"ne ... pas\", Afrikaans \"nie ... nie\"." }),
    ("aux", Strategy { label: "a negative verb that takes the endings", weight: [0.03, 0.06], note: "Finnish en tule, et tule, ei tule \"I, you, he do not come\"." }),
];

/// QUESTION (WALS 116A, 92A), in its key order.
pub const QUESTION: &[(&str, Strategy)] = &[
    ("particle-final", Strategy { label: "a particle at the end", weight: [0.26, 0.52], note: "Japanese ka, Mandarin ma, Hindi kya at the start or end." }),
    ("particle-initial", Strategy { label: "a particle at the start", weight: [0.22, 0.04], note: "Polish czy, Arabic hal, Yiddish tsi." }),
    ("particle-second", Strategy { label: "a particle after the first word", weight: [0.07, 0.04], note: "Russian li, Finnish -ko, Latin -ne." }),
    ("verb-suffix", Strategy { label: "an ending on the verb", weight: [0.13, 0.22], note: "Turkish mı, Greenlandic -va." }),
    ("intonation", Strategy { label: "rising intonation only", weight: [0.15, 0.12], note: "Italian, Portuguese, Spanish (spoken)." }),
    ("inversion", Strategy { label: "verb first", weight: [0.06, 0.01], note: "English \"is he?\", German \"kommt er?\"." }),
];

fn strategy(table: &'static [(&'static str, Strategy)], k: &str) -> Option<&'static Strategy> { table.iter().find(|(x, _)| *x == k).map(|(_, s)| s) }

/// `NEGATION[k]`
pub fn negation(k: &str) -> Option<&'static Strategy> { strategy(NEGATION, k) }
/// `QUESTION[k]`
pub fn question(k: &str) -> Option<&'static Strategy> { strategy(QUESTION, k) }

/// PRAGMATIC_ALTERNATIVES: the orders a language with this basic order plausibly permutes into.
pub const PRAGMATIC_ALTERNATIVES: &[(&str, &[&str])] = &[
    ("SOV", &["SVO"]),
    ("SVO", &["SOV", "VSO"]),
    ("VSO", &["SVO", "VOS"]),
    ("VOS", &["VSO", "SVO"]),
    ("OVS", &["SVO", "OSV"]),
    ("OSV", &["SOV", "SVO"]),
];

/// `generateSyntax(rng, {morphologyCases, config})`: the root stage's syntax. `config` is the family config as JSON
/// (`config.syntax` declares parameters; `config.morphology.type` 'isolating' rules out the affixal strategies).
/// Panics as the JS throws where a declared order is not a basic order.
pub fn generate_syntax(rng: &mut Rng, morphology_cases: f64, config: &Value) -> Syntax {
    let declared = config.get("syntax").filter(|d| crate::types::truthy(Some(d)));
    // `declared[key]`, where truthy (a string)
    let decl = |k: &str| -> Option<String> {
        declared.and_then(|d| d.get(k)).filter(|v| crate::types::truthy(Some(v))).map(|v| match v { Value::String(s) => s.clone(), other => crate::js::JsStr::js_str(other) })
    };

    let order = decl("order").unwrap_or_else(|| {
        let i = rng.pick_weighted_index(BASIC_ORDERS.len(), |i| BASIC_ORDERS[i].1.weight).unwrap();
        BASIC_ORDERS[i].0.to_string()
    });
    let head_final = basic_order(&order).unwrap_or_else(|| panic!("Cannot read properties of undefined (reading 'headFinal')")).head_final;

    let mut params: Vec<String> = Vec::with_capacity(CORRELATES.len());
    for (key, spec) in CORRELATES {
        if let Some(d) = decl(key) { params.push(d); continue; }
        let expected = if head_final { spec.ov } else { spec.vo };
        let other = if head_final { spec.vo } else { spec.ov };
        params.push(if rng.bool(harmonic_p(spec, head_final)) { expected } else { other }.to_string());
    }

    let freedom = decl("freedom").unwrap_or_else(|| {
        let f = if morphology_cases >= 4.0 { if rng.bool(0.75) { "free" } else { "flexible" } }
            else if morphology_cases >= 2.0 { if rng.bool(0.55) { "flexible" } else { "free" } }
            else if rng.bool(0.7) { "rigid" } else { "flexible" };
        f.to_string()
    });

    let dominant = if freedom == "free" { !rng.bool(0.5) } else { true };

    // an isolating language has no affixes to mark either with (Mandarin 不, 吗)
    let isolating = config.get("morphology").and_then(|m| m.get("type")).and_then(|t| t.as_str()) == Some("isolating");
    let hf = if head_final { 1 } else { 0 };
    // drawn even when declared, so declaring it moves no later draw
    let drawn_negation = {
        let keys: Vec<&(&str, Strategy)> = NEGATION.iter().filter(|(k, _)| !isolating || !AFFIXAL.contains(k)).collect();
        keys[rng.pick_weighted_index(keys.len(), |i| keys[i].1.weight[hf]).unwrap()].0.to_string()
    };
    let negation = decl("negation").unwrap_or(drawn_negation);
    let polar = decl("polar").unwrap_or_else(|| {
        let keys: Vec<&(&str, Strategy)> = QUESTION.iter().filter(|(k, _)| !isolating || !AFFIXAL.contains(k)).collect();
        keys[rng.pick_weighted_index(keys.len(), |i| keys[i].1.weight[hf]).unwrap()].0.to_string()
    });

    let adj_first = params[8] == "AdjN";
    let numeral = decl("numeral").unwrap_or_else(|| if rng.bool(if adj_first { 0.88 } else { 0.2 }) { "NumN" } else { "NNum" }.to_string());
    let demonstrative = decl("demonstrative").unwrap_or_else(|| if rng.bool(if adj_first { 0.9 } else { 0.3 }) { "DemN" } else { "NDem" }.to_string());

    let mut rest = Rest::new();
    rest.insert("changes".into(), Value::Array(vec![]));
    let mut p = params.into_iter();
    let mut next = || p.next().unwrap();
    Syntax {
        order, head_final, freedom, dominant, negation, polar,
        adposition: next(), genitive: next(), relative: next(), complementiser: next(), auxiliary: next(), comparative: next(),
        question: next(), manner: next(), adjective: next(),
        numeral, demonstrative, rest,
    }
}

/// A parameter against the head-direction expectation: `{parameter, has, expected, strength, label, note}`.
#[derive(Clone, Debug, PartialEq)]
pub struct Misaligned {
    pub parameter: &'static str,
    pub has: Option<String>,
    pub expected: &'static str,
    pub strength: f64,
    pub label: &'static str,
    pub note: &'static str,
}

/// What `coherence` returns: `{score, aligned, misaligned}`.
#[derive(Clone, Debug, PartialEq)]
pub struct Coherence { pub score: Option<f64>, pub aligned: Vec<&'static str>, pub misaligned: Vec<Misaligned> }

/// `coherence(syntax)`: a syntax scored against the Greenbergian expectations (reported, never enforced).
pub fn coherence(syntax: Option<&Syntax>) -> Coherence {
    let Some(syntax) = syntax else { return Coherence { score: None, aligned: vec![], misaligned: vec![] } };
    let head_final = syntax.head_final;
    let mut aligned = vec![];
    let mut misaligned = vec![];
    let (mut weighted, mut total) = (0.0f64, 0.0f64);
    for (key, spec) in CORRELATES {
        let expected = if head_final { spec.ov } else { spec.vo };
        total += spec.strength;
        let has = param(syntax, key);
        if has == Some(expected) { aligned.push(*key); weighted += spec.strength; }
        else if has == Some("mixed") { weighted += spec.strength / 2.0; }
        else {
            misaligned.push(Misaligned { parameter: key, has: has.map(|s| s.to_string()), expected, strength: spec.strength, label: spec.label, note: spec.note });
        }
    }
    // Most-correlated first: the parameter under the most pressure to move.
    misaligned.sort_by(|a, b| crate::js::ord(b.strength - a.strength));
    Coherence {
        score: if total != 0.0 { Some(str_to_num(&to_fixed(weighted / total, 3))) } else { None },
        aligned,
        misaligned,
    }
}

/// `stiffen(freedom, steps)`: one step (or `steps`) along free → flexible → rigid, clamped. None where the JS gives
/// undefined (a fractional step).
pub fn stiffen(freedom: &str, steps: f64) -> Option<String> {
    let Some(i) = FREEDOM_SCALE.iter().position(|f| *f == freedom) else { return Some(freedom.to_string()) };
    let j = jsmath::max(0.0, jsmath::min(FREEDOM_SCALE.len() as f64 - 1.0, i as f64 + steps));
    if j.fract() != 0.0 || j.is_nan() { return None; }
    Some(FREEDOM_SCALE[j as usize].to_string())
}

/// `${x}` of a parameter that may be missing.
fn show(x: Option<&str>) -> String { x.map_or_else(|| "undefined".to_string(), |s| s.to_string()) }

/// `describeSyntax(syntax)`: the summary for the panel and the CLI.
pub fn describe_syntax(syntax: Option<&Syntax>) -> String {
    let Some(syntax) = syntax else { return "(no syntax)".into() };
    let o = basic_order(&syntax.order);
    let c = coherence(Some(syntax));
    let fr = freedom_label(&syntax.freedom).filter(|l| !l.is_empty()).map_or_else(|| syntax.freedom.clone(), |l| l.to_string());
    let mut bits = if !syntax.dominant {
        vec![format!("no dominant order ({} commonest)", syntax.order), format!("{} order", fr)]
    } else {
        vec![syntax.order.clone(), format!("{} order", fr)]
    };
    bits.push(if syntax.adposition == "mixed" { "adpositions before and after" } else if syntax.adposition == "postposition" { "postpositions" } else { "prepositions" }.into());
    bits.push(if syntax.genitive == "mixed" { "possessor before or after noun" } else if syntax.genitive == "GenN" { "possessor before noun" } else { "possessor after noun" }.into());
    bits.push(if syntax.relative == "mixed" { "relative clauses before or after the noun" } else if syntax.relative == "RelN" { "prenominal relative clauses" } else { "postnominal relative clauses" }.into());
    if let Some(n) = negation(&syntax.negation) { bits.push(format!("negation by {}", n.label)); }
    if let Some(q) = question(&syntax.polar) { bits.push(format!("yes-no questions by {}", q.label)); }
    if !syntax.numeral.is_empty() { bits.push(if syntax.numeral == "NNum" { "numerals after the noun" } else { "numerals before the noun" }.into()); }
    if !syntax.demonstrative.is_empty() { bits.push(if syntax.demonstrative == "NDem" { "\"this\" after the noun" } else { "\"this\" before the noun" }.into()); }
    let tail = match c.score {
        Some(s) => format!("  — {}% head-{} consistency", num_to_string(jsmath::round(s * 100.0)), if syntax.head_final { "final" } else { "initial" }),
        None => String::new(),
    };
    format!("{}{}{}", bits.join(", "), tail, o.map_or_else(String::new, |o| format!("\n   {}", o.note)))
}

/// `s.padEnd(n)` in UTF-16 units.
fn pad_end(s: &str, n: usize) -> String {
    let l = crate::js::len16(s);
    if l >= n { s.to_string() } else { format!("{}{}", s, " ".repeat(n - l)) }
}

/// `formatSyntax(syntax)`: the full table for the grammar sketch.
pub fn format_syntax(syntax: Option<&Syntax>) -> String {
    let Some(syntax) = syntax else { return "(no syntax)".into() };
    let c = coherence(Some(syntax));
    let fr = freedom_label(&syntax.freedom).filter(|l| !l.is_empty()).map_or_else(|| syntax.freedom.clone(), |l| l.to_string());
    let mut l = vec![if !syntax.dominant {
        format!("Basic order: none dominant, {} commonest   ({})", syntax.order, fr)
    } else {
        format!("Basic order: {}   ({})", syntax.order, fr)
    }];
    for (key, spec) in CORRELATES {
        let expected = if syntax.head_final { spec.ov } else { spec.vo };
        let has = param(syntax, key);
        let mark = if has == Some(expected) { ' ' } else { '*' };
        l.push(format!("  {} {} {}", mark, pad_end(spec.label, 26), show(has)));
    }
    if let Some(n) = negation(&syntax.negation) { l.push(format!("    Negation                   {}", n.label)); }
    if let Some(q) = question(&syntax.polar) { l.push(format!("    Yes-no questions           {}", q.label)); }
    if !syntax.numeral.is_empty() { l.push(format!("    Numeral and noun           {}", syntax.numeral)); }
    if !syntax.demonstrative.is_empty() { l.push(format!("    Demonstrative and noun     {}", syntax.demonstrative)); }
    if !c.misaligned.is_empty() {
        l.push(String::new());
        let n = c.misaligned.len();
        l.push(format!("* {} parameter{} against the head-direction expectation — normal, and the first to realign.", n, if n == 1 { "" } else { "s" }));
    }
    l.join("\n")
}
