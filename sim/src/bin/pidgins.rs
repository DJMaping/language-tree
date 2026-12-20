//! pidgins: trade pidgins at busy ports before Lastnu (DJ, 20 Dec 2026: "yes"
//! to "simple mixed languages at busy ports before Lastnu existed").
//! Proposals only: nothing goes on the chart.
//!
//!   pidgins ports    where and when several languages met at a port  -> data/sim/pidgins/ports.json
//!   (then)  node --max-old-space-size=12000 sim/node/extract-pidgin-inputs.mjs   (the word engine, read-only)
//!   pidgins build    each pidgin (andah_engine::contact::pidgin)    -> data/sim/pidgins/<id>.json, index.json
//!   pidgins render   map.png
//!
//! Run from the repo root: target/release/pidgins <step>

use ab_glyph::{FontRef, PxScale};
use anyhow::{Context, Result};
use image::{Rgb, RgbImage};
use imageproc::drawing::{draw_filled_circle_mut, draw_hollow_circle_mut, draw_line_segment_mut, draw_text_mut};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet, HashMap};

#[path = "../grid.rs"]
#[allow(dead_code)]
mod grid;

const OUT: &str = "data/sim/pidgins";
/// Lastnu, the common trade language, is born c.1700 on the chart: a pidgin is made only before it.
const LASTNU: i64 = 1700;

fn read(p: &str) -> Result<Value> {
    let s = std::fs::read_to_string(p).with_context(|| p.to_string())?;
    Ok(serde_json::from_str(&s)?)
}
fn write(p: &str, v: &Value) -> Result<()> {
    if let Some(d) = std::path::Path::new(p).parent() { std::fs::create_dir_all(d)?; }
    std::fs::write(p, andah_engine::js::stringify_pretty(v, 2))?;
    Ok(())
}
fn s<'a>(v: &'a Value, k: &str) -> &'a str { v[k].as_str().unwrap_or("") }
fn f(v: &Value, k: &str) -> f64 { v[k].as_f64().unwrap_or(0.0) }
fn slug(x: &str) -> String {
    let mut o = String::new();
    for c in x.to_lowercase().chars() { if c.is_ascii_alphanumeric() { o.push(c) } else if !o.ends_with('-') { o.push('-') } }
    o.trim_matches('-').to_string()
}

struct Chart { born: HashMap<String, i64>, died: HashMap<String, Option<i64>>, root: HashMap<String, String>, name: HashMap<String, String> }
fn chart() -> Result<Chart> {
    let doc = read("data/languages.json")?;
    let langs = doc["languages"].as_array().unwrap();
    let parent: HashMap<String, Option<String>> = langs.iter().map(|l| (s(l, "id").to_string(), l["parentId"].as_str().map(|x| x.to_string()))).collect();
    let mut c = Chart { born: HashMap::new(), died: HashMap::new(), root: HashMap::new(), name: HashMap::new() };
    for l in langs {
        let id = s(l, "id").to_string();
        let mut r = id.clone();
        let mut n = 0;
        while let Some(Some(p)) = parent.get(&r) { r = p.clone(); n += 1; if n > 80 { break; } }
        c.root.insert(id.clone(), r);
        c.born.insert(id.clone(), l["born"].as_i64().unwrap_or(0));
        c.died.insert(id.clone(), l["died"].as_i64());
        c.name.insert(id.clone(), s(l, "name").to_string());
    }
    Ok(c)
}
impl Chart {
    fn alive(&self, id: &str, y: i64) -> bool { self.born.get(id).map_or(false, |&b| b <= y) && self.died.get(id).map_or(false, |d| d.map_or(true, |d| d > y)) }
    fn family_name(&self, id: &str) -> String { let r = &self.root[id]; self.name.get(r).cloned().unwrap_or_else(|| r.clone()).trim_start_matches("Proto-").to_string() }
}

/// The method, in words, for the readme of every output.
const METHOD: &str = "A port is a coastal canon town (the sim's coast cells) whose language, that century, had sea contact (data/cache/years/contacts.json, kind sea: coasts facing each other across water on DJ's yearly maps) with two or more chart languages of other families at once, so three or more languages met and none ruled the others (no superstrate contact between them that century in data/sim/steered/contact.json). Earth: Whinnom's tertiary hybridization (three or more languages make a stable pidgin; Russenorsk is the two-language exception); the Mediterranean Lingua Franca, Chinook Jargon, Russenorsk, Hiri Motu. The pidgin's years are when the two strongest partners' contacts overlap, cut at c.1700 (Lastnu). Weight of each language: its canon towns' people that century (the sim's city-languages.json), the host's times 1.5 (the market is on its shore), a trader's divided by 1 + km/300 (nearer traders come more often). The town and the years are derived from the data and are proposals, not lore.";

fn ports() -> Result<()> {
    let ch = chart()?;
    let land: grid::Land = bincode::deserialize_from(std::io::BufReader::new(std::fs::File::open("sim/cache/land.bin").context("sim/cache/land.bin (copy it from the main checkout, or run `andah-sim prep`)")?))?;
    let coastal = |x: f64, y: f64| -> bool {
        let (cx, cy) = (x.round() as i64, y.round() as i64);
        for dy in -1..=1 { for dx in -1..=1 {
            let (nx, ny) = ((cx + dx).rem_euclid(grid::GW as i64) as usize, cy + dy);
            if ny < 0 || ny >= grid::GH as i64 { continue; }
            if let Some(i) = land.idx(nx, ny as usize) { if land.coast[i] { return true; } }
        } }
        false
    };
    let contacts = read("data/cache/years/contacts.json")?;
    let sea: Vec<&Value> = contacts["contacts"].as_array().unwrap().iter()
        .filter(|c| s(c, "kind") == "sea" && ch.root.contains_key(s(c, "a")) && ch.root.contains_key(s(c, "b")) && ch.root[s(c, "a")] != ch.root[s(c, "b")])
        .collect();
    // superstrate pairs per century (one people ruling the other): not a trade pidgin's setting
    let hist = read("data/sim/steered/contact.json")?;
    let mut rules: BTreeSet<(String, String, i64)> = BTreeSet::new();
    for b in hist["batches"].as_array().unwrap() {
        if s(b, "kind") != "superstrate" { continue; }
        if let (Some(a), Some(t)) = (b["fromChart"].as_str(), b["toChart"].as_str()) { rules.insert((a.to_string(), t.to_string(), b["year"].as_i64().unwrap_or(0))); }
    }
    let cl = read("data/sim/steered/city-languages.json")?;
    let cities = cl["cities"].as_array().unwrap();
    let lanes = read("data/canon/sea-lanes.json")?;
    let creoles = read("data/sim/creoles/summary.json").ok();

    struct Cand { year: i64, host: String, partners: Vec<(String, f64, i64, i64, f64)>, city: String, nation: String, x: f64, y: f64, host_w: f64, from: i64, until: i64, score: f64 }
    let mut cands: Vec<Cand> = vec![];
    for year in (-500..LASTNU).step_by(100) {
        let mid = year + 50;
        // each chart language's canon towns this century
        let mut towns: BTreeMap<String, Vec<(&Value, f64)>> = BTreeMap::new();
        for c in cities {
            if let Some(cc) = c["centuries"].as_array().unwrap().iter().find(|x| x["year"].as_i64() == Some(year)) {
                if let Some(chl) = cc["chart"].as_str() { towns.entry(chl.to_string()).or_default().push((c, f(cc, "pop"))); }
            }
        }
        let pop_of = |l: &str| towns.get(l).map_or(0.0, |v| v.iter().map(|t| t.1).sum::<f64>());
        let mut partners: BTreeMap<String, Vec<(String, f64, i64, i64)>> = BTreeMap::new();
        for c in &sea {
            let (from, to) = (c["from"].as_i64().unwrap(), c["to"].as_i64().unwrap());
            let (a0, b0) = (from.max(year), to.min(year + 100).min(LASTNU));
            if b0 - a0 < 50 { continue; }
            for (a, b) in [(s(c, "a"), s(c, "b")), (s(c, "b"), s(c, "a"))] {
                if !ch.alive(a, mid) || !ch.alive(b, mid) { continue; }
                if rules.contains(&(b.to_string(), a.to_string(), year)) || rules.contains(&(a.to_string(), b.to_string(), year)) { continue; }
                let v = partners.entry(a.to_string()).or_default();
                if !v.iter().any(|p| p.0 == b) { v.push((b.to_string(), f(c, "km"), from, to)); }
            }
        }
        for (host, ps) in partners {
            if ps.len() < 2 { continue; }
            // the host's busiest coastal town
            let Some(ts) = towns.get(&host) else { continue };
            let Some(&(town, tpop)) = ts.iter().filter(|(t, _)| coastal(f(t, "x"), f(t, "y"))).max_by(|a, b| a.1.partial_cmp(&b.1).unwrap().then(s(b.0, "name").cmp(s(a.0, "name")))) else { continue };
            let host_w = (1.0 + pop_of(&host) / 1e5) * 1.5;
            let mut pw: Vec<(String, f64, i64, i64, f64)> = ps.iter().map(|(b, km, fr, to)| (b.clone(), (1.0 + pop_of(b) / 1e5) / (1.0 + km / 300.0), *fr, *to, *km)).collect();
            pw.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap().then(a.0.cmp(&b.0)));
            pw.truncate(3);
            let from = pw[0].2.max(pw[1].2).max(ch.born[&host]);
            let until = pw[0].3.min(pw[1].3).min(LASTNU);
            if until - from < 50 { continue; }
            let pw: Vec<_> = pw.into_iter().filter(|p| p.3.min(until) - p.2.max(from) >= (until - from) / 2).collect();
            if pw.len() < 2 { continue; }
            let fams: BTreeSet<&String> = std::iter::once(&ch.root[&host]).chain(pw.iter().map(|p| &ch.root[&p.0])).collect();
            let score = fams.len() as f64 * 3.0 + pw.len() as f64 + (host_w + pw.iter().map(|p| p.1).sum::<f64>()).ln() + (until - from) as f64 / 200.0;
            cands.push(Cand { year, host: host.clone(), partners: pw, city: s(town, "name").into(), nation: s(town, "nation").into(), x: f(town, "x"), y: f(town, "y"), host_w, from, until, score: score + tpop / 1e7 });
        }
    }
    cands.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap().then(a.host.cmp(&b.host)).then(a.year.cmp(&b.year)));
    // one port per host language and per stretch of coast (40 cells, about 1,600 km at the equator), the best first
    let mut chosen: Vec<&Cand> = vec![];
    for c in &cands {
        if chosen.len() >= 8 { break; }
        if chosen.iter().any(|d| d.host == c.host || ((d.x - c.x).powi(2) + (d.y - c.y).powi(2)).sqrt() < 40.0) { continue; }
        // the same meeting seen from the other shore: three or more of the same languages at overlapping years
        let langs_of = |c: &Cand| -> BTreeSet<String> { std::iter::once(c.host.clone()).chain(c.partners.iter().map(|p| p.0.clone())).collect() };
        if chosen.iter().any(|d| langs_of(d).intersection(&langs_of(c)).count() >= 3 && d.from < c.until && c.from < d.until) { continue; }
        chosen.push(c);
    }
    let mut out = vec![];
    for c in chosen {
        let mut mid = (c.from + c.until) / 2;
        let ids: Vec<&String> = std::iter::once(&c.host).chain(c.partners.iter().map(|p| &p.0)).collect();
        // a year inside the span when every input is spoken
        if !ids.iter().all(|i| ch.alive(i, mid)) { if let Some(y) = (c.from..c.until).find(|y| ids.iter().all(|i| ch.alive(i, *y))) { mid = y; } }
        let mut inputs = vec![json!({"id": c.host, "name": ch.name[&c.host], "family": ch.family_name(&c.host), "host": true, "weight": (c.host_w * 1000.0).round() / 1000.0})];
        for p in &c.partners {
            inputs.push(json!({"id": p.0, "name": ch.name[&p.0], "family": ch.family_name(&p.0), "host": false, "weight": (p.1 * 1000.0).round() / 1000.0, "km": p.4, "contact": [p.2, p.3]}));
        }
        let lane = lanes["years"]["1700"].as_array().unwrap().iter().filter(|l| l[0].as_str() == Some(&c.nation) || l[1].as_str() == Some(&c.nation)).map(|l| l[2].as_f64().unwrap_or(0.0)).fold(0.0, f64::max);
        let near = creoles.as_ref().and_then(|cr| cr["creoles"].as_array().unwrap().iter().filter(|k| ((f(k, "x") - c.x).powi(2) + (f(k, "y") - c.y).powi(2)).sqrt() < 40.0)
            .map(|k| s(k, "id").to_string()).next());
        let id = format!("{}-trade-pidgin", slug(&c.city));
        out.push(json!({
            "id": id, "name": format!("{} Trade Pidgin", c.city), "city": c.city, "nation": c.nation, "x": c.x, "y": c.y,
            "from": c.from, "until": c.until, "year": mid, "bornCirca": true, "diedCirca": true, "dateBasis": "derived from the sea contacts on DJ's yearly maps; a proposal",
            "endsBecause": if c.until >= LASTNU { "Lastnu takes over as the common trade language (c.1700)" } else { "the sea contact that fed it ends" },
            "inputs": inputs, "score": (c.score * 100.0).round() / 100.0, "century": c.year,
            "laneShare1700": lane, "nearCreoleProposal": near,
        }));
    }
    let n = out.len();
    write(&format!("{OUT}/ports.json"), &json!({"_readme": format!("PROPOSED trade-pidgin sites for DJ to approve; nothing is on the chart. {METHOD} laneShare1700: the busiest 1700 sea lane of the town's country (data/canon/sea-lanes.json, the atlas trade model; 1700 is its first year, so it only hints at how busy the place stayed). nearCreoleProposal: a creole or two-language trade pidgin already proposed on the same coast (data/sim/creoles)."), "candidates": cands.len(), "ports": out}))?;
    eprintln!("{} candidate port-centuries, {} ports chosen", cands.len(), n);
    Ok(())
}

fn build() -> Result<()> {
    let ports = read(&format!("{OUT}/ports.json"))?;
    let mut index = vec![];
    for p in ports["ports"].as_array().unwrap() {
        let year = p["year"].as_i64().unwrap();
        let mut inputs = vec![];
        for i in p["inputs"].as_array().unwrap() {
            let lang = read(&format!("{OUT}/inputs/{}@{}.json", s(i, "id"), year))?;
            inputs.push(json!({"lang": lang, "weight": i["weight"], "host": i["host"]}));
        }
        let spec = json!({"id": p["id"], "name": p["name"], "seed": "andah-pidgins", "from": p["from"], "until": p["until"], "inputs": inputs});
        let pid = andah_engine::contact::pidgin::make_pidgin(&spec);
        let mut doc = json!({
            "_readme": "A PROPOSED trade pidgin for DJ to approve; nothing here is on the chart. Made by the word engine's pidgin maker (js/engine/contact/pidgin.js; Rust engine/src/contact/pidgin.rs, the same output) from its input languages as they were at the port's middle year. See ports.json for the method.",
            "port": p,
        });
        for (k, v) in pid.as_object().unwrap() { doc[k] = v.clone(); }
        write(&format!("{OUT}/{}.json", s(p, "id")), &doc)?;
        index.push(json!({"id": p["id"], "name": p["name"], "city": p["city"], "from": p["from"], "until": p["until"], "stage": pid["stage"], "lexiconType": pid["lexiconType"], "lexifier": pid["lexifier"], "words": pid["words"].as_array().unwrap().len(), "inputs": pid["inputs"].as_array().unwrap().iter().map(|i| i["name"].clone()).collect::<Vec<_>>(), "x": p["x"], "y": p["y"]}));
        eprintln!("{}: {} words, {} {}", s(p, "id"), pid["words"].as_array().unwrap().len(), s(&pid, "stage"), s(&pid, "lexiconType"));
    }
    write(&format!("{OUT}/index.json"), &json!({"_readme": "The proposed trade pidgins (data/sim/pidgins/<id>.json each), for the Views window (Contact > Trade pidgins). Proposals only.", "pidgins": index}))?;
    Ok(())
}

fn render() -> Result<()> {
    let idx = read(&format!("{OUT}/index.json"))?;
    let list = idx["pidgins"].as_array().unwrap();
    let docs: Vec<Value> = list.iter().map(|p| read(&format!("{OUT}/{}.json", s(p, "id")))).collect::<Result<_>>()?;
    // where each input language is at home: the middle of its canon towns that century
    let cl = read("data/sim/steered/city-languages.json")?;
    let base = image::open("data/sim/steered/maps/1500_AFA.png")?.to_rgb8();
    let (w, h) = (base.width(), base.height());
    let legend_h = 110 + 30 * docs.len() as u32;
    let mut img = RgbImage::from_pixel(w, h + legend_h, Rgb([250, 248, 242]));
    for (x, y, p) in base.enumerate_pixels() { img.put_pixel(x, y, *p); }
    let bytes = std::fs::read("C:/Windows/Fonts/segoeui.ttf").or_else(|_| std::fs::read("C:/Windows/Fonts/arial.ttf"))?;
    let font = FontRef::try_from_slice(&bytes)?;
    let sc = w as f64 / 1000.0;
    let dark = Rgb([20, 20, 20]);
    let cols = [Rgb([190, 30, 45]), Rgb([20, 90, 200]), Rgb([0, 130, 70]), Rgb([150, 60, 170]), Rgb([200, 110, 0]), Rgb([0, 130, 150]), Rgb([120, 80, 30]), Rgb([60, 60, 60])];
    for (k, d) in docs.iter().enumerate() {
        let col = cols[k % cols.len()];
        let p = &d["port"];
        let (cx, cy) = ((f(p, "x") * sc) as f32, (f(p, "y") * sc) as f32);
        let year = p["century"].as_i64().unwrap_or(0);
        for i in d["inputs"].as_array().unwrap() {
            if i["host"].as_bool() == Some(true) { continue; }
            let (mut sx, mut sy, mut n) = (0.0, 0.0, 0.0);
            for c in cl["cities"].as_array().unwrap() {
                if c["centuries"].as_array().unwrap().iter().any(|x| x["year"].as_i64() == Some(year) && x["chart"].as_str() == i["id"].as_str()) { sx += f(c, "x"); sy += f(c, "y"); n += 1.0; }
            }
            if n == 0.0 { continue; }
            let (lx, ly) = ((sx / n * sc) as f32, (sy / n * sc) as f32);
            draw_line_segment_mut(&mut img, (lx, ly), (cx, cy), col);
            draw_line_segment_mut(&mut img, (lx + 1.0, ly), (cx + 1.0, cy), col);
            draw_hollow_circle_mut(&mut img, (lx as i32, ly as i32), 8, col);
            draw_hollow_circle_mut(&mut img, (lx as i32, ly as i32), 9, col);
            draw_text_mut(&mut img, col, lx as i32 + 10, ly as i32 - 10, PxScale::from(18.0), &font, s(i, "name"));
        }
        draw_filled_circle_mut(&mut img, (cx as i32, cy as i32), 10, col);
        draw_filled_circle_mut(&mut img, (cx as i32, cy as i32), 5, Rgb([255, 255, 255]));
        draw_text_mut(&mut img, dark, cx as i32 + 13, cy as i32 - 12, PxScale::from(22.0), &font, &format!("{} {}", k + 1, s(p, "city")));
    }
    let mut y = h as i32 + 12;
    draw_text_mut(&mut img, dark, 20, y, PxScale::from(30.0), &font, "Proposed trade pidgins before Lastnu (for DJ to approve; nothing is on the chart)");
    y += 40;
    draw_text_mut(&mut img, dark, 20, y, PxScale::from(22.0), &font, "Dot = the port; ring = where a trading language's towns were that century; the host language is spoken at the port. Base map: the sim's languages in 1500 AFA. Years come from the sea contacts.");
    y += 34;
    let yr = |v: &Value| { let y = v.as_i64().unwrap_or(0); if y < 0 { format!("{} BFA", -y) } else { format!("{} AFA", y) } };
    for (k, d) in docs.iter().enumerate() {
        let names: Vec<String> = d["inputs"].as_array().unwrap().iter().map(|i| format!("{}{} {:.0}%", s(i, "name"), if i["host"].as_bool() == Some(true) { " (host)" } else { "" }, f(i, "share") * 100.0)).collect();
        draw_text_mut(&mut img, cols[k % cols.len()], 20, y, PxScale::from(20.0), &font,
            &format!("{} {}  c.{} to {}  {} {}, {} words: {}", k + 1, s(d, "name"), yr(&d["from"]), yr(&d["until"]), s(d, "stage"), s(d, "lexiconType"), d["words"].as_array().unwrap().len(), names.join(", ")));
        y += 30;
    }
    img.save(format!("{OUT}/map.png"))?;
    Ok(())
}

fn main() -> Result<()> {
    match std::env::args().nth(1).as_deref() {
        Some("ports") => ports(),
        Some("build") => build(),
        Some("render") => render(),
        _ => { eprintln!("usage: pidgins ports|build|render (from the repo root)"); Ok(()) }
    }
}
