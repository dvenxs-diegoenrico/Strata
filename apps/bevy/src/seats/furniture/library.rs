//! What a library has that no other room does: a way in that can be barred and locked, and a long
//! table with what is being read on it, as each era makes them.
use crate::kit::buildings::{card, front};
use crate::scenery::Builder;

use super::tables::{legs, top};
use super::{Make, TABLE};

/// How wide and high the door is.
const DOOR: [f32; 2] = [0.05, 0.095];

/// A door in the back wall, facing +z: standing open on the daylight, or shut, barred and locked.
pub(super) fn door(b: &mut Builder, make: &Make, locked: bool) {
    let [w, h] = DOOR;
    let half = w / 2.0;
    let (frame, iron, brass, red) = (
        make.leg,
        b.color("rock_dark"),
        b.color("brass"),
        b.color("cloth_madder"),
    );
    for x in [-half - 0.004, half + 0.004] {
        b.beam([x, 0.0, 0.0], [x, h + 0.004, 0.0], 0.007, frame);
    }
    b.beam(
        [-half - 0.008, h + 0.004, 0.0],
        [half + 0.008, h + 0.004, 0.0],
        0.008,
        frame,
    );
    let leaf = match make.look {
        0 => b.color("cloth_undyed_dark"),
        1 | 2 => b.color("wood_mid"),
        3 => b.color("rock_mid"),
        _ => b.color("bone"),
    };
    let seam = b.shade(leaf);
    if !locked {
        // The street outside, and the leaf swung in against the wall.
        let (sky, ground) = (b.color("window_glass"), b.color("road_light"));
        front(b, [-half, half], [h * 0.35, h], 0.001, sky);
        front(b, [-half, half], [0.0, h * 0.35], 0.001, ground);
        let out = [-half - w * 0.55, w * 0.7];
        card(
            b,
            &[
                [-half, 0.0, 0.002],
                [out[0], 0.0, out[1]],
                [out[0], h, out[1]],
                [-half, h, 0.002],
            ],
            leaf,
        );
        b.beam([out[0], 0.0, out[1]], [out[0], h, out[1]], 0.003, seam);
        return;
    }
    front(b, [-half, half], [0.0, h], 0.002, leaf);
    match make.look {
        // Planks with a wooden bar in two brackets; steel with a push bar; a panel that slides.
        0..=2 => {
            for k in -1..=1 {
                let x = k as f32 * w / 3.5;
                front(b, [x - 0.0007, x + 0.0007], [0.0, h], 0.003, seam);
            }
            let bar = if make.look == 0 { make.top } else { iron };
            b.beam(
                [-half - 0.012, h * 0.55, 0.006],
                [half + 0.012, h * 0.55, 0.006],
                0.007,
                bar,
            );
        }
        3 => {
            b.beam(
                [-half + 0.006, h * 0.5, 0.008],
                [half - 0.006, h * 0.5, 0.008],
                0.005,
                iron,
            );
            front(
                b,
                [-half * 0.5, half * 0.5],
                [h * 0.68, h * 0.86],
                0.0025,
                seam,
            );
        }
        _ => {
            front(b, [-0.0007, 0.0007], [0.0, h], 0.003, seam);
            front(b, [-half, half], [h - 0.009, h - 0.004], 0.0035, red);
        }
    }
    // The lock: a padlock on its hasp, or a light that says no.
    if make.look >= 4 {
        front(
            b,
            [half * 0.35, half * 0.65],
            [h * 0.42, h * 0.54],
            0.004,
            iron,
        );
        front(
            b,
            [half * 0.43, half * 0.57],
            [h * 0.45, h * 0.51],
            0.0045,
            red,
        );
    } else {
        let x = half * 0.45;
        b.block(
            [x, h * 0.38, 0.009],
            0.0,
            [0.013, 0.012, 0.007],
            brass,
            Some(brass),
        );
        for side in [-0.0045, 0.0045] {
            b.beam(
                [x + side, h * 0.38 + 0.012, 0.009],
                [x + side, h * 0.38 + 0.02, 0.009],
                0.0024,
                iron,
            );
        }
        b.beam(
            [x - 0.0045, h * 0.38 + 0.02, 0.009],
            [x + 0.0045, h * 0.38 + 0.02, 0.009],
            0.0024,
            iron,
        );
    }
}

/// The long table where one reads: tablets, open books by a candle or a lamp, lit slates.
pub(super) fn reading_table(b: &mut Builder, make: &Make) {
    let size = [0.15, 0.062];
    legs(b, make, size, TABLE - 0.005);
    top(b, make, size, TABLE - 0.005);
    let y = TABLE + 0.0012;
    let (page, ink, cover, glass) = (
        b.color("parchment"),
        b.color("soft_black"),
        b.color("cloth_madder_dark"),
        b.color("water_shallow"),
    );
    for (n, (x, z)) in [
        (-0.045, 0.012),
        (0.045, 0.012),
        (-0.03, -0.015),
        (0.035, -0.016),
    ]
    .into_iter()
    .enumerate()
    {
        match make.look {
            0 => {
                let clay = b.color("sand_mid");
                b.block(
                    [x, y, z],
                    0.2 * n as f32,
                    [0.022, 0.004, 0.017],
                    clay,
                    Some(clay),
                );
                for k in 0..3 {
                    let z = z - 0.005 + 0.005 * k as f32;
                    b.beam(
                        [x - 0.007, y + 0.0045, z],
                        [x + 0.007, y + 0.0045, z],
                        0.001,
                        ink,
                    );
                }
            }
            1..=3 => {
                b.block([x, y, z], 0.0, [0.032, 0.002, 0.022], cover, Some(cover));
                for side in [-0.0076, 0.0076] {
                    b.block(
                        [x + side, y + 0.002, z],
                        0.0,
                        [0.0142, 0.002, 0.019],
                        page,
                        Some(page),
                    );
                    for k in 0..3 {
                        let z = z - 0.005 + 0.005 * k as f32;
                        b.beam(
                            [x + side - 0.005, y + 0.0043, z],
                            [x + side + 0.005, y + 0.0043, z],
                            0.0008,
                            ink,
                        );
                    }
                }
            }
            _ => {
                b.block(
                    [x, y, z],
                    0.0,
                    [0.028, 0.002, 0.02],
                    make.metal,
                    Some(make.metal),
                );
                b.block(
                    [x, y + 0.002, z],
                    0.0,
                    [0.024, 0.0006, 0.016],
                    glass,
                    Some(glass),
                );
            }
        }
    }
    // What lights it, in the middle.
    match make.look {
        0 => {}
        1 | 2 => {
            let (wax, flame) = (b.color("bone"), b.color("lava_hot"));
            b.block([0.0, y, -0.012], 0.0, [0.006, 0.016, 0.006], wax, Some(wax));
            let lick = 0.0012 * b.wave(0.2);
            b.block(
                [0.0, y + 0.016, -0.012],
                0.0,
                [0.003, 0.005 + lick, 0.003],
                flame,
                Some(flame),
            );
        }
        3 => {
            let (shade, stem) = (b.color("cloth_moss"), b.color("brass"));
            b.beam([0.0, y, -0.012], [0.0, y + 0.02, -0.012], 0.0022, stem);
            b.block(
                [0.0, y + 0.02, -0.012],
                0.0,
                [0.03, 0.007, 0.012],
                shade,
                Some(shade),
            );
        }
        _ => {
            let light = b.color("water_foam");
            b.beam(
                [-0.02, y, -0.022],
                [-0.02, y + 0.022, -0.022],
                0.002,
                make.metal,
            );
            b.beam(
                [-0.02, y + 0.022, -0.022],
                [0.02, y + 0.022, -0.012],
                0.003,
                light,
            );
        }
    }
}
