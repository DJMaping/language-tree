//! The simulation's world grid: 1000 x 500 cells over the whole equirectangular
//! map, so one cell is 0.36 degrees (about 40 km at the equator). DJ's source maps
//! are 10000 x 4999, so a cell covers 10 x 10 of their pixels; the app's working
//! grid is 2000 x 1000, so a cell covers 2 x 2 of those.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub const GW: usize = 1000;
pub const GH: usize = 500;
pub const KM_PER_DEG: f64 = 111.2;

/// Repo root: the folder above `sim/`.
pub fn root() -> PathBuf {
    let here = std::env::current_dir().expect("cwd");
    if here.join("data").join("languages.json").exists() {
        return here;
    }
    if here.parent().map(|p| p.join("data").join("languages.json").exists()).unwrap_or(false) {
        return here.parent().unwrap().to_path_buf();
    }
    let exe_dir = std::env::current_exe().ok().and_then(|p| p.parent().map(|p| p.to_path_buf()));
    let mut cur = exe_dir;
    while let Some(d) = cur {
        if d.join("data").join("languages.json").exists() {
            return d;
        }
        cur = d.parent().map(|p| p.to_path_buf());
    }
    panic!("cannot find the language-tree repo (data/languages.json)");
}

pub fn cache_dir() -> PathBuf {
    let d = root().join("sim").join("cache");
    std::fs::create_dir_all(&d).ok();
    d
}

pub fn out_dir() -> PathBuf {
    let d = root().join("data").join("sim");
    std::fs::create_dir_all(&d).ok();
    d
}

pub fn documents() -> PathBuf {
    let home = std::env::var("USERPROFILE").unwrap_or_else(|_| "C:/Users/danny".into());
    PathBuf::from(home).join("Documents")
}

/// km^2 of one cell in row y.
pub fn cell_km2(y: usize) -> f64 {
    let lat = 90.0 - (y as f64 + 0.5) * 180.0 / GH as f64;
    let w = 360.0 / GW as f64 * KM_PER_DEG * lat.to_radians().cos();
    let h = 180.0 / GH as f64 * KM_PER_DEG;
    w * h
}

/// Width of a cell in km at row y (east-west).
pub fn cell_w_km(y: usize) -> f64 {
    let lat = 90.0 - (y as f64 + 0.5) * 180.0 / GH as f64;
    (360.0 / GW as f64 * KM_PER_DEG * lat.to_radians().cos()).max(1.0)
}
pub fn cell_h_km() -> f64 {
    180.0 / GH as f64 * KM_PER_DEG
}

/// The land cells, in a compact index (0..n) with their grid positions and
/// 8-neighbour lists. Everything per-cell in the simulation is indexed this way.
#[derive(Serialize, Deserialize, Clone)]
pub struct Land {
    pub n: usize,
    /// grid index (y*GW+x) -> land index, or u32::MAX
    pub of_grid: Vec<u32>,
    pub x: Vec<u16>,
    pub y: Vec<u16>,
    /// travel cost of the ground (1 = easy lowland; mountains, forest and swamp higher)
    pub cost: Vec<f32>,
    /// how many people the land can feed relative to the best farmland (0..1)
    pub fertility: Vec<f32>,
    pub desert: Vec<bool>,
    /// height band 0 (lowest) to 7 (ice-capped peaks), from the topography map
    pub band: Vec<u8>,
    /// climate kind from DJ's Koppen map (see prep::Biome)
    pub biome: Vec<u8>,
    /// a river runs through the cell (DJ's river map)
    pub river: Vec<bool>,
    /// next to the sea
    pub coast: Vec<bool>,
    pub km2: Vec<f32>,
    /// which landmass (continent or island) each cell is on
    pub mass: Vec<u32>,
    pub mass_cells: Vec<u32>,
}

impl Land {
    pub fn idx(&self, x: usize, y: usize) -> Option<usize> {
        let v = self.of_grid[y * GW + x];
        if v == u32::MAX { None } else { Some(v as usize) }
    }
    /// Land neighbours (8-connected; the map wraps east-west).
    pub fn neighbours(&self, i: usize, out: &mut Vec<usize>) {
        out.clear();
        let x = self.x[i] as i64;
        let y = self.y[i] as i64;
        for dy in -1i64..=1 {
            for dx in -1i64..=1 {
                if dx == 0 && dy == 0 { continue; }
                let ny = y + dy;
                if ny < 0 || ny >= GH as i64 { continue; }
                let nx = (x + dx).rem_euclid(GW as i64);
                if let Some(j) = self.idx(nx as usize, ny as usize) { out.push(j); }
            }
        }
    }
}
