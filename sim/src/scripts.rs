//! Century maps of which SCRIPT each place wrote in (DJ's pick 3).
//!
//! Each cell's run language is mapped to a chart language the way cities.rs
//! does (matched, ancestor of a matched one, else the nearest matched relative
//! of its family), then to the chart stage alive that century, then to the
//! script that stage used by data/history/script-history.json (the latest event
//! at or before the year, found up the chart's stage chain when a stage has none
//! of its own). Colour is the script LINE: descendants of one root script share
//! a hue. Unwritten places are pale; what Andah's historians could not know is
//! faded and hatched as on the other maps.
//!
//! Writing in a state is the state's (DJ, 20 Dec 2026, on 400 AFA's Sakernlesi
//! land: "was there no writing here? this is a major population centre"). On
//! Earth the literate class writes the rulers' script even where the commoners
//! speak something else: Latin across Roman Gaul and Hispania, Aramaic in the
//! Achaemenid chancery, Chinese characters across the Han. So a cell inside a
//! civilisation on DJ's own rulers map (the latest yearly map at or before the
//! century; grey and white land is not a civ) writes the script of that civ's
//! language (data/history/civs.json) when that language writes that year, with
//! the reason "rule"; otherwise it keeps its run language's script. A speech
//! that writes a script of its own ("own"), its colonists' ("colony"), its
//! faith's ("religion") or one script-history.json already gives it from a ruler
//! ("rule") keeps it under foreign rule, as the Roman East kept Greek, Egypt
//! Demotic under the Achaemenids, and the Ottomans' Christians Greek, Cyrillic
//! and Armenian. Only unwritten land and scripts held through family or a
//! neighbour give way to the ruler's.
//!
//! A written people's script gives way only after RULE_LAG years of the same
//! rule (DJ, 20 Dec 2026: "look at earth to know"): the thin written traditions
//! of the West, Iberian and Etruscan, yielded to Latin some two centuries into
//! Roman rule; Gaul, unwritten, took Latin within the first. Unwritten land takes
//! the ruler's script at once.
//!
//! Written to data/sim/<run>/maps/scripts/ (a PNG per century, scripts.gif,
//! index.html, scripts.json). Run by `andah-sim scripts <run>`.

/// Years of one civ's rule before a written people takes its script (script-history.js's lag under a ruler).
const RULE_LAG: i32 = 130;
use crate::chart::{Chart, Targets};
use crate::grid::*;
use crate::langs::History;
use crate::render::{font, text, year_label};
use crate::sim::{Run, NONE};
use anyhow::Result;
use image::{Rgb, RgbImage};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};

struct Ev { year: i32, line: usize, reason: String }
struct Line { id: String, name: String, label: String, root: usize, year: i32, rgb: [u8; 3] }

struct Hist { lines: Vec<Line>, events: HashMap<String, Vec<Ev>>, unwritten: Vec<String> }

fn hsl(h: f32, s: f32, l: f32) -> [u8; 3] {
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let hp = (h.rem_euclid(360.0)) / 60.0;
    let x = c * (1.0 - (hp % 2.0 - 1.0).abs());
    let (r, g, b) = match hp as u32 { 0 => (c, x, 0.0), 1 => (x, c, 0.0), 2 => (0.0, c, x), 3 => (0.0, x, c), 4 => (x, 0.0, c), _ => (c, 0.0, x) };
    let m = l - c / 2.0;
    [((r + m) * 255.0) as u8, ((g + m) * 255.0) as u8, ((b + m) * 255.0) as u8]
}

fn load_hist() -> Result<Hist> {
    let v: Value = serde_json::from_str(&std::fs::read_to_string(root().join("data/history/script-history.json"))?)?;
    let lines_v = v["lines"].as_object().cloned().unwrap_or_default();
    // roots in order of first appearance, hue per root; lines of a root in year order get lightness/hue steps
    let mut ids: Vec<(String, Value)> = lines_v.into_iter().collect();
    ids.sort_by_key(|(k, l)| (l["year"].as_i64().unwrap_or(0), k.clone()));
    let hues: HashMap<&str, f32> = [("alz-proto", 215.0), ("qu-proto", 22.0), ("dah-proto", 135.0), ("are-proto", 290.0)].into_iter().collect();
    let mut seen: HashMap<String, usize> = HashMap::new();
    let index: HashMap<String, usize> = ids.iter().enumerate().map(|(i, (k, _))| (k.clone(), i)).collect();
    let mut lines = vec![];
    for (k, l) in &ids {
        let root = l["root"].as_str().unwrap_or(k).to_string();
        let n = seen.entry(root.clone()).or_insert(0);
        let j = *n;
        *n += 1;
        let base = hues.get(root.as_str()).cloned().unwrap_or(0.0);
        let rgb = if j == 0 { hsl(base, 0.62, 0.50) } else {
            let light = [0.34, 0.62, 0.46, 0.72][j % 4];
            hsl(base + ((j as f32 * 7.0) % 38.0) - 19.0, 0.58 + 0.05 * (j % 3) as f32, light)
        };
        lines.push(Line { id: k.clone(), name: l["name"].as_str().unwrap_or(k).to_string(), label: l["label"].as_str().unwrap_or(k).to_string(),
            root: *index.get(&root).unwrap_or(&0), year: l["year"].as_i64().unwrap_or(0) as i32, rgb });
    }
    let mut events: HashMap<String, Vec<Ev>> = HashMap::new();
    for (lang, evs) in v["languages"].as_object().cloned().unwrap_or_default() {
        let mut out: Vec<Ev> = vec![];
        for e in evs.as_array().cloned().unwrap_or_default() {
            let Some(&li) = e["line"].as_str().and_then(|s| index.get(s)) else { continue };
            out.push(Ev { year: e["year"].as_i64().unwrap_or(0) as i32, line: li, reason: e["reason"].as_str().unwrap_or("").to_string() });
        }
        out.sort_by_key(|e| e.year);
        events.insert(lang, out);
    }
    let unwritten = v["unwritten"].as_array().cloned().unwrap_or_default().iter().filter_map(|s| s.as_str().map(String::from)).collect();
    Ok(Hist { lines, events, unwritten })
}

impl Hist {
    /// The script line a chart language wrote in `year`, with the reason it did.
    /// A language with no event of its own takes its chart parent's (a stage of the same speech).
    fn script(&self, chart: &Chart, c: usize, year: i32) -> Option<(usize, &str)> {
        let mut cur = Some(c);
        let mut guard = 0;
        while let Some(i) = cur {
            let id = &chart.langs[i].id;
            if self.unwritten.contains(id) { return None; }
            if let Some(evs) = self.events.get(id) {
                let ev = evs.iter().rev().find(|e| e.year <= year)?;
                // the line must have begun
                if self.lines[ev.line].year > year { return None; }
                return Some((ev.line, &ev.reason));
            }
            cur = chart.langs[i].parent;
            guard += 1;
            if guard > 100 { break; }
        }
        None
    }
}

const PALE: [u8; 3] = [236, 230, 212];
const EMPTY: [u8; 3] = [250, 250, 246];
const SEA: [u8; 3] = [170, 196, 222];

pub fn write(name: &str, run: &Run, h: &History, land: &Land, chart: &Chart, t: &Targets) -> Result<()> {
    let sh = load_hist()?;
    // DJ's rulers maps: each civ's language, by its key in civs.json (frames.bin's own copy as a fallback)
    let fr: crate::prep::Frames = crate::prep::load("frames.bin")?;
    let civs_json: Value = serde_json::from_str(&std::fs::read_to_string(root().join("data/history/civs.json"))?)?;
    let civ_lang: Vec<Option<usize>> = fr.civs.iter().map(|c| {
        civs_json["civs"][&c.key]["lang"].as_str().map(String::from).or(c.lang.clone()).and_then(|id| chart.index.get(&id).cloned())
    }).collect();
    let (m, line) = crate::cities::lines(land, h, run, t);
    let mut anchors: Vec<(usize, f32, f32, u32)> = vec![];
    for (&r, &c) in &m {
        if let Some(f) = run.stocks[h.langs[r as usize].stock as usize].family { anchors.push((f, h.langs[r as usize].x, h.langs[r as usize].y, c)); }
    }
    // run language -> chart language (matched, ancestor, else the nearest matched relative of its family)
    let mut chart_of: HashMap<u32, Option<u32>> = HashMap::new();
    let mut resolve = |l: u32| -> Option<u32> {
        *chart_of.entry(l).or_insert_with(|| {
            if let Some(&(c, _)) = line.get(&l) { return Some(c); }
            let lg = &h.langs[l as usize];
            let f = run.stocks[lg.stock as usize].family?;
            anchors.iter().filter(|a| a.0 == f)
                .map(|a| ((a.1 - lg.x).powi(2) + (a.2 - lg.y).powi(2), a.3))
                .min_by(|a, b| a.0.partial_cmp(&b.0).unwrap().then(a.1.cmp(&b.1))).map(|a| a.1)
        })
    };
    let chart_at = |c: u32, year: i32| -> usize {
        for a in chart.ancestors(c as usize) { if chart.langs[a].born <= year { return a; } }
        chart.langs[c as usize].root
    };
    let dir = out_dir().join(name).join("maps").join("scripts");
    std::fs::create_dir_all(&dir)?;
    let f = font();
    let scale = 2u32;
    let nl = sh.lines.len();
    let mut summary: Vec<Value> = vec![];
    let mut files: Vec<(i32, String)> = vec![];
    let mut frames: Vec<RgbImage> = vec![];
    let mut first_written: Option<i32> = None;
    let civ_at = |f: &crate::prep::Frame, i: usize| -> Option<i32> {
        let pi = f.polity[i] as usize;
        if pi == 0 { return None; }
        let p = &f.polities[pi - 1];
        if p.kind != crate::prep::Kind::Civ || p.civ < 0 { None } else { Some(p.civ) }
    };
    for (k, snap) in run.snapshots.iter().enumerate() {
        let yr = snap.year;
        if yr % 100 != 0 && yr != 1765 { continue; }
        // per cell: Some(line, reason) | None (unwritten)
        let mut memo: HashMap<(u32, i32), Option<(usize, String)>> = HashMap::new();
        // the ruling civ's script this century, from the latest rulers map at or before it
        let frame = fr.frames.iter().rev().find(|f| f.year <= yr);
        let mut civ_memo: HashMap<i32, Option<usize>> = HashMap::new();
        let mut ruled_unknown = 0usize;
        let mut switched = 0f64;
        let mut switches: HashMap<(String, String, String, String), f64> = HashMap::new();
        let mut cell: Vec<Option<(usize, String)>> = vec![None; land.n];
        let mut area = vec![0f64; nl];
        let mut by_reason: BTreeMap<String, f64> = BTreeMap::new();
        let (mut unw, mut tot) = (0f64, 0f64);
        for i in 0..land.n {
            let l = h.labels[k][i];
            if l == u32::MAX || snap.pop[i] <= 0.0 { continue; }
            let km = land.km2[i] as f64;
            tot += km;
            let r = memo.entry((l, 0)).or_insert_with(|| {
                resolve(l).and_then(|c| { let ci = chart_at(c, yr); sh.script(chart, ci, yr).map(|(li, why)| (li, why.to_string())) })
            }).clone();
            let civ = frame.and_then(|f| civ_at(f, i));
            let ruled = civ.and_then(|cv| *civ_memo.entry(cv).or_insert_with(|| {
                let c = civ_lang.get(cv as usize).cloned().flatten()?;
                sh.script(chart, chart_at(c as u32, yr), yr).map(|(li, _)| li)
            }));
            // a people with a script of its own, its colonists', its faith's, or one script-history.json
            // already gives it from a ruler, keeps it under foreign rule: the Roman East kept Greek, Egypt
            // Demotic under the Achaemenids, the Ottomans' Christians Greek, Cyrillic and Armenian
            // a written people takes the ruler's script only after generations of the same rule (RULE_LAG years, as
            // script-history.js): Iberian and Etruscan gave way to Latin some two centuries into Roman rule, while
            // unwritten Gaul took Latin within the first
            let held = |cv: i32| fr.frames.iter().filter(|f| f.year > yr - RULE_LAG && f.year <= yr).all(|f| civ_at(f, i) == Some(cv))
                && fr.frames.iter().any(|f| f.year <= yr - RULE_LAG + 10);
            let r = match (ruled, r) {
                (Some(li), Some((lo, why))) if lo == li || matches!(why.as_str(), "own" | "colony" | "rule" | "religion") => Some((lo, why)),
                (Some(_), Some((lo, why))) if !held(civ.unwrap_or(-1)) => Some((lo, why)),
                (Some(li), old) => {
                    if !snap.known[i] { ruled_unknown += 1; }
                    if let Some((lo, why)) = &old {
                        switched += km;
                        let cv = civ.unwrap_or(-1);
                        *switches.entry((fr.civs[cv as usize].name.clone(), sh.lines[*lo].id.clone(), why.clone(), sh.lines[li].id.clone())).or_default() += km;
                    }
                    Some((li, "rule".to_string()))
                }
                (None, r) => r,
            };
            match &r {
                Some((li, why)) => { area[*li] += km; *by_reason.entry(why.clone()).or_default() += km; }
                None => unw += km,
            }
            cell[i] = r;
        }
        if area.iter().sum::<f64>() <= 0.0 && first_written.is_none() { continue; }
        first_written.get_or_insert(yr);
        let mut img = RgbImage::from_pixel(GW as u32 * scale, GH as u32 * scale, Rgb(SEA));
        let colour = |i: usize| -> [u8; 3] {
            let l = h.labels[k][i];
            if l == u32::MAX || snap.pop[i] <= 0.0 { EMPTY } else {
                match &cell[i] { Some((li, _)) => sh.lines[*li].rgb, None => PALE }
            }
        };
        let key = |i: usize| -> i64 { match &cell[i] { Some((li, _)) => *li as i64, None => if h.labels[k][i] == u32::MAX || snap.pop[i] <= 0.0 { -2 } else { -1 } } };
        for i in 0..land.n {
            let (x, y) = (land.x[i] as u32 * scale, land.y[i] as u32 * scale);
            let (gx, gy) = (land.x[i] as usize, land.y[i] as usize);
            let edge = |o: u32| o != u32::MAX && key(o as usize) != key(i) && key(o as usize) != -2 && key(i) != -2;
            let border = (gx + 1 < GW && edge(land.of_grid[gy * GW + gx + 1])) || (gy + 1 < GH && edge(land.of_grid[(gy + 1) * GW + gx]));
            for dy in 0..scale { for dx in 0..scale {
                let mut c = colour(i);
                if border && (dx == scale - 1 || dy == scale - 1) { c = [(c[0] as u32 * 3 / 4) as u8, (c[1] as u32 * 3 / 4) as u8, (c[2] as u32 * 3 / 4) as u8]; }
                if !snap.known[i] {
                    c = [((c[0] as u32 + 2 * 246) / 3) as u8, ((c[1] as u32 + 2 * 246) / 3) as u8, ((c[2] as u32 + 2 * 242) / 3) as u8];
                    if (dx + dy) % 4 == 0 && dy % 2 == 0 { c = [c[0].saturating_sub(14), c[1].saturating_sub(14), c[2].saturating_sub(14)]; }
                }
                img.put_pixel(x + dx, y + dy, Rgb(c));
            } }
        }
        // labels: the biggest connected patch of each script, named by the script
        let mut comp = vec![u32::MAX; land.n];
        let mut patches: Vec<(usize, f64, f64, f64)> = vec![]; // line, km2, mean x, mean y
        for s in 0..land.n {
            let Some((li, _)) = &cell[s] else { continue };
            if comp[s] != u32::MAX { continue; }
            comp[s] = patches.len() as u32;
            let (mut km, mut sx, mut sy) = (0f64, 0f64, 0f64);
            let mut stack = vec![s];
            while let Some(i) = stack.pop() {
                let w = land.km2[i] as f64;
                km += w; sx += land.x[i] as f64 * w; sy += land.y[i] as f64 * w;
                let (gx, gy) = (land.x[i] as i32, land.y[i] as i32);
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let (xx, yy) = (gx + dx, gy + dy);
                    if xx < 0 || yy < 0 || xx >= GW as i32 || yy >= GH as i32 { continue; }
                    let o = land.of_grid[yy as usize * GW + xx as usize];
                    if o == u32::MAX { continue; }
                    let o = o as usize;
                    if comp[o] == u32::MAX && matches!(&cell[o], Some((lo, _)) if lo == li) { comp[o] = patches.len() as u32; stack.push(o); }
                }
            }
            patches.push((*li, km, sx / km, sy / km));
        }
        patches.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        let mut labels: Vec<(i32, i32, String)> = vec![];
        let mut used_lines: HashMap<usize, usize> = HashMap::new();
        for (li, km, x, y) in &patches {
            if *km < 350_000.0 { break; }
            let cnt = used_lines.entry(*li).or_insert(0);
            if *cnt >= 2 || (*cnt == 1 && *km < 1_500_000.0) { continue; }
            let nm = sh.lines[*li].name.replace(" script", "").replace(" proto-writing", " proto-writing");
            let w = nm.chars().count() as f64 * 4.2;
            let (bx, by) = (*x - w / 2.0, *y);
            if labels.iter().any(|l| ((l.0 as f64 + l.2.chars().count() as f64 * 2.1) - (bx + w / 2.0)).abs() < (w + l.2.chars().count() as f64 * 4.2) / 2.0 && (l.1 as f64 - by).abs() < 7.0) { continue; }
            *cnt += 1;
            labels.push((bx as i32, by as i32, nm));
        }
        if let Some(f) = &f {
            for (x, y, s) in &labels {
                text(&mut img, f, x * scale as i32 + 1, y * scale as i32 + 1, 17.0, s, [255, 255, 255]);
                text(&mut img, f, x * scale as i32, y * scale as i32, 17.0, s, [10, 10, 20]);
            }
            // legend: the scripts written this century, by root, with their area
            let mut present: Vec<usize> = (0..nl).filter(|&i| area[i] > 150_000.0).collect();
            present.sort_by_key(|&i| (sh.lines[i].root, sh.lines[i].year));
            let hgt = 90 + (present.len() as i32 + 2) * 20;
            for yy in 6..(6 + hgt).min(GH as i32 * scale as i32) { for xx in 6..360 {
                let p = img.get_pixel_mut(xx as u32, yy as u32);
                *p = Rgb([((p[0] as u32 + 255 * 2) / 3) as u8, ((p[1] as u32 + 255 * 2) / 3) as u8, ((p[2] as u32 + 255 * 2) / 3) as u8]);
            } }
            text(&mut img, f, 16, 10, 40.0, &year_label(yr), [20, 20, 30]);
            let mut y = 62;
            for &i in &present {
                imageproc::drawing::draw_filled_rect_mut(&mut img, imageproc::rect::Rect::at(16, y).of_size(22, 15), Rgb(sh.lines[i].rgb));
                text(&mut img, f, 44, y - 3, 16.0, &sh.lines[i].name, [20, 20, 30]);
                y += 20;
            }
            imageproc::drawing::draw_filled_rect_mut(&mut img, imageproc::rect::Rect::at(16, y).of_size(22, 15), Rgb(PALE));
            text(&mut img, f, 44, y - 3, 16.0, "not written yet (no script)", [20, 20, 30]);
            y += 20;
            text(&mut img, f, 16, y, 14.0, "faded: unknown to Andah's historians. Hue = root script.", [20, 20, 30]);
        }
        let file = format!("{:04}_{}.png", yr + 2000 + 20000, year_label(yr).replace(' ', "_"));
        img.save(dir.join(&file))?;
        let small = image::imageops::resize(&img, 1200, 600, image::imageops::FilterType::Triangle);
        frames.push(small);
        files.push((yr, file));
        let lines_json: BTreeMap<String, f64> = (0..nl).filter(|&i| area[i] > 0.0).map(|i| (sh.lines[i].id.clone(), (area[i] / 1000.0).round())).collect();
        summary.push(serde_json::json!({ "year": yr, "inhabited_km2": tot.round(), "unwritten_km2": unw.round(), "switched_to_rulers_km2": switched.round(), "rulers_map": frame.map(|f| f.year), "written_by_line_kkm2": lines_json, "written_by_reason_kkm2": by_reason.iter().map(|(a, b)| (a.clone(), (b / 1000.0).round())).collect::<BTreeMap<_, _>>() }));
        eprintln!("{:>6}: {:>5.1}% of inhabited land written, {} scripts, {:.0} kkm2 by rule (map {}){}", year_label(yr), 100.0 * (tot - unw) / tot.max(1.0), area.iter().filter(|a| **a > 0.0).count(),
            by_reason.get("rule").cloned().unwrap_or(0.0) / 1000.0, frame.map_or("none".to_string(), |f| year_label(f.year)),
            if ruled_unknown > 0 { format!(", {ruled_unknown} ruled cells the run thinks unknown") } else { String::new() });
        if switched > 0.0 {
            let mut sw: Vec<_> = switches.into_iter().collect();
            sw.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap().then(a.0.cmp(&b.0)));
            eprintln!("        {:.0} kkm2 switched script to the ruler's; most: {}", switched / 1000.0,
                sw.iter().take(if yr == 1765 || yr == 1200 || yr == 400 { 10 } else { 3 }).map(|((c, a, w, b), km)| format!("{c}: {a} ({w}) -> {b} {:.0}k", km / 1000.0)).collect::<Vec<_>>().join("; "));
        }
    }
    // GIF
    {
        use image::codecs::gif::{GifEncoder, Repeat};
        let out = std::fs::File::create(dir.join("scripts.gif"))?;
        let mut enc = GifEncoder::new_with_speed(out, 20);
        enc.set_repeat(Repeat::Infinite)?;
        // DJ, 20 Dec 2026: "sped up the old parts, the old parts take so long"
        for (fr, (yr, _)) in frames.iter().zip(&files) {
            let ms = if *yr == 1765 { 3000 } else if *yr < 0 { 120 } else if *yr < 800 { 300 } else { 700 };
            let rgba = image::DynamicImage::ImageRgb8(fr.clone()).to_rgba8();
            enc.encode_frame(image::Frame::from_parts(rgba, 0, 0, image::Delay::from_numer_denom_ms(ms, 1)))?;
        }
    }
    std::fs::write(dir.join("scripts.json"), serde_json::to_string(&serde_json::json!({
        "_readme": "Per century: inhabited km2, km2 with no script, and written km2 (thousands) by script line and by the reason the language took it (own, family, religion, rule, neighbour, colony; script-history.json). 'rule' also covers land inside a civilisation on DJ's rulers map (rulers_map = its year) written in the ruling civ's script: where its own speech had none, or had one only through family or a neighbour (switched_to_rulers_km2); a speech whose script is its own, its colonists', its faith's or already a ruler's keeps it. Made by `andah-sim scripts`.",
        "run": name, "centuries": summary,
        "lines": sh.lines.iter().map(|l| serde_json::json!({"id": l.id, "name": l.name, "label": l.label, "rgb": format!("#{:02x}{:02x}{:02x}", l.rgb[0], l.rgb[1], l.rgb[2])})).collect::<Vec<_>>(),
    }))?)?;
    let mut html = String::from("<!doctype html><meta charset=utf-8><title>Which script each place wrote in</title><style>body{font:15px Segoe UI,sans-serif;background:#f4f1ea;margin:20px}img{max-width:100%;display:block;margin:4px 0 18px}h2{margin:0}</style><h1>Which script each place wrote in, century by century</h1><p>Colour is the script's line; scripts grown from one root share a hue (blue Alzurian, orange Quian, green Dahen, purple Areoix Lie). Pale = no script yet. Faded = unknown to Andah's historians. Inside a civilisation on DJ's rulers map, the ruling civ's script (its language in civs.json, where that language writes): the state's clerks write the state's script, as Latin in Roman Gaul; a people whose script is its own, its faith's or its colonists' keeps it, as Greek in the Roman East. Elsewhere, the run's languages, mapped to the chart. Scripts: data/history/script-history.json.</p><p><img src=scripts.gif style='max-width:900px'></p>\n");
    for (yr, f) in &files { html.push_str(&format!("<h2>{}</h2><img loading=lazy src=\"{}\">\n", year_label(*yr), f)); }
    std::fs::write(dir.join("index.html"), html)?;
    let _ = NONE;
    eprintln!("{} century maps in {}", files.len(), dir.display());
    Ok(())
}
