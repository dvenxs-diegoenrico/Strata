//! Coarser drawings of a shape for when it is far away, made from the shape itself, part by part
//! (a trunk, a clump of leaves, a roof). The points of a part are gathered into the cells of a
//! lattice and each cell keeps one of them; what is long and thinner than a cell stays as a bare
//! stick, and what is smaller than a cell every way is left out. Whatever the model, the season's paint or the state it
//! is in, its far drawing follows, and there is no second model to keep up to date.
use std::collections::{BTreeMap, BTreeSet};

use crate::kit::bounds;
use crate::relief::ReliefMesh;
use crate::scenery::{cross, dot, normalize, sub, Point};

/// The detail a thing can be drawn in: finely, and coarser from two distances on.
pub const TIERS: usize = 3;
/// How far back over a line a thing must come to be drawn finer again, so that none flickers
/// on the line as the camera breathes.
const SLACK: f32 = 1.12;

/// The detail to draw a thing in, 0 the finest: `sizes` is how many times its own size it is
/// from the eye, `lines` where the detail changes and `had` the one it was drawn in.
pub fn tier<const N: usize>(lines: [f32; N], sizes: f32, had: Option<usize>) -> usize {
    let mut tier = 0;
    for (n, line) in lines.into_iter().enumerate() {
        let coarser = had.is_some_and(|had| had > n);
        if sizes > if coarser { line / SLACK } else { line } {
            tier = n + 1;
        }
    }
    tier
}

/// Which part of the shape each point belongs to, by number: faces that touch are one part.
fn parts(shape: &ReliefMesh) -> (Vec<usize>, usize) {
    fn root(of: &mut [usize], mut n: usize) -> usize {
        while of[n] != n {
            of[n] = of[of[n]];
            n = of[n];
        }
        n
    }
    let mut same = BTreeMap::new();
    let mut of: Vec<usize> = (0..shape.positions.len())
        .map(|n| {
            *same
                .entry(shape.positions[n].map(f32::to_bits))
                .or_insert(n)
        })
        .collect();
    for tri in shape.indices.chunks_exact(3) {
        let first = root(&mut of, tri[0] as usize);
        for &n in &tri[1..] {
            let other = root(&mut of, n as usize);
            of[other] = first;
        }
    }
    let mut numbers = BTreeMap::new();
    let part_of = (0..of.len())
        .map(|n| {
            let (root, next) = (root(&mut of, n), numbers.len());
            *numbers.entry(root).or_insert(next)
        })
        .collect();
    (part_of, numbers.len())
}

/// A part that is long and thin: its two ends and how thick it is at each, never nothing (the
/// tip of a reed).
fn stick(points: &[Point], cell: f32) -> Option<[(Point, f32); 2]> {
    let mean = |of: &[Point]| {
        let sum = of.iter().fold([0.0; 3], |a, p| add(a, *p));
        sum.map(|v| v / of.len().max(1) as f32)
    };
    let farthest = |from: Point| {
        let away = |p: &Point| distance(*p, from);
        *points
            .iter()
            .max_by(|a, b| away(a).total_cmp(&away(b)))
            .unwrap_or(&from)
    };
    let tip = farthest(mean(points));
    let tail = farthest(tip);
    let long = distance(tip, tail);
    let along = normalize(sub(tail, tip));
    // The middle of each end, and of what lies near it the farthest from the line between them.
    let near = |low: f32, high: f32| -> Vec<Point> {
        let within = |p: &&Point| (low..=high).contains(&(dot(sub(**p, tip), along) / long));
        points.iter().filter(within).copied().collect()
    };
    let (from, to) = (mean(&near(-0.1, 0.2)), mean(&near(0.8, 1.1)));
    let line = normalize(sub(to, from));
    let wide = |of: &[Point]| {
        let off = |p: &Point| {
            let d = sub(*p, from);
            let on = dot(d, line);
            distance(d, line.map(|v| v * on))
        };
        of.iter().map(off).fold(0.0, f32::max)
    };
    let most = 2.0 * wide(points);
    (most < cell * 1.5 && long > most * 2.0).then(|| {
        [
            (from, wide(&near(-0.1, 0.35)).max(cell * 0.02)),
            (to, wide(&near(0.65, 1.1)).max(cell * 0.02)),
        ]
    })
}

fn add(a: Point, b: Point) -> Point {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn distance(a: Point, b: Point) -> f32 {
    let d = sub(a, b);
    dot(d, d).sqrt()
}

/// Four sides from one end to the other, and no caps: nobody will see them.
fn draw_stick(out: &mut ReliefMesh, ends: [(Point, f32); 2], color: [f32; 4]) {
    let along = normalize(sub(ends[1].0, ends[0].0));
    let up = if along[1].abs() > 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let u = normalize(cross(along, up));
    let v = cross(along, u);
    let first = out.positions.len() as u32;
    for (end, thick) in ends {
        for side in [u, v, u.map(|n| -n), v.map(|n| -n)] {
            out.positions.push(add(end, side.map(|n| n * thick)));
            out.normals.push(side);
            out.colors.push(color);
        }
    }
    for k in 0..4 {
        let (a, b) = (first + k, first + (k + 1) % 4);
        out.indices.extend([a, b, b + 4, a, b + 4, a + 4]);
    }
}

/// The shape drawn with about `across` cells along its longest side. The point a cell keeps is
/// the one farthest out, so the outline stays as wide, as tall and as jagged as it was, and the
/// foot stays on the ground.
pub fn coarse(shape: &ReliefMesh, across: f32) -> ReliefMesh {
    let mut out = ReliefMesh::default();
    if shape.positions.is_empty() {
        return out;
    }
    let (low, high) = bounds(shape);
    let size = sub(high, low);
    let cell = size[0].max(size[1]).max(size[2]).max(1e-6) / across.max(1.0);
    let middle = [0, 1, 2].map(|axis| (low[axis] + high[axis]) / 2.0);
    // The parts that stay whole, the ones that become sticks and the ones too small to see.
    let (part_of, count) = parts(shape);
    let mut points = vec![Vec::new(); count];
    let mut colors = vec![[0.0; 4]; count];
    for (n, &part) in part_of.iter().enumerate() {
        points[part].push(shape.positions[n]);
        colors[part] = shape.colors[n];
    }
    let whole: Vec<bool> = points
        .iter()
        .zip(&colors)
        .map(|(points, &color)| {
            let span = points.iter().map(|p| distance(*p, points[0]));
            if span.fold(0.0, f32::max) < cell * 0.8 {
                return false;
            }
            let stick = stick(points, cell);
            if let Some(ends) = stick {
                draw_stick(&mut out, ends, color);
            }
            stick.is_none()
        })
        .collect();
    // Which cell each point is in, and the point each cell keeps.
    let mut cells: BTreeMap<(usize, [i32; 3]), usize> = BTreeMap::new();
    let mut kept: Vec<Point> = Vec::new();
    let away = |p: Point| distance(p, middle);
    let cell_of: Vec<usize> = shape
        .positions
        .iter()
        .zip(&part_of)
        .map(|(&p, &part)| {
            let key = [0, 1, 2].map(|axis| ((p[axis] - middle[axis]) / cell).round() as i32);
            let nth = *cells.entry((part, key)).or_insert_with(|| {
                kept.push(p);
                kept.len() - 1
            });
            if away(p) > away(kept[nth]) {
                kept[nth] = p;
            }
            nth
        })
        .collect();
    // The faces that still have three corners, each once. A corner is shared by the faces of one
    // color that look the same way, so folds stay folds for the light and for the ink.
    let mut corners: BTreeMap<(usize, [u32; 4], [bool; 3]), u32> = BTreeMap::new();
    let mut faces = BTreeSet::new();
    for tri in shape.indices.chunks_exact(3) {
        let at = [0, 1, 2].map(|n| cell_of[tri[n] as usize]);
        let melted = at[0] == at[1] || at[1] == at[2] || at[2] == at[0];
        if melted || !whole[part_of[tri[0] as usize]] {
            continue;
        }
        let first = (0..3).min_by_key(|&n| at[n]).unwrap_or(0);
        if !faces.insert([0, 1, 2].map(|n| at[(first + n) % 3])) {
            continue;
        }
        let [a, b, c] = at.map(|n| kept[n]);
        let facing = cross(sub(b, a), sub(c, a));
        if dot(facing, facing) <= 1e-18 {
            continue;
        }
        let side = facing.map(|v| v >= 0.0);
        for (n, &cell) in at.iter().enumerate() {
            let color = shape.colors[tri[n] as usize];
            let vertex = *corners
                .entry((cell, color.map(f32::to_bits), side))
                .or_insert_with(|| {
                    out.positions.push(kept[cell]);
                    out.normals.push([0.0; 3]);
                    out.colors.push(color);
                    out.positions.len() as u32 - 1
                });
            let normal = &mut out.normals[vertex as usize];
            *normal = add(*normal, facing);
            out.indices.push(vertex);
        }
    }
    for normal in &mut out.normals {
        *normal = normalize(*normal);
    }
    // What it stands on stays on the ground, even where its lowest part was too small to keep.
    let foot = out.positions.iter().fold(high[1], |y, p| y.min(p[1]));
    for p in &mut out.positions {
        if p[1] < foot + cell / 4.0 {
            p[1] -= foot - low[1];
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit;
    use crate::palette::Palette;

    #[test]
    fn a_thing_is_drawn_coarser_from_afar_and_does_not_flicker_on_the_line() {
        let lines = [24.0, 58.0];
        assert_eq!(tier(lines, 5.0, None), 0);
        assert_eq!(tier(lines, 25.0, None), 1);
        assert_eq!(tier(lines, 59.0, None), 2);
        for (n, line) in lines.into_iter().enumerate() {
            // Going away it changes at the line; coming back, a little nearer than that.
            assert_eq!(tier(lines, line + 0.1, Some(n)), n + 1);
            assert_eq!(tier(lines, line - 0.1, Some(n + 1)), n + 1);
            assert_eq!(tier(lines, line / SLACK - 0.1, Some(n + 1)), n);
        }
        // From the far end of the zoom straight to the ground, and back.
        assert_eq!(tier(lines, 3.0, Some(2)), 0);
        assert_eq!(tier(lines, 500.0, Some(0)), 2);
    }

    #[test]
    fn a_coarse_drawing_is_lighter_and_keeps_the_size_the_foot_and_the_colors() {
        let palette = Palette::load().unwrap();
        for id in [
            "nature_pine",
            "nature_oak",
            "nature_jungle_tree",
            "nature_reeds",
            "nature_cactus",
            "building_house",
        ] {
            let whole = kit::build(kit::find(id).unwrap(), &palette).0;
            let (low, high) = bounds(&whole);
            let mut last = whole.positions.len();
            for across in [10.0, 4.0] {
                let far = coarse(&whole, across);
                assert!(
                    far.positions.len() * 3 < last * 2,
                    "{id}: {}",
                    far.positions.len()
                );
                last = far.positions.len();
                assert!(far.indices.len() >= 3 * 4, "{id} is gone");
                let (l, h) = bounds(&far);
                let cell = (0..3).map(|k| high[k] - low[k]).fold(0.0, f32::max) / across;
                for axis in 0..3 {
                    assert!((l[axis] - low[axis]).abs() <= cell, "{id} axis {axis}");
                    assert!((h[axis] - high[axis]).abs() <= cell, "{id} axis {axis}");
                    assert!(
                        l[axis] >= low[axis] - cell * 0.1 && h[axis] <= high[axis] + cell * 0.1
                    );
                }
                assert!(far.colors.iter().all(|c| whole.colors.contains(c)));
                assert_eq!(far, coarse(&whole, across));
                // The light and the culling agree on which way every face looks.
                for tri in far.indices.chunks(3) {
                    let [a, b, c] = [0, 1, 2].map(|n| far.positions[tri[n] as usize]);
                    let facing = cross(sub(b, a), sub(c, a));
                    for &n in tri {
                        assert!(dot(facing, far.normals[n as usize]) > 0.0, "{id}");
                    }
                }
            }
        }
        // A trunk thinner than a cell is still there, as a stick of its own color.
        let jungle = kit::build(kit::find("nature_jungle_tree").unwrap(), &palette).0;
        let bark = palette.get("wood_light").unwrap().linear();
        let far = coarse(&jungle, 4.0);
        let trunk = (far.positions.iter().zip(&far.colors))
            .filter(|(_, color)| **color == bark)
            .map(|(p, _)| p[1]);
        assert!(trunk.clone().fold(1.0, f32::min) < 0.01 && trunk.fold(0.0, f32::max) > 0.2);
        assert!(coarse(&ReliefMesh::default(), 5.0).positions.is_empty());
    }
}
