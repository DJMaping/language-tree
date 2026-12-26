//! The parameters of a sign, Battison's constraints, the spec reader and the notations.
//!
//! The parameters of a sign (DJ, 19 Dec 2026: "one standard sign language in
//! Lastnu, but some minor ones in like Estijan and a few more nations").
//!
//! A sign language is not a spoken language made visible. Its words are built
//! from the same kind of parts a spoken word is, but the parts are those of the
//! hands and body, and they are made at once, not in a row:
//!
//!   handshape, location, movement, (palm and finger) orientation, and the
//!   non-manual markers of face, head and body.
//!
//! Stokoe (1960; Stokoe, Casterline and Croneberg 1965) first analysed ASL signs
//! into three of these, the tabula (place), designator (handshape) and signation
//! (movement). Battison (1978) added orientation and the two constraints on
//! two-handed signs; Brentari (1998) put the parameters in a prosodic model and
//! showed that handshape and movement behave as the consonants and vowels of
//! a sign; Liddell and Johnson's (1989) movement-hold model treats the sign as
//! a sequence of holds and movements. This file holds only the inventories and
//! the notation; coining and changing signs live beside it.
//!
//! Nothing here draws from a random stream.
//!
//! Handshapes. `fingers` is index, middle, ring, pinky: e extended, c curved,
//! h hooked (bent at both knuckles), f folded into the palm. `thumb`: o out,
//! a across the palm, s along the side of the fist, c curved to meet the
//! fingers. `w` is how common the shape is across the world's sign languages,
//! after Battison's (1978) unmarked set (A S B 5 1 C O: the shapes children
//! make first and every language uses most); `core` marks that set.
//! Names beside the ids are the common (ASL) fingerspelling letters, which
//! people use to talk about handshapes; the shapes themselves are not letters.
use super::{is, js_eq, nv, sv, table, tpl, tv};
use crate::js::{char_at16, is_js_space, slice16, str_to_num};
use crate::jsmath;
use crate::fx::IndexMap;
use serde_json::{json, Map, Value};

pub fn handshapes() -> &'static Map<String, Value> { table("HANDSHAPES") }
pub fn locations() -> &'static Map<String, Value> { table("LOCATIONS") }
pub fn movements() -> &'static Map<String, Value> { table("MOVEMENTS") }
pub fn centralise() -> &'static Map<String, Value> { table("CENTRALISE") }
pub fn contacts() -> &'static Map<String, Value> { table("CONTACTS") }
pub fn dirs() -> &'static Map<String, Value> { table("DIRS") }
pub fn sizes() -> &'static Map<String, Value> { table("SIZES") }
pub fn brows() -> &'static Map<String, Value> { table("BROWS") }
pub fn heads() -> &'static Map<String, Value> { table("HEADS") }
pub fn mouths() -> &'static Map<String, Value> { table("MOUTHS") }

/// `UNMARKED`: the core handshapes, in HANDSHAPES' key order ("1", "5" first, as Object.keys gives them).
pub fn unmarked() -> Vec<&'static str> { handshapes().iter().filter(|(_, h)| tv(h, "core")).map(|(k, _)| k.as_str()).collect() }
pub fn is_unmarked(hs: Option<&Value>) -> bool { hs.and_then(|v| v.as_str()).map_or(false, |s| unmarked().contains(&s)) }

fn fstate(c: char) -> f64 { super::data()["FSTATE"].get(c.to_string()).and_then(|v| v.as_f64()).unwrap_or(f64::NAN) }

/// `handDistance(a, b)`
pub fn hand_distance(a: &str, b: &str) -> f64 {
    let (x, y) = match (handshapes().get(a), handshapes().get(b)) { (Some(x), Some(y)) => (x, y), _ => return 99.0 };
    let mut d = if js_eq(x.get("thumb"), y.get("thumb")) { 0.0 } else { 1.0 };
    let (fx, fy): (Vec<char>, Vec<char>) = (sv(x, "fingers").chars().collect(), sv(y, "fingers").chars().collect());
    for i in 0..4 { d += jsmath::abs(fstate(fx[i]) - fstate(fy[i])); }
    if !js_eq(x.get("spread"), y.get("spread")) { d += 1.0; }
    if tv(x, "crossed") != tv(y, "crossed") { d += 1.0; }
    d
}

/// `nearestUnmarked(id)`
pub fn nearest_unmarked(id: &str) -> String {
    let mut best: Option<&str> = None;
    let mut bd = 1e9;
    for u in unmarked() {
        if u == id { continue; }
        let d = hand_distance(id, u) - nv(&handshapes()[u], "w") / 100.0;
        if d < bd { bd = d; best = Some(u); }
    }
    if handshapes().get(id).map_or(false, |h| tv(h, "core")) { id.to_string() } else { best.unwrap().to_string() }
}

/// `nearestIn(id, set)` (None for an empty set, where the JS gives undefined).
pub fn nearest_in(id: &str, set: &[String]) -> Option<String> {
    let mut best = set.first().cloned();
    let mut bd = 1e9;
    for u in set {
        let d = hand_distance(id, u) - nv(&handshapes()[u.as_str()], "w") / 100.0;
        if d < bd { bd = d; best = Some(u.clone()); }
    }
    best
}

/// `blankForm()`
pub fn blank_form() -> Value {
    json!({"hs": "B", "pr": "b", "fg": "u", "loc": "N", "mov": "hold", "con": "none", "rep": 1, "size": "m", "two": 0, "ndhs": null,
        "nm": {"brow": "neutral", "head": "none", "mouth": "none"}})
}

/// `battisonFaults(form)`
pub fn battison_faults(form: &Value) -> Vec<String> {
    let mut faults = vec![];
    if is(form, "two", "base") {
        if !tv(form, "ndhs") { faults.push("the passive hand has no handshape".to_string()); }
        else if !is_unmarked(form.get("ndhs")) { faults.push(format!("dominance: the passive hand's {} is not among the unmarked shapes", tpl(form.get("ndhs")))); }
        if is(form, "mov", "apart") || is(form, "mov", "together") { faults.push("dominance: both hands cannot move when their shapes differ".into()); }
    }
    if (is(form, "two", "sym") || is(form, "two", "alt")) && tv(form, "ndhs") && !js_eq(form.get("ndhs"), form.get("hs")) {
        faults.push("symmetry: moving hands must share a handshape".into());
    }
    faults
}

/// `repairBattison(form)`, in place.
pub fn repair_battison(form: &mut Value) {
    if is(form, "two", "base") {
        if !tv(form, "ndhs") || !is_unmarked(form.get("ndhs")) {
            let hs = form.get("hs").cloned();
            form["ndhs"] = if is_unmarked(hs.as_ref()) { hs.unwrap() } else { Value::String(nearest_unmarked(&tpl(hs.as_ref()))) };
        }
        if is(form, "mov", "apart") || is(form, "mov", "together") { form["mov"] = json!("hold"); }
    }
    if is(form, "two", "sym") || is(form, "two", "alt") { form["ndhs"] = Value::Null; }
}

/// `parseSpec(spec)`: `{alt, form, then}`.
pub struct Spec { pub alt: IndexMap<String, Vec<String>>, pub form: Value, pub then: Option<Value> }

impl Spec {
    pub fn to_value(&self) -> Value {
        let alt: Map<String, Value> = self.alt.iter().map(|(k, v)| (k.clone(), json!(v))).collect();
        json!({"alt": alt, "form": self.form, "then": self.then.clone().unwrap_or(Value::Null)})
    }
}

pub fn parse_spec(spec: &str) -> Spec {
    let mut f = blank_form();
    f["hs"] = Value::Null;
    f["loc"] = Value::Null;
    let mut alt: IndexMap<String, Vec<String>> = IndexMap::default();
    let mut out_then = None;
    let parts: Vec<&str> = spec.split(" then ").collect();
    let head = parts[0];
    let then = parts.get(1).copied();
    let h = crate::js::trim(head);
    let toks: Vec<&str> = if h.is_empty() { vec![""] } else { h.split(is_js_space).filter(|t| !t.is_empty()).collect() };
    for tok in toks {
        let kv: Vec<&str> = tok.split('=').collect();
        let k = kv[0];
        let v = match kv.get(1) { Some(v) => *v, None => continue };
        if ["hs", "loc", "mov", "pr", "fg", "con", "ndhs", "size", "two"].contains(&k) && v.contains('|') {
            alt.insert(k.to_string(), v.split('|').map(|x| x.to_string()).collect());
            f[k] = json!(alt[k][0]);
            continue;
        }
        if k == "rep" { f["rep"] = super::num(str_to_num(v)); }
        else if k == "two" { f["two"] = if v == "0" { json!(0) } else { json!(v) }; }
        else if k == "nm" {
            for p in v.split(',') {
                let ab: Vec<&str> = p.split(':').collect();
                // `f.nm[a] = undefined` keeps its place unwritten: the same JSON as no key, and read back as undefined
                match ab.get(1) { Some(b) => f["nm"][ab[0]] = json!(b), None => super::delete(&mut f["nm"], ab[0]) }
            }
        } else { f[k] = json!(v); }
    }
    if let Some(t) = then.filter(|t| !t.is_empty()) {
        let tf = parse_spec(t).form;
        f["then"] = tf.clone();
        out_then = Some(tf);
    }
    if !tv(&f, "hs") { f["hs"] = json!("B"); }
    if !tv(&f, "loc") { f["loc"] = json!("N"); }
    Spec { alt, form: f, then: out_then }
}

// ── notation ───────────────────────────────────────────────────────────────

pub(crate) fn lookup(t: &'static Map<String, Value>, k: Option<&Value>) -> Option<&'static Value> { t.get(&super::key_of(k?)) }
fn dir(k: Option<&Value>) -> String { tpl(lookup(dirs(), k)) }

fn ori_ascii(f: &Value) -> String { format!("palm-{},fingers-{}", dir(f.get("pr")), dir(f.get("fg"))).replace(' ', "_") }

struct Part { hs: String, ori: String, loc: String, mov: String }

fn part(f: &Value) -> Part {
    let m = lookup(movements(), f.get("mov")).expect("MOVEMENTS[f.mov]");
    let rep = if nv(f, "rep") > 1.0 { format!("*{}", tpl(f.get("rep"))) } else { String::new() };
    let con = if !is(f, "con", "none") { format!(".{}", tpl(f.get("con"))) } else { String::new() };
    let size = if !is(f, "size", "m") && is(m, "kind", "path") { format!("({})", tpl(lookup(sizes(), f.get("size")))) } else { String::new() };
    Part { hs: tpl(f.get("hs")), ori: ori_ascii(f), loc: tpl(f.get("loc")), mov: format!("{}{}{}{}", tpl(m.get("ham")), con, rep, size) }
}

fn nm_text(nm: &Value) -> String {
    let parts = [
        if !is(nm, "brow", "neutral") { format!("brow:{}", tpl(nm.get("brow"))) } else { String::new() },
        if !is(nm, "head", "none") { format!("head:{}", tpl(nm.get("head"))) } else { String::new() },
        if !is(nm, "mouth", "none") { format!("mouth:{}", tpl(nm.get("mouth"))) } else { String::new() },
        if tv(nm, "mouthing") { format!("mouthing:/{}/", tpl(nm.get("mouthing"))) } else { String::new() },
    ];
    parts.into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(",")
}

/// `ham(form)`
pub fn ham(form: &Value) -> String {
    let p = part(form);
    let hands = if is(form, "two", "sym") { "2h-sym".to_string() } else if is(form, "two", "alt") { "2h-alt".to_string() } else if is(form, "two", "base") { format!("2h-base:{}", tpl(form.get("ndhs"))) } else { "1h".to_string() };
    let mut s = format!("[{}] hs:{} ori:{} loc:{} mov:{}", hands, p.hs, p.ori, p.loc, p.mov);
    if tv(form, "then") { let q = part(&form["then"]); s += &format!(" + hs:{} loc:{} mov:{}", q.hs, q.loc, q.mov); }
    let nm = nm_text(&form["nm"]);
    if !nm.is_empty() { s += &format!(" {{{}}}", nm); }
    s
}

/// `stokoe(form)`
pub fn stokoe(form: &Value) -> String {
    let one = |f: &Value| {
        let loc = if is(f, "loc", "N") { "0".to_string() } else { tpl(f.get("loc")) };
        let sig = tpl(lookup(movements(), f.get("mov")).expect("MOVEMENTS[f.mov]").get("sig"));
        let c = if is(f, "con", "tap") { "'" } else if is(f, "con", "brush") { "\"" } else { "" };
        format!("{}{}{}{}", loc, tpl(f.get("hs")), sig, c)
    };
    let mut s = one(form);
    if tv(form, "then") { s += &format!("+{}", one(&form["then"])); }
    if is(form, "two", "base") { s += &format!("/{}", tpl(form.get("ndhs"))); } else if tv(form, "two") { s += "/="; }
    s
}

/// `describe(form)`
pub fn describe(form: &Value) -> String {
    let bit = |f: &Value| {
        let h = lookup(handshapes(), f.get("hs")).expect("HANDSHAPES[f.hs]");
        let loc = lookup(locations(), f.get("loc"));
        let m = lookup(movements(), f.get("mov")).expect("MOVEMENTS[f.mov]");
        let loc_name = || tpl(loc.expect("LOCATIONS[f.loc]").get("name"));
        let at = if is(f, "loc", "N") { "in neutral space".to_string() } else if is(f, "con", "none") { format!("near {}", loc_name()) } else { format!("{} {}", tpl(lookup(contacts(), f.get("con"))), loc_name()) };
        let mv = if is(m, "kind", "none") { String::new() } else {
            let times = if nv(f, "rep") > 1.0 { format!(" {} times", tpl(f.get("rep"))) } else { String::new() };
            let size = if is(f, "size", "l") && is(m, "kind", "path") { " in a large movement" } else if is(f, "size", "s") && is(m, "kind", "path") { " in a small movement" } else { "" };
            format!(", {}{}{}", tpl(m.get("name")), times, size)
        };
        format!("{} hand ({}), palm {}, fingers {}, {}{}", tpl(f.get("hs")), tpl(h.get("name")), dir(f.get("pr")), dir(f.get("fg")), at, mv)
    };
    let mut s = bit(form);
    if is(form, "two", "sym") { s = format!("Both hands, mirrored: {}", s); }
    else if is(form, "two", "alt") { s = format!("Both hands, in alternation: {}", s); }
    else if is(form, "two", "base") {
        let name = lookup(handshapes(), form.get("ndhs")).and_then(|h| h.get("name")).map_or("?".to_string(), |n| tpl(Some(n)));
        s += &format!("; the other hand is held still as a base, a {} hand ({})", tpl(form.get("ndhs")), name);
    }
    if tv(form, "then") { s += &format!("; then {}", bit(&form["then"])); }
    let nm = &form["nm"];
    let mut nms: Vec<String> = [lookup(brows(), nm.get("brow")), lookup(heads(), nm.get("head")), lookup(mouths(), nm.get("mouth"))]
        .into_iter().filter(|v| crate::types::truthy(*v)).map(tpl).collect();
    if tv(nm, "mouthing") { nms.push(format!("the mouth shapes /{}/ from the spoken word", tpl(nm.get("mouthing")))); }
    if !nms.is_empty() { s += &format!("; {}", nms.join(", ")); }
    format!("{}{}.", char_at16(&s, 0).to_uppercase(), slice16(&s, 1, None))
}

/// `formDifference(a, b)`
pub fn form_difference(a: &Value, b: &Value) -> Vec<&'static str> {
    let ne = |k: &str| !js_eq(a.get(k), b.get(k));
    let mut d = vec![];
    if ne("hs") { d.push("handshape"); }
    if ne("loc") { d.push("location"); }
    if ne("mov") || ne("rep") || ne("size") { d.push("movement"); }
    if ne("pr") || ne("fg") { d.push("orientation"); }
    if ne("two") || ne("ndhs") || tv(a, "then") != tv(b, "then") { d.push("hands"); }
    let nne = |k: &str| !js_eq(a["nm"].get(k), b["nm"].get(k));
    if nne("brow") || nne("head") || nne("mouth") { d.push("non-manual"); }
    d
}

/// `formSimilarity(a, b)`
pub fn form_similarity(a: &Value, b: &Value) -> f64 {
    1.0 - form_difference(a, b).iter().filter(|x| **x != "non-manual").count() as f64 / 5.0
}
