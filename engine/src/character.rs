//! js/engine/character.js: a family's character (sounds, word shape, morphology, word order) inferred from the
//! evidence, by correlations that hold across Earth's languages and a seed for what the evidence cannot decide. A
//! declared value (lang-config) always wins.
//!
//! The profile, the declared settings and the result are JSON objects, as the JS reads and spreads them.
use crate::js::{num_to_string, to_fixed, JsStr};
use crate::jsmath;
use crate::morphology::articles::draw_article_spec;
use crate::morphology::classifiers::draw_classifier_spec;
use crate::morphology::evidentials::draw_evidential_spec;
use crate::morphology::gender::{gender_system, gender_values, GENDER_RATES};
use crate::morphology::grammaticalisation::get;
use crate::morphology::moods::draw_mood_spec;
use crate::morphology::pronouns::draw_pronoun_spec;
use crate::rng::Rng;
use crate::types::truthy;
use serde_json::{json, Map, Value};

type W = &'static [(&'static str, f64)];
fn order_by_morphology(t: &str) -> Option<W> {
    Some(match t {
        "isolating" => &[("SVO", 0.72), ("SOV", 0.16), ("VSO", 0.1), ("VOS", 0.02)],
        "agglutinative" => &[("SOV", 0.68), ("SVO", 0.2), ("VSO", 0.08), ("VOS", 0.04)],
        "fusional" => &[("SVO", 0.45), ("SOV", 0.4), ("VSO", 0.13), ("VOS", 0.02)],
        "polysynthetic" => &[("SOV", 0.5), ("VSO", 0.25), ("SVO", 0.15), ("VOS", 0.1)],
        _ => return None,
    })
}
fn head_final(order: &str) -> bool { matches!(order, "SOV" | "OSV" | "OVS") }

/// CASE_RATES: how many cases, by type, at the proto stage.
pub const CASE_RATES: &[(&str, W)] = &[
    ("agglutinative", &[("0", 0.32), ("2", 0.06), ("3", 0.05), ("4", 0.06), ("5", 0.08), ("6", 0.10), ("7", 0.08), ("8", 0.08), ("9", 0.06), ("10", 0.05), ("12", 0.04), ("14", 0.02)]),
    ("fusional", &[("0", 0.28), ("2", 0.10), ("3", 0.10), ("4", 0.12), ("5", 0.10), ("6", 0.14), ("7", 0.10), ("8", 0.04), ("9", 0.02)]),
    ("polysynthetic", &[("0", 0.45), ("2", 0.08), ("3", 0.08), ("4", 0.08), ("5", 0.07), ("6", 0.08), ("7", 0.06), ("8", 0.05), ("9", 0.03), ("10", 0.02)]),
];
fn case_rates(t: &str) -> Option<W> { CASE_RATES.iter().find(|(k, _)| *k == t).map(|(_, w)| *w) }
/// EXTRA_CASES: the cases beyond the core two, in the order languages tend to add them.
pub const EXTRA_CASES: [&str; 16] = ["GEN", "DAT", "LOC", "ABL", "INS", "COM", "ALL", "ELA", "ILL", "ESS", "PRT", "TRA", "VOC", "ADE", "ABE", "SUP"];

fn gender_rates(t: &str) -> Option<W> { GENDER_RATES.iter().find(|(k, _)| *k == t).map(|(_, w)| *w) }
fn pick(rng: &mut Rng, w: W) -> &'static str { rng.pick_weighted(w, |k| k.1).unwrap().0 }
fn an(t: &str) -> &'static str { if t == "agglutinative" { "n" } else { "" } }
fn tn(v: Option<&Value>) -> Option<&Value> { v.filter(|x| truthy(Some(x))) }
fn nn(v: Option<&Value>) -> Option<&Value> { v.filter(|x| !x.is_null()) }
fn includes(v: Option<&Value>, s: &str) -> bool { v.and_then(|v| v.as_array()).is_some_and(|a| a.iter().any(|x| x.as_str() == Some(s))) }

/// `inferCharacter(profile, rng, declared)`.
pub fn infer_character(profile: Option<&Value>, rng: &mut Rng, declared: &Value) -> Value {
    let syl = match get(profile, "meanSyllablesPerWord").and_then(|v| v.as_f64()) { Some(x) if x != 0.0 && !x.is_nan() => x, _ => 2.0 };
    let dm = declared.get("morphology");
    let mut reasons = Map::new();
    let set_r = |reasons: &mut Map<String, Value>, k: &str, v: String| { reasons.insert(k.into(), json!(v)); };

    let kind: String;
    if let Some(t) = tn(get(dm, "type")) { kind = t.js_str(); set_r(&mut reasons, "morphology", "set in lang-config".into()); }
    else if syl <= 1.6 { kind = "isolating".into(); set_r(&mut reasons, "morphology", format!("the evidence averages {} syllables a word: no room for affixes", to_fixed(syl, 2))); }
    else if syl >= 2.8 {
        kind = if syl >= 3.0 && rng.bool(0.4) { "polysynthetic".into() } else { "agglutinative".into() };
        set_r(&mut reasons, "morphology", if kind == "polysynthetic" {
            format!("the evidence averages {} syllables a word, long enough for whole clauses in a word; the seed chose polysynthesis", to_fixed(syl, 2))
        } else { format!("the evidence averages {} syllables a word: long words built of stacked affixes", to_fixed(syl, 2)) });
    } else {
        kind = if rng.bool(0.3) { "fusional".into() } else { "agglutinative".into() };
        set_r(&mut reasons, "morphology", format!("{} syllables a word fits fusion or agglutination; the seed chose {}", to_fixed(syl, 2), kind));
    }
    let k = kind.as_str();

    let order: String;
    if let Some(o) = tn(get(declared.get("syntax"), "order")) { order = o.js_str(); set_r(&mut reasons, "order", "set in lang-config".into()); }
    else {
        let w = order_by_morphology(k).unwrap_or_else(|| order_by_morphology("fusional").unwrap());
        order = pick(rng, w).into();
        let list: Vec<String> = w.iter().map(|(o, v)| format!("{} {}%", o, num_to_string(jsmath::round(v * 100.0)))).collect();
        set_r(&mut reasons, "order", format!("drawn with the bias {} languages show on Earth ({})", k, list.join(", ")));
    }
    let hf = head_final(&order);

    let alignment: Value;
    if let Some(a) = tn(get(dm, "alignment")) { alignment = a.clone(); set_r(&mut reasons, "alignment", "set in lang-config".into()); }
    else {
        let erg = rng.bool(if hf { 0.48 } else { 0.2 });
        alignment = json!(if erg { "erg-abs" } else { "nom-acc" });
        set_r(&mut reasons, "alignment", format!("{}, drawn at Earth's rate for a {} language", if erg { "ergative" } else { "accusative" }, if hf { "verb-final" } else { "verb-medial" }));
    }

    let dl = tn(declared.get("laryngeal"));
    let laryngeal = dl.cloned().unwrap_or_else(|| json!("asIs"));
    set_r(&mut reasons, "laryngeal", if dl.is_some() { "set in lang-config".into() } else { "the consonants the evidence shows, at face value".into() });

    let vowel_count: Value;
    if let Some(v) = nn(declared.get("vowelCount")) { vowel_count = v.clone(); set_r(&mut reasons, "vowels", "set in lang-config".into()); }
    else {
        let mined = get(profile, "vowels").and_then(|v| v.as_array()).map_or(0, |a| a.iter().filter(|v| !v.get("ipa").map_or("undefined".to_string(), |x| x.js_str()).contains('\u{2d0}')).count());
        if mined > 5 { vowel_count = json!(jsmath::min(7.0, mined as f64)); set_r(&mut reasons, "vowels", format!("{} vowel qualities in the evidence", mined)); }
        else {
            const VW: W = &[("3", 0.08), ("4", 0.08), ("5", 0.35), ("6", 0.16), ("7", 0.33)];
            let n: f64 = pick(rng, VW).parse().unwrap();
            vowel_count = json!(n);
            set_r(&mut reasons, "vowels", format!("the spelling shows only five vowel letters, so {} was drawn at Earth's rates", num_to_string(n)));
        }
    }

    let cases: Value;
    if let Some(c) = tn(nn(get(dm, "cases"))) { cases = c.clone(); set_r(&mut reasons, "cases", "set in lang-config".into()); }
    else if k == "isolating" { cases = json!([]); set_r(&mut reasons, "cases", "none: an isolating language marks nothing on the noun".into()); }
    else {
        let w = case_rates(k).unwrap_or_else(|| case_rates("agglutinative").unwrap());
        let n: f64 = pick(rng, w).parse().unwrap();
        let mut c: Vec<&str> = vec![];
        if n != 0.0 { c.push("NOM"); c.push("ACC"); c.extend(EXTRA_CASES.iter().take(jsmath::max(0.0, n - 2.0) as usize)); }
        cases = json!(c);
        set_r(&mut reasons, "cases", if n != 0.0 { format!("{} cases, drawn at Earth's rates for a{} {} language", num_to_string(n), an(k), k) }
            else { format!("no case marking, as about half of Earth's languages (drawn at Earth's rates for a{} {} language)", an(k), k) });
    }

    let suffix_share = if hf { 0.9 } else if order == "SVO" { 0.65 } else { 0.45 };
    let mut affixes = format!("{}% suffixes, as {} languages lean", num_to_string(jsmath::round(suffix_share * 100.0)), if hf { "verb-final" } else { "verb-medial and verb-initial" });
    set_r(&mut reasons, "affixes", affixes.clone());

    let mut gender: Value = nn(get(dm, "gender")).cloned().unwrap_or(Value::Null);
    let mut gender_count: Value = nn(get(dm, "genderCount")).cloned().unwrap_or(Value::Null);
    if truthy(Some(&gender)) { set_r(&mut reasons, "gender", "set in lang-config".into()); }
    else {
        let w = gender_rates(k).unwrap_or_else(|| gender_rates("agglutinative").unwrap());
        let g = pick(rng, w);
        gender = json!(g);
        if g == "classes" { gender_count = json!(4.0 + rng.float(0.0, 4.999).floor()); }
        set_r(&mut reasons, "gender", if g == "none" { "no gender, as about half of Earth's languages".into() } else {
            let gc = if truthy(Some(&gender_count)) { format!(" ({})", gender_count.js_str()) } else { String::new() };
            format!("{}{}, drawn at Earth's rates for a{} {} language", gender_system(g).map_or("undefined", |s| s.label), gc, an(k), k)
        });
    }
    let gstr = gender.js_str();
    let gcount = match &gender_count { Value::Null => None, v => Some(v.as_f64().unwrap_or(f64::NAN)) };
    let genders = gender_values(&gstr, gcount);

    let dclf = nn(get(dm, "classifiers")).map(|v| v.js_str());
    let clf = draw_classifier_spec(rng, k, Some(gstr.as_str()), dclf.as_deref());
    reasons.insert("classifiers".into(), clf.get("reason").cloned().unwrap_or(Value::Null));

    let pick_keys = |keys: &[&str]| -> Value {
        let mut m = Map::new();
        for key in keys { if let Some(v) = get(dm, key) { m.insert((*key).into(), v.clone()); } }
        Value::Object(m)
    };
    let prn = draw_pronoun_spec(rng, &pick_keys(&["clusivity", "polite"]));
    reasons.insert("pronouns".into(), prn.get("reason").cloned().unwrap_or(Value::Null));
    let art = draw_article_spec(rng, &pick_keys(&["definiteArticle", "indefiniteArticle"]));
    reasons.insert("articles".into(), art.get("reason").cloned().unwrap_or(Value::Null));
    let empty = json!({});
    let dmv = tn(dm).unwrap_or(&empty);
    let mood = draw_mood_spec(rng, Some(k), Some(&order), dmv);
    reasons.insert("moods".into(), mood.get("reason").cloned().unwrap_or(Value::Null));
    let evid = draw_evidential_spec(rng, Some(k), Some(&order), dmv);
    reasons.insert("evidentials".into(), evid.get("reason").cloned().unwrap_or(Value::Null));

    const STRESS_EARTH: W = &[("moraicTrochee", 0.29), ("iambic", 0.15), ("penultimate", 0.22), ("initial", 0.18), ("final", 0.10), ("antepenultimate", 0.03)];
    let stress: Value = match nn(declared.get("stress")) { Some(s) => s.clone(), None => json!(pick(rng, STRESS_EARTH)) };
    reasons.insert("stress".into(), json!(if truthy(declared.get("stress")) { "set in lang-config" } else { "drawn from Earth's spread (WALS 14A)" }));

    let object_agreement: Value = match nn(get(dm, "objectAgreement")) {
        Some(v) => v.clone(),
        None => json!(match k { "polysynthetic" => true, "agglutinative" => rng.bool(0.6), "fusional" => rng.bool(0.4), _ => false }),
    };
    let tenses: Option<Value> = match nn(get(dm, "tenses")) {
        Some(v) => Some(v.clone()),
        None => if k == "agglutinative" || k == "fusional" {
            let mut t = vec!["PRS", "PST"];
            if rng.bool(0.4) { t.push("FUT"); }
            Some(json!(t))
        } else { None },
    };
    let prefix_p = (if hf { 0.18 } else { 0.55 }) * (if stress.as_str() == Some("initial") { 0.25 } else { 1.0 });
    let dpp = get(dm, "personPosition");
    let person_position: Value = match nn(dpp) {
        Some(v) => v.clone(),
        None => json!(if k == "agglutinative" || k == "polysynthetic" { if rng.bool(prefix_p) { "prefix" } else { "suffix" } } else { "suffix" }),
    };
    if person_position.as_str() == Some("prefix") {
        affixes += &format!("; person markers before the verb stem{}", if truthy(dpp) { " (set in lang-config)".to_string() } else {
            format!(", drawn at {}% for a{} {} {} language{}", num_to_string(jsmath::round(prefix_p * 100.0)), an(k), k, if hf { "verb-final" } else { "verb-medial or verb-initial" },
                if stress.as_str() == Some("initial") { " stressed on its first syllable" } else { "" })
        });
    }
    let tense_position: Value = match nn(get(dm, "tensePosition")) {
        Some(v) => v.clone(),
        None => json!(if person_position.as_str() == Some("prefix") && rng.bool(0.5) { "prefix" } else { "suffix" }),
    };
    if tense_position.as_str() == Some("prefix") { affixes += "; tense before the stem as well, after the person"; }

    let base_tenses: Option<Value> = tenses.clone().or_else(|| if k == "polysynthetic" { Some(json!(["PRS", "PST", "FUT"])) } else { None });
    let dm_tenses = truthy(get(dm, "tenses"));
    let remote = !dm_tenses && includes(base_tenses.as_ref(), "PST") && rng.bool(0.3);
    let tenses_now: Option<Value> = if remote {
        let a = base_tenses.as_ref().unwrap().as_array().unwrap();
        let at = a.iter().position(|x| x.as_str() == Some("PST")).map_or(0, |i| i + 1);
        let mut v: Vec<Value> = a[..at].to_vec();
        v.push(json!("REM"));
        v.extend(a[at..].iter().cloned());
        Some(Value::Array(v))
    } else { tenses.clone() };
    let agreement: Value = match nn(get(dm, "agreement")) {
        Some(v) => v.clone(),
        None => json!(if alignment.as_str() == Some("erg-abs") && !truthy(Some(&object_agreement)) && k != "isolating" && rng.bool(0.4) { "absolutive" } else { "subject" }),
    };
    let tense_list: Option<Value> = tenses_now.clone().or_else(|| base_tenses.clone());
    let estate = evid.get("spec").and_then(|s| s.get("state")).and_then(|s| s.as_str());
    let aspectual = !dm_tenses && includes(tense_list.as_ref(), "PST") && !matches!(estate, Some("It") | Some("Dt") | Some("X")) && rng.bool(0.2);
    let tenses_final: Option<Value> = if aspectual {
        Some(Value::Array(tense_list.unwrap().as_array().unwrap().iter().filter(|t| t.as_str() != Some("REM"))
            .map(|t| if t.as_str() == Some("PST") { json!("PFV") } else { t.clone() }).collect()))
    } else { tenses_now };
    if aspectual { affixes += "; a perfective aspect where a past would be (what is done, not when), as Classical Arabic and the Oceanic languages have"; }
    reasons.insert("affixes".into(), json!(affixes));
    let ncp: Value = match nn(get(dm, "nounClassPrefix")) {
        Some(v) => v.clone(),
        None => json!(gstr == "classes" && gender.is_string() && (k == "agglutinative" || k == "polysynthetic") && rng.bool(if hf { 0.35 } else { 0.8 })),
    };
    if truthy(Some(&ncp)) {
        let g = reasons.get("gender").map(|g| g.js_str()).unwrap_or_default();
        reasons.insert("gender".into(), json!(format!("{}; each class marked on the noun itself, a prefix for each number, which an adjective repeats (Swahili m-tu, wa-tu; wa-tu wa-zuri)", g)));
    }

    let mut morph: Map<String, Value> = dm.and_then(|d| d.as_object()).cloned().unwrap_or_default();
    morph.insert("type".into(), json!(kind));
    morph.insert("alignment".into(), alignment);
    morph.insert("cases".into(), cases);
    morph.insert("gender".into(), gender);
    morph.insert("genders".into(), json!(genders));
    morph.insert("classifiers".into(), clf.get("spec").cloned().unwrap_or(Value::Null));
    morph.insert("pronouns".into(), prn.get("spec").cloned().unwrap_or(Value::Null));
    morph.insert("articles".into(), art.get("spec").cloned().unwrap_or(Value::Null));
    morph.insert("moods".into(), mood.get("spec").cloned().unwrap_or(Value::Null));
    morph.insert("evidentials".into(), evid.get("spec").cloned().unwrap_or(Value::Null));
    morph.insert("objectAgreement".into(), object_agreement);
    morph.insert("personPosition".into(), person_position);
    morph.insert("tensePosition".into(), tense_position);
    morph.insert("agreement".into(), agreement);
    if let Some(t) = tenses_final.filter(|t| truthy(Some(t))) { morph.insert("tenses".into(), t); }
    if truthy(Some(&ncp)) { morph.insert("nounClassPrefix".into(), json!(true)); }
    let mut syntax: Map<String, Value> = declared.get("syntax").and_then(|d| d.as_object()).cloned().unwrap_or_default();
    syntax.insert("order".into(), json!(order));
    json!({"stress": stress, "morphology": Value::Object(morph), "syntax": Value::Object(syntax), "laryngeal": laryngeal, "vowelCount": vowel_count,
        "headFinal": hf, "suffixShare": suffix_share, "reasons": Value::Object(reasons)})
}
