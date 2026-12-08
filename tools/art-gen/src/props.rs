//! Weather overlays, free-standing world elements and scatter props (port of `render_tiles.py`, second half).

use crate::canvas::{Canvas, Name};
use crate::draw::{lit_disc, T};
use crate::rng::PyRandom;
use crate::shading::dark_partner;

pub fn render_effect(kind: &str, rng: &mut PyRandom) -> Result<Canvas, String> {
    let mut c = Canvas::new(T, T);
    match kind {
        "rain" => {
            for (x, y) in [
                (3, 1),
                (11, 4),
                (19, 2),
                (7, 9),
                (16, 11),
                (1, 14),
                (22, 15),
                (10, 18),
                (5, 21),
                (18, 20),
            ] {
                let x = x + rng.choice(&[0, 1]);
                c.px(x + 1, y, "water_foam");
                c.px(x + 1, y + 1, "water_foam");
                c.px(x, y + 2, "water_shallow");
                c.px(x, y + 3, "water_shallow");
            }
        }
        "ashfall" => {
            for (x, y) in [
                (2, 2),
                (14, 1),
                (20, 7),
                (8, 8),
                (3, 14),
                (16, 15),
                (11, 20),
                (21, 21),
            ] {
                let x = x + rng.choice(&[0, 1]);
                c.rect(x, y, x + 1, y + 1, "dust");
                c.px(x, y + 2, "rock_mid");
                c.px(x - 1, y + 3, "rock_mid");
            }
        }
        "fog" => {
            for (x, y, w) in [(2, 7, 10), (11, 18, 11)] {
                let x = x + rng.choice(&[-1, 0, 1]);
                c.hline(x + 1, x + w - 2, y, "aged_paper");
                c.hline(x + 3, x + w - 4, y + 1, "plaster_shadow");
            }
        }
        _ => return Err(format!("unknown effect {kind}")),
    }
    Ok(c)
}

pub fn render_element(kind: &str) -> Result<Canvas, String> {
    let mut c = Canvas::new(T, T);
    match kind {
        "boat" => {
            let spans = [(2, 21), (3, 20), (4, 19), (5, 18), (7, 16)];
            for (i, (x0, x1)) in spans.iter().enumerate() {
                c.hline(*x0, *x1, 16 + i as i32, "wood_mid");
            }
            c.hline(2, 21, 16, "wood_light");
            c.hline(4, 19, 18, "terracotta");
            c.hline(7, 16, 20, "wood_dark");
            c.vline(11, 3, 15, "wood_dark");
            for y in 4..15 {
                let w = (y - 3) * 7 / 11;
                c.hline(12, 12 + w, y, "cloth_undyed");
                if w >= 2 {
                    c.px(12 + w, y, "cloth_undyed_dark");
                }
            }
            c.hline(5, 10, 15, "cloth_undyed_dark");
            c.rect(6, 13, 7, 15, "wood_dark");
            c.outline_sel(dark_partner);
        }
        "gull_up" | "gull_down" => {
            let up = kind == "gull_up";
            c.rect(10, 11, 13, 12, "bone");
            c.hline(10, 13, 13, "dust");
            c.hline(14, 15, 11, "brass");
            let wing = if up {
                [
                    (9, 10),
                    (8, 9),
                    (7, 8),
                    (6, 7),
                    (14, 10),
                    (15, 9),
                    (16, 8),
                    (17, 7),
                ]
            } else {
                [
                    (9, 12),
                    (8, 13),
                    (7, 13),
                    (6, 14),
                    (14, 12),
                    (15, 13),
                    (16, 13),
                    (17, 14),
                ]
            };
            for (x, y) in wing {
                c.px(x, y, "bone");
                c.px(x, if up { y + 1 } else { y - 1 }, "dust");
            }
            c.hline(6, 7, wing[3].1, "warm_charcoal");
            c.hline(16, 17, wing[7].1, "warm_charcoal");
            c.outline_sel(dark_partner);
        }
        "smoke_a" | "smoke_b" | "smoke_c" => {
            let r = match kind {
                "smoke_a" => 3.4,
                "smoke_b" => 4.6,
                _ => 6.3,
            };
            let (body, lit, shade): (Name, Name, Name) = if kind != "smoke_c" {
                ("plaster_shadow", "aged_paper", "dust")
            } else {
                ("dust", "plaster_shadow", "rock_light")
            };
            let cy = (16 - r as i32) as f64;
            c.disc(12.0, cy, r, shade);
            c.disc(11.4, cy - 0.6, r - 0.8, body);
            c.disc(12.0 - r * 0.35, cy - r * 0.35, r * 0.5, lit);
            if kind == "smoke_c" {
                c.disc_clear(12.0 + r * 0.7, cy + r * 0.7, r * 0.55);
                c.disc_clear(12.0 - r * 0.8, cy + r * 0.8, r * 0.45);
            }
        }
        _ => return Err(format!("unknown element {kind}")),
    }
    Ok(c)
}

pub fn render_prop(kind: &str, rng: &mut PyRandom) -> Result<Canvas, String> {
    let mut c = Canvas::new(T, T);
    let mut j = || rng.choice(&[-1, 0, 1]);
    match kind {
        "tree_round" => {
            c.rect(11, 14, 12, 21, "wood_mid");
            c.vline(12, 14, 21, "wood_dark");
            c.hline(9, 14, 21, "wood_dark");
            let (a, b, d) = (8 + j(), 7 + j(), 17 + j());
            for (cx, cy, r) in [(12, a, 6.4), (b, 11, 4.4), (d, 11, 4.4)] {
                lit_disc(
                    &mut c,
                    cx as f64,
                    cy as f64,
                    r,
                    "leaf_mid",
                    "leaf_dark",
                    "leaf_light",
                );
            }
            c.hline(8, 9, 5, "grass_hi");
        }
        "tree_pine" => {
            c.rect(11, 17, 12, 21, "wood_dark");
            for (top, bot, hw) in [(1, 8, 5), (6, 13, 7), (11, 18, 9)] {
                for y in top..=bot {
                    let w = 1.max(crate::canvas::pyround(
                        (y - top + 1) as f64 / (bot - top + 1) as f64 * hw as f64,
                    ));
                    c.hline(12 - w, 11 + w, y, "leaf_mid");
                    c.hline(12 - w, 12 - w + 1, y, "leaf_light");
                    c.px(11 + w, y, "leaf_dark");
                }
                c.hline(12 - hw, 11 + hw, bot, "leaf_dark");
            }
        }
        "palm" => {
            for y in (10..=21).rev() {
                let x = 11 + ((21 - y) as f64 * 0.16) as i32;
                c.hline(
                    x,
                    x + 1,
                    y,
                    if y % 3 != 0 { "wood_light" } else { "wood_mid" },
                );
            }
            let top = (13, 9);
            for sgn in [-1, 1] {
                for dx in 1..8 {
                    let y = top.1 + (dx as f64 * 0.45) as i32 + i32::from(dx > 5);
                    let x = top.0 + sgn * dx;
                    c.px(x, y, "leaf_mid");
                    c.px(x, y - 1, "leaf_light");
                    if dx > 2 {
                        c.px(x, y + 1, "leaf_dark");
                    }
                }
            }
            c.vline(top.0, 3, 8, "leaf_mid");
            c.vline(top.0 - 1, 4, 8, "leaf_light");
            c.rect(top.0 - 1, 10, top.0, 11, "soil_mid");
        }
        "shrub" | "shrub_berry" => {
            c.ellipse(12.0, 18.0, 8.0, 4.6, "leaf_mid");
            c.ellipse(9.5, 16.5, 4.2, 2.4, "leaf_light");
            c.ellipse(15.0, 16.5, 3.6, 2.2, "leaf_mid");
            c.hline(6, 18, 21, "leaf_dark");
            c.hline(9, 16, 20, "leaf_dark");
            if kind == "shrub_berry" {
                for (bx, by) in [(8, 16), (14, 15), (17, 18), (11, 19)] {
                    c.rect(bx, by, bx + 1, by, "berry");
                }
            }
        }
        "boulder" => {
            c.ellipse(12.0, 17.0, 8.0, 5.0, "rock_mid");
            c.ellipse(9.5, 15.0, 4.6, 2.8, "rock_light");
            for y in 0..T {
                for x in 0..T {
                    let (u, v) = ((x - 12) as f64 / 8.0, (y - 17) as f64 / 5.0);
                    if u * u + v * v <= 1.0 && u + v >= 0.95 {
                        c.px(x, y, "rock_dark");
                    }
                }
            }
            c.vline(14, 14, 17, "rock_dark");
            c.hline(14, 16, 17, "rock_dark");
            c.hline(5, 19, 21, "rock_dark");
        }
        "rocks_ash" => {
            for (cx, cy, rx, ry) in [
                (8.0, 18.0, 5.0, 3.4),
                (15.0, 17.0, 6.0, 4.2),
                (12.0, 20.0, 3.5, 2.0),
            ] {
                c.ellipse(cx, cy, rx, ry, "ash_mid");
                c.ellipse(
                    cx - rx * 0.28,
                    cy - ry * 0.35,
                    rx * 0.5,
                    ry * 0.45,
                    "rock_mid",
                );
                c.hline(
                    (cx - rx + 1.0) as i32,
                    (cx + rx - 1.0) as i32,
                    (cy + ry) as i32,
                    "ash_dark",
                );
            }
        }
        "reeds" => {
            for (x, h) in [(5, 9), (8, 12), (11, 8), (14, 13), (17, 10), (20, 7)] {
                c.vline(
                    x,
                    21 - h,
                    21,
                    if x % 2 != 0 { "leaf_mid" } else { "grass_hi" },
                );
                c.vline(x + 1, 22 - h, 21, "leaf_dark");
                c.rect(x, 20 - h, x + 1, 21 - h, "wood_mid");
            }
            c.hline(3, 21, 21, "soil_dark");
        }
        "crate" => {
            c.rect(5, 12, 18, 21, "wood_mid");
            c.hline(5, 18, 12, "wood_light");
            c.hline(5, 18, 21, "wood_dark");
            c.vline(18, 12, 21, "wood_dark");
            c.vline(5, 12, 21, "wood_dark");
            c.hline(5, 18, 16, "wood_dark");
            c.vline(11, 12, 21, "wood_dark");
            c.rect(7, 9, 11, 11, "wood_light");
            c.hline(7, 11, 11, "wood_dark");
        }
        "barrel" => {
            c.ellipse(12.0, 16.0, 6.5, 6.5, "wood_mid");
            c.rect(6, 11, 17, 21, "wood_mid");
            c.rect(6, 11, 7, 21, "wood_light");
            c.rect(16, 11, 17, 21, "wood_dark");
            for y in [13, 19] {
                c.hline(6, 17, y, "ash_mid");
            }
            c.hline(7, 16, 10, "wood_light");
            c.hline(6, 17, 21, "wood_dark");
        }
        "haystack" => {
            c.ellipse(12.0, 16.0, 9.0, 6.5, "thatch_mid");
            c.rect(3, 16, 20, 21, "thatch_mid");
            c.ellipse(9.5, 13.0, 4.5, 3.0, "brass");
            for y in [15, 18] {
                c.hline(4, 19, y, "thatch_dark");
            }
            c.hline(3, 20, 21, "thatch_dark");
            c.vline(19, 16, 21, "thatch_dark");
        }
        _ => return Err(format!("unknown prop {kind}")),
    }
    c.outline_sel(dark_partner);
    Ok(c)
}
