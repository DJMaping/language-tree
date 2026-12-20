//! Reading the inputs once into compact files under sim/cache/:
//!
//!   land.bin     the land cells, their ground, their neighbours' landmass
//!   frames.bin   every yearly map from 20,000 BFA on: for each land cell, the
//!                polity it belongs to (a region bounded by DJ's black border
//!                lines) and what that polity is (a civilisation, Homo sapiens,
//!                Advanced Culture, Embryonic Civilisation, or nobody)
//!   faith.bin    the religion maps: each land cell's faith, by DJ's legend
//!
//! DJ's maps are read as he draws them: colour is the civilisation a state
//! belongs to (civ_of.json, from the legends), white is nobody, the greys are
//! peoples whose history is unknown. The black lines are borders, so each
//! enclosed region is one polity even when two neighbours share a colour.

use crate::grid::*;
use anyhow::{anyhow, Context, Result};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};

pub const SRC_W: usize = 10000;
pub const SRC_H: usize = 4999;
/// Polities are found on every second pixel of the source (5000 x 2500):
/// DJ's border lines are about five pixels wide, so none is lost.
const SUB: usize = 2;

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Nobody,
    Sapiens,
    Advanced,
    Embryonic,
    Civ,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Polity {
    pub kind: Kind,
    /// index into Frames::civs, for Kind::Civ
    pub civ: i32,
    pub rgb: [u8; 3],
    pub cells: u32,
    pub cx: f32,
    pub cy: f32,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Frame {
    pub year: i32,
    /// per land cell: polity index + 1 (0 = sea or unreadable)
    pub polity: Vec<u16>,
    pub polities: Vec<Polity>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct CivInfo {
    pub key: String,
    pub name: String,
    pub rgb: [u8; 3],
    /// the chart language civs.json gives it, if any
    pub lang: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct Frames {
    pub civs: Vec<CivInfo>,
    pub frames: Vec<Frame>,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct FaithMap {
    pub year: i32,
    /// per land cell: faith (0 = none or no data; see FAITHS)
    pub faith: Vec<u8>,
}

pub const FAITHS: [&str; 8] = ["None", "Kallimethra", "Kelhari", "Imarel", "Passanu", "Tzinalli", "Srivandha", "Thessovai"];

// ---------------------------------------------------------------- small readers

pub fn read_rgb(path: &Path) -> Result<image::RgbImage> {
    let img = image::ImageReader::open(path)
        .with_context(|| format!("open {}", path.display()))?
        .with_guessed_format()?;
    let mut img = img;
    img.no_limits();
    Ok(img.decode().with_context(|| format!("decode {}", path.display()))?.to_rgb8())
}

/// A .npy array inside an .npz: (shape, little-endian bytes, dtype string).
fn npz_array(path: &Path, name: &str) -> Result<(Vec<usize>, String, Vec<u8>)> {
    let f = std::fs::File::open(path)?;
    let mut z = zip::ZipArchive::new(f)?;
    let mut e = z.by_name(&format!("{name}.npy"))?;
    let mut buf = Vec::new();
    e.read_to_end(&mut buf)?;
    if &buf[..6] != b"\x93NUMPY" {
        return Err(anyhow!("not npy"));
    }
    let major = buf[6];
    let (hlen, off) = if major == 1 {
        (u16::from_le_bytes([buf[8], buf[9]]) as usize, 10)
    } else {
        (u32::from_le_bytes([buf[8], buf[9], buf[10], buf[11]]) as usize, 12)
    };
    let header = String::from_utf8_lossy(&buf[off..off + hlen]).to_string();
    let descr = header.split("'descr':").nth(1).and_then(|s| s.split('\'').nth(1)).unwrap_or("").to_string();
    let shape_s = header.split("'shape':").nth(1).and_then(|s| s.split('(').nth(1)).and_then(|s| s.split(')').next()).unwrap_or("");
    let shape: Vec<usize> = shape_s.split(',').filter_map(|t| t.trim().parse().ok()).collect();
    if header.contains("'fortran_order': True") {
        return Err(anyhow!("fortran order"));
    }
    Ok((shape, descr, buf[off + hlen..].to_vec()))
}

fn npz_f32(path: &Path, name: &str) -> Result<Vec<f32>> {
    let (_, d, b) = npz_array(path, name)?;
    if d != "<f4" {
        return Err(anyhow!("{name}: dtype {d}"));
    }
    Ok(b.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect())
}
fn npz_bool(path: &Path, name: &str) -> Result<Vec<bool>> {
    let (_, d, b) = npz_array(path, name)?;
    if d != "|b1" {
        return Err(anyhow!("{name}: dtype {d}"));
    }
    Ok(b.iter().map(|&v| v != 0).collect())
}

// ---------------------------------------------------------------- land

pub fn build_land() -> Result<Land> {
    let npz = root().join("data/cache/years/terrain.npz");
    let (tw, th) = (2000usize, 1000usize);
    let cost = npz_f32(&npz, "cost")?;
    let people = npz_f32(&npz, "people")?;
    let land = npz_bool(&npz, "land")?;
    let desert = npz_bool(&npz, "desert")?;
    let mut of_grid = vec![u32::MAX; GW * GH];
    let (mut xs, mut ys, mut cs, mut fs, mut ds, mut ks) = (vec![], vec![], vec![], vec![], vec![], vec![]);
    for y in 0..GH {
        for x in 0..GW {
            let mut nl = 0;
            let (mut c, mut p, mut d) = (0f32, 0f32, 0);
            for dy in 0..2 {
                for dx in 0..2 {
                    let k = (y * 2 + dy) * tw + x * 2 + dx;
                    if land[k] {
                        nl += 1;
                        c += cost[k];
                        p += people[k];
                        if desert[k] { d += 1; }
                    }
                }
            }
            if nl >= 2 {
                of_grid[y * GW + x] = xs.len() as u32;
                xs.push(x as u16);
                ys.push(y as u16);
                cs.push(c / nl as f32);
                // people per km2 in 1765 stands for how well the land feeds people:
                // the log, scaled so the best farmland is 1
                fs.push((1.0 + p / nl as f32).ln());
                ds.push(d * 2 >= nl);
                ks.push(cell_km2(y) as f32);
            }
        }
    }
    let _ = th;
    let n = xs.len();
    // How well the land feeds people comes from its climate (DJ's Koppen map in the
    // Victoria 3 mod) and its ground, never from where people lived in 1765: that
    // is the answer the run is tested against.
    let clim = read_rgb(&documents().join("Paradox Interactive/Victoria 3/mod/Andah Tester/paint/climate.png"))?;
    let (cw, chh) = (clim.width() as usize, clim.height() as usize);
    for i in 0..n {
        let (cx, cy) = (xs[i] as usize, ys[i] as usize);
        let mut acc = 0f32;
        let mut k = 0;
        for dy in 0..5 {
            for dx in 0..5 {
                let (x, y) = ((cx * 5 + dx) * cw / 5000, (cy * 5 + dy) * chh / 2500);
                if x >= cw || y >= chh { continue; }
                let p = clim.get_pixel(x as u32, y as u32).0;
                if let Some(f) = koppen_fertility(p) { acc += f; k += 1; }
            }
        }
        let base = if k > 0 { acc / k as f32 } else { 0.3 };
        fs[i] = base;
    }
    // The ground, read here from DJ's own maps (the V3 mod's paint/): height
    // bands, climate kinds and rivers. The old terrain.npz cost also carried
    // 1765's population density, which is the answer the run is tested
    // against, so it is no longer used for travel.
    let paint = documents().join("Paradox Interactive/Victoria 3/mod/Andah Tester/paint");
    let topo = read_rgb(&paint.join("topography.png"))?;
    let riv = image::open(paint.join("rivers.png"))?.to_luma8();
    let (rw, rh) = (riv.width() as usize, riv.height() as usize);
    let bright = riv.pixels().filter(|p| p.0[0] > 127).count();
    let river_on = |v: u8| if bright * 2 > rw * rh { v < 128 } else { v > 127 };
    let (tw2, th2) = (topo.width() as usize, topo.height() as usize);
    let (mut bands, mut biomes, mut rivers) = (vec![0u8; n], vec![0u8; n], vec![false; n]);
    for i in 0..n {
        let (cx, cy) = (xs[i] as usize, ys[i] as usize);
        // height: the commonest band among 5 x 5 samples
        let mut hb = [0u32; 8];
        let mut bm = [0u32; BIOMES];
        let mut rv = 0;
        for dy in 0..5 {
            for dx in 0..5 {
                let (x, y) = ((cx * 5 + dx) * tw2 / 5000, (cy * 5 + dy) * th2 / 2500);
                if x < tw2 && y < th2 {
                    let p = topo.get_pixel(x as u32, y as u32).0;
                    if p != [0, 0, 0] {
                        let b = TOPO_BANDS.iter().enumerate().min_by_key(|(_, c)| (c[0] - p[0] as i32).pow(2) + (c[1] - p[1] as i32).pow(2) + (c[2] - p[2] as i32).pow(2)).unwrap().0;
                        hb[b] += 1;
                    }
                }
                let (x, y) = ((cx * 5 + dx) * cw / 5000, (cy * 5 + dy) * chh / 2500);
                if x < cw && y < chh { if let Some(b) = koppen_biome(clim.get_pixel(x as u32, y as u32).0) { bm[b as usize] += 1; } }
                let (x, y) = ((cx * 5 + dx) * rw / 5000, (cy * 5 + dy) * rh / 2500);
                if x < rw && y < rh && river_on(riv.get_pixel(x as u32, y as u32).0[0]) { rv += 1; }
            }
        }
        bands[i] = (0..8).max_by_key(|&b| hb[b]).unwrap() as u8;
        biomes[i] = if bm.iter().all(|&c| c == 0) { Biome::Temperate as u8 } else { (0..BIOMES).max_by_key(|&b| bm[b]).unwrap() as u8 };
        rivers[i] = rv > 0;
        // travel: height, then climate (for people on foot; Earth: steppe is a
        // highway for herders, forest and desert slow), and rivers are roads
        let mut c = BAND_COST[bands[i] as usize] * BIOME_COST[biomes[i] as usize];
        if rivers[i] { c *= 0.6; }
        cs[i] = c;
        // what the land feeds: climate (above), rough ground less, and a
        // river through dry land feeds far more (the Nile, the Indus)
        let ground = 1.0 / (1.0 + 0.35 * (BAND_COST[bands[i] as usize] - 1.0));
        let mut f = fs[i] * ground;
        if rivers[i] {
            let dry = matches!(Biome::from(biomes[i]), Biome::Desert | Biome::Steppe | Biome::Savanna);
            f = if dry { f.max(0.75) } else { (f * 1.2).min(1.0) };
        }
        fs[i] = f.clamp(0.01, 1.0);
    }
    let mut l = Land {
        n,
        of_grid,
        x: xs,
        y: ys,
        cost: cs,
        fertility: fs,
        desert: ds,
        band: bands,
        biome: biomes,
        river: rivers,
        coast: vec![false; n],
        km2: ks,
        mass: vec![0; n],
        mass_cells: vec![],
    };
    // coast: any of the 8 grid neighbours is sea
    for i in 0..n {
        let (x, y) = (l.x[i] as i64, l.y[i] as i64);
        let mut c = false;
        for dy in -1i64..=1 {
            for dx in -1i64..=1 {
                let ny = y + dy;
                if ny < 0 || ny >= GH as i64 { continue; }
                let nx = (x + dx).rem_euclid(GW as i64) as usize;
                if l.of_grid[ny as usize * GW + nx] == u32::MAX { c = true; }
            }
        }
        l.coast[i] = c;
    }
    // landmasses
    let mut mass = vec![u32::MAX; n];
    let mut sizes = vec![];
    let mut nb = Vec::new();
    for s in 0..n {
        if mass[s] != u32::MAX { continue; }
        let id = sizes.len() as u32;
        let mut stack = vec![s];
        mass[s] = id;
        let mut cnt = 0u32;
        while let Some(i) = stack.pop() {
            cnt += 1;
            l.neighbours(i, &mut nb);
            for &j in nb.iter() {
                if mass[j] == u32::MAX { mass[j] = id; stack.push(j); }
            }
        }
        sizes.push(cnt);
    }
    l.mass = mass;
    l.mass_cells = sizes;
    Ok(l)
}

/// the topography map's height bands, lowest first, and what crossing each costs
const TOPO_BANDS: [[i32; 3]; 8] = [[1, 116, 118], [58, 142, 134], [116, 169, 150], [173, 195, 165], [230, 221, 181], [195, 151, 126], [159, 84, 73], [255, 255, 255]];
const BAND_COST: [f32; 8] = [1.0, 1.0, 1.05, 1.15, 1.35, 1.9, 3.2, 6.0];

/// Kinds of climate, from DJ's Koppen map, that change how people live and
/// spread (Earth: herders sweep the steppe, farmers follow rivers and loess,
/// the rainforest and the boreal forest hold small groups apart)
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Biome { Jungle, Savanna, Desert, Steppe, Mediterranean, Temperate, Continental, Boreal, Tundra, Ice }
pub const BIOMES: usize = 10;
impl From<u8> for Biome {
    fn from(v: u8) -> Self {
        [Biome::Jungle, Biome::Savanna, Biome::Desert, Biome::Steppe, Biome::Mediterranean, Biome::Temperate, Biome::Continental, Biome::Boreal, Biome::Tundra, Biome::Ice][v.min(9) as usize]
    }
}
/// travel cost on foot by climate kind: steppe and savanna easy, forest and
/// desert hard (first guesses, Earth-shaped)
pub const BIOME_COST: [f32; BIOMES] = [1.6, 0.9, 2.5, 0.7, 1.0, 1.0, 1.0, 1.4, 1.6, 6.0];
/// how hard farming finds it to move into each climate kind (the farming wave)
pub const BIOME_FARM: [f32; BIOMES] = [1.5, 1.2, 5.0, 3.0, 1.0, 1.0, 1.2, 4.0, 8.0, 20.0];

fn koppen_biome(p: [u8; 3]) -> Option<Biome> {
    use Biome::*;
    const K: [([i32; 3], Biome); 30] = [
        ([0, 0, 255], Jungle), ([0, 120, 255], Jungle), ([70, 170, 250], Savanna),
        ([255, 0, 0], Desert), ([255, 150, 150], Desert), ([245, 165, 0], Steppe), ([255, 220, 100], Steppe),
        ([255, 255, 0], Mediterranean), ([198, 199, 0], Mediterranean), ([150, 150, 0], Mediterranean),
        ([150, 255, 150], Temperate), ([99, 199, 100], Temperate), ([50, 150, 50], Temperate),
        ([200, 255, 80], Temperate), ([102, 255, 51], Temperate), ([50, 199, 0], Temperate),
        ([255, 0, 254], Continental), ([198, 0, 199], Continental), ([150, 50, 149], Boreal), ([150, 100, 150], Boreal),
        ([171, 177, 255], Continental), ([90, 119, 219], Continental), ([76, 81, 181], Boreal), ([50, 0, 135], Boreal),
        ([0, 255, 255], Continental), ([56, 199, 255], Continental), ([0, 126, 125], Boreal), ([0, 69, 94], Boreal),
        ([178, 178, 178], Tundra), ([102, 102, 102], Ice),
    ];
    if p == [0, 0, 0] { return None; }
    let q = [p[0] as i32, p[1] as i32, p[2] as i32];
    let (d, b) = K.iter().map(|(c, b)| ((c[0] - q[0]).pow(2) + (c[1] - q[1]).pow(2) + (c[2] - q[2]).pow(2), *b)).min_by_key(|t| t.0)?;
    if d > 3000 { None } else { Some(b) }
}

/// Koppen classes in the standard colours, and how many people each feeds
/// (relative: the best temperate and subtropical farmland is 1).
fn koppen_fertility(p: [u8; 3]) -> Option<f32> {
    const K: [([i32; 3], f32); 30] = [
        ([0, 0, 255], 0.55), ([0, 120, 255], 0.65), ([70, 170, 250], 0.75),
        ([255, 0, 0], 0.04), ([255, 150, 150], 0.06), ([245, 165, 0], 0.3), ([255, 220, 100], 0.35),
        ([255, 255, 0], 0.85), ([198, 199, 0], 0.8), ([150, 150, 0], 0.5),
        ([150, 255, 150], 1.0), ([99, 199, 100], 0.85), ([50, 150, 50], 0.5),
        ([200, 255, 80], 1.0), ([102, 255, 51], 0.9), ([50, 199, 0], 0.5),
        ([255, 0, 254], 0.5), ([198, 0, 199], 0.45), ([150, 50, 149], 0.25), ([150, 100, 150], 0.15),
        ([171, 177, 255], 0.6), ([90, 119, 219], 0.5), ([76, 81, 181], 0.25), ([50, 0, 135], 0.1),
        ([0, 255, 255], 0.7), ([56, 199, 255], 0.6), ([0, 126, 125], 0.2), ([0, 69, 94], 0.1),
        ([178, 178, 178], 0.04), ([102, 102, 102], 0.0),
    ];
    if p == [0, 0, 0] { return None; }
    let q = [p[0] as i32, p[1] as i32, p[2] as i32];
    let (d, f) = K.iter().map(|(c, f)| ((c[0] - q[0]).pow(2) + (c[1] - q[1]).pow(2) + (c[2] - q[2]).pow(2), *f)).min_by_key(|t| t.0)?;
    if d > 3000 { None } else { Some(f) }
}

// ---------------------------------------------------------------- frames

pub fn year_of_name(name: &str) -> Option<i32> {
    let stem = name.trim_end_matches(".png").trim();
    let afa = stem.ends_with("AFA");
    let bfa = stem.ends_with("BFA");
    let digits: String = stem.chars().filter(|c| c.is_ascii_digit()).collect();
    let v: i32 = digits.parse().ok()?;
    if bfa { Some(-v) } else if afa { Some(v) } else { Some(v) }
}

pub fn yearly_maps() -> Vec<(i32, PathBuf)> {
    let base = documents().join("Andah Hisotry").join("Every Year");
    let mut out = vec![];
    for sub in ["AFA", "BFA"] {
        if let Ok(rd) = std::fs::read_dir(base.join(sub)) {
            for e in rd.flatten() {
                let n = e.file_name().to_string_lossy().to_string();
                if !n.to_lowercase().ends_with(".png") { continue; }
                if let Some(y) = year_of_name(&n) {
                    out.push((y, e.path()));
                }
            }
        }
    }
    out.sort_by_key(|t| t.0);
    out.dedup_by_key(|t| t.0);
    out
}

const SEA_RGB: [u8; 3] = [110, 147, 191];

fn is_sea(p: [u8; 3]) -> bool {
    (p[0] as i32 - 110).abs() <= 14 && (p[1] as i32 - 147).abs() <= 14 && (p[2] as i32 - 191).abs() <= 14 && p[2] > p[0] + 50
}
fn is_border(p: [u8; 3]) -> bool {
    (p[0] as u32 + p[1] as u32 + p[2] as u32) < 200
}
fn kind_of(p: [u8; 3]) -> Kind {
    match p {
        [255, 255, 255] => Kind::Nobody,
        [214, 214, 214] => Kind::Sapiens,
        [173, 173, 173] => Kind::Advanced,
        [113, 114, 121] => Kind::Embryonic,
        _ => Kind::Civ,
    }
}

fn hex(p: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", p[0], p[1], p[2])
}

struct Uf(Vec<u32>);
impl Uf {
    fn find(&mut self, mut a: u32) -> u32 {
        while self.0[a as usize] != a {
            let p = self.0[a as usize];
            self.0[a as usize] = self.0[p as usize];
            a = p;
        }
        a
    }
    fn union(&mut self, a: u32, b: u32) {
        let (ra, rb) = (self.find(a), self.find(b));
        if ra != rb {
            if ra < rb { self.0[rb as usize] = ra } else { self.0[ra as usize] = rb }
        }
    }
}

/// One yearly map -> each land cell's polity.
fn read_frame(year: i32, path: &Path, land: &Land, civ_of: &HashMap<String, String>, civ_index: &HashMap<String, usize>) -> Result<Frame> {
    let img = read_rgb(path)?;
    let (w, h) = (img.width() as usize, img.height() as usize);
    let (sw, sh) = (w / SUB, h / SUB);
    let raw = img.as_raw();
    let px = |x: usize, y: usize| -> [u8; 3] {
        let k = (y * SUB * w + x * SUB) * 3;
        [raw[k], raw[k + 1], raw[k + 2]]
    };
    // connected regions of one exact colour, not sea, not border. A colour a
    // legend names this year is always a civilisation, however close to the
    // sea or to black it looks (as build-years.py's named_colours): Emaran's
    // #7a99c9 is 28 from the sea's blue, Ealdorii's #780639 and Rozush's
    // #723421 are darker than the border test's threshold.
    let named: std::collections::HashSet<[u8; 3]> = civ_of.iter().filter(|(_, k)| !k.starts_with("special")).map(|(h, _)| parse_hex(h)).collect();
    let mut uf = Uf((0..(sw * sh) as u32).collect());
    let mut ok = vec![false; sw * sh];
    let mut col = vec![[0u8; 3]; sw * sh];
    for y in 0..sh {
        for x in 0..sw {
            let p = px(x, y);
            col[y * sw + x] = p;
            ok[y * sw + x] = p != SEA_RGB && (named.contains(&p) || (!is_sea(p) && !is_border(p)));
        }
    }
    for y in 0..sh {
        for x in 0..sw {
            let k = y * sw + x;
            if !ok[k] { continue; }
            if x + 1 < sw && ok[k + 1] && col[k + 1] == col[k] { uf.union(k as u32, (k + 1) as u32); }
            if y + 1 < sh && ok[k + sw] && col[k + sw] == col[k] { uf.union(k as u32, (k + sw) as u32); }
        }
    }
    // each land cell: the most common region among its sub-pixels
    let per = SRC_W / GW / SUB; // sub-pixels per cell side (5)
    let mut cell_region = vec![u32::MAX; land.n];
    let mut counts: Vec<(u32, u32)> = Vec::with_capacity(32);
    for i in 0..land.n {
        let (cx, cy) = (land.x[i] as usize, land.y[i] as usize);
        counts.clear();
        for dy in 0..per {
            for dx in 0..per {
                let (x, y) = (cx * per + dx, cy * per + dy);
                if x >= sw || y >= sh { continue; }
                let k = y * sw + x;
                if !ok[k] { continue; }
                let r = uf.find(k as u32);
                if let Some(c) = counts.iter_mut().find(|c| c.0 == r) { c.1 += 1 } else { counts.push((r, 1)) }
            }
        }
        if let Some(best) = counts.iter().max_by_key(|c| c.1) {
            cell_region[i] = best.0;
        }
    }
    // a land cell that is all border or text: take a neighbour's region (twice over)
    let mut nb = Vec::new();
    for _ in 0..3 {
        let prev = cell_region.clone();
        for i in 0..land.n {
            if prev[i] != u32::MAX { continue; }
            land.neighbours(i, &mut nb);
            if let Some(&j) = nb.iter().find(|&&j| prev[j] != u32::MAX) { cell_region[i] = prev[j]; }
        }
    }
    // regions -> polities
    let mut pol_of: HashMap<u32, usize> = HashMap::new();
    let mut polities: Vec<Polity> = vec![];
    let mut sums: Vec<(f64, f64)> = vec![];
    let mut out = vec![0u16; land.n];
    for i in 0..land.n {
        let r = cell_region[i];
        if r == u32::MAX { continue; }
        let pi = *pol_of.entry(r).or_insert_with(|| {
            let p = col[r as usize];
            let kind = kind_of(p);
            let civ = if kind == Kind::Civ {
                civ_of.get(&hex(p)).and_then(|k| civ_index.get(k)).map(|&c| c as i32).unwrap_or(-1)
            } else { -1 };
            polities.push(Polity { kind, civ, rgb: p, cells: 0, cx: 0.0, cy: 0.0 });
            sums.push((0.0, 0.0));
            polities.len() - 1
        });
        polities[pi].cells += 1;
        sums[pi].0 += land.x[i] as f64;
        sums[pi].1 += land.y[i] as f64;
        out[i] = (pi + 1).min(u16::MAX as usize) as u16;
    }
    // white text and boxes on the maps (labels, legends) are not empty land:
    // a small white region takes the polity around it
    let small_white: Vec<bool> = polities.iter().map(|p| p.kind == Kind::Nobody && p.cells < 2000).collect();
    for _ in 0..40 {
        let prev = out.clone();
        let mut changed = false;
        for i in 0..land.n {
            let pi = prev[i];
            if pi == 0 || !small_white[pi as usize - 1] { continue; }
            land.neighbours(i, &mut nb);
            if let Some(&j) = nb.iter().find(|&&j| prev[j] != 0 && !small_white[prev[j] as usize - 1]) {
                out[i] = prev[j];
                changed = true;
            }
        }
        if !changed { break; }
    }
    for p in polities.iter_mut() { p.cells = 0; }
    let mut sums = vec![(0f64, 0f64); polities.len()];
    for i in 0..land.n {
        if out[i] == 0 { continue; }
        let k = out[i] as usize - 1;
        polities[k].cells += 1;
        sums[k].0 += land.x[i] as f64;
        sums[k].1 += land.y[i] as f64;
    }
    for (p, s) in polities.iter_mut().zip(sums) {
        p.cx = (s.0 / p.cells.max(1) as f64) as f32;
        p.cy = (s.1 / p.cells.max(1) as f64) as f32;
    }
    Ok(Frame { year, polity: out, polities })
}

pub fn build_frames(land: &Land, from_year: i32) -> Result<Frames> {
    let r = root();
    let civ_of_all: HashMap<String, HashMap<String, String>> =
        serde_json::from_str(&std::fs::read_to_string(r.join("data/cache/years/civ_of.json"))?)?;
    let civs_json: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(r.join("data/history/civs.json"))?)?;
    let mut civs: Vec<CivInfo> = vec![];
    let mut civ_index: HashMap<String, usize> = HashMap::new();
    if let Some(obj) = civs_json["civs"].as_object() {
        for (k, v) in crate::jsonord::sorted(obj) {
            let name = v["name"].as_str().unwrap_or(k).to_string();
            let rgbs = v["rgb"].as_str().unwrap_or("#000000");
            let rgb = parse_hex(rgbs);
            civ_index.insert(k.clone(), civs.len());
            civs.push(CivInfo { key: k.clone(), name, rgb, lang: v["lang"].as_str().map(|s| s.to_string()) });
        }
    }
    // civ_of may name civs that civs.json does not keep: add them
    for m in civ_of_all.values() {
        for v in m.values() {
            if v.starts_with("special") || civ_index.contains_key(v) { continue; }
            let mut it = v.splitn(2, '|');
            let rgb = parse_hex(it.next().unwrap_or("#000000"));
            let name = it.next().unwrap_or(v).to_string();
            civ_index.insert(v.clone(), civs.len());
            civs.push(CivInfo { key: v.clone(), name, rgb, lang: None });
        }
    }
    let maps: Vec<(i32, PathBuf)> = yearly_maps().into_iter().filter(|(y, _)| *y >= from_year).collect();
    eprintln!("reading {} yearly maps from {}", maps.len(), from_year);
    let empty = HashMap::new();
    let done = std::sync::atomic::AtomicUsize::new(0);
    let pool = rayon::ThreadPoolBuilder::new().num_threads(12).build()?;
    let mut frames: Vec<Frame> = pool.install(|| {
        maps.par_iter()
            .map(|(y, p)| {
                let m = civ_of_all.get(&y.to_string()).unwrap_or(&empty);
                let f = read_frame(*y, p, land, m, &civ_index);
                let d = done.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
                if d % 25 == 0 { eprintln!("  {d}/{}", maps.len()); }
                f.with_context(|| format!("year {y}"))
            })
            .collect::<Result<Vec<_>>>()
    })?;
    frames.sort_by_key(|f| f.year);
    Ok(Frames { civs, frames })
}

pub fn parse_hex(s: &str) -> [u8; 3] {
    let s = s.trim_start_matches('#');
    let v = u32::from_str_radix(&s[..6.min(s.len())], 16).unwrap_or(0);
    [(v >> 16) as u8, (v >> 8) as u8, v as u8]
}

// ---------------------------------------------------------------- religion

fn faith_of(p: [u8; 3]) -> u8 {
    let (r, g, b) = (p[0] as f32, p[1] as f32, p[2] as f32);
    if r > 240.0 && g > 240.0 && b > 240.0 { return 0; }
    if is_sea(p) || is_border(p) { return 255; }
    let mx = r.max(g).max(b);
    let mn = r.min(g).min(b);
    if mx - mn < 30.0 { return 255; }
    let d = mx - mn;
    let mut hue = if mx == r { 60.0 * (((g - b) / d) % 6.0) } else if mx == g { 60.0 * ((b - r) / d + 2.0) } else { 60.0 * ((r - g) / d + 4.0) };
    if hue < 0.0 { hue += 360.0; }
    // DJ's legend: purples Kallimethra, blues Kelhari, golds Imarel, cyans Passanu,
    // reds Tzinalli, greens Srivandha, orange Thessovai
    match hue {
        h if h >= 345.0 || h < 12.0 => 5,
        h if h < 35.0 => 7,
        h if h < 65.0 => 3,
        h if h < 160.0 => 6,
        h if h < 200.0 => 4,
        h if h < 250.0 => 2,
        _ => 1,
    }
}

pub fn build_faith(land: &Land) -> Result<Vec<FaithMap>> {
    let dir = documents().join("Andah Hisotry").join("Relisogus history");
    let mut files = vec![];
    for e in std::fs::read_dir(&dir)?.flatten() {
        let n = e.file_name().to_string_lossy().to_string();
        if !n.to_lowercase().ends_with(".png") { continue; }
        // "23. 1000.png" repeats "23. 1000  AFA.png"
        if !(n.contains("AFA") || n.contains("BFA")) { continue; }
        let rest = n.splitn(2, ". ").nth(1).unwrap_or(&n).to_string();
        if let Some(y) = year_of_name(&rest) { files.push((y, e.path())); }
    }
    files.sort_by_key(|f| f.0);
    let maps: Vec<FaithMap> = files
        .par_iter()
        .map(|(y, p)| -> Result<FaithMap> {
            let img = read_rgb(p)?;
            let (w, h) = (img.width() as usize, img.height() as usize);
            let mut faith = vec![0u8; land.n];
            for i in 0..land.n {
                let mut c = [0u32; 8];
                let (cx, cy) = (land.x[i] as usize, land.y[i] as usize);
                for dy in (0..10).step_by(2) {
                    for dx in (0..10).step_by(2) {
                        let (x, y) = ((cx * 10 + dx) * w / SRC_W, (cy * 10 + dy) * h / SRC_H);
                        if x >= w || y >= h { continue; }
                        let q = img.get_pixel(x as u32, y as u32).0;
                        let f = faith_of(q);
                        if f != 255 { c[f as usize] += 1; }
                    }
                }
                let best = (0..8).max_by_key(|&k| c[k]).unwrap();
                faith[i] = if c[best] == 0 { 0 } else { best as u8 };
            }
            Ok(FaithMap { year: *y, faith })
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(maps)
}

pub fn save<T: Serialize>(name: &str, v: &T) -> Result<()> {
    let p = cache_dir().join(name);
    let f = std::io::BufWriter::new(std::fs::File::create(&p)?);
    bincode::serialize_into(f, v)?;
    Ok(())
}
pub fn load<T: for<'a> Deserialize<'a>>(name: &str) -> Result<T> {
    let p = cache_dir().join(name);
    let f = std::io::BufReader::new(std::fs::File::open(&p).with_context(|| format!("{} (run `prep` first)", p.display()))?);
    Ok(bincode::deserialize_from(f)?)
}

#[allow(dead_code)]
pub fn sea_rgb() -> [u8; 3] { SEA_RGB }
