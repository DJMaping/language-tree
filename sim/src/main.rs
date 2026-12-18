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
            }
            prep::save(&format!("run-{name}.bin"), &run)?;
            prep::save(&format!("langs-{name}.bin"), &hist)?;
            eprintln!("done in {:.0}s", t0.elapsed().as_secs_f64());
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
                let mut masses: Vec<_> = by_mass.into_iter().filter(|(_, e)| e.0 > 2e6).collect();
                masses.sort_by(|a, b| b.1 .0.partial_cmp(&a.1 .0).unwrap());
                for (mi, (km, ls)) in masses { eprintln!("    landmass {mi}: {:.1} M km2, {} languages, {:.0} per M km2", km / 1e6, ls.len(), ls.len() as f64 / (km / 1e6)); }
            }
            // how long languages last, by how big they got
            for (lo, hi) in [(0.0, 20_000.0), (20_000.0, 200_000.0), (200_000.0, 1e12)] {
                let mut life: Vec<i32> = hist.langs.iter().filter(|l| l.max_km2 >= lo && l.max_km2 < hi && l.born > sim::START).filter_map(|l| l.died.map(|d| d - l.born)).filter(|&x| x > 0).collect();
                life.sort();
                if life.is_empty() { continue; }
                eprintln!("languages peaking at {:.0}-{:.0} km2: {} ended; lifespan median {} years, quarter {}-{}", lo, hi, life.len(), life[life.len() / 2], life[life.len() / 4], life[3 * life.len() / 4]);
            }
        }
        "render" => {
            // andah-sim render <run name> <year> <out.png>: one labelled map
            let name = &args[2];
            let yr: i32 = args[3].parse()?;
            let land: grid::Land = prep::load("land.bin")?;
            let run: sim::Run = prep::load(&format!("run-{name}.bin"))?;
            let hist: langs::History = prep::load(&format!("langs-{name}.bin"))?;
            let k = run.snapshots.iter().position(|x| x.year == yr).unwrap();
            render::century_png(&run, &land, &run.snapshots[k], Some(&hist.labels[k]), &[], std::path::Path::new(&args[4]))?;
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
