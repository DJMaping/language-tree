//! How close a run comes to DJ's maps.
//!
//! family1765: share of 1765 land (by area, where people live) whose main
//! speech is in the family DJ's family map gives it; also per family.

use crate::chart::Targets;
use crate::grid::Land;
use crate::sim::{Run, Snapshot, NONE};
use std::collections::BTreeMap;

pub struct FamilyScore {
    pub overall: f64,
    /// family -> (km2 on DJ's map, share of it right in the run, km2 in the run)
    pub per_family: BTreeMap<String, (f64, f64, f64)>,
}

pub fn family_score(run: &Run, land: &Land, t: &Targets, snap: &Snapshot) -> FamilyScore {
    let mut tot = 0.0;
    let mut ok = 0.0;
    let mut per: BTreeMap<String, (f64, f64, f64)> = BTreeMap::new();
    for i in 0..land.n {
        let km = land.km2[i] as f64;
        let m = snap.main[i];
        let run_fam = if m == NONE { None } else { run.stocks[m as usize].family.map(|f| run.families[f].clone()) };
        if let Some(rf) = &run_fam { per.entry(rf.clone()).or_default().2 += km; }
        let tf = t.family1765[i];
        if tf == u16::MAX || snap.pop[i] <= 0.0 { continue; }
        let target = &t.fam_names[tf as usize].0;
        tot += km;
        let e = per.entry(target.clone()).or_default();
        e.0 += km;
        if run_fam.as_deref() == Some(target.as_str()) { ok += km; e.1 += km; }
    }
    for v in per.values_mut() { if v.0 > 0.0 { v.1 /= v.0; } }
    FamilyScore { overall: if tot > 0.0 { ok / tot } else { 0.0 }, per_family: per }
}

/// Language-level agreement with one of DJ's language maps: each language he
/// drew is matched to the run language covering most of it (one to one,
/// biggest overlaps first). Returns (share of his drawn land in its matched
/// run language, his languages matched over half, his languages).
pub fn lang_score(land: &Land, labels: &[u32], target: &[u32]) -> (f64, usize, usize) {
    use std::collections::HashMap;
    let mut ov: HashMap<(u32, u32), f64> = HashMap::new();
    let mut tsize: HashMap<u32, f64> = HashMap::new();
    for i in 0..land.n {
        let t = target[i];
        if t == u32::MAX { continue; }
        let km = land.km2[i] as f64;
        *tsize.entry(t).or_default() += km;
        if labels[i] != u32::MAX { *ov.entry((t, labels[i])).or_default() += km; }
    }
    let mut pairs: Vec<((u32, u32), f64)> = ov.into_iter().collect();
    pairs.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    let mut used_t = std::collections::HashSet::new();
    let mut used_r = std::collections::HashSet::new();
    let mut ok = 0.0;
    let mut half = 0;
    for ((t, r), a) in pairs {
        if used_t.contains(&t) || used_r.contains(&r) { continue; }
        used_t.insert(t);
        used_r.insert(r);
        ok += a;
        if a > 0.5 * tsize[&t] { half += 1; }
    }
    let tot: f64 = tsize.values().sum();
    (if tot > 0.0 { ok / tot } else { 0.0 }, half, tsize.len())
}

/// Of the run's land in 1765, the share in languages lying (80% or more)
/// inside one of DJ's: high = the run's borders respect his, even where it
/// has more, smaller languages than he drew.
pub fn purity(land: &Land, labels: &[u32], target: &[u32]) -> f64 {
    use std::collections::HashMap;
    let mut ov: HashMap<u32, HashMap<u32, f64>> = HashMap::new();
    for i in 0..land.n {
        if labels[i] == u32::MAX || target[i] == u32::MAX { continue; }
        *ov.entry(labels[i]).or_default().entry(target[i]).or_default() += land.km2[i] as f64;
    }
    let (mut ok, mut tot) = (0.0, 0.0);
    for m in ov.values() {
        let s: f64 = m.values().sum();
        let best = m.values().cloned().fold(0.0, f64::max);
        tot += s;
        if best >= 0.8 * s { ok += s; }
    }
    if tot > 0.0 { ok / tot } else { 0.0 }
}
