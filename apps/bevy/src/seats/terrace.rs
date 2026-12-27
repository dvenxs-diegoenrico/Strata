//! What the hill of a family is built with: steps of grass held by dry stone walls, and the
//! trodden path with its stairs that goes from one step to the next.
use crate::kit::buildings::Drum;
use crate::scenery::Builder;
use crate::seasons::Season;

use super::line::{BACK, DEEP, RISE};

/// Half of how wide a step is.
pub const HALF: f32 = 2.1;

fn chance(a: usize, b: usize) -> f32 {
    (crate::relief::scatter(a * 131 + b * 7 + 11) % 1000) as f32 / 1000.0
}

/// The grass of a step, level, from its wall to the foot of the next one.
pub(super) fn grass(b: &mut Builder, season: Season) {
    let tones = match season {
        Season::Spring | Season::Summer => ["grass_mid", "grass_light", "grass_dark"],
        Season::Harvest => ["grass_light", "thatch_mid", "grass_mid"],
        Season::Winter => ["grass_dark", "grass_mid", "grass_dark"],
    }
    .map(|name| b.color(name));
    const COLUMNS: usize = 84;
    const ROWS: usize = 5;
    let (wide, deep) = (2.0 * HALF / COLUMNS as f32, DEEP / ROWS as f32);
    for column in 0..COLUMNS {
        for row in 0..ROWS {
            let (x, z) = (column as f32 * wide - HALF, row as f32 * deep - DEEP / 2.0);
            // Wide drifts with frayed borders, as in the rest of the land.
            let drift = (x * 4.1 + 0.2).sin()
                + (z * 9.0 + x * 1.9 - 1.6).sin()
                + 0.9 * (chance(column, row) - 0.5);
            let tone = tones[if drift > 1.2 {
                1
            } else if drift < -1.1 {
                2
            } else {
                0
            }];
            b.face(
                &[
                    [x, 0.0, z],
                    [x, 0.0, z + deep],
                    [x + wide, 0.0, z + deep],
                    [x + wide, 0.0, z],
                ],
                tone,
                [x, -1.0, z],
            );
        }
    }
    // Tufts here and there, off the middle, where people are.
    let blades = [b.color("grass_dark"), b.color("leaf_light")];
    for n in 0..150 {
        let x = (chance(n, 21) * 2.0 - 1.0) * HALF;
        let z = (chance(n, 22) - 0.5) * DEEP * 0.9;
        let size = 0.007 + 0.008 * chance(n, 23);
        let tone = blades[usize::from(chance(n, 24) > 0.6)];
        for k in 0..3 {
            let turn = k as f32 * 2.1 + chance(n, 25) * 6.0;
            let lean = size * 0.5;
            let top = [x + lean * turn.sin(), size, z + lean * turn.cos()];
            b.beam([x, 0.0, z], top, 0.0016, tone);
        }
    }
}

/// A wall of stones laid dry, a little proud of the grass, in courses that never line up.
pub(super) fn wall(b: &mut Builder) {
    let tones = ["rock_mid", "rock_light", "rock_mid", "road_light"].map(|name| b.color(name));
    let (gap, moss) = (b.color("rock_dark"), b.color("grass_dark"));
    let front = DEEP / 2.0;
    b.block(
        [0.0, -RISE - 0.004, front - 0.006],
        0.0,
        [2.0 * HALF, RISE, 0.012],
        gap,
        Some(gap),
    );
    const COURSES: usize = 3;
    let high = RISE / COURSES as f32;
    for course in 0..COURSES {
        let mut x = -HALF - 0.03 * chance(course, 90);
        let mut n = 0;
        while x < HALF {
            let long = 0.032 + 0.036 * chance(n, course);
            let luck = chance(n, course + 40);
            let tone = if course == 0 && luck > 0.93 {
                moss
            } else {
                tones[(luck * 3.99) as usize]
            };
            let out = 0.004 + 0.005 * chance(n, course + 70);
            let y = -RISE + course as f32 * high - 0.002;
            b.soft(
                [x + long / 2.0, y, front - 0.004 + out],
                0.0,
                [long * 0.95, high * 0.95 + 0.002, 0.016],
                0.004,
                tone,
                tone,
            );
            x += long;
            n += 1;
        }
    }
}

/// The path from someone, at the middle of their step, to a child `dx` thousandths to the side
/// on the step below: trodden earth along the grass, stairs down the wall and earth again.
pub(super) fn path(b: &mut Builder, dx: i16) {
    let (earth, edge) = (b.color("road_light"), b.color("soil_light"));
    let (tread, side) = (b.color("rock_light"), b.color("rock_mid"));
    let dx = f32::from(dx) / 1000.0;
    let front = DEEP / 2.0;
    let mut ribbon = |points: &[[f32; 3]], half: f32, lift: f32, tone: [f32; 4]| {
        for pair in points.windows(2) {
            let (p, q) = (pair[0], pair[1]);
            let (ax, az) = (q[0] - p[0], q[2] - p[2]);
            let long = (ax * ax + az * az).sqrt().max(1e-4);
            let (sx, sz) = (az / long * half, -ax / long * half);
            let y = p[1] + lift;
            b.face(
                &[
                    [p[0] - sx, y, p[2] - sz],
                    [p[0] + sx, y, p[2] + sz],
                    [q[0] + sx, y, q[2] + sz],
                    [q[0] - sx, y, q[2] - sz],
                ],
                tone,
                [p[0], y - 1.0, p[2]],
            );
        }
    };
    // Out from the feet, along the front of the step and to the head of the stairs.
    let from = 0.022 - BACK;
    let along: Vec<[f32; 3]> = (0..=14)
        .map(|n| {
            let t = n as f32 / 14.0;
            // A little of a curve, as feet cut a corner.
            let ease = 0.75 * t + 0.25 * t * t * (3.0 - 2.0 * t);
            [dx * ease, 0.0, from + (front - from) * t]
        })
        .collect();
    let down: Vec<[f32; 3]> = (0..=3)
        .map(|n| {
            [
                dx,
                -RISE,
                front + 0.03 + (DEEP - BACK - front - 0.05) * n as f32 / 3.0,
            ]
        })
        .collect();
    for points in [&along, &down] {
        ribbon(points, 0.0105, 0.0012, edge);
        ribbon(points, 0.0075, 0.002, earth);
    }
    const TREADS: usize = 4;
    for n in 0..TREADS {
        let high = RISE * (TREADS - n) as f32 / (TREADS + 1) as f32;
        b.soft(
            [dx, -RISE - 0.002, front + 0.012 + 0.0095 * n as f32],
            0.0,
            [0.034, high + 0.002, 0.012],
            0.0016,
            side,
            tread,
        );
    }
    // The top stone, level with the grass.
    Drum::new([dx, -0.003, front - 0.004], [0.018, 0.016], 0.0065, 8).draw(b, side, Some(tread));
}
