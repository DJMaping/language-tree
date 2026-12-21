//! quarters: foreign quarters in port towns (DJ, 21 Dec 2026, language idea
//! 22: diaspora languages). Which peoples kept a street of their own in whose
//! harbours, and since when. Proposals from the maps; changes no language.
//!
//!   target/release/quarters build   -> data/sim/quarters.json (from the repo root, seconds)
//!
//! On Earth long-distance trade ran through such quarters (Curtin 1984,
//! Cross-Cultural Trade in World History, "trade diasporas"): the Hansa's wharf
//! at Bergen, Genoese Galata, Gujaratis and Chinese at Malacca, the Hadhramis
//! around the Indian Ocean, Armenians in half the ports of Asia. They stood in
//! the biggest harbours a people's ships could reach, not in every one, lived
//! under another people's rule, and lasted while the trade did.
//!
//! So, each century from 1000 BFA: every language with sea contact on DJ's
//! yearly maps (data/cache/years/contacts.json, kinds sea and lane) goes to the
//! best ports of the peoples it has contact with, a port's worth being its
//! people over one plus the distance (as the pidgin builder weighs ports). It
//! keeps a quarter in the best PORTS of them, one a host people; a port has room
//! for the ROOM strongest. A quarter counts once it has lasted two centuries. A
//! people that rules the port, or can still understand its townsfolk, has no
//! quarter there.

use anyhow::{Context, Result};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap, HashSet};

#[path = "../towns.rs"]
#[allow(dead_code)]
mod towns;
use towns::*;

const OUT: &str = "data/sim/quarters.json";
const FROM: i64 = -1000;
/// ports each people keeps a quarter in at one time
const PORTS: usize = 3;
/// foreign quarters one port has room for
const ROOM: usize = 4;
const HALF_KM: f64 = 300.0;

struct Quarter { from: i64, until: i64, weight: f64, home: usize }

fn main() -> Result<()> {
    anyhow::ensure!(std::env::args().nth(1).as_deref() == Some("build"), "usage: quarters build (from the repo root)");
    let ch = Chart::load()?;
    let towns = towns::towns(&ch)?;
    let frames = read("data/cache/years/frames.json")?;
    let code: HashMap<u32, String> = frames["langs"].as_object().context("no languages in frames.json")?.iter().map(|(k, v)| (k.parse().unwrap(), s(v, "id").to_string())).collect();
    let contacts: Vec<(String, String, i64, i64)> = read("data/cache/years/contacts.json")?["contacts"].as_array().context("no contacts")?.iter()
        .filter(|c| matches!(s(c, "kind"), "sea" | "lane") && ch.by.contains_key(s(c, "a")) && ch.by.contains_key(s(c, "b")))
        .map(|c| (ch.line(s(c, "a")), ch.line(s(c, "b")), c["from"].as_i64().unwrap_or(0), c["to"].as_i64().unwrap_or(0))).collect();

    let mut all: BTreeMap<(usize, String), Vec<Quarter>> = BTreeMap::new();
    for year in (FROM / 100..=17).map(|c| c * 100) {
        let map = image::open(format!("{YEARS}/{year}.png")).with_context(|| format!("{YEARS}/{year}.png"))?.to_rgb8();
        let scale = map.width() as f64 / GW as f64;
        let at = |x: f64, y: f64| { let p = map.get_pixel((x * scale).clamp(0.0, map.width() as f64 - 1.0) as u32, (y * scale).clamp(0.0, map.height() as f64 - 1.0) as u32); (p[0] as u32) << 16 | (p[1] as u32) << 8 | p[2] as u32 };
        // a harbour town: the sea within a cell and a half
        let coast: Vec<bool> = towns.iter().map(|t| (0..16).any(|k| { let a = k as f64 / 16.0 * std::f64::consts::TAU; at(t.at.0 + 0.5 + 1.5 * a.cos(), t.at.1 + 0.5 + 1.5 * a.sin()) == 0 })).collect();
        let home: Vec<Option<(&str, f64)>> = towns.iter().map(|t| t.homes.get(&year).map(|(h, p)| (h.as_str(), *p))).collect();
        let harbours = |l: &str| -> Vec<usize> { (0..towns.len()).filter(|&i| coast[i] && home[i].is_some_and(|h| h.0 == l)).collect() };
        // whom each people meets by sea this century
        let mut meets: BTreeMap<&str, HashSet<&str>> = BTreeMap::new();
        for (a, b, from, to) in &contacts {
            if *from > year || *to < year - 99 || a == b { continue; }
            meets.entry(a).or_default().insert(b);
            meets.entry(b).or_default().insert(a);
        }
        let mut wants: BTreeMap<usize, Vec<(f64, &str, usize)>> = BTreeMap::new();
        for (trader, hosts) in &meets {
            let mine = harbours(trader);
            if mine.is_empty() { continue; }
            let mut best: Vec<(f64, usize, usize)> = vec![];
            for host in hosts {
                if ch.close(trader, host, year) >= 0.5 { continue; }
                // the host's best port for them, and the trader's harbour nearest to it
                let port = harbours(host).into_iter().filter(|&p| code.get(&at(towns[p].at.0 + 0.5, towns[p].at.1 + 0.5)).is_none_or(|r| ch.line(r) != **trader)).map(|p| {
                    let from = mine.iter().copied().min_by(|&a, &b| km(towns[a].at, towns[p].at).total_cmp(&km(towns[b].at, towns[p].at))).unwrap();
                    (home[p].unwrap().1 / (1.0 + km(towns[from].at, towns[p].at) / HALF_KM), p, from)
                }).max_by(|a, b| a.0.total_cmp(&b.0));
                best.extend(port);
            }
            best.sort_by(|a, b| b.0.total_cmp(&a.0));
            let people: f64 = mine.iter().map(|&i| home[i].unwrap().1).sum();
            for (w, port, from) in best.into_iter().take(PORTS) { wants.entry(port).or_default().push(((w * people).sqrt(), trader, from)); }
        }
        for (port, mut who) in wants {
            who.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(b.1)));
            for (w, trader, from) in who.into_iter().take(ROOM) {
                let v = all.entry((port, trader.to_string())).or_default();
                // a century's gap does not empty a street
                match v.last_mut() {
                    Some(q) if year - q.until <= 200 => { q.until = year; q.weight = w; q.home = from; }
                    _ => v.push(Quarter { from: year, until: year, weight: w, home: from }),
                }
            }
        }
    }
    let mut rows: Vec<(f64, Value)> = vec![];
    for ((port, trader), qs) in &all {
        for q in qs {
            if q.until - q.from < 100 { continue; }
            let t = &towns[*port];
            let still = q.until >= 1700;
            let end = if still { 1765 } else { q.until + 100 };
            let stage = |l: &str| ch.stage(l, end);
            let (tr, host) = (stage(trader), stage(&t.homes[&q.until].0));
            rows.push((q.weight, json!({ "port": t.name, "nation": t.nation, "x": t.at.0, "y": t.at.1, "host": host, "hostName": s(&ch.by[&host], "name"),
                "trader": tr, "traderName": s(&ch.by[&tr], "name"), "home": towns[q.home].name, "homeX": towns[q.home].at.0, "homeY": towns[q.home].at.1,
                "km": km(towns[q.home].at, t.at).round(), "from": q.from, "until": if still { Value::Null } else { json!(end) } })));
        }
    }
    rows.sort_by(|a, b| b.0.total_cmp(&a.0));
    let n = rows.len();
    let list: Vec<Value> = rows.into_iter().enumerate().map(|(i, (_, mut v))| { v["size"] = json!(if i * 4 < n { "large" } else if i * 2 < n { "middling" } else { "small" }); v }).collect();
    eprintln!("{n} quarters, {} still there in 1765", list.iter().filter(|v| v["until"].is_null()).count());
    for v in list.iter().filter(|v| v["until"].is_null()).take(25) { eprintln!("  {} ({}): {} since {}, from {} {} km", s(v, "port"), s(v, "hostName"), s(v, "traderName"), v["from"], s(v, "home"), v["km"]); }
    std::fs::write(OUT, serde_json::to_string_pretty(&json!({
        "_readme": "Foreign quarters in port towns, from the peoples in contact by sea on DJ's yearly maps and the history run's towns (sim/src/bin/quarters.rs, `target/release/quarters build`, where the method is). Each: the port, its people's language, the traders' language, their nearest harbour (home), the centuries (until null = still there in 1765), and its size among them all. Proposals, not lore; changes no language.",
        "quarters": list,
    }))?)?;
    Ok(())
}
