//! Flipbook effects (port of `render_effects.py`): palette-locked, opaque-cluster loops, 24x24 per frame.

use crate::canvas::{pyround, Canvas};
use crate::draw::lit_disc;
use std::f64::consts::PI;

pub const FRAME: i32 = 24;

fn wrap_px(c: &mut Canvas, x: i32, y: i32, col: &'static str) {
    c.px(x.rem_euclid(FRAME), y.rem_euclid(FRAME), col);
}

fn smoke(f: i32, n: i32) -> Canvas {
    let mut c = Canvas::new(FRAME, FRAME);
    let mut ages: Vec<(i32, i32)> = (0..3).map(|k| ((f + 2 * k) % n, k)).collect();
    ages.sort_by(|a, b| b.cmp(a)); // oldest (highest) first
    for (age, k) in ages {
        let y = 20.0 - 3.2 * age as f64;
        let x = 12.0 + (if k % 2 == 1 { 1.6 } else { -1.2 }) * (age as f64 / (n - 1) as f64) * 2.0;
        let r = 1.9 + 0.5 * age as f64;
        let (mid, lo, hi) = [
            ("dust", "rock_mid", "aged_paper"),
            ("aged_paper", "dust", "parchment"),
            ("parchment", "aged_paper", "bone"),
        ][(age / 2).min(2) as usize];
        lit_disc(&mut c, x, y, r, mid, lo, hi);
        if age == n - 1 {
            // the oldest puff thins out: hollow, never transparent-blended
            let rr = (r - 1.9) * (r - 1.9);
            for yy in 0..FRAME {
                for xx in 0..FRAME {
                    let (dx, dy) = (xx as f64 - x, yy as f64 - y);
                    if dx * dx + dy * dy <= rr {
                        c.set(xx, yy, None);
                    }
                }
            }
        }
    }
    c
}

fn flicker(f: i32, _n: i32) -> Canvas {
    let mut c = Canvas::new(FRAME, FRAME);
    let (w, h, lean) = [(3, 6, 0), (3, 5, 1), (4, 5, 0), (2, 7, -1)][(f % 4) as usize];
    let (x0, base) = (12 - w / 2 + lean, 21);
    c.rect(x0, base - h + 1, x0 + w - 1, base, "lava_hot");
    c.rect(x0 + 1, base - h + 2, x0 + w - 2, base, "pale_gold");
    c.rect(x0 + w / 2, base - h, x0 + w / 2, base - h, "lava_hot");
    c.hline(x0 - 1, x0 + w, base, "lava_hot");
    c.hline(x0 - 2, x0 + w + 1, base + 1, "brass");
    c
}

fn splash(f: i32, _n: i32) -> Canvas {
    let mut c = Canvas::new(FRAME, FRAME);
    let (rx, ry) = [(2.0, 1.0), (4.0, 2.0), (6.0, 3.0), (8.0, 3.4), (9.0, 3.6)][(f % 5) as usize];
    let up = [0, 2, 4, 3, 1][(f % 5) as usize];
    let cy = 19;
    let gaps: &[(f64, f64)] = match f {
        3 => &[(0.5, 1.0), (3.6, 4.2)],
        4 => &[(0.2, 1.2), (2.0, 2.6), (3.4, 4.4), (5.3, 5.9)],
        _ => &[],
    };
    for y in 0..FRAME {
        for x in 0..FRAME {
            let v = ((x - 12) as f64 / rx).powi(2) + ((y - cy) as f64 / ry).powi(2);
            if (0.55..=1.2).contains(&v) {
                let a = ((y - cy) as f64)
                    .atan2((x - 12) as f64)
                    .rem_euclid(2.0 * PI);
                if gaps.iter().any(|(lo, hi)| *lo <= a && a <= *hi) {
                    continue;
                }
                c.px(x, y, if y <= cy { "bone" } else { "water_foam" });
            }
        }
    }
    if (1..=3).contains(&f) {
        for dx in [-1, 1] {
            let xx = 12 + dx * 1.max(rx as i32 - 1);
            c.vline(xx, cy - up - 1, cy - up, "bone");
        }
    }
    c
}

const FLECKS: [(i32, i32, i32, i32, &str); 9] = [
    (2, 1, 2, 2, "ash_mid"),
    (7, 9, 3, 2, "dust"),
    (11, 4, 2, 2, "ash_dark"),
    (15, 14, 2, 2, "ash_mid"),
    (19, 7, 3, 2, "rock_mid"),
    (4, 17, 2, 2, "ash_dark"),
    (9, 21, 2, 2, "dust"),
    (17, 20, 3, 2, "ash_mid"),
    (21, 12, 2, 2, "ash_dark"),
];

fn ashfall(f: i32, n: i32) -> Canvas {
    let mut c = Canvas::new(FRAME, FRAME);
    for (i, (x0, y0, w, h, col)) in FLECKS.iter().enumerate() {
        let y = (y0 + 4 * f).rem_euclid(FRAME);
        let x = x0 + pyround(1.5 * (2.0 * PI * (f as f64 / n as f64 + i as f64 * 0.37)).sin());
        c.rect(x, y, x + w - 1, y + h - 1, col);
        if *w == 3 {
            c.px(x, y, "rock_light");
        }
    }
    let ey = (6 + 4 * f).rem_euclid(FRAME);
    c.rect(13, ey, 14, ey, "lava_hot");
    c
}

fn ripple(f: i32, n: i32) -> Canvas {
    let f = f % n;
    let mut c = Canvas::new(FRAME, FRAME);
    for off in [0, 3] {
        let age = (f + off) % n;
        let (rx, ry) = (2.5 + 2.1 * age as f64, 1.0 + 0.8 * age as f64);
        let gaps: &[(f64, f64)] = if age >= n - 2 {
            &[(0.4, 1.3), (3.3, 4.2)]
        } else {
            &[]
        };
        for y in 0..FRAME {
            for x in 0..FRAME {
                let v = ((x - 12) as f64 / rx).powi(2) + ((y - 15) as f64 / ry).powi(2);
                if (0.62..=1.15).contains(&v) {
                    let a = ((y - 15) as f64)
                        .atan2((x - 12) as f64)
                        .rem_euclid(2.0 * PI);
                    if gaps.iter().any(|(lo, hi)| *lo <= a && a <= *hi) {
                        continue;
                    }
                    c.px(
                        x,
                        y,
                        if y <= 15 {
                            "water_foam"
                        } else {
                            "water_shallow"
                        },
                    );
                }
            }
        }
    }
    c
}

const CAUSTIC_DASHES: [(i32, i32, i32); 12] = [
    (1, 3, 3),
    (9, 2, 2),
    (15, 5, 3),
    (5, 8, 2),
    (12, 10, 3),
    (19, 9, 2),
    (2, 14, 3),
    (9, 16, 3),
    (17, 15, 2),
    (21, 19, 3),
    (6, 21, 2),
    (13, 22, 3),
];

fn caustics(f: i32, n: i32) -> Canvas {
    let f = f % n;
    let mut c = Canvas::new(FRAME, FRAME);
    for (i, (x0, y0, w)) in CAUSTIC_DASHES.iter().enumerate() {
        let dx = if i % 2 == 0 { 6 * f } else { -6 * f };
        for k in 0..*w {
            wrap_px(
                &mut c,
                x0 + dx + k,
                *y0,
                if k == w / 2 {
                    "water_foam"
                } else {
                    "water_shallow"
                },
            );
        }
        wrap_px(&mut c, x0 + dx + 1, y0 + 1, "water_shallow");
    }
    c
}

const FOG_WISPS: [(i32, i32, i32); 2] = [(2, 7, 9), (11, 15, 8)];

fn fog(f: i32, n: i32) -> Canvas {
    let f = f % n;
    let mut c = Canvas::new(FRAME, FRAME);
    for (x0, y, ln) in FOG_WISPS {
        let dx = 4 * f;
        for (row, (inset, col)) in [(3, "bone"), (1, "parchment"), (2, "dust")]
            .into_iter()
            .enumerate()
        {
            for k in inset..ln - inset {
                wrap_px(&mut c, x0 + dx + k, y + row as i32, col);
            }
        }
    }
    c
}

const RAIN: [(i32, i32); 8] = [
    (2, 1),
    (6, 12),
    (10, 5),
    (14, 17),
    (18, 9),
    (21, 20),
    (4, 19),
    (16, 2),
];

fn rain(f: i32, n: i32) -> Canvas {
    let f = f % n;
    let mut c = Canvas::new(FRAME, FRAME);
    for (x, y0) in RAIN {
        let y = y0 + 6 * f;
        wrap_px(&mut c, x, y, "bone");
        wrap_px(&mut c, x, y - 1, "water_shallow");
        wrap_px(&mut c, x, y - 2, "water_shallow");
    }
    c
}

fn z_glyph(c: &mut Canvas, x0: i32, y0: i32, col: &'static str, size: i32) {
    let rows: &[&str] = match size {
        5 => &["xxx", "..x", ".x.", "x..", "xxx"],
        3 => &["xx", ".x", "xx"],
        _ => &["x"],
    };
    for (dy, row) in rows.iter().enumerate() {
        for (dx, ch) in row.chars().enumerate() {
            if ch == 'x' {
                c.px(x0 + dx as i32, y0 + dy as i32, col);
            }
        }
    }
}

fn sleep(f: i32, n: i32) -> Canvas {
    let f = f % n;
    let mut c = Canvas::new(FRAME, FRAME);
    for (k, (size, x0)) in [(3, 9), (5, 13)].into_iter().enumerate() {
        let age = (f + 2 * k as i32) % n;
        let y = 20 - 4 * age;
        let sz = if size == 5 {
            [3, 3, 5, 5][age as usize]
        } else {
            3
        };
        z_glyph(
            &mut c,
            x0 + age % 2,
            if sz == 5 { y - 4 } else { y - 2 },
            if age < 3 { "bone" } else { "water_foam" },
            sz,
        );
        if sz == 5 {
            c.px(x0 + age % 2, y, "muted_blue");
        }
    }
    c
}

fn sick(f: i32, n: i32) -> Canvas {
    let f = f % n;
    let mut c = Canvas::new(FRAME, FRAME);
    for k in 0..3 {
        let a = 2.0 * PI * (f as f64 / n as f64 + k as f64 / 3.0);
        let x = 12.0 + 7.0 * a.cos();
        let y = 12.0 + 3.0 * a.sin() + if f % 2 == 1 { 1.0 } else { 0.0 };
        let (rx, ry) = (pyround(x), pyround(y));
        c.rect(rx - 1, ry - 1, rx, ry, "grass_light");
        c.px(rx - 1, ry - 1, "grass_hi");
        c.px(rx, ry, "leaf_mid");
    }
    c
}

const SPARKS: [(i32, i32, i32); 3] = [(6, 14, 0), (17, 9, 1), (12, 18, 2)];

fn spark(f: i32, n: i32) -> Canvas {
    let f = f % n;
    let mut c = Canvas::new(FRAME, FRAME);
    for (x, y, ph) in SPARKS {
        let arm = [0, 1, 2, 1][((f + ph) % 4) as usize];
        c.px(x, y, "pale_gold");
        for d in 1..=arm {
            let col = if d == 1 { "pale_gold" } else { "brass" };
            c.px(x - d, y, col);
            c.px(x + d, y, col);
            c.px(x, y - d, col);
            c.px(x, y + d, col);
        }
    }
    c
}

fn anger(f: i32, n: i32) -> Canvas {
    let f = f % n;
    let mut c = Canvas::new(FRAME, FRAME);
    let a = [2, 3, 4, 3][f as usize];
    let (cx, cy) = (12, 12);
    for (sx, sy) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
        for d in 1..=a {
            let col = if d < a { "lava_hot" } else { "lava_dark" };
            let x = cx + sx * d * 2 - if sx < 0 { 1 } else { 0 };
            c.px(x, cy + sy * d, col);
            c.px(x + sx, cy + sy * d, col);
        }
    }
    c.rect(11, 11, 12, 12, "lava_dark");
    c
}

fn riot_fire(f: i32, _n: i32) -> Canvas {
    let mut c = Canvas::new(FRAME, FRAME);
    for (i, (x, h)) in [(8, 7), (12, 11), (16, 8)].into_iter().enumerate() {
        let i = i as i32;
        let h = h + (f + i * 2) % 3;
        let sway = [0, 1, 0, -1][((f + i) % 4) as usize];
        for y in 0..h {
            let hw = 2 - y * 2 / h;
            let cx = x + sway * y / (h / 2 + 1);
            let row = 22 - y;
            c.hline(cx - hw, cx + hw, row, "lava_hot");
            c.px(cx - hw, row, "lava_dark");
            c.px(cx + hw, row, "lava_dark");
            if hw >= 1 && y < h / 2 + 1 {
                c.px(cx, row, "pale_gold");
            }
        }
    }
    c.hline(5, 19, 23, "ash_dark");
    c
}

fn coin_glint(f: i32, n: i32) -> Canvas {
    let mut c = Canvas::new(FRAME, FRAME);
    c.rect(9, 10, 14, 15, "brass");
    c.rect(10, 9, 13, 16, "brass");
    c.rect(10, 10, 13, 15, "pale_gold");
    c.rect(11, 11, 12, 14, "brass");
    c.hline(9, 14, 16, "wood_dark");
    let f = f % n;
    let (sx, sy) = [(9, 9), (14, 10), (13, 14), (10, 13)][f as usize % 4];
    c.px(sx, sy, "bone");
    c.px(sx - 1, sy, "pale_gold");
    c.px(sx + 1, sy, "pale_gold");
    c.px(sx, sy - 1, "pale_gold");
    c.px(sx, sy + 1, "pale_gold");
    c
}

fn alarm_pulse(f: i32, n: i32) -> Canvas {
    let mut c = Canvas::new(FRAME, FRAME);
    let r = 3.0 + (f % n) as f64 * 2.6;
    let col = if f % n < n - 1 {
        "lava_hot"
    } else {
        "lava_dark"
    };
    for y in 0..FRAME {
        for x in 0..FRAME {
            let d = ((x as f64 - 11.5).powi(2) + (y as f64 - 11.5).powi(2)).sqrt();
            if (d - r).abs() <= 0.8 && (x + y + f) % 4 != 0 {
                c.px(x, y, col);
            }
        }
    }
    c.rect(10, 10, 13, 13, "brass");
    c.rect(11, 11, 12, 12, "pale_gold");
    c
}

fn banner_wave(f: i32, n: i32) -> Canvas {
    let mut c = Canvas::new(FRAME, FRAME);
    let f = f % n;
    c.rect(5, 3, 6, 22, "wood_dark");
    c.vline(5, 3, 22, "wood_mid");
    c.rect(5, 2, 6, 2, "pale_gold");
    for x in 0..12 {
        let dy = [0, 1, 0, -1][((x / 3 + f) % 4) as usize];
        for y in 4..13 {
            let col = if y == 4 || y == 12 {
                "cloth_madder_dark"
            } else {
                "cloth_madder"
            };
            c.px(7 + x, y + dy, col);
        }
        c.px(7 + x, 8 + dy, "pale_gold");
    }
    c
}

fn accession_burst(f: i32, n: i32) -> Canvas {
    let mut c = Canvas::new(FRAME, FRAME);
    let f = f % n;
    let r = 2 + f * 3;
    for (dx, dy) in [
        (0, -1),
        (1, -1),
        (1, 0),
        (1, 1),
        (0, 1),
        (-1, 1),
        (-1, 0),
        (-1, -1),
    ] {
        let (x, y) = (12 + dx * r, 12 + dy * r);
        c.px(x, y, if f % 2 == 0 { "pale_gold" } else { "brass" });
        if f < n - 1 {
            c.px(x + dx, y + dy, "bone");
        }
    }
    c.rect(10, 11, 13, 13, "brass");
    c.hline(10, 13, 11, "pale_gold");
    c.px(10, 10, "pale_gold");
    c.px(12, 10, "pale_gold");
    c.px(13, 10, "pale_gold");
    c
}

fn ballot_fall(f: i32, n: i32) -> Canvas {
    let mut c = Canvas::new(FRAME, FRAME);
    let f = f % n;
    c.rect(6, 15, 17, 21, "wood_mid");
    c.hline(6, 17, 15, "wood_light");
    c.rect(10, 14, 13, 14, "ink");
    let y = 3 + f * 3;
    c.rect(10, y, 13, y + 3, "parchment");
    c.hline(10, 13, y + 3, "aged_paper");
    c.hline(11, 12, y + 1, "ink");
    c
}

fn decree_seal(f: i32, n: i32) -> Canvas {
    let mut c = Canvas::new(FRAME, FRAME);
    let f = f % n;
    c.rect(4, 5, 19, 17, "parchment");
    c.hline(4, 19, 17, "aged_paper");
    c.hline(7, 16, 8, "ink");
    c.hline(7, 13, 10, "ink");
    c.hline(7, 15, 12, "ink");
    let r = [0, 1, 2, 2][f as usize % 4];
    c.rect(
        14 - r,
        14 - r,
        17 + r,
        17 + r,
        if f < 3 {
            "cloth_madder"
        } else {
            "cloth_madder_dark"
        },
    );
    if f >= 1 {
        c.px(15, 15, "pale_gold");
    }
    c
}

fn clash_spark(f: i32, n: i32) -> Canvas {
    let mut c = Canvas::new(FRAME, FRAME);
    let f = f % n;
    for i in 0..9 {
        c.px(5 + i, 17 - i, "rock_light");
        c.px(18 - i, 17 - i, "bone");
    }
    let r = 1 + f;
    for (dx, dy) in [
        (0, -1),
        (1, 0),
        (0, 1),
        (-1, 0),
        (1, -1),
        (-1, -1),
        (1, 1),
        (-1, 1),
    ] {
        c.px(
            12 + dx * r,
            9 + dy * r,
            if f % 2 == 0 { "pale_gold" } else { "lava_hot" },
        );
    }
    c.px(12, 9, "bone");
    c
}

fn battle_smoke(f: i32, n: i32) -> Canvas {
    let mut c = Canvas::new(FRAME, FRAME);
    let f = f % n;
    for k in 0..3 {
        let y = 18 - k * 5 - f * 2;
        let x = 6 + k * 5 + (f + k) % 3;
        c.rect(
            x,
            y,
            x + 5,
            y + 3,
            if k == 0 { "ash_dark" } else { "ash_mid" },
        );
        c.rect(x + 1, y - 1, x + 4, y - 1, "ash_mid");
    }
    c.px(8, 21, "lava_dark");
    c.px(15, 20, "lava_hot");
    c
}

fn pact_seal(f: i32, n: i32) -> Canvas {
    let mut c = Canvas::new(FRAME, FRAME);
    let f = f % n;
    c.rect(4, 8, 19, 18, "parchment");
    c.hline(4, 19, 18, "aged_paper");
    c.hline(7, 16, 11, "ink");
    c.hline(7, 14, 13, "ink");
    c.rect(10, 14, 13, 17, "cloth_madder");
    c.hline(10, 13, 14, "cloth_madder_dark");
    let (sx, sy) = [(5, 6), (18, 7), (19, 17), (4, 18)][f as usize % 4];
    c.px(sx, sy, "pale_gold");
    c.px(sx - 1, sy, "brass");
    c.px(sx + 1, sy, "brass");
    c.px(sx, sy - 1, "brass");
    c.px(sx, sy + 1, "brass");
    c
}

fn signal_fire(f: i32, n: i32) -> Canvas {
    let mut c = Canvas::new(FRAME, FRAME);
    let f = f % n;
    c.rect(8, 18, 15, 20, "wood_dark");
    c.hline(8, 15, 18, "wood_mid");
    for y in 0..9 {
        let hw = [1, 2, 3, 3, 3, 3, 2, 2, 1][y as usize];
        let sway = [0, 1, 0, -1][((f + y / 3) % 4) as usize];
        let row = 17 - y;
        c.hline(
            11 - hw + sway,
            12 + hw + sway,
            row,
            if y < 5 { "lava_hot" } else { "lava_dark" },
        );
        if y < 4 {
            c.hline(11 - hw / 2 + sway, 12 + hw / 2 + sway, row, "pale_gold");
        }
    }
    c.px(6 + f * 3 % 11, 3 + f % 3, "lava_hot");
    c
}

fn flood_water(f: i32, n: i32) -> Canvas {
    let mut c = Canvas::new(FRAME, FRAME);
    let f = f % n;
    for row in 0..5 {
        let y = 22 - row * 3;
        for x in 0..FRAME {
            let crest = (x + f * 2 + row * 3) % 8 < 3;
            c.px(x, y, if crest { "water_foam" } else { "water_mid" });
            if row < 3 {
                c.px(x, y + 1, "water_deep");
            }
        }
    }
    c
}

fn mourning_candle(f: i32, n: i32) -> Canvas {
    let mut c = Canvas::new(FRAME, FRAME);
    let f = f % n;
    c.rect(10, 12, 13, 20, "bone");
    c.vline(10, 12, 20, "plaster_shadow");
    c.rect(9, 21, 14, 21, "wood_dark");
    c.px(11, 11, "ink");
    let sway = [0, 1, 0, -1][f as usize % 4];
    c.rect(11 + sway, 8, 12 + sway, 10, "lava_hot");
    c.px(11 + sway, 9, "pale_gold");
    c.px(11 + sway, 7, "lava_dark");
    c
}

fn dust_trail(f: i32, n: i32) -> Canvas {
    let mut c = Canvas::new(FRAME, FRAME);
    let f = f % n;
    for k in 0..4 {
        let x = 4 + k * 4 - f % 2;
        let y = 19 - k - (f + k) % 2;
        c.rect(
            x,
            y,
            x + 2,
            y + 1,
            if k < 2 { "soil_light" } else { "soil_mid" },
        );
        c.px(x + 1, y - 1, "dust");
    }
    c.rect(18, 17, 19, 20, "wood_dark");
    c
}

fn rot_spores(f: i32, n: i32) -> Canvas {
    let mut c = Canvas::new(FRAME, FRAME);
    let f = f % n;
    c.rect(6, 17, 17, 20, "soil_dark");
    c.rect(8, 15, 15, 16, "soil_mid");
    for k in 0..4 {
        let x = 6 + k * 4 + (f + k) % 2;
        let y = 14 - ((f * 2 + k * 3) % 8);
        c.rect(
            x,
            y,
            x + 1,
            y + 1,
            if k % 2 == 0 { "leaf_mid" } else { "leaf_light" },
        );
    }
    c.px(11, 16, "leaf_dark");
    c
}

fn grain_pour(f: i32, n: i32) -> Canvas {
    let mut c = Canvas::new(FRAME, FRAME);
    let f = f % n;
    c.rect(9, 4, 14, 6, "cloth_undyed");
    c.rect(11, 7, 12, 15, "pale_gold");
    for k in 0..3 {
        let y = 7 + (f * 3 + k * 4) % 9;
        c.px(10, y, "sand_light");
        c.px(13, y + 1, "pale_gold");
    }
    c.rect(6, 17, 17, 20, "pale_gold");
    c.rect(8, 15 + f % 2, 15, 16, "sand_light");
    c.rect(5, 21, 18, 21, "wood_dark");
    c
}

fn fever_haze(f: i32, n: i32) -> Canvas {
    let mut c = Canvas::new(FRAME, FRAME);
    let f = f % n;
    for k in 0..4 {
        let x = 4 + k * 4 + (f + k) % 2;
        let y = 16 - ((f * 2 + k * 3) % 9);
        c.rect(
            x,
            y,
            x + 3,
            y + 1,
            if k % 2 == 0 { "leaf_mid" } else { "leaf_dark" },
        );
        c.rect(x + 1, y + 2, x + 2, y + 2, "leaf_light");
    }
    c.rect(8, 19, 15, 20, "plaster_shadow");
    c
}

fn warm_steam(f: i32, n: i32) -> Canvas {
    let mut c = Canvas::new(FRAME, FRAME);
    let f = f % n;
    c.rect(6, 19, 17, 21, "rock_mid");
    for k in 0..3 {
        let x = 7 + k * 4 + (f + k) % 2;
        let y = 17 - ((f * 2 + k * 4) % 10);
        c.rect(x, y, x + 1, y + 2, "dust");
        c.px(x, y - 1, "plaster_shadow");
    }
    c
}

fn eruption_plume(f: i32, n: i32) -> Canvas {
    let mut c = Canvas::new(FRAME, FRAME);
    let f = f % n;
    c.rect(8, 16, 15, 21, "ash_dark");
    c.rect(10, 12, 13, 15, "lava_dark");
    c.rect(10 + f % 2, 13, 12 + f % 2, 15, "lava_hot");
    c.rect(9, 8, 14, 11, "ash_mid");
    c.rect(6 - f % 2, 4, 17 + f % 2, 7, "ash_dark");
    c.rect(8, 2, 15, 3, "ash_mid");
    c.px(4 + f * 4 % 16, 10, "lava_hot");
    c
}

fn tremor_dust(f: i32, n: i32) -> Canvas {
    let mut c = Canvas::new(FRAME, FRAME);
    let f = f % n;
    let shake = [0, 1, 0, -1][f as usize % 4];
    c.rect(5 + shake, 17, 18 + shake, 20, "rock_mid");
    c.rect(7 + shake, 14, 11 + shake, 16, "rock_dark");
    c.rect(13 - shake, 15, 16 - shake, 16, "rock_light");
    c.px(4 - shake, 21, "dust");
    c.px(19 + shake, 21, "dust");
    c.px(10, 12 - f % 2, "dust");
    c
}

fn wildfire(f: i32, n: i32) -> Canvas {
    let mut c = Canvas::new(FRAME, FRAME);
    let f = f % n;
    c.rect(3, 19, 20, 21, "soft_black");
    for k in 0..4 {
        let x = 4 + k * 4;
        let h = 6 + (f + k * 2) % 4 * 2;
        c.rect(x, 20 - h, x + 2, 20, "lava_dark");
        c.rect(x, 20 - h + 2, x + 2, 20, "lava_hot");
        c.rect(x + 1, 20 - h + 3, x + 1, 20 - h / 2, "pale_gold");
    }
    c
}

fn smoke_column(f: i32, n: i32) -> Canvas {
    let mut c = Canvas::new(FRAME, FRAME);
    let f = f % n;
    c.rect(9, 18, 14, 21, "ash_dark");
    for k in 0..4 {
        let y = 16 - k * 4;
        let x = 9 + (f + k) % 2 - k / 2;
        c.rect(
            x,
            y,
            x + 4 + k / 2,
            y + 2,
            if k % 2 == 0 { "ash_mid" } else { "ash_dark" },
        );
    }
    c
}

fn ember_drift(f: i32, n: i32) -> Canvas {
    let mut c = Canvas::new(FRAME, FRAME);
    let f = f % n;
    for k in 0..5 {
        let x = 3 + k * 4 + (f * 2 + k) % 3;
        let y = 18 - (f * 3 + k * 5) % 14;
        c.px(x, y, if k % 2 == 0 { "lava_hot" } else { "pale_gold" });
        c.px(x + 1, y + 1, "lava_dark");
    }
    c
}

/// Kinds by recipe name (`data/art/recipes/effects.json`).
pub fn frame_fn(kind: &str) -> Option<fn(i32, i32) -> Canvas> {
    Some(match kind {
        "chimney-smoke" => smoke,
        "lantern-flicker" => flicker,
        "splash" => splash,
        "ashfall" => ashfall,
        "water-ripple" => ripple,
        "caustics" => caustics,
        "fog-wisp" => fog,
        "rain-streak" => rain,
        "status-sleep" => sleep,
        "status-sick" => sick,
        "status-spark" => spark,
        "status-anger" => anger,
        "riot-fire" => riot_fire,
        "coin-glint" => coin_glint,
        "alarm-pulse" => alarm_pulse,
        "banner-wave" => banner_wave,
        "flood-water" => flood_water,
        "mourning-candle" => mourning_candle,
        "dust-trail" => dust_trail,
        "rot-spores" => rot_spores,
        "grain-pour" => grain_pour,
        "fever-haze" => fever_haze,
        "warm-steam" => warm_steam,
        "eruption-plume" => eruption_plume,
        "tremor-dust" => tremor_dust,
        "wildfire" => wildfire,
        "smoke-column" => smoke_column,
        "ember-drift" => ember_drift,
        "pact-seal" => pact_seal,
        "signal-fire" => signal_fire,
        "clash-spark" => clash_spark,
        "battle-smoke" => battle_smoke,
        "ballot-fall" => ballot_fall,
        "decree-seal" => decree_seal,
        "accession-burst" => accession_burst,
        _ => return None,
    })
}

/// Horizontal strip: `frames` frames of 24x24 side by side.
pub fn render_strip(kind: &str, frames: i32) -> Result<Canvas, String> {
    let f = frame_fn(kind).ok_or_else(|| format!("unknown effect kind {kind}"))?;
    let mut strip = Canvas::new(FRAME * frames, FRAME);
    for i in 0..frames {
        let mut c = f(i, frames);
        c.despeckle();
        strip.stamp(&c, i * FRAME, 0);
    }
    Ok(strip)
}
