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
