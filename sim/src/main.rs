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
            eprintln!("loaded in {:.0}s; running {name}", t0.elapsed().as_secs_f64());
            let run = sim::run(&w, &p)?;
            eprintln!("ran in {:.0}s; {} contact records", t0.elapsed().as_secs_f64(), run.contact.len());
            let last = run.snapshots.last().unwrap();
            let sc = score::family_score(&run, &land, &targets, last);
            eprintln!("family match 1765: {:.1}%", sc.overall * 100.0);
            for (f, (km, ok, runkm)) in &sc.per_family { eprintln!("  {f:<18} DJ {:>6.2} M km2, right {:>5.1}%, run {:>6.2} M km2", km / 1e6, ok * 100.0, runkm / 1e6); }
            let dir = grid::cache_dir().join(format!("run-{name}"));
            std::fs::create_dir_all(&dir)?;
            for s in run.snapshots.iter().filter(|s| (s.year - sim::START) % 1000 == 0 || s.year >= -3000 && (s.year - sim::START) % 500 == 0 || s.year == sim::END) {
                render::century_png(&run, &land, s, None, &[], &dir.join(format!("{}.png", s.year)))?;
            }
            prep::save(&format!("run-{name}.bin"), &run)?;
            eprintln!("done in {:.0}s", t0.elapsed().as_secs_f64());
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
