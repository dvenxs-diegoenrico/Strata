//! The altar, the wedding arch, flowers, candles and toys.
use crate::kit::buildings::{card, cylinder, Drum};
use crate::kit::disasters::flame;
use crate::kit::shapes::{ball, tube};
use crate::scenery::Builder;

use super::Make;

pub(super) fn altar(b: &mut Builder, make: &Make) {
    let (stone, cloth, gold) = (b.color("rock_light"), b.color("bone"), b.color("brass"));
    b.soft(
        [0.0, 0.0, 0.0],
        0.0,
        [0.14, 0.006, 0.07],
        0.001,
        stone,
        stone,
    );
    b.soft(
        [0.0, 0.006, 0.0],
        0.0,
        [0.1, 0.036, 0.034],
        0.0015,
        stone,
        stone,
    );
    b.soft(
        [0.0, 0.042, 0.0],
        0.0,
        [0.108, 0.003, 0.038],
        0.001,
        cloth,
        cloth,
    );
    b.block(
        [0.0, 0.016, 0.0176],
        0.0,
        [0.03, 0.028, 0.0016],
        make.cloth,
        Some(make.cloth),
    );
    // The sun of the island's faith, on a stand between two lights.
    b.beam([0.0, 0.045, 0.0], [0.0, 0.066, 0.0], 0.003, gold);
    cylinder(
        b,
        [0.0, 0.076, -0.0015],
        [0.0, 0.076, 0.0015],
        0.0095,
        18,
        gold,
        Some(gold),
    );
    for k in 0..12 {
        let a = k as f32 * std::f32::consts::TAU / 12.0;
        let (s, c) = a.sin_cos();
        b.beam(
            [0.0105 * c, 0.076 + 0.0105 * s, 0.0],
            [0.0155 * c, 0.076 + 0.0155 * s, 0.0],
            0.0018,
            gold,
        );
    }
}

pub(super) fn vase(b: &mut Builder) {
    let (clay, stem) = (b.color("cloth_indigo_light"), b.color("leaf_mid"));
    Drum::new([0.0; 3], [0.0034, 0.0052], 0.007, 12).draw(b, clay, None);
    Drum::new([0.0, 0.007, 0.0], [0.0052, 0.0028], 0.005, 12).draw(b, clay, Some(clay));
    for (k, name) in [
        "cloth_madder_light",
        "pale_gold",
        "bone",
        "cloth_berry_light",
        "pale_gold",
    ]
    .into_iter()
    .enumerate()
    {
        let a = k as f32 * 1.256;
        let top = [
            0.008 * a.cos(),
            0.024 + 0.002 * (k % 3) as f32,
            0.008 * a.sin(),
        ];
        b.beam([0.0, 0.011, 0.0], top, 0.0012, stem);
        let tone = b.color(name);
        ball(b, top, [0.0034, 0.003, 0.0034], 0.0, [tone; 3]);
    }
}

pub(super) fn arch(b: &mut Builder, make: &Make) {
    let leaves = ["leaf_dark", "leaf_mid", "leaf_light"].map(|name| b.color(name));
    let flowers = [
        "bone",
        "cloth_madder_light",
        "pale_gold",
        "cloth_berry_light",
    ]
    .map(|name| b.color(name));
    let (half, foot) = (0.062, 0.085);
    let at = |t: f32| -> [f32; 3] {
        // Up one post, over the top and down the other.
        if t < 0.3 {
            [-half, foot * t / 0.3, 0.0]
        } else if t > 0.7 {
            [half, foot * (1.0 - t) / 0.3, 0.0]
        } else {
            let a = std::f32::consts::PI * (1.0 - (t - 0.3) / 0.4);
            [half * a.cos(), foot + half * 0.8 * a.sin(), 0.0]
        }
    };
    let path: Vec<_> = (0..=20).map(|n| (at(n as f32 / 20.0), 0.0032)).collect();
    tube(b, &path, 7, make.leg);
    for n in 0..46 {
        let p = at(0.08 + 0.84 * n as f32 / 45.0);
        let luck = (n * 7 % 11) as f32 / 11.0;
        let spot = [
            p[0] + (luck - 0.5) * 0.01,
            p[1] + 0.002,
            0.007 * (luck - 0.5),
        ];
        let size = 0.0062 + 0.003 * luck;
        ball(b, spot, [size; 3], 0.0, leaves);
        if n % 2 == 0 {
            let tone = flowers[n / 2 % flowers.len()];
            ball(
                b,
                [spot[0], spot[1] + 0.002, spot[2] + size],
                [0.0033; 3],
                0.0,
                [tone; 3],
            );
        }
    }
}

pub(super) fn toys(b: &mut Builder) {
    let (wood, dark, red, blue, gold) = (
        b.color("wood_light"),
        b.color("wood_dark"),
        b.color("cloth_madder"),
        b.color("cloth_indigo_light"),
        b.color("pale_gold"),
    );
    // A ball, three blocks and a little horse on wheels.
    ball(b, [-0.022, 0.006, 0.006], [0.006; 3], 0.0, [red, gold, red]);
    for (x, y, tone) in [(0.004, 0.0, blue), (0.0118, 0.0, red), (0.008, 0.007, gold)] {
        b.block([x, y, -0.008], 0.2, [0.007; 3], tone, Some(tone));
    }
    for x in [0.018, 0.032] {
        for z in [0.007, 0.013] {
            cylinder(
                b,
                [x, 0.0024, z - 0.001],
                [x, 0.0024, z + 0.001],
                0.0024,
                10,
                dark,
                Some(dark),
            );
        }
    }
    b.soft(
        [0.025, 0.003, 0.01],
        0.0,
        [0.02, 0.0022, 0.007],
        0.0006,
        red,
        red,
    );
    ball(
        b,
        [0.025, 0.0125, 0.01],
        [0.0074, 0.0042, 0.0034],
        0.0,
        [wood; 3],
    );
    for x in [0.0205, 0.0295] {
        b.beam([x, 0.005, 0.01], [x, 0.011, 0.01], 0.0022, wood);
    }
    tube(
        b,
        &[([0.03, 0.014, 0.01], 0.0025), ([0.034, 0.021, 0.01], 0.002)],
        6,
        wood,
    );
    ball(
        b,
        [0.036, 0.0215, 0.01],
        [0.0036, 0.0022, 0.002],
        0.0,
        [wood; 3],
    );
    card(
        b,
        &[
            [0.029, 0.016, 0.01],
            [0.0335, 0.0245, 0.01],
            [0.031, 0.0245, 0.01],
            [0.027, 0.017, 0.01],
        ],
        dark,
    );
}

pub(super) fn candle(b: &mut Builder, make: &Make) {
    let (wax, brass) = (b.color("bone"), b.color("brass"));
    if make.look >= 4 {
        // A lamp with its own light.
        let glow = b.color("pale_gold");
        Drum::new([0.0; 3], [0.005, 0.005], 0.0014, 14).draw(b, make.metal, Some(make.metal));
        b.beam([0.0, 0.001, 0.0], [0.0, 0.016, 0.0], 0.0016, make.metal);
        ball(b, [0.0, 0.019, 0.0], [0.0062; 3], 0.0, [glow; 3]);
        return;
    }
    Drum::new([0.0; 3], [0.0062, 0.0072], 0.0018, 14).draw(b, brass, Some(brass));
    Drum::new([0.0, 0.0018, 0.0], [0.0024, 0.0022], 0.011, 10).draw(b, wax, Some(wax));
    flame(b, [0.0, 0.0125, 0.0], 0.14, 0.0);
}
