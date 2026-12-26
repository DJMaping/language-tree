//! Schematic SVG diagrams of signs (a hand in its shape and orientation, a figure with the
//! place and movement).
//!
//! Simple SVG diagrams of signs (DJ, 19 Dec 2026): a schematic hand in its
//! handshape and orientation, and a figure with the place and path of the
//! movement marked. Not a portrait of a hand; the diagrams show what the
//! notation says, so a reader can check one against the other.
//!
//! Colours are CSS custom properties and currentColor only (css/style.css).
use super::params::{dirs, handshapes, locations, lookup, movements};
use super::{fixed, is, nv, sv, tpl, tv};
use crate::js::num_to_string as n;
use serde_json::Value;

fn f1(x: f64) -> String { n(fixed(x, 1)) }
const STROKE: &str = "stroke=\"currentColor\" stroke-width=\"1.3\" stroke-linejoin=\"round\" stroke-linecap=\"round\"";
const FILL: &str = "fill=\"var(--bg-sunken, #24272d)\"";

fn finger_len(st: char) -> f64 { super::data()["FINGER_LEN"].get(st.to_string()).and_then(|v| v.as_f64()).unwrap_or(f64::NAN) }

/// An orientation value as `handSvg` reads it: undefined takes the default, anything else is compared as it is.
fn opt(v: Option<&Value>, default: &str) -> String {
    match v { None => default.into(), Some(Value::String(s)) => s.clone(), Some(_) => "\u{0}other".into() }
}

/// `handSvg(hs, {pr = 'f', fg = 'u'})`
pub fn hand_svg(hs: Option<&Value>, pr: Option<&Value>, fg: Option<&Value>) -> String {
    let h = match lookup(handshapes(), hs) { Some(h) => h, None => return String::new() };
    let (pr, fg) = (opt(pr, "f"), opt(fg, "u"));
    let palm_seen = pr == "f" || pr == "u";
    let edge = pr == "i" || pr == "o";
    let mut out = String::new();
    let (base_x, w, gap) = (17.0, 6.4, 0.5);
    let fingers: Vec<char> = sv(h, "fingers").chars().collect();
    for i in 0..4 {
        let st = fingers[i];
        let len = finger_len(st);
        let x = base_x + i as f64 * (w + gap);
        let ang = if tv(h, "spread") { (i as f64 - 1.5) * 9.0 } else { 0.0 };
        let el = if st == 'f' {
            format!("<circle cx=\"{}\" cy=\"46\" r=\"{}\" {} {}/>", f1(x + w / 2.0), n(w / 2.0 + 0.4), FILL, STROKE)
        } else if st == 'h' {
            format!("<path d=\"M{},44 V{} Q{},{} {},{} H{} V{} H{} V44 Z\" {} {}/>", f1(x), n(44.0 - len + 2.0), f1(x), n(44.0 - len), f1(x + 2.0), n(44.0 - len),
                f1(x + w + 3.0), n(44.0 - len + 4.0), f1(x + w), FILL, STROKE)
        } else {
            let curl = if st == 'c' {
                format!("<path d=\"M{},{} Q{},{} {},{}\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"0.9\"/>", f1(x + 1.0), n(44.0 - len + 3.0), f1(x + w / 2.0), n(44.0 - len - 3.0), f1(x + w - 1.0), n(44.0 - len + 3.0))
            } else { String::new() };
            format!("<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{}\" {} {}/>{}", f1(x), n(44.0 - len), n(w), n(len + 2.0), if st == 'c' { "3.2" } else { "2.6" }, FILL, STROKE, curl)
        };
        if ang != 0.0 && !ang.is_nan() { out += &format!("<g transform=\"rotate({} {} 46)\">{}</g>", n(ang), f1(x + w / 2.0), el); } else { out += &el; }
        if !palm_seen && !edge && st != 'f' { out += &format!("<path d=\"M{},{} h{}\" stroke=\"currentColor\" stroke-width=\"0.8\" opacity=\"0.7\"/>", f1(x + 1.2), n(44.0 - len + 4.5), n(w - 2.4)); }
    }
    out += &format!("<rect x=\"16\" y=\"44\" width=\"28.4\" height=\"27\" rx=\"6\" {} {}/>", FILL, STROKE);
    if palm_seen { out += "<path d=\"M20,52 q9,5 20,0 M20,60 q9,5 20,0\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"0.8\" opacity=\"0.5\"/>"; }
    let th = match sv(h, "thumb") {
        "o" => format!("<g transform=\"rotate(-55 17 62)\"><rect x=\"3\" y=\"58\" width=\"19\" height=\"7\" rx=\"3.4\" {} {}/></g>", FILL, STROKE),
        "a" => format!("<rect x=\"19\" y=\"58\" width=\"21\" height=\"6.5\" rx=\"3\" {} {}/>", FILL, STROKE),
        "s" => format!("<rect x=\"9.5\" y=\"40\" width=\"7\" height=\"26\" rx=\"3.4\" {} {}/>", FILL, STROKE),
        _ => format!("<g transform=\"rotate(32 18 62)\"><rect x=\"14\" y=\"40\" width=\"7\" height=\"22\" rx=\"3.4\" {} {}/></g>", FILL, STROKE),
    };
    out += &th;
    if tv(h, "crossed") { out += "<path d=\"M21,22 L28,12\" stroke=\"currentColor\" stroke-width=\"1.6\"/>"; }
    let tr = match fg.as_str() {
        "d" => "rotate(180 30 50)".to_string(),
        "i" => "rotate(90 30 50)".to_string(),
        "o" => "rotate(-90 30 50)".to_string(),
        "f" | "b" => format!("translate(0 {}) scale(1 0.62)", if fg == "f" { 4 } else { 0 }),
        _ => String::new(),
    };
    let scale_edge = if edge { "translate(30 0) scale(0.6 1) translate(-30 0)" } else { "" };
    let mark = if fg == "f" { "<circle cx=\"30\" cy=\"40\" r=\"3.2\" fill=\"currentColor\"/>" } else if fg == "b" { "<path d=\"M26.5,36.5 l7,7 M33.5,36.5 l-7,7\" stroke=\"currentColor\" stroke-width=\"1.5\"/>" } else { "" };
    let mark = if mark.is_empty() { String::new() } else { format!("<g opacity=\"0.8\">{}</g>", mark) };
    format!("<g transform=\"{}\"><g transform=\"{}\">{}</g></g>{}", tr, scale_edge, out, mark)
}

fn dot(x: f64, y: f64, hollow: bool, label: &str) -> String {
    let fill = if hollow { "fill=\"var(--bg, #141519)\"" } else { "fill=\"var(--accent, #4d8ef7)\"" };
    let text = if label.is_empty() { String::new() } else { format!("<text x=\"{}\" y=\"{}\" text-anchor=\"middle\" font-size=\"7\" fill=\"var(--muted, #9aa0a8)\">{}</text>", f1(x), f1(y - 7.0), label) };
    format!("<circle cx=\"{}\" cy=\"{}\" r=\"4.2\" {} stroke=\"var(--accent, #4d8ef7)\" stroke-width=\"1.4\"/>{}", f1(x), f1(y), fill, text)
}

fn loc_or_n(k: Option<&Value>) -> &'static Value { lookup(locations(), k).filter(|v| !v.is_null()).unwrap_or(&locations()["N"]) }

/// `bodySvg(form)`
pub fn body_svg(form: &Value) -> String {
    let loc = loc_or_n(form.get("loc"));
    let mv = lookup(movements(), form.get("mov")).expect("MOVEMENTS[form.mov]");
    let k = if is(form, "size", "l") { 26.0 } else if is(form, "size", "s") { 11.0 } else { 18.0 };
    let mut s = String::from("<g fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.2\" opacity=\"0.55\"><circle cx=\"50\" cy=\"26\" r=\"17\"/><path d=\"M50,43 V54 M22,62 Q50,52 78,62 L74,140 H26 Z\"/><path d=\"M24,64 Q14,100 24,128 M76,64 Q86,100 76,128\"/></g>");
    let (x, y) = (nv(loc, "x"), nv(loc, "y"));
    let mark = "<marker id=\"sa\" viewBox=\"0 0 8 8\" refX=\"6\" refY=\"4\" markerWidth=\"5\" markerHeight=\"5\" orient=\"auto-start-reverse\"><path d=\"M0,0 L8,4 L0,8 z\" fill=\"var(--accent, #4d8ef7)\"/></marker>";
    let has_dx = mv.get("dx").map_or(false, |v| !v.is_null());
    let (dx, dy) = (nv(mv, "dx"), nv(mv, "dy"));
    let arrow = if tv(mv, "circle") {
        format!("<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"none\" stroke=\"var(--accent, #4d8ef7)\" stroke-width=\"1.4\" stroke-dasharray=\"3 2\"/>", f1(x), f1(y - k / 3.0), f1(k / 3.0))
    } else if tv(mv, "zig") {
        format!("<polyline points=\"{},{} {},{} {},{} {},{}\" fill=\"none\" stroke=\"var(--accent, #4d8ef7)\" stroke-width=\"1.4\" marker-end=\"url(#sa)\"/>", f1(x), f1(y), f1(x + 5.0), f1(y + k * 0.33), f1(x - 5.0), f1(y + k * 0.66), f1(x), f1(y + k))
    } else if has_dx {
        format!("<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"var(--accent, #4d8ef7)\" stroke-width=\"1.6\" marker-end=\"url(#sa)\"/>", f1(x), f1(y), f1(x + dx * k), f1(y + dy * k))
    } else if is(mv, "kind", "local") {
        let g = match sv(mv, "sig") { "@" => "\u{21bb}", "w" => "\u{223f}", "~" => "\u{223c}", "n" => "\u{2310}", "a" => "\u{21d4}", "u" => "\u{21e5}", _ => "\u{2022}" };
        format!("<text x=\"{}\" y=\"{}\" font-size=\"9\" fill=\"var(--accent, #4d8ef7)\">{}</text>", f1(x + 7.0), f1(y + 3.0), g)
    } else { String::new() };
    s += &arrow;
    if tv(mv, "both") { s += &format!("<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"var(--accent, #4d8ef7)\" stroke-width=\"1.6\" marker-end=\"url(#sa)\"/>", f1(100.0 - x), f1(y), f1(100.0 - x - dx * k), f1(y + dy * k)); }
    let con = if is(form, "con", "tap") { "tap" } else if is(form, "con", "touch") { "touch" } else if is(form, "con", "brush") { "brush" } else { "" };
    s += &dot(x, y, false, con);
    if is(form, "two", "sym") || is(form, "two", "alt") { s += &dot(100.0 - x, y, false, if is(form, "two", "alt") { "alt" } else { "" }); }
    else if is(form, "two", "base") { s += &dot(62.0, 96.0, true, "base"); }
    if tv(form, "then") {
        let l2 = loc_or_n(form["then"].get("loc"));
        s += &format!("<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"var(--muted, #9aa0a8)\" stroke-width=\"1\" stroke-dasharray=\"2 2\"/>", f1(x), f1(y), f1(nv(l2, "x")), f1(nv(l2, "y")));
        s += &dot(nv(l2, "x"), nv(l2, "y"), true, "then");
    }
    format!("<defs>{}</defs>{}", mark, s)
}

/// `signSvg(form, {width = 210})`; `width` None is the default.
pub fn sign_svg(form: &Value, width: Option<&Value>) -> String {
    let hand = hand_svg(form.get("hs"), form.get("pr"), form.get("fg"));
    let second = if is(form, "two", "base") {
        format!("<g transform=\"translate(94 78) scale(0.52)\" opacity=\"0.7\">{}</g>", hand_svg(form.get("ndhs"), Some(&Value::String("u".into())), Some(&Value::String("f".into()))))
    } else if tv(form, "two") {
        format!("<g transform=\"translate(94 78) scale(0.52)\" opacity=\"0.7\">{}</g>", hand_svg(form.get("hs"), form.get("pr"), form.get("fg")))
    } else { String::new() };
    let then = if tv(form, "then") {
        let t = &form["then"];
        format!("<g transform=\"translate(94 8) scale(0.52)\" opacity=\"0.8\">{}</g>", hand_svg(t.get("hs"), t.get("pr"), t.get("fg")))
    } else { String::new() };
    let width = width.map_or("210".to_string(), |w| tpl(Some(w)));
    let place = lookup(locations(), form.get("loc")).and_then(|l| l.get("name")).filter(|v| !v.is_null()).map_or_else(|| tpl(form.get("loc")), |v| tpl(Some(v)));
    format!("<svg class=\"sign-svg\" viewBox=\"0 0 235 142\" width=\"{}\" role=\"img\" aria-label=\"{} hand at {}, palm {}, {}\"><g transform=\"translate(0 6) scale(1.5)\" color=\"currentColor\">{}</g>{}{}<g transform=\"translate(130 0)\">{}</g></svg>",
        width, tpl(form.get("hs")), place, tpl(lookup(dirs(), form.get("pr"))), tpl(lookup(movements(), form.get("mov")).expect("MOVEMENTS[form.mov]").get("name")), hand, second, then, body_svg(form))
}
