//! Where a home cooks and warms itself, and what hangs on its wall.
use crate::kit::buildings::{cylinder, front, Drum};
use crate::kit::disasters::flame;
use crate::kit::shapes::ball;
use crate::scenery::Builder;

use super::Make;

pub(super) fn hearth(b: &mut Builder, make: &Make) {
    let (stone, light, dark, iron, ember) = (
        b.color("rock_mid"),
        b.color("rock_light"),
        b.color("soft_black"),
        b.color("rock_dark"),
        b.color("lava_hot"),
    );
    match make.look {
        // Stones round a fire on the floor, with the pot over it.
        0 => {
            for k in 0..9 {
                let a = k as f32 * std::f32::consts::TAU / 9.0;
                ball(
                    b,
                    [0.026 * a.cos(), 0.003, 0.026 * a.sin()],
                    [0.0075, 0.006, 0.0062],
                    0.0,
                    [stone, stone, light],
                );
            }
            b.beam(
                [-0.015, 0.004, 0.006],
                [0.015, 0.006, -0.006],
                0.006,
                make.leg,
            );
            b.beam(
                [-0.012, 0.004, -0.008],
                [0.013, 0.007, 0.007],
                0.006,
                make.leg,
            );
            flame(b, [0.0, 0.006, 0.0], 0.62, 0.0);
            flame(b, [0.007, 0.006, 0.004], 0.4, 0.45);
        }
        // A chimney of stone or brick against the wall.
        1 | 2 => {
            let (wall, lip) = if make.look == 1 {
                (light, stone)
            } else {
                (b.color("terracotta"), make.metal)
            };
            for x in [-0.034, 0.034] {
                b.soft([x, 0.0, 0.0], 0.0, [0.018, 0.05, 0.036], 0.002, wall, wall);
            }
            b.block([0.0, 0.0, -0.014], 0.0, [0.052, 0.05, 0.006], dark, None);
            b.soft(
                [0.0, 0.05, 0.0],
                0.0,
                [0.09, 0.008, 0.042],
                0.0016,
                lip,
                lip,
            );
            b.soft(
                [0.0, 0.058, -0.004],
                0.0,
                [0.062, 0.076, 0.028],
                0.002,
                wall,
                wall,
            );
            b.block(
                [0.0, 0.0, 0.006],
                0.0,
                [0.05, 0.004, 0.034],
                stone,
                Some(dark),
            );
            b.beam(
                [-0.014, 0.006, 0.004],
                [0.014, 0.008, -0.002],
                0.006,
                make.leg,
            );
            flame(b, [0.0, 0.007, 0.002], 0.62, 0.0);
            flame(b, [0.009, 0.007, 0.004], 0.42, 0.45);
            // The pot on its hook, and a jug on the shelf.
            b.beam([-0.012, 0.05, 0.006], [-0.012, 0.034, 0.006], 0.0014, iron);
            ball(
                b,
                [-0.012, 0.028, 0.006],
                [0.008, 0.007, 0.008],
                0.0,
                [iron; 3],
            );
            Drum::new([0.024, 0.058, 0.01], [0.004, 0.0052], 0.012, 12).draw(
                b,
                make.cloth,
                Some(dark),
            );
        }
        // A cooker; what came after it only glows.
        _ => {
            let body = b.color("bone");
            b.soft(
                [0.0, 0.0, 0.0],
                0.0,
                [0.05, 0.042, 0.036],
                0.002,
                body,
                body,
            );
            front(b, [-0.018, 0.018], [0.008, 0.026], 0.0186, dark);
            b.beam(
                [-0.016, 0.03, 0.021],
                [0.016, 0.03, 0.021],
                0.0022,
                make.metal,
            );
            for (n, x) in [-0.012, 0.012].into_iter().enumerate() {
                let ring = if n == 0 { ember } else { dark };
                Drum::new([x, 0.042, 0.0], [0.0085, 0.0085], 0.0012, 16).draw(b, ring, Some(ring));
            }
            Drum::new([-0.012, 0.0432, 0.0], [0.0075, 0.0085], 0.011, 14).draw(
                b,
                make.metal,
                Some(make.cloth),
            );
            // Steam from the pot.
            let up = b.phase();
            let steam = crate::surface::airy(b.color("water_foam"));
            for k in 0..3 {
                let t = (up + k as f32 / 3.0).fract();
                let size = 0.0025 + 0.004 * t;
                ball(
                    b,
                    [-0.012 + 0.003 * (t * 6.0).sin(), 0.058 + 0.03 * t, 0.0],
                    [size; 3],
                    0.0,
                    [steam; 3],
                );
            }
        }
    }
}

/// Its middle is at the origin; the wall is just behind.
pub(super) fn hanging(b: &mut Builder, make: &Make) {
    let (iron, dark) = (b.color("rock_dark"), b.color("soft_black"));
    if make.look < 2 {
        // A rail with a pan, a ladle and herbs drying.
        b.beam(
            [-0.036, 0.014, 0.003],
            [0.036, 0.014, 0.003],
            0.0026,
            make.leg,
        );
        cylinder(
            b,
            [-0.026, -0.006, 0.002],
            [-0.026, -0.006, 0.005],
            0.0092,
            16,
            iron,
            Some(dark),
        );
        b.beam(
            [-0.026, 0.002, 0.0035],
            [-0.026, 0.014, 0.0035],
            0.002,
            iron,
        );
        b.beam(
            [-0.009, 0.014, 0.004],
            [-0.009, -0.007, 0.004],
            0.0016,
            make.top,
        );
        ball(
            b,
            [-0.009, -0.009, 0.0045],
            [0.0036, 0.003, 0.0026],
            0.0,
            [make.top; 3],
        );
        for (x, name) in [
            (0.006, "leaf_mid"),
            (0.018, "cloth_berry"),
            (0.03, "leaf_light"),
        ] {
            let tone = b.color(name);
            b.beam([x, 0.014, 0.0035], [x, 0.004, 0.0035], 0.0012, make.top);
            for k in 0..4 {
                let spread = (k as f32 - 1.5) * 0.0024;
                b.beam(
                    [x, 0.005, 0.004],
                    [x + spread, -0.0085, 0.0045],
                    0.0026,
                    tone,
                );
            }
        }
        return;
    }
    let (paper, sky, land, sun) = (
        b.color("aged_paper"),
        b.color("water_shallow"),
        b.color("leaf_mid"),
        b.color("pale_gold"),
    );
    let frame = if make.look == 2 {
        b.color("brass")
    } else {
        make.leg
    };
    match make.look {
        // The island in a frame, and a clock beside it.
        2..=4 => {
            b.soft(
                [-0.012, -0.017, 0.001],
                0.0,
                [0.046, 0.034, 0.003],
                0.0008,
                frame,
                frame,
            );
            front(b, [-0.032, 0.008], [-0.014, 0.014], 0.003, sky);
            front(b, [-0.032, 0.008], [-0.014, -0.004], 0.0034, land);
            let hill = [
                [-0.028, -0.005, 0.0036],
                [-0.003, -0.005, 0.0036],
                [-0.016, 0.007, 0.0036],
            ];
            b.face(&hill, land, [-0.016, 0.0, -1.0]);
            cylinder(
                b,
                [0.0, 0.009, 0.003],
                [0.0, 0.009, 0.0038],
                0.0028,
                12,
                sun,
                Some(sun),
            );
            cylinder(
                b,
                [0.03, 0.003, 0.0],
                [0.03, 0.003, 0.003],
                0.0105,
                20,
                frame,
                Some(paper),
            );
            b.beam([0.03, 0.003, 0.0036], [0.03, 0.0095, 0.0036], 0.0011, dark);
            b.beam([0.03, 0.003, 0.0036], [0.0348, 0.003, 0.0036], 0.0011, dark);
        }
        // A screen with the day's weather.
        5 => {
            b.soft(
                [0.0, -0.018, 0.001],
                0.0,
                [0.07, 0.036, 0.0024],
                0.0008,
                dark,
                dark,
            );
            front(
                b,
                [-0.033, 0.033],
                [-0.016, 0.016],
                0.0026,
                b.color("window_glass"),
            );
            cylinder(
                b,
                [-0.018, 0.002, 0.0028],
                [-0.018, 0.002, 0.0032],
                0.007,
                16,
                sun,
                Some(sun),
            );
            for (n, wide) in [0.026, 0.018, 0.022].into_iter().enumerate() {
                let y = 0.007 - 0.008 * n as f32;
                front(b, [0.0, wide], [y, y + 0.003], 0.0032, paper);
            }
        }
        // A square of living moss.
        _ => {
            b.soft(
                [0.0, -0.02, 0.0],
                0.0,
                [0.066, 0.04, 0.003],
                0.0008,
                make.top,
                make.top,
            );
            let leaves = ["leaf_dark", "leaf_mid", "leaf_light"].map(|name| b.color(name));
            for n in 0..28 {
                let (x, y) = (
                    (n % 7) as f32 * 0.0088 - 0.0264,
                    (n / 7) as f32 * 0.0088 - 0.0132,
                );
                let size = 0.0046 + 0.0004 * (n * 5 % 4) as f32;
                let tone = leaves[(n * 3 + n / 7) % 3];
                ball(
                    b,
                    [x, y, 0.004],
                    [size, size, 0.0036],
                    0.0,
                    [leaves[0], tone, leaves[2]],
                );
            }
        }
    }
}
