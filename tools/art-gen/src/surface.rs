//! Layered surface maps (port of `render_surface.py`): R brush/strata detail (128 neutral), G edge wear,
//! B contact shadow / AO, A sprite alpha. Data maps, exempt from the palette.

use crate::rng::seeded_rng;
use image::{Rgba, RgbaImage};

const NEUTRAL: i32 = 128;

fn lum(p: &Rgba<u8>) -> f64 {
    0.299 * p[0] as f64 + 0.587 * p[1] as f64 + 0.114 * p[2] as f64
}

pub fn surface_cell(cell: &RgbaImage, key: &str) -> RgbaImage {
    let (w, h) = (cell.width() as i32, cell.height() as i32);
    let mut rng = seeded_rng(&["surface", key]);
    #[allow(clippy::approx_constant)]
    // the Python generator used the literal 6.283; parity needs the same bits
    let phase = rng.random() * 6.283;
    let tilt = rng.uniform(-0.25, 0.25);
    let mut stroke = vec![0i32; (w * h) as usize];
    for _ in 0..6.max(w * h / 40) {
        let x0 = rng.randrange(0, w);
        let y0 = rng.randrange(0, h);
        let ln = rng.randint(2, 5);
        let v = rng.choice(&[-14, -8, 8, 14]);
        for k in 0..ln {
            let (xx, yy) = (x0 + k, y0 + (tilt * k as f64).round_ties_even() as i32);
            if (0..w).contains(&xx) && (0..h).contains(&yy) {
                stroke[(yy * w + xx) as usize] = v;
            }
        }
    }
    let at = |x: i32, y: i32| cell.get_pixel(x as u32, y as u32);
    let opaque = |x: i32, y: i32| (0..w).contains(&x) && (0..h).contains(&y) && at(x, y)[3] > 0;
    let lums: Vec<f64> = (0..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .map(|(x, y)| if opaque(x, y) { lum(at(x, y)) } else { 0.0 })
        .collect();
    let rows: Vec<i32> = (0..h).filter(|&y| (0..w).any(|x| opaque(x, y))).collect();
    let base_y = rows.iter().copied().max().unwrap_or(h - 1);
    let mut out = RgbaImage::from_pixel(w as u32, h as u32, Rgba([NEUTRAL as u8, 0, 255, 0]));
    for y in 0..h {
        for x in 0..w {
            if !opaque(x, y) {
                continue;
            }
            let mut nb: Vec<f64> = vec![];
            for yy in (y - 1).max(0)..(y + 2).min(h) {
                for xx in (x - 1).max(0)..(x + 2).min(w) {
                    if opaque(xx, yy) && (xx, yy) != (x, y) {
                        nb.push(lums[(yy * w + xx) as usize]);
                    }
                }
            }
            let l = lums[(y * w + x) as usize];
            let avg = if nb.is_empty() {
                l
            } else {
                nb.iter().sum::<f64>() / nb.len() as f64
            };
            let rim = [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)]
                .iter()
                .any(|&(xx, yy)| !opaque(xx, yy));
            let (fx, fy) = (x as f64, y as f64);
            let strata = 18.0 * (fy * 0.95 + phase + 0.35 * (fx * 0.4 + phase).sin()).sin();
            let r = ((NEUTRAL as f64 + strata + stroke[(y * w + x) as usize] as f64) as i32)
                .clamp(0, 255);
            let g = if (rim && nb.len() < 8) || l > avg + 12.0 {
                255
            } else {
                0
            };
            let mut b = 255;
            if l < avg - 12.0 {
                b -= 70;
            }
            let d = base_y - y;
            if (0..3).contains(&d) && rows.len() > 6 {
                b -= (3 - d) * 30;
            }
            out.put_pixel(
                x as u32,
                y as u32,
                Rgba([r as u8, g as u8, b.max(0) as u8, 255]),
            );
        }
    }
    out
}

/// One cell at a time, so nothing leaks between sprites; same UV layout as `sheet`.
pub fn surface_sheet(sheet: &RgbaImage, cw: u32, ch: u32) -> RgbaImage {
    let mut out = RgbaImage::from_pixel(
        sheet.width(),
        sheet.height(),
        Rgba([NEUTRAL as u8, 0, 255, 0]),
    );
    let cols = sheet.width() / cw;
    for cy in (0..sheet.height()).step_by(ch as usize) {
        for cx in (0..sheet.width()).step_by(cw as usize) {
            let n = (cy / ch) * cols + cx / cw;
            let cell = image::imageops::crop_imm(sheet, cx, cy, cw, ch).to_image();
            let m = surface_cell(&cell, &format!("{cw}x{ch}:{n}"));
            image::imageops::replace(&mut out, &m, cx as i64, cy as i64);
        }
    }
    out
}
