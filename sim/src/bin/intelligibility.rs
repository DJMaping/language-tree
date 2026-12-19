//! How well a speaker of each living language could understand each other one.
//!
//!   cargo run --release --bin intelligibility            (from sim/)
//!
//! Reads data/views.json (207 basic words with cognate ids), data/languages.json
//! (tree, living), data/history/positions.json and data/canon/country-shapes.json.
//! Writes data/sim/intelligibility/. Method and calibration: sim/INTELLIGIBILITY.md.

use ab_glyph::FontRef;
use image::{Rgb, RgbImage};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;

const OUT: &str = "../data/sim/intelligibility";

// ---------------------------------------------------------------- segments

#[derive(Clone, Debug)]
struct Seg { bases: Vec<char>, mods: Vec<char> }

fn is_mod(c: char) -> bool {
    matches!(c, 'ʰ' | 'ʲ' | 'ʷ' | 'ː' | 'ʼ' | '˥' | '˦' | '˧' | '˨' | '˩') || (('\u{300}'..='\u{36f}').contains(&c) && c != '\u{361}')
}
fn is_tone(c: char) -> bool { matches!(c, '˥' | '˦' | '˧' | '˨' | '˩') }

fn segments(w: &str) -> Vec<Seg> {
    let mut out: Vec<Seg> = vec![];
    let mut tie = false;
    for c in w.chars() {
        if c == '\u{361}' { tie = true; continue; }
        if is_mod(c) { if let Some(l) = out.last_mut() { l.mods.push(c); } continue; }
        if tie { if let Some(l) = out.last_mut() { l.bases.push(c); tie = false; continue; } }
        out.push(Seg { bases: vec![c], mods: vec![] });
    }
    out
}

/// (height 0 close..1 open, backness 0 front..1 back, rounded)
fn vowel(c: char) -> Option<(f32, f32, f32)> {
    Some(match c {
        'i' => (0.0, 0.0, 0.0), 'y' => (0.0, 0.0, 1.0), 'ɨ' => (0.0, 0.5, 0.0), 'ʉ' => (0.0, 0.5, 1.0),
        'u' => (0.0, 1.0, 1.0), 'ɯ' => (0.0, 1.0, 0.0), 'e' => (0.25, 0.0, 0.0), 'ø' => (0.25, 0.0, 1.0),
        'ɘ' => (0.25, 0.5, 0.0), 'ɤ' => (0.25, 1.0, 0.0), 'o' => (0.25, 1.0, 1.0), 'ə' => (0.5, 0.5, 0.0),
        'ɛ' => (0.4, 0.0, 0.0), 'ɜ' => (0.4, 0.5, 0.0), 'ɔ' => (0.4, 1.0, 1.0), 'a' => (1.0, 0.3, 0.0),
        'ä' => (1.0, 0.5, 0.0), 'ɑ' => (1.0, 1.0, 0.0),
        _ => return None,
    })
}
/// (place, manner, voiced). manner 0 stop 1 affricate 2 fricative 3 nasal 4 tap 5 lateral 6 approximant
fn cons(c: char) -> Option<(f32, u8, bool)> {
    Some(match c {
        'p' => (0.0, 0, false), 'b' | 'ɓ' => (0.0, 0, true), 'm' => (0.0, 3, true), 'ɸ' => (0.0, 2, false), 'β' => (0.0, 2, true),
        'f' => (1.0, 2, false), 'v' => (1.0, 2, true), 'θ' => (2.0, 2, false),
        't' => (3.0, 0, false), 'd' | 'ɗ' => (3.0, 0, true), 'n' => (3.0, 3, true), 's' => (3.0, 2, false), 'z' => (3.0, 2, true),
        'ɾ' | 'r' => (3.0, 4, true), 'l' => (3.0, 5, true), 'ɬ' => (3.0, 5, false),
        'ʃ' => (4.0, 2, false), 'ʒ' => (4.0, 2, true), 'ɕ' => (4.5, 2, false), 'ʑ' => (4.5, 2, true),
        'ʈ' => (5.0, 0, false), 'ɖ' => (5.0, 0, true), 'ɳ' => (5.0, 3, true), 'ʂ' => (5.0, 2, false), 'ʐ' => (5.0, 2, true),
        'c' => (6.0, 0, false), 'ɟ' => (6.0, 0, true), 'ɲ' => (6.0, 3, true), 'ç' => (6.0, 2, false), 'ʝ' => (6.0, 2, true), 'j' => (6.0, 6, true),
        'k' => (7.0, 0, false), 'ɡ' | 'g' => (7.0, 0, true), 'ŋ' => (7.0, 3, true), 'x' => (7.0, 2, false), 'ɣ' => (7.0, 2, true), 'w' => (6.5, 6, true),
        'q' => (8.0, 0, false), 'ɴ' => (8.0, 3, true), 'χ' => (8.0, 2, false), 'ħ' => (9.0, 2, false),
        'ʔ' => (10.0, 0, false), 'h' => (10.0, 2, false),
        _ => return None,
    })
}
fn mdist(a: u8, b: u8) -> f32 {
    if a == b { return 0.0; }
    let (x, y) = if a < b { (a, b) } else { (b, a) };
    match (x, y) {
        (0, 1) => 0.3, (1, 2) => 0.3, (0, 2) => 0.6, (0, 3) => 0.4, (3, _) => 0.7, (0, 4) => 0.5,
        (4, 6) => 0.3, (4, 5) => 0.3, (5, 6) => 0.3, (2, 6) => 0.5, (2, 4) => 0.6, (2, 5) => 0.5, (0, 5) => 0.7,
        _ => 0.8,
    }
}
fn cfeat(s: &Seg) -> Option<(f32, u8, bool)> {
    if s.bases.len() == 2 {
        let a = cons(s.bases[0])?;
        let b = cons(s.bases[1])?;
        return Some((b.0, 1, a.2));
    }
    cons(s.bases[0])
}
fn base_cost(a: &Seg, b: &Seg) -> f32 {
    if a.bases == b.bases { return 0.0; }
    let va = a.bases.len() == 1 && vowel(a.bases[0]).is_some();
    let vb = b.bases.len() == 1 && vowel(b.bases[0]).is_some();
    if va && vb {
        let (x, y) = (vowel(a.bases[0]).unwrap(), vowel(b.bases[0]).unwrap());
        return ((x.0 - y.0).abs() + (x.1 - y.1).abs() * 0.7 + (x.2 - y.2).abs() * 0.25).clamp(0.1, 1.0);
    }
    if va != vb { return 1.0; }
    match (cfeat(a), cfeat(b)) {
        (Some(x), Some(y)) => {
            let p = ((x.0 - y.0).abs() / 5.0).min(1.0) * 0.45;
            let m = mdist(x.1, y.1) * 0.5;
            let v = if x.2 != y.2 { 0.15 } else { 0.0 };
            (p + m + v).clamp(0.1, 1.0)
        }
        _ => 1.0,
    }
}
fn sub_cost(a: &Seg, b: &Seg) -> f32 {
    let mut c = base_cost(a, b);
    let ta: Vec<char> = a.mods.iter().copied().filter(|&m| is_tone(m)).collect();
    let tb: Vec<char> = b.mods.iter().copied().filter(|&m| is_tone(m)).collect();
    if ta != tb { c += 0.15; }
    for m in ['ː', 'ʰ', 'ʲ', 'ʷ', '\u{303}'] {
        if a.mods.contains(&m) != b.mods.contains(&m) { c += 0.2; }
    }
    if a.mods.contains(&'ʼ') != b.mods.contains(&'ʼ') { c += 0.3; }
    for m in ['\u{31e}', '\u{32a}'] { if a.mods.contains(&m) != b.mods.contains(&m) { c += 0.05; } }
    c.min(1.0)
}
const DEL: f32 = 1.3; // a segment the listener's word has is missing from what is said (reduction: harder)
const INS: f32 = 0.8; // an extra segment is said (easier)
const FOREIGN: f32 = 1.25; // the heard segment is not in the listener's inventory

/// Weighted Levenshtein from what is heard (s) to the listener's own word (l), normalised by the longer.
fn dist(l: &[Seg], s: &[Seg], inv: &HashSet<Vec<char>>, directed: bool) -> f32 {
    let (n, m) = (l.len(), s.len());
    if n == 0 || m == 0 { return if n == m { 0.0 } else { 1.0 }; }
    let (d, i, f) = if directed { (DEL, INS, FOREIGN) } else { (1.0, 1.0, 1.0) };
    let mut prev: Vec<f32> = (0..=m).map(|j| j as f32 * i).collect();
    for a in 1..=n {
        let mut cur = vec![a as f32 * d; m + 1];
        for b in 1..=m {
            let mut sc = sub_cost(&l[a - 1], &s[b - 1]);
            if sc > 0.0 && !inv.contains(&s[b - 1].bases) { sc = (sc * f).min(1.25); }
            cur[b] = (prev[b - 1] + sc).min(prev[b] + d).min(cur[b - 1] + i);
        }
        prev = cur;
    }
    (prev[m] / n.max(m) as f32).min(1.0)
}

// ---------------------------------------------------------------- weights

/// English-usage weight of each of the 207 meanings (no corpus is bundled: three tiers).
fn gloss_weight(g: &str) -> f32 {
    const T3: &[&str] = &["I", "you (sg)", "he", "we", "you (pl)", "they", "this", "that", "here", "there", "who", "what", "where", "when", "how", "not", "all", "many", "some", "other", "one", "two", "at", "in", "with", "and", "if", "because", "good", "new", "know", "see", "say", "come", "give", "day", "year", "name"];
    const T2: &[&str] = &["few", "three", "four", "five", "big", "long", "small", "woman", "man (male)", "man (human)", "child", "mother", "father", "water", "fire", "eat", "drink", "hear", "think", "sleep", "live", "die", "kill", "walk", "sit", "stand", "fall", "hold", "old", "bad", "night", "sun", "moon", "hand", "head", "eye", "heart", "road", "far", "near", "full", "warm", "cold", "white", "black", "red", "earth", "sky", "wind", "rain", "tree", "dog", "fish", "bird", "animal", "foot", "leg", "mouth", "ear", "nose", "round", "dry", "wet", "right (side)", "left (side)", "correct", "play", "sing", "burn", "count", "fight", "hit", "cut", "turn", "fly", "swim", "throw", "pull", "push", "wash"];
    if T3.contains(&g) { 3.0 } else if T2.contains(&g) { 2.0 } else { 1.0 }
}

// ---------------------------------------------------------------- data

struct Lang { id: String, name: String, fam: String, words: Vec<Option<Vec<Seg>>>, class: Vec<Option<String>>, compound: Vec<bool>, inv: HashSet<Vec<char>> }

fn core_class(id: &str, fam: &str) -> (Option<String>, bool) {
    if id == "compound" || id.starts_with("cmp:") { return (None, true); }
    if let Some(rest) = id.strip_prefix('r') {
        let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
        if !digits.is_empty() { return (Some(format!("{}|r{}", fam, digits)), false); }
    }
    if id.starts_with("loan:") { return (Some(id.to_string()), false); }
    (None, false)
}

fn compound_t() -> f32 { static T: std::sync::OnceLock<f32> = std::sync::OnceLock::new(); *T.get_or_init(|| std::env::var("COMPOUND_T").ok().and_then(|v| v.parse().ok()).unwrap_or(0.4)) }
struct PairStat { lex: f32, pld: f32, p: f32 }

/// l listens to s.
fn compare(l: &Lang, s: &Lang, w: &[f32], kappa: f32) -> PairStat {
    let (mut tot, mut shared, mut dsum, mut psum) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
    let same_fam = l.fam == s.fam;
    for g in 0..w.len() {
        let (Some(wa), Some(wb)) = (&l.words[g], &s.words[g]) else { continue };
        tot += w[g];
        let mut cog = match (&l.class[g], &s.class[g]) { (Some(a), Some(b)) => a == b, _ => false };
        // two compounds of one family: inherited when they still look alike
        if !cog && same_fam && l.compound[g] && s.compound[g] && dist(wa, wb, &l.inv, false) <= compound_t() { cog = true; }
        if cog {
            let d = dist(wa, wb, &l.inv, true);
            shared += w[g]; dsum += w[g] * d; psum += w[g] * (-kappa * d).exp();
        }
    }
    if tot == 0.0 { return PairStat { lex: 1.0, pld: 1.0, p: 0.0 }; }
    PairStat { lex: 1.0 - shared / tot, pld: if shared > 0.0 { dsum / shared } else { 1.0 }, p: psum / tot }
}

// ---------------------------------------------------------------- calibration

/// Earth reference pairs: (name, lexical non-cognate share, phonetic distance of cognates, tested intelligibility %).
/// Scandinavian intelligibility: Delsing & Lundin Akesson 2005 as tabulated by Gooskens & Heeringa 2014, mean of both
/// directions. Distances and the other points are approximate recollections of Gooskens' published figures (about +-5).
const ANCHORS: &[(&str, f32, f32, f32)] = &[
    ("Czech-Slovak", 0.08, 0.15, 90.0),
    ("Norwegian-Swedish", 0.12, 0.22, 68.0),
    ("Danish-Norwegian", 0.15, 0.25, 42.5),
    ("Danish-Swedish", 0.22, 0.30, 26.0),
    ("Dutch-German", 0.35, 0.40, 46.0),
    ("Spanish-Portuguese", 0.20, 0.40, 50.0),
    ("Spanish-Italian", 0.30, 0.45, 45.0),
    ("Danish-German", 0.60, 0.50, 5.0),
];
/// Running speech and context lift word-level recognition (Gooskens: sentence and cloze scores sit above isolated-word scores).
/// The lift (ctx), kappa and beta are fitted together on all eight Earth pairs; no pair is held out.
fn model_i(lex: f32, pld: f32, p: (f32, f32, f32)) -> f32 { (p.2 * 100.0 * ((1.0 - lex) * (-p.0 * pld).exp()).powf(p.1)).min(100.0) }
/// Least squares over every anchor except `skip` (None = all). Returns (kappa, beta, ctx) and the rmse.
fn fit(skip: &[usize]) -> ((f32, f32, f32), f32) {
    let mut best = (9e9f32, (0.0f32, 0.0f32, 0.0f32));
    let n = ANCHORS.iter().enumerate().filter(|(i, _)| !skip.contains(i)).count() as f32;
    let mut k = 0.1f32;
    while k <= 8.0 {
        let mut b = 0.2f32;
        while b <= 5.0 {
            let mut c = 1.0f32;
            while c <= 3.0 {
                let e: f32 = ANCHORS.iter().enumerate().filter(|(i, _)| !skip.contains(i)).map(|(_, a)| (model_i(a.1, a.2, (k, b, c)) - a.3).powi(2)).sum();
                if e < best.0 { best = (e, (k, b, c)); }
                c += 0.05;
            }
            b += 0.05;
        }
        k += 0.05;
    }
    (best.1, (best.0 / n).sqrt())
}

// ---------------------------------------------------------------- drawing

fn font() -> Option<FontRef<'static>> {
    let bytes = fs::read("C:/Windows/Fonts/segoeui.ttf").or_else(|_| fs::read("C:/Windows/Fonts/arial.ttf")).ok()?;
    FontRef::try_from_slice(Box::leak(bytes.into_boxed_slice())).ok()
}
fn text(img: &mut RgbImage, f: &FontRef, x: i32, y: i32, size: f32, s: &str, c: [u8; 3]) {
    imageproc::drawing::draw_text_mut(img, Rgb(c), x, y, ab_glyph::PxScale::from(size), f, s);
}
fn hsl(h: f32, s: f32, l: f32) -> [u8; 3] {
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = l - c / 2.0;
    let (r, g, b) = match (h / 60.0) as i32 % 6 { 0 => (c, x, 0.0), 1 => (x, c, 0.0), 2 => (0.0, c, x), 3 => (0.0, x, c), 4 => (x, 0.0, c), _ => (c, 0.0, x) };
    [((r + m) * 255.0) as u8, ((g + m) * 255.0) as u8, ((b + m) * 255.0) as u8]
}
/// 0 = pale (cannot follow) .. 1 = deep (follows everything)
fn ramp(t: f32) -> [u8; 3] {
    let stops = [(0.0f32, [247u8, 244, 232]), (0.25, [253, 224, 140]), (0.5, [244, 142, 66]), (0.75, [168, 45, 100]), (1.0, [40, 20, 90])];
    let t = t.clamp(0.0, 1.0);
    for w in stops.windows(2) {
        if t <= w[1].0 {
            let u = (t - w[0].0) / (w[1].0 - w[0].0);
            return [0usize, 1, 2].map(|i| (w[0].1[i] as f32 * (1.0 - u) + w[1].1[i] as f32 * u) as u8);
        }
    }
    stops[4].1
}
fn blend(img: &mut RgbImage, x: i32, y: i32, c: [u8; 3], a: f32) {
    if x < 0 || y < 0 || x >= img.width() as i32 || y >= img.height() as i32 { return; }
    let p = img.get_pixel_mut(x as u32, y as u32);
    for i in 0..3 { p[i] = (p[i] as f32 * (1.0 - a) + c[i] as f32 * a) as u8; }
}
fn line(img: &mut RgbImage, a: (f32, f32), b: (f32, f32), c: [u8; 3], al: f32) {
    let n = (b.0 - a.0).abs().max((b.1 - a.1).abs()).ceil().max(1.0) as i32;
    for i in 0..=n { let t = i as f32 / n as f32; blend(img, (a.0 + (b.0 - a.0) * t) as i32, (a.1 + (b.1 - a.1) * t) as i32, c, al); }
}

fn rd(p: &str) -> Value { serde_json::from_str(&fs::read_to_string(p).unwrap_or_else(|e| panic!("{p}: {e}"))).unwrap() }
fn r1(x: f32) -> f64 { ((x * 10.0).round() / 10.0) as f64 }

fn walk(i: usize, langs: &[Value], kids: &HashMap<String, Vec<usize>>, out: &mut Vec<String>) {
    let id = langs[i]["id"].as_str().unwrap().to_string();
    out.push(id.clone());
    if let Some(k) = kids.get(&id) {
        let mut k = k.clone();
        k.sort_by(|a, b| langs[*a]["order"].as_f64().unwrap_or(0.0).partial_cmp(&langs[*b]["order"].as_f64().unwrap_or(0.0)).unwrap());
        for c in k { walk(c, langs, kids, out); }
    }
}

fn main() -> anyhow::Result<()> {
    fs::create_dir_all(OUT)?;
    let views = rd("../data/views.json");
    let doc = rd("../data/languages.json");
    let pos = rd("../data/history/positions.json");
    let glosses: Vec<String> = views["glosses"].as_array().unwrap().iter().map(|g| g.as_str().unwrap().to_string()).collect();
    let w: Vec<f32> = glosses.iter().map(|g| gloss_weight(g)).collect();
    fs::write(format!("{OUT}/gloss-weights.json"), serde_json::to_string_pretty(&json!({"_readme": "Hand-set English-usage tiers (3 function words, pronouns and commonest verbs; 2 common; 1 other). No corpus is bundled.", "weights": glosses.iter().zip(&w).map(|(g, w)| json!([g, w])).collect::<Vec<_>>()}))?)?;

    let langs = doc["languages"].as_array().unwrap();
    let mut kids: HashMap<String, Vec<usize>> = HashMap::new();
    let mut roots = vec![];
    for (i, l) in langs.iter().enumerate() {
        match l["parentId"].as_str() { Some(p) => kids.entry(p.to_string()).or_default().push(i), None => roots.push(i) }
    }
    roots.sort_by(|a, b| langs[*a]["order"].as_f64().unwrap_or(0.0).partial_cmp(&langs[*b]["order"].as_f64().unwrap_or(0.0)).unwrap());
    let mut dfs: Vec<String> = vec![];
    for r in roots { walk(r, langs, &kids, &mut dfs); }
    let rank: HashMap<&str, usize> = dfs.iter().enumerate().map(|(i, s)| (s.as_str(), i)).collect();
    let byid: HashMap<&str, &Value> = langs.iter().map(|l| (l["id"].as_str().unwrap(), l)).collect();
    let vl = views["languages"].as_object().unwrap();
    let fam_order: Vec<String> = views["families"].as_object().unwrap().keys().cloned().collect();
    let fam_name = |f: &str| views["families"][f]["name"].as_str().unwrap_or(f).to_string();

    let mut living: Vec<String> = langs.iter().filter(|l| {
        let id = l["id"].as_str().unwrap();
        l["died"].is_null() && !l["diverged"].as_bool().unwrap_or(false) && !kids.contains_key(id) && vl.contains_key(id)
    }).map(|l| l["id"].as_str().unwrap().to_string()).collect();
    living.sort_by_key(|id| (fam_order.iter().position(|f| f == vl[id]["family"].as_str().unwrap_or("")).unwrap_or(999), rank[id.as_str()]));
    let n = living.len();
    eprintln!("{n} living languages");

    let ls: Vec<Lang> = living.iter().map(|id| {
        let v = &vl[id];
        let fam = v["family"].as_str().unwrap_or("?").to_string();
        let mut inv: HashSet<Vec<char>> = HashSet::new();
        for p in v["phonemes"].as_array().unwrap() { for s in segments(p.as_str().unwrap_or("")) { inv.insert(s.bases); } }
        let ws = v["words"].as_array().unwrap();
        let ids = v["ids"].as_array().unwrap();
        let (mut words, mut class, mut compound) = (vec![], vec![], vec![]);
        for g in 0..glosses.len() {
            let s = ws.get(g).and_then(|x| x.as_str()).unwrap_or("");
            words.push(if s.is_empty() { None } else { Some(segments(s)) });
            let (c, k) = core_class(ids.get(g).and_then(|x| x.as_str()).unwrap_or(""), &fam);
            class.push(c); compound.push(k);
        }
        Lang { id: id.clone(), name: byid[id.as_str()]["name"].as_str().unwrap_or(id).to_string(), fam, words, class, compound, inv }
    }).collect();

    // Shipped fit: the five non-Danish pairs. Danish is a known outlier (reduced, opaque speech that cognate
    // distance does not see), so the three Danish pairs are reported but kept out of the fit; the fit on all
    // eight (rmse ~13) is kept in summary.json for comparison.
    let dk: Vec<usize> = ANCHORS.iter().enumerate().filter(|(_, a)| a.0.contains("Danish") && a.0 != "Danish-German").map(|(i, _)| i).collect();
    let ((kappa, beta, ctx), rmse) = fit(&dk);
    let (p8, rmse8) = fit(&[]);
    let needed = |i: usize| -> f64 { let a = ANCHORS[i]; let (mut lo, mut hi) = (0.0f32, 1.5f32); for _ in 0..40 { let m = (lo + hi) / 2.0; if model_i(a.1, m, (kappa, beta, ctx)) > a.3 { lo = m } else { hi = m } } r1(lo) };
    // leave-one-out among the five fitted pairs; the Danish pairs were never fitted, so their error is already out of sample
    let loo: Vec<f32> = (0..ANCHORS.len()).map(|i| if dk.contains(&i) { model_i(ANCHORS[i].1, ANCHORS[i].2, (kappa, beta, ctx)) } else { let mut s = dk.clone(); s.push(i); let (p, _) = fit(&s); model_i(ANCHORS[i].1, ANCHORS[i].2, p) }).collect();
    eprintln!("fit (no Danish) kappa {kappa:.2} beta {beta:.2} ctx {ctx:.2} rmse {rmse:.1}; all eight rmse {rmse8:.1}");
    let anchors: Vec<Value> = ANCHORS.iter().enumerate().map(|(i, a)| json!({"pair": a.0, "in_fit": !dk.contains(&i), "lexical": a.1, "phonetic": a.2, "tested": a.3, "model": r1(model_i(a.1, a.2, (kappa, beta, ctx))), "error": r1(model_i(a.1, a.2, (kappa, beta, ctx)) - a.3), "leave_one_out": r1(loo[i]), "loo_error": r1(loo[i] - a.3), "model_all_eight_fit": r1(model_i(a.1, a.2, p8)), "phonetic_distance_that_would_match": needed(i)})).collect();

    // every ordered pair, in parallel
    let rows: Vec<Vec<(f32, f32, f32)>> = {
        use rayon::prelude::*;
        (0..n).into_par_iter().map(|i| (0..n).map(|j| {
            if i == j { return (100.0, 0.0, 0.0); }
            let st = compare(&ls[i], &ls[j], &w, kappa);
            ((ctx * 100.0 * st.p.powf(beta)).min(100.0), st.lex, st.pld)
        }).collect()).collect()
    };
    let mut dir = vec![0f32; n * n]; let mut lexm = vec![0f32; n * n]; let mut pldm = vec![0f32; n * n];
    for (i, r) in rows.into_iter().enumerate() { for (j, (d, l, p)) in r.into_iter().enumerate() { dir[i * n + j] = d; lexm[i * n + j] = l; pldm[i * n + j] = p; } }
    let mean = |i: usize, j: usize| (dir[i * n + j] + dir[j * n + i]) / 2.0;

    let mut csv = String::from("a,b,family_a,family_b,same_family,shared_pct,lexical_distance_pct,phonetic_distance_pct,a_understands_b_pct,b_understands_a_pct,mean_pct\n");
    for i in 0..n { for j in i + 1..n {
        let lx = (lexm[i * n + j] + lexm[j * n + i]) / 2.0;
        csv += &format!("{},{},{},{},{},{:.1},{:.1},{:.1},{:.1},{:.1},{:.1}\n", ls[i].id, ls[j].id, ls[i].fam, ls[j].fam, ls[i].fam == ls[j].fam,
            100.0 * (1.0 - lx), 100.0 * lx, 100.0 * (pldm[i * n + j] + pldm[j * n + i]) / 2.0, dir[i * n + j], dir[j * n + i], mean(i, j));
    } }
    fs::write(format!("{OUT}/pairs.csv"), csv)?;

    let q: Vec<i32> = dir.iter().map(|x| x.round() as i32).collect();
    let shared: Vec<i32> = lexm.iter().map(|x| ((1.0 - x) * 100.0).round() as i32).collect();
    fs::write(format!("{OUT}/matrix.json"), serde_json::to_string(&json!({
        "_readme": "dir[i*n+j] = how well language i's speaker understands language j (0-100). shared[i*n+j] = % of the weighted basic meanings the two share a source for. Order: families, then the chart's tree.",
        "n": n, "ids": ls.iter().map(|l| &l.id).collect::<Vec<_>>(), "names": ls.iter().map(|l| &l.name).collect::<Vec<_>>(),
        "families": ls.iter().map(|l| l.fam.clone()).collect::<Vec<_>>(), "familyNames": fam_order.iter().map(|f| json!([f, fam_name(f)])).collect::<Vec<_>>(),
        "dir": q, "shared": shared, "kappa": kappa, "beta": beta, "ctx": ctx,
    }))?)?;

    // extremes
    let mut within: Vec<(f32, usize, usize)> = vec![]; let mut across: Vec<(f32, usize, usize)> = vec![];
    for i in 0..n { for j in i + 1..n { (if ls[i].fam == ls[j].fam { &mut within } else { &mut across }).push((mean(i, j), i, j)); } }
    let fmt = |v: &[(f32, usize, usize)]| v.iter().map(|&(m, i, j)| json!({"a": ls[i].name, "b": ls[j].name, "mean": r1(m), "a_hears_b": dir[i * n + j].round(), "b_hears_a": dir[j * n + i].round(), "family_a": fam_name(&ls[i].fam), "family_b": fam_name(&ls[j].fam)})).collect::<Vec<_>>();
    let top = |v: &Vec<(f32, usize, usize)>, k: usize, hi: bool| { let mut v = v.clone(); v.sort_by(|a, b| if hi { b.0.partial_cmp(&a.0).unwrap() } else { a.0.partial_cmp(&b.0).unwrap() }); v.truncate(k); v };
    let mut asym: Vec<(f32, usize, usize)> = vec![];
    for i in 0..n { for j in 0..n { if i != j { asym.push((dir[i * n + j] - dir[j * n + i], i, j)); } } }
    asym.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
    let asym_out: Vec<Value> = asym.iter().take(12).map(|&(d, i, j)| json!({"listener": ls[i].name, "speaker": ls[j].name, "hears": dir[i * n + j].round(), "reverse": dir[j * n + i].round(), "gap": d.round()})).collect();
    let band = |v: &[(f32, usize, usize)]| { let c = |lo: f32, hi: f32| v.iter().filter(|x| x.0 >= lo && x.0 < hi).count(); json!({"pairs": v.len(), "under10": c(0.0, 10.0), "10to50": c(10.0, 50.0), "50to80": c(50.0, 80.0), "80plus": c(80.0, 101.0)}) };
    let mean_asym = { let mut s = 0.0; let mut c = 0; for i in 0..n { for j in i + 1..n { if mean(i, j) > 20.0 && mean(i, j) < 90.0 { s += (dir[i * n + j] - dir[j * n + i]).abs(); c += 1; } } } if c > 0 { s / c as f32 } else { 0.0 } };

    // dialect-continuum chains
    let mut chains = vec![];
    for fam in &fam_order {
        let idx: Vec<usize> = (0..n).filter(|&i| &ls[i].fam == fam).collect();
        if idx.len() < 3 { continue; }
        let link = |i: usize, j: usize| mean(i, j) >= 50.0;
        let mut best: Option<(usize, usize, usize)> = None;
        for &s in &idx {
            let mut d: HashMap<usize, usize> = HashMap::new(); d.insert(s, 0);
            let mut qd = VecDeque::from([s]);
            while let Some(u) = qd.pop_front() { for &v in &idx { if !d.contains_key(&v) && link(u, v) { d.insert(v, d[&u] + 1); qd.push_back(v); } } }
            for (&t, &h) in &d { if h >= 2 && mean(s, t) < 50.0 && best.map_or(true, |b| h > b.2) { best = Some((s, t, h)); } }
        }
        let mut seen = HashSet::new(); let mut comps = 0;
        for &s in &idx { if seen.insert(s) { comps += 1; let mut st = vec![s]; while let Some(u) = st.pop() { for &v in &idx { if link(u, v) && seen.insert(v) { st.push(v); } } } } }
        let mut e = json!({"family": fam_name(fam), "languages": idx.len(), "components_at_50": comps});
        if let Some((s, t, _)) = best {
            let mut dist_: HashMap<usize, f32> = HashMap::new(); let mut prev: HashMap<usize, usize> = HashMap::new(); dist_.insert(s, 0.0);
            let mut done = HashSet::new();
            loop {
                let u = idx.iter().filter(|x| !done.contains(*x) && dist_.contains_key(x)).min_by(|a, b| dist_[a].partial_cmp(&dist_[b]).unwrap()).copied();
                let Some(u) = u else { break };
                done.insert(u); if u == t { break; }
                for &v in &idx { if v != u && link(u, v) { let c = dist_[&u] - (mean(u, v) / 100.0).ln(); if dist_.get(&v).map_or(true, |&o| c < o) { dist_.insert(v, c); prev.insert(v, u); } } }
            }
            let mut path = vec![t]; while let Some(&p) = prev.get(path.last().unwrap()) { path.push(p); } path.reverse();
            e["chain"] = json!(path.iter().map(|&i| json!({"id": ls[i].id, "name": ls[i].name})).collect::<Vec<_>>());
            e["links"] = json!(path.windows(2).map(|p| r1(mean(p[0], p[1]))).collect::<Vec<_>>());
            e["ends_mean_pct"] = json!(r1(mean(s, t)));
            e["hops"] = json!(path.len() - 1);
        }
        chains.push(e);
    }
    let sums = json!({
        "n_living": n, "kappa": kappa, "beta": beta, "ctx": ctx, "fit_rmse_points": r1(rmse), "fit_all_eight": {"kappa": p8.0, "beta": p8.1, "ctx": p8.2, "rmse": r1(rmse8)}, "fitted_on": "six pairs: every Earth pair except Danish-Norwegian and Danish-Swedish (Danish-German stays in as the floor for unrelated languages)", "loo_rmse": r1((loo.iter().zip(ANCHORS).map(|(m, a)| (m - a.3).powi(2)).sum::<f32>() / 8.0).sqrt()), "anchors": anchors,
        "within_family": band(&within), "across_family": band(&across),
        "within_most": fmt(&top(&within, 12, true)), "within_least": fmt(&top(&within, 12, false)),
        "across_most": fmt(&top(&across, 12, true)), "across_least": fmt(&top(&across, 12, false)),
        "biggest_asymmetries": asym_out, "mean_asymmetry_for_partial_pairs": r1(mean_asym),
        "cross_family_pairs_over_50": across.iter().filter(|x| x.0 >= 50.0).count(),
    });
    fs::write(format!("{OUT}/summary.json"), serde_json::to_string_pretty(&sums)?)?;
    fs::write(format!("{OUT}/chains.json"), serde_json::to_string_pretty(&chains)?)?;

    // ---------------- heatmap
    let cell = 4u32; let m0 = 190u32;
    let mut img = RgbImage::from_pixel(m0 + n as u32 * cell + 20, m0 + n as u32 * cell + 20, Rgb([255, 255, 255]));
    for i in 0..n { for j in 0..n {
        let c = if i == j { [20, 20, 40] } else { ramp(mean(i, j) / 100.0) };
        for dx in 0..cell { for dy in 0..cell { img.put_pixel(m0 + j as u32 * cell + dx, m0 + i as u32 * cell + dy, Rgb(c)); } }
    } }
    let fcol = |f: &str| { let k = fam_order.iter().position(|x| x == f).unwrap_or(0); hsl((k as f32 * 47.0) % 360.0, 0.55, 0.5) };
    let fnt = font();
    let mut i = 0;
    while i < n {
        let mut j = i; while j < n && ls[j].fam == ls[i].fam { j += 1; }
        let c = fcol(&ls[i].fam);
        imageproc::drawing::draw_filled_rect_mut(&mut img, imageproc::rect::Rect::at(m0 as i32 - 12, (m0 + i as u32 * cell) as i32).of_size(8, (j - i) as u32 * cell), Rgb(c));
        imageproc::drawing::draw_filled_rect_mut(&mut img, imageproc::rect::Rect::at((m0 + i as u32 * cell) as i32, m0 as i32 - 12).of_size((j - i) as u32 * cell, 8), Rgb(c));
        if let Some(f) = &fnt { if j - i >= 4 { text(&mut img, f, 4, (m0 + i as u32 * cell) as i32 + ((j - i) as i32 * cell as i32) / 2 - 8, 14.0, &fam_name(&ls[i].fam), [30, 30, 40]); } }
        i = j;
    }
    if let Some(f) = &fnt {
        text(&mut img, f, 4, 6, 22.0, "How well a speaker of the row language follows the column language (mean of both directions)", [20, 20, 30]);
        for k in 0..=10 { imageproc::drawing::draw_filled_rect_mut(&mut img, imageproc::rect::Rect::at(4 + k * 28, 40).of_size(28, 14), Rgb(ramp(k as f32 / 10.0))); }
        text(&mut img, f, 4, 58, 14.0, "0%", [30, 30, 40]); text(&mut img, f, 262, 58, 14.0, "100%", [30, 30, 40]);
        text(&mut img, f, 330, 40, 14.0, "rows and columns ordered by family, then the chart's tree; coloured bars are the families", [30, 30, 40]);
    }
    img.save(format!("{OUT}/heatmap.png"))?;

    // ---------------- map
    let shapes = rd("../data/canon/country-shapes.json");
    let sc = 2.0f32;
    let mut map = RgbImage::from_pixel(2000, 1000, Rgb([214, 228, 238]));
    let proj = |lon: f64, lat: f64| (((lon + 180.0) / 360.0 * 1000.0) as f32 * sc, ((90.0 - lat) / 180.0 * 500.0) as f32 * sc);
    for (_, rings) in shapes["shapes"].as_object().unwrap() {
        for ring in rings.as_array().unwrap() {
            let mut pts: Vec<imageproc::point::Point<i32>> = ring.as_array().unwrap().iter().map(|p| { let (x, y) = proj(p[0].as_f64().unwrap(), p[1].as_f64().unwrap()); imageproc::point::Point::new(x as i32, y as i32) }).collect();
            pts.dedup(); if pts.len() > 1 && pts.first() == pts.last() { pts.pop(); }
            if pts.len() >= 3 { imageproc::drawing::draw_polygon_mut(&mut map, &pts, Rgb([240, 236, 224])); }
        }
    }
    let at = |id: &str| -> Option<(f32, f32, bool)> {
        let mut cur = id.to_string(); let mut own = true;
        for _ in 0..30 {
            if let Some(p) = pos["languages"].get(&cur) { return Some((p["x"].as_f64()? as f32 * sc, p["y"].as_f64()? as f32 * sc, own)); }
            own = false;
            match byid.get(cur.as_str()).and_then(|l| l["parentId"].as_str()) { Some(p) => cur = p.to_string(), None => return None }
        }
        None
    };
    let mut seen: HashMap<(i32, i32), u32> = HashMap::new();
    let pj: Vec<Option<(f32, f32, bool)>> = ls.iter().map(|l| at(&l.id).map(|(x, y, o)| {
        let k = seen.entry((x as i32, y as i32)).or_insert(0); *k += 1;
        let a = *k as f32 * 2.4; let r = (*k as f32 - 1.0).sqrt() * 5.0;
        (x + r * a.cos(), y + r * a.sin(), o)
    })).collect();
    let (mut drawn, mut cross) = (0, 0);
    let mut es: Vec<(f32, usize, usize)> = vec![];
    for i in 0..n { for j in i + 1..n { if pj[i].is_some() && pj[j].is_some() && mean(i, j) >= 50.0 { es.push((mean(i, j), i, j)); } } }
    es.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    for &(m, i, j) in &es {
        let (a, b) = (pj[i].unwrap(), pj[j].unwrap());
        if ls[i].fam == ls[j].fam { line(&mut map, (a.0, a.1), (b.0, b.1), [70, 70, 100], 0.10 + 0.25 * (m - 50.0) / 50.0); }
        else { cross += 1; line(&mut map, (a.0, a.1), (b.0, b.1), [200, 30, 30], 0.8); }
        drawn += 1;
    }
    for (i, p) in pj.iter().enumerate() { if let Some((x, y, own)) = p {
        imageproc::drawing::draw_filled_circle_mut(&mut map, (*x as i32, *y as i32), 4, Rgb([255, 255, 255]));
        imageproc::drawing::draw_filled_circle_mut(&mut map, (*x as i32, *y as i32), if *own { 3 } else { 2 }, Rgb(fcol(&ls[i].fam)));
    } }
    if let Some(f) = &fnt {
        text(&mut map, f, 16, 10, 34.0, "Who can follow whom: lines join languages whose speakers follow each other at least half (mean of both ways)", [20, 20, 30]);
        text(&mut map, f, 16, 52, 20.0, &format!("{} lines, {} across families (red); {} of {} living languages placed (those without their own point sit at their parent's)", drawn, cross, pj.iter().flatten().count(), n), [40, 40, 50]);
        let mut y = 90;
        for f2 in &fam_order { if !ls.iter().any(|l| &l.fam == f2) { continue; } imageproc::drawing::draw_filled_rect_mut(&mut map, imageproc::rect::Rect::at(16, y).of_size(16, 14), Rgb(fcol(f2))); text(&mut map, f, 38, y - 4, 17.0, &fam_name(f2), [20, 20, 30]); y += 20; }
    }
    map.save(format!("{OUT}/map.png"))?;
    eprintln!("map: {drawn} lines, {cross} cross-family");
    eprintln!("{}", serde_json::to_string_pretty(&json!({"within": sums["within_family"], "across": sums["across_family"], "anchors": sums["anchors"], "asym": sums["mean_asymmetry_for_partial_pairs"]}))?);
    Ok(())
}
