//! Finding languages in a run.
//!
//! The run stores speech, not languages: each place has a stock (family or
//! older people) and a dialect position. A language here is a connected area
//! of one stock whose dialects stay within `radius` of the area's mean: a
//! dialect chain longer than that is cut into several languages, and where
//! dialects change sharply (a mountain range, a state border held for
//! centuries) the cut falls there. That is how a linguist draws the line too:
//! where mutual understanding runs out.
//!
//! Tracked century to century by overlap, so every language gets a birth (a
//! split from its parent, or a people's arrival), a death (absorbed, shifted
//! away, or split into daughters) and a family tree.

use crate::grid::Land;
use crate::sim::{Links, Run, Snapshot, D, NONE};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LangParams {
    /// how far a dialect may be from its language's mean
    pub radius: f32,
    /// a language smaller than this (cells) joins its nearest neighbour
    pub min_cells: usize,
    /// two neighbouring cells further apart than this are never one language
    pub edge: f32,
    /// a language becomes a new stage of itself once its mean speech has moved
    /// this many radii from where it began (0 = never)
    #[serde(default)]
    pub stage: f32,
}

impl Default for LangParams {
    fn default() -> Self {
        LangParams { radius: 0.12, min_cells: 3, edge: 0.10, stage: 3.0 }
    }
}

fn dist(a: &[f32; D], b: &[f32; D]) -> f32 {
    let mut s = 0.0;
    for k in 0..D { s += (a[k] - b[k]).powi(2); }
    s.sqrt()
}

struct Uf(Vec<u32>);
impl Uf {
    fn find(&mut self, mut a: u32) -> u32 {
        while self.0[a as usize] != a { let p = self.0[a as usize]; self.0[a as usize] = self.0[p as usize]; a = p; }
        a
    }
    fn union(&mut self, a: u32, b: u32) { let (x, y) = (self.find(a), self.find(b)); if x != y { self.0[x.max(y) as usize] = x.min(y); } }
}

/// Languages at one snapshot: a label per cell (u32::MAX = nobody).
pub fn find(land: &Land, links: &Links, s: &Snapshot, lp: &LangParams) -> Vec<u32> {
    let n = land.n;
    let lived = |i: usize| s.main[i] != NONE && s.pop[i] > 0.0;
    // 1. connected areas of one stock, never across a sharp dialect edge
    let mut uf = Uf((0..n as u32).collect());
    for i in 0..n {
        if !lived(i) { continue; }
        for e in links.start[i] as usize..links.start[i + 1] as usize {
            let j = links.to[e] as usize;
            if j < i || !lived(j) || s.main[j] != s.main[i] { continue; }
            if links.sea[e] && links.w[e] < 0.05 { continue; }
            if dist(&s.d[i], &s.d[j]) < lp.edge { uf.union(i as u32, j as u32); }
        }
    }
    let mut groups: HashMap<u32, Vec<usize>> = HashMap::new();
    for i in 0..n { if lived(i) { groups.entry(uf.find(i as u32)).or_default().push(i); } }
    // 2. split any area whose dialects spread wider than the radius (2-means, recursively)
    let mut out: Vec<Vec<usize>> = vec![];
    let mut stack: Vec<(u32, Vec<usize>)> = groups.into_iter().collect();
    stack.sort_by_key(|g| g.0); // a fixed order, so the same seed gives the same languages
    let mut stack: Vec<Vec<usize>> = stack.into_iter().map(|g| g.1).collect();
    while let Some(g) = stack.pop() {
        let mean = mean_d(s, &g);
        let far = g.iter().map(|&i| dist(&s.d[i], &mean)).fold(0.0, f32::max);
        if far <= lp.radius || g.len() < 2 * lp.min_cells {
            out.push(g);
            continue;
        }
        // seeds: the cell furthest from the mean, and the cell furthest from that
        let a = *g.iter().max_by(|&&x, &&y| dist(&s.d[x], &mean).partial_cmp(&dist(&s.d[y], &mean)).unwrap()).unwrap();
        let b = *g.iter().max_by(|&&x, &&y| dist(&s.d[x], &s.d[a]).partial_cmp(&dist(&s.d[y], &s.d[a])).unwrap()).unwrap();
        let (mut ca, mut cb) = (s.d[a], s.d[b]);
        let mut side = vec![false; g.len()];
        for _ in 0..8 {
            for (k, &i) in g.iter().enumerate() { side[k] = dist(&s.d[i], &cb) < dist(&s.d[i], &ca); }
            let (ga, gb): (Vec<usize>, Vec<usize>) = {
                let mut ga = vec![]; let mut gb = vec![];
                for (k, &i) in g.iter().enumerate() { if side[k] { gb.push(i) } else { ga.push(i) } }
                (ga, gb)
            };
            if ga.is_empty() || gb.is_empty() { break; }
            ca = mean_d(s, &ga);
            cb = mean_d(s, &gb);
        }
        let mut ga = vec![]; let mut gb = vec![];
        for (k, &i) in g.iter().enumerate() { if side[k] { gb.push(i) } else { ga.push(i) } }
        if ga.is_empty() || gb.is_empty() { out.push(g); continue; }
        // each half may fall in pieces: keep them connected
        for half in [ga, gb] { for piece in pieces(land, links, &half) { stack.push(piece); } }
    }
    // 3. label; tiny pieces join the neighbouring language of the same stock with the nearest dialect
    let mut label = vec![u32::MAX; n];
    for (k, g) in out.iter().enumerate() { for &i in g { label[i] = k as u32; } }
    let means: Vec<[f32; D]> = out.iter().map(|g| mean_d(s, g)).collect();
    for (k, g) in out.iter().enumerate() {
        if g.len() >= lp.min_cells { continue; }
        let mut best: Option<(f32, u32)> = None;
        for &i in g {
            for e in links.start[i] as usize..links.start[i + 1] as usize {
                let j = links.to[e] as usize;
                let l = label[j];
                if l == u32::MAX || l == k as u32 || s.main[j] != s.main[i] { continue; }
                let dd = dist(&means[k], &means[l as usize]);
                if best.map(|b| dd < b.0).unwrap_or(true) { best = Some((dd, l)); }
            }
        }
        if let Some((_, l)) = best { for &i in g { label[i] = l; } }
    }
    // compact the labels
    let mut remap: HashMap<u32, u32> = HashMap::new();
    for l in label.iter_mut() {
        if *l == u32::MAX { continue; }
        let k = remap.len() as u32;
        *l = *remap.entry(*l).or_insert(k);
    }
    label
}

fn mean_d(s: &Snapshot, g: &[usize]) -> [f32; D] {
    let mut m = [0.0; D];
    let mut w = 0.0;
    for &i in g { let p = s.pop[i].max(1e-3); for k in 0..D { m[k] += s.d[i][k] * p; } w += p; }
    for k in 0..D { m[k] /= w.max(1e-9); }
    m
}

fn pieces(land: &Land, links: &Links, cells: &[usize]) -> Vec<Vec<usize>> {
    let mut inset: HashMap<usize, usize> = HashMap::new();
    for (k, &i) in cells.iter().enumerate() { inset.insert(i, k); }
    let mut seen = vec![false; cells.len()];
    let mut out = vec![];
    for s0 in 0..cells.len() {
        if seen[s0] { continue; }
        seen[s0] = true;
        let mut st = vec![cells[s0]];
        let mut piece = vec![];
        while let Some(i) = st.pop() {
            piece.push(i);
            for e in links.start[i] as usize..links.start[i + 1] as usize {
                let j = links.to[e] as usize;
                if let Some(&k) = inset.get(&j) { if !seen[k] { seen[k] = true; st.push(j); } }
            }
        }
        out.push(piece);
    }
    let _ = land;
    out
}

// ---------------------------------------------------------------- through time

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Lang {
    pub id: u32,
    pub stock: u16,
    pub born: i32,
    pub died: Option<i32>,
    pub parent: Option<u32>,
    /// how it began: "split" from its parent, "arrived" (a people's speech new
    /// to the area), "first" (there at the start), "stage" (its parent's own
    /// speech, changed by a whole language-width: Old English to Middle English)
    pub how: String,
    /// largest extent, km2, and when
    pub max_km2: f64,
    pub max_year: i32,
    /// largest population
    pub max_pop: f64,
    /// where it was at its largest (cell centroid)
    pub x: f32,
    pub y: f32,
    /// every century: (year, km2, pop)
    pub series: Vec<(i32, f32, f32)>,
}

#[derive(Serialize, Deserialize)]
pub struct History {
    pub params: LangParams,
    pub langs: Vec<Lang>,
    /// per snapshot: per cell, the language id (u32::MAX = nobody)
    pub labels: Vec<Vec<u32>>,
}

pub fn track(run: &Run, land: &Land, links: &Links, lp: &LangParams) -> History {
    let n = land.n;
    let mut langs: Vec<Lang> = vec![];
    let mut labels_out: Vec<Vec<u32>> = vec![];
    let mut label: Vec<u32> = vec![u32::MAX; n];
    let new_lang = |langs: &mut Vec<Lang>, stock: u16, year: i32, parent: Option<u32>, how: &str| -> u32 {
        let id = langs.len() as u32;
        langs.push(Lang { id, stock, born: year, died: None, parent, how: how.into(), max_km2: 0.0, max_year: year, max_pop: 0.0, x: 0.0, y: 0.0, series: vec![] });
        id
    };
    // each language's mean speech when it began (or began its current stage)
    let mut start_mean: HashMap<u32, [f32; D]> = HashMap::new();
    for (si, s) in run.snapshots.iter().enumerate() {
        let lived = |i: usize| s.main[i] != NONE && s.pop[i] > 0.0;
        if si == 0 {
            let local = find(land, links, s, lp);
            let mut map: HashMap<u32, u32> = HashMap::new();
            for i in 0..n {
                if local[i] == u32::MAX { continue; }
                let id = *map.entry(local[i]).or_insert_with(|| new_lang(&mut langs, s.main[i], s.year, None, "first"));
                label[i] = id;
            }
        } else {
            // 1. keep last century's language where the stock is the same
            for i in 0..n {
                if !lived(i) { label[i] = u32::MAX; continue; }
                if label[i] != u32::MAX && langs[label[i] as usize].stock != s.main[i] { label[i] = u32::MAX; }
            }
            // 2. places that changed hands: join a neighbouring language of their
            // stock if the dialect is close, else (once all are done) a new one
            for _ in 0..3 {
                let means = means_of(s, &label);
                let snapshot = label.clone();
                for i in 0..n {
                    if !lived(i) { continue; }
                    // candidates: own and neighbours' languages of the same stock
                    let mut best: Option<(f32, u32)> = None;
                    let own = snapshot[i];
                    let mut consider = |l: u32, bias: f32| {
                        if l == u32::MAX || langs[l as usize].stock != s.main[i] { return; }
                        if let Some(m) = means.get(&l) {
                            let dd = dist(&s.d[i], m) - bias;
                            if best.map(|b| dd < b.0).unwrap_or(true) { best = Some((dd, l)); }
                        }
                    };
                    consider(own, 0.02);
                    for e in links.start[i] as usize..links.start[i + 1] as usize {
                        let j = links.to[e] as usize;
                        if links.sea[e] && links.w[e] < 0.05 { continue; }
                        consider(snapshot[j], 0.0);
                    }
                    if let Some((dd, l)) = best { if dd < lp.radius || own == l { label[i] = l; } }
                }
            }
            // arrivals with no language near enough: new languages, grown by flood fill
            for i in 0..n {
                if !lived(i) || label[i] != u32::MAX { continue; }
                // parent: the nearest language of the same people (where the
                // speech came from), searched outward; none for a family's first
                // speakers at its homeland
                let parent = nearest_same_stock(links, &label, &langs, s.main[i], i, labels_out.last());
                let id = new_lang(&mut langs, s.main[i], s.year, parent, if parent.is_some() { "arrived" } else { "founded" });
                let mut st = vec![i];
                label[i] = id;
                while let Some(c) = st.pop() {
                    for e in links.start[c] as usize..links.start[c + 1] as usize {
                        let j = links.to[e] as usize;
                        if lived(j) && label[j] == u32::MAX && s.main[j] == s.main[i] && dist(&s.d[j], &s.d[i]) < lp.radius { label[j] = id; st.push(j); }
                    }
                }
            }
        }
        // 3. splits: a language whose dialects spread too far, or that fell in pieces
        let mut changed = true;
        let mut rounds = 0;
        while changed && rounds < 30 {
            changed = false;
            rounds += 1;
            let mut groups: HashMap<u32, Vec<usize>> = HashMap::new();
            for i in 0..n { if label[i] != u32::MAX { groups.entry(label[i]).or_default().push(i); } }
            // in id order: a HashMap's order changes from run to run, and new
            // languages take their ids in this order (same seed, same ids)
            let mut groups: Vec<(u32, Vec<usize>)> = groups.into_iter().collect();
            groups.sort_by_key(|g| g.0);
            for (id, g) in groups {
                let ps = pieces(land, links, &g);
                if ps.len() > 1 {
                    // the biggest piece keeps the language
                    let big = (0..ps.len()).max_by_key(|&k| ps[k].len()).unwrap();
                    for (k, piece) in ps.iter().enumerate() {
                        if k == big { continue; }
                        if piece.len() < lp.min_cells { continue; } // tiny: handled below
                        let stk = langs[id as usize].stock; let nid = new_lang(&mut langs, stk, s.year, Some(id), "split");
                        for &c in piece { label[c] = nid; }
                        changed = true;
                    }
                    continue;
                }
                // split only when a good part of the language is far from its
                // middle (the 90th percentile, and a margin above the radius, so a
                // language does not split and re-merge century after century)
                let mean = mean_d(s, &g);
                let mut ds: Vec<f32> = g.iter().map(|&i| dist(&s.d[i], &mean)).collect();
                ds.sort_by(|a, b| a.partial_cmp(b).unwrap());
                let far = ds[(ds.len() * 9) / 10];
                if far <= lp.radius * 0.8 || g.len() < 2 * lp.min_cells { continue; }
                let (ga, gb) = two_means(s, &g);
                if ga.len() < lp.min_cells || gb.len() < lp.min_cells { continue; }
                // ... or when it holds two clearly different halves
                let sep = dist(&mean_d(s, &ga), &mean_d(s, &gb));
                if far <= lp.radius * 1.3 && sep <= lp.radius * 1.6 { continue; }
                let (keep, away) = if ga.len() >= gb.len() { (ga, gb) } else { (gb, ga) };
                let _ = keep;
                let stk = langs[id as usize].stock; let nid = new_lang(&mut langs, stk, s.year, Some(id), "split");
                for &c in &away { label[c] = nid; }
                changed = true;
            }
        }
        // 4. tiny pieces and near-identical neighbours merge (repeatedly: a
        // chain of look-alike languages becomes one)
        for _ in 0..30 {
            let means = means_of(s, &label);
            let mut count: HashMap<u32, usize> = HashMap::new();
            for &l in &label { if l != u32::MAX { *count.entry(l).or_default() += 1; } }
            let mut into: HashMap<u32, u32> = HashMap::new();
            for i in 0..n {
                let l = label[i];
                if l == u32::MAX || into.contains_key(&l) { continue; }
                for e in links.start[i] as usize..links.start[i + 1] as usize {
                    let j = links.to[e] as usize;
                    let m = label[j];
                    if m == u32::MAX || m == l || langs[m as usize].stock != langs[l as usize].stock { continue; }
                    let small = count[&l] < lp.min_cells;
                    let close = dist(&means[&l], &means[&m]) < lp.radius * 0.35;
                    if (small || close) && (count[&l], l) < (count[&m], m) && !into.contains_key(&m) { into.insert(l, m); break; }
                }
            }
            if into.is_empty() { break; }
            for l in label.iter_mut() { if let Some(&m) = into.get(l) { *l = m; } }
        }
        // 5. stages: a language whose speech has moved a whole language-width
        // from where it was when it began is a new stage of itself (Latin to
        // Old French, Old English to Middle English): the old one ends, its
        // successor carries on with how = "stage"
        if lp.stage > 0.0 {
            let means = means_of(s, &label);
            let mut renamed: HashMap<u32, u32> = HashMap::new();
            let mut ids: Vec<u32> = means.keys().copied().collect();
            ids.sort();
            for l in ids {
                let m = means[&l];
                match start_mean.get(&l) {
                    None => { start_mean.insert(l, m); }
                    Some(st) if dist(st, &m) > lp.radius * lp.stage => {
                        let stk = langs[l as usize].stock;
                        let nid = new_lang(&mut langs, stk, s.year, Some(l), "stage");
                        start_mean.insert(nid, m);
                        renamed.insert(l, nid);
                    }
                    _ => {}
                }
            }
            for l in label.iter_mut() { if let Some(&m) = renamed.get(l) { *l = m; } }
        }
        // 6. bookkeeping: deaths, extents
        let mut alive: HashMap<u32, (f64, f64, f64, f64)> = HashMap::new();
        for i in 0..n {
            let l = label[i];
            if l == u32::MAX { continue; }
            let km = land.km2[i] as f64;
            let e = alive.entry(l).or_default();
            e.0 += km; e.1 += s.pop[i] as f64; e.2 += land.x[i] as f64 * km; e.3 += land.y[i] as f64 * km;
        }
        for lg in langs.iter_mut() {
            if lg.died.is_some() { continue; }
            match alive.get(&lg.id) {
                None => lg.died = Some(s.year),
                Some(&(km, pop, sx, sy)) => {
                    lg.series.push((s.year, km as f32, pop as f32));
                    if km > lg.max_km2 { lg.max_km2 = km; lg.max_year = s.year; lg.x = (sx / km) as f32; lg.y = (sy / km) as f32; }
                    if pop > lg.max_pop { lg.max_pop = pop; }
                }
            }
        }
        labels_out.push(label.clone());
    }
    History { params: lp.clone(), langs, labels: labels_out }
}

fn means_of(s: &Snapshot, label: &[u32]) -> HashMap<u32, [f32; D]> {
    let mut acc: HashMap<u32, ([f32; D], f32)> = HashMap::new();
    for i in 0..label.len() {
        let l = label[i];
        if l == u32::MAX { continue; }
        let p = s.pop[i].max(1e-3);
        let e = acc.entry(l).or_insert(([0.0; D], 0.0));
        for k in 0..D { e.0[k] += s.d[i][k] * p; }
        e.1 += p;
    }
    acc.into_iter().map(|(l, (m, w))| (l, m.map(|v| v / w.max(1e-9)))).collect()
}

fn two_means(s: &Snapshot, g: &[usize]) -> (Vec<usize>, Vec<usize>) {
    let mean = mean_d(s, g);
    let a = *g.iter().max_by(|&&x, &&y| dist(&s.d[x], &mean).partial_cmp(&dist(&s.d[y], &mean)).unwrap()).unwrap();
    let b = *g.iter().max_by(|&&x, &&y| dist(&s.d[x], &s.d[a]).partial_cmp(&dist(&s.d[y], &s.d[a])).unwrap()).unwrap();
    let (mut ca, mut cb) = (s.d[a], s.d[b]);
    let mut ga = vec![];
    let mut gb = vec![];
    for _ in 0..8 {
        ga.clear(); gb.clear();
        for &i in g { if dist(&s.d[i], &cb) < dist(&s.d[i], &ca) { gb.push(i) } else { ga.push(i) } }
        if ga.is_empty() || gb.is_empty() { break; }
        ca = mean_d(s, &ga);
        cb = mean_d(s, &gb);
    }
    (ga, gb)
}

fn nearest_same_stock(links: &Links, label: &[u32], langs: &[Lang], stock: u16, start: usize, prev: Option<&Vec<u32>>) -> Option<u32> {
    let mut seen = std::collections::HashSet::new();
    let mut q = std::collections::VecDeque::new();
    q.push_back((start, 0u32));
    seen.insert(start);
    while let Some((i, d)) = q.pop_front() {
        for lab in [Some(label), prev.map(|p| p.as_slice())].into_iter().flatten() {
            let l = lab[i];
            if l != u32::MAX && langs[l as usize].stock == stock { return Some(l); }
        }
        if d >= 40 { continue; }
        for e in links.start[i] as usize..links.start[i + 1] as usize {
            let j = links.to[e] as usize;
            if seen.insert(j) { q.push_back((j, d + 1)); }
        }
    }
    None
}
