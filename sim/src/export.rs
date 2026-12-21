//! What a run leaves behind for DJ and the app, in data/sim/<run>/ (a new
//! folder: nothing else in data/ is touched).
//!
//!   languages.json   every language the run found that lasted (dates, parent,
//!                    family, where, how big; the chart language it became, if any)
//!   contact.json     dated contact between languages, century by century, as
//!                    small loan batches (substrate, superstrate, neighbours)
//!   canon-dates.json for each chart language the run matched: the run's dates
//!                    beside the chart's, as proposals for DJ to approve
//!   maps/<year>.png  labelled maps, every 500 years and at the key years

use crate::chart::{Chart, Targets};
use crate::grid::*;
use crate::langs::History;
use crate::sim::{Links, Run, NONE};
use anyhow::Result;
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};

/// A language worth listing: more than a flicker at a frontier.
pub fn notable(h: &History, id: u32) -> bool {
    let l = &h.langs[id as usize];
    let life = l.died.unwrap_or(crate::sim::END + 100) - l.born;
    l.max_km2 >= 8000.0 && (life >= 300 || l.died.is_none())
}

/// One-to-one matches between the run's languages and the chart's, from DJ's maps.
///
/// A chart language goes to the run language that holds most of its PEOPLE on
/// DJ's map in that year (with a small floor per km2, so empty land still
/// counts a little and ties on empty land go by area). By area alone, a
/// language DJ painted over a vast thinly peopled land as well as its homeland
/// went to whatever held the empty land: Emaran (8.3 M km2 on his 1765 map,
/// 7.7 M of it nearly empty, x 380) went to a line of 31,000 speakers there,
/// while the 9.8 M speakers in Emara itself were left an invented name.
pub fn matches(land: &Land, h: &History, run: &Run, t: &Targets) -> HashMap<u32, u32> {
    matches_by(land, h, run, t, true)
}

use crate::sim::MATCH_FLOOR;

/// A run language matches a chart language only if at least this share of
/// its weight (people, see MATCH_FLOOR) lies on DJ's drawing of it.
pub const MATCH_MIN_SHARE: f64 = 0.05;

/// by_people = false is the old matching by area alone (kept to compare).
pub fn matches_by(land: &Land, h: &History, run: &Run, t: &Targets, by_people: bool) -> HashMap<u32, u32> {
    let mut out: HashMap<u32, u32> = HashMap::new(); // run lang -> chart lang
    for (yr, tgt) in [(1765, &t.commoners1765), (1560, &t.ayuma1565)] {
        let Some(k) = run.snapshots.iter().position(|s| s.year == yr) else { continue };
        let lab = &h.labels[k];
        let pop = &run.snapshots[k].pop;
        let mut ov: HashMap<(u32, u32), f64> = HashMap::new();
        for i in 0..land.n {
            if tgt[i] != u32::MAX && lab[i] != u32::MAX {
                let km = land.km2[i] as f64;
                let w = if by_people { pop[i].max(0.0) as f64 + MATCH_FLOOR * km } else { km };
                *ov.entry((lab[i], tgt[i])).or_default() += w;
            }
        }
        // each run language's whole weight that year: a language almost all of
        // whose people live outside DJ's drawing of a chart language is not
        // that language (20 Dec 2026: the 7.9 M km2 language of the Nia colony
        // was named Isarian for the 24 pixels of Isarian DJ painted at its tip)
        let mut whole: HashMap<u32, f64> = HashMap::new();
        for i in 0..land.n {
            if lab[i] == u32::MAX { continue; }
            let km = land.km2[i] as f64;
            *whole.entry(lab[i]).or_default() += if by_people { pop[i].max(0.0) as f64 + MATCH_FLOOR * km } else { km };
        }
        let mut pairs: Vec<_> = ov.into_iter().filter(|((r, _), w)| *w >= MATCH_MIN_SHARE * whole.get(r).copied().unwrap_or(0.0)).collect();
        // biggest first; ties by ids, so the same run gives the same matches
        pairs.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap().then(a.0.cmp(&b.0)));
        let taken: std::collections::HashSet<u32> = out.values().cloned().collect();
        let mut used_c = taken;
        for ((r, c), _) in pairs {
            if out.contains_key(&r) || used_c.contains(&c) { continue; }
            out.insert(r, c);
            used_c.insert(c);
        }
    }
    out
}

pub fn nearest_city(cities: &[(String, String, usize, usize, bool)], x: f32, y: f32) -> String {
    cities
        .iter()
        .min_by(|a, b| {
            let da = (a.2 as f32 - x).powi(2) + (a.3 as f32 - y).powi(2);
            let db = (b.2 as f32 - x).powi(2) + (b.3 as f32 - y).powi(2);
            da.partial_cmp(&db).unwrap()
        })
        .map(|c| c.0.clone())
        .unwrap_or_default()
}

pub fn write(name: &str, run: &Run, h: &History, land: &Land, links: &Links, chart: &Chart, t: &Targets) -> Result<()> {
    let dir = out_dir().join(name);
    std::fs::create_dir_all(dir.join("maps"))?;
    let cities = crate::config::cities()?;
    // in id order throughout, so the same run always exports the same files
    let m: std::collections::BTreeMap<u32, u32> = matches(land, h, run, t).into_iter().collect();
    // a name for every listed language: the chart's, else "Pre-<chart>" for an
    // ancestor of a chart language, else a placeholder from the nearest canon town
    let mut names: HashMap<u32, (String, &'static str)> = HashMap::new();
    // the chart language whose line each run language belongs to
    let mut line_of: HashMap<u32, u32> = m.iter().map(|(&a, &b)| (a, b)).collect();
    for (&r, &c) in &m { names.insert(r, (chart.langs[c as usize].name.clone(), "chart")); }
    for (&r, &c) in &m {
        let mut p = h.langs[r as usize].parent;
        while let Some(pp) = p {
            if names.contains_key(&pp) { break; }
            names.insert(pp, (format!("Pre-{}", chart.langs[c as usize].name), "ancestor"));
            line_of.insert(pp, c);
            p = h.langs[pp as usize].parent;
        }
    }
    // how much of its life Andah's historians could see each language
    let mut seen: HashMap<u32, (u32, u32)> = HashMap::new();
    for (k, s) in run.snapshots.iter().enumerate() {
        let mut this: HashMap<u32, bool> = HashMap::new();
        for (i, &l) in h.labels[k].iter().enumerate() {
            if l == u32::MAX { continue; }
            let e = this.entry(l).or_insert(false);
            if s.known[i] { *e = true; }
        }
        for (l, kn) in this { let e = seen.entry(l).or_default(); e.0 += 1; if kn { e.1 += 1; } }
    }
    // Accents (DJ, 18 Dec 2026): in 1765, as on Earth in 2015, a state's people
    // learn its national language, and what differs inside it are accents.
    // A living language lying mostly (60%+) inside one state, of the same
    // family as that state's biggest language, is an accent of it. Languages
    // of other families stay languages (minorities like Basque).
    let mut accent_of: HashMap<u32, u32> = HashMap::new();
    {
        let fr: crate::prep::Frames = crate::prep::load("frames.bin")?;
        let last = run.snapshots.len() - 1;
        let s = &run.snapshots[last];
        let lab = &h.labels[last];
        if let Some(f) = fr.frames.iter().filter(|f| f.year <= s.year).last() {
            // how long each language's land has been under states: accents are
            // for developed (long-civilised) land; elsewhere a language inside a
            // state stays a language (DJ: less developed regions keep theirs)
            let mut mat: HashMap<u32, (f64, f64)> = HashMap::new();
            for i in 0..land.n {
                if lab[i] == u32::MAX { continue; }
                let e = mat.entry(lab[i]).or_default();
                e.0 += land.km2[i] as f64 * crate::sim::development(s.civ_years[i], s.settled_years[i], &run.params) as f64;
                e.1 += land.km2[i] as f64;
            }
            let mature = |l: u32| mat.get(&l).map(|e| e.0 / e.1 >= 0.6).unwrap_or(false);
            let mut in_pol: HashMap<(u32, u16), f64> = HashMap::new();
            let mut area: HashMap<u32, f64> = HashMap::new();
            let mut pop_in: HashMap<(u16, u32), f64> = HashMap::new();
            for i in 0..land.n {
                let l = lab[i];
                if l == u32::MAX { continue; }
                *area.entry(l).or_default() += land.km2[i] as f64;
                let pi = f.polity[i];
                if pi == 0 || f.polities[pi as usize - 1].kind != crate::prep::Kind::Civ { continue; }
                *in_pol.entry((l, pi)).or_default() += land.km2[i] as f64;
                *pop_in.entry((pi, l)).or_default() += s.pop[i] as f64;
            }
            let mut national: HashMap<u16, (u32, f64)> = HashMap::new();
            for (&(pi, l), &p) in &pop_in {
                let e = national.entry(pi).or_insert((l, -1.0));
                if p > e.1 { *e = (l, p); }
            }
            let fam = |l: u32| run.stocks[h.langs[l as usize].stock as usize].family;
            for (&(l, pi), &km) in &in_pol {
                if km < 0.6 * area[&l] { continue; }
                let Some(&(nat, _)) = national.get(&pi) else { continue };
                if nat != l && fam(nat).is_some() && fam(nat) == fam(l) && mature(l) { accent_of.insert(l, nat); }
            }
        }
    }
    // Colonies (DJ, 20 Dec 2026; sim/src/colonies.rs): a colony speaks its
    // colonisers' language. Independent before colonies::BRANCH_BEFORE, it
    // branches into its own daughter at independence ("America in 1777");
    // later, or still a colony, it stays a colonial variety of the mother's
    // language, never a language with an invented name. Only run languages of
    // the mother's family on land DJ's 1765 map paints with the mother's
    // language (or a chart daughter of it) count: natives keep theirs (DJ's
    // Ayuma under Emara's rule, 1630-1700, speaks Zhanshe and its kin).
    let mut over: HashMap<u32, Value> = HashMap::new(); // fields that replace the run's (born, parent, how)
    let mut colony_of: HashMap<u32, String> = HashMap::new();
    let mut varieties: HashMap<u32, Value> = HashMap::new(); // a colonial language's varieties by owner, where the colony changed owners
    let colonies_json;
    {
        let fr: crate::prep::Frames = crate::prep::load("frames.bin")?;
        let homes = crate::sim::home_masses(land, &fr);
        let cs = crate::colonies::build(land, &fr, &homes)?;
        let last = run.snapshots.len() - 1;
        let lab = &h.labels[last];
        let frame_at = |y: i32| fr.frames.iter().filter(|f| f.year <= y).last();
        // the mother's capital in a year: the most populous cell of the mother
        // country (DJ's 1765 outline), else of its civilisation's land at home
        let capital = |c: &crate::colonies::Colony, y: i32, k: usize| -> Option<usize> {
            let pop = &run.snapshots[k].pop;
            let best = |it: &mut dyn Iterator<Item = usize>| it.max_by(|&a, &b| pop[a].partial_cmp(&pop[b]).unwrap().then(b.cmp(&a)));
            if !c.mother_cells.is_empty() { return best(&mut c.mother_cells.iter().map(|&i| i as usize)); }
            let f = frame_at(y)?;
            let civ = c.mother_civ;
            best(&mut (0..land.n).filter(|&i| f.polity[i] != 0 && f.polities[f.polity[i] as usize - 1].civ == civ && land.mass[i] == homes[civ as usize]))
        };
        let snap_le = |y: i32| run.snapshots.iter().rposition(|s| s.year <= y).unwrap_or(0);
        let fam = |l: u32| run.stocks[h.langs[l as usize].stock as usize].family;
        // colonies of one mother on one landmass, all branching or all not,
        // are one people (Gaeiya and its smaller neighbours; the middle
        // continent's states): a group, named after its biggest tagged state
        // (cs is biggest first)
        let mut gkey: Vec<(String, bool, u32)> = vec![];
        let mut grp = vec![0usize; cs.len()];
        let mut reps: Vec<usize> = vec![];
        for (ci, c) in cs.iter().enumerate() {
            let big = *c.cells.iter().max_by_key(|&&i| (land.mass_cells[land.mass[i as usize] as usize], std::cmp::Reverse(i))).unwrap() as usize;
            let key = (c.mother_name.clone(), c.branch, land.mass[big]);
            match gkey.iter().position(|k| *k == key) {
                Some(g) => grp[ci] = g,
                None => { grp[ci] = gkey.len(); gkey.push(key); reps.push(ci); }
            }
        }
        for (gi, r) in reps.iter_mut().enumerate() {
            if let Some(ci) = (0..cs.len()).find(|&ci| grp[ci] == gi && cs[ci].joined.is_none()) { *r = ci; }
        }
        // which group, and which colony, each 1765 cell belongs to
        let mut cell_col = vec![usize::MAX; land.n];
        let mut cell_ci = vec![usize::MAX; land.n];
        for (ci, c) in cs.iter().enumerate() { for &i in &c.cells { cell_col[i as usize] = grp[ci]; cell_ci[i as usize] = ci; } }
        // per group: the colonisers' language. That is the chart language DJ's
        // 1765 map paints over most of the colony which he also paints in the
        // mother country (or a chart daughter of one painted there): Emaran in
        // Gaeiya, Alqiran (spoken in Taval) on the middle continent. Where the
        // colony's land is painted with no language of the mother country, the
        // natives kept theirs (Ayuma under Emara) and nothing is changed.
        let rev: HashMap<u32, u32> = m.iter().map(|(&r, &c)| (c, r)).collect();
        let mut info: Vec<Option<(u32, usize, String)>> = vec![]; // (run lang, chart lang, chart name)
        // per group, per owner (colonies change owners, DJ 20 Dec 2026): the
        // same, for the mother of each period; the last is info's
        let mut pinfo: Vec<Vec<Option<(u32, usize, String)>>> = vec![];
        let mother_info = |gi: usize, mother_cells: &Vec<u32>, mother_civ: i32, mother_lang: &Option<String>, final_owner: bool| -> Option<(u32, usize, String)> {
            let home: Vec<usize> = if !mother_cells.is_empty() { mother_cells.iter().map(|&i| i as usize).collect() } else {
                let f = fr.frames.last().unwrap();
                (0..land.n).filter(|&i| f.polity[i] != 0 && f.polities[f.polity[i] as usize - 1].civ == mother_civ && land.mass[i] == homes[mother_civ as usize]).collect()
            };
            let mut at_home: HashMap<u32, usize> = HashMap::new();
            for &i in &home { if t.commoners1765[i] != u32::MAX { *at_home.entry(t.commoners1765[i]).or_default() += 1; } }
            let spoken: std::collections::BTreeSet<usize> = at_home.iter().filter(|(_, &n)| n * 20 >= home.len().max(1)).map(|(&c, _)| c as usize).collect();
            let (mut tot, mut votes): (usize, BTreeMap<usize, usize>) = (0, BTreeMap::new());
            for i in 0..land.n {
                if cell_col[i] != gi { continue; }
                tot += 1;
                let tc = t.commoners1765[i];
                if tc == u32::MAX { continue; }
                if let Some(&sp) = chart.ancestors(tc as usize).iter().find(|a| spoken.contains(a)) { *votes.entry(sp).or_default() += 1; }
            }
            if std::env::var("COLONY_DEBUG").map_or(false, |v| v == cs[reps[gi]].name) {
                let mut pic: BTreeMap<String, usize> = BTreeMap::new();
                for i in 0..land.n { if cell_col[i] == gi && t.commoners1765[i] != u32::MAX { *pic.entry(chart.langs[t.commoners1765[i] as usize].name.clone()).or_default() += 1; } }
                let mut pv: Vec<_> = pic.into_iter().collect(); pv.sort_by(|a, b| b.1.cmp(&a.1));
                eprintln!("{}: mother {} cells {} spoken at home {:?} votes {:?} painted {:?}", cs[reps[gi]].name, mother_civ, tot, spoken.iter().map(|&c| chart.langs[c].name.clone()).collect::<Vec<_>>(), votes.iter().map(|(&c, n)| (chart.langs[c].name.clone(), *n)).collect::<Vec<_>>(), &pv[..pv.len().min(6)]);
            }
            let voted = votes.iter().max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(a.0))).filter(|(_, &n)| n * 4 >= tot).map(|(&cl, _)| cl);
            // an earlier owner whose own land is gone by 1765 (Kuwana): its
            // civilisation's chart language, where the run has it
            let voted = voted.or_else(|| if final_owner { None } else { mother_lang.as_ref().and_then(|l| chart.index.get(l)).map(|&i| i) });
            let v = voted.and_then(|cl| {
                // its run language: the one matched to it, else the one at its most populous cell at home
                let pop = &run.snapshots[last].pop;
                let rl = rev.get(&(cl as u32)).copied().or_else(|| home.iter().copied().filter(|&i| t.commoners1765[i] == cl as u32 && lab[i] != u32::MAX).max_by(|&a, &b| pop[a].partial_cmp(&pop[b]).unwrap().then(b.cmp(&a))).map(|i| lab[i]))?;
                Some((rl, cl, chart.langs[cl].name.clone()))
            });
            v
        };
        for (gi, &ri) in reps.iter().enumerate() {
            let c = &cs[ri];
            info.push(mother_info(gi, &c.mother_cells, c.mother_civ, &c.mother_lang, true));
            pinfo.push(c.owners.iter().enumerate().map(|(k, o)| if k + 1 == c.owners.len() { info[gi].clone() } else { mother_info(gi, &o.mother_cells, o.mother_civ, &o.mother_lang, false) }).collect());
        }
        // each run language's colony: where it was at its largest (1765 for the living)
        let mut members: Vec<Vec<u32>> = vec![vec![]; reps.len()];
        for l in &h.langs {
            if !(notable(h, l.id) || names.contains_key(&l.id)) { continue; }
            if matches!(names.get(&l.id).map(|n| n.1), Some("chart") | Some("ancestor")) { continue; }
            let k = if l.died.is_none() { last } else { run.snapshots.iter().position(|s| s.year == l.max_year).unwrap_or_else(|| snap_le(l.died.unwrap() - 1)) };
            let (mut tot, mut per): (f64, HashMap<usize, (f64, f64)>) = (0.0, HashMap::new());
            for i in 0..land.n {
                if h.labels[k][i] != l.id { continue; }
                let km = land.km2[i] as f64;
                tot += km;
                let ci = cell_col[i];
                if ci == usize::MAX { continue; }
                let Some((_, mc, _)) = &info[ci] else { continue };
                let e = per.entry(ci).or_default();
                e.0 += km;
                let tc = t.commoners1765[i];
                if tc != u32::MAX && chart.ancestors(tc as usize).contains(mc) { e.1 += km; }
            }
            if std::env::var("COLONY_DEBUG").map_or(false, |v| v.split(',').any(|x| x == l.id.to_string())) {
                eprintln!("sim-{}: tot {:.0} per group {:?}", l.id, tot, per.iter().map(|(g, v)| (cs[reps[*g]].name.clone(), v.0.round(), v.1.round(), info[*g].as_ref().map(|x| x.2.clone()))).collect::<Vec<_>>());
            }
            let Some((&ci, &(km, line))) = per.iter().max_by(|a, b| a.1 .0.partial_cmp(&b.1 .0).unwrap().then(b.0.cmp(a.0))) else { continue };
            if km < 0.6 * tot || line < 0.5 * km { continue; }
            let (mrun, _, _) = info[ci].as_ref().unwrap();
            if l.id == *mrun || fam(l.id).is_none() || fam(l.id) != fam(*mrun) { continue; }
            // spoken there in its colonial age or after
            if l.died.map_or(false, |d| d <= cs[reps[ci]].from) { continue; }
            members[ci].push(l.id);
        }
        let pop_last: HashMap<u32, f64> = { let mut m = HashMap::new(); for i in 0..land.n { if lab[i] != u32::MAX { *m.entry(lab[i]).or_insert(0.0) += run.snapshots[last].pop[i] as f64; } } m };
        let mut col_out = vec![];
        let mut done: HashMap<usize, (Vec<u32>, Option<u32>)> = HashMap::new();
        for (gi, &ri) in reps.iter().enumerate() {
            let c = &cs[ri];
            let Some((mrun, _, mname)) = info[gi].clone() else { continue };
            let mut ms = members[gi].clone();
            ms.sort();
            let living: Vec<u32> = ms.iter().copied().filter(|&l| h.langs[l as usize].died.is_none()).collect();
            let daughter = if c.branch {
                living.iter().copied().max_by(|a, b| pop_last.get(a).unwrap_or(&0.0).partial_cmp(pop_last.get(b).unwrap_or(&0.0)).unwrap().then(b.cmp(a)))
            } else { None };
            let colonial = format!("Colonial {mname}");
            // the variety follows the mother of the time: the owner when the
            // language was last spoken (living: the last owner)
            let owners = &c.owners;
            let owner_at = |lg: &crate::langs::Lang| -> usize {
                let y = lg.died.map_or(i32::MAX, |d| d - 1);
                owners.iter().rposition(|o| o.from <= y).unwrap_or(0)
            };
            let variety_of = |k: usize| -> (u32, String) {
                match pinfo[gi].get(k).and_then(|p| p.as_ref()) { Some((r, _, n)) => (*r, format!("Colonial {n}")), None => (mrun, colonial.clone()) }
            };
            // the daughter dates from the independence of the colony holding most of it, and is named after it
            let dc = daughter.and_then(|d| {
                let mut n: BTreeMap<usize, usize> = BTreeMap::new();
                for i in 0..land.n { if lab[i] == d && cell_ci[i] != usize::MAX && cs[cell_ci[i]].independence.is_some() { *n.entry(cell_ci[i]).or_default() += 1; } }
                n.iter().max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(a.0))).map(|(&ci, _)| ci)
            }).unwrap_or(ri);
            let dcol = &cs[dc];
            let own = format!("{} {}", if dcol.joined.is_some() { &c.name } else { &dcol.name }, mname);
            for &l in &ms {
                let lg = &h.langs[l as usize];
                colony_of.insert(l, c.name.clone());
                let (vrun, colonial) = variety_of(owner_at(lg));
                if owners.len() > 1 && (0..owners.len()).any(|k| variety_of(k).1 != variety_of(0).1) {
                    varieties.insert(l, json!(owners.iter().enumerate().map(|(k, o)| { let (r, n) = variety_of(k); json!({"name": n, "mother": o.mother_name, "motherRunLanguage": format!("sim-{r}"), "from": if k == 0 { Value::Null } else { json!(o.from) }, "until": o.until}) }).collect::<Vec<_>>()));
                }
                match (dcol.independence, daughter) {
                    (Some(ind), Some(d)) => {
                        if lg.died.map_or(false, |x| x <= ind) {
                            names.insert(l, (colonial.clone(), "colonial"));
                        } else if l == d {
                            names.insert(l, (own.clone(), "colonial"));
                            // the mother's language as it was then: its own line in the run
                            let mut parent = Some(mrun);
                            while let Some(p) = parent { if h.langs[p as usize].born <= ind { break; } parent = h.langs[p as usize].parent; }
                            if parent.is_none() { let k = snap_le(ind); parent = capital(c, ind, k).map(|cap| h.labels[k][cap]).filter(|&p| p != u32::MAX); }
                            over.insert(l, json!({"born": ind, "parent": parent.map(|p| format!("sim-{p}")), "how": "colony", "runBorn": lg.born, "runParent": lg.parent.map(|p| format!("sim-{p}"))}));
                        } else if lg.died.is_none() {
                            names.insert(l, (own.clone(), "colonial"));
                            accent_of.insert(l, d);
                        } else {
                            names.insert(l, (format!("Early {own}"), "colonial"));
                        }
                    }
                    _ => {
                        names.insert(l, (colonial.clone(), "colonial"));
                        if lg.died.is_none() { accent_of.insert(l, vrun); }
                    }
                }
            }
            done.insert(gi, (ms, daughter));
        }
        // a living language the accent rule already makes an accent of a
        // colonial language (inside the same state, same family) is that
        // language's accent, and goes by its name, not an invented one
        let col_ids: std::collections::HashSet<u32> = done.values().flat_map(|(ms, _)| ms.iter().copied()).collect();
        let mut extra = vec![];
        for (&l, &a) in accent_of.iter() {
            if !col_ids.contains(&a) || col_ids.contains(&l) { continue; }
            if !matches!(names.get(&l).map(|n| n.1), None | Some("invented") | Some("placeholder")) { continue; }
            if fam(l) != fam(a) { continue; }
            extra.push((l, a));
        }
        extra.sort();
        for (l, a) in extra {
            let target = accent_of.get(&a).copied().unwrap_or(a);
            let nm = names[&a].0.clone();
            names.insert(l, (nm, "colonial"));
            if let Some(cn) = colony_of.get(&a).cloned() { colony_of.insert(l, cn); }
            if col_ids.contains(&target) { accent_of.insert(l, target); }
        }
        for (ci, c) in cs.iter().enumerate() {
            let gi = grp[ci];
            let mut entry = crate::colonies::to_json(std::slice::from_ref(c))["colonies"][0].clone();
            entry["group"] = json!(cs[reps[gi]].name);
            if let Some((_, _, mname)) = &info[gi] { entry["motherLanguage1765"] = json!(mname); }
            if reps[gi] == ci {
                if let Some((ms, d)) = done.get(&gi) {
                    entry["languages"] = json!(ms.iter().map(|l| format!("sim-{l}")).collect::<Vec<_>>());
                    entry["daughter"] = json!(d.map(|d| format!("sim-{d}")));
                }
                if let Some((mrun, _, _)) = &info[gi] { entry["motherRunLanguage"] = json!(format!("sim-{mrun}")); }
                if c.owners.len() > 1 { entry["ownerVarieties"] = json!(pinfo[gi].iter().map(|p| p.as_ref().map(|(r, _, n)| json!({"variety": format!("Colonial {n}"), "runLanguage": format!("sim-{r}")}))).collect::<Vec<_>>()); }
            }
            col_out.push(entry);
        }
        let mut cj = crate::colonies::to_json(&cs);
        cj["colonies"] = json!(col_out);
        colonies_json = cj;
    }
    std::fs::write(dir.join("colonies.json"), crate::jsonord::to_string_pretty(&colonies_json)?)?;
    // invented names (see Namer) for listed languages that have no chart name
    if let Some(mut namer) = Namer::load() {
        // chart languages the run placed, with words, by family
        let mut anchors: Vec<(usize, f32, f32, String)> = vec![];
        for (&r, &c) in &m {
            let id = &chart.langs[c as usize].id;
            if !namer.words.contains_key(id) { continue; }
            if let Some(f) = run.stocks[h.langs[r as usize].stock as usize].family { anchors.push((f, h.langs[r as usize].x, h.langs[r as usize].y, id.clone())); }
        }
        let mut todo: Vec<&crate::langs::Lang> = h.langs.iter().filter(|l| !names.contains_key(&l.id) && (notable(h, l.id) || (l.max_km2 >= 50_000.0))).collect();
        todo.sort_by(|a, b| b.max_km2.partial_cmp(&a.max_km2).unwrap().then(a.id.cmp(&b.id)));
        for l in todo {
            let Some(f) = run.stocks[l.stock as usize].family else { continue };
            let Some(rel) = anchors.iter().filter(|a| a.0 == f).min_by(|a, b| ((a.1 - l.x).powi(2) + (a.2 - l.y).powi(2)).partial_cmp(&((b.1 - l.x).powi(2) + (b.2 - l.y).powi(2))).unwrap()) else { continue };
            let g = land.of_grid[(l.y.round() as usize).min(crate::grid::GH - 1) * crate::grid::GW + (l.x.round() as usize).min(crate::grid::GW - 1)];
            let place = if g == u32::MAX { "earth" } else { place_gloss(land, g as usize) };
            if let Some(n) = namer.name(&rel.3, place, l.id as u64) { names.insert(l.id, (n, "invented")); }
        }
    }
    let mut list = vec![];
    for l in &h.langs {
        if !notable(h, l.id) && !names.contains_key(&l.id) { continue; }
        let stock = &run.stocks[l.stock as usize];
        let (nm, src) = names.get(&l.id).cloned().unwrap_or_else(|| (format!("{} speech", nearest_city(&cities, l.x, l.y)), "placeholder"));
        // how much of its life Andah's historians could see it (inside a named state)
        let known = seen.get(&l.id).map(|&(a, b)| b as f32 / a.max(1) as f32).unwrap_or(0.0);
        list.push(json!({
            "id": format!("sim-{}", l.id),
            "name": nm,
            "nameFrom": src,
            "chartId": m.get(&l.id).map(|&c| chart.langs[c as usize].id.clone()),
            "family": stock.family.map(|f| run.families[f].clone()),
            "people": if stock.family.is_none() { Some(stock.name.clone()) } else { None },
            "born": over.get(&l.id).map(|o| o["born"].clone()).unwrap_or(json!(l.born)),
            "died": l.died,
            "parent": over.get(&l.id).map(|o| o["parent"].clone()).unwrap_or(json!(l.parent.map(|p| format!("sim-{p}")))),
            "how": over.get(&l.id).map(|o| o["how"].clone()).unwrap_or(json!(l.how)),
            "runBorn": over.get(&l.id).map(|o| o["runBorn"].clone()),
            "runParent": over.get(&l.id).map(|o| o["runParent"].clone()),
            "colony": colony_of.get(&l.id),
            "colonyVarieties": varieties.get(&l.id),
            "maxKm2": l.max_km2.round(),
            "maxYear": l.max_year,
            "maxSpeakers": l.max_pop.round(),
            "x": l.x, "y": l.y,
            "knownToHistorians": (known * 100.0).round() / 100.0,
            "accentOf": accent_of.get(&l.id).map(|n| format!("sim-{n}")),
        }));
    }
    std::fs::write(dir.join("languages.json"), crate::jsonord::to_string(&json!({
        "_readme": "Languages found by the simulation (sim/). x, y on the 1000 x 500 grid. 'how': split from its parent, arrived (a people's speech new to the area), first (there at the start). 'knownToHistorians': share of its centuries spent inside a named state on DJ's maps. Names: 'chart' = matched to DJ's chart language on his maps; 'ancestor' = the run's ancestor of one; 'invented' = made from two words (the kind of land it sat on, and 'man', 'tongue', 'say', 'mouth' or 'name') in its nearest living chart relative, from data/views.json, so a lost language sounds like its family; 'placeholder' = the nearest canon town (older peoples outside DJ's families). 'accentOf' (living languages only): in 1765 this is an accent of that state's national language, not a separate language (DJ: a modern country has one language with accents).",
        "run": name,
        "params": run.params,
        "languages": list,
    }))?)?;

    // contact, aggregated: (century, to language, from stock, kind)
    let mut agg: HashMap<(i32, u32, u16, u8), (f64, usize)> = HashMap::new();
    let snap_of: HashMap<i32, usize> = run.snapshots.iter().enumerate().map(|(k, s)| (s.year, k)).collect();
    for c in &run.contact {
        let cy = c.year - (c.year - crate::sim::START).rem_euclid(100);
        let Some(&k) = snap_of.get(&cy) else { continue };
        let li = land.of_grid[c.y as usize * GW + c.x as usize];
        if li == u32::MAX { continue; }
        let to = h.labels[k][li as usize];
        if to == u32::MAX { continue; }
        let e = agg.entry((cy, to, c.from, c.kind)).or_insert((0.0, li as usize));
        e.0 += c.weight as f64;
    }
    // the giving language: the nearest place where the giving stock is spoken
    let mut batches = vec![];
    for ((cy, to, from_stock, kind), (wt, cell)) in agg {
        if wt < 20_000.0 { continue; }
        let k = snap_of[&cy];
        let s = &run.snapshots[k];
        let from = nearest_lang(land, links, &h.labels[k], &s.main, cell, from_stock);
        let Some(from) = from else { continue };
        if from == to { continue; }
        batches.push(json!({
            "year": cy,
            "until": cy + 100,
            "from": format!("sim-{from}"),
            "to": format!("sim-{to}"),
            "fromName": names.get(&from).map(|n| n.0.clone()),
            "toName": names.get(&to).map(|n| n.0.clone()),
            "fromChart": m.get(&from).map(|&c| chart.langs[c as usize].id.clone()),
            "toChart": m.get(&to).map(|&c| chart.langs[c as usize].id.clone()),
            "kind": (["substrate", "superstrate", "areal"])[kind as usize],
            "speakers": wt.round(),
        }));
    }
    batches.sort_by_key(|b| (b["year"].as_i64(), b["to"].as_str().map(|s| s.to_string()), b["from"].as_str().map(|s| s.to_string()), b["kind"].as_str().map(|s| s.to_string())));

    // The same contact for the word engine, in data/history/contact.json's
    // "map" shape, between chart languages: a run language stands for the
    // chart language of its line alive that century (its own, or that one's
    // ancestor then). Not wired in: the engine reads data/history/contact.json,
    // and replacing it needs DJ's go-ahead.
    let chart_at = |c: u32, year: i32| -> u32 {
        for a in chart.ancestors(c as usize) { if chart.langs[a].born <= year { return a as u32; } }
        chart.langs[c as usize].root as u32
    };
    let mut pop_at: HashMap<(u32, i32), f64> = HashMap::new();
    for l in &h.langs { for &(y, _, p) in &l.series { pop_at.insert((l.id, y), p as f64); } }
    let mut eng: HashMap<(u32, u32, &str, i32), (f64, f64)> = HashMap::new();
    for b in &batches {
        let from = b["from"].as_str().unwrap()[4..].parse::<u32>().unwrap();
        let to = b["to"].as_str().unwrap()[4..].parse::<u32>().unwrap();
        let (Some(&fc), Some(&tc)) = (line_of.get(&from), line_of.get(&to)) else { continue };
        let y = b["year"].as_i64().unwrap() as i32;
        let (fa, ta) = (chart_at(fc, y), chart_at(tc, y));
        if fa == ta { continue; }
        let kind = b["kind"].as_str().unwrap();
        let sp = b["speakers"].as_f64().unwrap();
        let e = eng.entry((fa, ta, kind, y)).or_default();
        e.0 += sp;
        e.1 = pop_at.get(&(to, y)).copied().unwrap_or(0.0);
    }
    let mut engine: Vec<Value> = eng.into_iter().map(|((fa, ta, kind, y), (sp, tot))| {
        let share = if tot > 0.0 { (sp / tot).min(1.0) } else { 0.0 };
        let (fi, ti) = (&chart.langs[fa as usize].id, &chart.langs[ta as usize].id);
        json!({
            "id": format!("sim:{kind}:{fi}:{ti}:{y}"),
            "fromId": fi, "toId": ti, "kind": kind,
            "from": y, "year": y + 50, "until": y + 100,
            "share": (share * 100.0).round() / 100.0,
            // one century's worth: about a third of what one batch for a whole
            // 300-year rule lent before, so long contact adds up slowly
            "strength": ((0.15 + share) * 0.33 * 100.0).round() / 100.0,
            "label": format!("from the simulation: {} {} {}, {}-{}", chart.langs[fa as usize].name, match kind { "substrate" => "under", "superstrate" => "ruling", _ => "beside" }, chart.langs[ta as usize].name, y, y + 100),
        })
    }).filter(|v| v["share"].as_f64().unwrap_or(0.0) >= 0.02).collect();
    engine.sort_by_key(|v| v["id"].as_str().map(|s| s.to_string()));
    std::fs::write(dir.join("contact-for-engine.json"), crate::jsonord::to_string_pretty(&json!({
        "_readme": "The run's contact between chart languages, century by century, in the shape of data/history/contact.json 'map' (kind, from, year, until, share, strength). Many small dated batches instead of one per arrow (DJ: words build up slowly from many sources). NOT wired in: copying it into data/history/contact.json needs DJ's go-ahead. Strength per batch is a first guess (sim/src/export.rs).",
        "map": engine,
    }))?)?;
    // the same, read per language: its loan layers century by century, the
    // shape DJ asked for ("words build up slowly from many sources")
    {
        let mut by: std::collections::BTreeMap<String, Vec<&Value>> = Default::default();
        for b in &engine { by.entry(b["toId"].as_str().unwrap_or("").to_string()).or_default().push(b); }
        let mut out = serde_json::Map::new();
        for (to, v) in by {
            let mut donors: HashMap<String, f64> = HashMap::new();
            for b in &v { *donors.entry(b["fromId"].as_str().unwrap_or("").to_string()).or_default() += b["strength"].as_f64().unwrap_or(0.0); }
            let tot: f64 = donors.values().sum();
            let mut d: Vec<(String, f64)> = donors.into_iter().collect();
            d.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap().then(a.0.cmp(&b.0)));
            out.insert(to, json!({
                "layers": v.iter().map(|b| json!({"century": b["from"], "from": b["fromId"], "kind": b["kind"], "strength": b["strength"]})).collect::<Vec<_>>(),
                "donorShares": d.iter().map(|(k, x)| json!({"from": k, "share": (x / tot.max(1e-9) * 100.0).round() / 100.0})).collect::<Vec<_>>(),
            }));
        }
        std::fs::write(dir.join("loan-layers.json"), crate::jsonord::to_string_pretty(&json!({
            "_readme": "Per chart language: its loan layers century by century (from contact-for-engine.json) and each donor's share of all its contact. Not wired into the word engine (held for DJ).",
            "languages": out,
        }))?)?;
    }
    std::fs::write(dir.join("contact.json"), crate::jsonord::to_string(&json!({
        "_readme": "Contact between languages, a batch per century per pair: substrate = the old speech of people who shifted; superstrate = rulers' speech over their subjects'; areal = a lasting minority beside the main speech. 'speakers' = people involved that century (the weight of the batch). Meant for the word engine as many small dated loan layers (DJ: words build up slowly from many sources); fromChart/toChart where both ends are chart languages.",
        "batches": batches,
    }))?)?;

    // the bigger cities, named as their language of each century says (scripts/build-city-names.mjs)
    let city_names = crate::cities::load_names();
    // labelled maps
    for (k, snap) in run.snapshots.iter().enumerate() {
        let y = snap.year;
        let full = y % 1000 == 0 || (y >= -3000 && y % 500 == 0) || [1560, 1765, -1200].contains(&y);
        // every century from 2000 BFA, at half size, in maps/century (DJ:
        // pictures century by century)
        let century = y >= -2000 && y % 100 == 0;
        if !full && !century { continue; }
        let mut acc: HashMap<u32, (f64, f64, f64)> = HashMap::new();
        for (i, &l) in h.labels[k].iter().enumerate() {
            if l == u32::MAX { continue; }
            let e = acc.entry(l).or_default();
            let km = land.km2[i] as f64;
            e.0 += km; e.1 += land.x[i] as f64 * km; e.2 += land.y[i] as f64 * km;
        }
        let mut big: Vec<(u32, f64, f64, f64)> = acc.into_iter().map(|(l, (km, sx, sy))| (l, km, sx / km, sy / km)).collect();
        big.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        let mut labels = vec![];
        let mut placed: Vec<(f64, f64)> = vec![];
        for (l, km, x, yy) in big.into_iter().take(160) {
            if km < 60_000.0 { break; }
            if placed.iter().any(|p| (p.0 - x).abs() < 28.0 && (p.1 - yy).abs() < 7.0) { continue; }
            placed.push((x, yy));
            let nm = names.get(&l).map(|n| n.0.clone()).unwrap_or_else(|| format!("{} speech", nearest_city(&cities, x as f32, yy as f32)));
            labels.push(((x - 12.0) as i32, yy as i32, nm));
        }
        // the last map draws accents inside their national language (no border)
        let merged: Vec<u32>;
        let lab_k = if k == run.snapshots.len() - 1 {
            merged = h.labels[k].iter().map(|l| *accent_of.get(l).unwrap_or(l)).collect();
            &merged
        } else { &h.labels[k] };
        let file = format!("{}.png", crate::render::year_label(y).replace(' ', "_"));
        let full_path = dir.join("maps").join(&file);
        let city_labels = crate::cities::labels(&city_names, y, &labels);
        crate::render::century_png_cities(run, land, snap, Some(lab_k), &labels, &city_labels, &full_path)?;
        if century {
            std::fs::create_dir_all(dir.join("maps").join("century"))?;
            let im = image::open(&full_path)?;
            let small = im.resize(im.width() / 2, im.height() / 2, image::imageops::FilterType::Triangle);
            // year first, zero-padded from 2000 BFA, so the files sort in order
            small.save(dir.join("maps").join("century").join(format!("{:04}_{}", y + 2000, file)))?;
        }
        if !full { std::fs::remove_file(&full_path)?; }
    }

    // Lost languages (DJ: "many small in-between languages that later died",
    // Occitan, the Balkans): languages of 50,000 km2 or more at their peak that
    // died leaving no living descendant, with what replaced them
    {
        let mut kids: HashMap<u32, Vec<u32>> = HashMap::new();
        for l in &h.langs { if let Some(p) = l.parent { kids.entry(p).or_default().push(l.id); } }
        let mut lives: HashMap<u32, bool> = HashMap::new();
        fn lives_on(id: u32, h: &History, kids: &HashMap<u32, Vec<u32>>, memo: &mut HashMap<u32, bool>) -> bool {
            if let Some(&v) = memo.get(&id) { return v; }
            let mut v = h.langs[id as usize].died.is_none();
            if !v { for &c in kids.get(&id).map(|v| v.as_slice()).unwrap_or(&[]) { if lives_on(c, h, kids, memo) { v = true; break; } } }
            memo.insert(id, v);
            v
        }
        let idx: HashMap<i32, usize> = run.snapshots.iter().enumerate().map(|(k, s)| (s.year, k)).collect();
        let nm = |id: u32, x: f32, y: f32| names.get(&id).map(|n| n.0.clone()).unwrap_or_else(|| format!("{} speech", nearest_city(&cities, x, y)));
        let mut lost = vec![];
        for l in &h.langs {
            let Some(died) = l.died else { continue };
            // a language gone at the very last step was merged as the run
            // closed (in the steered run, onto DJ's 1765 map): not a loss
            // in a steered run, a language born or dying while the run is pulled
            // onto DJ's maps (1300 on) is the steering's doing, not history
            let steered_away = run.params.steer && (l.born >= crate::sim::STEER_AYUMA.0 || died >= crate::sim::STEER_WORLD.0);
            if steered_away || died >= crate::sim::END || l.max_km2 < 50_000.0 || l.born <= crate::sim::START || lives_on(l.id, h, &kids, &mut lives) { continue; }
            // what its land spoke next
            let (mut by, mut kind) = (None, "");
            if let (Some(&k), true) = (idx.get(&died), true) {
                if k > 0 {
                    let mut c: HashMap<u32, f64> = HashMap::new();
                    for i in 0..land.n { if h.labels[k - 1][i] == l.id && h.labels[k][i] != u32::MAX { *c.entry(h.labels[k][i]).or_default() += land.km2[i] as f64; } }
                    if let Some((&b, _)) = c.iter().max_by(|a, b| a.1.partial_cmp(b.1).unwrap().then(b.0.cmp(a.0))) {
                        by = Some(b);
                        kind = if h.langs[b as usize].stock == l.stock { "merged into a kindred language" } else { "replaced by another people's language" };
                    }
                }
            }
            // a stage's end is a rename, not a loss: report each line once, at
            // its last stage, with the year the line began
            if kids.get(&l.id).map_or(false, |v| v.iter().any(|&c| h.langs[c as usize].how == "stage")) { continue; }
            let mut began = l.born;
            let mut a = l;
            while a.how == "stage" { match a.parent { Some(p) => { a = &h.langs[p as usize]; began = a.born; } None => break } }
            let stock = &run.stocks[l.stock as usize];
            lost.push(json!({
                "lineBegan": began,
                "id": format!("sim-{}", l.id), "name": nm(l.id, l.x, l.y),
                "family": stock.family.map(|f| run.families[f].clone()),
                "people": if stock.family.is_none() { Some(stock.name.clone()) } else { None },
                "born": l.born, "died": died, "how": l.how,
                "peakKm2": l.max_km2.round(), "peakYear": l.max_year, "peakSpeakers": l.max_pop.round(),
                "x": l.x, "y": l.y,
                "endedBy": by.map(|b| format!("sim-{b}")),
                "endedByName": by.map(|b| { let o = &h.langs[b as usize]; format!("{} (from {})", nm(b, o.x, o.y), crate::render::year_label(o.born)) }),
                "ending": kind,
            }));
        }
        lost.sort_by(|a, b| b["peakKm2"].as_f64().partial_cmp(&a["peakKm2"].as_f64()).unwrap().then_with(|| a["id"].as_str().cmp(&b["id"].as_str())));
        std::fs::write(dir.join("lost-languages.json"), crate::jsonord::to_string_pretty(&json!({
            "_readme": "Languages that covered 50,000 km2 or more at their peak and died out leaving no living descendant, biggest first. 'ending': merged into a kindred language (levelled away, like Occitan into French) or replaced by another people's language (shift). Names are placeholders from the nearest canon town unless the run matched them to the chart. Pictures: maps/lost/.",
            "count": lost.len(),
            "languages": lost,
        }))?)?;
        // pictures: at these years, only languages that will be lost are named
        std::fs::create_dir_all(dir.join("maps").join("lost"))?;
        let lost_ids: std::collections::HashSet<u32> = h.langs.iter().filter(|l| l.died.map_or(false, |d| d < crate::sim::END && !(run.params.steer && (l.born >= crate::sim::STEER_AYUMA.0 || d >= crate::sim::STEER_WORLD.0))) && l.born > crate::sim::START && !lives_on(l.id, h, &kids, &mut lives)).map(|l| l.id).collect();
        for yr in [-4000, -2000, -1000, 0, 500, 1000, 1400] {
            let Some(&k) = idx.get(&yr) else { continue };
            let mut acc: HashMap<u32, (f64, f64, f64)> = HashMap::new();
            for (i, &l) in h.labels[k].iter().enumerate() {
                if l == u32::MAX || !lost_ids.contains(&l) { continue; }
                let e = acc.entry(l).or_default();
                let km = land.km2[i] as f64;
                e.0 += km; e.1 += land.x[i] as f64 * km; e.2 += land.y[i] as f64 * km;
            }
            let mut big: Vec<(u32, f64, f64, f64)> = acc.into_iter().map(|(l, (km, sx, sy))| (l, km, sx / km, sy / km)).collect();
            big.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
            let mut labels = vec![(10, 240, "Names: languages spoken then that died out before 1765, leaving no descendant".to_string())];
            let mut placed: Vec<(f64, f64)> = vec![];
            for (l, km, x, yy) in big.into_iter().take(120) {
                if km < 40_000.0 { break; }
                if placed.iter().any(|p| (p.0 - x).abs() < 28.0 && (p.1 - yy).abs() < 7.0) { continue; }
                placed.push((x, yy));
                let o = &h.langs[l as usize];
                labels.push(((x - 12.0) as i32, yy as i32, format!("{} †{}", nm(l, x as f32, yy as f32), crate::render::year_label(o.died.unwrap_or(0)))));
            }
            let file = dir.join("maps").join("lost").join(format!("{:05}_{}.png", yr + 12000, crate::render::year_label(yr).replace(' ', "_")));
            crate::render::century_png(run, land, &run.snapshots[k], Some(&h.labels[k]), &labels, &file)?;
            let im = image::open(&file)?;
            im.resize(im.width() / 2, im.height() / 2, image::imageops::FilterType::Triangle).save(&file)?;
        }
    }

    // canon date proposals: when each chart language's own line began in the
    // run (the earliest ancestor that is not also an ancestor of another chart
    // language), and the line it split from
    let mut desc: HashMap<u32, usize> = HashMap::new();
    for &r in m.keys() {
        let mut p = Some(r);
        while let Some(x) = p { *desc.entry(x).or_default() += 1; p = h.langs[x as usize].parent; }
    }
    let mut props = vec![];
    for (&r, &c) in &m {
        let cl = &chart.langs[c as usize];
        let mut own = r;
        while let Some(p) = h.langs[own as usize].parent {
            if desc.get(&p).copied().unwrap_or(0) > 1 { break; }
            own = p;
        }
        let shared = h.langs[own as usize].parent;
        let shared_children: Vec<String> = m.iter().filter(|(&rr, _)| rr != r && shared.map(|s| { let mut q = Some(rr); let mut hit = false; while let Some(x) = q { if x == s { hit = true; break; } q = h.langs[x as usize].parent; } hit }).unwrap_or(false)).map(|(_, &cc)| chart.langs[cc as usize].name.clone()).take(6).collect();
        let began = h.langs[own as usize].born;
        let how = h.langs[own as usize].how.as_str();
        // a date is evidence only if the run made it: not the run's first year,
        // and not the steering toward DJ's maps (1300 on in a steered run)
        let evidence = if how == "first" || began <= crate::sim::START {
            "none: the line goes back to the run's start"
        } else if run.params.steer && began >= crate::sim::STEER_AYUMA.0 {
            "none: the line began while the run was being steered toward DJ's maps"
        } else { "run" };
        props.push(json!({
            "chartId": cl.id, "name": cl.name,
            "evidence": evidence,
            "chartBorn": cl.born,
            "runLineBegins": h.langs[own as usize].born,
            "runLineBeganHow": h.langs[own as usize].how,
            "runLatestSplit": h.langs[r as usize].born,
            "splitFromLineOf": shared_children,
            "chartParent": cl.parent.map(|p| chart.langs[p].id.clone()),
        }));
    }
    props.sort_by_key(|p| p["chartId"].as_str().map(|s| s.to_string()));
    // Where each chart language was spoken, as climate and ground, for the
    // word engine (DJ, 19 Dec 2026: climate should shape how languages sound).
    // Earth: warmer and more forested places lean to more sonorous speech and
    // simpler syllables (Maddieson & Coupe 2015; Maddieson 2018); ejectives
    // cluster near high ground (Everett 2013). Cells: DJ's 1765 map for a
    // language on it, else its matched land in the run at its midpoint.
    {
        const TEMP: [f32; 10] = [26.0, 24.0, 22.0, 10.0, 16.0, 10.0, 4.0, -2.0, -10.0, -20.0];
        const TREE: [f32; 10] = [0.9, 0.3, 0.02, 0.1, 0.35, 0.6, 0.5, 0.7, 0.05, 0.0];
        let mut cells: std::collections::BTreeMap<u32, Vec<usize>> = Default::default();
        for i in 0..land.n { let c = t.commoners1765[i]; if c != u32::MAX { cells.entry(c).or_default().push(i); } }
        for c in 0..chart.langs.len() as u32 {
            if cells.contains_key(&c) { continue; }
            let cl = &chart.langs[c as usize];
            let mid = (cl.born + cl.died.unwrap_or(crate::sim::END)) / 2;
            let k = (0..run.snapshots.len()).min_by_key(|&k| (run.snapshots[k].year - mid).abs()).unwrap();
            let g: Vec<usize> = (0..land.n).filter(|&i| { let l = h.labels[k][i]; l != u32::MAX && m.get(&l) == Some(&c) }).collect();
            if !g.is_empty() { cells.insert(c, g); }
        }
        let mut env = serde_json::Map::new();
        for (c, g) in &cells {
            let (mut tw, mut tt, mut hi, mut w) = (0f64, 0f64, 0f64, 0f64);
            for &i in g {
                let a = land.km2[i] as f64; let b = land.biome[i].min(9) as usize;
                tw += TEMP[b] as f64 * a; tt += TREE[b] as f64 * a; if land.band[i] >= 6 { hi += a; } w += a;
            }
            if w <= 0.0 { continue; }
            env.insert(chart.langs[*c as usize].id.clone(), json!({
                "tempC": ((tw / w) * 10.0).round() / 10.0,
                "treeCover": ((tt / w) * 100.0).round() / 100.0,
                "highGround": ((hi / w) * 100.0).round() / 100.0,
                "km2": w.round(),
            }));
        }
        std::fs::write(dir.join("environment.json"), crate::jsonord::to_string_pretty(&json!({
            "_readme": "Where each chart language was spoken: mean annual temperature (rough, from the Koppen climate of its land), tree cover (0-1) and the share of its land that is high ground (DJ's topography bands 6-7). From DJ's 1765 map where the language is on it, else its matched land in the run at the middle of its life. A language not listed takes its parent's. Read by the word engine (data/history/environment.json, a copy).",
            "languages": env,
        }))?)?;
    }
    // Creole proposals (DJ, 19 Dec 2026: "yes", for him to approve; also
    // where far traders met, not only colonies). Earth: creoles formed where
    // a people ruled from overseas brought or met many others on a coast or
    // island, the plantation and fort colonies of the Caribbean, the Indian
    // Ocean and West Africa (Haitian, Mauritian, Krio); and pidgins, some
    // later creolised, at long-distance trade meeting points (Chinook Jargon,
    // Tok Pisin's trading roots, the Mediterranean Lingua Franca). Read here:
    // (a) colony: a coast cell ruled by a people whose home is another
    //     landmass, its speakers of another people;
    // (b) trade: a coast cell linked by sea to another landmass's coast whose
    //     speakers are of another people.
    // Lasting two centuries or more (snapshots are a century apart from 1000).
    {
        let mut found: std::collections::BTreeMap<(u8, u16, u16, u32), (i32, i32, usize, Vec<usize>)> = Default::default();
        for (k, sn) in run.snapshots.iter().enumerate() {
            if sn.year < 1000 || sn.year % 100 != 0 { continue; }
            // each people's home landmass now: where most of its speakers live
            let mut home: HashMap<u16, HashMap<u32, f32>> = HashMap::new();
            for i in 0..land.n { if sn.main[i] != NONE { *home.entry(sn.main[i]).or_default().entry(land.mass[i]).or_default() += sn.pop[i]; } }
            let home: HashMap<u16, u32> = home.into_iter().map(|(st, m)| (st, m.into_iter().max_by(|a, b| a.1.partial_cmp(&b.1).unwrap().then(b.0.cmp(&a.0))).unwrap().0)).collect();
            let mut cells: std::collections::BTreeMap<(u8, u16, u16, u32), Vec<usize>> = Default::default();
            for i in 0..land.n {
                if !land.coast[i] || sn.main[i] == NONE || sn.pop[i] <= 0.0 { continue; }
                let r = sn.ruler[i];
                if r != NONE && r != sn.main[i] && home.get(&r).map_or(false, |&hm| hm != land.mass[i]) {
                    cells.entry((0, r, sn.main[i], land.mass[i])).or_default().push(i);
                    continue;
                }
                for e in links.start[i] as usize..links.start[i + 1] as usize {
                    if !links.sea[e] { continue; }
                    let j = links.to[e] as usize;
                    if land.mass[j] == land.mass[i] || sn.main[j] == NONE || sn.main[j] == sn.main[i] { continue; }
                    cells.entry((1, sn.main[j], sn.main[i], land.mass[i])).or_default().push(i);
                    break;
                }
            }
            for (key, g) in cells {
                if g.len() < if key.0 == 0 { 8 } else { 4 } { continue; }
                let e = found.entry(key).or_insert((sn.year, sn.year, 0, vec![]));
                e.1 = sn.year; e.2 += 1;
                if g.len() > e.3.len() { e.3 = g; }
                let _ = k;
            }
        }
        let last = run.snapshots.len() - 1;
        let name_of = |l: u32| names.get(&l).map(|n| n.0.clone()).unwrap_or_else(|| format!("a {} language (sim-{l})", run.stocks[h.langs[l as usize].stock as usize].name));
        let big_lang_of = |stock: u16, k: usize| -> Option<u32> {
            let mut c: HashMap<u32, f32> = HashMap::new();
            for i in 0..land.n { let l = h.labels[k][i]; if l != u32::MAX && run.snapshots[k].main[i] == stock { *c.entry(l).or_default() += run.snapshots[k].pop[i]; } }
            c.into_iter().max_by(|a, b| a.1.partial_cmp(&b.1).unwrap().then(b.0.cmp(&a.0))).map(|x| x.0)
        };
        let mut props = vec![];
        for ((kind, a, b, _mass), (first, lastyr, n, g)) in found {
            if n < 2 { continue; }
            let k = (0..=last).min_by_key(|&k| (run.snapshots[k].year - first).abs()).unwrap();
            let mut c: HashMap<u32, usize> = HashMap::new();
            for &i in &g { let l = h.labels[k][i]; if l != u32::MAX { *c.entry(l).or_default() += 1; } }
            let Some(sub) = c.into_iter().max_by(|x, y| x.1.cmp(&y.1).then(y.0.cmp(&x.0))).map(|x| x.0) else { continue };
            let Some(lex) = big_lang_of(a, k) else { continue };
            let (sx, sy) = g.iter().fold((0f32, 0f32), |acc, &i| (acc.0 + land.x[i] as f32, acc.1 + land.y[i] as f32));
            let (cx, cy) = (sx / g.len() as f32, sy / g.len() as f32);
            let km: f64 = g.iter().map(|&i| land.km2[i] as f64).sum();
            props.push(json!({
                "kind": if kind == 0 { "colony" } else { "trade" },
                "lexifier": name_of(lex), "lexifierChart": m.get(&lex).map(|&c| chart.langs[c as usize].id.clone()),
                "substrate": name_of(sub), "substrateChart": m.get(&sub).map(|&c| chart.langs[c as usize].id.clone()),
                "lexifierPeople": run.stocks[a as usize].name, "substratePeople": run.stocks[b as usize].name,
                "from": first, "until": lastyr, "centuries": n, "km2": km.round(),
                "x": cx, "y": cy, "near": nearest_city(&cities, cx, cy),
            }));
        }
        props.sort_by(|p, q| q["km2"].as_f64().partial_cmp(&p["km2"].as_f64()).unwrap().then_with(|| p["near"].as_str().cmp(&q["near"].as_str())));
        let n = props.len();
        // a labelled map at 1500, each proposal at its place
        if let Some(k) = (0..=last).find(|&k| run.snapshots[k].year == 1500) {
            let mut labels = vec![(10, 240, "Proposed creoles (for DJ to approve): rulers' or traders' language + local language, years".to_string())];
            let mut placed: Vec<(f64, f64)> = vec![];
            for p in &props {
                let (x, mut y) = (p["x"].as_f64().unwrap_or(0.0), p["y"].as_f64().unwrap_or(0.0));
                while placed.iter().any(|q| (q.0 - x).abs() < 60.0 && (q.1 - y).abs() < 6.0) { y += 6.0; }
                placed.push((x, y));
                let short = |v: &serde_json::Value| { let s = v.as_str().unwrap_or(""); if s.starts_with("a forager") { "an older people's language".to_string() } else if s.starts_with("a ") { s.split(" (").next().unwrap_or(s).to_string() } else { s.to_string() } };
                labels.push(((x - 12.0) as i32, y as i32, format!("{}: {} + {}, {}-{}", if p["kind"] == "colony" { "colony" } else { "trade" }, short(&p["lexifier"]), short(&p["substrate"]), p["from"], p["until"])));
            }
            std::fs::create_dir_all(dir.join("maps"))?;
            crate::render::century_png(run, land, &run.snapshots[k], Some(&h.labels[k]), &labels, &dir.join("maps/creole-proposals.png"))?;
        }
        std::fs::write(dir.join("creole-proposals.json"), crate::jsonord::to_string_pretty(&json!({
            "_readme": "Proposals only, for DJ to approve (nothing is added to the chart). Where a creole could have formed: kind colony = a coast ruled from another landmass by another people (Earth: Haitian, Mauritian, Krio); kind trade = a coast linked by sea to another landmass's coast of another people (Earth: Lingua Franca, Chinook Jargon). Lasting two centuries or more from 1000 AFA. lexifier = the language giving most words (rulers' or traders'), substrate = the local language (the grammar's main other source). x,y in the 1000x500 grid; near = nearest canon town.",
            "count": n,
            "proposals": props,
        }))?)?;
    }
    std::fs::write(dir.join("canon-dates.json"), crate::jsonord::to_string_pretty(&json!({
        "_readme": "Proposals only (DJ: write the dates of canon languages as proposals to approve). Use only entries whose evidence is \"run\"; the others are listed so nothing is silently missing. For each chart language the run matched on DJ's maps: runLineBegins = when its own line began in the run (the earliest ancestor shared with no other chart language), beside the chart's date; splitFromLineOf = chart languages whose lines it split from then; runLatestSplit = its last split (late ones are often the steering toward DJ's 1765 map drawing his borders, not history). Nothing in data/languages.json is changed.",
        "proposals": props,
    }))?)?;
    Ok(())
}

fn nearest_lang(land: &Land, links: &Links, lab: &[u32], main: &[u16], start: usize, stock: u16) -> Option<u32> {
    let mut seen = std::collections::HashSet::new();
    let mut q = std::collections::VecDeque::new();
    q.push_back((start, 0));
    seen.insert(start);
    while let Some((i, d)) = q.pop_front() {
        if main[i] == stock && lab[i] != u32::MAX { return Some(lab[i]); }
        if d > 60 { continue; }
        for e in links.start[i] as usize..links.start[i + 1] as usize {
            let j = links.to[e] as usize;
            if seen.insert(j) { q.push_back((j, d + 1)); }
        }
    }
    let _ = (land, NONE);
    None
}

pub fn _unused(_: Value) {}


// ------------------------------------------------------------------ names

/// IPA to a plain spelling for a name (Latin letters only)
pub fn romanise(ipa: &str) -> String {
    let mut out = String::new();
    let t: String = ipa.replace("t͡ɕ", "ch").replace("d͡ʑ", "j").replace("t͡s", "ts").replace("d͡z", "dz").replace("t͡ʃ", "ch").replace("d͡ʒ", "j");
    for c in t.chars() {
        let r = match c {
            'a' | 'ɑ' => "a", 'e' | 'ɛ' | 'ə' | 'ɘ' | 'ɜ' => "e", 'i' | 'ɨ' => "i", 'o' | 'ɔ' | 'ɤ' => "o", 'u' | 'ɯ' | 'ʉ' => "u",
            'y' => "y", 'ø' => "o",
            'p' | 'ɸ' => "p", 'b' | 'β' | 'ɓ' => "b", 't' | 'ʈ' => "t", 'd' | 'ɖ' | 'ɗ' => "d", 'k' | 'c' | 'q' => "k", 'ɡ' | 'ɟ' => "g",
            'f' => "f", 'v' => "v", 's' => "s", 'z' => "z", 'ʃ' | 'ɕ' | 'ʂ' => "sh", 'ʒ' | 'ʑ' | 'ʐ' => "zh", 'x' | 'χ' | 'ħ' | 'h' => "h", 'ɣ' => "gh",
            'θ' => "th", 'm' => "m", 'n' | 'ɳ' | 'ɴ' => "n", 'ŋ' => "ng", 'ɲ' => "ny", 'l' | 'ɬ' => "l", 'r' | 'ɾ' => "r", 'j' | 'ʝ' => "y", 'w' => "w",
            'ʰ' => "h", 'ʷ' => "w", 'ʲ' => "y", 'ː' => "", _ => "",
        };
        out.push_str(r);
    }
    // no doubled letters, no more than two consonants running
    let mut clean = String::new();
    let mut prev = ' ';
    for c in out.chars() { if c != prev { clean.push(c); } prev = c; }
    clean
}

/// easy to read as a name: no run of three consonant letters ('h' after a
/// consonant counts as part of it), at most 11 letters
fn sayable(n: &str) -> bool {
    let v = |c: char| "aeiouy".contains(c.to_ascii_lowercase());
    let cs: Vec<char> = n.chars().collect();
    let mut run = 0;
    for (k, &c) in cs.iter().enumerate() {
        if v(c) { run = 0; continue; }
        if c == 'h' && k > 0 && !v(cs[k - 1]) { continue; }
        run += 1;
        if run >= 3 { return false; }
    }
    cs.len() <= 11
}

fn cap(s: &str) -> String { let mut c = s.chars(); match c.next() { Some(f) => f.to_uppercase().collect::<String>() + c.as_str(), None => String::new() } }

/// Names for the run's own languages, in the words of their nearest living
/// relative on the chart (data/views.json, the word engine's 207 basic
/// words): a word for the land it sat on (river, mountain, sea, forest,
/// sand, grass, snow, earth) and one for people or speech. Older peoples with
/// no family on the chart keep their placeholder.
pub struct Namer { words: HashMap<String, Vec<String>>, glosses: Vec<String>, used: std::collections::HashSet<String> }

impl Namer {
    pub fn load() -> Option<Namer> {
        let v: Value = serde_json::from_str(&std::fs::read_to_string(crate::grid::root().join("data/views.json")).ok()?).ok()?;
        let glosses: Vec<String> = v["glosses"].as_array()?.iter().map(|g| g.as_str().unwrap_or("").to_string()).collect();
        let mut words = HashMap::new();
        for (id, l) in crate::jsonord::sorted(v["languages"].as_object()?) {
            let w: Vec<String> = l["words"].as_array()?.iter().map(|x| x.as_str().unwrap_or("").to_string()).collect();
            words.insert(id.clone(), w);
        }
        Some(Namer { words, glosses, used: Default::default() })
    }
    fn word(&self, lang: &str, gloss: &str) -> Option<String> {
        let k = self.glosses.iter().position(|g| g == gloss)?;
        let w = self.words.get(lang)?.get(k)?;
        let r = romanise(w);
        if r.len() >= 2 { Some(r) } else { None }
    }
    /// relative: a chart language id with words; place: the gloss for its land
    pub fn name(&mut self, relative: &str, place: &str, seed: u64) -> Option<String> {
        let firsts = [place, "old", "red", "white", "black", "far"];
        let seconds = ["man (human)", "tongue", "say", "mouth", "name"];
        for t in 0..(firsts.len() * seconds.len()) {
            let a = firsts[(t / seconds.len() + (seed as usize % 3) * (t / seconds.len()).min(1)) % firsts.len()];
            let b = seconds[(t + seed as usize) % seconds.len()];
            let (Some(x), Some(y)) = (self.word(relative, a), self.word(relative, b)) else { continue };
            let x: String = x.chars().take(5).collect();
            let y: String = y.chars().take(4).collect();
            let n = cap(&format!("{x}{y}"));
            if n.len() >= 4 && sayable(&n) && self.used.insert(n.clone()) { return Some(n); }
        }
        None
    }
}

/// the gloss for what kind of land a cell is
pub fn place_gloss(land: &Land, i: usize) -> &'static str {
    if land.river[i] { return "river"; }
    if land.band[i] >= 5 { return "mountain"; }
    if land.coast[i] { return "sea"; }
    match crate::prep::Biome::from(land.biome[i]) {
        crate::prep::Biome::Desert => "sand",
        crate::prep::Biome::Steppe | crate::prep::Biome::Savanna => "grass",
        crate::prep::Biome::Tundra | crate::prep::Biome::Ice => "snow",
        crate::prep::Biome::Jungle | crate::prep::Biome::Temperate | crate::prep::Biome::Boreal | crate::prep::Biome::Continental => "forest",
        _ => "earth",
    }
}
