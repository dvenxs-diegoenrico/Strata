//! Normal maps for the 3D billboards (port of `render_characters.normal_map_cell` / `normal_sheet`).
//! Encoding: rgb = n * 0.5 + 0.5 with +x right, +y up, +z toward the viewer; alpha = sprite alpha.

use crate::canvas::pyround;
use image::{Rgba, RgbaImage};

const RADIUS: i32 = 3;
const FLAT: [u8; 3] = [128, 128, 255];

pub fn normal_cell(cell: &RgbaImage) -> RgbaImage {
    let (w, h) = (cell.width() as i32, cell.height() as i32);
    let opaque = |x: i32, y: i32| cell.get_pixel(x as u32, y as u32)[3] > 0;
    let mut out = RgbaImage::from_pixel(w as u32, h as u32, Rgba([FLAT[0], FLAT[1], FLAT[2], 0]));
    let pts: Vec<(i32, i32)> = (0..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .filter(|&(x, y)| opaque(x, y))
        .collect();
    if pts.is_empty() {
        return out;
    }
    if pts.len() as i32 == w * h {
        for (x, y) in pts {
            out.put_pixel(x as u32, y as u32, Rgba([FLAT[0], FLAT[1], FLAT[2], 255]));
        }
        return out;
    }
    let top = pts.iter().map(|p| p.1).min().unwrap_or(0);
    let bot = pts.iter().map(|p| p.1).max().unwrap_or(0);
    let span = 1.max(bot - top) as f64;
    let r = RADIUS as f64;
    // Steps to the first transparent pixel (outside the cell counts as solid), capped at RADIUS.
    let run = |x: i32, y: i32, dx: i32, dy: i32| -> i32 {
        for k in 1..=RADIUS {
            let (nx, ny) = (x + dx * k, y + dy * k);
            if !(0..w).contains(&nx) || !(0..h).contains(&ny) {
                return RADIUS;
            }
            if !opaque(nx, ny) {
                return k;
            }
        }
        RADIUS
    };
    for (x, y) in pts {
        let (a_l, a_r) = (
            1.0 - run(x, y, -1, 0) as f64 / r,
            1.0 - run(x, y, 1, 0) as f64 / r,
        );
        let (a_u, a_d) = (
            1.0 - run(x, y, 0, -1) as f64 / r,
            1.0 - run(x, y, 0, 1) as f64 / r,
        );
        let nx = (a_r - a_l) * 0.9;
        let ny = (a_u - a_d) * 0.9 + 0.30 * (0.5 - (y - top) as f64 / span);
        let nz2 = 1.0 - nx * nx - ny * ny;
        let nz = if nz2 > 0.1 { nz2.sqrt() } else { 0.1f64.sqrt() };
        let ln = (nx * nx + ny * ny + nz * nz).sqrt();
        let enc = |v: f64| pyround(((v / ln) * 0.5 + 0.5) * 255.0) as u8;
        out.put_pixel(x as u32, y as u32, Rgba([enc(nx), enc(ny), enc(nz), 255]));
    }
    out
}

/// Per-cell, so edges never leak between sprites; same UV layout as `sheet`.
pub fn normal_sheet(sheet: &RgbaImage, cw: u32, ch: u32) -> RgbaImage {
    let mut out = RgbaImage::from_pixel(
        sheet.width(),
        sheet.height(),
        Rgba([FLAT[0], FLAT[1], FLAT[2], 0]),
    );
    for cy in (0..sheet.height()).step_by(ch as usize) {
        for cx in (0..sheet.width()).step_by(cw as usize) {
            let cell = image::imageops::crop_imm(sheet, cx, cy, cw, ch).to_image();
            image::imageops::replace(&mut out, &normal_cell(&cell), cx as i64, cy as i64);
        }
    }
    out
}
