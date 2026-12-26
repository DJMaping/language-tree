//! js/engine/morphology/articles.js: "the" and "a". A definite article is a weakened "that", an indefinite one a
//! weakened "one"; either can come, wear into a word of its own, bond to the noun or fade. The articles are lexicon
//! words (pos 'art'); the settings sit in paradigm.categories.articles.
//!
//! Categories are read and written as JSON objects (`Value`): the JS spreads them and adds keys.
use crate::features::word_to_ipa;
use crate::js::KeyOrder;
use crate::jsmath;
use crate::phonology::phonotactics::{syllabify, PtView};
use crate::rng::Rng;
use crate::types::{truthy, Entry, Ph, Rest, Word};
use serde_json::{json, Map, Value};
use std::borrow::Cow;

/// live: the first live, non-grammar word with this gloss (and part of speech).
pub fn live<'a, E: std::borrow::Borrow<Entry>>(entries: &'a [E], gloss: &str, pos: Option<&str>) -> Option<&'a Entry> {
    entries.iter().map(|e| e.borrow()).find(|e| e.gloss == gloss && pos.map_or(true, |p| e.pos == p) && !e.retired() && !truthy(e.get("paradigm")))
}

/// `x ?? d` for a key of a JSON object.
fn or(v: Option<&Value>, d: Value) -> Value { match v { Some(x) if !x.is_null() => x.clone(), _ => d } }

/// `drawArticleSpec(rng, declared)`: `{spec: {definite, indefinite}, reason}`.
pub fn draw_article_spec(rng: &mut Rng, declared: &Value) -> Value {
    let w_def: [(&str, f64); 3] = [("none", 0.37), ("demonstrative", 0.1), ("word", 0.53)];
    let def = rng.pick_weighted(&w_def, |k| k.1).unwrap().0;
    let w_indef: [(&str, f64); 3] = if def == "none" { [("none", 0.82), ("one", 0.13), ("word", 0.05)] } else { [("none", 0.45), ("one", 0.27), ("word", 0.28)] };
    let indef = rng.pick_weighted(&w_indef, |k| k.1).unwrap().0;
    let definite = or(declared.get("definiteArticle"), if def == "none" { Value::Null } else { json!(def) });
    let indefinite = or(declared.get("indefiniteArticle"), if indef == "none" { Value::Null } else { json!(indef) });
    let say = |v: &Value, kind: &str| -> String {
        if !truthy(Some(v)) { format!("no {} article", kind) }
        else if v.as_str() == Some("demonstrative") { "\"that\" used as \"the\"".into() }
        else if v.as_str() == Some("one") { "\"one\" used as \"a\"".into() }
        else { format!("a {} article of its own", kind) }
    };
    let reason = format!("{}; {}", say(&definite, "definite"), say(&indefinite, "indefinite"));
    json!({"spec": {"definite": definite, "indefinite": indefinite}, "reason": reason})
}

/// `weakened(form, pt)`: an article worn down from its source, the first syllable without its coda.
pub fn weakened(form: &[Ph], pt: &PtView) -> Word {
    let ss = syllabify(form, pt);
    let cut: Word = match ss.first() { Some(s) => s.onset.iter().chain(s.nucleus.iter()).cloned().collect(), None => form.to_vec() };
    if !cut.is_empty() { cut } else { form.to_vec() }
}

/// `makeArticle(kind, source, pt, year)`: the article word ('DEF' or 'INDF'), made from its source as it now sounds.
pub fn make_article(kind: &str, source: &Entry, pt: &PtView, year: Value) -> Entry {
    let form = weakened(&source.form, pt);
    let def = kind == "DEF";
    let mut rest = Rest::new();
    rest.insert("article".into(), json!(kind));
    rest.insert("paradigm".into(), json!({"cls": "art", "cell": kind, "stem": source.id, "stemGloss": source.gloss}));
    rest.insert("grammaticalisedFrom".into(), json!({
        "lexeme": source.id, "gloss": source.gloss, "year": year, "cline": if def { "definite-article" } else { "indefinite-article" },
        "attested": if def { "Latin ille gave French le; Old English se, s\u{113}o, \u{fe}\u{e6}t gave the" } else { "Old English \u{101}n \"one\" gave a and an; German ein is both" },
    }));
    Entry::new(crate::types::EntryData {
        id: format!("art:{}:{}", kind, source.id),
        ipa: word_to_ipa(&form),
        syllables: Some(syllabify(&form, pt).len() as f64),
        form,
        gloss: (if def { "the" } else { "a" }).into(),
        pos: "art".into(),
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

/// `buildArticleSystem(entries, spec, pt)`: the proto's articles. The entries (the same words, and any article
/// made, as Owned) and the system `{definite, indefinite}` (None where there is no spec).
pub fn build_article_system<'a>(entries: &'a [Entry], spec: Option<&Value>, pt: &PtView) -> (Vec<Cow<'a, Entry>>, Option<Value>) {
    let mut out: Vec<Cow<Entry>> = entries.iter().map(Cow::Borrowed).collect();
    let Some(spec) = spec.filter(|s| truthy(Some(s))) else { return (out, None) };
    let mut definite = spec.get("definite").cloned().unwrap_or(Value::Null);
    let mut indefinite = spec.get("indefinite").cloned().unwrap_or(Value::Null);
    let that = live(entries, "that", Some("dem"));
    let one = live(entries, "one", Some("num"));
    if truthy(Some(&definite)) && that.is_none() { definite = Value::Null; }
    if truthy(Some(&indefinite)) && one.is_none() { indefinite = Value::Null; }
    if definite.as_str() == Some("word") { out.push(Cow::Owned(make_article("DEF", that.unwrap(), pt, Value::Null))); }
    if matches!(indefinite.as_str(), Some("word" | "affix")) { out.push(Cow::Owned(make_article("INDF", one.unwrap(), pt, Value::Null))); }
    (out, Some(json!({"definite": definite, "indefinite": indefinite})))
}

/// RATE: per thousand years, the steps out of each state.
fn rate(kind: &str, now: &str) -> Option<&'static [(Option<&'static str>, f64)]> {
    Some(match (kind, now) {
        ("definite", "none") => &[(Some("demonstrative"), 0.035)],
        ("definite", "demonstrative") => &[(Some("word"), 0.25), (None, 0.08)],
        ("definite", "word") => &[(None, 0.09)],
        ("indefinite", "none") => &[(Some("one"), 0.1)],
        ("indefinite", "one") => &[(Some("word"), 0.07), (None, 0.05)],
        ("indefinite", "word") => &[(None, 0.05), (Some("affix"), 0.05)],
        ("indefinite", "affix") => &[(None, 0.04)],
        _ => return None,
    })
}
const STEP: f64 = 250.0;

fn note(kind: &str, step: &str) -> &'static str {
    match (kind, step) {
        ("definite", "demonstrative") => "\"that\" came to be used to mean \"the\"",
        ("definite", "word") => "the definite article wore down into a word of its own, apart from \"that\"",
        ("definite", "lost") => "the definite article fell out of use",
        ("indefinite", "one") => "\"one\" came to be used to mean \"a\"",
        ("indefinite", "word") => "the indefinite article wore down into a word of its own, apart from \"one\"",
        ("indefinite", "affix") => "the indefinite article bonded to its noun as an ending",
        ("indefinite", "lost") => "the indefinite article fell out of use",
        _ => unreachable!(),
    }
}
fn attested(kind: &str, step: &str) -> &'static str {
    match (kind, step) {
        ("definite", "demonstrative") => "Late Latin ille \"that\" used for \"the\"; Homeric Greek ho \"that\", the article of Classical Greek",
        ("definite", "word") => "French le beside celui, English the beside that",
        ("definite", "lost") => "Greenberg (1978): an article that spreads to every noun stops meaning \"the\", becomes a mere noun marker and wears away; loss is rarer than gain",
        ("indefinite", "one") => "German ein and Turkish bir are \"one\" and \"a\" at once",
        ("indefinite", "word") => "English a beside one, both from Old English \u{101}n",
        ("indefinite", "affix") => "Persian ket\u{e2}b-i \"a book\", the -i from a reduced \"one\"; Arabic kit\u{e2}b-un",
        ("indefinite", "lost") => "an indefinite article can fall out of use; loss is much rarer than gain (Heine 1997)",
        _ => unreachable!(),
    }
}

/// `x ?? null` for a key.
fn get_or_null(o: Option<&Value>, k: &str) -> Value { o.and_then(|o| o.get(k)).filter(|v| !v.is_null()).cloned().unwrap_or(Value::Null) }

/// `planArticles(state, rng, {from, to, rate})` with `state.paradigm?.categories` and `state.entries`: a lifetime's
/// article changes, dated, in order.
pub fn plan_articles(categories: Option<&Value>, entries: &[Entry], rng: &mut Rng, from: f64, to: Option<f64>, rate_k: f64) -> Vec<Value> {
    let Some(cats) = categories.filter(|c| truthy(Some(c))) else { return vec![] };
    let years = jsmath::max(0.0, to.unwrap_or(from) - from);
    let arts = cats.get("articles").filter(|a| truthy(Some(a)));
    let mut sys_def = get_or_null(arts, "definite");
    let mut sys_indef = get_or_null(arts, "indefinite");
    if truthy(cats.get("definite")) { sys_def = json!("affix"); }
    let mut events = vec![];
    let mut t = 0.0;
    while t < years {
        let dt = jsmath::min(STEP, years - t);
        let k = (dt / 1000.0) * rate_k;
        let year = jsmath::round(from + t + dt * rng.float(0.2, 0.8));
        for kind in ["definite", "indefinite"] {
            let cur = if kind == "definite" { &sys_def } else { &sys_indef };
            let now: String = if cur.is_null() { "none".into() } else { crate::js::JsStr::js_str(cur) };
            // a non-string value is no state RATE names
            let Some(steps) = (if cur.is_string() || cur.is_null() { rate(kind, &now) } else { None }) else { continue };
            let r = rng.next();
            let mut acc = 0.0;
            let slow = if kind == "indefinite" && now == "none" && !truthy(Some(&sys_def)) { 0.06 } else { 1.0 };
            for (to2, p) in steps {
                acc += p * k * slow;
                if r >= acc { continue; }
                if *to2 == Some("demonstrative") && live(entries, "that", Some("dem")).is_none() { break; }
                if *to2 == Some("one") && live(entries, "one", Some("num")).is_none() { break; }
                if *to2 == Some("affix") && cats.get("type").and_then(|t| t.as_str()) == Some("isolating") { break; }
                let step = to2.unwrap_or("lost");
                events.push(json!({"kind": "article", "article": kind, "step": step, "from": now, "year": year, "note": note(kind, step), "attested": attested(kind, step)}));
                let v = to2.map_or(Value::Null, |s| json!(s));
                if kind == "definite" { sys_def = v; } else { sys_indef = v; }
                break;
            }
        }
        t += STEP;
    }
    events
}

/// What applyArticles returns. `entries` None is the input itself (the JS returns `entries`); `made` and the new
/// categories are absent (None) where nothing changed.
pub struct Applied<'a> {
    pub entries: Option<Vec<Cow<'a, Entry>>>,
    pub applied: Vec<Value>,
    pub made: Option<Vec<String>>,
    pub categories: Option<Value>,
}

fn article_is(e: &Entry, tag: &str) -> bool { e.get("article").and_then(|a| a.as_str()) == Some(tag) }

/// `applyArticles(entries, events, {phonotactics, categories})`: make or remove the article words, move the settings.
pub fn apply_articles<'a>(entries: &'a [Entry], events: &[Value], pt: &PtView, categories: Option<&Value>) -> Applied<'a> {
    let arts = categories.and_then(|c| c.get("articles")).filter(|a| truthy(Some(a)));
    let before = (get_or_null(arts, "definite"), get_or_null(arts, "indefinite"));
    let cat_def = truthy(categories.and_then(|c| c.get("definite")));
    if events.is_empty() && !(cat_def && before.0.as_str() != Some("affix")) {
        return Applied { entries: None, applied: vec![], made: None, categories: None };
    }
    let mut out: Vec<Cow<Entry>> = entries.iter().map(Cow::Borrowed).collect();
    let (mut sys_def, mut sys_indef) = before.clone();
    let mut applied = vec![];
    let mut made = vec![];
    for ev in events {
        let kind = ev.get("article").and_then(|k| k.as_str()).unwrap_or("");
        if kind == "definite" && sys_def.as_str() == Some("affix") { continue; }
        let tag = if kind == "definite" { "DEF" } else { "INDF" };
        let step = ev.get("step").and_then(|s| s.as_str());
        match step {
            Some("word") => {
                let src = live(&out, if kind == "definite" { "that" } else { "one" }, Some(if kind == "definite" { "dem" } else { "num" }));
                let Some(src) = src.filter(|s| !s.form.is_empty()) else { continue };
                let art = make_article(tag, src, pt, ev.get("year").cloned().unwrap_or(Value::Null));
                made.push(art.id.clone());
                out.retain(|e| !article_is(e, tag));
                out.push(Cow::Owned(art));
            }
            Some("affix") => { if !out.iter().any(|e| article_is(e, tag) && !e.retired()) { continue; } }
            Some("lost") | Some("demonstrative") | Some("one") => { out.retain(|e| !article_is(e, tag)); }
            _ => continue,
        }
        let v = if step == Some("lost") { Value::Null } else { json!(step) };
        if kind == "definite" { sys_def = v; } else { sys_indef = v; }
        applied.push(ev.clone());
    }
    if cat_def && sys_def.as_str() != Some("affix") {
        out.retain(|e| !article_is(e, "DEF"));
        sys_def = json!("affix");
    }
    if applied.is_empty() && sys_def == before.0 && sys_indef == before.1 {
        return Applied { entries: None, applied, made: None, categories: None };
    }
    let mut cats: Map<String, Value> = categories.and_then(|c| c.as_object()).cloned().unwrap_or_default();
    cats.insert("articles".into(), json!({"definite": sys_def, "indefinite": sys_indef}));
    Applied { entries: Some(out), applied, made: Some(made), categories: Some(Value::Object(cats)) }
}

/// `articleValues(cats)`: WALS 37A's and 38A's values, `(definite, indefinite)`.
pub fn article_values(cats: Option<&Value>) -> (&'static str, &'static str) {
    let a = cats.and_then(|c| c.get("articles")).filter(|a| truthy(Some(a)));
    let def = if truthy(cats.and_then(|c| c.get("definite"))) { json!("affix") } else { get_or_null(a, "definite") };
    let indef = get_or_null(a, "indefinite");
    let d = def.as_str();
    let i = indef.as_str();
    let definite = if d == Some("affix") { "definite affix" } else if d == Some("word") { "definite word" } else if d == Some("demonstrative") { "\"that\" as definite" }
        else if truthy(Some(&indef)) { "only indefinite" } else { "no articles" };
    let indefinite = if i == Some("affix") { "indefinite affix" } else if i == Some("word") { "indefinite word" } else if i == Some("one") { "\"one\" as indefinite" }
        else if truthy(Some(&def)) { "only definite" } else { "no articles" };
    (definite, indefinite)
}

/// `describeArticles(cats)`: one line for notes and reports.
pub fn describe_articles(cats: Option<&Value>) -> String {
    let (d, i) = article_values(cats);
    if d == "no articles" { return "no articles".into(); }
    let a = if d == "only indefinite" { "no \"the\"" } else if d == "definite affix" { "\"the\" as an ending" } else if d == "\"that\" as definite" { "\"that\" used as \"the\"" } else { "a word for \"the\"" };
    let b = if i == "only definite" { "no \"a\"" } else if i == "\"one\" as indefinite" { "\"one\" used as \"a\"" } else if i == "indefinite affix" { "\"a\" as an ending" } else { "a word for \"a\"" };
    format!("{}, {}", a, b)
}
