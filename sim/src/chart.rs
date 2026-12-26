//! DJ's chart (data/languages.json), read-only, and the targets the run is held to:
//! his 1565 Ayuma map, his 1765 commoners map and his map of the major families.

use crate::grid::*;
use crate::prep::{parse_hex, read_rgb};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ChartLang {
    pub id: String,
    pub name: String,
    pub born: i32,
    pub died: Option<i32>,
    pub parent: Option<usize>,
    pub stage: bool,
    pub generated: bool,
    pub root: usize,
    pub children: Vec<usize>,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Chart {
    pub langs: Vec<ChartLang>,
    pub index: HashMap<String, usize>,
    /// branch node id -> (family name, branch name), from the chart's "families"
    pub branch_of_node: HashMap<String, (String, String)>,
    /// family name -> root id
    pub family_root: HashMap<String, String>,
}

impl Chart {
    pub fn load() -> Result<Chart> {
        let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(root().join("data/languages.json"))?)?;
        let arr = v["languages"].as_array().cloned().unwrap_or_default();
        let mut index = HashMap::new();
        for (i, l) in arr.iter().enumerate() {
            index.insert(l["id"].as_str().unwrap_or("").to_string(), i);
        }
        let mut langs: Vec<ChartLang> = arr
            .iter()
            .map(|l| ChartLang {
                id: l["id"].as_str().unwrap_or("").to_string(),
                name: l["name"].as_str().unwrap_or("").to_string(),
                born: l["born"].as_i64().unwrap_or(0) as i32,
                died: l["died"].as_i64().map(|d| d as i32),
                parent: l["parentId"].as_str().and_then(|p| index.get(p).cloned()),
                stage: l["relation"].as_str() == Some("stage"),
                generated: l["generated"].is_string() || l["generated"].as_bool() == Some(true),
                root: 0,
                children: vec![],
            })
            .collect();
        for i in 0..langs.len() {
            if let Some(p) = langs[i].parent {
                langs[p].children.push(i);
            }
            let mut r = i;
            let mut guard = 0;
            while let Some(p) = langs[r].parent {
                r = p;
                guard += 1;
                if guard > 200 { break; }
            }
            langs[i].root = r;
        }
        let mut branch_of_node = HashMap::new();
        let mut family_root = HashMap::new();
        if let Some(fams) = v["families"].as_array() {
            for f in fams {
                let fname = f["name"].as_str().unwrap_or("").to_string();
                if let Some(r) = f["rootId"].as_str() { family_root.insert(fname.clone(), r.to_string()); }
                for b in f["branches"].as_array().cloned().unwrap_or_default() {
                    if let (Some(n), Some(node)) = (b["name"].as_str(), b["nodeId"].as_str()) {
                        branch_of_node.insert(node.to_string(), (fname.clone(), n.to_string()));
                    }
                }
            }
        }
        Ok(Chart { langs, index, branch_of_node, family_root })
    }

    pub fn ancestors(&self, mut i: usize) -> Vec<usize> {
        let mut out = vec![i];
        while let Some(p) = self.langs[i].parent {
            out.push(p);
            i = p;
            if out.len() > 200 { break; }
        }
        out
    }

    pub fn is_ancestor(&self, anc: usize, mut i: usize) -> bool {
        loop {
            if i == anc { return true; }
            match self.langs[i].parent { Some(p) => i = p, None => return false }
        }
    }

    /// The family (DJ's family-map name) and branch a chart language belongs to.
    pub fn family_branch(&self, i: usize) -> (Option<String>, Option<String>) {
        let mut fam = None;
        let mut br = None;
        for a in self.ancestors(i) {
            let id = &self.langs[a].id;
            if br.is_none() {
                if let Some((f, b)) = self.branch_of_node.get(id) {
                    br = Some(b.clone());
                    fam = Some(f.clone());
                }
            }
            if fam.is_none() {
                for (f, r) in &self.family_root {
                    if r == id { fam = Some(f.clone()); }
                }
            }
        }
        (fam, br)
    }
}

/// Per land cell: what DJ's maps say is spoken there.
#[derive(Serialize, Deserialize, Clone)]
pub struct Targets {
    /// chart index per land cell on the 1565 Ayuma map (u32::MAX = not on it)
    pub ayuma1565: Vec<u32>,
    /// chart index per land cell on the 1765 commoners map
    pub commoners1765: Vec<u32>,
    /// family-map (family, branch) per land cell: index into fam_names (u16::MAX = none)
    pub family1765: Vec<u16>,
    pub fam_names: Vec<(String, String)>,
}

pub fn key_colours(chart: &Chart) -> Result<HashMap<[u8; 3], usize>> {
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(root().join("data/language-maps/key.json"))?)?;
    let mut out = HashMap::new();
    if let Some(m) = v["languages"].as_object() {
        for (id, c) in crate::jsonord::sorted(m) {
            if let (Some(&i), Some(c)) = (chart.index.get(id), c.as_str()) {
                out.insert(parse_hex(c), i);
            }
        }
    }
    Ok(out)
}

fn read_lang_map(path: &std::path::Path, land: &Land, keys: &HashMap<[u8; 3], usize>, need_alpha: bool) -> Result<Vec<u32>> {
    let mut img = image::ImageReader::open(path)?.with_guessed_format()?;
    img.no_limits();
    let img = img.decode()?.to_rgba8();
    let (w, h) = (img.width() as usize, img.height() as usize);
    let per = w / GW;
    let mut out = vec![u32::MAX; land.n];
    let mut counts: Vec<(usize, u32)> = vec![];
    for i in 0..land.n {
        counts.clear();
        let (cx, cy) = (land.x[i] as usize, land.y[i] as usize);
        for dy in 0..per {
            for dx in 0..per {
                let (x, y) = (cx * per + dx, cy * per + dy);
                if x >= w || y >= h { continue; }
                let p = img.get_pixel(x as u32, y as u32).0;
                if need_alpha && p[3] < 128 { continue; }
                if let Some(&l) = keys.get(&[p[0], p[1], p[2]]) {
                    if let Some(c) = counts.iter_mut().find(|c| c.0 == l) { c.1 += 1 } else { counts.push((l, 1)) }
                }
            }
        }
        if let Some(b) = counts.iter().max_by_key(|c| c.1) {
            out[i] = b.0 as u32;
        }
    }
    Ok(out)
}

pub fn build_targets(land: &Land, chart: &Chart) -> Result<Targets> {
    let r = root();
    let keys = key_colours(chart)?;
    let ayuma = read_lang_map(&r.join("data/language-maps/AFA/commoners/regions/1565 AFA - Ayuma.png"), land, &keys, true)?;
    let com = read_lang_map(&r.join("data/language-maps/AFA/commoners/1765 AFA - commoners.png"), land, &keys, false)?;
    // the family map
    let leg: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(r.join("sim/sources/family-map-legend.json"))?)?;
    let mut fam_names: Vec<(String, String)> = vec![];
    let mut pal: Vec<([i32; 3], u16)> = vec![];
    if let Some(m) = leg["colours"].as_object() {
        for (c, fb) in crate::jsonord::sorted(m) {
            let rgb = parse_hex(c);
            let pair = (fb[0].as_str().unwrap_or("").to_string(), fb[1].as_str().unwrap_or("").to_string());
            let k = fam_names.iter().position(|p| *p == pair).unwrap_or_else(|| { fam_names.push(pair.clone()); fam_names.len() - 1 });
            pal.push(([rgb[0] as i32, rgb[1] as i32, rgb[2] as i32], k as u16));
        }
    }
    let img = read_rgb(&r.join("sim/sources/1765 AFA - major language families (DJ).png"))?;
    let (w, h) = (img.width() as usize, img.height() as usize);
    let mut family = vec![u16::MAX; land.n];
    let mut counts: Vec<(u16, u32)> = vec![];
    for i in 0..land.n {
        counts.clear();
        let (cx, cy) = (land.x[i] as usize, land.y[i] as usize);
        for dy in 0..8 {
            for dx in 0..8 {
                let (x, y) = (cx * w / GW + dx, cy * h / GH + dy);
                if x >= w || y >= h { continue; }
                let p = img.get_pixel(x as u32, y as u32).0;
                let q = [p[0] as i32, p[1] as i32, p[2] as i32];
                // not sea, not paper, not lines or text
                let sea = (q[0] - 110).abs() < 12 && (q[1] - 147).abs() < 12 && (q[2] - 191).abs() < 12;
                let white = q[0] > 248 && q[1] > 248 && q[2] > 248;
                let dark = q[0] + q[1] + q[2] < 150;
                if sea || white || dark { continue; }
                // DJ shades within a branch: nearest legend colour, if close
                let best = pal.iter().map(|(c, k)| ((c[0] - q[0]).pow(2) + (c[1] - q[1]).pow(2) + (c[2] - q[2]).pow(2), *k)).min();
                if let Some((d, k)) = best {
                    if d < 700 {
                        if let Some(c) = counts.iter_mut().find(|c| c.0 == k) { c.1 += 1 } else { counts.push((k, 1)) }
                    }
                }
            }
        }
        if let Some(b) = counts.iter().max_by_key(|c| c.1) {
            family[i] = b.0;
        }
    }
    let _ = HashSet::<u8>::new();
    Ok(Targets { ayuma1565: ayuma, commoners1765: com, family1765: family, fam_names })
}
