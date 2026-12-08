//! Terrain textures, transitions, roads, bridge and animated tile frames (port of `render_tiles.py`, first half).

use crate::canvas::{pyround, Canvas, Name};
use crate::draw::T;
use crate::rng::PyRandom;
use std::collections::HashSet;

pub type Cells = HashSet<(i32, i32)>;
pub const SHAPES: &[(i32, i32)] = &[(2, 1), (1, 2), (2, 2)];

/// Place n clustered dabs (never single noisy pixels), keeping 1px spacing.
pub fn dabs(
    c: &mut Canvas,
    rng: &mut PyRandom,
    color: Name,
    n: i32,
    shapes: &[(i32, i32)],
    occ: &mut Cells,
) {
    dabs_pad(c, rng, color, n, shapes, occ, 1);
}

/// `_dabs(.., pad=pad)`: the keep-out ring around each dab.
pub fn dabs_pad(
    c: &mut Canvas,
    rng: &mut PyRandom,
    color: Name,
    n: i32,
    shapes: &[(i32, i32)],
    occ: &mut Cells,
    pad: i32,
) {
    let (mut tries, mut placed) = (0, 0);
    while placed < n && tries < n * 30 {
        tries += 1;
        let (w, h) = rng.choice(shapes);
        let (x, y) = (rng.randrange(0, T - w + 1), rng.randrange(0, T - h + 1));
        let cells: Cells = (-pad..w + pad)
            .flat_map(|i| (-pad..h + pad).map(move |j| (x + i, y + j)))
            .collect();
        if cells.iter().any(|p| occ.contains(p)) {
            continue;
        }
        c.rect(x, y, x + w - 1, y + h - 1, color);
        for i in 0..w {
            for j in 0..h {
                occ.insert((x + i, y + j));
            }
        }
        occ.extend(cells);
        placed += 1;
    }
}

fn shaded_disc(
    c: &mut Canvas,
    cx: f64,
    cy: f64,
    r: f64,
    hi_off: f64,
    hi_r: f64,
    cols: (Name, Name, Name),
) {
    c.disc(cx, cy, r, cols.0);
    c.disc(cx - hi_off, cy - hi_off, hi_r, cols.1);
    for y in 0..T {
        for x in 0..T {
            let (dx, dy) = (x as f64 - cx, y as f64 - cy);
            if dx * dx + dy * dy <= r * r && dx + dy >= r {
                c.px(x, y, cols.2);
            }
        }
    }
}

pub fn texture(material: &str, rng: &mut PyRandom) -> Result<Canvas, String> {
    let mut c = Canvas::new(T, T);
    let mut occ = Cells::new();
    match material {
        "grass" => {
            c.fill("grass_mid");
            dabs(&mut c, rng, "grass_dark", 6, SHAPES, &mut occ);
            dabs(&mut c, rng, "grass_light", 7, SHAPES, &mut occ);
            dabs(&mut c, rng, "grass_hi", 2, &[(2, 1)], &mut occ);
        }
        "sand" => {
            c.fill("sand_mid");
            dabs(&mut c, rng, "sand_light", 8, SHAPES, &mut occ);
            dabs(&mut c, rng, "sand_dark", 5, &[(2, 1), (3, 1)], &mut occ);
        }
        "deep" => {
            c.fill("water_deep");
            dabs(&mut c, rng, "water_mid", 8, &[(3, 1), (4, 1)], &mut occ);
        }
        "shallow" => {
            c.fill("water_shallow");
            dabs(&mut c, rng, "water_mid", 5, &[(3, 1), (4, 1)], &mut occ);
            dabs(&mut c, rng, "water_foam", 3, &[(2, 1), (3, 1)], &mut occ);
        }
        "river" => {
            c.fill("water_mid");
            dabs(
                &mut c,
                rng,
                "water_shallow",
                5,
                &[(1, 3), (1, 2), (2, 1)],
                &mut occ,
            );
            dabs(&mut c, rng, "water_foam", 2, &[(1, 2)], &mut occ);
        }
        "forest" => {
            c.fill("leaf_dark");
            let mut centres = [
                (3, 3),
                (12, 2),
                (20, 4),
                (6, 11),
                (16, 10),
                (3, 19),
                (11, 18),
                (20, 18),
                (23, 12),
                (0, 12),
            ];
            centres.sort_by_key(|p| p.1); // stable, like sorted(key=y)
            for (cx, cy) in centres {
                let cx = (cx + rng.choice(&[-1, 0, 1])) as f64;
                let cy = (cy + rng.choice(&[-1, 0, 1])) as f64;
                let r = 4.6;
                c.disc(cx, cy, r, "leaf_mid");
                c.disc(cx - 1.4, cy - 1.4, 2.6, "leaf_light");
                for y in 0..T {
                    for x in 0..T {
                        let (dx, dy) = (x as f64 - cx, y as f64 - cy);
                        if dx * dx + dy * dy <= r * r && dx + dy >= r * 1.05 {
                            c.px(x, y, "leaf_dark");
                        }
                    }
                }
            }
        }
        "rock" => {
            c.fill("rock_mid");
            for _ in 0..14 {
                let (w, h) = rng.choice(&[(5, 3), (6, 3), (4, 3), (5, 4), (3, 2)]);
                let (x, y) = (rng.randrange(0, T - w), rng.randrange(0, T - h));
                let cells: Cells = (-1..w + 1)
                    .flat_map(|i| (-1..h + 1).map(move |j| (x + i, y + j)))
                    .collect();
                if cells.iter().any(|p| occ.contains(p)) {
                    continue;
                }
                occ.extend(cells);
                c.rect(x, y, x + w - 1, y + h - 1, "rock_light");
                c.hline(x, x + w - 1, y + h - 1, "rock_mid");
                c.vline(x + w - 1, y, y + h - 1, "rock_mid");
                c.hline(x + 1, x + w, y + h, "rock_dark");
                c.vline(x + w, y + 1, y + h, "rock_dark");
            }
            dabs(&mut c, rng, "rock_dark", 3, &[(2, 1)], &mut occ);
        }
        "fertile" => {
            c.fill("soil_mid");
            for y in 0..T {
                if y % 4 == 3 {
                    c.hline(0, T - 1, y, "soil_dark");
                } else if y % 4 == 0 {
                    c.hline(0, T - 1, y, "soil_light");
                }
            }
            for y in 0..T {
                if y % 4 == 1 {
                    let mut x = rng.randrange(0, 3);
                    while x < T {
                        c.hline(x, (T - 1).min(x + 1), y, "soil_light");
                        x += 5;
                    }
                }
            }
        }
        "ash" => {
            c.fill("ash_mid");
            dabs(&mut c, rng, "ash_dark", 8, SHAPES, &mut occ);
            dabs(&mut c, rng, "rock_dark", 3, SHAPES, &mut occ);
        }
        "lava" => {
            c.fill("lava_dark");
            dabs(
                &mut c,
                rng,
                "terracotta",
                7,
                &[(2, 1), (3, 1), (2, 2)],
                &mut occ,
            );
            dabs(&mut c, rng, "lava_hot", 3, &[(2, 1)], &mut occ);
        }
        _ => return Err(format!("unknown material {material}")),
    }
    Ok(c)
}

/// Organic edge profile: y(x) with y(0)==y(T-1) so tiles repeat seamlessly.
pub fn boundary(rng: &mut PyRandom) -> Vec<i32> {
    let (base, amp) = (11, 3);
    let (mut ys, mut y) = (vec![], base);
    for x in 0..T {
        ys.push(y);
        if x % 3 == 2 || rng.random() < 0.15 {
            y += rng.choice(&[-1, 0, 1]);
        }
        y = (base - amp).max((base + amp).min(y));
    }
    for k in 0..4 {
        let i = (T - 1 - k) as usize;
        ys[i] = if k > 0 {
            pyround(ys[i] as f64 + (base - ys[i]) as f64 * (1.0 - k as f64 / 4.0))
        } else {
            base
        };
    }
    ys[0] = base;
    ys
}

/// Material A fills the tile; material B takes over above a wavy edge (rim on the edge row).
pub fn transition(a: &str, b: &str, rim: &str, rng: &mut PyRandom) -> Result<Canvas, String> {
    let (ca, cb) = (texture(a, rng)?, texture(b, rng)?);
    let ys = boundary(rng);
    let mut out = Canvas::new(T, T);
    for y in 0..T {
        for x in 0..T {
            out.set(
                x,
                y,
                if y < ys[x as usize] {
                    cb.get(x, y)
                } else {
                    ca.get(x, y)
                },
            );
        }
    }
    if !rim.is_empty() {
        for x in 0..T {
            out.px(x, ys[x as usize], crate::canvas::name(rim));
        }
    }
    Ok(out)
}

const N4: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

/// Grass tile with a river band (ns / ew / bend) with sand banks. Returns the canvas and the water mask.
pub fn band_tile(kind: &str, rng: &mut PyRandom) -> Result<(Canvas, Cells), String> {
    let mut c = texture("grass", rng)?;
    let mut water = Cells::new();
    let wig = [
        0, 0, 0, 1, 1, 0, 0, -1, -1, 0, 0, 0, 1, 1, 0, 0, -1, -1, 0, 0, 0, 0, 0, 0,
    ];
    for y in 0..T {
        for x in 0..T {
            let hit = match kind {
                "ns" => 8 + wig[y as usize] <= x && x <= 15 + wig[y as usize],
                "ew" => 8 + wig[x as usize] <= y && y <= 15 + wig[x as usize],
                _ => {
                    let d = (((x - 24) * (x - 24) + y * y) as f64).sqrt();
                    (8.0..=16.0).contains(&d)
                }
            };
            if hit {
                water.insert((x, y));
            }
        }
    }
    let riv = texture("river", rng)?;
    for &(x, y) in &water {
        c.set(x, y, riv.get(x, y));
    }
    for y in 0..T {
        for x in 0..T {
            if !water.contains(&(x, y))
                && N4.iter().any(|(dx, dy)| water.contains(&(x + dx, y + dy)))
            {
                c.px(x, y, "sand_dark");
            }
        }
    }
    for &(x, y) in &water {
        if N4
            .iter()
            .any(|(dx, dy)| !water.contains(&(x + dx, y + dy)) && c.inside(x + dx, y + dy))
        {
            c.px(x, y, "water_shallow");
        }
    }
    Ok((c, water))
}

pub fn road_tile(kind: &str, rng: &mut PyRandom) -> Result<Canvas, String> {
    let mut c = texture("grass", rng)?;
    let mut road = Cells::new();
    for y in 0..T {
        for x in 0..T {
            let (h, v) = ((8..=15).contains(&y), (8..=15).contains(&x));
            let hit = match kind {
                "ew" => h,
                "ns" => v,
                "cross" => h || v,
                "bend-se" => (v && y >= 8) || (h && x >= 8),
                _ => false,
            };
            if hit {
                road.insert((x, y));
            }
        }
    }
    if kind == "bend-se" {
        road.remove(&(8, 8));
    }
    for &(x, y) in &road {
        c.px(x, y, "road_mid");
    }
    let mut sorted: Vec<(i32, i32)> = road.iter().copied().collect();
    sorted.sort();
    let mut occ = Cells::new();
    for _ in 0..5 {
        let (x, y) = rng.choice(&sorted);
        if road.contains(&(x + 1, y))
            && (-1..3).all(|i| (-1..2).all(|j| !occ.contains(&(x + i, y + j))))
        {
            c.hline(x, x + 1, y, "road_light");
            for i in -1..3 {
                for j in -1..2 {
                    occ.insert((x + i, y + j));
                }
            }
        }
    }
    for &(x, y) in &road {
        if N4
            .iter()
            .any(|(dx, dy)| !road.contains(&(x + dx, y + dy)) && c.inside(x + dx, y + dy))
        {
            c.px(x, y, "road_dark");
        }
    }
    Ok(c)
}

type Peak = (i32, i32, f64, f64);

#[allow(clippy::too_many_arguments)]
fn ridge(
    c: &mut Canvas,
    peaks: &[Peak],
    lit: Name,
    shade: Name,
    ledge_lit: Name,
    ledge_shade: Name,
    crest: Name,
    snow: bool,
) {
    let floor = 21;
    let (mut tops, mut owner) = (vec![], vec![]);
    for x in 0..T {
        let (mut best, mut who) = (99.0f64, 0usize);
        for (i, &(cx, yt, sl, sr)) in peaks.iter().enumerate() {
            let d = (x - cx) as f64;
            let y = yt as f64 + if d < 0.0 { -d * sl } else { d * sr };
            if y < best {
                best = y;
                who = i;
            }
        }
        tops.push(pyround(best));
        owner.push(who);
    }
    for x in 0..T {
        let top = tops[x as usize];
        let face_lit = x <= peaks[owner[x as usize]].0;
        for y in top.max(0)..=floor {
            let depth = y - top;
            let mut col = if face_lit { lit } else { shade };
            if face_lit && depth % 4 == 3 && (x + depth) % 5 < 3 {
                col = ledge_lit;
            }
            if !face_lit && depth % 4 == 2 && (x * 3 + depth) % 5 < 3 {
                col = ledge_shade;
            }
            if snow && depth < 3 + i32::from(face_lit) {
                col = if face_lit { "bone" } else { "rock_light" };
            }
            c.px(x, y, col);
        }
        if top >= 0 {
            c.px(x, top, if face_lit { crest } else { shade });
        }
    }
}

fn mountain(snow: bool, rng: &mut PyRandom) -> Result<Canvas, String> {
    let mut c = texture("rock", rng)?;
    let mut j = || rng.choice(&[-1, 0, 1]);
    let (a, b) = (4 + j(), 17 + j());
    ridge(
        &mut c,
        &[(a, 10, 0.9, 0.7), (b, 8, 0.8, 1.1)],
        "rock_mid",
        "rock_dark",
        "rock_light",
        "rock_dark",
        "rock_light",
        false,
    );
    let top = if snow { 2 } else { 4 };
    let (a, b) = (9 + j(), 19 + j());
    let crest = if snow { "bone" } else { "rock_light" };
    ridge(
        &mut c,
        &[(a, top, 0.85, 1.5), (b, top + 8, 0.7, 1.2)],
        "rock_light",
        "rock_dark",
        "rock_mid",
        "ash_mid",
        crest,
        snow,
    );
    c.rect(0, 22, T - 1, T - 1, "rock_dark");
    dabs(&mut c, rng, "rock_mid", 3, &[(2, 1)], &mut Cells::new());
    Ok(c)
}

pub fn render_terrain(
    kind: &str,
    orient: Option<&str>,
    rng: &mut PyRandom,
) -> Result<Canvas, String> {
    match kind {
        "grass" | "sand" | "deep" | "shallow" | "ash" | "lava" | "rock" => texture(kind, rng),
        "coast_shore" => transition("sand", "shallow", "water_foam", rng),
        "lava_edge" => transition("ash", "lava", "lava_dark", rng),
        "forest_dense" => texture("forest", rng),
        "forest_sparse" => {
            let mut c = texture("grass", rng)?;
            for (cx, cy) in [(6, 8), (17, 7), (11, 17)] {
                let cx = cx + rng.choice(&[-1, 0, 1]);
                c.ellipse((cx + 1) as f64, (cy + 5) as f64, 4.0, 1.3, "grass_dark");
                c.vline(cx, cy + 3, cy + 5, "wood_dark");
                shaded_disc(
                    &mut c,
                    cx as f64,
                    cy as f64,
                    4.2,
                    1.2,
                    2.3,
                    ("leaf_mid", "leaf_light", "leaf_dark"),
                );
            }
            Ok(c)
        }
        "mountain" | "mountain_snow" => mountain(kind == "mountain_snow", rng),
        "fertile_rows" | "fertile_sprout" => {
            let mut c = texture("fertile", rng)?;
            if kind == "fertile_sprout" {
                let mut y = 1;
                while y < T {
                    let off = rng.choice(&[0, 2]);
                    let mut x = 1 + off;
                    while x < T - 1 {
                        c.vline(x, y, y + 1, "grass_hi");
                        c.px(x + 1, y, "grass_mid");
                        x += 5;
                    }
                    y += 4;
                }
            }
            Ok(c)
        }
        k if k.starts_with("river") => Ok(band_tile(orient.unwrap_or("ns"), rng)?.0),
        _ => Err(format!("unknown terrain kind {kind}")),
    }
}

pub fn render_bridge(rng: &mut PyRandom) -> Result<Canvas, String> {
    let (mut c, _) = band_tile("ns", rng)?;
    for x in 0..T {
        c.px(x, 7, "wood_dark");
        c.px(x, 8, "wood_light");
        for y in 9..15 {
            c.px(x, y, if x % 4 != 0 { "wood_mid" } else { "wood_dark" });
        }
        c.px(x, 15, "wood_dark");
    }
    for x in [7, 8, 15, 16] {
        c.vline(x, 16, 18, "wood_dark");
    }
    c.hline(7, 8, 18, "wood_mid");
    c.hline(15, 16, 18, "wood_mid");
    for x in [1, 22] {
        c.vline(x, 5, 8, "wood_dark");
        c.px(x, 4, "wood_light");
    }
    Ok(c)
}

// ------------------------------------------------------------- animated frames
fn roll(c: &Canvas, dx: i32, dy: i32, mask: Option<&Cells>) -> Canvas {
    let mut out = c.clone();
    for y in 0..c.h {
        for x in 0..c.w {
            if mask.is_some_and(|m| !m.contains(&(x, y))) {
                continue;
            }
            let (mut sx, mut sy) = ((x - dx).rem_euclid(c.w), (y - dy).rem_euclid(c.h));
            if let Some(m) = mask {
                if !m.contains(&(sx, sy)) {
                    for k in 1..c.w {
                        sx = (x - dx * (k + 1)).rem_euclid(c.w);
                        sy = (y - dy * (k + 1)).rem_euclid(c.h);
                        if m.contains(&(sx, sy)) {
                            break;
                        }
                    }
                }
            }
            out.set(x, y, c.get(sx, sy));
        }
    }
    out
}

fn arc_flow(base: &Canvas, inner: &Cells, k: i32) -> Canvas {
    let mut out = base.clone();
    let (px, py) = (24.0f64, 0.0f64);
    let quarter = std::f64::consts::FRAC_PI_2;
    for &(x, y) in inner {
        let (dx, dy) = (x as f64 + 0.5 - px, y as f64 + 0.5 - py);
        let (r, th) = (dx.hypot(dy), dy.atan2(dx));
        let src = quarter + (th - quarter - k as f64 * quarter / 4.0).rem_euclid(quarter);
        let (sx, sy) = ((px + r * src.cos()) as i32, (py + r * src.sin()) as i32);
        if inner.contains(&(sx, sy)) {
            out.set(x, y, base.get(sx, sy));
        }
    }
    out
}

/// Frame k (1..3) of an animated tile whose frame 0 is `base`.
pub fn animate_tile(
    kind: &str,
    orient: Option<&str>,
    base: &Canvas,
    k: i32,
    rng: &mut PyRandom,
) -> Result<Canvas, String> {
    match kind {
        "deep" | "shallow" => {
            let (dx, dy) = [(2, 0), (4, 1), (2, 1)][(k - 1) as usize];
            Ok(roll(base, dx, dy, None))
        }
        "lava" => {
            let mut c = roll(base, k, (k + 1) / 2, None);
            if k == 2 {
                for v in c.g.iter_mut() {
                    *v = match *v {
                        Some("lava_hot") => Some("terracotta"),
                        Some("terracotta") => Some("lava_hot"),
                        o => o,
                    };
                }
            }
            Ok(c)
        }
        "river" => {
            let o = orient.unwrap_or("ns");
            let (_, water) = band_tile(o, rng)?;
            let inner: Cells = water
                .iter()
                .copied()
                .filter(|&(x, y)| {
                    N4.iter().all(|(dx, dy)| {
                        water.contains(&(x + dx, y + dy)) || !base.inside(x + dx, y + dy)
                    })
                })
                .collect();
            if o == "bend" {
                return Ok(arc_flow(base, &inner, k));
            }
            let (fx, fy) = match o {
                "ns" => (0, 1),
                "ew" => (1, 0),
                _ => (1, 1),
            };
            let step = 6 * k;
            Ok(roll(base, fx * step, fy * step, Some(&inner)))
        }
        _ => Err(format!("no animation for {kind}")),
    }
}
