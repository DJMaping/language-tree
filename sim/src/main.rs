//! andah-sim: where Andah's languages were spoken through history.
//!
//!   andah-sim prep            read DJ's maps into sim/cache/ (minutes; once)
//!
//! See sim/README.md for the method.

mod grid;
mod prep;
mod chart;
mod config;
mod sim;
mod render;
mod score;
mod langs;
mod export;
mod cities;
mod cityrules;
mod standards;
mod scripts;
mod lost;
mod jsonord;
mod colonies;
mod bilingual;
mod rulers;
mod timeline;
mod gradients;
mod refuges;
mod migrations;
mod placelayers;

use anyhow::Result;

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("help");
    match cmd {
        "prep" => {
            let what = args.get(2).map(|s| s.as_str()).unwrap_or("all");
            let t = std::time::Instant::now();
            let land = if what == "all" || what == "land" {
                let l = prep::build_land()?;
                eprintln!("land: {} cells", l.n);
                prep::save("land.bin", &l)?;
                l
            } else {
                prep::load("land.bin")?
            };
            if what == "all" || what == "faith" {
                let f = prep::build_faith(&land)?;
                eprintln!("faith: {} maps ({:?})", f.len(), f.iter().map(|m| m.year).collect::<Vec<_>>());
                prep::save("faith.bin", &f)?;
            }
            if what == "all" || what == "frames" {
                let fr = prep::build_frames(&land, -20000)?;
                eprintln!("frames: {} maps, {} civilisations", fr.frames.len(), fr.civs.len());
                prep::save("frames.bin", &fr)?;
            }
            eprintln!("prep done in {:.0}s", t.elapsed().as_secs_f64());
        }
        "debug-frame" => debug_frame(args.get(2).and_then(|s| s.parse().ok()).unwrap_or(1565))?,
        "run" => {
            let steer = args.iter().any(|a| a == "--steer");
            let seed: u64 = args.iter().position(|a| a == "--seed").and_then(|k| args.get(k + 1)).and_then(|s| s.parse().ok()).unwrap_or(1765);
            let name = args.iter().position(|a| a == "--name").and_then(|k| args.get(k + 1)).cloned().unwrap_or_else(|| if steer { "steered".into() } else { "blind".into() });
            let t0 = std::time::Instant::now();
            let land: grid::Land = prep::load("land.bin")?;
            let frames: prep::Frames = prep::load("frames.bin")?;
            let faith: Vec<prep::FaithMap> = prep::load("faith.bin")?;
            let targets: chart::Targets = prep::load("targets.bin")?;
            let ch = chart::Chart::load()?;
            let w = sim::World::new(&land, &frames, &faith, &targets, &ch)?;
            let mut p = sim::Params::default();
            p.steer = steer;
            p.seed = seed;
            if let Some(r) = args.iter().position(|a| a == "--family-pull").and_then(|k| args.get(k + 1)).and_then(|s| s.parse().ok()) { p.family_pull = r; }
            if let Some(r) = args.iter().position(|a| a == "--family-pull-shift").and_then(|k| args.get(k + 1)).and_then(|s| s.parse().ok()) { p.family_pull_shift = r; }
            if let Some(r) = args.iter().position(|a| a == "--family-pull-spread").and_then(|k| args.get(k + 1)).and_then(|s| s.parse().ok()) { p.family_pull_spread = r; }
            if let Some(r) = args.iter().position(|a| a == "--family-pull-from").and_then(|k| args.get(k + 1)).and_then(|s| s.parse().ok()) { p.family_pull_from = r; }
            if let Some(r) = args.iter().position(|a| a == "--radius").and_then(|k| args.get(k + 1)).and_then(|s| s.parse().ok()) { p.radius = r; }
            eprintln!("loaded in {:.0}s; running {name}", t0.elapsed().as_secs_f64());
            let run = sim::run(&w, &p)?;
            eprintln!("ran in {:.0}s; {} contact records", t0.elapsed().as_secs_f64(), run.contact.len());
            let last = run.snapshots.last().unwrap();
            let sc = score::family_score(&run, &land, &targets, last);
            eprintln!("family match 1765: {:.1}%", sc.overall * 100.0);
            for (f, (km, ok, runkm)) in &sc.per_family { eprintln!("  {f:<18} DJ {:>6.2} M km2, right {:>5.1}%, run {:>6.2} M km2", km / 1e6, ok * 100.0, runkm / 1e6); }
            let radius = p.radius;
            let lp = langs::LangParams { radius, edge: radius * 0.8, ..Default::default() };
            let hist = langs::track(&run, &land, &w.links, &lp);
            for s in run.snapshots.iter().filter(|s| (s.year - sim::START) % 2000 == 0 || s.year == sim::END) {
                let alive: Vec<&langs::Lang> = hist.langs.iter().filter(|l| l.born <= s.year && l.died.map(|d| d > s.year).unwrap_or(true)).collect();
                let fam = alive.iter().filter(|l| run.stocks[l.stock as usize].family.is_some()).count();
                eprintln!("  {:>6}: {} languages ({} in DJ's families)", s.year, alive.len(), fam);
            }
            for (yr, tgt, label) in [(1560, &targets.ayuma1565, "Ayuma 1565 (run 1560)"), (1765, &targets.commoners1765, "world 1765")] {
                if let Some(k) = run.snapshots.iter().position(|x| x.year == yr) {
                    let (a, half, nt) = score::lang_score(&land, &hist.labels[k], tgt);
                    let pu = score::purity(&land, &hist.labels[k], tgt);
                    eprintln!("  {label}: {:.1}% of DJ's drawn land in its matched language; {half} of his {nt} languages matched over half; {:.1}% of the run's land in languages inside one of his", a * 100.0, pu * 100.0);
                }
            }
            let dead: Vec<i32> = hist.langs.iter().filter_map(|l| l.died.map(|d| d - l.born)).collect();
            let mut life = dead.clone(); life.sort();
            if !life.is_empty() { eprintln!("  {} languages ever, {} died; median life {} years", hist.langs.len(), dead.len(), life[life.len() / 2]); }
            let mut how: std::collections::BTreeMap<(String, bool), usize> = Default::default();
            for l in &hist.langs { *how.entry((l.how.clone(), l.died.map(|d| d - l.born <= 100).unwrap_or(false))).or_default() += 1; }
            eprintln!("  births by how (how, lived one century only): {:?}", how);
            let big: Vec<i32> = hist.langs.iter().filter(|l| l.max_km2 > 50_000.0).filter_map(|l| l.died.map(|d| d - l.born)).collect();
            let mut b2 = big.clone(); b2.sort();
            if !b2.is_empty() { eprintln!("  languages that ever covered 50,000 km2: {} died, median life {} years", b2.len(), b2[b2.len() / 2]); }
            if args.iter().any(|a| a == "--export") {
                export::write(&name, &run, &hist, &land, &w.links, &ch, &targets)?;
                eprintln!("exported to data/sim/{name}");
                cities::write(&name, &run, &hist, &land, &ch, &targets)?;
            }
            prep::save(&format!("run-{name}.bin"), &run)?;
            prep::save(&format!("langs-{name}.bin"), &hist)?;
            eprintln!("done in {:.0}s", t0.elapsed().as_secs_f64());
        }
        "cities" => {
            // the language of every canon city, century by century: andah-sim cities [run]
            let name = args.get(2).cloned().unwrap_or("steered".into());
            let land: grid::Land = prep::load("land.bin")?;
            let targets: chart::Targets = prep::load("targets.bin")?;
            let ch = chart::Chart::load()?;
            let run: sim::Run = prep::load(&format!("run-{name}.bin"))?;
            let hist: langs::History = prep::load(&format!("langs-{name}.bin"))?;
            cities::write(&name, &run, &hist, &land, &ch, &targets)?;
        }
        "timeline" => {
            // the run as Through time's frames: andah-sim timeline [run]
            let name = args.get(2).cloned().unwrap_or("steered".into());
            let land: grid::Land = prep::load("land.bin")?;
            let targets: chart::Targets = prep::load("targets.bin")?;
            let ch = chart::Chart::load()?;
            let run: sim::Run = prep::load(&format!("run-{name}.bin"))?;
            let hist: langs::History = prep::load(&format!("langs-{name}.bin"))?;
            timeline::write(&name, &run, &hist, &land, &ch, &targets)?;
        }
        "scripts" => {
            // century maps of the script each place wrote in: andah-sim scripts [run]
            let name = args.get(2).cloned().unwrap_or("steered".into());
            let land: grid::Land = prep::load("land.bin")?;
            let targets: chart::Targets = prep::load("targets.bin")?;
            let ch = chart::Chart::load()?;
            let run: sim::Run = prep::load(&format!("run-{name}.bin"))?;
            let hist: langs::History = prep::load(&format!("langs-{name}.bin"))?;
            scripts::write(&name, &run, &hist, &land, &ch, &targets)?;
        }
        "matchcmp" => {
            // the chart matching by people beside the old one by area: andah-sim matchcmp [run]
            let name = args.get(2).cloned().unwrap_or("steered".into());
            let land: grid::Land = prep::load("land.bin")?;
            let targets: chart::Targets = prep::load("targets.bin")?;
            let ch = chart::Chart::load()?;
            let run: sim::Run = prep::load(&format!("run-{name}.bin"))?;
            let hist: langs::History = prep::load(&format!("langs-{name}.bin"))?;
            let inv = |m: std::collections::HashMap<u32, u32>| -> std::collections::BTreeMap<u32, u32> { m.into_iter().map(|(r, c)| (c, r)).collect() };
            let old = inv(export::matches_by(&land, &hist, &run, &targets, false));
            let new = inv(export::matches_by(&land, &hist, &run, &targets, true));
            let k = run.snapshots.iter().position(|x| x.year == 1765).unwrap();
            let (lab, pop) = (&hist.labels[k], &run.snapshots[k].pop);
            // a run language's 1765 people and middle
            let mut at: std::collections::HashMap<u32, (f64, f64, f64, f64)> = Default::default();
            for i in 0..land.n { if lab[i] != u32::MAX { let e = at.entry(lab[i]).or_default(); let km = land.km2[i] as f64; e.0 += pop[i] as f64; e.1 += km; e.2 += land.x[i] as f64 * km; e.3 += land.y[i] as f64 * km; } }
            let desc = |r: Option<&u32>| -> String { match r { None => "none".into(), Some(&r) => { let l = &hist.langs[r as usize]; let (p, km, sx, sy) = at.get(&r).copied().unwrap_or_default(); if km > 0.0 { format!("sim-{r} ({:.0},{:.0}) {:.2} M people {:.0} km2 in 1765", sx / km, sy / km, p / 1e6, km) } else { format!("sim-{r} ({:.0},{:.0}) dead by 1765", l.x, l.y) } } } };
            let mut moves = vec![];
            for c in old.keys().chain(new.keys()).collect::<std::collections::BTreeSet<_>>() {
                let (o, n) = (old.get(c), new.get(c));
                if o == n { continue; }
                let pp = |r: Option<&u32>| r.and_then(|r| at.get(r)).map(|v| v.0).unwrap_or(0.0);
                moves.push(((pp(n) - pp(o)).abs(), *c, o.copied(), n.copied()));
            }
            moves.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap().then(a.1.cmp(&b.1)));
            println!("{} chart languages matched by area, {} by people; {} move", old.len(), new.len(), moves.len());
            // what DJ's 1765 map holds of each: its land, and the run's people on it
            let mut dj: std::collections::HashMap<u32, (f64, f64)> = Default::default();
            for i in 0..land.n { let t = targets.commoners1765[i]; if t != u32::MAX { let e = dj.entry(t).or_default(); e.0 += land.km2[i] as f64; e.1 += pop[i] as f64; } }
            for (_, c, o, n) in &moves {
                let (km, p) = dj.get(c).copied().unwrap_or_default();
                println!("{:<22} [DJ 1765: {:.0} km2, {:.2} M people]  {}  ->  {}", ch.langs[*c as usize].id, km, p / 1e6, desc(o.as_ref()), desc(n.as_ref()));
            }
        }
        "homes" => {
            // each civilisation's home landmass by all frames (civ_home_mass) and by its first century
            let land: grid::Land = prep::load("land.bin")?;
            let fr: prep::Frames = prep::load("frames.bin")?;
            let pat = args.get(2).cloned().unwrap_or_default();
            let hm = sim::home_masses(&land, &fr);
            for (c, info) in fr.civs.iter().enumerate() {
                if !info.key.contains(&pat) { continue; }
                let (mut all, mut first): (std::collections::BTreeMap<u32, u32>, std::collections::BTreeMap<u32, u32>) = Default::default();
                let mut y0 = None;
                for f in &fr.frames {
                    for i in 0..land.n {
                        let p = f.polity[i];
                        if p == 0 || f.polities[p as usize - 1].civ != c as i32 { continue; }
                        let y0 = *y0.get_or_insert(f.year);
                        *all.entry(land.mass[i]).or_default() += 1;
                        if f.year < y0 + 100 { *first.entry(land.mass[i]).or_default() += 1; }
                    }
                }
                let top = |m: &std::collections::BTreeMap<u32, u32>| { let mut v: Vec<_> = m.iter().map(|(a, b)| (*a, *b)).collect(); v.sort_by(|a, b| b.1.cmp(&a.1)); v.truncate(3); v };
                println!("{} from {:?}: home {} all {:?} first-century {:?}", info.key, y0, hm[c], top(&all), top(&first));
            }
        }
        "colonies" => {
            // colonies and their independence from the bracket tags on DJ's maps
            let land: grid::Land = prep::load("land.bin")?;
            let fr: prep::Frames = prep::load("frames.bin")?;
            let (cs, guesses) = colonies::build_with_guesses(&land, &fr, &sim::home_masses(&land, &fr))?;
            for c in &cs {
                println!("{:<22} {:<12} of {:<10} ({}) {:>5}-{:<5} indep {:<6} {} {:>8} km2 tagged {}/{} cells, {} maps", c.name, c.civ, c.mother_name, c.code, c.from, c.last_tagged, c.independence.map(|y| y.to_string()).unwrap_or("-".into()), if c.branch { "BRANCH" } else { "same  " }, c.km2, c.tagged_cells, c.cells.len(), c.maps_tagged);
            }
            println!("\ntags read from the maps, 20 Dec 2026 (colonies::MAP_TAGS; not DJ-confirmed):");
            for m in colonies::MAP_TAGS {
                println!("  ({}) -> {}{}\n      {}", m.code, m.name, if m.from > colonies::FROM { format!(" (tags from {})", m.from) } else { String::new() }, m.evidence);
            }
            println!("\ntags the maps could not settle (not read; ask DJ):");
            for (code, why) in colonies::UNSETTLED { println!("  ({code}) {why}"); }
            println!("\ntags in neither table (mother guessed; ask DJ):");
            for g in &guesses {
                println!("  ({}) -> {} [{}]  tagged on {} maps; most often beside {} ({} maps)", g.code, g.mother_name, g.mother_civ_name, g.maps, g.sample, g.sample_maps);
            }
        }
        "framecmp" => {
            // how two frames caches differ: andah-sim framecmp <old.bin> <new.bin>
            // (cell-years whose state changes, by civilisation gained)
            let land: grid::Land = prep::load("land.bin")?;
            let a: prep::Frames = prep::load(&args[2])?;
            let b: prep::Frames = prep::load(&args[3])?;
            let civ = |fr: &prep::Frames, f: &prep::Frame, i: usize| -> String {
                let p = f.polity[i];
                if p == 0 { return "none".into(); }
                let pol = &f.polities[p as usize - 1];
                if pol.civ >= 0 { fr.civs[pol.civ as usize].key.clone() } else { format!("{:?}", pol.kind) }
            };
            let mut by: std::collections::BTreeMap<(String, String), (u64, i32, i32)> = Default::default();
            let (mut tot, mut frames_changed) = (0u64, 0);
            for (fa, fb) in a.frames.iter().zip(&b.frames) {
                assert_eq!(fa.year, fb.year);
                let mut any = false;
                for i in 0..land.n {
                    let (x, y) = (civ(&a, fa, i), civ(&b, fb, i));
                    if x != y {
                        tot += 1; any = true;
                        let e = by.entry((x, y)).or_insert((0, fa.year, fa.year));
                        e.0 += 1; e.1 = e.1.min(fa.year); e.2 = e.2.max(fa.year);
                    }
                }
                if any { frames_changed += 1; }
            }
            println!("{tot} cell-frames changed in {frames_changed} of {} frames", a.frames.len());
            let mut v: Vec<_> = by.into_iter().collect();
            v.sort_by(|x, y| y.1 .0.cmp(&x.1 .0).then(x.0.cmp(&y.0)));
            for ((x, y), (n, y0, y1)) in v.iter().take(25) { println!("{n:>8}  {x} -> {y}  ({y0}..{y1})"); }
            let mut gain: std::collections::BTreeMap<String, i64> = Default::default();
            for ((x, y), (n, _, _)) in &v { *gain.entry(y.clone()).or_default() += *n as i64; *gain.entry(x.clone()).or_default() -= *n as i64; }
            let mut g: Vec<_> = gain.into_iter().filter(|t| t.1 != 0).collect();
            g.sort_by(|a, b| b.1.abs().cmp(&a.1.abs()).then(a.0.cmp(&b.0)));
            println!("net cell-frames by state:");
            for (k, n) in g.iter().take(60) { println!("{n:>8}  {k}"); }
            // 1765 alone
            let (fa, fb) = (a.frames.last().unwrap(), b.frames.last().unwrap());
            let n1765 = (0..land.n).filter(|&i| civ(&a, fa, i) != civ(&b, fb, i)).count();
            println!("1765: {n1765} cells change");
        }
        "who" => {
            // who rules given cells in a year: andah-sim who <year> x,y x,y ...
            let land: grid::Land = prep::load("land.bin")?;
            let fr: prep::Frames = prep::load("frames.bin")?;
            let ch = chart::Chart::load()?;
            let y: i32 = args[2].parse()?;
            let f = fr.frames.iter().rev().find(|f| f.year <= y).unwrap();
            for a in &args[3..] {
                let mut it = a.split(',');
                let (x, yy): (usize, usize) = (it.next().unwrap().parse()?, it.next().unwrap().parse()?);
                let li = land.of_grid[yy * grid::GW + x];
                if li == u32::MAX { println!("{a}: sea"); continue; }
                let p = f.polity[li as usize];
                if p == 0 { println!("{a}: none"); continue; }
                let pol = &f.polities[p as usize - 1];
                let civ = if pol.civ >= 0 { let c = &fr.civs[pol.civ as usize]; format!("{} lang={:?} fam={:?}", c.name, c.lang, c.lang.as_ref().and_then(|l| ch.index.get(l)).map(|&i| ch.langs[ch.langs[i].root].id.clone())) } else { "-".into() };
                println!("{a}: {:?} {:?} cells={} {}", pol.kind, pol.rgb, pol.cells, civ);
            }
        }
        "ayuma-cmp" => {
            // the run's languages beside DJ's in Ayuma, 1560/1565
            let name = args.get(2).cloned().unwrap_or("steered".into());
            let land: grid::Land = prep::load("land.bin")?;
            let targets: chart::Targets = prep::load("targets.bin")?;
            let run: sim::Run = prep::load(&format!("run-{name}.bin"))?;
            let hist: langs::History = prep::load(&format!("langs-{name}.bin"))?;
            let k = run.snapshots.iter().position(|x| x.year == 1560).unwrap();
            let lab = &hist.labels[k];
            let (x0, y0, x1, y1) = (590u32, 40u32, 735u32, 215u32);
            let sc = 4;
            let mut img = image::RgbImage::from_pixel((x1 - x0) * sc * 2 + 10, (y1 - y0) * sc, image::Rgb([170, 196, 222]));
            let col = |v: u32| { let h = v.wrapping_mul(2654435761); [(h >> 24) as u8 | 0x40, (h >> 16) as u8 | 0x40, (h >> 8) as u8 | 0x40] };
            for i in 0..land.n {
                let (x, y) = (land.x[i] as u32, land.y[i] as u32);
                if x < x0 || x >= x1 || y < y0 || y >= y1 { continue; }
                for (side, v) in [(0u32, lab[i]), (1, targets.ayuma1565[i])] {
                    let c = if v == u32::MAX { [250, 250, 246] } else { col(v) };
                    for dy in 0..sc { for dx in 0..sc {
                        img.put_pixel(side * ((x1 - x0) * sc + 10) + (x - x0) * sc + dx, (y - y0) * sc + dy, image::Rgb(c));
                    }}
                }
            }
            img.save(grid::cache_dir().join(format!("ayuma-cmp-{name}.png")))?;
        }
        "earth" => {
            // the run against Earth's shape: languages per area, speakers per language
            let name = args.get(2).cloned().unwrap_or("blind".into());
            let land: grid::Land = prep::load("land.bin")?;
            let run: sim::Run = prep::load(&format!("run-{name}.bin"))?;
            let hist: langs::History = prep::load(&format!("langs-{name}.bin"))?;
            for yr in [0, 1500, 1765] {
                let Some(k) = run.snapshots.iter().position(|x| x.year == yr) else { continue };
                let s = &run.snapshots[k];
                let lab = &hist.labels[k];
                let mut pop: std::collections::HashMap<u32, f64> = Default::default();
                let mut by_mass: std::collections::HashMap<u32, (f64, std::collections::HashSet<u32>)> = Default::default();
                let (mut tp, mut tkm) = (0.0, 0.0);
                for i in 0..land.n {
                    if lab[i] == u32::MAX { continue; }
                    *pop.entry(lab[i]).or_default() += s.pop[i] as f64;
                    tp += s.pop[i] as f64; tkm += land.km2[i] as f64;
                    let e = by_mass.entry(land.mass[i]).or_default();
                    e.0 += land.km2[i] as f64; e.1.insert(lab[i]);
                }
                let mut v: Vec<f64> = pop.values().cloned().collect();
                v.sort_by(|a, b| a.partial_cmp(b).unwrap());
                let med = v[v.len() / 2];
                let under10k = v.iter().filter(|&&x| x < 10_000.0).count() as f64 / v.len() as f64;
                let top10: f64 = v.iter().rev().take(10).sum::<f64>() / tp;
                eprintln!("{yr}: {:.0} M people on {:.1} M km2; {} languages = {:.0} per M km2; median {:.0} speakers; {:.0}% under 10,000; biggest ten hold {:.0}%",
                    tp / 1e6, tkm / 1e6, v.len(), v.len() as f64 / (tkm / 1e6), med, under10k * 100.0, top10 * 100.0);
                // languages per area by how long the land has been under states
                {
                    let bands = [(0.0f32, 0.01f32, "undeveloped"), (0.01, 0.33, "development under 1/3"), (0.33, 0.67, "1/3 to 2/3"), (0.67, 0.999, "2/3 to full"), (0.999, 2.0, "fully developed")];
                    for (lo, hi, nm) in bands {
                        let mut km = 0.0; let mut ls: std::collections::HashSet<u32> = Default::default();
                        for i in 0..land.n {
                            if lab[i] == u32::MAX { continue; }
                            let mt = sim::development(s.civ_years[i], s.settled_years[i], &run.params);
                            if mt < lo || mt >= hi { continue; }
                            km += land.km2[i] as f64; ls.insert(lab[i]);
                        }
                        if km > 0.0 { eprintln!("    land {nm}: {:.1} M km2, {} languages touch it, {:.0} per M km2", km / 1e6, ls.len(), ls.len() as f64 / (km / 1e6)); }
                    }
                }
                // languages per area by climate kind (Earth: many small languages
                // in rainforest and mountains, few wide ones on steppe and in
                // the boreal forest: Nichols' residual and spread zones)
                {
                    // the typical size of the language a place speaks, by climate:
                    // the median over places (Earth: rainforest and mountain
                    // languages are small, steppe and boreal ones huge)
                    let names = ["jungle", "savanna", "desert", "steppe", "mediterranean", "temperate", "continental", "boreal", "tundra", "ice"];
                    let mut size: std::collections::HashMap<u32, f64> = Default::default();
                    for i in 0..land.n { if lab[i] != u32::MAX { *size.entry(lab[i]).or_default() += land.km2[i] as f64; } }
                    let med = |f: &dyn Fn(usize) -> bool| -> f64 {
                        let mut v: Vec<f64> = (0..land.n).filter(|&i| lab[i] != u32::MAX && f(i)).map(|i| size[&lab[i]]).collect();
                        if v.is_empty() { return 0.0; }
                        v.sort_by(|a, b| a.partial_cmp(b).unwrap()); v[v.len() / 2] / 1000.0
                    };
                    let mut line = String::new();
                    for bi in 0..prep::BIOMES {
                        let n_b = (0..land.n).filter(|&i| land.biome[i] as usize == bi).count();
                        if n_b > 300 { line += &format!(" {} {:.0},", names[bi], med(&|i| land.biome[i] as usize == bi)); }
                    }
                    eprintln!("    a place's language, median size in 1000 km2, by climate:{line} lowland {:.0}, highland {:.0}", med(&|i| land.band[i] < 5), med(&|i| land.band[i] >= 5));
                }
                // families still spoken: DJ's families plus surviving older peoples
                let mut alive: std::collections::HashSet<u16> = Default::default();
                for i in 0..land.n { if s.main[i] != sim::NONE { alive.insert(s.main[i]); } }
                let fam_alive = alive.iter().filter(|&&k| run.stocks[k as usize].family.is_some()).count();
                eprintln!("    families spoken: {} (DJ's {} + {} older peoples and isolates)", alive.len(), fam_alive, alive.len() - fam_alive);
                let mut masses: Vec<_> = by_mass.into_iter().filter(|(_, e)| e.0 > 2e6).collect();
                masses.sort_by(|a, b| b.1 .0.partial_cmp(&a.1 .0).unwrap());
                for (mi, (km, ls)) in masses { eprintln!("    landmass {mi}: {:.1} M km2, {} languages, {:.0} per M km2", km / 1e6, ls.len(), ls.len() as f64 / (km / 1e6)); }
            }
            // Dialect chains: at a border between two languages of the same
            // stock, how big is the step in speech? On Earth before nation
            // states most such borders are gradual (a chain: neighbours
            // understand each other), and since then many are sharp (standards).
            let r = run.params.radius;
            let fr: prep::Frames = prep::load("frames.bin")?;
            let mut nb = vec![];
            for yr in [-4000, -2000, 0, 1000, 1500, 1700, 1765] {
                let Some(k) = run.snapshots.iter().position(|x| x.year == yr) else { continue };
                let s = &run.snapshots[k];
                let lab = &hist.labels[k];
                let (mut soft, mut all, mut within, mut wn) = (0usize, 0usize, 0.0f64, 0usize);
                let mut steps = vec![];
                for i in 0..land.n {
                    if lab[i] == u32::MAX { continue; }
                    land.neighbours(i, &mut nb);
                    for &j in &nb {
                        if j <= i || lab[j] == u32::MAX || s.main[i] != s.main[j] { continue; }
                        let d: f32 = (0..sim::D).map(|q| (s.d[i][q] - s.d[j][q]).powi(2)).sum::<f32>().sqrt();
                        if lab[i] == lab[j] { within += d as f64; wn += 1; continue; }
                        all += 1; steps.push(d);
                        if d < 0.5 * r { soft += 1; }
                    }
                }
                steps.sort_by(|a, b| a.partial_cmp(b).unwrap());
                if all == 0 { continue; }
                // the step in speech between neighbouring cells of one stock,
                // where a state border runs between them and where none does
                if let Some(f) = fr.frames.iter().filter(|f| f.year <= yr).last() {
                    let (mut a, mut an, mut b, mut bn) = (0.0f64, 0usize, 0.0f64, 0usize);
                    for i in 0..land.n {
                        if lab[i] == u32::MAX || f.polity[i] == 0 { continue; }
                        land.neighbours(i, &mut nb);
                        for &j in &nb {
                            if j <= i || s.main[i] != s.main[j] || f.polity[j] == 0 { continue; }
                            let civ = |p: u16| f.polities[p as usize - 1].kind == prep::Kind::Civ;
                            if !civ(f.polity[i]) || !civ(f.polity[j]) { continue; }
                            let d: f64 = (0..sim::D).map(|q| (s.d[i][q] - s.d[j][q]).powi(2) as f64).sum::<f64>().sqrt();
                            if f.polity[i] != f.polity[j] { a += d; an += 1 } else { b += d; bn += 1 }
                        }
                    }
                    if an > 0 && bn > 0 { eprintln!("{yr:>6}: step in speech across a state border {:.3}, inside a state {:.3} (ratio {:.2})", a / an as f64, b / bn as f64, (a / an as f64) / (b / bn as f64)); }
                }
                eprintln!("{yr:>6}: same-stock language borders: {:.0}% gradual (step under half a language's width); median step {:.3} (inside a language {:.3}); {} border cell pairs",
                    soft as f64 / all as f64 * 100.0, steps[steps.len() / 2], within / wn.max(1) as f64, all);
            }
            // how long languages last, by how big they got
            for (lo, hi) in [(0.0, 20_000.0), (20_000.0, 200_000.0), (200_000.0, 1e12)] {
                let mut life: Vec<i32> = hist.langs.iter().filter(|l| l.max_km2 >= lo && l.max_km2 < hi && l.born > sim::START).filter_map(|l| l.died.map(|d| d - l.born)).filter(|&x| x > 0).collect();
                life.sort();
                if life.is_empty() { continue; }
                eprintln!("languages peaking at {:.0}-{:.0} km2: {} ended; lifespan median {} years, quarter {}-{}", lo, hi, life.len(), life[life.len() / 2], life[life.len() / 4], life[3 * life.len() / 4]);
            }
        }
        "bilingual" => {
            // andah-sim bilingual <run> <year> <out.png> | andah-sim bilingual <run> all
            let name = &args[2];
            let land: grid::Land = prep::load("land.bin")?;
            let run: sim::Run = prep::load(&format!("run-{name}.bin"))?;
            if args.get(3).map(|s| s.as_str()) == Some("all") { bilingual::all(&run, &land)?; } else {
                let yr: i32 = args[3].parse()?;
                let k = run.snapshots.iter().position(|x| x.year == yr).ok_or_else(|| anyhow::anyhow!("no snapshot in {yr}"))?;
                for (a, b, p, km) in bilingual::pairs(&run, &land, &run.snapshots[k]).iter().take(15) { eprintln!("{a:>22} + {b:<22} {:>10.0} speakers {:>10.0} km2", p, km); }
                bilingual::png(&run, &land, &run.snapshots[k], std::path::Path::new(&args[4]), true)?;
            }
        }        "rulers" => {
            // andah-sim rulers <run> <year> <out.png> | andah-sim rulers <run> all
            let name = &args[2];
            let land: grid::Land = prep::load("land.bin")?;
            let run: sim::Run = prep::load(&format!("run-{name}.bin"))?;
            if args.get(3).map(|s| s.as_str()) == Some("all") { rulers::all(&run, &land)?; } else {
                let yr: i32 = args[3].parse()?;
                let k = run.snapshots.iter().position(|x| x.year == yr).ok_or_else(|| anyhow::anyhow!("no snapshot in {yr}"))?;
                for (a, b, p, km) in rulers::pairs(&run, &land, &run.snapshots[k]).iter().take(15) { eprintln!("{a:>22} over {b:<22} {:>10.0} people {:>10.0} km2", p, km); }
                rulers::png(&run, &land, &run.snapshots[k], std::path::Path::new(&args[4]), true)?;
            }
        }
        "gradients" => {
            // andah-sim gradients <run> <year> <out.png> | andah-sim gradients <run> all
            let name = &args[2];
            let land: grid::Land = prep::load("land.bin")?;
            let run: sim::Run = prep::load(&format!("run-{name}.bin"))?;
            // the same languages the run was measured with (the run command's LangParams)
            let lp = langs::LangParams { radius: run.params.radius, edge: run.params.radius * 0.8, ..Default::default() };
            if args.get(3).map(|s| s.as_str()) == Some("all") { gradients::all(&run, &land, &lp)?; } else {
                let yr: i32 = args[3].parse()?;
                let k = run.snapshots.iter().position(|x| x.year == yr).ok_or_else(|| anyhow::anyhow!("no snapshot in {yr}"))?;
                gradients::png(&run, &land, &run.snapshots[k], &lp, std::path::Path::new(&args[4]), true)?;
            }
        }
        "refuges" => {
            // andah-sim refuges <run> <year> <out.png> | andah-sim refuges <run> all
            let name = &args[2];
            let land: grid::Land = prep::load("land.bin")?;
            let run: sim::Run = prep::load(&format!("run-{name}.bin"))?;
            if args.get(3).map(|s| s.as_str()) == Some("all") { refuges::all(&run, &land)?; } else {
                let yr: i32 = args[3].parse()?;
                let k = run.snapshots.iter().position(|x| x.year == yr).ok_or_else(|| anyhow::anyhow!("no snapshot in {yr}"))?;
                match refuges::png(&run, &land, &run.snapshots[k], std::path::Path::new(&args[4]), true)? {
                    Some((ps, _, _)) => for p in ps.iter().take(15) { eprintln!("{:>24} {:<18} {:>9.0} km2", p.people, p.family, p.km2); },
                    None => anyhow::bail!("no snapshot {} years before {yr}", refuges::WINDOW),
                }
            }
        }
        "migrations" => {
            // andah-sim migrations <run> <year> <out.png> | andah-sim migrations <run> all
            let name = &args[2];
            let land: grid::Land = prep::load("land.bin")?;
            let run: sim::Run = prep::load(&format!("run-{name}.bin"))?;
            if args.get(3).map(|s| s.as_str()) == Some("all") { migrations::all(&run, &land)?; } else {
                let yr: i32 = args[3].parse()?;
                let k = run.snapshots.iter().position(|x| x.year == yr).ok_or_else(|| anyhow::anyhow!("no snapshot in {yr}"))?;
                let st = migrations::steps(&run, &land);
                migrations::png(&run, &land, &run.snapshots[k], &st, std::path::Path::new(&args[4]), true)?;
            }
        }
        "render" => {
            // andah-sim render <run name> <year> <out.png> [--plain]: one labelled map
            let name = &args[2];
            let yr: i32 = args[3].parse()?;
            let land: grid::Land = prep::load("land.bin")?;
            let run: sim::Run = prep::load(&format!("run-{name}.bin"))?;
            let hist: langs::History = prep::load(&format!("langs-{name}.bin"))?;
            let k = run.snapshots.iter().position(|x| x.year == yr).unwrap();
            // --plain: no fading of what historians could not know (for comparing runs)
            let mut snap = run.snapshots[k].clone();
            if args.iter().any(|a| a == "--plain") { snap.known = vec![true; land.n]; }
            render::century_png(&run, &land, &snap, Some(&hist.labels[k]), &[], std::path::Path::new(&args[4]))?;
        }
        "compare" => {
            // two independent runs side by side: how much of the world speaks
            // "the same" language in both (matched one to one by overlap)
            let (a, b) = (&args[2], &args[3]);
            let land: grid::Land = prep::load("land.bin")?;
            let ra: sim::Run = prep::load(&format!("run-{a}.bin"))?;
            let ha: langs::History = prep::load(&format!("langs-{a}.bin"))?;
            let rb: sim::Run = prep::load(&format!("run-{b}.bin"))?;
            let hb: langs::History = prep::load(&format!("langs-{b}.bin"))?;
            for yr in [-8000, -4000, -2000, 0, 1000, 1500, 1765] {
                let (Some(ka), Some(kb)) = (ra.snapshots.iter().position(|s| s.year == yr), rb.snapshots.iter().position(|s| s.year == yr)) else { continue };
                let (sa, sb) = (&ra.snapshots[ka], &rb.snapshots[kb]);
                let (mut same_stock, mut tot) = (0.0, 0.0);
                for i in 0..land.n {
                    if sa.main[i] == sim::NONE || sb.main[i] == sim::NONE { continue; }
                    tot += land.km2[i] as f64;
                    let fa = ra.stocks[sa.main[i] as usize].family;
                    let fb = rb.stocks[sb.main[i] as usize].family;
                    if fa == fb && (fa.is_some() || sa.main[i] == sb.main[i]) { same_stock += land.km2[i] as f64; }
                }
                let (l, half, nt) = score::lang_score(&land, &ha.labels[ka], &hb.labels[kb]);
                eprintln!("{:>6}: same family or people on {:.0}% of land; {:.0}% of land in matching languages; {half} of {nt} languages of {b} matched over half", yr, same_stock / tot * 100.0, l * 100.0);
            }
        }
        "placelayers" => {
            // andah-sim placelayers: each canon city's name layers and ghost names (reads JSON only)
            placelayers::all()?;
        }
        "lost" => {
            // andah-sim lost [run]: wordlists, causes of death and place names for the lost languages
            let name = args.get(2).cloned().unwrap_or("steered".into());
            let land: grid::Land = prep::load("land.bin")?;
            let fr: prep::Frames = prep::load("frames.bin")?;
            let faith: Vec<prep::FaithMap> = prep::load("faith.bin")?;
            let ch = chart::Chart::load()?;
            let run: sim::Run = prep::load(&format!("run-{name}.bin"))?;
            let hist: langs::History = prep::load(&format!("langs-{name}.bin"))?;
            lost::write(&name, &run, &hist, &land, &fr, &faith, &ch)?;
        }
        "standards" => {
            // andah-sim standards: candidate birth years from DJ's yearly maps
            let land: grid::Land = prep::load("land.bin")?;
            let fr: prep::Frames = prep::load("frames.bin")?;
            let ch = chart::Chart::load()?;
            let t: chart::Targets = prep::load("targets.bin")?;
            standards::write(&land, &fr, &ch, &t)?;
        }
        "holy" => {
            // andah-sim holy <out.png>: each faith's first land on DJ's religion
            // maps, labelled with the holy language proposed for it, drawn on
            // his 1765 religion map
            let land: grid::Land = prep::load("land.bin")?;
            let faith: Vec<prep::FaithMap> = prep::load("faith.bin")?;
            let picks: [(&str, &str); 7] = [("Kallimethra", "Aram?"), ("Kelhari", "Classical Ukhdari"), ("Imarel", "Old Quian"), ("Thessovai", "Old Osnealan"), ("Srivandha", "Old Sakernlesi"), ("Passanu", "Old Passonin"), ("Tzinalli", "Old Arten")];
            let base = std::path::Path::new("C:/Users/danny/Documents/Andah Hisotry/Relisogus history/31. 1765  AFA.png");
            let mut img = image::open(base)?.to_rgb8();
            let (w, hgt) = img.dimensions();
            let f = render::font().expect("font");
            for (name, lang) in picks {
                let Some(fi) = prep::FAITHS.iter().position(|x| *x == name) else { continue };
                let mut sorted: Vec<&prep::FaithMap> = faith.iter().collect();
                sorted.sort_by_key(|m| m.year);
                let Some(m) = sorted.iter().find(|m| m.faith.iter().filter(|&&v| v as usize == fi).count() > 20) else { continue };
                let (mut sx, mut sy, mut c) = (0f64, 0f64, 0f64);
                for i in 0..land.n { if m.faith[i] as usize == fi { sx += land.x[i] as f64; sy += land.y[i] as f64; c += 1.0; } }
                let (gx, gy) = (sx / c, sy / c);
                let (px, py) = ((gx / grid::GW as f64 * w as f64) as i32, (gy / grid::GH as f64 * hgt as f64) as i32);
                for dx in -6..=6 { for dy in -6..=6 { if dx * dx + dy * dy <= 36 { let (x, y) = (px + dx, py + dy); if x >= 0 && y >= 0 && (x as u32) < w && (y as u32) < hgt { img.put_pixel(x as u32, y as u32, image::Rgb([0, 0, 0])); } } } }
                let label = format!("{name}: {lang} (first seen {})", render::year_label(m.year));
                let size = (hgt as f32 / 45.0).max(16.0);
                for (ox, oy) in [(-2, 0), (2, 0), (0, -2), (0, 2)] { render::text(&mut img, &f, px + 10 + ox, py - 8 + oy, size, &label, [255, 255, 255]); }
                render::text(&mut img, &f, px + 10, py - 8, size, &label, [0, 0, 0]);
                eprintln!("{label} at {gx:.0},{gy:.0}");
            }
            img.save(&args[2])?;
        }
        "cell" => {
            // andah-sim cell <run> x,y ...: development figures at the last snapshot
            let land: grid::Land = prep::load("land.bin")?;
            let run: sim::Run = prep::load(&format!("run-{}.bin", args[2]))?;
            let s = run.snapshots.last().unwrap();
            for xy in &args[3..] {
                let v: Vec<usize> = xy.split(',').map(|t| t.parse().unwrap()).collect();
                let g = land.of_grid[v[1] * grid::GW + v[0]];
                if g == u32::MAX { eprintln!("{xy}: sea"); continue; }
                let i = g as usize;
                eprintln!("{xy}: civ years {}, settled years {}, development {:.2}, stock {}", s.civ_years[i], s.settled_years[i], sim::development(s.civ_years[i], s.settled_years[i], &run.params), run.stocks[s.main[i] as usize].name);
            }
        }
        "targets" => {
            let land: grid::Land = prep::load("land.bin")?;
            let ch = chart::Chart::load()?;
            let t = chart::build_targets(&land, &ch)?;
            let cov = |v: &Vec<u32>| v.iter().filter(|&&x| x != u32::MAX).count();
            eprintln!("ayuma1565 cells {}, commoners1765 cells {}, family cells {} of {}", cov(&t.ayuma1565), cov(&t.commoners1765), t.family1765.iter().filter(|&&x| x != u16::MAX).count(), land.n);
            let mut area: std::collections::BTreeMap<String, f64> = Default::default();
            for i in 0..land.n { if t.family1765[i] != u16::MAX { *area.entry(t.fam_names[t.family1765[i] as usize].0.clone()).or_default() += land.km2[i] as f64 / 1e6; } }
            for (k, v) in &area { eprintln!("  {k}: {v:.2} M km2"); }
            prep::save("targets.bin", &t)?;
            debug_targets(&land, &t)?;
        }
        _ => {
            eprintln!("usage: andah-sim prep [land|faith|frames|all]");
        }
    }
    Ok(())
}

#[allow(dead_code)]
pub fn debug_frame(year: i32) -> Result<()> {
    let land: grid::Land = prep::load("land.bin")?;
    let fr: prep::Frames = prep::load("frames.bin")?;
    eprintln!("{} frames, years {}..{}", fr.frames.len(), fr.frames.first().unwrap().year, fr.frames.last().unwrap().year);
    let f = fr.frames.iter().min_by_key(|f| (f.year - year).abs()).unwrap();
    let mut img = image::RgbImage::from_pixel(grid::GW as u32, grid::GH as u32, image::Rgb([110, 147, 191]));
    let mut civ_cells = 0;
    for i in 0..land.n {
        let p = f.polity[i];
        let c = if p == 0 { [255, 0, 255] } else {
            let pol = &f.polities[p as usize - 1];
            if pol.kind == prep::Kind::Civ { civ_cells += 1; }
            // shade each polity a little so borders show
            let h = (p as u32).wrapping_mul(2654435761) >> 28;
            let d = (h as i32 % 5) * 6 - 12;
            [(pol.rgb[0] as i32 + d).clamp(0, 255) as u8, (pol.rgb[1] as i32 + d).clamp(0, 255) as u8, (pol.rgb[2] as i32 + d).clamp(0, 255) as u8]
        };
        img.put_pixel(land.x[i] as u32, land.y[i] as u32, image::Rgb(c));
    }
    let named = f.polities.iter().filter(|p| p.kind == prep::Kind::Civ && p.civ < 0).count();
    eprintln!("year {}: {} polities, {} civ cells, {} civ polities without a civ match", f.year, f.polities.len(), civ_cells, named);
    img.save(grid::cache_dir().join(format!("debug-frame-{}.png", f.year)))?;
    Ok(())
}

fn debug_targets(land: &grid::Land, t: &chart::Targets) -> Result<()> {
    let mut img = image::RgbImage::from_pixel(grid::GW as u32, grid::GH as u32 * 2, image::Rgb([110, 147, 191]));
    for i in 0..land.n {
        let f = t.family1765[i];
        let c = if f == u16::MAX { [255, 0, 255] } else { let h = (f as u32).wrapping_mul(2654435761); [(h >> 24) as u8, (h >> 16) as u8, (h >> 8) as u8] };
        img.put_pixel(land.x[i] as u32, land.y[i] as u32, image::Rgb(c));
        let a = t.commoners1765[i];
        let c2 = if a == u32::MAX { [255, 0, 255] } else { let h = a.wrapping_mul(2654435761); [(h >> 24) as u8, (h >> 16) as u8, (h >> 8) as u8] };
        let c2 = if t.ayuma1565[i] != u32::MAX { [c2[0] / 2, c2[1] / 2, c2[2] / 2] } else { c2 };
        img.put_pixel(land.x[i] as u32, land.y[i] as u32 + grid::GH as u32, image::Rgb(c2));
    }
    // homelands
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(grid::root().join("sim/config/families.json"))?)?;
    for f in v["families"].as_array().unwrap() {
        let (x, y) = (f["x"].as_i64().unwrap() as i32, f["y"].as_i64().unwrap() as i32);
        let on = land.of_grid[(y as usize) * grid::GW + x as usize] != u32::MAX;
        eprintln!("homeland {} at {x},{y}: {}", f["family"], if on { "land" } else { "SEA" });
        for d in -3i32..=3 { for (dx, dy) in [(d, 0), (0, d)] {
            let (px, py) = ((x + dx).clamp(0, 999) as u32, (y + dy).clamp(0, 499) as u32);
            img.put_pixel(px, py, image::Rgb([0, 0, 0]));
        }}
    }
    img.save(grid::cache_dir().join("debug-targets.png"))?;
    Ok(())
}
