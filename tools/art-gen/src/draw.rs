//! Shared drawing helpers (from `render_tiles.py`).

use crate::canvas::{Canvas, Name};

pub const T: i32 = 24;

/// Disc lit from the top-left: highlight cap, shadow crescent bottom-right.
pub fn lit_disc(c: &mut Canvas, cx: f64, cy: f64, r: f64, mid: Name, lo: Name, hi: Name) {
    c.disc(cx, cy, r, mid);
    c.disc(cx - r * 0.32, cy - r * 0.32, r * 0.55, hi);
    for y in 0..T {
        for x in 0..T {
            let (dx, dy) = (x as f64 - cx, y as f64 - cy);
            if dx * dx + dy * dy <= r * r && dx + dy >= r * 0.95 {
                c.px(x, y, lo);
            }
        }
    }
}
