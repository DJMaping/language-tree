//! The simulation: who spoke what, where, from 12,000 BFA to 1765 AFA.
//!
//! Every land cell (about 40 km across) holds
//!   - a population,
//!   - up to K speech communities ("stocks": a family such as Alzuria-Ayuman,
//!     or one of the forager peoples invented for the lands before the
//!     families), each with its share of the cell's people,
//!   - a dialect position `d` (D numbers) for the cell's main stock.
//!
//! Each step (STEP years):
//!   1. population grows toward what the land feeds (more for farmers, more
//!      under a state; nothing where DJ's map is white);
//!   2. speech spreads between neighbours in proportion to how many people
//!      push from each side (farmers push harder than foragers, and a young
//!      family harder than an old one), weighted by the ground between
//!      (rivers, coasts easy; mountains, desert and sea hard);
//!   3. rulers shift their subjects' speech according to their style (L, M, S,
//!      T: see config.rs), how long they have ruled, and shared religion;
//!   4. dialects drift (each place on its own) and level (neighbours of the
//!      same stock pull together, more inside one state, and toward the
//!      state's capital): dialect chains, and splits where contact is weak.
//!
//! Languages are not stored: they are found afterwards by measuring how far
//! dialects have drifted apart (langs.rs), so births, deaths and dates come
//! out of the run.

use crate::chart::{Chart, Targets};
use crate::config::{self, Style};
use crate::grid::*;
use crate::prep::{FaithMap, Frames, Kind};
use anyhow::Result;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub const K: usize = 3;
pub const D: usize = 4;
pub const STEP: i32 = 10;
pub const START: i32 = -12000;
pub const END: i32 = 1765;
pub const NONE: u16 = u16::MAX;

/// All the knobs of the run in one place, so a later tuning pass (or model)
/// changes numbers here rather than hunting through the code.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Params {
    pub seed: u64,
    /// steer toward DJ's maps (false = the blind run)
    pub steer: bool,
    /// forager peoples scattered at the start
    pub foragers: usize,
    /// share of the outside pressure taken each step
    pub spread: f32,
    /// how much a cell's own people resist outside speech
    pub inertia: f32,
    /// dialect drift per step (standard deviation)
    pub drift: f32,
    /// dialect levelling between neighbours, per step
    pub level: f32,
    /// pull toward the state's capital, per step, for L and M rulers
    pub capital_pull_l: f32,
    pub capital_pull_m: f32,
    /// yearly shift toward the rulers' speech by style
    pub shift_l: f32,
    pub shift_m: f32,
    pub shift_s: f32,
    pub shift_t: f32,
    pub shift_default: f32,
    /// a family's head start over its neighbours fades over this many years
    pub mobility_fade: f32,
    /// the steered run's yearly pull toward DJ's maps
    pub steer_rate: f32,
    /// refuges of older peoples in the steered run (see Steer::refuge): the
    /// share the older people must hold in 1550, and rough ground (band) or
    /// low development that lets it survive
    #[serde(default = "d_refuge_share")]
    pub refuge_share: f32,
    #[serde(default = "d_refuge_band")]
    pub refuge_band: u8,
    #[serde(default = "d_refuge_dev")]
    pub refuge_dev: f32,
    /// yearly growth of farmers' share over foragers' in one place (times fertility)
    pub farm_growth: f32,
    /// how far a dialect may be from its language's mean (langs.rs); the
    /// steered run spaces DJ's languages by it
    pub radius: f32,
    /// the steered run's dialect pull toward DJ's 1765 languages where no state
    /// rules, relative to its family pull (under a state it is 1: his languages)
    pub world_dialect_pull: f32,
    /// from this year states push one national language (capital pull rising
    /// to modern_pull per step by 1765)
    pub modern_from: i32,
    pub modern_pull: f32,
    /// years under states after which a place counts as fully civilised
    pub civ_mature_years: f32,
    /// The steered run's early FAMILY pull (see `family_pull_at`): language
    /// families mostly stay where they are for millennia (Nichols 1992; only
    /// documented expansions move them), so a place whose 1765 family on DJ's
    /// maps is F gently favours F long before the language steering starts.
    /// 0 turns it off. It is the strength reached at STEER_WORLD.0.
    #[serde(default = "d_family_pull")]
    pub family_pull: f32,
    /// the pull starts at max(the family's own start, this year) and grows
    /// from nothing to family_pull by STEER_WORLD.0
    #[serde(default = "d_family_pull_from")]
    pub family_pull_from: i32,
    /// how much more F's push into a place counts there at full strength
    /// (1 = twice as much), and how much harder F is to push out of it
    #[serde(default = "d_family_pull_spread")]
    pub family_pull_spread: f32,
    /// yearly shift toward F inside a place where F is already spoken (as
    /// the main or a minority speech), at full strength
    #[serde(default = "d_family_pull_shift")]
    pub family_pull_shift: f32,
    /// the pull's factor where a state of another family rules the place
    /// (DJ's rulers maps stand: their shift is unchanged, the pull is weaker)
    /// and on rough ground (band >= refuge_band: residual zones, as the
    /// Caucasus, keep their older peoples)
    #[serde(default = "d_family_pull_ruled")]
    pub family_pull_ruled: f32,
    #[serde(default = "d_family_pull_rough")]
    pub family_pull_rough: f32,
}

impl Default for Params {
    fn default() -> Self {
        Params {
            seed: 1765,
            steer: false,
            foragers: 420,
            spread: 0.12,
            inertia: 1.5,
            drift: 0.028,
            level: 0.10,
            capital_pull_l: 0.12,
            capital_pull_m: 0.03,
            shift_l: 0.0025,
            shift_m: 0.0003,
            shift_s: 0.008,
            shift_t: 0.002,
            shift_default: 0.0008,
            mobility_fade: 3000.0,
            steer_rate: 0.01,
            refuge_share: d_refuge_share(),
            refuge_band: d_refuge_band(),
            refuge_dev: d_refuge_dev(),
            farm_growth: 0.004,
            radius: 0.15,
            world_dialect_pull: 0.8,
            modern_from: 1600,
            modern_pull: 0.3,
            civ_mature_years: 1500.0,
            family_pull: d_family_pull(),
            family_pull_from: d_family_pull_from(),
            family_pull_spread: d_family_pull_spread(),
            family_pull_shift: d_family_pull_shift(),
            family_pull_ruled: d_family_pull_ruled(),
            family_pull_rough: d_family_pull_rough(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Stock {
    pub name: String,
    /// index into the families config, if this is one of DJ's families
    pub family: Option<usize>,
    pub born: i32,
    pub mobility: f32,
    pub sea: f32,
    pub rgb: [u8; 3],
}

/// One saved moment of the run (every century).
#[derive(Clone, Serialize, Deserialize)]
pub struct Snapshot {
    pub year: i32,
    pub pop: Vec<f32>,
    /// main stock per cell (NONE = nobody)
    pub main: Vec<u16>,
    /// its share of the cell
    pub main_share: Vec<f32>,
    /// second stock and share (bilingual or shifting places)
    pub second: Vec<u16>,
    pub second_share: Vec<f32>,
    pub d: Vec<[f32; D]>,
    /// the ruling stock where a state rules the cell (NONE otherwise)
    pub ruler: Vec<u16>,
    /// what Andah's own historians could know: inside a named state
    pub known: Vec<bool>,
    /// years each place had spent under states by then (see State::civ_years)
    pub civ_years: Vec<f32>,
    /// years under a settler (S) state: settlers bring their language whole,
    /// so settled land is uniform however recently ruled (the Americas,
    /// Australia)
    pub settled_years: Vec<f32>,
}

#[derive(Serialize, Deserialize)]
pub struct Run {
    pub params: Params,
    pub stocks: Vec<Stock>,
    pub families: Vec<String>,
    pub snapshots: Vec<Snapshot>,
    /// contact recorded for loan layers: (century, from stock, to stock, kind, weight)
    pub contact: Vec<ContactRec>,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct ContactRec {
    pub year: i32,
    pub x: u16,
    pub y: u16,
    pub from: u16,
    pub to: u16,
    /// 0 substrate (the old speech under a shift), 1 superstrate (rulers), 2 neighbour
    pub kind: u8,
    pub weight: f32,
}

// ---------------------------------------------------------------- links between cells

pub struct Links {
    pub start: Vec<u32>,
    pub to: Vec<u32>,
    pub w: Vec<f32>,
    pub sea: Vec<bool>,
}

pub fn build_links(land: &Land) -> Links {
    let mut start = vec![0u32; land.n + 1];
    let mut to = vec![];
    let mut w = vec![];
    let mut sea = vec![];
    let mut nb = Vec::new();
    // coastal cells by grid position, for sea crossings
    let coast_grid: Vec<u32> = {
        let mut g = vec![u32::MAX; GW * GH];
        for i in 0..land.n {
            if land.coast[i] { g[land.y[i] as usize * GW + land.x[i] as usize] = i as u32; }
        }
        g
    };
    for i in 0..land.n {
        start[i] = to.len() as u32;
        land.neighbours(i, &mut nb);
        for &j in nb.iter() {
            let dx = if land.x[i] == land.x[j] { 0.0 } else { cell_w_km(land.y[i] as usize) };
            let dy = if land.y[i] == land.y[j] { 0.0 } else { cell_h_km() };
            let dist = ((dx * dx + dy * dy) as f32).sqrt().max(1.0);
            let c = 0.5 * (land.cost[i] + land.cost[j]);
            to.push(j as u32);
            w.push((40.0 / dist) / c);
            sea.push(false);
        }
        // sea crossings: the nearest few coastal cells within ~6 cells that are not neighbours
        if land.coast[i] {
            let (x, y) = (land.x[i] as i64, land.y[i] as i64);
            let mut cand: Vec<(f32, usize)> = vec![];
            for dy in -6i64..=6 {
                for dx in -6i64..=6 {
                    if dx.abs() <= 1 && dy.abs() <= 1 { continue; }
                    let ny = y + dy;
                    if ny < 0 || ny >= GH as i64 { continue; }
                    let nx = (x + dx).rem_euclid(GW as i64);
                    let j = coast_grid[ny as usize * GW + nx as usize];
                    if j == u32::MAX { continue; }
                    let j = j as usize;
                    // only across water: a different landmass, or far along the same coast
                    if land.mass[j] == land.mass[i] && dx.abs() + dy.abs() < 5 { continue; }
                    let km = (((dx as f64) * cell_w_km(y as usize)).powi(2) + ((dy as f64) * cell_h_km()).powi(2)).sqrt() as f32;
                    cand.push((km, j));
                }
            }
            cand.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
            for &(km, j) in cand.iter().take(3) {
                to.push(j as u32);
                w.push(0.12 * 40.0 / km.max(40.0));
                sea.push(true);
            }
        }
    }
    start[land.n] = to.len() as u32;
    Links { start, to, w, sea }
}

// ---------------------------------------------------------------- random numbers

/// Deterministic noise per (seed, purpose, step, cell, k): no shared stream, so
/// the cells can be stepped in parallel and adding a draw never shifts another.
#[inline]
pub fn hash(seed: u64, a: u64, b: u64, c: u64) -> u64 {
    let mut z = seed ^ a.wrapping_mul(0x9E3779B97F4A7C15) ^ b.wrapping_mul(0xC2B2AE3D27D4EB4F) ^ c.wrapping_mul(0x165667B19E3779F9);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
    z ^ (z >> 31)
}
#[inline]
pub fn unif(h: u64) -> f32 {
    (h >> 40) as f32 / (1u64 << 24) as f32
}
/// roughly normal (sum of four uniforms)
#[inline]
pub fn gauss(seed: u64, a: u64, b: u64, c: u64) -> f32 {
    let h = hash(seed, a, b, c);
    let s = ((h & 0xffff) + ((h >> 16) & 0xffff) + ((h >> 32) & 0xffff) + (h >> 48)) as f32 / 65535.0;
    (s - 2.0) * 1.732
}

const P_DRIFT: u64 = 1;
const P_FORAGER: u64 = 2;
const P_COLOUR: u64 = 3;

// ---------------------------------------------------------------- the world as the run sees it

pub struct World<'a> {
    pub land: &'a Land,
    pub links: Links,
    pub frames: &'a Frames,
    pub faith: &'a [FaithMap],
    pub targets: &'a Targets,
    pub chart: &'a Chart,
    pub fams: config::FamiliesFile,
    pub styles: config::StylesFile,
    /// per frame: polity index -> style (from DJ's nations, located by their cities)
    pub nation_style: Vec<HashMap<u16, (Style, Option<(Style, u16)>)>>,
    /// per civ index: the family stock its chart language belongs to
    pub civ_family: Vec<Option<usize>>,
    /// per civ index: its main landmass (most cells over all frames)
    pub civ_home_mass: Vec<u32>,
    /// per cell: the year farming reaches it from DJ's five centres
    pub farm_arrival: Vec<i32>,
}

/// Each civilisation's home landmass: where it held most land before the age
/// of colonies (frames before COLONIAL_AGE), else, for a civ that first appears
/// later, over all frames. Counting all frames made the Passonians' home their
/// colonies' continent, and (once Emaran's colour was read, 20 Dec 2026) could
/// have done the same to any coloniser whose colonies outgrew its homeland.
pub fn home_masses(land: &Land, frames: &Frames) -> Vec<u32> {
    let mut early: Vec<HashMap<u32, u32>> = vec![HashMap::new(); frames.civs.len()];
    let mut all: Vec<HashMap<u32, u32>> = vec![HashMap::new(); frames.civs.len()];
    for f in &frames.frames {
        for i in (0..land.n).step_by(7) {
            let p = f.polity[i];
            if p == 0 { continue; }
            let pol = &f.polities[p as usize - 1];
            if pol.civ < 0 { continue; }
            *all[pol.civ as usize].entry(land.mass[i]).or_default() += 1;
            if f.year < COLONIAL_AGE { *early[pol.civ as usize].entry(land.mass[i]).or_default() += 1; }
        }
    }
    let top = |m: &HashMap<u32, u32>| m.iter().max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(a.0))).map(|e| *e.0);
    (0..frames.civs.len()).map(|c| top(&early[c]).or_else(|| top(&all[c])).unwrap_or(u32::MAX)).collect()
}

/// Overseas holdings from this year on are colonies (DJ: Taval, Emara's colonies).
pub const COLONIAL_AGE: i32 = 1300;

fn family_of_lang(chart: &Chart, fams: &config::FamiliesFile, id: &str) -> Option<usize> {
    let &i = chart.index.get(id)?;
    let root = &chart.langs[chart.langs[i].root].id;
    fams.families.iter().position(|f| &f.root == root)
}

impl<'a> World<'a> {
    pub fn new(land: &'a Land, frames: &'a Frames, faith: &'a [FaithMap], targets: &'a Targets, chart: &'a Chart) -> Result<World<'a>> {
        let fams = config::load_families()?;
        let styles = config::load_styles()?;
        let links = build_links(land);
        let cities = config::cities()?;
        // DJ's nations, located through their canon cities
        let mut nation_cells: HashMap<String, Vec<(usize, bool)>> = HashMap::new();
        for (_, nation, x, y, cap) in &cities {
            if !styles.by_nation.contains_key(nation) { continue; }
            // the nearest land cell
            let mut best = None;
            'r: for r in 0..4i64 {
                for dy in -r..=r {
                    for dx in -r..=r {
                        let (nx, ny) = ((*x as i64 + dx).rem_euclid(GW as i64) as usize, (*y as i64 + dy).clamp(0, GH as i64 - 1) as usize);
                        let li = land.of_grid[ny * GW + nx];
                        if li != u32::MAX { best = Some(li as usize); break 'r; }
                    }
                }
            }
            if let Some(li) = best { nation_cells.entry(nation.clone()).or_default().push((li, *cap)); }
        }
        // A nation is the country that holds its capital on the last (1765) map;
        // on DJ's maps a country keeps its exact colour through time, so the
        // nation's style applies to polities of that colour, in any year, and
        // never to whoever held the same land in another age.
        let last = frames.frames.last().unwrap();
        let mut nation_rgb: Vec<([u8; 3], Style, Option<(Style, u16)>)> = vec![];
        for (nation, cells) in &nation_cells {
            let e = &styles.by_nation[nation];
            let cap = cells.iter().find(|c| c.1).or(cells.first());
            let Some(&(li, _)) = cap else { continue };
            let p = last.polity[li];
            if p == 0 { continue; }
            let pol = &last.polities[p as usize - 1];
            if pol.kind != Kind::Civ { continue; }
            let south = e.south_style.as_ref().map(|s| (Style::parse(s), land.y[li]));
            nation_rgb.push((pol.rgb, Style::parse(&e.style), south));
        }
        let nation_style: Vec<HashMap<u16, (Style, Option<(Style, u16)>)>> = frames
            .frames
            .iter()
            .map(|f| {
                let mut m = HashMap::new();
                for (k, pol) in f.polities.iter().enumerate() {
                    if pol.kind != Kind::Civ { continue; }
                    if let Some((_, st, south)) = nation_rgb.iter().find(|n| n.0 == pol.rgb) { m.insert((k + 1) as u16, (*st, *south)); }
                }
                m
            })
            .collect();
        let civ_family: Vec<Option<usize>> = frames
            .civs
            .iter()
            .map(|c| c.lang.as_deref().and_then(|l| family_of_lang(chart, &fams, l)))
            .collect();
        let civ_home_mass = home_masses(land, frames);
        // farming spreads from the centres over the ground (travel cost), at kmPerYear
        let mut farm_arrival = vec![i32::MAX; land.n];
        {
            let mut best = vec![f32::INFINITY; land.n];
            let mut heap = std::collections::BinaryHeap::new();
            for c in &fams.centres.list {
                let g = land.of_grid[c.y * GW + c.x];
                if g == u32::MAX { continue; }
                let t = c.start as f32;
                if t < best[g as usize] { best[g as usize] = t; heap.push((std::cmp::Reverse(((t + 20000.0) * 10.0) as u64), g as usize)); }
            }
            while let Some((std::cmp::Reverse(k), i)) = heap.pop() {
                let t = k as f32 / 10.0 - 20000.0;
                if t > best[i] + 0.5 { continue; }
                for e in links.start[i] as usize..links.start[i + 1] as usize {
                    let j = links.to[e] as usize;
                    // a link's km of easy ground is 40 / w; sea crossings are slow
                    let km = 40.0 / links.w[e].max(1e-3);
                    // farming moves fast along rivers and through good soil,
                    // stalls at steppe, desert and the cold forest (Earth: it
                    // took millennia to cross the steppe's edge)
                    let mut hard = crate::prep::BIOME_FARM[land.biome[j] as usize];
                    if land.river[j] { hard = (hard * 0.5).min(1.0).max(0.5); }
                    let nt = t + km * hard / fams.centres.km_per_year;
                    if nt < best[j] { best[j] = nt; heap.push((std::cmp::Reverse(((nt + 20000.0) * 10.0) as u64), j)); }
                }
            }
            for i in 0..land.n { if best[i].is_finite() { farm_arrival[i] = best[i] as i32; } }
        }
        Ok(World { land, links, frames, faith, targets, chart, fams, styles, nation_style, civ_family, civ_home_mass, farm_arrival })
    }

    pub fn frame_at(&self, year: i32) -> Option<usize> {
        let fs = &self.frames.frames;
        match fs.binary_search_by_key(&year, |f| f.year) {
            Ok(k) => Some(k),
            Err(0) => None,
            Err(k) => Some(k - 1),
        }
    }
    pub fn faith_at(&self, year: i32) -> Option<&FaithMap> {
        self.faith.iter().rev().find(|m| m.year <= year).or(self.faith.first())
    }
}

// ---------------------------------------------------------------- state

#[derive(Clone)]
pub struct State {
    pub pop: Vec<f32>,
    pub st: Vec<[u16; K]>,
    pub sh: Vec<[f32; K]>,
    pub d: Vec<[f32; D]>,
    pub civ_since: Vec<i32>,
    /// years the place has spent under any state, all told (DJ, 18 Dec 2026:
    /// "how long has an area been under civilisation"). Long-civilised land
    /// levels its speech more and takes up a state's language more readily.
    pub civ_years: Vec<f32>,
    /// years under a settler (S) state (see development())
    pub settled_years: Vec<f32>,
    pub civ_now: Vec<i32>,
}

fn add_share(st: &mut [u16; K], sh: &mut [f32; K], s: u16, amount: f32) {
    // move `amount` of the cell toward stock s, taking it evenly from the others
    let amount = amount.clamp(0.0, 1.0);
    if let Some(k) = st.iter().position(|&x| x == s) {
        let free = 1.0 - sh[k];
        if free <= 0.0 { return; }
        let take = amount * free;
        for j in 0..K {
            if j != k && st[j] != NONE { sh[j] *= 1.0 - amount; }
        }
        sh[k] += take;
    } else {
        // replace the weakest
        let k = (0..K).min_by(|&a, &b| sh[a].partial_cmp(&sh[b]).unwrap()).unwrap();
        for j in 0..K {
            if j != k && st[j] != NONE { sh[j] *= 1.0 - amount; }
        }
        st[k] = s;
        sh[k] = amount;
    }
    normalise(st, sh);
}

fn normalise(st: &mut [u16; K], sh: &mut [f32; K]) {
    for k in 0..K {
        if sh[k] < 0.01 { st[k] = NONE; sh[k] = 0.0; }
    }
    let t: f32 = sh.iter().sum();
    if t > 0.0 { for v in sh.iter_mut() { *v /= t; } }
    // keep the main stock first
    let mut idx = [0usize, 1, 2];
    idx.sort_by(|&a, &b| sh[b].partial_cmp(&sh[a]).unwrap());
    let (s2, h2) = (*st, *sh);
    for k in 0..K { st[k] = s2[idx[k]]; sh[k] = h2[idx[k]]; }
}

pub fn family_colour(fams: &[String], targets: &Targets, f: usize) -> [u8; 3] {
    // the family's colour on DJ's family map (its first branch's swatch)
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(root().join("sim/sources/family-map-legend.json")).unwrap_or_default()).unwrap_or_default();
    let _ = targets;
    if let Some(m) = v["colours"].as_object() {
        for (c, fb) in crate::jsonord::sorted(m) {
            if fb[0].as_str() == Some(&fams[f]) { return crate::prep::parse_hex(c); }
        }
    }
    [200, 200, 200]
}

// ---------------------------------------------------------------- the run

pub fn run(w: &World, p: &Params) -> Result<Run> {
    let land = w.land;
    let n = land.n;
    let fam_names: Vec<String> = w.fams.families.iter().map(|f| f.family.clone()).collect();
    // stocks: the families first, then the foragers
    let mut stocks: Vec<Stock> = w.fams.families.iter().enumerate().map(|(k, f)| Stock {
        name: f.family.clone(),
        family: Some(k),
        born: f.start,
        mobility: f.mobility,
        sea: f.sea,
        rgb: family_colour(&fam_names, w.targets, k),
    }).collect();
    let nf = stocks.len();

    let mut s = State {
        pop: vec![0.0; n],
        st: vec![[NONE; K]; n],
        sh: vec![[0.0; K]; n],
        d: vec![[0.0; D]; n],
        civ_since: vec![START; n],
        civ_years: vec![0.0; n],
        settled_years: vec![0.0; n],
        civ_now: vec![-1; n],
    };

    // foragers: seeds weighted by how well the land feeds people, Voronoi by travel cost
    let f0 = w.frame_at(START).unwrap_or(0);
    let lived: Vec<bool> = (0..n).map(|i| {
        let pi = w.frames.frames[f0].polity[i];
        pi != 0 && w.frames.frames[f0].polities[pi as usize - 1].kind != Kind::Nobody
    }).collect();
    let mut seeds = vec![];
    let mut tries = 0u64;
    while seeds.len() < p.foragers && tries < 10_000_000 {
        tries += 1;
        let i = (hash(p.seed, P_FORAGER, tries, 0) % n as u64) as usize;
        if !lived[i] { continue; }
        if unif(hash(p.seed, P_FORAGER, tries, 1)) > land.fertility[i].max(0.05) { continue; }
        seeds.push(i);
    }
    let mut owner = vec![u32::MAX; n];
    let mut dist = vec![f32::INFINITY; n];
    let mut heap = std::collections::BinaryHeap::new();
    for (k, &i) in seeds.iter().enumerate() {
        dist[i] = 0.0;
        owner[i] = k as u32;
        heap.push((std::cmp::Reverse((0.0f32 * 1000.0) as u64), i));
    }
    while let Some((std::cmp::Reverse(dk), i)) = heap.pop() {
        let di = dk as f32 / 1000.0;
        if di > dist[i] + 1e-3 { continue; }
        for e in w.links.start[i] as usize..w.links.start[i + 1] as usize {
            let j = w.links.to[e] as usize;
            let nd = di + 1.0 / w.links.w[e].max(1e-3);
            if nd < dist[j] {
                dist[j] = nd;
                owner[j] = owner[i];
                heap.push((std::cmp::Reverse((nd * 1000.0) as u64), j));
            }
        }
    }
    for k in 0..seeds.len() {
        let h = hash(p.seed, P_COLOUR, k as u64, 0);
        let g = 120 + (h % 60) as u8;
        stocks.push(Stock {
            name: format!("forager-{k}"),
            family: None,
            born: START - 2000,
            mobility: 1.0,
            sea: 1.0,
            rgb: [g, (g as i32 - 10 + ((h >> 8) % 20) as i32) as u8, (g as i32 - 25 + ((h >> 16) % 30) as i32).clamp(0, 255) as u8],
        });
    }
    // DJ's languages outside his families (isolates, lost languages): each gets
    // a stock of its own, used by the steered run only where the run has no
    // older people there to carry it on
    let n_forager_end = stocks.len();
    let mut isolate_stock: HashMap<u32, u16> = HashMap::new();
    for tgt in [&w.targets.ayuma1565, &w.targets.commoners1765] {
        for &t in tgt.iter() {
            if t == u32::MAX || isolate_stock.contains_key(&t) { continue; }
            if family_of_lang(w.chart, &w.fams, &w.chart.langs[t as usize].id).is_some() { continue; }
            let h = hash(p.seed, P_COLOUR, 1_000_000 + t as u64, 0);
            let g = 140 + (h % 50) as u8;
            isolate_stock.insert(t, stocks.len() as u16);
            stocks.push(Stock { name: w.chart.langs[t as usize].name.clone(), family: None, born: 1300, mobility: 1.0, sea: 1.0, rgb: [g, g - 15, g - 30] });
        }
    }
    for i in 0..n {
        if !lived[i] || owner[i] == u32::MAX { continue; }
        s.st[i][0] = (nf + owner[i] as usize) as u16;
        s.sh[i][0] = 1.0;
        s.pop[i] = land.km2[i] * land.fertility[i] * 0.03;
        for k in 0..D { s.d[i][k] = gauss(p.seed, P_DRIFT, 0, (i * D + k) as u64) * 0.05; }
    }

    let mut snapshots = vec![];
    let mut contact = vec![];
    let mut nb_d: Vec<[f32; D]> = vec![[0.0; D]; nf.max(stocks.len())];
    let mut stock_mean: Vec<([f32; D], f32)>;
    let mut capital: HashMap<u16, usize> = HashMap::new();
    let mut seeded = vec![false; nf];
    let mut steer_state: Option<Steer> = None;
    let mut measures = Measures::new(w);
    // the family pull's target per place (steered run only; see family_pull_at)
    let tfam: Vec<u16> = if p.steer && p.family_pull > 0.0 { measures.tfam.clone() } else { vec![NONE; n] };

    let mut year = START;
    let mut step_no: u64 = 0;
    while year <= END {
        step_no += 1;
        let fi = w.frame_at(year);
        let frame = fi.map(|k| &w.frames.frames[k]);
        let faith = w.faith_at(year);

        // --- families appear at their homelands
        for (k, f) in w.fams.families.iter().enumerate() {
            if seeded[k] || year < f.start { continue; }
            seeded[k] = true;
            // where its civilisation first appears, if it names one (Arten), else DJ's mark
            let (mut hx, mut hy) = (f.x as i64, f.y as i64);
            if let Some(cn) = &f.civ {
                'found: for fr in &w.frames.frames {
                    for pol in &fr.polities {
                        if pol.civ >= 0 && &w.frames.civs[pol.civ as usize].name == cn {
                            hx = pol.cx.round() as i64;
                            hy = pol.cy.round() as i64;
                            break 'found;
                        }
                    }
                }
            }
            let home_mass = {
                let g = land.of_grid[hy as usize * GW + hx as usize];
                if g == u32::MAX { land.mass[land.of_grid[f.y * GW + f.x] as usize] } else { land.mass[g as usize] }
            };
            for i in 0..n {
                let (dx, dy) = ((land.x[i] as i64 - hx).abs(), (land.y[i] as i64 - hy).abs());
                if dx * dx + dy * dy <= 9 && land.mass[i] == home_mass {
                    add_share(&mut s.st[i], &mut s.sh[i], k as u16, 0.9);
                    s.pop[i] = s.pop[i].max(land.km2[i] * land.fertility[i] * 0.3);
                    for q in 0..D { s.d[i][q] = gauss(p.seed, P_DRIFT, 7, (k * D + q) as u64) * 0.05; }
                }
            }
        }

        // --- scripted migrations
        for ev in &w.fams.events {
            if year < ev.year || year >= ev.year + ev.years { continue; }
            let Some(fk) = fam_names.iter().position(|f| f == &ev.family) else { continue };
            let per_step = 1.0 - (1.0 - ev.share).powf(STEP as f32 / ev.years as f32);
            for i in 0..n {
                let inside = match ev.area.as_str() {
                    // a box on the grid (not DJ's 1565 drawing, which is a test map)
                    "box" => {
                        let (x, y) = (land.x[i] as usize, land.y[i] as usize);
                        ev.x_min.map(|v| x >= v).unwrap_or(true) && ev.x_max.map(|v| x <= v).unwrap_or(true)
                            && ev.y_min.map(|v| y >= v).unwrap_or(true) && ev.y_max.map(|v| y <= v).unwrap_or(true)
                    }
                    _ => false,
                };
                if inside {
                    let old = s.st[i][0];
                    add_share(&mut s.st[i], &mut s.sh[i], fk as u16, per_step);
                    if old != NONE && old != fk as u16 && s.st[i][0] == fk as u16 {
                        contact.push(ContactRec { year, x: land.x[i], y: land.y[i], from: old, to: fk as u16, kind: 0, weight: s.pop[i] });
                    }
                }
            }
        }

        // --- per polity: its ruler's stock, style and capital
        // ruler stock: the family of the civ's chart language, else the main
        // stock at the civ's first capital
        let mut pol_ruler: Vec<u16> = vec![];
        let mut pol_style: Vec<Style> = vec![];
        let mut pol_south: Vec<Option<(Style, u16)>> = vec![];
        if let (Some(f), Some(fk)) = (frame, fi) {
            pol_ruler = vec![NONE; f.polities.len() + 1];
            pol_style = vec![Style::Default; f.polities.len() + 1];
            pol_south = vec![None; f.polities.len() + 1];
            // capitals: the most populous cell of each polity
            let mut best: Vec<(f32, usize)> = vec![(-1.0, 0); f.polities.len() + 1];
            for i in 0..n {
                let pi = f.polity[i] as usize;
                if pi != 0 && s.pop[i] > best[pi].0 { best[pi] = (s.pop[i], i); }
            }
            for (k, pol) in f.polities.iter().enumerate() {
                let pi = k + 1;
                if pol.kind != Kind::Civ { continue; }
                let cap = best[pi].1;
                capital.insert(pi as u16, cap);
                let civ = pol.civ;
                let fam = if civ >= 0 { w.civ_family[civ as usize] } else { None };
                pol_ruler[pi] = match fam {
                    Some(fk) if seeded[fk] => fk as u16,
                    _ => s.st[cap][0],
                };
                let legend_style = if civ >= 0 {
                    w.styles.by_legend.get(&w.frames.civs[civ as usize].name).map(|e| Style::parse(&e.style))
                } else { None };
                let (st, south) = match w.nation_style[fk].get(&(pi as u16)) {
                    Some((st, south)) => (Some(*st), *south),
                    None => (None, None),
                };
                let mut style = st.or(legend_style).unwrap_or(Style::Default);
                // a holding overseas from the civ's homeland, in the age of sail:
                // colonists (DJ: Taval outside its homeland, Emara's colonies), unless
                // DJ gave that very country a style
                if st.is_none() && civ >= 0 && year >= 1350 && land.mass[cap] != w.civ_home_mass[civ as usize] {
                    style = Style::S;
                }
                pol_style[pi] = style;
                pol_south[pi] = south;
            }
        }

        // --- population
        let farming_t = ((year - START) as f32 / (END - START) as f32).clamp(0.0, 1.0);
        let dens_farm = 0.4 + 25.0 * farming_t * farming_t;
        {
            let st = &s.st;
            let sh = &s.sh;
            s.pop.par_iter_mut().enumerate().for_each(|(i, pop)| {
                let (kind, civ) = match frame {
                    Some(f) => {
                        let pi = f.polity[i];
                        if pi == 0 { (Kind::Sapiens, false) } else {
                            let pol = &f.polities[pi as usize - 1];
                            (pol.kind, pol.kind == Kind::Civ)
                        }
                    }
                    None => (Kind::Sapiens, false),
                };
                if kind == Kind::Nobody { *pop = 0.0; return; }
                let mut farm = 0.0;
                for k in 0..K {
                    if st[i][k] != NONE && (st[i][k] as usize) < nf { farm += sh[i][k]; }
                }
                let _ = farm;
                // farming only where it has arrived from DJ's centres (fully 500 years on)
                let level = ((year - w.farm_arrival[i]) as f32 / 500.0).clamp(0.0, 1.0);
                let dens = 0.03 + farm * level * dens_farm * if civ { 1.5 } else { 1.0 };
                let cap = land.km2[i] * land.fertility[i] * dens;
                if *pop < cap * 0.02 { *pop = cap * 0.02; }
                *pop += 0.01 * STEP as f32 * *pop * (1.0 - *pop / cap.max(1e-3));
                *pop = pop.max(0.0);
            });
        }

        // --- speech spreads between neighbours
        let mob: Vec<f32> = stocks.iter().map(|st| {
            if st.family.is_some() {
                1.0 + (st.mobility - 1.0 + 0.6) * (-((year - st.born).max(0) as f32) / p.mobility_fade).exp()
            } else { 1.0 }
        }).collect();
        // the family pull this step, per family (0 outside the steered run)
        let pk: Vec<f32> = (0..nf).map(|k| family_pull_at(w, p, k, year)).collect();
        // refuges, once fixed in 1550, are never pulled
        let no_refuge: Vec<bool> = vec![];
        let refuge: &Vec<bool> = steer_state.as_ref().map(|x| &x.refuge).unwrap_or(&no_refuge);
        let (new_st, new_sh): (Vec<[u16; K]>, Vec<[f32; K]>) = (0..n).into_par_iter().map(|i| {
            if s.pop[i] <= 0.0 { return ([NONE; K], [0.0; K]); }
            // a place whose family in the end is F: F's push into it counts
            // more, and others' push counts less the more of it F already holds
            let tf = tfam[i];
            let (boost, guard) = if tf != NONE && pk[tf as usize] > 0.0 && !refuge.get(i).copied().unwrap_or(false) {
                let mut b = pk[tf as usize] * p.family_pull_spread;
                if land.band[i] >= p.refuge_band { b *= p.family_pull_rough; }
                let held = s.st[i].iter().position(|&x| x == tf).map(|k| s.sh[i][k]).unwrap_or(0.0);
                // an older people on refuge ground (see Steer::refuge) is left
                // to the run's own spread: the Basques of the world stay possible
                if refuge_ground(w, &s, i, nf, p) { (1.0, 1.0) } else { (1.0 + b, 1.0 / (1.0 + b * held)) }
            } else { (1.0, 1.0) };
            let mut acc: [(u16, f32); 12] = [(NONE, 0.0); 12];
            let mut na = 0;
            let mut total = 0.0;
            for e in w.links.start[i] as usize..w.links.start[i + 1] as usize {
                let j = w.links.to[e] as usize;
                let pj = s.pop[j];
                if pj <= 0.0 { continue; }
                for k in 0..K {
                    let sj = s.st[j][k];
                    if sj == NONE { continue; }
                    let stk = &stocks[sj as usize];
                    let mut v = w.links.w[e] * pj * s.sh[j][k] * mob[sj as usize];
                    if w.links.sea[e] { v *= stk.sea; }
                    // farming families gain little on poor land
                    if stk.family.is_some() && land.fertility[i] < 0.2 { v *= 0.6; }
                    if tf != NONE { v *= if sj == tf { boost } else { guard }; }
                    total += v;
                    if let Some(a) = acc[..na].iter_mut().find(|a| a.0 == sj) { a.1 += v } else if na < 12 { acc[na] = (sj, v); na += 1; }
                }
            }
            let mut st = s.st[i];
            let mut sh = s.sh[i];
            if total <= 0.0 { return (st, sh); }
            let a = p.spread * total / (total + p.inertia * s.pop[i]);
            for k in 0..K { sh[k] *= 1.0 - a; }
            // the strongest few incoming stocks
            acc[..na].sort_by(|x, y| y.1.partial_cmp(&x.1).unwrap());
            for &(sj, v) in acc[..na.min(4)].iter() {
                let add = a * v / total;
                if let Some(k) = st.iter().position(|&x| x == sj) { sh[k] += add; } else {
                    let k = (0..K).min_by(|&x, &y| sh[x].partial_cmp(&sh[y]).unwrap()).unwrap();
                    if sh[k] < add { st[k] = sj; sh[k] = add; }
                }
            }
            normalise(&mut st, &mut sh);
            (st, sh)
        }).unzip();

        // --- farmers outgrow foragers where the land can be farmed (the growth
        // term that makes farming spread as a wave, not just diffuse)
        let mut new_st = new_st;
        let mut new_sh = new_sh;
        new_st.par_iter_mut().zip(new_sh.par_iter_mut()).enumerate().for_each(|(i, (st, sh))| {
            if land.fertility[i] < 0.12 || year < w.farm_arrival[i] { return; }
            let mut any = false;
            for k in 0..K {
                if st[k] != NONE && (st[k] as usize) < nf { sh[k] *= 1.0 + p.farm_growth * STEP as f32 * land.fertility[i]; any = true; }
            }
            if any { normalise(st, sh); }
        });

        // --- rulers shift their subjects' speech
        let ruler_faith: HashMap<u16, u8> = if let (Some(_), Some(fm)) = (frame, faith) {
            capital.iter().map(|(&pi, &c)| (pi, fm.faith[c])).collect()
        } else { HashMap::new() };
        let mut ruler_now = vec![NONE; n];
        let mut known = vec![false; n];
        if let Some(f) = frame {
            for i in 0..n {
                let pi = f.polity[i] as usize;
                if pi == 0 { continue; }
                let pol = &f.polities[pi - 1];
                if pol.kind != Kind::Civ {
                    // grey land is unknown to Andah's historians, not empty or
                    // backward (DJ): an Advanced Culture counts half
                    if pol.kind == Kind::Advanced { s.civ_years[i] += STEP as f32 * 0.5; }
                    s.civ_now[i] = -1; continue;
                }
                known[i] = true;
                // land empty when a state first took it (Gaeiya before 1500) is
                // settled land: whoever fills it brings their language whole
                if s.civ_years[i] == 0.0 && s.pop[i] < 100.0 { s.settled_years[i] = 1.0; }
                // a colony (a state ruling far from its home landmass) counts as
                // developed too (DJ: colonised regions uniform, diversity mainly
                // in uncolonised ones)
                if s.settled_years[i] == 0.0 && pol.civ >= 0 && land.mass[i] != w.civ_home_mass[pol.civ as usize] { s.settled_years[i] = 1.0; }
                // once settled, a place keeps counting while any state rules it
                if s.settled_years[i] > 0.0 { s.settled_years[i] += STEP as f32; }
                s.civ_years[i] += STEP as f32;
                if s.civ_now[i] != pol.civ { s.civ_now[i] = pol.civ; s.civ_since[i] = year; }
                let r = pol_ruler[pi];
                if r == NONE || s.pop[i] <= 0.0 { continue; }
                ruler_now[i] = r;
                let mut style = pol_style[pi];
                if let Some((south, row)) = pol_south[pi] { if land.y[i] > row { style = south; } }
                let ruled = (year - s.civ_since[i]) as f32;
                if style == Style::S && s.settled_years[i] == 0.0 { s.settled_years[i] = 1.0; }
                let rate = match style {
                    Style::L => p.shift_l * (ruled / 150.0).min(1.0),
                    Style::M => p.shift_m,
                    Style::S => p.shift_s,
                    Style::T => if land.coast[i] { p.shift_t } else { p.shift_t * 0.1 },
                    Style::Default => p.shift_default * (ruled / 200.0).min(1.0),
                };
                let mut rate = rate * (0.5 + land.fertility[i]) * (0.7 + 0.6 * maturity(s.civ_years[i], p));
                if let (Some(fm), Some(&rf)) = (faith, ruler_faith.get(&(pi as u16))) {
                    if rf != 0 && fm.faith[i] == rf { rate *= 1.5 } else if rf != 0 && fm.faith[i] != 0 { rate *= 0.6 }
                }
                let amount = 1.0 - (1.0 - rate.min(0.5)).powi(STEP);
                let old = new_st[i][0];
                add_share(&mut new_st[i], &mut new_sh[i], r, amount);
                if old != NONE && old != r && new_st[i][0] == r {
                    contact.push(ContactRec { year, x: land.x[i], y: land.y[i], from: old, to: r, kind: 0, weight: s.pop[i] });
                }
            }
        }

        // --- the family pull (steered run): inside a place where its 1765
        // family F is already spoken, a slow shift toward F. Never at a
        // distance: F must first get there by spreading. Weaker under a state
        // of another family (the rulers' own shift above is left as it is) and
        // on rough ground (residual zones keep their older peoples)
        if pk.iter().any(|&v| v > 0.0) {
            for i in 0..n {
                let tf = tfam[i];
                if tf == NONE || s.pop[i] <= 0.0 { continue; }
                let b = pk[tf as usize];
                if b <= 0.0 || !new_st[i].contains(&tf) || (new_st[i][0] == tf && new_sh[i][0] >= 0.999) { continue; }
                if new_st[i][0] != tf && refuge_ground(w, &s, i, nf, p) { continue; }
                if refuge.get(i).copied().unwrap_or(false) { continue; }
                let mut rate = p.family_pull_shift * b;
                if ruler_now[i] != NONE && ruler_now[i] != tf { rate *= p.family_pull_ruled; }
                if land.band[i] >= p.refuge_band { rate *= p.family_pull_rough; }
                let amount = 1.0 - (1.0 - rate.min(0.5)).powi(STEP);
                let old = new_st[i][0];
                add_share(&mut new_st[i], &mut new_sh[i], tf, amount);
                if old != NONE && old != tf && new_st[i][0] == tf {
                    contact.push(ContactRec { year, x: land.x[i], y: land.y[i], from: old, to: tf, kind: 0, weight: s.pop[i] });
                }
            }
        }

        // --- dialects: a cell whose main stock changed takes its neighbours' dialect
        stock_mean = vec![([0.0; D], 0.0); stocks.len()];
        for i in 0..n {
            let m = s.st[i][0];
            if m == NONE { continue; }
            let e = &mut stock_mean[m as usize];
            for k in 0..D { e.0[k] += s.d[i][k] * s.pop[i]; }
            e.1 += s.pop[i];
        }
        for e in stock_mean.iter_mut() { if e.1 > 0.0 { for k in 0..D { e.0[k] /= e.1; } } }
        let _ = &mut nb_d;
        let caps: HashMap<u16, usize> = capital.clone();
        let new_d: Vec<[f32; D]> = (0..n).into_par_iter().map(|i| {
            let m = new_st[i][0];
            if m == NONE { return [0.0; D]; }
            let mut d = s.d[i];
            if s.st[i][0] != m {
                // arrived from the neighbours who speak it
                let mut acc = [0.0f32; D];
                let mut wt = 0.0;
                for e in w.links.start[i] as usize..w.links.start[i + 1] as usize {
                    let j = w.links.to[e] as usize;
                    if s.st[j][0] == m {
                        let v = w.links.w[e] * s.pop[j];
                        for k in 0..D { acc[k] += s.d[j][k] * v; }
                        wt += v;
                    }
                }
                d = if wt > 0.0 { acc.map(|a| a / wt) } else { stock_mean[m as usize].0 };
                return d;
            }
            // level with neighbours of the same stock. Across a state border
            // speech levels less, and from modern_from far less: schools and
            // standards make a chain break at the border, as the Dutch-German
            // chain did in the 19th and 20th centuries
            let modern_k = ((year - p.modern_from) as f32 / (END - p.modern_from) as f32).clamp(0.0, 1.0);
            let cross_border = 0.6 - 0.45 * modern_k;
            let pi = frame.map(|f| f.polity[i]).unwrap_or(0);
            let mut delta = [0.0f32; D];
            let mut wsum = 0.0;
            for e in w.links.start[i] as usize..w.links.start[i + 1] as usize {
                let j = w.links.to[e] as usize;
                if s.st[j][0] != m { continue; }
                let mut v = w.links.w[e];
                if let Some(f) = frame {
                    let pj = f.polity[j];
                    if pi != 0 && pj == pi && f.polities[pi as usize - 1].kind == Kind::Civ { v *= 2.0 } else if pi != pj { v *= cross_border }
                }
                for k in 0..D { delta[k] += v * (s.d[j][k] - d[k]); }
                wsum += v;
            }
            let mat = maturity(s.civ_years[i], p);
            // thinly peopled land (desert, steppe, tundra, the cold forest)
            // keeps wide networks: bands range far and marry far, so one
            // language covers a huge area (Earth: the Western Desert language,
            // Inuit, Evenki); rich farmland breaks into many
            let sparse = (0.4 / land.fertility[i].max(0.01)).clamp(1.0, 6.0);
            let lv = (p.level * (1.0 + mat) * sparse * wsum).min(0.8) / wsum.max(1e-6);
            for k in 0..D { d[k] += lv * delta[k]; }
            // pull toward the capital of an L or M state
            if let Some(f) = frame {
                if pi != 0 && (pi as usize) < pol_style.len() {
                    let mut pull = match pol_style[pi as usize] { Style::L | Style::S => p.capital_pull_l, Style::M | Style::Default => p.capital_pull_m, Style::T => 0.0 };
                    // the modern state: one national language everyone learns
                    // (DJ, 18 Dec 2026: 1765 should look like Earth around 2015)
                    if year > p.modern_from {
                        let k = ((year - p.modern_from) as f32 / (END - p.modern_from) as f32).clamp(0.0, 1.0);
                        // a land long under states takes the national language
                        // fully; one only lately ruled keeps more of its own
                        pull = pull.max(p.modern_pull * k * (0.5 + 0.5 * mat));
                    }
                    pull *= 0.7 + 0.3 * mat;
                    if let Some(&c) = caps.get(&pi) {
                        if s.st[c][0] == m && pull > 0.0 && f.polities[pi as usize - 1].kind == Kind::Civ {
                            for k in 0..D { d[k] += pull * (s.d[c][k] - d[k]); }
                        }
                    }
                }
            }
            // drift: mostly innovations that start in one area and spread (a block
            // of cells moves together), a little that is each place's own
            // (smooth noise: values on a coarse lattice, blended between corners)
            // The grain of that block depends on the place (Earth: Nichols'
            // spread and residual zones). Rich farmland and mountains break
            // into small blocks (New Guinea, the Caucasus, West Africa); thin
            // land (steppe, desert, tundra, the cold forest) moves in huge ones
            // (Pama-Nyungan, Inuit, Turkic).
            let lattice = |bsz: f32, purpose: u64, k: usize| -> f32 {
                let (fx, fy) = (land.x[i] as f32 / bsz, land.y[i] as f32 / bsz);
                let (bx, by) = (fx.floor() as u64, fy.floor() as u64);
                let (tx, ty) = (fx - fx.floor(), fy - fy.floor());
                let (sx, sy) = (tx * tx * (3.0 - 2.0 * tx), ty * ty * (3.0 - 2.0 * ty));
                let g = |ax: u64, ay: u64| gauss(p.seed, purpose, step_no, ((ay * 1000 + ax) * D as u64) + k as u64);
                let top = g(bx, by) * (1.0 - sx) + g(bx + 1, by) * sx;
                let bot = g(bx, by + 1) * (1.0 - sx) + g(bx + 1, by + 1) * sx;
                (top * (1.0 - sy) + bot * sy) * 1.4
            };
            let fine_w = if land.band[i] >= 5 { 1.0 } else { (land.fertility[i] / 0.6).clamp(0.0, 1.0) };
            for k in 0..D {
                let smooth = fine_w * lattice(5.0, P_DRIFT + 100, k) + (1.0 - fine_w) * lattice(20.0, P_DRIFT + 200, k);
                d[k] += p.drift * (0.85 * smooth + 0.3 * gauss(p.seed, P_DRIFT, step_no, (i * D + k) as u64));
            }
            d
        }).collect();

        s.st = new_st;
        s.sh = new_sh;
        s.d = new_d;

        // --- steering (the steered run only): DJ's maps where he drew them
        if p.steer {
            steer(w, &mut s, year, p, &mut steer_state, p.radius, nf, n_forager_end, &isolate_stock);
        }

        measures.step(w, &s, year, &stocks);

        if (year - START) % 100 == 0 || year == END || year == 1560 {
            let mut main = vec![NONE; n];
            let mut ms = vec![0.0; n];
            let mut sec = vec![NONE; n];
            let mut ss = vec![0.0; n];
            for i in 0..n {
                main[i] = s.st[i][0];
                ms[i] = s.sh[i][0];
                sec[i] = s.st[i][1];
                ss[i] = s.sh[i][1];
                // a lasting minority under another main speech: neighbour contact
                if sec[i] != NONE && ss[i] > 0.15 && main[i] != NONE {
                    contact.push(ContactRec { year, x: land.x[i], y: land.y[i], from: sec[i], to: main[i], kind: 2, weight: s.pop[i] * ss[i] });
                }
                if ruler_now[i] != NONE && main[i] != NONE && ruler_now[i] != main[i] {
                    contact.push(ContactRec { year, x: land.x[i], y: land.y[i], from: ruler_now[i], to: main[i], kind: 1, weight: s.pop[i] });
                }
            }
            snapshots.push(Snapshot { year, pop: s.pop.clone(), main, main_share: ms, second: sec, second_share: ss, d: s.d.clone(), ruler: ruler_now, known, civ_years: s.civ_years.clone(), settled_years: s.settled_years.clone() });
            if (year - START) % 1000 == 0 { eprintln!("  {year}"); }
        }
        if year == END { break; }
        year = (year + STEP).min(END);
    }
    for l in &measures.lines { eprintln!("  {l}"); }
    Ok(Run { params: p.clone(), stocks, families: fam_names, snapshots, contact })
}

/// The steered run. DJ drew three maps the run must end up matching:
///   - Ayuma in 1565, language by language ("all of that needs to be the exact same");
///   - the whole world in 1765, language by language (his commoners map);
///   - the families in 1765 (his family map), where the commoners map is silent.
/// From STEER_AYUMA (and STEER_WORLD) on, each place is pulled toward the
/// family of the language DJ drew there, and its dialect toward an anchor
/// for that language: anchors start at the dialects the run already has there
/// and are pushed apart until neighbouring languages are clearly distinct.
/// So the languages and borders of his maps appear, while everything before,
/// and every date, still comes out of the run.
pub const STEER_AYUMA: (i32, i32) = (1300, 1565);
pub const STEER_WORLD: (i32, i32) = (1550, 1765);

pub struct Steer {
    /// per target (0 = Ayuma 1565, 1 = world 1765): chart language -> anchor dialect
    pub anchors: [HashMap<u32, [f32; D]>; 2],
    /// per target: chart language outside the families -> the stock carrying it
    pub iso: [HashMap<u32, u16>; 2],
    /// places where an older people outside DJ's families survives into 1765
    /// inside his families' land, as Basque does in Spain (DJ, 19 Dec 2026:
    /// "add more"): fixed when the world steering starts, never steered after
    pub refuge: Vec<bool>,
}

/// People per km2 an empty cell still counts for when a chart language is
/// placed (the anchors below, and export::matches): DJ painted some languages
/// over vast, nearly empty colonial land as well as their homeland (Emaran:
/// 7.7 M of its 8.3 M km2 on his 1765 map hold 30,000 of its 10 M people).
/// Counted by area, the empty land decided which line was the language and
/// where its speech sat; counted by people, the homeland does.
pub const MATCH_FLOOR: f64 = 0.05;

fn make_anchors(w: &World, s: &State, target: &[u32], radius: f32) -> HashMap<u32, [f32; D]> {
    let land = w.land;
    // each anchor starts at the speech of the people DJ drew the language over
    // (weighted by people, see MATCH_FLOOR), not of its land
    let mut acc: HashMap<u32, ([f32; D], f32)> = HashMap::new();
    for i in 0..land.n {
        let t = target[i];
        if t == u32::MAX || s.st[i][0] == NONE { continue; }
        let wt = s.pop[i].max(0.0) + MATCH_FLOOR as f32 * land.km2[i];
        let e = acc.entry(t).or_insert(([0.0; D], 0.0));
        for k in 0..D { e.0[k] += s.d[i][k] * wt; }
        e.1 += wt;
    }
    let mut a: HashMap<u32, [f32; D]> = acc.into_iter().map(|(t, (m, c))| (t, m.map(|v| v / c.max(1e-6)))).collect();
    // neighbouring target languages
    // a BTreeSet: the pushes below run in a fixed order, so the same seed
    // gives the same anchors
    let mut nbr: std::collections::BTreeSet<(u32, u32)> = Default::default();
    for i in 0..land.n {
        let t = target[i];
        if t == u32::MAX { continue; }
        for e in w.links.start[i] as usize..w.links.start[i + 1] as usize {
            let u = target[w.links.to[e] as usize];
            if u != u32::MAX && u != t { nbr.insert((t.min(u), t.max(u))); }
        }
    }
    // push neighbours apart until each pair is 3.5 radii apart (a language splits at 1.3 radii from its middle)
    let want = radius * 3.5;
    for it in 0..200 {
        let mut moved = false;
        for &(x, y) in &nbr {
            let (ax, ay) = (a[&x], a[&y]);
            let mut dv = [0.0; D];
            let mut dd = 0.0;
            for k in 0..D { dv[k] = ay[k] - ax[k]; dd += dv[k] * dv[k]; }
            let dd = dd.sqrt();
            if dd >= want { continue; }
            moved = true;
            let dir: [f32; D] = if dd < 1e-6 {
                let mut r = [0.0; D];
                for k in 0..D { r[k] = gauss(x as u64 * 31 + y as u64, 99, it, k as u64); }
                r
            } else { dv.map(|v| v / dd) };
            let push = (want - dd) * 0.5;
            let (mut nx, mut ny) = (ax, ay);
            for k in 0..D { nx[k] -= dir[k] * push; ny[k] += dir[k] * push; }
            a.insert(x, nx);
            a.insert(y, ny);
        }
        if !moved { break; }
    }
    a
}

fn steer(w: &World, s: &mut State, year: i32, p: &Params, steer_state: &mut Option<Steer>, radius: f32, nf: usize, forager_end: usize, isolate_stock: &HashMap<u32, u16>) {
    let fams = &w.fams.families;
    let init = |target: &[u32], s: &State| -> HashMap<u32, u16> {
        // a language outside the families keeps the older people already
        // spoken where DJ drew it, if any; else its own stock
        let mut votes: HashMap<u32, HashMap<u16, f32>> = HashMap::new();
        for i in 0..w.land.n {
            let t = target[i];
            if t == u32::MAX || !isolate_stock.contains_key(&t) { continue; }
            for k in 0..K {
                let st = s.st[i][k];
                if st != NONE && (st as usize) >= nf && (st as usize) < forager_end { *votes.entry(t).or_default().entry(st).or_default() += s.sh[i][k]; }
            }
        }
        isolate_stock.iter().map(|(&t, &own)| {
            let v = votes.get(&t).and_then(|m| m.iter().max_by(|a, b| a.1.partial_cmp(b.1).unwrap()).map(|(&st, &w)| (st, w)));
            (t, match v { Some((st, wt)) if wt > 2.0 => st, _ => own })
        }).collect()
    };
    if steer_state.is_none() && year >= STEER_AYUMA.0 {
        let iso = init(&w.targets.ayuma1565, s);
        *steer_state = Some(Steer { anchors: [make_anchors(w, s, &w.targets.ayuma1565, radius), HashMap::new()], iso: [iso, HashMap::new()], refuge: vec![] });
    }
    let Some(st) = steer_state.as_mut() else { return };
    if year >= STEER_WORLD.0 && st.anchors[1].is_empty() {
        st.anchors[1] = make_anchors(w, s, &w.targets.commoners1765, radius);
        st.iso[1] = init(&w.targets.commoners1765, s);
        // refuges: an older people still holding a place in 1550, where the
        // ground is rough (mountains, as Basque, Caucasus) or states came late
        // (as New Guinea, the Amazon). Never in Ayuma, which DJ drew exactly.
        st.refuge = (0..w.land.n).map(|i| {
            let m = s.st[i][0];
            s.pop[i] > 0.0 && m != NONE && (m as usize) >= nf && s.sh[i][0] >= p.refuge_share
                && w.targets.ayuma1565[i] == u32::MAX
                && (w.land.band[i] >= p.refuge_band || development(s.civ_years[i], s.settled_years[i], p) < p.refuge_dev)
        }).collect();
        let (mut km, mut peoples) = (0.0f64, std::collections::BTreeSet::new());
        for i in 0..w.land.n { if st.refuge[i] { km += w.land.km2[i] as f64; peoples.insert(s.st[i][0]); } }
        eprintln!("  refuges in 1550: {:.2} M km2, {} older peoples", km / 1e6, peoples.len());
    }
    let fam_of_family_map: Vec<Option<usize>> = w.targets.fam_names.iter().map(|(f, _)| fams.iter().position(|x| &x.family == f)).collect();
    for (ti, (from, to), target) in [(0usize, STEER_AYUMA, &w.targets.ayuma1565), (1, STEER_WORLD, &w.targets.commoners1765)] {
        if year < from || (ti == 0 && year > to + 50) { continue; }
        if ti == 1 && st.anchors[1].is_empty() { continue; }
        // stronger as the target year nears
        let k = ((year - from) as f32 / (to - from).max(1) as f32).clamp(0.0, 1.0);
        let rate = p.steer_rate * (0.2 + 4.0 * k * k);
        let amount = 1.0 - (1.0 - rate.min(0.5)).powi(STEP);
        // DJ: Ayuma in 1565 "needs to be the exact same": at the last step before
        // it, each place is set to his language outright
        let exact = ti == 0 && year == 1560;
        for i in 0..w.land.n {
            if s.pop[i] <= 0.0 { continue; }
            if ti == 1 && st.refuge.get(i).copied().unwrap_or(false) { continue; }
            let t = target[i];
            // the stock: the family of the language DJ drew here, or that
            // language's own (outside the families); else the family map's
            let stock: Option<u16> = if t != u32::MAX {
                match family_of_lang(w.chart, &w.fams, &w.chart.langs[t as usize].id) {
                    Some(fk) => Some(fk as u16),
                    None => st.iso[ti].get(&t).copied(),
                }
            } else if ti == 1 {
                let f = w.targets.family1765[i];
                if f == u16::MAX { None } else { fam_of_family_map[f as usize].map(|x| x as u16) }
            } else { None };
            if exact {
                if let Some(sk) = stock { s.st[i] = [sk, NONE, NONE]; s.sh[i] = [1.0, 0.0, 0.0]; }
                if let Some(a) = st.anchors[0].get(&t) { s.d[i] = *a; }
                continue;
            }
            if let Some(sk) = stock { add_share(&mut s.st[i], &mut s.sh[i], sk, amount); }
            if t != u32::MAX {
                if let Some(a) = st.anchors[ti].get(&t) {
                    // outside Ayuma the dialect pull is gentler: DJ's 1765 map is
                    // "missing a lot of very minor languages", so his languages may
                    // keep smaller ones inside them
                    // DJ: developed and colonised places close to his map (one
                    // language per state); minor languages survive mainly where no
                    // state rules
                    // DJ: the more developed, the more uniform. Land long under
                    // states is held to DJ's language exactly; land only lately
                    // ruled (or never) keeps more of its own languages inside
                    // his, as Nigeria or New Guinea do beside Europe
                    let mat = development(s.civ_years[i], s.settled_years[i], p);
                    let pull = if ti == 1 { amount * (p.world_dialect_pull + (1.0 - p.world_dialect_pull) * mat) } else { amount };
                    for q in 0..D { s.d[i][q] += pull * (a[q] - s.d[i][q]); }
                }
            }
        }
    }
}

/// 0 for land never under a state, 1 once it has spent civ_mature_years under
/// states (any states, all told)
pub fn maturity(civ_years: f32, p: &Params) -> f32 { (civ_years / p.civ_mature_years).min(1.0) }

/// How developed a place counts as, 0 to 1, for how uniform its modern speech
/// is: long under states, or settled by a settler state (200 years settles it)
pub fn development(civ_years: f32, settled_years: f32, p: &Params) -> f32 {
    maturity(civ_years, p).max((settled_years / 200.0).min(1.0))
}

fn d_refuge_share() -> f32 { 0.8 }
/// Height band from which older peoples are protected. 4 is where the refuge map's highland starts
/// (refuges.rs HIGHLAND); it was 6 until 21 Dec 2026, which left about 84% of highland unprotected.
/// DJ, 21 Dec 2026: more old mountain languages, even if the 1765 match drops a little. Earth:
/// Nichols' residual zones (Linguistic Diversity in Space and Time, 1992), as the Caucasus.
fn d_refuge_band() -> u8 { 4 }
fn d_refuge_dev() -> f32 { 0.2 }
fn d_family_pull() -> f32 { 1.0 }
fn d_family_pull_from() -> i32 { -2000 }
fn d_family_pull_spread() -> f32 { 1.0 }
fn d_family_pull_shift() -> f32 { 0.003 }
fn d_family_pull_ruled() -> f32 { 0.3 }
fn d_family_pull_rough() -> f32 { 0.3 }

/// An older people (outside DJ's families) holds the place, on the ground
/// where refuges form (rough, or states came late: see Steer::refuge). The
/// family pull leaves it to the run's own spread there.
fn refuge_ground(w: &World, s: &State, i: usize, nf: usize, p: &Params) -> bool {
    let m = s.st[i][0];
    m != NONE && (m as usize) >= nf
        && (w.land.band[i] >= p.refuge_band || development(s.civ_years[i], s.settled_years[i], p) < p.refuge_dev)
}

/// The family DJ's maps give each land cell in the end (NONE = none, or a
/// language outside his families): his 1565 Ayuma map where he drew it, else
/// his 1765 commoners map, else his 1765 family map. The same targets the
/// steering uses.
pub fn target_family(w: &World) -> Vec<u16> {
    let fam_of_family_map: Vec<Option<usize>> = w.targets.fam_names.iter().map(|(f, _)| w.fams.families.iter().position(|x| &x.family == f)).collect();
    (0..w.land.n).map(|i| {
        for t in [w.targets.ayuma1565[i], w.targets.commoners1765[i]] {
            if t != u32::MAX {
                return family_of_lang(w.chart, &w.fams, &w.chart.langs[t as usize].id).map(|f| f as u16).unwrap_or(NONE);
            }
        }
        let f = w.targets.family1765[i];
        if f == u16::MAX { NONE } else { fam_of_family_map[f as usize].map(|x| x as u16).unwrap_or(NONE) }
    }).collect()
}

/// The family pull's strength for family k in a year: nothing before
/// max(the family's start, family_pull_from), rising linearly to
/// p.family_pull at STEER_WORLD.0 (and held after). A family whose 1765 land
/// is far larger than its early land still has to spread there over the
/// ground: the pull only acts where the family already is or pushes from next
/// door, never at a distance.
pub fn family_pull_at(w: &World, p: &Params, k: usize, year: i32) -> f32 {
    if !p.steer || p.family_pull <= 0.0 { return 0.0; }
    let s0 = w.fams.families[k].start.max(p.family_pull_from);
    let s1 = STEER_WORLD.0;
    if year < s0 || s1 <= s0 { return 0.0; }
    p.family_pull * ((year - s0) as f32 / (s1 - s0) as f32).clamp(0.0, 1.0)
}

/// What the "sudden change" measures watch: the main family (or, outside
/// DJ's families, the older people) of each place, every step.
pub struct Measures {
    tfam: Vec<u16>,
    windows: Vec<(i32, Vec<u16>)>,
    prev_area: Vec<f64>,
    flips_all: usize,
    flips_late: usize,
    pub lines: Vec<String>,
}

impl Measures {
    pub fn new(w: &World) -> Measures {
        Measures { tfam: target_family(w), windows: vec![], prev_area: vec![], flips_all: 0, flips_late: 0, lines: vec![] }
    }
    /// called after every step
    pub fn step(&mut self, w: &World, s: &State, year: i32, stocks: &[Stock]) {
        let land = w.land;
        let main_of = |i: usize| -> u16 { if s.pop[i] > 0.0 { s.st[i][0] } else { NONE } };
        // land that changes family or people in the 50 years after a year
        for y0 in [1000, 1300, 1550] {
            if year == y0 { self.windows.push((y0, (0..land.n).map(main_of).collect())); }
            if year == y0 + 50 {
                if let Some(k) = self.windows.iter().position(|x| x.0 == y0) {
                    let (_, before) = self.windows.remove(k);
                    let (mut ch, mut tot, mut ch_t, mut tot_t) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
                    for i in 0..land.n {
                        let (a, b) = (before[i], main_of(i));
                        if a == NONE || b == NONE { continue; }
                        let km = land.km2[i] as f64;
                        tot += km;
                        if a != b { ch += km; }
                        if self.tfam[i] != NONE { tot_t += km; if a != b { ch_t += km; } }
                    }
                    self.lines.push(format!("land changing family or people {}-{}: {:.1}% of all land ({:.2} M km2); {:.1}% of DJ's family land", y0, y0 + 50, ch / tot.max(1.0) * 100.0, ch / 1e6, ch_t / tot_t.max(1.0) * 100.0));
                }
            }
        }
        // a family or people over 100,000 km2 that halves or doubles in one step
        if year >= 0 {
            let mut area = vec![0.0f64; stocks.len()];
            for i in 0..land.n { let m = main_of(i); if m != NONE { area[m as usize] += land.km2[i] as f64; } }
            if self.prev_area.len() == area.len() {
                for k in 0..area.len() {
                    let (a, b) = (self.prev_area[k], area[k]);
                    if a.max(b) < 100_000.0 { continue; }
                    if b >= 2.0 * a || b <= 0.5 * a {
                        self.flips_all += 1;
                        if year > 1300 { self.flips_late += 1; }
                    }
                }
            }
            self.prev_area = area;
        }
        // each family on its own 1765 land
        if [-2000, 0, 600, 1200, 1500, 1550, 1765].contains(&year) {
            let nf = w.fams.families.len();
            let mut on = vec![(0.0f64, 0.0f64); nf];
            for i in 0..land.n {
                let t = self.tfam[i];
                if t == NONE || s.pop[i] <= 0.0 { continue; }
                let km = land.km2[i] as f64;
                on[t as usize].0 += km;
                if s.st[i][0] == t { on[t as usize].1 += km; }
            }
            let (a, b): (f64, f64) = on.iter().fold((0.0, 0.0), |acc, x| (acc.0 + x.0, acc.1 + x.1));
            let per: Vec<String> = (0..nf).filter(|&k| on[k].0 > 0.0).map(|k| format!("{} {:.0}%", w.fams.families[k].family, on[k].1 / on[k].0 * 100.0)).collect();
            self.lines.push(format!("{year}: {:.1}% of DJ's family land already speaks its 1765 family ({})", b / a.max(1.0) * 100.0, per.join(", ")));
            // DJ's comment on the 600 AFA map ("should be arten stuff"): north and
            // middle Acrola (grid x 705-820, y 165-214), and south Acrola (y 215-280)
            // where DJ likes Passonin (Alzuria-Ayuman) along the coast
            let arten = w.fams.families.iter().position(|f| f.family == "Arten").map(|k| k as u16).unwrap_or(NONE);
            let alz = w.fams.families.iter().position(|f| f.family == "Alzuria-Ayuman").map(|k| k as u16).unwrap_or(NONE);
            for (label, y0, y1) in [("north Acrola", 165u16, 214u16), ("south Acrola", 215, 280)] {
                let (mut tot, mut ar, mut al, mut tar) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
                for i in 0..land.n {
                    if land.x[i] < 705 || land.x[i] > 830 || land.y[i] < y0 || land.y[i] > y1 || s.pop[i] <= 0.0 { continue; }
                    let km = land.km2[i] as f64;
                    tot += km;
                    if s.st[i][0] == arten { ar += km; }
                    if s.st[i][0] == alz { al += km; }
                    if self.tfam[i] == arten { tar += km; }
                }
                let t = tot.max(1.0) / 100.0;
                self.lines.push(format!("{year}: {label}: Arten {:.0}%, Alzuria-Ayuman {:.0}% (DJ's 1765: Arten {:.0}%)", ar / t, al / t, tar / t));
            }
        }
        if year == END {
            let older: std::collections::BTreeSet<u16> = (0..land.n).map(main_of).filter(|&m| m != NONE && stocks[m as usize].family.is_none()).collect();
            self.lines.push(format!("families or peoples halving or doubling (over 100,000 km2) in one 10-year step: {} from 0 AFA, {} from 1300", self.flips_all, self.flips_late));
            self.lines.push(format!("older peoples still spoken somewhere in 1765: {}", older.len()));
        }
    }
}
