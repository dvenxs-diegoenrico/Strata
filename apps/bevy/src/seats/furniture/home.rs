//! Beds, cradles, shelves, the chest and the rug: what a home keeps.
use crate::kit::buildings::{slab, Drum};
use crate::kit::shapes::{ball, tube};
use crate::scenery::Builder;

use super::{Make, BED};

/// Its head is at the far end (-z); whoever lies in it has their feet to the near one.
pub(super) fn bed(b: &mut Builder, make: &Make) {
    let (sheet, pillow, fold) = (
        b.color("cloth_undyed_light"),
        b.color("bone"),
        b.shade(make.cloth),
    );
    for z in [-0.052, 0.052] {
        let tall = if z < 0.0 { 0.042 } else { 0.027 };
        if make.look < 3 {
            for x in [-0.026, 0.026] {
                b.beam([x, 0.0, z], [x, tall + 0.004, z], 0.0062, make.leg);
            }
        }
        b.soft(
            [0.0, 0.006, z],
            0.0,
            [0.053, tall - 0.006, 0.004],
            0.0012,
            make.top,
            make.top,
        );
    }
    b.soft(
        [0.0, 0.006, 0.0],
        0.0,
        [0.052, 0.007, 0.104],
        0.001,
        make.leg,
        make.leg,
    );
    b.soft(
        [0.0, 0.013, 0.0],
        0.0,
        [0.048, BED - 0.013, 0.1],
        0.003,
        sheet,
        sheet,
    );
    b.soft(
        [0.0, BED - 0.001, -0.038],
        0.0,
        [0.034, 0.006, 0.02],
        0.0028,
        pillow,
        pillow,
    );
    // The blanket, turned down at the top and hanging at the sides.
    b.soft(
        [0.0, 0.0145, 0.018],
        0.0,
        [0.054, BED - 0.0125, 0.068],
        0.002,
        make.cloth,
        make.cloth,
    );
    b.soft(
        [0.0, BED + 0.0005, -0.013],
        0.0,
        [0.054, 0.0028, 0.009],
        0.001,
        fold,
        sheet,
    );
}

pub(super) fn cradle(b: &mut Builder, make: &Make, baby: bool) {
    // It rocks.
    let lean = 0.0035 * b.wave(0.0);
    for z in [-0.015, 0.015] {
        tube(
            b,
            &[
                ([-0.014, 0.004, z], 0.0018),
                ([0.0, 0.0016, z], 0.0018),
                ([0.014, 0.004, z], 0.0018),
            ],
            6,
            make.leg,
        );
    }
    let blanket = b.color("cloth_undyed_light");
    Drum::new([0.0, 0.003, 0.0], [0.01, 0.0145], 0.013, 16)
        .shift([lean, 0.0])
        .draw(b, make.top, Some(blanket));
    // The hood at its head.
    ball(
        b,
        [lean, 0.018, -0.009],
        [0.0125, 0.0105, 0.0062],
        0.0,
        [make.top, make.top, make.cloth],
    );
    if baby {
        let (skin, shade) = (b.color("skin_b_light"), b.color("skin_b"));
        ball(
            b,
            [lean, 0.0185, -0.001],
            [0.005, 0.0048, 0.0048],
            0.0,
            [shade, skin, skin],
        );
        ball(
            b,
            [lean, 0.0168, 0.0075],
            [0.0078, 0.0052, 0.0078],
            0.0,
            [make.cloth; 3],
        );
    }
}

pub(super) fn shelf(b: &mut Builder, make: &Make, jars: bool) {
    let (wide, deep, high) = (0.07, 0.016, 0.092);
    for x in [-wide / 2.0, wide / 2.0] {
        b.block(
            [x, 0.0, 0.0],
            0.0,
            [0.004, high, deep],
            make.leg,
            Some(make.leg),
        );
    }
    b.block(
        [0.0, 0.0, -deep / 2.0],
        0.0,
        [wide, high, 0.002],
        make.leg,
        Some(make.leg),
    );
    let tones = [
        "cloth_madder",
        "cloth_indigo",
        "cloth_ochre",
        "cloth_moss",
        "bone",
        "cloth_berry",
    ]
    .map(|name| b.color(name));
    let (lid, herb) = (b.color("cloth_undyed"), b.color("leaf_mid"));
    for (row, y) in [0.004, 0.034, 0.064].into_iter().enumerate() {
        b.block(
            [0.0, y - 0.003, 0.0],
            0.0,
            [wide, 0.003, deep],
            make.top,
            Some(make.top),
        );
        let mut x = -wide / 2.0 + 0.008;
        let mut n = row * 5;
        while x < wide / 2.0 - 0.006 {
            let tone = tones[(n * 7 + row) % tones.len()];
            let luck = (n * 13 % 7) as f32 / 7.0;
            if jars {
                let r = 0.0042 + 0.0014 * luck;
                let tall = 0.01 + 0.006 * luck;
                Drum::new([x, y, 0.0], [r * 0.9, r], tall, 12).draw(b, tone, Some(lid));
                if n % 3 == 0 {
                    ball(
                        b,
                        [x, y + tall + 0.003, 0.0],
                        [r, 0.0042, r],
                        0.0,
                        [herb; 3],
                    );
                }
                x += 0.0125;
            } else {
                let thick = 0.0036 + 0.0022 * luck;
                // One in a while leans, and here and there one is out.
                if n % 9 != 4 {
                    b.block(
                        [x, y, 0.001],
                        0.0,
                        [thick, 0.017 + 0.006 * luck, 0.011],
                        tone,
                        Some(lid),
                    );
                }
                x += thick + 0.0012;
            }
            n += 1;
        }
    }
    b.block(
        [0.0, high, 0.0],
        0.0,
        [wide + 0.008, 0.004, deep + 0.004],
        make.top,
        Some(make.top),
    );
}

pub(super) fn chest(b: &mut Builder, make: &Make, coins: u8) {
    let (iron, gold, bright, dark) = (
        make.metal,
        b.color("brass"),
        b.color("pale_gold"),
        b.color("soft_black"),
    );
    let (w, d, h) = (0.044, 0.026, 0.017);
    b.soft([0.0, 0.0, 0.0], 0.0, [w, h, d], 0.001, make.top, dark);
    for x in [-0.015, 0.015] {
        b.block(
            [x, 0.0, 0.0],
            0.0,
            [0.004, h + 0.0006, d + 0.0014],
            iron,
            Some(iron),
        );
    }
    // The lid stands open against the back.
    slab(
        b,
        [0.0, h, -d / 2.0],
        [0.0, h + 0.02, -d / 2.0 - 0.008],
        [1.0, 0.0, 0.0],
        [w, 0.004],
        make.top,
    );
    let count = [0, 5, 14, 30][usize::from(coins.min(3))];
    let heap = [0.0, 0.0006, 0.003, 0.0085][usize::from(coins.min(3))];
    for n in 0..count {
        let a = n as f32 * 2.4;
        let far = (n as f32 / count as f32).sqrt();
        let (x, z) = (a.cos() * far * w * 0.4, a.sin() * far * d * 0.38);
        let y = h + heap * (1.0 - far * far);
        Drum::new([x, y, z], [0.0034, 0.0034], 0.0013, 12)
            .shift([0.0005 * a.sin(), 0.0004 * a.cos()])
            .draw(b, gold, Some(bright));
    }
    if coins >= 3 {
        for (x, z) in [(0.028, 0.012), (0.031, 0.018), (0.024, 0.02)] {
            Drum::new([x, 0.0, z], [0.0034, 0.0034], 0.0013, 12).draw(b, gold, Some(bright));
        }
    }
}

pub(super) fn rug(b: &mut Builder, make: &Make) {
    let (edge, line) = (b.shade(make.cloth), b.color("pale_gold"));
    let turn = std::f32::consts::FRAC_PI_4 / 2.0;
    for (n, (r, tone)) in [
        (0.088, edge),
        (0.08, make.cloth),
        (0.056, line),
        (0.052, make.cloth),
        (0.024, edge),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 0.0006 + 0.0004 * n as f32;
        // Wider than it is deep.
        let ring: Vec<_> = (0..24)
            .map(|k| {
                let a = turn + k as f32 * std::f32::consts::TAU / 24.0;
                [r * 1.35 * a.cos(), y, r * 0.72 * a.sin()]
            })
            .collect();
        b.face(&ring, tone, [0.0, -1.0, 0.0]);
    }
}
