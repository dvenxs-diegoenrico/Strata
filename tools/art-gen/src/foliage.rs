//! Leaf-clump cutouts (port of `render_foliage.py`): seven stepped greens, 2x2 bites, rare brass glints.

use crate::canvas::{pyround, Canvas};
use crate::draw::T;
use crate::rng::seeded_rng;
use std::collections::HashSet;

const RAMP: [&str; 7] = [
    "leaf_dark",
    "leaf_mid",
    "grass_dark",
    "leaf_light",
    "forest",
    "grass_light",
    "grass_hi",
];
const GLINT: &str = "brass";

fn clump(variant: &str) -> Option<&'static [(f64, f64, f64)]> {
    Some(match variant {
        "a" => &[
            (12.0, 12.0, 7.5),
            (7.0, 10.0, 5.0),
            (17.0, 10.0, 5.0),
            (9.0, 17.0, 5.2),
            (15.0, 17.0, 5.2),
            (12.0, 6.0, 4.2),
        ],
        "b" => &[
            (12.0, 13.0, 6.0),
            (6.0, 12.0, 5.0),
            (18.0, 12.0, 5.0),
            (3.0, 14.0, 3.0),
            (21.0, 14.0, 3.0),
            (9.0, 8.0, 4.0),
            (15.0, 8.0, 4.0),
        ],
        "c" => &[
            (10.0, 9.0, 6.0),
            (15.0, 12.0, 5.6),
            (8.0, 15.0, 5.0),
            (14.0, 18.0, 4.8),
            (19.0, 16.0, 3.8),
            (5.0, 11.0, 3.6),
        ],
        _ => return None,
    })
}

fn tone(g: f64, spread: f64) -> usize {
    (3 + pyround(g * spread)).clamp(0, RAMP.len() as i32 - 1) as usize
}

pub fn render_leaf_clump(variant: &str) -> Result<Canvas, String> {
    let mut rng = seeded_rng(&["leaf-clump", variant]);
    let blobs: Vec<(f64, f64, f64)> = clump(variant)
        .ok_or_else(|| format!("unknown clump {variant}"))?
        .iter()
        .map(|&(x, y, r)| (x, y, r * 1.2))
        .collect();
    let mut c = Canvas::new(T, T);
    let xs: Vec<f64> = blobs.iter().map(|b| b.0).collect();
    let ys: Vec<f64> = blobs.iter().map(|b| b.1).collect();
    let (mx, my) = (
        xs.iter().sum::<f64>() / xs.len() as f64,
        ys.iter().sum::<f64>() / ys.len() as f64,
    );
    let fmax = |v: &[f64]| v.iter().cloned().fold(f64::MIN, f64::max);
    let fmin = |v: &[f64]| v.iter().cloned().fold(f64::MAX, f64::min);
    let span = (fmax(&xs) - fmin(&xs)).max(fmax(&ys) - fmin(&ys)) / 2.0 + 4.0;
    let mut order = blobs.clone();
    order.sort_by(|a, b| (-(a.0 + a.1)).partial_cmp(&(-(b.0 + b.1))).unwrap()); // stable, bottom-right first
    for (cx, cy, r) in order {
        let g = (((mx - cx) + (my - cy)) / span).clamp(-1.0, 1.0);
        let mid = tone(g, 1.6);
        let lo = mid.saturating_sub(2);
        let hi = (mid + 2).min(RAMP.len() - 1);
        c.disc(cx, cy, r, RAMP[mid]);
        c.disc(
            cx - r * 0.30,
            cy - r * 0.30,
            r * 0.62,
            RAMP[(mid + 1).min(RAMP.len() - 1)],
        );
        c.disc(cx - r * 0.38, cy - r * 0.38, r * 0.34, RAMP[hi]);
        for y in 0..T {
            for x in 0..T {
                let (dx, dy) = (x as f64 - cx, y as f64 - cy);
                if dx * dx + dy * dy <= r * r && dx + dy >= r * 0.80 {
                    c.px(x, y, RAMP[lo]);
                }
            }
        }
    }
    let pts: Vec<(i32, i32)> = (0..T)
        .flat_map(|y| (0..T).map(move |x| (x, y)))
        .filter(|&(x, y)| c.get(x, y).is_some())
        .collect();
    let mut edge: Vec<(i32, i32)> = pts
        .iter()
        .copied()
        .filter(|&(x, y)| {
            [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .any(|&(dx, dy)| !c.inside(x + dx, y + dy) || c.get(x + dx, y + dy).is_none())
        })
        .collect();
    rng.shuffle(&mut edge);
    let mut taken: HashSet<(i32, i32)> = HashSet::new();
    let mut bites = 0;
    for (x, y) in edge {
        if bites >= 9 {
            break;
        }
        if (-3..4).any(|i| (-3..4).any(|j| taken.contains(&(x + i, y + j)))) {
            continue;
        }
        c.clear_rect(x, y, x + 1, y + 1);
        for i in 0..2 {
            for j in 0..2 {
                taken.insert((x + i, y + j));
            }
        }
        bites += 1;
    }
    let mut inner: Vec<(i32, i32)> = pts
        .iter()
        .copied()
        .filter(|&(x, y)| {
            [-3, 3].iter().all(|&dx| {
                [-3, 3].iter().all(|&dy| {
                    (0..T).contains(&(x + dx))
                        && (0..T).contains(&(y + dy))
                        && c.get(x + dx, y + dy).is_some()
                })
            })
        })
        .collect();
    rng.shuffle(&mut inner);
    let mut holes = 0;
    for (x, y) in inner {
        if holes >= 3 {
            break;
        }
        if (-4..5).any(|i| (-4..5).any(|j| taken.contains(&(x + i, y + j)))) {
            continue;
        }
        c.clear_rect(x, y, x + 1, y + 1);
        for i in 0..2 {
            for j in 0..2 {
                taken.insert((x + i, y + j));
            }
        }
        holes += 1;
    }
    let mut top: Vec<(i32, i32)> = pts
        .iter()
        .copied()
        .filter(|&(x, y)| c.get(x, y).is_some())
        .collect();
    top.sort_by_key(|p| p.0 + p.1); // stable
    top.truncate(14);
    rng.shuffle(&mut top);
    for &(x, y) in top.iter().take(2) {
        if c.inside(x + 1, y) && c.get(x + 1, y).is_some() && c.get(x, y).is_some() {
            c.hline(x, x + 1, y, GLINT);
        }
    }
    c.merge_isolated();
    c.despeckle();
    Ok(c)
}
