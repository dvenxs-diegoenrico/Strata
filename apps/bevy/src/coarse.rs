//! Coarser drawings of a shape for when it is far away, made from the shape itself: its points
//! are gathered into the cells of a lattice and each cell keeps one of them, so what is smaller
//! than a cell melts into its neighbours. Whatever the model, the season's paint or the state it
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
pub fn tier(lines: [f32; TIERS - 1], sizes: f32, had: Option<usize>) -> usize {
    let mut tier = 0;
    for (n, line) in lines.into_iter().enumerate() {
        let coarser = had.is_some_and(|had| had > n);
        if sizes > if coarser { line / SLACK } else { line } {
            tier = n + 1;
        }
    }
    tier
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
    let away = |p: Point| {
        let d = sub(p, middle);
        dot(d, d)
    };
    // Which cell each point is in, and the point each cell keeps.
    let mut cells: BTreeMap<[i32; 3], usize> = BTreeMap::new();
    let mut kept: Vec<Point> = Vec::new();
    let cell_of: Vec<usize> = shape
        .positions
        .iter()
        .map(|&p| {
            let key = [0, 1, 2].map(|axis| ((p[axis] - middle[axis]) / cell).round() as i32);
            let nth = *cells.entry(key).or_insert_with(|| {
                kept.push(p);
                kept.len() - 1
            });
            if away(p) > away(kept[nth]) {
                kept[nth] = p;
            }
            nth
        })
        .collect();
    // What it stands on stays down: a cell of the lowest layer keeps its lowest point's level.
    for (p, &nth) in shape.positions.iter().zip(&cell_of) {
        if p[1] < low[1] + cell / 2.0 {
            kept[nth][1] = kept[nth][1].min(p[1]);
        }
    }
    // The faces that still have three corners, each once. A corner is shared by the faces of one
    // color that look the same way, so folds stay folds for the light and for the ink.
    let mut corners: BTreeMap<(usize, [u32; 4], [bool; 3]), u32> = BTreeMap::new();
    let mut faces = BTreeSet::new();
    for tri in shape.indices.chunks_exact(3) {
        let at = [0, 1, 2].map(|n| cell_of[tri[n] as usize]);
        if at[0] == at[1] || at[1] == at[2] || at[2] == at[0] {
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
            *normal = [0, 1, 2].map(|axis| normal[axis] + facing[axis]);
            out.indices.push(vertex);
        }
    }
    for normal in &mut out.normals {
        *normal = normalize(*normal);
    }
    // A trunk thinner than a cell has melted away: what hung over it comes down to the ground.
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
                    far.positions.len() * 2 < last,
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
                    assert!(l[axis] >= low[axis] - 1e-6 && h[axis] <= high[axis] + 1e-6);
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
        assert!(coarse(&ReliefMesh::default(), 5.0).positions.is_empty());
    }
}
