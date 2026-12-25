//! Round shapes for living things: a faceted ball and a tapered tube. Bodies, heads, limbs,
//! necks and tails are built from these instead of boxes, so an animal reads as flesh and wool
//! under the ink. Facets are kept shallow enough (eight around) that the inker draws no crease
//! between them: the outline and the three tones do the work.
use super::{Builder, Point};
use std::f32::consts::TAU;

type Color = [f32; 4];

/// Faces around a ball or a round tube.
pub(crate) const AROUND: usize = 8;

/// An ellipsoid centred on `c` with radii `r` (x, y, z), leaned by `lean` radians about the x
/// axis (positive lifts its +z end). `tones` are its belly, its flank and its back.
pub(crate) fn ball(b: &mut Builder, c: Point, r: Point, lean: f32, tones: [Color; 3]) {
    // Latitudes from the underside to the top, in degrees, and the tone of each band.
    const RINGS: [f32; 6] = [-90.0, -48.0, -14.0, 20.0, 54.0, 90.0];
    let (ls, lc) = lean.sin_cos();
    let at = |ring: usize, k: usize| -> Point {
        let lat = RINGS[ring].to_radians();
        let lon = k as f32 * TAU / AROUND as f32;
        let (x, y, z) = (
            r[0] * lat.cos() * lon.cos(),
            r[1] * lat.sin(),
            r[2] * lat.cos() * lon.sin(),
        );
        [c[0] + x, c[1] + y * lc + z * ls, c[2] + z * lc - y * ls]
    };
    for ring in 0..RINGS.len() - 1 {
        let tone = tones[match ring {
            0 | 1 => 0,
            2 | 3 => 1,
            _ => 2,
        }];
        for k in 0..AROUND {
            let n = (k + 1) % AROUND;
            let quad = [at(ring, k), at(ring, n), at(ring + 1, n), at(ring + 1, k)];
            if ring == 0 {
                b.face(&quad[1..], tone, c);
            } else if ring == RINGS.len() - 2 {
                b.face(&quad[..3], tone, c);
            } else {
                b.face(&quad, tone, c);
            }
        }
    }
}

fn sub(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: Point, b: Point) -> Point {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn unit(a: Point) -> Point {
    let length = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt().max(1e-9);
    [a[0] / length, a[1] / length, a[2] / length]
}

/// A tube through `path`, each point with its own radius: a tapered leg, a curved neck, a tail.
/// It has `sides` faces around and is closed at both ends.
pub(crate) fn tube(b: &mut Builder, path: &[(Point, f32)], sides: usize, color: Color) {
    if path.len() < 2 {
        return;
    }
    let last = path.len() - 1;
    // One steady side vector for the whole tube, so its rings do not twist against each other.
    let axis = unit(sub(path[last].0, path[0].0));
    let side = if axis[1].abs() > 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        unit(cross(axis, [0.0, 1.0, 0.0]))
    };
    let rings: Vec<Vec<Point>> = (0..=last)
        .map(|n| {
            let along = unit(sub(path[(n + 1).min(last)].0, path[n.saturating_sub(1)].0));
            let u = unit(cross(along, cross(side, along)));
            let v = unit(cross(along, u));
            let (c, radius) = path[n];
            (0..sides)
                .map(|k| {
                    let (s, co) = (k as f32 * TAU / sides as f32).sin_cos();
                    [
                        c[0] + radius * (u[0] * co + v[0] * s),
                        c[1] + radius * (u[1] * co + v[1] * s),
                        c[2] + radius * (u[2] * co + v[2] * s),
                    ]
                })
                .collect()
        })
        .collect();
    for n in 0..last {
        let inside = [
            (path[n].0[0] + path[n + 1].0[0]) / 2.0,
            (path[n].0[1] + path[n + 1].0[1]) / 2.0,
            (path[n].0[2] + path[n + 1].0[2]) / 2.0,
        ];
        for k in 0..sides {
            let m = (k + 1) % sides;
            b.face(
                &[rings[n][k], rings[n][m], rings[n + 1][m], rings[n + 1][k]],
                color,
                inside,
            );
        }
    }
    b.face(&rings[0], color, path[1].0);
    b.face(&rings[last], color, path[last - 1].0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::bounds;
    use crate::palette::Palette;

    #[test]
    fn a_ball_fills_its_radii_and_faces_out() {
        let palette = Palette::load().unwrap();
        let mut b = Builder::new(&palette);
        let tone = b.color("bone");
        ball(&mut b, [1.0, 2.0, 3.0], [0.1, 0.2, 0.3], 0.0, [tone; 3]);
        let (low, high) = bounds(&b.mesh);
        for (axis, radius) in [0.1, 0.2, 0.3].into_iter().enumerate() {
            let centre = [1.0, 2.0, 3.0][axis];
            assert!(
                (high[axis] - centre - radius).abs() < radius * 0.1,
                "axis {axis}"
            );
            assert!((centre - low[axis] - radius).abs() < radius * 0.1);
        }
        // Every face looks away from the centre.
        for (p, n) in b.mesh.positions.iter().zip(&b.mesh.normals) {
            let out = [p[0] - 1.0, p[1] - 2.0, p[2] - 3.0];
            assert!(out[0] * n[0] + out[1] * n[1] + out[2] * n[2] > 0.0);
            assert!(n.iter().all(|v| v.is_finite()));
        }
        // Leaned a quarter turn, its long axis stands up.
        let mut b = Builder::new(&palette);
        ball(
            &mut b,
            [0.0; 3],
            [0.1, 0.1, 0.4],
            std::f32::consts::FRAC_PI_2,
            [tone; 3],
        );
        let (low, high) = bounds(&b.mesh);
        assert!(high[1] - low[1] > 0.7 && high[2] - low[2] < 0.25);
    }

    #[test]
    fn a_tube_follows_its_path_and_tapers() {
        let palette = Palette::load().unwrap();
        let mut b = Builder::new(&palette);
        let tone = b.color("bone");
        tube(
            &mut b,
            &[
                ([0.0, 0.0, 0.0], 0.2),
                ([0.0, 1.0, 0.0], 0.1),
                ([0.5, 2.0, 0.0], 0.05),
            ],
            6,
            tone,
        );
        let (low, high) = bounds(&b.mesh);
        assert!(low[1] > -0.11 && high[1] < 2.06 && high[1] > 1.95);
        assert!(low[0] < -0.19 && high[0] > 0.5 && high[0] < 0.56);
        assert!(b.mesh.normals.iter().flatten().all(|v| v.is_finite()));
        // Six sides, two spans and two caps.
        assert!(!b.mesh.indices.is_empty());
        // A single point draws nothing.
        let mut none = Builder::new(&palette);
        tube(&mut none, &[([0.0; 3], 0.1)], 6, tone);
        assert!(none.mesh.positions.is_empty());
    }
}
