//! lingua: the lingua francas of each century (DJ, 21 Dec 2026, map idea 18):
//! the language people who share no mother tongue would have spoken together.
//! Reads the steered run's towns and DJ's yearly maps; changes no language.
//!
//!   target/release/lingua build    -> data/sim/lingua/<year>.png, index.json (from the repo root, seconds)
//!
//! The method is de Swaan's (Words of the World, 2001): people learn the
//! foreign language that lets them talk to the most people they could not talk
//! to before, counting those who already speak it as a second language, so a
//! language that is learned is learned more. A town weighs every other town by
//! its people and its distance (a gravity model of trade, Tinbergen 1962). A
//! language that rules the town is worth more, as it opens the courts, the
//! army and the tax office (Latin, Quechua, Persian). Half of each century's
//! second speakers carry over to the next, so a lingua franca outlives its
//! empire for a while (Latin, Aramaic; Ostler, The Last Lingua Franca, 2010).
//! A language is a lingua franca where towns of at least two other languages
//! learn it.

use anyhow::{Context, Result};
use image::{Rgb, RgbImage};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet, HashMap};

const OUT: &str = "data/sim/lingua";
const YEARS: &str = "data/cache/years/lang";
const GW: usize = 1000;
const GH: usize = 500;
const FROM: i64 = -3000;
/// km at which a town counts for half
const HALF_KM: f64 = 300.0;
/// what a language of rule is worth beside one that only trades
const RULE: f64 = 3.0;
/// how much of a century's second speakers the next one keeps
const KEEP: f64 = 0.5;
/// rounds of learning in one century (each sees who learned what in the last)
const ROUNDS: usize = 6;
/// the share of a town that must speak it before the map shows it
const SHOWN: f64 = 0.15;
/// land further than this from any town is left pale
const TOWN_KM: f64 = 700.0;
/// years after which sister languages no longer understand each other at all
const APART: f64 = 1000.0;
/// the year every nation speaks Lastnu to the others (DJ: the language everyone uses)
const LASTNU_YEAR: i64 = 1765;

fn read(p: &str) -> Result<Value> { Ok(serde_json::from_str(&std::fs::read_to_string(p).with_context(|| p.to_string())?)?) }
fn s<'a>(v: &'a Value, k: &str) -> &'a str { v[k].as_str().unwrap_or("") }
fn f(v: &Value, k: &str) -> f64 { v[k].as_f64().unwrap_or(0.0) }

fn km(a: (f64, f64), b: (f64, f64)) -> f64 {
    let ll = |p: (f64, f64)| ((p.0 * 360.0 / GW as f64 - 180.0).to_radians(), (90.0 - p.1 * 180.0 / GH as f64).to_radians());
    let ((lo0, la0), (lo1, la1)) = (ll(a), ll(b));
    let h = ((la1 - la0) / 2.0).sin().powi(2) + la0.cos() * la1.cos() * ((lo1 - lo0) / 2.0).sin().powi(2);
    2.0 * 6371.0 * h.sqrt().min(1.0).asin()
}

struct Chart { by: HashMap<String, Value>, next: HashMap<String, String> }
impl Chart {
    /// The first stage of a language's line of stages: Old, Middle and Modern X are one language here.
    fn line(&self, id: &str) -> String {
        let mut cur = id.to_string();
        for _ in 0..80 {
            let Some(l) = self.by.get(&cur) else { break };
            if s(l, "relation") != "stage" { break; }
            cur = s(l, "parentId").to_string();
        }
        cur
    }
    /// The stage of a line spoken in a year.
    fn stage(&self, line: &str, year: i64) -> String {
        let mut cur = line.to_string();
        for _ in 0..80 {
            match self.next.get(&cur) { Some(n) if self.by[n]["born"].as_i64().unwrap_or(0) <= year => cur = n.clone(), _ => break }
        }
        cur
    }
}

impl Chart {
    /// How far two languages still understand each other: whole at the split, nothing a thousand years on.
    fn close(&self, a: &str, b: &str, year: i64) -> f64 {
        if a == b { return 1.0; }
        if a.starts_with('?') || b.starts_with('?') { return 0.0; }
        // (ancestor, the year this line left it), the language itself first
        let up = |id: &str| { let mut v = vec![(id.to_string(), year)]; let mut cur = id.to_string(); while let Some(p) = self.by.get(&cur).and_then(|l| l["parentId"].as_str()) { if v.len() > 80 { break; } v.push((p.into(), self.by[&cur]["born"].as_i64().unwrap_or(0))); cur = p.into(); } v };
        let (ua, ub) = (up(a), up(b));
        let Some((x, y)) = ua.iter().find_map(|x| ub.iter().find(|y| y.0 == x.0).map(|y| (x.1, y.1))) else { return 0.0 };
        (1.0 - (year - x.min(y)) as f64 / APART).clamp(0.0, 1.0)
    }
}

struct Town { name: String, at: (f64, f64), homes: BTreeMap<i64, (String, f64)> }

fn main() -> Result<()> {
    anyhow::ensure!(std::env::args().nth(1).as_deref() == Some("build"), "usage: lingua build (from the repo root)");
    let doc = read("data/languages.json")?;
    let mut ch = Chart { by: HashMap::new(), next: HashMap::new() };
    for l in doc["languages"].as_array().context("no languages")? {
        ch.by.insert(s(l, "id").into(), l.clone());
        if s(l, "relation") == "stage" { ch.next.insert(s(l, "parentId").into(), s(l, "id").into()); }
    }
    // Every town: its people's language each century. An older people with no chart language keeps its run id, so it
    // still counts as a different language, but it is never named as a lingua franca.
    let towns: Vec<Town> = read("data/sim/steered/city-languages.json")?["cities"].as_array().unwrap().iter().map(|c| Town {
        name: s(c, "name").into(), at: (f(c, "x"), f(c, "y")),
        homes: c["centuries"].as_array().unwrap().iter().map(|x| {
            let home = match x["chart"].as_str() { Some(id) => ch.line(id), None => format!("?{}", s(x, "sim")) };
            (x["year"].as_i64().unwrap(), (home, f(x, "pop")))
        }).collect(),
    }).collect();
    let frames = read("data/cache/years/frames.json")?;
    let code: HashMap<u32, String> = frames["langs"].as_object().unwrap().iter().map(|(k, v)| (k.parse().unwrap(), s(v, "id").to_string())).collect();
    let colour: HashMap<String, String> = frames["langs"].as_object().unwrap().values().map(|v| (s(v, "id").to_string(), s(v, "color").to_string())).collect();
    let n = towns.len();
    let near: Vec<Vec<f64>> = towns.iter().map(|a| towns.iter().map(|b| 1.0 / (1.0 + (km(a.at, b.at) / HALF_KM).powi(2))).collect()).collect();

    std::fs::create_dir_all(OUT)?;
    // town -> (language, share of its people who speak it as a second language)
    let mut second: Vec<BTreeMap<String, f64>> = vec![BTreeMap::new(); n];
    let mut out = vec![];
    let years: Vec<i64> = (FROM / 100..=17).map(|c| c * 100).chain([LASTNU_YEAR]).collect();
    for &year in &years {
        let century = year.min(1700);
        let map = image::open(format!("{YEARS}/{year}.png")).with_context(|| format!("{YEARS}/{year}.png"))?.to_rgb8();
        let scale = map.width() as f64 / GW as f64;
        let at = |x: f64, y: f64| { let p = map.get_pixel(((x + 0.5) * scale).min(map.width() as f64 - 1.0) as u32, ((y + 0.5) * scale).min(map.height() as f64 - 1.0) as u32); (p[0] as u32) << 16 | (p[1] as u32) << 8 | p[2] as u32 };
        let home: Vec<Option<(&str, f64)>> = towns.iter().map(|t| t.homes.get(&century).map(|(h, p)| (h.as_str(), *p))).collect();
        let ruler: Vec<Option<String>> = towns.iter().map(|t| code.get(&at(t.at.0, t.at.1)).filter(|id| ch.by.contains_key(*id)).map(|id| ch.line(id))).collect();
        for i in 0..n {
            if home[i].is_none() { second[i].clear(); }
            for v in second[i].values_mut() { *v *= KEEP; }
        }
        if year == LASTNU_YEAR {
            for i in 0..n { if home[i].is_some() { second[i] = BTreeMap::from([("lastnu".to_string(), 1.0)]); } }
        } else {
            let kept = second.clone();
            let spoken: BTreeSet<&str> = home.iter().flatten().map(|h| h.0).chain(ruler.iter().flatten().map(|r| r.as_str())).collect();
            let close: HashMap<(&str, &str), f64> = spoken.iter().flat_map(|a| spoken.iter().map(|b| ((*a, *b), ch.close(a, b, year)))).filter(|x| x.1 > 0.0).collect();
            // how many people each language has of its own
            let mut size: BTreeMap<&str, f64> = BTreeMap::new();
            for (h, p) in home.iter().flatten() { *size.entry(h).or_default() += p; }
            // with the sisters that still understand it
            let mass: HashMap<&str, f64> = spoken.iter().map(|a| (*a, size.iter().map(|(b, p)| p * close.get(&(*a, *b)).copied().unwrap_or(0.0)).sum())).collect();
            let typical = { let mut v: Vec<f64> = size.values().copied().collect(); v.sort_by(f64::total_cmp); v.get(v.len() / 2).copied().unwrap_or(0.0) };
            for _ in 0..ROUNDS {
                let mut next = kept.clone();
                for i in 0..n {
                    let Some((mine, _)) = home[i] else { continue };
                    // whom the town can already talk to, and whom each foreign language would add
                    let (mut own, mut gain) = (0.0, BTreeMap::<&str, f64>::new());
                    for j in 0..n {
                        let Some((theirs, people)) = home[j] else { continue };
                        let w = people * near[i][j];
                        let already = close.get(&(mine, theirs)).copied().unwrap_or(0.0).max(second[j].get(mine).copied().unwrap_or(0.0));
                        own += w * already;
                        if theirs == mine { continue; }
                        if !theirs.starts_with('?') { *gain.entry(theirs).or_default() += w * (1.0 - already); }
                        for (l, share) in &second[j] { if l != mine && l != theirs { *gain.entry(l).or_default() += w * share * (1.0 - already); } }
                    }
                    // a language of rule opens the state as well as the road, also where few of its own people live near
                    if let Some(r) = ruler[i].as_deref().filter(|r| *r != mine) {
                        let g = gain.entry(r).or_default();
                        // but a small people ruling a great one takes up its language instead (the Mongols and Manchus in China)
                        let weight = (mass[r].max(typical) / (0.1 * mass[mine])).min(1.0);
                        *g = g.max(0.25 * own * weight) * RULE;
                    }
                    let Some((l, g)) = gain.into_iter().max_by(|a, b| a.1.total_cmp(&b.1).then_with(|| b.0.cmp(a.0))) else { continue };
                    let e = next[i].entry(l.to_string()).or_default();
                    // never more than half a town before schools
                    *e = (*e + (1.0 - KEEP) * g / (g + own)).min(0.5);
                }
                second = next;
            }
        }
        // each town's first second language, where towns of two other languages or more learn it
        let best: Vec<Option<(String, f64)>> = second.iter().map(|m| m.iter().max_by(|a, b| a.1.total_cmp(b.1).then_with(|| b.0.cmp(a.0))).filter(|x| *x.1 >= SHOWN).map(|(l, x)| (l.clone(), *x))).collect();
        let mut learners: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
        for i in 0..n { if let (Some((l, _)), Some((h, _))) = (&best[i], home[i]) { if h != l && ch.close(h, l, year) < 0.5 { learners.entry(l).or_default().insert(h); } } }
        let franca: BTreeSet<String> = learners.iter().filter(|(_, v)| v.len() >= 2).map(|(k, _)| k.to_string()).collect();
        // what a town would use with strangers: its own language if that is one, else the one it learned
        let used: Vec<Option<&str>> = (0..n).map(|i| {
            let (h, _) = home[i]?;
            if let Some((l, _)) = &best[i] { if franca.contains(l) { return Some(l.as_str()); } }
            franca.get(h).map(|x| x.as_str())
        }).collect();

        let rgb = |line: &str| -> [u8; 3] {
            let id = ch.stage(line, year);
            let c = colour.get(&id).or_else(|| colour.get(line)).map(|c| c.trim_start_matches('#').to_string()).unwrap_or("5c4a7d".into());
            let v = u32::from_str_radix(&c, 16).unwrap_or(0x888888);
            [(v >> 16) as u8, (v >> 8) as u8, v as u8]
        };
        // every place takes the nearest town's; native ground solid, learned ground in stripes
        let mut img = RgbImage::from_pixel(GW as u32 * 2, GH as u32 * 2, Rgb([196, 214, 230]));
        let live: Vec<usize> = (0..n).filter(|&i| home[i].is_some()).collect();
        let xyz = |p: (f64, f64)| { let (lo, la) = ((p.0 * 360.0 / GW as f64).to_radians(), (90.0 - p.1 * 180.0 / GH as f64).to_radians()); [la.cos() * lo.cos(), la.cos() * lo.sin(), la.sin()] };
        let pts: Vec<[f64; 3]> = live.iter().map(|&i| xyz(towns[i].at)).collect();
        let min_dot = (TOWN_KM / 6371.0).cos();
        for y in 0..GH { for x in 0..GW {
            let c = at(x as f64, y as f64);
            if c == 0 { continue; }
            let p = xyz((x as f64, y as f64));
            let close = pts.iter().enumerate().map(|(k, q)| (p[0] * q[0] + p[1] * q[1] + p[2] * q[2], k)).max_by(|a, b| a.0.total_cmp(&b.0)).filter(|b| b.0 >= min_dot).map(|b| live[b.1]);
            for dy in 0..2u32 { for dx in 0..2u32 {
                let (px, py) = (x as u32 * 2 + dx, y as u32 * 2 + dy);
                let col = match close.and_then(|i| used[i].map(|l| (i, l))) {
                    Some((i, l)) => {
                        let v = rgb(l);
                        if home[i].unwrap().0 == l || (px + py) % 8 < 4 { v } else { v.map(|k| (k as f64 * 0.55 + 250.0 * 0.45) as u8) }
                    }
                    None => [238, 236, 228],
                };
                img.put_pixel(px, py, Rgb(col));
            } }
        } }
        let file = format!("{year}.png");
        img.save(format!("{OUT}/{file}"))?;

        let mut list: Vec<Value> = franca.iter().map(|l| {
            let mine: Vec<usize> = (0..n).filter(|&i| used[i] == Some(l)).collect();
            let learned: Vec<usize> = mine.iter().copied().filter(|&i| home[i].unwrap().0 != l).collect();
            let ruled = learned.iter().filter(|&&i| year != LASTNU_YEAR && ruler[i].as_deref() == Some(l)).count();
            // where its name goes: the town nearest the middle of its largest cluster
            let heart = mine.iter().copied().max_by(|&a, &b| { let g = |i: usize| mine.iter().map(|&j| near[i][j]).sum::<f64>(); g(a).total_cmp(&g(b)) }).map(|i| &towns[i]);
            let mut by: BTreeMap<&str, usize> = BTreeMap::new();
            for &i in &learned { *by.entry(home[i].unwrap().0).or_default() += 1; }
            let mut by: Vec<_> = by.into_iter().collect();
            by.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
            let id = ch.stage(l, year);
            json!({ "id": id, "name": s(&ch.by[&id], "name"), "rgb": rgb(l), "towns": mine.len(), "learnedTowns": learned.len(),
                "ruled": if learned.is_empty() { 0.0 } else { (ruled as f64 / learned.len() as f64 * 100.0).round() / 100.0 },
                "learners": by.iter().filter(|x| !x.0.starts_with('?')).take(8).map(|x| s(&ch.by[&ch.stage(x.0, year)], "name")).collect::<Vec<_>>(), "learnerLanguages": by.len(),
                "x": heart.map(|t| t.at.0), "y": heart.map(|t| t.at.1), "town": heart.map(|t| t.name.clone()) })
        }).collect();
        list.sort_by(|a, b| b["towns"].as_u64().cmp(&a["towns"].as_u64()).then_with(|| s(a, "id").cmp(s(b, "id"))));
        eprintln!("{year:>6}: {} towns, {} lingua francas: {}", live.len(), list.len(), list.iter().take(6).map(|l| format!("{} {}+{} ({:.0}% ruled)", s(l, "name"), l["towns"].as_u64().unwrap() - l["learnedTowns"].as_u64().unwrap(), l["learnedTowns"], f(l, "ruled") * 100.0)).collect::<Vec<_>>().join(", "));
        out.push(json!({ "year": year, "file": file, "allTowns": live.len(), "coveredTowns": used.iter().flatten().count(), "languages": list }));
    }
    std::fs::write(format!("{OUT}/index.json"), serde_json::to_string_pretty(&json!({
        "_readme": "Lingua francas by century (sim/src/bin/lingua.rs, `target/release/lingua build`): in each canon town, the foreign language that lets its people talk to the most others (de Swaan 2001), towns weighed by people and distance, a language of rule worth more, half of a century's second speakers kept for the next. A lingua franca is learned by towns of at least two other languages. towns = towns that use it with strangers; learnedTowns = those whose own language is another; ruled = the share of those its speakers ruled that year. 1765 is Lastnu everywhere. An estimate from the history run's towns; changes no language.",
        "years": out,
    }))?)?;
    Ok(())
}
