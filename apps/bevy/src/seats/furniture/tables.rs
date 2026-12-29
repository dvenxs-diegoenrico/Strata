//! Tables, benches and desks: whatever stands on legs.
use crate::kit::buildings::{front, slab, Drum};
use crate::kit::shapes::{ball, tube};
use crate::scenery::Builder;

use super::{Make, TABLE};

/// Four legs under a top, as the era joins them.
pub(super) fn legs(b: &mut Builder, make: &Make, [w, d]: [f32; 2], high: f32) {
    let (x, z) = (w / 2.0 - 0.008, d / 2.0 - 0.008);
    match make.look {
        // Two crossed trestles.
        0 => {
            for side in [-1.0, 1.0] {
                let x = side * (x - 0.006);
                for lean in [-1.0, 1.0] {
                    b.beam(
                        [x, 0.0, lean * z],
                        [x, high, -lean * z * 0.7],
                        0.006,
                        make.leg,
                    );
                }
            }
        }
        // One foot in the middle, white and round.
        5 | 6 => {
            Drum::new([0.0; 3], [d * 0.32, d * 0.12], 0.005, 16).draw(b, make.leg, Some(make.leg));
            Drum::new([0.0, 0.004, 0.0], [d * 0.08, d * 0.14], high - 0.004, 14)
                .draw(b, make.leg, None);
        }
        _ => {
            for sx in [-1.0, 1.0] {
                for sz in [-1.0, 1.0] {
                    let thick = if make.look >= 3 { 0.0038 } else { 0.0066 };
                    b.beam(
                        [sx * (x + 0.002), 0.0, sz * (z + 0.002)],
                        [sx * x, high, sz * z],
                        thick,
                        make.leg,
                    );
                }
            }
            if make.look < 3 {
                for sz in [-1.0, 1.0] {
                    b.beam(
                        [-x, high * 0.8, sz * z],
                        [x, high * 0.8, sz * z],
                        0.004,
                        make.leg,
                    );
                }
            }
        }
    }
}

pub(super) fn top(b: &mut Builder, make: &Make, [w, d]: [f32; 2], y: f32) {
    if make.look == 0 {
        // Three split logs side by side.
        for n in [-1.0, 0.0, 1.0] {
            b.soft(
                [0.0, y, n * d / 3.0],
                0.0,
                [w, 0.006, d / 3.0 - 0.001],
                0.0016,
                make.leg,
                make.top,
            );
        }
    } else {
        b.soft(
            [0.0, y, 0.0],
            0.0,
            [w, 0.005, d],
            0.0014,
            make.top,
            make.top,
        );
    }
}

pub(super) fn table(b: &mut Builder, make: &Make, food: u8, bread: bool) {
    let size = [0.125, 0.062];
    legs(b, make, size, TABLE - 0.005);
    top(b, make, size, TABLE - 0.005);
    let y = TABLE + 0.0008;
    let (clay, inside, stew, crust, crumb, green, meat, jug) = (
        b.color(if make.look >= 3 {
            "water_foam"
        } else {
            "terracotta"
        }),
        b.color("roof_dark"),
        b.color("cloth_ochre"),
        b.color("thatch_mid"),
        b.color("pale_gold"),
        b.color("leaf_light"),
        b.color("cloth_madder"),
        b.color("cloth_indigo_light"),
    );
    // A bowl for each place, with something in it or not.
    for (n, (x, z)) in [
        (-0.036, 0.02),
        (0.036, 0.02),
        (-0.036, -0.02),
        (0.036, -0.02),
    ]
    .into_iter()
    .enumerate()
    {
        let filled = food >= 2 || (food == 1 && n == 0);
        Drum::new([x, y, z], [0.0042, 0.0074], 0.005, 14).draw(
            b,
            clay,
            Some(if filled { stew } else { inside }),
        );
    }
    if food == 0 {
        // A jug on its side: there was nothing left in it.
        tube(
            b,
            &[
                ([0.004, y + 0.005, -0.004], 0.005),
                ([0.018, y + 0.005, 0.002], 0.003),
            ],
            7,
            jug,
        );
        return;
    }
    let loaf = |b: &mut Builder, x: f32, z: f32, long: f32| {
        ball(
            b,
            [x, y + 0.004, z],
            [long, 0.0052, 0.006],
            0.0,
            [crust, crust, crumb],
        );
    };
    if bread {
        loaf(b, 0.0, 0.0, if food == 1 { 0.006 } else { 0.0115 });
    } else {
        // The pot of grain, as full as the day.
        let (iron, grain) = (b.color("rock_dark"), b.color("pale_gold"));
        Drum::new([0.0, y, 0.0], [0.0082, 0.0112], 0.0085, 16).draw(b, iron, Some(inside));
        if food >= 2 {
            ball(
                b,
                [0.0, y + 0.0078, 0.0],
                [0.0096, 0.0026, 0.0096],
                0.0,
                [grain; 3],
            );
        }
        b.beam(
            [0.004, y + 0.008, 0.0],
            [0.0135, y + 0.018, -0.003],
            0.0018,
            make.leg,
        );
    }
    if food >= 2 {
        Drum::new([-0.014, y, -0.016], [0.0042, 0.0052], 0.009, 12).draw(b, jug, Some(inside));
        Drum::new([-0.014, y + 0.009, -0.016], [0.0052, 0.003], 0.004, 12).draw(b, jug, Some(jug));
    }
    if food >= 3 {
        if bread {
            loaf(b, 0.013, 0.017, 0.009);
        }
        Drum::new([0.016, y, -0.015], [0.011, 0.0135], 0.0028, 16).draw(b, clay, Some(clay));
        ball(
            b,
            [0.016, y + 0.0068, -0.015],
            [0.0088, 0.0058, 0.0066],
            0.0,
            [meat, crust, crust],
        );
        for (x, z, tone) in [
            (-0.012, 0.018, green),
            (-0.017, 0.014, meat),
            (-0.009, 0.013, crumb),
            (-0.014, 0.0205, meat),
        ] {
            ball(b, [x, y + 0.0034, z], [0.0034; 3], 0.0, [tone; 3]);
        }
    }
}

pub(super) fn stool(b: &mut Builder, make: &Make) {
    let y = 0.016;
    for k in 0..3 {
        let a = 0.5 + k as f32 * std::f32::consts::TAU / 3.0;
        b.beam(
            [0.0105 * a.cos(), 0.0, 0.0105 * a.sin()],
            [0.006 * a.cos(), y, 0.006 * a.sin()],
            0.0032,
            make.leg,
        );
    }
    let seat = if make.look >= 3 { make.cloth } else { make.top };
    Drum::new([0.0, y, 0.0], [0.0118, 0.0114], 0.004, 16).draw(b, seat, Some(seat));
}

pub(super) fn form(b: &mut Builder, make: &Make) {
    legs(b, make, [0.11, 0.022], 0.016);
    b.soft(
        [0.0, 0.016, 0.0],
        0.0,
        [0.115, 0.004, 0.022],
        0.0012,
        make.top,
        make.top,
    );
}

pub(super) fn desk(b: &mut Builder, make: &Make) {
    legs(b, make, [0.075, 0.04], TABLE - 0.005);
    top(b, make, [0.075, 0.04], TABLE - 0.005);
    let y = TABLE + 0.0006;
    let (page, ink, glass) = (
        b.color("bone"),
        b.color("soft_black"),
        b.color("window_glass"),
    );
    if make.look >= 4 {
        // A screen on its foot, lit from within.
        Drum::new([0.0, y, -0.008], [0.007, 0.007], 0.0012, 14).draw(
            b,
            make.metal,
            Some(make.metal),
        );
        b.beam([0.0, y, -0.008], [0.0, y + 0.01, -0.009], 0.002, make.metal);
        b.soft(
            [0.0, y + 0.007, -0.009],
            0.0,
            [0.036, 0.022, 0.002],
            0.0008,
            make.metal,
            make.metal,
        );
        front(
            b,
            [-0.0165, 0.0165],
            [y + 0.0085, y + 0.0275],
            -0.0078,
            glass,
        );
        for n in 0..4 {
            let line = y + 0.012 + 0.004 * n as f32;
            front(
                b,
                [-0.013, -0.013 + 0.007 * (1 + n % 3) as f32],
                [line, line + 0.0014],
                -0.0074,
                page,
            );
        }
        return;
    }
    // An open book, a pile of others and the ink.
    for side in [-1.0, 1.0] {
        slab(
            b,
            [side * 0.0003, y + 0.002, 0.004],
            [side * 0.0125, y + 0.0028, 0.004],
            [0.0, 0.0, 1.0],
            [0.016, 0.002],
            page,
        );
        for n in 0..4 {
            let z = -0.001 + 0.0032 * n as f32;
            b.beam(
                [side * 0.003, y + 0.0042, z],
                [side * 0.0105, y + 0.0046, z],
                0.0007,
                ink,
            );
        }
    }
    for (n, tone) in ["cloth_madder", "cloth_indigo", "cloth_moss"]
        .into_iter()
        .enumerate()
    {
        let tone = b.color(tone);
        b.block(
            [0.026, y + 0.0042 * n as f32, -0.004],
            0.12 * n as f32,
            [0.014, 0.0042, 0.018],
            tone,
            Some(tone),
        );
    }
    Drum::new([-0.026, y, -0.006], [0.0036, 0.003], 0.0055, 10).draw(b, ink, Some(ink));
    b.beam(
        [-0.026, y + 0.004, -0.006],
        [-0.0215, y + 0.018, -0.009],
        0.0012,
        page,
    );
}

pub(super) fn workbench(b: &mut Builder, make: &Make) {
    legs(b, make, [0.12, 0.046], TABLE - 0.005);
    top(b, make, [0.12, 0.046], TABLE - 0.005);
    let y = TABLE + 0.0006;
    let (iron, light, shaving) = (
        b.color("rock_dark"),
        b.color("rock_light"),
        b.color("pale_gold"),
    );
    // An anvil at one end, a board half planed at the other.
    b.soft(
        [-0.034, y, 0.0],
        0.0,
        [0.012, 0.005, 0.01],
        0.0008,
        iron,
        iron,
    );
    b.soft(
        [-0.034, y + 0.005, 0.0],
        0.0,
        [0.026, 0.006, 0.011],
        0.001,
        iron,
        light,
    );
    tube(
        b,
        &[
            ([-0.047, y + 0.0082, 0.0], 0.0036),
            ([-0.058, y + 0.0092, 0.0], 0.0008),
        ],
        7,
        iron,
    );
    b.block(
        [0.026, y, 0.006],
        0.1,
        [0.05, 0.003, 0.013],
        make.top,
        Some(shaving),
    );
    b.soft(
        [0.02, y + 0.003, 0.006],
        0.1,
        [0.015, 0.005, 0.007],
        0.001,
        make.leg,
        make.leg,
    );
    for n in 0..5 {
        let x = 0.036 + 0.004 * n as f32;
        ball(
            b,
            [x, y + 0.004, 0.004 + 0.002 * (n % 3) as f32],
            [0.0019; 3],
            0.0,
            [shaving; 3],
        );
    }
    for (n, x) in [-0.01, -0.002].into_iter().enumerate() {
        b.beam(
            [x, y + 0.001, -0.016],
            [x + 0.002, y + 0.001, 0.002],
            0.0018,
            make.leg,
        );
        b.block(
            [x, y, -0.017 + 0.001 * n as f32],
            0.0,
            [0.006, 0.003, 0.004],
            light,
            Some(light),
        );
    }
}

pub(super) fn board(b: &mut Builder, make: &Make) {
    let (slate, chalk) = (
        b.color(if make.look >= 4 {
            "window_glass_lo"
        } else {
            "deep_forest"
        }),
        b.color("bone"),
    );
    b.block(
        [0.0, 0.034, 0.0],
        0.0,
        [0.104, 0.062, 0.004],
        make.leg,
        Some(make.leg),
    );
    front(b, [-0.048, 0.048], [0.038, 0.092], 0.0026, slate);
    for (row, y) in [0.08, 0.068, 0.056].into_iter().enumerate() {
        let mut x = -0.042;
        for n in 0..6 {
            let wide = 0.005 + 0.0022 * ((n * 3 + row * 2) % 4) as f32;
            if x + wide < 0.036 {
                front(b, [x, x + wide], [y, y + 0.0028], 0.0034, chalk);
            }
            x += wide + 0.004;
        }
    }
    b.block(
        [0.0, 0.031, 0.004],
        0.0,
        [0.1, 0.0026, 0.007],
        make.top,
        Some(make.top),
    );
}
