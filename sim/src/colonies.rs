//! Colonies and their independence, read from the words on DJ's yearly maps.
//!
//! DJ marks a colony or possession with its owner's bracket tag under or
//! beside its name: "Gaeiya (Em)" is Emara's, "Kocis (Ta)" Taval's. The tags
//! are read by Windows OCR (`py sim/ocr_labels.py`, data/sim/map-labels.json),
//! and, since that OCR skips most (Ta), also found by their shape
//! (`py sim/find_tags.py`, data/sim/map-tags.json).
//! A place is a colony of M in a year when a tag of M sits on it (or, for an
//! island named out at sea, on a small state within a few cells). Its
//! independence is the first map after the last one tagging it.
//!
//! DJ (20 Dec 2026): "imagine America in 1777 when it got independence. It
//! made its own version of English and it branched off at that point. That is
//! the same thing that happened in most of the colonies that gained
//! independence in atirha, besides the ones that happened in the past 150
//! years, those ones stay the same." So a colony whose independence is before
//! BRANCH_BEFORE branches into its own language; a later one, or one still a
//! colony, speaks the colonisers' language (a colonial variety).
//!
//! Colour is NOT used: on DJ's maps colour is a civilisation, so an
//! independent Gaeiya keeps Emaran's colour. Only the tags say who rules.
//! Nothing here is invented: every year comes from a map. A code's mother
//! country is DJ's own answer where he gave one (DJ_TAGS, 18 Dec 2026), else
//! one read off the maps themselves (MAP_TAGS, 20 Dec 2026, with the evidence
//! for each; UNSETTLED codes are not read); any other code's is still guessed
//! from the country names its letters start (`andah-sim colonies` lists all
//! three, to ask him).

use crate::grid::*;
use crate::prep::{Frames, Kind};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

/// The bracket tags DJ confirmed (18 Dec 2026): code, his name for the mother
/// country, and how the name is written on the maps and in
/// data/canon/country-shapes.json (the first spelling found there is the one
/// used). DJ wrote "Easuhrua"; the maps and his country list write Easuhura.
/// OCR reads Ioith as "loith". Ka is Ast-Kauria, not Kaastini (which the old
/// name-prefix rule picked). A code in this table is never voted on.
pub const DJ_TAGS: &[(&str, &str, &[&str])] = &[
    ("Em", "Emara", &["Emara"]),
    ("Ea", "Easuhrua", &["Easuhura", "Easuhrua", "Easuhran"]),
    ("Me", "Merela Sta", &["Merela Sta", "Merela"]),
    ("As", "Ashain", &["Ashain"]),
    ("Ka", "Ast-Kauria", &["Ast-Kauria"]),
    ("Ku", "Kuwana", &["Kuwana"]),
    ("Pr", "Praesyu", &["Praesyu"]),
    ("Ly", "Lycroa", &["Lycroa"]),
    ("Io", "Ioith", &["Ioith", "loith"]),
];

/// A bracket tag read from the maps themselves (Claude, 20 Dec 2026), NOT
/// confirmed by DJ: DJ asked to "look at the map" rather than guess. Each
/// was checked on the yearly maps: no legend explains the codes (the legends
/// of 1340, 1450, 1600 and 1765 list civilisations only), so a code stands
/// when the tagged land has the candidate's colour or sits on or beside its
/// land, the candidate's name on the maps begins with those letters while no
/// other state of that colour does, and, where the wiki has one, a colony
/// page names it. `from`: tags before this map year are another owner's and
/// are not read (Si). Crops: data/sim/colonies/tag-evidence.png.
pub struct MapTag {
    pub code: &'static str,
    pub name: &'static str,
    /// as written on the maps and in data/canon/country-shapes.json
    pub spellings: &'static [&'static str],
    pub from: i32,
    pub evidence: &'static str,
}

/// Read from the maps, 20 Dec 2026 (not DJ-confirmed). Codes in this table
/// are never voted on.
pub const MAP_TAGS: &[MapTag] = &[
    MapTag { code: "Ta", name: "Taval", spellings: &["Taval"], from: FROM,
        evidence: "1450: 'Taval' is written on the pink (#e72372) coast and island chain west of Oucuo; New Ayre (Ta) and the islands tagged (Ta) are the same pink. Wiki: Hiwush, Isari, Mendereide were Tavalan / New Ayre colonies." },
    MapTag { code: "Ar", name: "Areoix Lie", spellings: &["Areoix Lie", "Areoix"], from: FROM,
        evidence: "1125: Asnaria (Ar) and Terressin (Ar) are Areoix Lie's yellow (#ffd800) and border it; 1500: Terressin (Ar), Acetoa (Ar) the same. No other yellow state's name begins Ar." },
    MapTag { code: "Am", name: "Amcha", spellings: &["Amcha"], from: FROM,
        evidence: "1355, 1580: the (Am) islet in Ocaun's bay and the (Am) island to the south are Amcha's brown (#9e482d). Amrosaqu, the other Am- name of those years, is far north and not that colour." },
    MapTag { code: "Es", name: "Estijan", spellings: &["Estijan", "Estijan Huan"], from: FROM,
        evidence: "1450: Aravoria (Es); 1630: Bparu, Taquall, Mii Lands (Es); 1675: Umendel, Ingewan, Saa (Es): all Estijan's olive. Esduna (orange) and Esereign are other colours. Wiki: Koruch, Niretui and Anulan, Saa were Estijan colonies." },
    MapTag { code: "Si", name: "Siana", spellings: &["Siana"], from: 1560,
        evidence: "From 1560 the (Si) land is Sianan blue (#0d96d1): Hkuqo 1600, Samasaa 1575 and 1650, Ebril 1640, Letan 1690, Aircumi Pastosc 1675. Wiki: Sanagara (1612-1717) and Wundry ('Sianan Ebril Colony', 1624-1695) were Sianan colonies. Before that (Si) marks Sivoso Empire land (Cia 1330, Toxem and Fracele 1525, Dual Cenryia to 1615, Sivoso's mauve), so earlier tags are not read; Sivoso's tags after 1560 lie on Siana's own landmass and the overseas rule drops them." },
    MapTag { code: "In", name: "Inania", spellings: &["Inania", "Inanian"], from: FROM,
        evidence: "1195, 1355: Dea (In) is the Inanian Empire's pink and borders it; the tag starts in 1150, when 'Inanian Empire' first appears. Inrea (brown) is another colour." },
    MapTag { code: "Su", name: "Sunsokua", spellings: &["Sunsokua"], from: FROM,
        evidence: "1195: Pta (Su) is a part of Sunsokua, its gold (#c69c03)." },
    MapTag { code: "Ga", name: "Gaeiya", spellings: &["Gaeiya"], from: FROM,
        evidence: "1630: Northern Territory (Ga) and Pelan (Ga) are Gaeiya's grey-blue and border it." },
    MapTag { code: "Ac", name: "Acrana", spellings: &["Acrana"], from: FROM,
        evidence: "1680: the (Ac) land by Chaenia is Acranan tan (#c59a46). Wiki: Eparia, there, was 'Acranan Eparia' 1633-1724. Acbard (salmon) and Acetoa (yellow) are other colours." },
    MapTag { code: "Ve", name: "Verusa", spellings: &["Verusa"], from: FROM,
        evidence: "1630, 1660: Yantat (Ve) and Nametama (Ve) are Verusa's dark blue (#0b6a9e); the tags begin in 1630, the year 'Verusa' first appears (wiki: unified 1629-30). Vesozara and Veelmit are other colours." },
    MapTag { code: "Ya", name: "Yaxuto", spellings: &["Yaxuto"], from: FROM,
        evidence: "1675: Pelines (Ya) is Yaxuto's dark blue (#0b6a9e). Wiki: Pelines was a 'Yaxutan Colony' 1644-1695, then Emaran." },
    MapTag { code: "Er", name: "Erkizil", spellings: &["Erkizil"], from: FROM,
        evidence: "1620: Tahuria (Er) is Erkizil's green (#2a864b) and borders it; Erkizil is the only Er- name on the maps." },
    MapTag { code: "Se", name: "Seytinemas", spellings: &["Seytinemas"], from: FROM,
        evidence: "1220: the (Se) island lies just off Seytinemas and is its colour (#af6068); Selaja, the old guess, is far to the east and another colour." },
];

/// Codes the maps could not settle: their tags are not read (no mother is
/// guessed for them). Ask DJ.
pub const UNSETTLED: &[(&str, &str)] = &[
    ("Tr", "1340-1555: small Passonian-pink (#e72372, Taval's colour) posts on the west continent's north coast and islands (Ebril, Cogean, Undovila, Phrus). No state on the maps of those years has a name beginning Tr in that colour (Trian is first written in 1630 and is red, #d25661; Traapja, labelled until 1330, is unknown grey land; Trorait is mauve). Undovila and Phrus become Phuris (Ta) in 1560, and (Ta) and (Tr) appear on one map (1450), so it may be a second Passonian state."),
];

/// A code not in DJ_TAGS: its mother is still guessed (a country name it
/// starts, else votes over the maps). Listed so DJ can be asked.
#[derive(Clone, Debug)]
pub struct CodeGuess {
    pub code: String,
    pub mother_name: String,
    pub mother_civ_name: String,
    /// maps on which the tag was read anywhere
    pub maps: u32,
    /// the place it is most often written on, with how many maps
    pub sample: String,
    pub sample_maps: u32,
}

/// DJ: independence within the last 150 years (of 1765) stays the same language.
pub const BRANCH_BEFORE: i32 = 1765 - 150;
/// tags are read from maps of this year on (the first tags are about 1100)
pub const FROM: i32 = 1100;
/// a gap of up to this many maps between two tagged ones is an OCR miss
const GAP: usize = 4;
/// an island named out at sea: the tag goes to a state of at most this many cells within SEA_R cells
const ISLAND_CELLS: u32 = 200;
const SEA_R: i64 = 3;
/// two owners of one colony may overlap by this many years of median map years
const OVERLAP: i32 = 5;
/// one owner takes over from another when its tag follows within this many years
const SWITCH_GAP: i32 = 30;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Colony {
    /// the 1765 state's name as written on the 1765 map (OCR), else its civilisation's
    pub name: String,
    /// its civilisation (colour) in 1765
    pub civ: String,
    pub code: String,
    /// the mother country as written on the maps, and its civilisation
    pub mother_name: String,
    pub mother_civ: i32,
    pub mother_civ_name: String,
    pub mother_lang: Option<String>,
    /// the mother country's land on the 1765 map (DJ's outline), empty if its name is not one of his countries
    pub mother_cells: Vec<u32>,
    /// first map with its tag (median over its cells)
    pub from: i32,
    /// the last map with the tag
    pub last_tagged: i32,
    /// the first map after it; None = still a colony in 1765
    pub independence: Option<i32>,
    pub branch: bool,
    /// land cells of the 1765 state
    pub cells: Vec<u32>,
    /// of which ever tagged
    pub tagged_cells: u32,
    pub km2: f64,
    pub x: f32,
    pub y: f32,
    /// maps on which the tag was read on this state's land
    pub maps_tagged: u32,
    /// never tagged itself: a state of the same civilisation as this colony, on its landmass
    pub joined: Option<String>,
    /// who owned it, in order (DJ, 20 Dec 2026: colonies change owners). The
    /// mother fields above are the LAST owner's; independence follows the last.
    pub owners: Vec<Owner>,
}

/// One period of a colony's ownership.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Owner {
    pub code: String,
    pub mother_name: String,
    pub mother_civ: i32,
    pub mother_civ_name: String,
    pub mother_lang: Option<String>,
    pub mother_cells: Vec<u32>,
    /// first map with this owner's tag
    pub from: i32,
    /// the last map with it
    pub last_tagged: i32,
    /// the first map of the next owner, or of independence; None = still owned in 1765
    pub until: Option<i32>,
    /// "maps", or "override" (data/sim/colony-overrides.json, DJ's words)
    pub source: String,
}

struct Word { t: String, x: f32, y: f32, w: f32, h: f32 }

fn tag_code(t: &str) -> Option<String> {
    let c: Vec<char> = t.chars().collect();
    if c.len() < 3 || c.len() > 5 { return None; }
    if !matches!(c[0], '(' | '[' | '{') { return None; }
    if !c[1].is_ascii_uppercase() || !c[2].is_ascii_lowercase() { return None; }
    if c.len() > 3 && !matches!(c[3], ')' | ']' | '}' | 's' | 'l' | '1' | 'i' | 'j') { return None; }
    Some(c[1..3].iter().collect())
}

fn is_name(t: &str) -> bool {
    let c: Vec<char> = t.chars().collect();
    c.len() >= 4 && c[0].is_ascii_uppercase() && c.iter().all(|ch| ch.is_alphabetic())
}

fn n_cells(f: &crate::prep::Frame) -> usize { f.polity.len() }

fn cell_at(land: &Land, px: f32, py: f32) -> (i64, i64, u32) {
    let gx = ((px / 10.0) as i64).clamp(0, GW as i64 - 1);
    let gy = ((py / 10.0) as i64).clamp(0, GH as i64 - 1);
    (gx, gy, land.of_grid[gy as usize * GW + gx as usize])
}

pub fn load_words() -> Result<BTreeMap<i32, Vec<(String, f32, f32, f32, f32)>>> {
    let p = out_dir().join("map-labels.json");
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&p).map_err(|e| anyhow::anyhow!("{}: {e} (run `py sim/ocr_labels.py`)", p.display()))?)?;
    let mut out = BTreeMap::new();
    for (y, ws) in v.as_object().unwrap() {
        let y: i32 = y.parse()?;
        let mut l = vec![];
        for w in ws.as_array().unwrap() {
            let a = w.as_array().unwrap();
            l.push((a[0].as_str().unwrap_or("").to_string(), a[1].as_f64().unwrap_or(0.0) as f32, a[2].as_f64().unwrap_or(0.0) as f32, a[3].as_f64().unwrap_or(0.0) as f32, a[4].as_f64().unwrap_or(0.0) as f32));
        }
        out.insert(y, l);
    }
    // the tags found by their shape (find_tags.py), where OCR did not read one
    if let Ok(t) = std::fs::read_to_string(out_dir().join("map-tags.json")) {
        let v: serde_json::Value = serde_json::from_str(&t)?;
        for (y, ts) in v.as_object().unwrap() {
            let y: i32 = y.parse()?;
            let l = out.entry(y).or_default();
            for a in ts.as_array().unwrap() {
                let a = a.as_array().unwrap();
                let (code, x, yy, w, h) = (a[0].as_str().unwrap_or(""), a[1].as_f64().unwrap_or(0.0) as f32, a[2].as_f64().unwrap_or(0.0) as f32, a[3].as_f64().unwrap_or(0.0) as f32, a[4].as_f64().unwrap_or(0.0) as f32);
                if l.iter().any(|o| tag_code(&o.0).is_some() && (o.1 - x).abs() < 40.0 && (o.2 - yy).abs() < 25.0) { continue; }
                l.push((format!("({code})"), x, yy, w, h));
            }
        }
    }
    Ok(out)
}

/// The state (polity index + 1) a label point names, or 0.
fn polity_near(land: &Land, f: &crate::prep::Frame, px: f32, py: f32) -> u16 {
    let (gx, gy, li) = cell_at(land, px, py);
    if li != u32::MAX {
        let p = f.polity[li as usize];
        if p != 0 && f.polities[p as usize - 1].kind == Kind::Civ { return p; }
    }
    // out at sea (an island's name): the nearest small state
    for r in 1..=SEA_R {
        let mut best: Option<(i64, u16)> = None;
        for dy in -r..=r {
            for dx in -r..=r {
                if dx.abs().max(dy.abs()) != r { continue; }
                let (x, y) = ((gx + dx).rem_euclid(GW as i64), gy + dy);
                if y < 0 || y >= GH as i64 { continue; }
                let li = land.of_grid[y as usize * GW + x as usize];
                if li == u32::MAX { continue; }
                let p = f.polity[li as usize];
                if p == 0 { continue; }
                let pol = &f.polities[p as usize - 1];
                if pol.kind != Kind::Civ || pol.cells > ISLAND_CELLS { continue; }
                let d = dx * dx + dy * dy;
                if best.map_or(true, |b| (d, p) < b) { best = Some((d, p)); }
            }
        }
        if let Some((_, p)) = best { return p; }
    }
    0
}

/// The nearest state (polity index + 1) to a label point within r cells, any size, or 0.
fn nearest_civ(land: &Land, f: &crate::prep::Frame, px: f32, py: f32, r: i64) -> u16 {
    let (gx, gy, _) = cell_at(land, px, py);
    let mut best: Option<(i64, u16)> = None;
    for dy in -r..=r {
        for dx in -r..=r {
            let (x, y) = ((gx + dx).rem_euclid(GW as i64), gy + dy);
            if y < 0 || y >= GH as i64 { continue; }
            let li = land.of_grid[y as usize * GW + x as usize];
            if li == u32::MAX { continue; }
            let p = f.polity[li as usize];
            if p == 0 || f.polities[p as usize - 1].kind != Kind::Civ { continue; }
            let d = dx * dx + dy * dy;
            if best.map_or(true, |b| (d, p) < b) { best = Some((d, p)); }
        }
    }
    best.map_or(0, |b| b.1)
}

/// DJ's 1765 countries (data/canon/country-shapes.json, lon/lat outlines):
/// each one's civilisation on the 1765 map (most of its cells) and its size.
fn country_civs(land: &Land, fr: &Frames, lastf: &crate::prep::Frame) -> Result<BTreeMap<String, (i32, u32, Vec<u32>)>> {
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(root().join("data/canon/country-shapes.json"))?)?;
    let mut out = BTreeMap::new();
    for (name, polys) in v["shapes"].as_object().unwrap() {
        let rings: Vec<Vec<(f64, f64)>> = polys.as_array().unwrap().iter()
            .map(|r| r.as_array().unwrap().iter().map(|p| (p[0].as_f64().unwrap(), p[1].as_f64().unwrap())).collect()).collect();
        let (mut x0, mut x1, mut y0, mut y1) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
        for r in &rings { for &(a, b) in r { x0 = x0.min(a); x1 = x1.max(a); y0 = y0.min(b); y1 = y1.max(b); } }
        let gx0 = (((x0 + 180.0) / 0.36).floor() as i64).max(0);
        let gx1 = (((x1 + 180.0) / 0.36).ceil() as i64).min(GW as i64 - 1);
        let gy0 = (((90.0 - y1) / 0.36).floor() as i64).max(0);
        let gy1 = (((90.0 - y0) / 0.36).ceil() as i64).min(GH as i64 - 1);
        let mut votes: BTreeMap<i32, u32> = BTreeMap::new();
        let mut cells = 0;
        let mut list = vec![];
        for gy in gy0..=gy1 {
            for gx in gx0..=gx1 {
                let (lon, lat) = ((gx as f64 + 0.5) * 0.36 - 180.0, 90.0 - (gy as f64 + 0.5) * 0.36);
                let mut inside = false;
                for r in &rings {
                    let mut j = r.len() - 1;
                    for i in 0..r.len() {
                        let (xi, yi, xj, yj) = (r[i].0, r[i].1, r[j].0, r[j].1);
                        if (yi > lat) != (yj > lat) && lon < (xj - xi) * (lat - yi) / (yj - yi) + xi { inside = !inside; }
                        j = i;
                    }
                }
                if !inside { continue; }
                let li = land.of_grid[gy as usize * GW + gx as usize];
                if li == u32::MAX { continue; }
                cells += 1;
                list.push(li);
                let p = lastf.polity[li as usize];
                if p == 0 { continue; }
                let pol = &lastf.polities[p as usize - 1];
                if pol.kind == Kind::Civ && pol.civ >= 0 { *votes.entry(pol.civ).or_default() += 1; }
            }
        }
        let civ = votes.iter().max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(a.0))).map(|e| *e.0).unwrap_or(-1);
        let _ = fr;
        out.insert(name.clone(), (civ, cells, list));
    }
    Ok(out)
}

pub fn build(land: &Land, fr: &Frames, home_mass: &[u32]) -> Result<Vec<Colony>> {
    Ok(build_with_guesses(land, fr, home_mass)?.0)
}

pub fn build_with_guesses(land: &Land, fr: &Frames, home_mass: &[u32]) -> Result<(Vec<Colony>, Vec<CodeGuess>)> {
    let words = load_words()?;
    // per code: the place names a tag was written beside, per map
    let mut tag_places: BTreeMap<String, BTreeMap<String, std::collections::BTreeSet<i32>>> = BTreeMap::new();
    let mut tag_maps: BTreeMap<String, std::collections::BTreeSet<i32>> = BTreeMap::new();
    let years: Vec<i32> = fr.frames.iter().map(|f| f.year).filter(|&y| y >= FROM && words.contains_key(&y)).collect();
    let frame_of: HashMap<i32, usize> = fr.frames.iter().enumerate().map(|(k, f)| (f.year, k)).collect();

    // 1. each code's mother: per map, the biggest state whose name starts with
    //    the code's letters and that is not tagged with it; votes over all maps
    let mut votes: BTreeMap<String, BTreeMap<(i32, String), u64>> = BTreeMap::new();
    // per map: (code, polity) tags
    let mut tags: BTreeMap<i32, Vec<(String, u16)>> = BTreeMap::new();
    for &y in &years {
        let f = &fr.frames[frame_of[&y]];
        let ws: Vec<Word> = words[&y].iter().map(|w| Word { t: w.0.clone(), x: w.1, y: w.2, w: w.3, h: w.4 }).collect();
        let mut here = vec![];
        for (k, w) in ws.iter().enumerate() {
            let Some(code) = tag_code(&w.t) else { continue };
            // a code the maps could not settle, or a map-read code before its owner's years
            if UNSETTLED.iter().any(|u| u.0 == code) || MAP_TAGS.iter().any(|m| m.code == code && y < m.from) { continue; }
            // the name it belongs to: just left of it on its line, or just above it
            let (tx, ty) = (w.x + w.w / 2.0, w.y + w.h / 2.0);
            let name = ws.iter().enumerate().filter(|(j, v)| *j != k && is_name(&v.t)).filter_map(|(_, v)| {
                let (vx, vy) = (v.x + v.w / 2.0, v.y + v.h / 2.0);
                let left = (vy - ty).abs() < v.h.max(w.h) * 0.8 && w.x - (v.x + v.w) > -10.0 && w.x - (v.x + v.w) < 60.0;
                let right = (vy - ty).abs() < v.h.max(w.h) * 0.8 && v.x - (w.x + w.w) > -10.0 && v.x - (w.x + w.w) < 60.0;
                let above = (vx - tx).abs() < v.w.max(w.w) && ty - vy > 0.0 && ty - vy < 2.5 * v.h.max(w.h);
                if left || right || above { Some(((vx - tx).powi(2) + (vy - ty).powi(2), vx, vy)) } else { None }
            }).min_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
            let mut p = 0;
            tag_maps.entry(code.clone()).or_default().insert(y);
            if let Some((_, vx, vy)) = name {
                if let Some(v) = ws.iter().find(|v| is_name(&v.t) && v.x + v.w / 2.0 == vx && v.y + v.h / 2.0 == vy) {
                    tag_places.entry(code.clone()).or_default().entry(v.t.clone()).or_default().insert(y);
                }
            }
            if let Some((_, vx, vy)) = name { p = polity_near(land, f, vx, vy); }
            if p == 0 { p = polity_near(land, f, tx, ty); }
            if p != 0 { here.push((code, p)); }
        }
        let tagged: std::collections::HashSet<(String, u16)> = here.iter().cloned().collect();
        // each state's own name: the biggest word written inside it (ties: the
        // first, leftmost); a mother country is the state whose name begins
        // with the code's letters, at home (not overseas itself), not tagged
        let mut main: BTreeMap<u16, (f32, f32, String)> = BTreeMap::new();
        for w in &ws {
            if !is_name(&w.t) { continue; }
            let (_, _, li) = cell_at(land, w.x + w.w / 2.0, w.y + w.h / 2.0);
            if li == u32::MAX { continue; }
            let p = f.polity[li as usize];
            if p == 0 { continue; }
            let e = main.entry(p).or_insert((0.0, f32::MAX, String::new()));
            if w.h > e.0 * 1.1 || (w.h > e.0 * 0.9 && w.x < e.1) { *e = (w.h.max(e.0), w.x, w.t.clone()); }
        }
        for (&p, (_, _, t)) in &main {
            let pol = &f.polities[p as usize - 1];
            if pol.kind != Kind::Civ || pol.civ < 0 { continue; }
            let code: String = t.chars().take(2).collect();
            if tagged.contains(&(code.clone(), p)) { continue; }
            let home = (0..n_cells(f)).filter(|&i| f.polity[i] == p && land.mass[i] == home_mass[pol.civ as usize]).count();
            if home * 2 < pol.cells as usize { continue; }
            *votes.entry(code).or_default().entry((pol.civ, t.clone())).or_default() += pol.cells as u64;
        }
        tags.insert(y, here);
    }
    // mother per code. A code is the first two letters of its owner's name, so
    // the candidates are DJ's 1765 countries (country-shapes.json) and the
    // colonial powers of his wiki board (colonial-ties.json) whose names begin
    // with them; a power is preferred, then the name written on more maps,
    // then the bigger country. The mother's civilisation is the one holding
    // most of that country's land on the 1765 map. A code no country name
    // fits falls back to the biggest state on the maps whose own name begins
    // with it.
    let lastf = fr.frames.last().unwrap();
    let countries = country_civs(land, fr, lastf)?;
    let powers: std::collections::BTreeSet<String> = std::fs::read_to_string(root().join("data/canon/colonial-ties.json")).ok()
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
        .and_then(|v| v["pairs"].as_array().map(|a| a.iter().filter_map(|p| p[1].as_str().map(|s| s.to_string())).collect()))
        .unwrap_or_default();
    let written = |name: &str| -> usize {
        let stem: String = name.chars().filter(|c| c.is_alphabetic()).take(5).collect::<String>().to_lowercase();
        words.values().filter(|ws| ws.iter().any(|w| w.0.to_lowercase().starts_with(&stem))).count()
    };
    let codes: std::collections::BTreeSet<String> = tags.values().flat_map(|v| v.iter().map(|t| t.0.clone())).collect();
    let mut mother: BTreeMap<String, (i32, String)> = BTreeMap::new();
    // DJ's table first. The mother's civilisation is the one holding most of
    // his 1765 country of that name; a country gone by 1765 (Ast-Kauria,
    // Kuwana, Ioith) is the civilisation most often ruling where its name is
    // written on the maps.
    // then the codes read from the maps (MAP_TAGS), resolved the same way
    let fixed: Vec<(&str, &str, &[&str])> = DJ_TAGS.iter().map(|t| (t.0, t.1, t.2))
        .chain(MAP_TAGS.iter().map(|m| (m.code, m.name, m.spellings))).collect();
    for &(code, dj_name, spellings) in &fixed {
        let found = spellings.iter().find_map(|s| countries.iter().find(|(n, c)| n.eq_ignore_ascii_case(s) && c.0 >= 0).map(|(n, c)| (c.0, n.clone())));
        if let Some(m) = found { mother.insert(code.to_string(), m); continue; }
        let lows: Vec<String> = spellings.iter().map(|s| s.to_lowercase()).collect();
        let mut by_civ: BTreeMap<i32, std::collections::BTreeSet<i32>> = BTreeMap::new();
        for &y in &years {
            let f = &fr.frames[frame_of[&y]];
            for w in &words[&y] {
                let t = w.0.to_lowercase();
                if !lows.iter().any(|s| t.starts_with(s.as_str())) { continue; }
                let mut p = polity_near(land, f, w.1 + w.3 / 2.0, w.2 + w.4 / 2.0);
                // a name written out at sea beside its land (Ioith): the nearest state of any size
                if p == 0 { p = nearest_civ(land, f, w.1 + w.3 / 2.0, w.2 + w.4 / 2.0, 12); }
                if p == 0 { continue; }
                let pol = &f.polities[p as usize - 1];
                if pol.civ >= 0 { by_civ.entry(pol.civ).or_default().insert(y); }
            }
        }
        match by_civ.iter().max_by(|a, b| a.1.len().cmp(&b.1.len()).then(b.0.cmp(a.0))) {
            Some((&civ, _)) => { mother.insert(code.to_string(), (civ, dj_name.to_string())); }
            None => eprintln!("colonies: ({code}) {dj_name}: name not found on the maps"),
        }
    }
    let is_dj = |c: &str| DJ_TAGS.iter().any(|t| t.0 == c);
    for code in &codes {
        if is_dj(code) || MAP_TAGS.iter().any(|m| m.code == code) { continue; }
        let lc = code.to_lowercase();
        let mut cand: Vec<(&String, &(i32, u32, Vec<u32>))> = countries.iter().filter(|(n, _)| n.to_lowercase().starts_with(&lc)).collect();
        cand.sort_by(|a, b| powers.contains(b.0).cmp(&powers.contains(a.0)).then(written(b.0).cmp(&written(a.0))).then(b.1 .1.cmp(&a.1 .1)).then(a.0.cmp(b.0)));
        if let Some((name, (civ, _, _))) = cand.first() {
            let civ = *civ;
            if civ >= 0 { mother.insert(code.clone(), (civ, (*name).clone())); continue; }
        }
        let Some(v) = votes.get(code) else { continue };
        let mut by_civ: BTreeMap<i32, u64> = BTreeMap::new();
        for ((c, _), n) in v { *by_civ.entry(*c).or_default() += n; }
        let Some((&civ, _)) = by_civ.iter().max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(a.0))) else { continue };
        let name = v.iter().filter(|((c, _), _)| *c == civ).max_by(|a, b| a.1.cmp(b.1).then(b.0 .1.cmp(&a.0 .1))).map(|((_, n), _)| n.clone()).unwrap_or_default();
        mother.insert(code.clone(), (civ, name));
    }
    if std::env::var("COLONIES_DEBUG").is_ok() {
        for (code, (civ, name)) in &mother {
            let empty = BTreeMap::new();
            let vv = votes.get(code).unwrap_or(&empty);
            let tot: u64 = vv.values().sum::<u64>().max(1);
            let mut top: Vec<_> = vv.iter().collect();
            top.sort_by(|a, b| b.1.cmp(a.1));
            eprintln!("({code}) -> {} [{}] {:?}", name, fr.civs[*civ as usize].name, top.iter().take(4).map(|((c, n), v)| format!("{}:{} {:.0}%", fr.civs[*c as usize].name, n, **v as f64 * 100.0 / tot as f64)).collect::<Vec<_>>());
        }
    }

    // 2. per cell, per map: whose colony (index into mlist), if any
    let mlist: Vec<(String, i32, String)> = mother.iter().map(|(k, (c, n))| (k.clone(), *c, n.clone())).collect();
    let n = land.n;
    let mut owner: Vec<Vec<i32>> = vec![vec![-1; n]; years.len()];
    for (k, &y) in years.iter().enumerate() {
        let f = &fr.frames[frame_of[&y]];
        let mut pol_owner: HashMap<u16, Vec<i32>> = HashMap::new();
        for (code, p) in &tags[&y] {
            let Some(mi) = mlist.iter().position(|m| &m.0 == code) else { continue };
            let e = pol_owner.entry(*p).or_default();
            if !e.contains(&(mi as i32)) { e.push(mi as i32); }
        }
        for i in 0..n {
            let p = f.polity[i];
            if p == 0 { continue; }
            if let Some(ms) = pol_owner.get(&p) {
                // overseas only: a tagged neighbour on the mother's own landmass is a conquest, not a colony.
                // A state can carry several tags (its neighbours', in a merged
                // state); the first overseas one is its owner.
                if let Some(&m) = ms.iter().find(|&&m| land.mass[i] != home_mass[mlist[m as usize].1 as usize]) { owner[k][i] = m; }
                else if k > 0 && (k.saturating_sub(SWITCH_GAP as usize / 5)..k).any(|q| owner[q][i] >= 0) {
                    // a colony changes owners (DJ, 20 Dec 2026): a state held
                    // as a colony within the last 30 years passes to a tag DJ
                    // confirmed even when that mother's own landmass is this
                    // one (South Acrola, from Ashain to Emara)
                    if let Some(&m) = ms.iter().find(|&&m| DJ_TAGS.iter().any(|t| t.0 == mlist[m as usize].0)) { owner[k][i] = m; }
                }
            }
        }
    }
    // bridge OCR misses: a gap of up to GAP maps between two maps of one owner
    for i in 0..n {
        let mut last: Option<(usize, i32)> = None;
        for k in 0..years.len() {
            let o = owner[k][i];
            if o < 0 { continue; }
            if let Some((lk, lo)) = last { if lo == o && k - lk > 1 && k - lk <= GAP + 1 { for q in lk + 1..k { owner[q][i] = o; } } }
            last = Some((k, o));
        }
    }

    if let Ok(v) = std::env::var("COLONY_CELL") {
        let mut it = v.split(',');
        let (x, y): (usize, usize) = (it.next().unwrap().parse()?, it.next().unwrap().parse()?);
        let li = land.of_grid[y * GW + x] as usize;
        for (k, &yr) in years.iter().enumerate() { if yr >= 1600 { let p = fr.frames[frame_of[&yr]].polity[li]; eprintln!("mass {} homes {:?}", land.mass[li], mlist.iter().map(|m| (m.0.clone(), home_mass[m.1 as usize])).collect::<Vec<_>>()); eprintln!("{yr}: owner {:?} polity {} tags {:?}", if owner[k][li] >= 0 { Some(&mlist[owner[k][li] as usize].0) } else { None }, p, tags[&yr].iter().filter(|t| t.1 == p).map(|t| t.0.clone()).collect::<Vec<_>>()); } }
    }
    // 3. per 1765 state: its colonial past
    let ln = &words[&lastf.year];
    let mut by_state: BTreeMap<u16, Vec<u32>> = BTreeMap::new();
    for i in 0..n { if lastf.polity[i] != 0 { by_state.entry(lastf.polity[i]).or_default().push(i as u32); } }
    let mut out: Vec<Colony> = vec![];
    // states never tagged, and (civ, landmass, index) of the colonies
    let mut rest = vec![];
    let mut civ_mass: Vec<(i32, u32, usize)> = vec![];
    for (p, cells) in by_state {
        let pol = &lastf.polities[p as usize - 1];
        if pol.kind != Kind::Civ { continue; }
        // per cell: mother, first and last tagged map
        let mut per_m: BTreeMap<i32, Vec<(i32, i32, u32)>> = BTreeMap::new();
        let mut maps_tagged: BTreeMap<i32, std::collections::BTreeSet<i32>> = BTreeMap::new();
        for &i in &cells {
            let mut seen: BTreeMap<i32, (i32, i32, u32)> = BTreeMap::new();
            for (k, &y) in years.iter().enumerate() {
                let o = owner[k][i as usize];
                if o < 0 { continue; }
                let e = seen.entry(o).or_insert((y, y, 0));
                e.1 = y; e.2 += 1;
                maps_tagged.entry(o).or_default().insert(y);
            }
            for (m, v) in seen { if v.2 >= 3 { per_m.entry(m).or_default().push(v); } }
        }
        if std::env::var("COLONIES_DEBUG").is_ok() {
            eprintln!("state {:?} {} cells at {:.0},{:.0}: {:?}", pol.rgb, cells.len(), pol.cx, pol.cy, per_m.iter().map(|(m, v)| (mlist[*m as usize].0.clone(), v.len())).collect::<Vec<_>>());
        }
        let best = per_m.iter().max_by(|a, b| a.1.len().cmp(&b.1.len()).then(b.0.cmp(a.0))).map(|(m, v)| (*m, v.clone()));
        let tagged = best.as_ref().map_or(false, |(_, v)| v.len() >= 3 && v.len() as f64 >= 0.1 * cells.len() as f64);
        let (mut km, mut sx, mut sy) = (0f64, 0f64, 0f64);
        for &i in &cells { let k = land.km2[i as usize] as f64; km += k; sx += land.x[i as usize] as f64 * k; sy += land.y[i as usize] as f64 * k; }
        // its name on the 1765 map: the biggest written word inside it, with
        // the words of the same size beside or under it ("Far Lands", "United
        // Mihili")
        let inside: Vec<&(String, f32, f32, f32, f32)> = ln.iter().filter(|w| w.0.chars().next().map_or(false, |c| c.is_uppercase()) && w.0.chars().all(|c| c.is_alphabetic())).filter(|w| {
            let (_, _, li) = cell_at(land, w.1 + w.3 / 2.0, w.2 + w.4 / 2.0);
            li != u32::MAX && lastf.polity[li as usize] == p
        }).collect();
        let name = inside.iter().filter(|w| w.0.chars().count() >= 3).max_by(|a, b| a.4.partial_cmp(&b.4).unwrap().then(b.0.cmp(&a.0))).map(|w0| {
            let mut group = vec![*w0];
            loop {
                let add: Vec<&(String, f32, f32, f32, f32)> = inside.iter().copied().filter(|w| !group.iter().any(|g| std::ptr::eq(*g, *w))).filter(|w| {
                    (w.4 - w0.4).abs() < 0.25 * w0.4 && group.iter().any(|g| {
                        let same_line = (w.2 - g.2).abs() < 0.6 * g.4 && (w.1 - (g.1 + g.3)).abs().min((g.1 - (w.1 + w.3)).abs()) < 1.2 * g.4;
                        let below = (w.2 - (g.2 + g.4)).abs() < 0.8 * g.4 && w.1 < g.1 + g.3 && w.1 + w.3 > g.1;
                        let above = (g.2 - (w.2 + w.4)).abs() < 0.8 * g.4 && w.1 < g.1 + g.3 && w.1 + w.3 > g.1;
                        same_line || below || above
                    })
                }).collect();
                if add.is_empty() { break; }
                group.extend(add);
            }
            // the overlapping tiles can read one word twice ("Volve", "Volver"): keep the longer
            let all = group.clone();
            group.retain(|a| !all.iter().any(|b| !std::ptr::eq(*a, *b) && b.0.starts_with(&a.0) && (b.0.len(), b.1 as i64, b.2 as i64) > (a.0.len(), a.1 as i64, a.2 as i64)));
            let line = |w: &(String, f32, f32, f32, f32)| ((w.2 - w0.2) / w0.4).round() as i64;
            group.sort_by(|a, b| (line(a), a.1 as i64).cmp(&(line(b), b.1 as i64)));
            group.iter().map(|w| w.0.as_str()).collect::<Vec<_>>().join(" ")
        });
        let civ_name = if pol.civ >= 0 { fr.civs[pol.civ as usize].name.clone() } else { "?".into() };
        let name = name.unwrap_or_else(|| format!("{} land at {},{}", civ_name, (sx / km).round(), (sy / km).round()));
        let mut masses: BTreeMap<u32, usize> = BTreeMap::new();
        for &i in &cells { *masses.entry(land.mass[i as usize]).or_default() += 1; }
        let mass = masses.iter().max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(a.0))).map(|e| *e.0).unwrap_or(u32::MAX);
        if !tagged {
            rest.push((pol.civ, mass, name, civ_name, cells, km.round(), (sx / km) as f32, (sy / km) as f32));
            continue;
        }
        let (m0, v0) = best.unwrap();
        // the state's colonial years: medians over its tagged cells
        let med = |mut a: Vec<i32>| { a.sort(); a[a.len() / 2] };
        // Colonies change owners (DJ, 20 Dec 2026). Owners: the main one, and
        // any other whose tag stood on the state's land for 3 maps or more,
        // on 10% of its cells, in years that do not overlap an owner already
        // taken (5 years of slack): one tag taking over from another across
        // the maps, OCR gaps bridged above. Cells are the weight.
        let mut cand: Vec<(i32, usize, i32, i32)> = per_m.iter()
            .filter(|(m, v)| **m == m0 || (v.len() >= 3 && v.len() as f64 >= 0.1 * cells.len() as f64 && maps_tagged.get(m).map_or(0, |s| s.len()) >= 3))
            .map(|(m, v)| (*m, v.len(), med(v.iter().map(|t| t.0).collect()), med(v.iter().map(|t| t.1).collect()))).collect();
        cand.sort_by(|a, b| (b.0 == m0).cmp(&(a.0 == m0)).then(b.1.cmp(&a.1)).then(a.0.cmp(&b.0)));
        let mut chosen: Vec<(i32, usize, i32, i32)> = vec![];
        for c in cand {
            if chosen.iter().all(|o| c.2 >= o.3 - OVERLAP || c.3 <= o.2 + OVERLAP) && c.2 <= c.3 { chosen.push(c); }
        }
        chosen.sort_by(|a, b| a.2.cmp(&b.2).then(a.0.cmp(&b.0)));
        // only owners that follow one another: the chain through the main
        // owner whose gaps are at most SWITCH_GAP years (an owner 150 years
        // later is a new colonisation after an independence, not a change)
        {
            let ai = chosen.iter().position(|c| c.0 == m0).unwrap();
            let (mut lo, mut hi) = (ai, ai);
            while lo > 0 && chosen[lo].2 - chosen[lo - 1].3 <= SWITCH_GAP { lo -= 1; }
            while hi + 1 < chosen.len() && chosen[hi + 1].2 - chosen[hi].3 <= SWITCH_GAP { hi += 1; }
            chosen = chosen[lo..=hi].to_vec();
        }
        let first_from = chosen[0].2;
        let &(m, nv, _, last_tagged) = chosen.last().unwrap();
        let v = per_m[&m].clone();
        let _ = (v0, nv);
        let from = first_from;
        let independence = if last_tagged >= lastf.year { None } else { years.iter().copied().find(|&y| y > last_tagged) };
        civ_mass.push((pol.civ, mass, out.len()));
        let mut owners: Vec<Owner> = vec![];
        for (k, &(om, _, of, ol)) in chosen.iter().enumerate() {
            let (oc, on) = (mlist[om as usize].0.clone(), mlist[om as usize].2.clone());
            let ocv = mlist[om as usize].1;
            owners.push(Owner {
                code: oc, mother_cells: countries.get(&on).map(|c| c.2.clone()).unwrap_or_default(), mother_name: on,
                mother_civ: ocv, mother_civ_name: fr.civs[ocv as usize].name.clone(), mother_lang: fr.civs[ocv as usize].lang.clone(),
                from: of, last_tagged: ol, until: chosen.get(k + 1).map(|n| n.2).or(independence), source: "maps".into(),
            });
        }
        let (code, mname) = (mlist[m as usize].0.clone(), mlist[m as usize].2.clone());
        let mother_cells = countries.get(&mname).map(|c| c.2.clone()).unwrap_or_default();
        let mi = m;
        let m = mlist[mi as usize].1;
        out.push(Colony {
            name,
            joined: None,
            civ: civ_name,
            code,
            mother_name: mname,
            mother_civ: m,
            mother_civ_name: fr.civs[m as usize].name.clone(),
            mother_lang: fr.civs[m as usize].lang.clone(),
            mother_cells,
            from,
            last_tagged,
            independence,
            branch: independence.map_or(false, |y| y < BRANCH_BEFORE),
            tagged_cells: v.len() as u32,
            cells,
            km2: km.round(),
            x: (sx / km) as f32,
            y: (sy / km) as f32,
            maps_tagged: maps_tagged.get(&mi).map_or(0, |s| s.len() as u32),
            owners,
        });
    }
    // A state never tagged, of the same civilisation (colour) as a colony on
    // the same landmass, is the same colonial people: land first settled after
    // independence (the middle continent's interior, grey until about 1550,
    // then Nia and Andsaudare in the colonies' pink). It follows the biggest
    // such colony.
    for (civ, mass, name, civ_name, cells, km, x, y) in rest {
        if civ < 0 { continue; }
        // only a colony the maps show plainly: half its land tagged, on ten maps or more
        let Some(&(_, _, ci)) = civ_mass.iter().filter(|c| c.0 == civ && c.1 == mass && out[c.2].maps_tagged >= 10 && out[c.2].tagged_cells * 2 >= out[c.2].cells.len() as u32).max_by(|a, b| out[a.2].km2.partial_cmp(&out[b.2].km2).unwrap().then(b.2.cmp(&a.2))) else { continue };
        let c = &out[ci];
        let j = Colony { name, civ: civ_name, joined: Some(c.name.clone()), tagged_cells: 0, maps_tagged: 0, cells, km2: km, x, y, ..c.clone() };
        out.push(j);
    }
    // DJ's corrections (data/sim/colony-overrides.json): his words, with the
    // owners and years he gave, win over the maps.
    {
        let p = root().join("data/sim/colony-overrides.json");
        if let Ok(txt) = std::fs::read_to_string(&p) {
            let v: serde_json::Value = serde_json::from_str(&txt)?;
            for o in v["overrides"].as_array().cloned().unwrap_or_default() {
                let names: Vec<String> = match &o["colonies"] { serde_json::Value::Array(a) => a.iter().filter_map(|s| s.as_str().map(|s| s.to_string())).collect(), _ => vec![] };
                let mut owners: Vec<Owner> = vec![];
                for w in o["owners"].as_array().cloned().unwrap_or_default() {
                    let code = w["code"].as_str().unwrap_or("");
                    let Some(mi) = mlist.iter().position(|m| m.0 == code) else { eprintln!("colony-overrides: code ({code}) has no mother"); continue };
                    let (oc, ocv, on) = (mlist[mi].0.clone(), mlist[mi].1, mlist[mi].2.clone());
                    owners.push(Owner {
                        code: oc, mother_cells: countries.get(&on).map(|c| c.2.clone()).unwrap_or_default(), mother_name: on,
                        mother_civ: ocv, mother_civ_name: fr.civs[ocv as usize].name.clone(), mother_lang: fr.civs[ocv as usize].lang.clone(),
                        from: w["from"].as_i64().unwrap_or(0) as i32, last_tagged: w["from"].as_i64().unwrap_or(0) as i32, until: None, source: "override".into(),
                    });
                }
                owners.sort_by_key(|w| w.from);
                if owners.is_empty() { continue; }
                for c in out.iter_mut() {
                    if !(names.contains(&c.name) || c.joined.as_ref().map_or(false, |j| names.contains(j))) { continue; }
                    let mut ow = owners.clone();
                    let ind = if o.get("independence").is_some() { o["independence"].as_i64().map(|y| y as i32) } else { c.independence };
                    for k in 0..ow.len() {
                        ow[k].until = ow.get(k + 1).map(|n| n.from).or(ind);
                        ow[k].last_tagged = ow[k].until.map_or(ow[k].from, |u| years.iter().copied().filter(|&y| y < u).last().unwrap_or(u));
                    }
                    let l = ow.last().unwrap().clone();
                    c.code = l.code.clone(); c.mother_name = l.mother_name.clone(); c.mother_civ = l.mother_civ;
                    c.mother_civ_name = l.mother_civ_name.clone(); c.mother_lang = l.mother_lang.clone(); c.mother_cells = l.mother_cells.clone();
                    c.from = ow[0].from; c.last_tagged = l.last_tagged; c.independence = ind;
                    c.branch = ind.map_or(false, |y| y < BRANCH_BEFORE);
                    c.owners = ow;
                }
            }
        }
    }
    out.sort_by(|a, b| b.km2.partial_cmp(&a.km2).unwrap().then(a.name.cmp(&b.name)));
    let guesses = mother.iter().filter(|(c, _)| !is_dj(c) && !MAP_TAGS.iter().any(|m| m.code == c.as_str())).map(|(code, (civ, name))| {
        let (sample, sample_maps) = tag_places.get(code).and_then(|m| m.iter().max_by(|a, b| a.1.len().cmp(&b.1.len()).then(b.0.cmp(a.0))).map(|(n, s)| (n.clone(), s.len() as u32))).unwrap_or_default();
        CodeGuess {
            code: code.clone(), mother_name: name.clone(), mother_civ_name: fr.civs[*civ as usize].name.clone(),
            maps: tag_maps.get(code).map_or(0, |s| s.len() as u32), sample, sample_maps,
        }
    }).collect();
    Ok((out, guesses))
}

/// colonies.json: the list, with DJ's wiki years beside where they exist
/// (data/canon/colonial-ties.json, a check on the reading, not a source).
pub fn to_json(cs: &[Colony]) -> serde_json::Value {
    let ties: HashMap<String, (String, i64)> = std::fs::read_to_string(root().join("data/canon/colonial-ties.json")).ok()
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
        .and_then(|v| v["pairs"].as_array().cloned())
        .map(|a| a.iter().filter_map(|p| Some((p[0].as_str()?.to_lowercase(), (p[1].as_str()?.to_string(), p[2].as_i64()?)))).collect())
        .unwrap_or_default();
    let list: Vec<serde_json::Value> = cs.iter().map(|c| {
        let wiki = ties.get(&c.name.to_lowercase());
        serde_json::json!({
            "colony": c.name, "civilisation": c.civ,
            "tag": format!("({})", c.code), "mother": c.mother_name, "motherCivilisation": c.mother_civ_name, "motherLanguage": c.mother_lang,
            "from": c.from, "lastTagged": c.last_tagged, "independence": c.independence,
            "branches": c.branch,
            "km2": c.km2, "cells": c.cells.len(), "taggedCells": c.tagged_cells, "mapsTagged": c.maps_tagged,
            "x": (c.x * 10.0).round() / 10.0, "y": (c.y * 10.0).round() / 10.0,
            "sameCivilisationAs": c.joined,
            "owners": c.owners.iter().map(|o| serde_json::json!({"tag": format!("({})", o.code), "mother": o.mother_name, "motherCivilisation": o.mother_civ_name, "motherLanguage": o.mother_lang, "from": o.from, "lastTagged": o.last_tagged, "until": o.until, "source": o.source})).collect::<Vec<_>>(),
            "changedOwners": c.owners.len() > 1,
            "wiki": wiki.map(|(m, y)| serde_json::json!({"mother": m, "independence": y})),
        })
    }).collect();
    serde_json::json!({
        "_readme": format!("Colonies read from DJ's yearly maps (sim/src/colonies.rs): a state of 1765 is a colony of M where M's bracket tag, e.g. (Em), was written on it (OCR of every map from {FROM}, data/sim/map-labels.json), overseas from M's home landmass. 'from' = first map with the tag, 'lastTagged' = the last, 'owners' = who held it in turn (a colony can change owners, DJ 20 Dec 2026: one tag taking over from another on the maps; data/sim/colony-overrides.json holds his own corrections), the mother fields being the last owner's, 'independence' = the next map (null = still a colony in 1765); medians over the state's tagged cells. 'branches': independence before {BRANCH_BEFORE} (DJ: 'besides the ones that happened in the past 150 years, those ones stay the same'), so the colony's speech is its own daughter language from that year; otherwise it is a colonial variety of the mother's language. Colour is not used (it is a civilisation; an independent colony keeps its mother's colour). 'wiki' = DJ's Colonial Assignments board (data/canon/colonial-ties.json), shown as a check only."),
        "branchBefore": BRANCH_BEFORE,
        "colonies": list,
    })
}
