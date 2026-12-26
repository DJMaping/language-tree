//! How signs wear (Frishberg's tendencies), are replaced, borrowed and initialised.
//!
//! How signs change (DJ, 19 Dec 2026).
//!
//! Sign languages change as spoken ones do, at a similar rate, by different
//! means. The tendencies below are those reported for ASL by Frishberg (1975,
//! "Arbitrariness and iconicity: historical change in American Sign Language",
//! Language 51), by comparing signs recorded in the 19th century with their
//! modern descendants, and for sign languages in general by Battison (1978)
//! and Klima and Bellugi (1979):
//!
//!   - unmarking: an odd handshape becomes one of the common few (A S B 5 1 C O);
//!   - centralising: signs made on the arm and trunk drift toward the face and
//!     the neutral signing space in front of the body;
//!   - reduction: large movements shrink and move from the shoulder and
//!     elbow to the wrist and fingers;
//!   - symmetry and dominance: two-handed signs lose the second hand or come
//!     to obey Battison's two conditions (params.rs);
//!   - reduplication wears down, and contact loosens (a tap becomes a touch);
//!   - compounds fuse: two signs in a row become one, the first sign's
//!     movement lost and its handshape assimilated.
//!
//! Every such step loses part of the image the sign was coined with, so the
//! measured iconicity (lexicon.rs iconicity) falls with age. Frequent signs go
//! first, as frequent words do. Separately a sign may be replaced: its image
//! is dropped for another. At 3% a generation of 25 years, two daughters of one
//! language keep about 60% cognate signs after 170 years, which is the figure
//! Woodward (1978) reports for ASL and French Sign Language.
//!
//! All draws come from streams derived from (seed, language, year, concept,
//! purpose), so one language's changes never move another's.
use super::lexicon::{coin_sign, inherit};
use super::params::{centralise, handshapes, movements, nearest_unmarked, repair_battison};
use super::{delete, is, js_eq, num, nv, sv, tpl, tv};
use crate::jsmath;
use crate::rng::Rng;
use serde_json::{json, Map, Value};

/// `GENERATION`
pub const GENERATION: f64 = 25.0;

/// `DEFAULT_DIALS`
pub fn default_dials() -> &'static Map<String, Value> { super::table("DEFAULT_DIALS") }

fn log(sign: &mut Value, year: f64, tendency: &str, detail: String) {
    sign["history"].as_array_mut().expect("sign.history").push(json!({"year": num(year), "tendency": tendency, "detail": detail}));
}

/// `erodeSign(sign, year, rng, dials, freq, scale)`, in place.
pub fn erode_sign(sign: &mut Value, year: f64, rng: &mut Rng, dials: &Value, freq: f64, scale: f64) {
    let p = nv(dials, "erosion") * (0.6 + 0.8 * freq) * scale;
    let hs = sv(&sign["form"], "hs").to_string();
    if !tv(handshapes().get(&hs).expect("HANDSHAPES[f.hs]"), "core") && rng.bool(p * 1.4) {
        let to = nearest_unmarked(&hs);
        if to != hs { log(sign, year, "unmarking", format!("handshape {} to {}", hs, to)); sign["form"]["hs"] = json!(to); }
    }
    let loc = super::key_of(&sign["form"]["loc"]);
    if let Some(to) = centralise().get(&loc).filter(|v| crate::types::truthy(Some(v))) {
        if rng.bool(p) {
            log(sign, year, "centralising", format!("location {} to {}", loc, tpl(Some(to))));
            sign["form"]["loc"] = to.clone();
            if to.as_str() == Some("N") { sign["form"]["con"] = json!("none"); }
        }
    }
    let m = movements().get(&super::key_of(&sign["form"]["mov"])).expect("MOVEMENTS[f.mov]");
    if is(m, "kind", "path") && !tv(m, "both") && rng.bool(p * 0.9) {
        let f = &sign["form"];
        if is(f, "size", "l") { sign["form"]["size"] = json!("m"); log(sign, year, "reduction", "a large movement becomes medium".into()); }
        else if is(f, "size", "m") { sign["form"]["size"] = json!("s"); log(sign, year, "reduction", "a medium movement becomes small".into()); }
        else if rng.bool(0.4) {
            let to = *rng.pick(&["bend", "twist"]).unwrap();
            let mv = tpl(sign["form"].get("mov"));
            log(sign, year, "reduction", format!("the arm movement {} becomes a wrist movement ({})", mv, to));
            sign["form"]["mov"] = json!(to);
            sign["form"]["size"] = json!("m");
        }
    }
    let f = &sign["form"];
    let two_moving = (is(f, "two", "sym") || is(f, "two", "alt")) && !is(f, "mov", "apart") && !is(f, "mov", "together");
    if two_moving && rng.bool(p * nv(dials, "handLoss") * (0.4 + freq)) {
        log(sign, year, "one-handing", "the second hand is dropped".into());
        sign["form"]["two"] = json!(0);
        sign["form"]["ndhs"] = Value::Null;
    } else if is(&sign["form"], "two", "alt") && rng.bool(p) {
        log(sign, year, "symmetry", "alternating hands come to move together".into());
        sign["form"]["two"] = json!("sym");
    }
    if is(&sign["form"], "con", "tap") && rng.bool(p * 0.8) { sign["form"]["con"] = json!("touch"); log(sign, year, "contact", "a tap loosens to a touch".into()); }
    let rep = nv(&sign["form"], "rep");
    if rep > 1.0 && rng.bool(p * 0.7) {
        log(sign, year, "reduplication", format!("{} repetitions become {}", tpl(sign["form"].get("rep")), crate::js::num_to_string(rep - 1.0)));
        sign["form"]["rep"] = num(rep - 1.0);
    }
    if tv(&sign["form"], "then") && rng.bool(p * 2.2) {
        let t = sign["form"]["then"].clone();
        let f = &sign["form"];
        let detail = format!("the two parts fuse into one sign ({}+{} at {}+{})", tpl(f.get("hs")), tpl(t.get("hs")), tpl(f.get("loc")), tpl(t.get("loc")));
        log(sign, year, "compound fusion", detail);
        let f = &mut sign["form"];
        let set = |f: &mut Value, k: &str, v: Option<&Value>| match v { Some(v) => f[k] = v.clone(), None => delete(f, k) };
        set(f, "hs", t.get("hs"));
        set(f, "mov", t.get("mov"));
        f["rep"] = json!(1);
        set(f, "con", t.get("con"));
        if is(&t, "size", "m") { f["size"] = json!("s"); } else { set(f, "size", t.get("size")); }
        set(f, "pr", t.get("pr"));
        set(f, "fg", t.get("fg"));
        if tv(&t, "two") && !tv(f, "two") { set(f, "two", t.get("two")); set(f, "ndhs", t.get("ndhs")); }
        delete(f, "then");
    }
    repair_battison(&mut sign["form"]);
}

/// The context of `evolveLexicon`: `{lang, seed, dials, freqOf, inventory}`.
pub struct Ctx<'a> {
    pub lang: &'a str,
    pub seed: &'a dyn crate::js::JsStr,
    pub dials: &'a Value,
    pub freq_of: &'a dyn Fn(&str) -> f64,
    pub inventory: Option<&'a [String]>,
}

/// `evolveLexicon(lex, from, to, ctx)`
pub fn evolve_lexicon(lex: &Map<String, Value>, from: f64, to: f64, ctx: &Ctx) -> Map<String, Value> {
    let mut out = lex.clone();
    let seed = ctx.seed.js_str();
    let mut y = from;
    while y < to {
        let step = jsmath::min(GENERATION, to - y);
        let scale = step / GENERATION;
        y += step;
        let keys: Vec<String> = out.keys().cloned().collect();
        for k in keys {
            let freq = (ctx.freq_of)(&k);
            let mut rng = crate::derive!(seed, "sign", ctx.lang, "evolve", y, k.as_str());
            if rng.bool(nv(ctx.dials, "replace") * scale * (1.25 - 0.5 * freq)) {
                let prev = &out[&k];
                let avoid = prev["motive"]["idx"].as_f64();
                let prev_cog = prev["cog"].clone();
                let mut r2 = crate::derive!(seed, "sign", ctx.lang, "replace", y, k.as_str());
                let mut fresh = coin_sign(&k, &mut r2, y, ctx.lang, None, avoid, ctx.inventory);
                fresh["replaced"] = prev_cog;
                out[&k] = fresh;
            } else {
                erode_sign(&mut out[&k], y, &mut rng, ctx.dials, freq, scale);
            }
        }
    }
    out
}

/// `borrowSigns(lex, donorLex, {rate, from, year, seed, lang})`
pub fn borrow_signs(lex: &Map<String, Value>, donor: &Map<String, Value>, rate: f64, from: &str, seed: &dyn crate::js::JsStr, lang: &str) -> Map<String, Value> {
    let mut out = Map::new();
    for (k, v) in lex {
        let d = donor.get(k).filter(|d| crate::types::truthy(Some(d)));
        match d {
            Some(d) if !js_eq(d.get("cog"), v.get("cog")) && crate::derive!(seed.js_str(), "sign", lang, "borrow", from, k.as_str()).bool(rate) => {
                let mut s = inherit(d, Some(from));
                s["origin"] = json!("borrowed");
                s["from"] = json!(from);
                s["replaced"] = v.get("cog").cloned().unwrap_or(Value::Null);
                delete(&mut s["form"]["nm"], "mouthing");
                delete(&mut s, "mouthingFrom");
                delete(&mut s, "variants");
                out.insert(k.clone(), s);
            }
            _ => { out.insert(k.clone(), v.clone()); }
        }
    }
    out
}

/// `initialiseSigns(lex, {rate, year, seed, lang, letterHand})`
pub fn initialise_signs(lex: &Map<String, Value>, rate: f64, year: f64, seed: &dyn crate::js::JsStr, lang: &str, letter_hand: &dyn Fn(&str) -> Option<String>) -> Map<String, Value> {
    let mut out = Map::new();
    for (k, v) in lex {
        let hs = letter_hand(k).filter(|h| !h.is_empty());
        match hs {
            Some(hs) if v["form"]["hs"].as_str() != Some(hs.as_str()) && !is(&v["motive"], "kind", "pointing") && crate::derive!(seed.js_str(), "sign", lang, "initialise", k.as_str()).bool(rate) => {
                let mut s = v.clone();
                let detail = format!("handshape {} becomes {}, the first letter of the local word", tpl(s["form"].get("hs")), hs);
                s["history"].as_array_mut().unwrap().push(json!({"year": num(year), "tendency": "initialisation", "detail": detail}));
                s["form"]["hs"] = json!(hs);
                s["initialised"] = json!(true);
                repair_battison(&mut s["form"]);
                out.insert(k.clone(), s);
            }
            _ => { out.insert(k.clone(), v.clone()); }
        }
    }
    out
}
