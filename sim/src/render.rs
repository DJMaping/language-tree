//! Pictures of a run: one map per century, coloured by family (DJ's family-map
//! colours) and shaded by dialect, with the year and a legend.

use crate::grid::*;
use crate::sim::{Run, Snapshot, D, NONE};
use ab_glyph::{FontRef, PxScale};
use anyhow::Result;
use image::{Rgb, RgbImage};

pub fn font() -> Option<FontRef<'static>> {
    let bytes = std::fs::read("C:/Windows/Fonts/segoeui.ttf").or_else(|_| std::fs::read("C:/Windows/Fonts/arial.ttf")).ok()?;
    let leaked: &'static [u8] = Box::leak(bytes.into_boxed_slice());
    FontRef::try_from_slice(leaked).ok()
}

pub fn year_label(y: i32) -> String {
    if y < 0 { format!("{} BFA", -y) } else { format!("{} AFA", y) }
}

fn shade(rgb: [u8; 3], d: &[f32; D], amp: f32) -> [u8; 3] {
    let a = (d[0] * amp).clamp(-40.0, 40.0);
    let b = (d[1] * amp).clamp(-40.0, 40.0);
    [
        (rgb[0] as f32 + a).clamp(0.0, 255.0) as u8,
        (rgb[1] as f32 + b).clamp(0.0, 255.0) as u8,
        (rgb[2] as f32 - 0.5 * (a + b)).clamp(0.0, 255.0) as u8,
    ]
}

/// The map at one snapshot, `scale` pixels per cell.
pub fn map(run: &Run, land: &Land, snap: &Snapshot, scale: u32, lang_id: Option<&[u32]>) -> RgbImage {
    let mut img = RgbImage::from_pixel(GW as u32 * scale, GH as u32 * scale, Rgb([170, 196, 222]));
    let mut col = vec![[0u8; 3]; land.n];
    for i in 0..land.n {
        let m = snap.main[i];
        col[i] = if m == NONE || snap.pop[i] <= 0.0 { [250, 250, 246] } else {
            let st = &run.stocks[m as usize];
            let mut c = shade(st.rgb, &snap.d[i], 45.0);
            // a mixed place shows its second speech as a lighter tint
            if snap.second[i] != NONE && snap.second_share[i] > 0.25 {
                let o = run.stocks[snap.second[i] as usize].rgb;
                for k in 0..3 { c[k] = ((c[k] as u32 * 2 + o[k] as u32) / 3) as u8; }
            }
            c
        };
    }
    for i in 0..land.n {
        let (x, y) = (land.x[i] as u32 * scale, land.y[i] as u32 * scale);
        // language borders: a darker edge where the neighbour is another language
        let border = lang_id.map(|l| {
            let r = if land.x[i] as usize + 1 < GW { land.of_grid[land.y[i] as usize * GW + land.x[i] as usize + 1] } else { u32::MAX };
            let b = if (land.y[i] as usize) + 1 < GH { land.of_grid[(land.y[i] as usize + 1) * GW + land.x[i] as usize] } else { u32::MAX };
            (r != u32::MAX && l[r as usize] != l[i]) || (b != u32::MAX && l[b as usize] != l[i])
        }).unwrap_or(false);
        for dy in 0..scale {
            for dx in 0..scale {
                let mut c = col[i];
                if border && (dx == scale - 1 || dy == scale - 1) { c = [(c[0] as u32 * 3 / 4) as u8, (c[1] as u32 * 3 / 4) as u8, (c[2] as u32 * 3 / 4) as u8]; }
                // what Andah's historians could not know: faded, with a faint
                // hatch (DJ, 19 Dec 2026: "show faded, or show that it's
                // reconstructed")
                if !snap.known[i] {
                    c = [((c[0] as u32 + 2 * 246) / 3) as u8, ((c[1] as u32 + 2 * 246) / 3) as u8, ((c[2] as u32 + 2 * 242) / 3) as u8];
                    if (dx + dy) % 4 == 0 && dy % 2 == 0 && scale >= 2 { c = [c[0].saturating_sub(14), c[1].saturating_sub(14), c[2].saturating_sub(14)]; }
                }
                img.put_pixel(x + dx, y + dy, Rgb(c));
            }
        }
    }
    img
}

pub fn text(img: &mut RgbImage, f: &FontRef, x: i32, y: i32, size: f32, s: &str, c: [u8; 3]) {
    imageproc::drawing::draw_text_mut(img, Rgb(c), x, y, PxScale::from(size), f, s);
}

/// Labelled century map with a legend of the families.
pub fn century_png(run: &Run, land: &Land, snap: &Snapshot, lang_id: Option<&[u32]>, labels: &[(i32, i32, String)], path: &std::path::Path) -> Result<()> {
    century_png_cities(run, land, snap, lang_id, labels, &[], path)
}

/// The same with the bigger cities named as their language of that century says (data/sim/city-names.json): (grid x, grid y, name).
pub fn century_png_cities(run: &Run, land: &Land, snap: &Snapshot, lang_id: Option<&[u32]>, labels: &[(i32, i32, String)], cities: &[(i32, i32, String)], path: &std::path::Path) -> Result<()> {
    let scale = 2;
    let mut img = map(run, land, snap, scale, lang_id);
    if let Some(f) = font() {
        text(&mut img, &f, 20, 14, 44.0, &year_label(snap.year), [20, 20, 30]);
        let mut y = 70;
        for (k, name) in run.families.iter().enumerate() {
            let c = run.stocks[k].rgb;
            imageproc::drawing::draw_filled_rect_mut(&mut img, imageproc::rect::Rect::at(20, y).of_size(22, 16), Rgb(c));
            text(&mut img, &f, 48, y - 3, 18.0, name, [20, 20, 30]);
            y += 21;
        }
        imageproc::drawing::draw_filled_rect_mut(&mut img, imageproc::rect::Rect::at(20, y).of_size(22, 16), Rgb([160, 150, 135]));
        text(&mut img, &f, 48, y - 3, 18.0, "older peoples (invented)", [20, 20, 30]);
        y += 21;
        text(&mut img, &f, 20, y, 16.0, "faded: reconstructed, unknown to Andah's historians", [20, 20, 30]);
        for (x, yy, s) in labels {
            text(&mut img, &f, x * scale as i32 + 1, yy * scale as i32 + 1, 15.0, s, [255, 255, 255]);
            text(&mut img, &f, x * scale as i32, yy * scale as i32, 15.0, s, [10, 10, 20]);
        }
        for (x, yy, s) in cities {
            let (px, py) = (x * scale as i32, yy * scale as i32);
            imageproc::drawing::draw_filled_circle_mut(&mut img, (px, py), 4, Rgb([255, 255, 255]));
            imageproc::drawing::draw_filled_circle_mut(&mut img, (px, py), 3, Rgb([140, 20, 20]));
            text(&mut img, &f, px + 8, py - 12, 19.0, s, [255, 255, 255]);
            text(&mut img, &f, px + 7, py - 13, 19.0, s, [70, 5, 5]);
        }
    }
    img.save(path)?;
    Ok(())
}
