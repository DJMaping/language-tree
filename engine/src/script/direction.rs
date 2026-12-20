//! js/engine/script/direction.js: a script taken up by another people sometimes turns round (mirrored, or turned a
//! quarter), at the rate Earth's adoptions show by the age of the donor's writing.
use super::obj::js_string;
use super::strokes::{ink_box_value, mirror as flip, rotate, strokes_of, strokes_value, symmetric, to_path, Glyph};
use crate::rng::derive_js;
use crate::types::truthy;
use serde_json::{json, Map, Value};
use std::sync::OnceLock;

/// `[donor, taker, era, what, note?]`.
pub const EARTH_CASES: &[(&str, &str, &str, &str, Option<&str>)] = &[
    ("Phoenician", "Greek", "epigraphic", "mirror", Some("right to left, then as the ox ploughs, then left to right with every letter turned over")),
    ("Phoenician", "Paleo-Hebrew", "epigraphic", "keep", None),
    ("Phoenician", "Aramaic", "epigraphic", "keep", None),
    ("Phoenician", "Punic", "epigraphic", "keep", None),
    ("Proto-Sinaitic", "Phoenician", "epigraphic", "keep", None),
    ("Ancient South Arabian", "Ge'ez", "epigraphic", "mirror", Some("Sabaean ran right to left; Ge'ez settled left to right")),
    ("Euboean Greek", "Etruscan", "epigraphic", "keep", None),
    ("Etruscan", "Latin", "epigraphic", "mirror", Some("the earliest Latin (the Lapis Niger) runs as the ox ploughs; Latin settled left to right")),
    ("North Italic", "Elder Futhark runes", "epigraphic", "mirror", Some("the North Italic alphabets ran right to left; the runes settled left to right")),
    ("Greek", "Lydian", "epigraphic", "mirror", Some("Lydian ran right to left")),
    ("Greek", "Phrygian", "epigraphic", "keep", None),
    ("Greek", "Carian", "epigraphic", "keep", None),
    ("Latin", "Ogham", "epigraphic", "rotate", Some("cut up the edge of a standing stone, bottom to top")),
    ("Punic", "Libyco-Berber", "epigraphic", "rotate", Some("written mostly in columns, bottom to top")),
    ("Aramaic", "Kharosthi", "epigraphic", "keep", None),
    ("Cuneiform", "Old Persian", "epigraphic", "keep", None),
    ("Egyptian demotic", "Meroitic", "epigraphic", "keep", None),
    ("Old Turkic", "Old Hungarian", "epigraphic", "keep", None),
    ("Imperial Aramaic", "Brahmi", "manuscript", "mirror", Some("Aramaic ran right to left, Brahmi left to right (the Semitic origin as Salomon gives it)")),
    ("Aramaic", "Hebrew square script", "manuscript", "keep", None),
    ("Aramaic", "Syriac", "manuscript", "keep", None),
    ("Aramaic", "Nabataean", "manuscript", "keep", None),
    ("Aramaic", "Pahlavi", "manuscript", "keep", None),
    ("Aramaic", "Sogdian", "manuscript", "keep", None),
    ("Pahlavi", "Avestan", "manuscript", "keep", None),
    ("Sogdian", "Old Turkic", "manuscript", "keep", Some("cut in stone right to left, after the Sogdian fashion")),
    ("Sogdian", "Old Uyghur", "manuscript", "rotate", Some("the letters turned a quarter to run down the page")),
    ("Old Uyghur", "Mongolian", "manuscript", "keep", None),
    ("Mongolian", "Manchu", "manuscript", "keep", None),
    ("Tibetan", "'Phags-pa", "manuscript", "rotate", Some("Tibetan letters set in columns, top to bottom")),
    ("Nabataean", "Arabic", "manuscript", "keep", None),
    ("Arabic", "Persian", "manuscript", "keep", None),
    ("Arabic", "Ottoman Turkish", "manuscript", "keep", None),
    ("Arabic", "Urdu", "manuscript", "keep", None),
    ("Arabic", "Jawi", "manuscript", "keep", None),
    ("Arabic", "Ajami", "manuscript", "keep", None),
    ("Arabic", "Thaana", "manuscript", "keep", None),
    ("Greek", "Coptic", "manuscript", "keep", None),
    ("Greek", "Gothic", "manuscript", "keep", None),
    ("Greek", "Glagolitic", "manuscript", "keep", None),
    ("Greek", "Cyrillic", "manuscript", "keep", None),
    ("Greek", "Armenian", "manuscript", "keep", None),
    ("Latin", "Old English", "manuscript", "keep", None),
    ("Latin", "Old Irish", "manuscript", "keep", None),
    ("Chinese", "Japanese", "manuscript", "keep", None),
    ("Chinese", "Korean hanja", "manuscript", "keep", None),
    ("Chinese", "Vietnamese chữ Nôm", "manuscript", "keep", None),
    ("Brahmi", "Tamil", "manuscript", "keep", None),
    ("Pallava", "Old Khmer", "manuscript", "keep", None),
    ("Pallava", "Kawi", "manuscript", "keep", None),
    ("Latin", "Turkish (1928)", "print", "keep", None),
    ("Latin", "Vietnamese quốc ngữ", "print", "keep", None),
    ("Latin", "Indonesian", "print", "keep", None),
    ("Latin", "Hawaiian", "print", "keep", None),
    ("Latin", "Cherokee", "print", "keep", None),
    ("Cyrillic", "Kazakh", "print", "keep", None),
    ("Cyrillic", "Mongolian (1941)", "print", "keep", None),
    ("Hebrew", "Yiddish (print)", "print", "keep", None),
    ("Arabic", "Somali (Arabic, print)", "print", "keep", None),
];

/// One age's counts: `{n, mirror, rotate, turn, mirrorShare}`.
#[derive(Clone, Copy, Debug)]
pub struct Rate { pub n: f64, pub mirror: f64, pub rotate: f64, pub turn: f64, pub mirror_share: f64 }

/// `RATES`, in the JS object's key order (the order each age first appears).
pub fn rates() -> &'static [(&'static str, Rate)] {
    static R: OnceLock<Vec<(&'static str, Rate)>> = OnceLock::new();
    R.get_or_init(|| {
        let mut out: Vec<(&'static str, Rate)> = vec![];
        for (_, _, era, what, _) in EARTH_CASES {
            let i = match out.iter().position(|(k, _)| k == era) { Some(i) => i, None => { out.push((era, Rate { n: 0.0, mirror: 0.0, rotate: 0.0, turn: 0.0, mirror_share: 0.0 })); out.len() - 1 } };
            let o = &mut out[i].1;
            o.n += 1.0;
            if *what == "mirror" { o.mirror += 1.0; } else if *what == "rotate" { o.rotate += 1.0; }
        }
        for (_, o) in out.iter_mut() { o.turn = (o.mirror + o.rotate) / o.n; o.mirror_share = if o.mirror + o.rotate != 0.0 { o.mirror / (o.mirror + o.rotate) } else { 0.0 }; }
        out
    })
}
pub fn rates_value() -> Value {
    let mut m = Map::new();
    for (k, o) in rates() { m.insert(k.to_string(), json!({"n": o.n, "mirror": o.mirror, "rotate": o.rotate, "turn": o.turn, "mirrorShare": o.mirror_share})); }
    Value::Object(m)
}
pub fn earth_cases_value() -> Value {
    Value::Array(EARTH_CASES.iter().map(|(a, b, c, d, e)| match e { Some(n) => json!([a, b, c, d, n]), None => json!([a, b, c, d]) }).collect())
}

/// `eraOf(stage)`: by its ductus.
pub fn era_of(stage: &Value) -> &'static str {
    match stage.get("ductus").and_then(|d| d.as_str()) { Some("roman") | Some("type") => "print", Some("pen") | Some("brush") => "manuscript", _ => "epigraphic" }
}
fn horizontal(d: Option<&str>) -> bool { d == Some("ltr") || d == Some("rtl") }
fn dir(stage: &Value) -> Option<&Value> { stage.get("direction") }

/// `turnOnAdoption(stage, key, seed)`: None (as the donor writes it), or `{turn, across, era}`.
pub fn turn_on_adoption(stage: Option<&Value>, key: &str, seed: &str) -> Option<Value> {
    let stage = stage.filter(|s| truthy(Some(s)))?;
    let d = dir(stage);
    if d.and_then(|x| x.as_str()) == Some("boustrophedon") || !truthy(d) { return None; }
    let era = era_of(stage);
    let rate = rates().iter().find(|(k, _)| *k == era).map(|(_, r)| *r);
    let mut r = derive_js(&[&seed, &"direction", &key]);
    let rate = rate?;
    if !r.bool(rate.turn) { return None; }
    let across = if r.bool(0.5) { "ltr" } else { "rtl" };
    let turn = if horizontal(d.and_then(|x| x.as_str())) && r.bool(rate.mirror_share) { "mirror" } else { "rotate" };
    Some(json!({"turn": turn, "across": across, "era": era}))
}

/// `turnedDirection(stage, t)`: None where the JS gives undefined.
pub fn turned_direction(stage: &Value, t: Option<&Value>) -> Option<Value> {
    let d = dir(stage);
    let Some(t) = t.filter(|t| truthy(Some(t))) else { return d.cloned() };
    if !truthy(d) || d.and_then(|x| x.as_str()) == Some("boustrophedon") { return d.cloned(); }
    let ds = d.and_then(|x| x.as_str());
    if t.get("turn").and_then(|x| x.as_str()) == Some("mirror") && horizontal(ds) { return Some(json!(if ds == Some("ltr") { "rtl" } else { "ltr" })); }
    if horizontal(ds) { Some(json!("ttb")) } else { t.get("across").cloned() }
}

fn label(d: &Value) -> String {
    match d.as_str() { Some("ltr") => "left to right".into(), Some("rtl") => "right to left".into(), Some("ttb") => "top to bottom".into(), _ => js_string(Some(d)) }
}

/// `turnStage(stage, t, langId)`: None where the JS returns the stage itself.
pub fn turn_stage(stage: &Value, t: Option<&Value>, lang_id: &str) -> Option<Value> {
    let direction = turned_direction(stage, t);
    let direction = direction.filter(|d| truthy(Some(d)))?;
    if Some(&direction) == dir(stage) { return None; }
    let sd = dir(stage).and_then(|x| x.as_str());
    let mirrored = horizontal(sd) && horizontal(direction.as_str());
    let turn = if mirrored { "mirror" } else { "rotate" };
    let deg = if sd == Some("ttb") { -90.0 } else { 90.0 };
    let ductus = stage.get("ductus").filter(|d| !d.is_null()).map_or("pen".to_string(), |d| js_string(Some(d)));
    // {strokes, path, box}; strokes as the JS array (the same strokes where a symmetric sign is kept as it is)
    let redo = |strokes: &Value| -> (Value, String, Value) {
        let g = Glyph::new(strokes_of(strokes));
        let (gv, g2) = if mirrored {
            if symmetric(&g) { (strokes.clone(), g) } else { let f = flip(&g); (strokes_value(&f.strokes), f) }
        } else { let r = rotate(&g, deg); (strokes_value(&r.strokes), r) };
        (gv, to_path(&g2, &ductus, 100.0, 10.0), ink_box_value(&g2))
    };
    let signs: Vec<Value> = stage.get("signs").and_then(|s| s.as_array()).map(|a| a.iter().map(|s| {
        if !truthy(s.get("strokes")) { return s.clone(); }
        let (st, path, bx) = redo(&s["strokes"]);
        let mut out = s.as_object().cloned().unwrap_or_default();
        out.insert("strokes".into(), st);
        out.insert("path".into(), json!(path));
        out.insert("box".into(), bx);
        if truthy(s.get("upperStrokes")) {
            let (us, up, ub) = redo(&s["upperStrokes"]);
            out.insert("upperStrokes".into(), us);
            out.insert("upperPath".into(), json!(up));
            out.insert("upperBox".into(), ub);
        }
        if truthy(s.get("forms")) {
            let forms = s["forms"].as_object().map(|m| m.iter().map(|(k, f)| {
                if !truthy(f.get("strokes")) { return (k.clone(), f.clone()); }
                let (fs, fp, fb) = redo(&f["strokes"]);
                let mut o = f.as_object().cloned().unwrap_or_default();
                o.insert("strokes".into(), fs);
                o.insert("path".into(), json!(fp));
                o.insert("box".into(), fb);
                (k.clone(), Value::Object(o))
            }).collect::<Map<String, Value>>()).unwrap_or_default();
            out.insert("forms".into(), Value::Object(forms));
        }
        Value::Object(out)
    }).collect()).unwrap_or_default();
    let marks: Option<Value> = match stage.get("marks") {
        Some(m) if truthy(Some(m)) => Some(Value::Object(m.as_object().map(|mm| mm.iter().map(|(k, x)| {
            if !truthy(x.get("strokes")) { return (k.clone(), x.clone()); }
            let (ms, mp, _) = redo(&x["strokes"]);
            let mut o = x.as_object().cloned().unwrap_or_default();
            o.insert("strokes".into(), ms);
            o.insert("path".into(), json!(mp));
            (k.clone(), Value::Object(o))
        }).collect::<Map<String, Value>>()).unwrap_or_default())),
        other => other.cloned(),
    };
    let from_label = dir(stage).map_or("undefined".to_string(), label);
    let note = format!("as {} writes it: {} where the {} runs {}, the signs {}", lang_id, label(&direction), js_string(stage.get("name")), from_label,
        if turn == "mirror" { "turned over" } else { "turned a quarter" });
    let mut changes: Vec<Value> = stage.get("changes").filter(|c| truthy(Some(c))).and_then(|c| c.as_array()).cloned().unwrap_or_default();
    changes.push(json!({"year": null, "kind": turn, "note": note,
        "analogue": if turn == "mirror" { "Greek mirrored the Phoenician letters; Ge'ez and Brahmi turned their donors' right-to-left writing round" } else { "the Uyghur turned the Sogdian letters to run down the page; Ogham ran up the edge of the stone" }}));
    let mut out = stage.as_object().cloned().unwrap_or_default();
    out.insert("signs".into(), Value::Array(signs));
    match marks { Some(m) => { out.insert("marks".into(), m); } None => { if out.contains_key("marks") { out.insert("marks".into(), Value::Null); } } }
    out.insert("direction".into(), direction);
    out.insert("turnedFor".into(), json!(lang_id));
    out.insert("changes".into(), Value::Array(changes));
    Some(Value::Object(out))
}
