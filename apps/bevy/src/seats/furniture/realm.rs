//! What a ruler looks at to know the island: the map on its table, the shelves of what the town
//! knows and the mountain behind the houses.
use std::f32::consts::TAU;

use crate::kit::buildings::{slab, Drum};
use crate::kit::disasters::flame;
use crate::kit::shapes::ball;
use crate::scenery::Builder;

use super::{Make, TABLE};

/// A round table with the island on it, for those who rule its towns.
pub(super) fn map(b: &mut Builder, make: &Make) {
    let (sea, sand, green, hill, snow) = (
        b.color("water_mid"),
        b.color("sand_light"),
        b.color("grass_mid"),
        b.color("rock_mid"),
        b.color("bone"),
    );
    for k in 0..3 {
        let a = k as f32 * TAU / 3.0 + 0.5;
        let (s, c) = a.sin_cos();
        b.beam(
            [0.05 * c, 0.0032, 0.05 * s],
            [0.026 * c, TABLE - 0.004, 0.026 * s],
            0.0066,
            make.leg,
        );
    }
    Drum::new([0.0, TABLE - 0.005, 0.0], [0.07, 0.071], 0.005, 32).draw(
        b,
        make.top,
        Some(make.top),
    );
    Drum::new([0.0, TABLE, 0.0], [0.063, 0.063], 0.0006, 32).draw(b, sea, Some(sea));
    // Its coast is uneven, and in the middle is the mountain.
    let shore = |r: f32, y: f32| -> Vec<[f32; 3]> {
        (0..26)
            .map(|k| {
                let a = k as f32 * TAU / 26.0;
                let far = r * (1.0 + 0.13 * (a * 3.0 + 0.6).sin() + 0.07 * (a * 5.0).sin());
                [far * 1.15 * a.cos(), y, far * 0.86 * a.sin()]
            })
            .collect()
    };
    b.face(&shore(0.044, TABLE + 0.0012), sand, [0.0, -1.0, 0.0]);
    b.face(&shore(0.039, TABLE + 0.0018), green, [0.0, -1.0, 0.0]);
    for (x, z, r, high) in [
        (-0.004, -0.007, 0.012, 0.011),
        (0.009, -0.002, 0.0085, 0.007),
        (-0.017, 0.0, 0.007, 0.0045),
    ] {
        Drum::new([x, TABLE + 0.0018, z], [r, r * 0.3], high * 0.7, 9).draw(b, hill, None);
        Drum::new(
            [x, TABLE + 0.0018 + high * 0.7, z],
            [r * 0.3, 0.0006],
            high * 0.3,
            9,
        )
        .draw(b, snow, Some(snow));
    }
    // A house for each of the first towns.
    let (wall, roof) = (b.color("bone"), b.color("roof_light"));
    for (x, z) in [
        (-0.03, 0.013),
        (0.024, 0.016),
        (0.034, -0.01),
        (-0.026, -0.018),
        (0.002, 0.024),
    ] {
        b.block(
            [x, TABLE + 0.0018, z],
            0.0,
            [0.005, 0.0032, 0.004],
            wall,
            None,
        );
        slab(
            b,
            [x, TABLE + 0.0048, z - 0.003],
            [x, TABLE + 0.0075, z],
            [1.0, 0.0, 0.0],
            [0.006, 0.0008],
            roof,
        );
        slab(
            b,
            [x, TABLE + 0.0048, z + 0.003],
            [x, TABLE + 0.0075, z],
            [1.0, 0.0, 0.0],
            [0.006, 0.0008],
            roof,
        );
    }
}

/// A shelf for a field of what the town knows (the land, crafts, trade and letters, in
/// the order the simulation has them): so many of
/// its four boards are full.
pub(super) fn lore(b: &mut Builder, make: &Make, field: u8, full: u8) {
    let (wide, deep, high) = (0.062, 0.018, 0.112);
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
    b.block(
        [0.0, high, 0.0],
        0.0,
        [wide + 0.008, 0.004, deep + 0.004],
        make.top,
        Some(make.top),
    );
    let names: [&str; 3] = match field {
        0 => ["thatch_mid", "pale_gold", "terracotta"],
        1 => ["rock_dark", "rock_light", "brass"],
        2 => ["brass", "cloth_berry", "pale_gold"],
        _ => ["cloth_indigo", "cloth_madder", "bone"],
    };
    let tones = names.map(|name| b.color(name));
    for row in 0..4_u8 {
        let y = 0.005 + 0.027 * f32::from(row);
        b.block(
            [0.0, y - 0.003, 0.0],
            0.0,
            [wide, 0.003, deep],
            make.top,
            Some(make.top),
        );
        if row >= full {
            continue;
        }
        for n in 0..4 {
            let x = (n as f32 - 1.5) * 0.0138;
            let tone = tones[(n + usize::from(row)) % 3];
            let tall = 0.01 + 0.0035 * ((n * 3 + usize::from(row)) % 3) as f32;
            match field {
                // Sheaves tied in the middle.
                0 => {
                    Drum::new([x, y, 0.0], [0.0048, 0.0022], 0.008, 10).draw(b, tones[0], None);
                    Drum::new([x, y + 0.008, 0.0], [0.0022, 0.0055], 0.009, 10).draw(
                        b,
                        tones[0],
                        Some(tones[1]),
                    );
                }
                // Tools: a head on its handle.
                1 => {
                    b.beam([x, y, 0.0], [x, y + 0.015, 0.0], 0.0022, make.top);
                    b.soft(
                        [x, y + 0.0135, 0.0],
                        0.0,
                        [0.0105, 0.0055, 0.005],
                        0.0008,
                        tone,
                        tone,
                    );
                }
                // Weights, from the great one down.
                2 => {
                    let r = 0.0052 - 0.0007 * n as f32;
                    Drum::new([x, y, 0.0], [r, r * 0.8], tall * 0.8, 14).draw(
                        b,
                        tones[0],
                        Some(tones[2]),
                    );
                    ball(
                        b,
                        [x, y + tall * 0.8 + 0.0016, 0.0],
                        [0.0018; 3],
                        0.0,
                        [tones[0]; 3],
                    );
                }
                _ => {
                    for k in 0..3 {
                        let at = x + (k as f32 - 1.0) * 0.0042;
                        b.block(
                            [at, y, 0.001],
                            0.0,
                            [0.0036, tall + 0.006, 0.012],
                            tones[(n + k) % 3],
                            Some(tones[2]),
                        );
                    }
                }
            }
        }
    }
}

/// What was kept of what the town knew, in a heap on the ground: cut tallies and rolls before
/// there are books, then books. All of it is black at one end, and the last of it still burns.
pub(super) fn books(b: &mut Builder, make: &Make, count: u8) {
    let page = b.color("aged_paper");
    let (ash, coal) = (b.color("ash_mid"), b.color("soft_black"));
    let covers = [
        "cloth_madder",
        "cloth_indigo",
        "cloth_moss",
        "wood_mid",
        "cloth_berry",
    ]
    .map(|name| b.color(name));
    let count = usize::from(count.clamp(1, 24));
    let wide = 0.03 + 0.0016 * count as f32;
    // The bed of ash under it.
    for (n, size) in [1.25_f32, 0.85].into_iter().enumerate() {
        let r = wide * size;
        Drum::new([0.0, 0.0018 * n as f32, 0.0], [r, r * 0.86], 0.0022, 14).draw(
            b,
            if n == 0 { ash } else { coal },
            Some(if n == 0 { ash } else { coal }),
        );
    }
    for n in 0..count {
        let luck = crate::relief::scatter(n * 23 + 9) as usize;
        let turn = n as f32 * 2.4;
        // Wide below and narrow above, like anything thrown on a heap.
        let layer = n / 6;
        let far = (wide - 0.011 * layer as f32).max(0.004) * (0.45 + 0.4 * (n % 6) as f32 / 5.0);
        let at = [
            far * turn.sin(),
            0.003 + 0.0065 * layer as f32 + 0.0004 * (n % 3) as f32,
            far * turn.cos(),
        ];
        let yaw = (luck % 628) as f32 / 100.0;
        let (s, c) = yaw.sin_cos();
        let beside = |d: f32| [at[0] + d * c, at[1], at[2] + d * s];
        if make.look == 0 {
            // A roll of bark, or a stick with its notches.
            let long = 0.013;
            let mut from = beside(-long);
            let mut to = beside(long);
            from[1] += 0.003;
            to[1] += 0.003;
            let near = std::array::from_fn(|k| from[k] + (to[k] - from[k]) * 0.68);
            let thick = if luck.is_multiple_of(2) {
                0.0062
            } else {
                0.0036
            };
            b.beam(
                from,
                near,
                thick,
                if luck.is_multiple_of(2) {
                    page
                } else {
                    make.top
                },
            );
            b.beam(near, to, thick, coal);
            continue;
        }
        let cover = covers[luck / 7 % covers.len()];
        let size = [0.017, 0.0052, 0.022];
        b.soft(at, yaw, size, 0.0008, page, cover);
        b.soft(
            beside(0.0088),
            yaw,
            [0.0026, 0.006, 0.0226],
            0.0006,
            cover,
            cover,
        );
        // The burnt corner.
        b.soft(
            beside(-0.0066),
            yaw,
            [0.0062, 0.0058, 0.0228],
            0.0008,
            coal,
            coal,
        );
    }
    let top = 0.006 + 0.0065 * (count / 6) as f32;
    flame(b, [0.0, top, 0.0], 0.9, 0.1);
    flame(b, [wide * 0.5, 0.004, wide * 0.25], 0.55, 0.45);
    flame(b, [-wide * 0.55, 0.004, wide * 0.1], 0.45, 0.8);
}

/// Water up to the feet of the scene: the foam of its edge, the shallows and the deep, with a
/// few crests. It reaches from its place towards the eye.
pub(super) fn tide(b: &mut Builder) {
    const WIDE: f32 = 1.7;
    const DEEP: f32 = 0.72;
    let (foam, light, mid) = (
        b.color("water_foam"),
        b.color("water_shallow"),
        b.color("water_mid"),
    );
    for (color, back, high) in [
        (foam, 0.0, 0.0062),
        (light, 0.013, 0.0074),
        (mid, 0.05, 0.0086),
    ] {
        for n in 0..15 {
            let luck = (crate::relief::scatter(n * 13 + 3) % 100) as f32 / 100.0;
            let x = WIDE * ((n as f32 + 0.5) / 15.0 - 0.5);
            let round = [0.078, 0.03 + 0.012 * luck];
            Drum::new([x, 0.0, back + 0.04 - 0.012 * luck], round, high, 18).draw(
                b,
                color,
                Some(color),
            );
        }
        let long = DEEP - back - 0.035;
        let at = [0.0, 0.0, back + 0.035 + long / 2.0];
        b.block(at, 0.0, [WIDE, high, long], color, Some(color));
    }
    for n in 0..16 {
        let luck = crate::relief::scatter(n * 7 + 2) as usize;
        let x = WIDE * 0.9 * ((luck % 97) as f32 / 97.0 - 0.5);
        let z = 0.13 + (DEEP - 0.2) * (n as f32 / 16.0);
        let long = 0.05 + 0.05 * (luck / 97 % 10) as f32 / 10.0;
        let color = if n % 3 == 0 { foam } else { light };
        b.soft(
            [x, 0.0072, z],
            0.0,
            [long, 0.0026, 0.0042],
            0.001,
            color,
            color,
        );
    }
}

/// The mountain that watches the island from behind its houses: woods at its foot, grey ridges
/// and an open crater with the glow of its fire in the cracks of the lip.
pub(super) fn peak(b: &mut Builder) {
    const SIDES: usize = 44;
    /// How far each ring is from the middle and how high, from the foot up.
    const RINGS: [(f32, f32); 10] = [
        (1.0, 0.0),
        (0.82, 0.055),
        (0.67, 0.12),
        (0.54, 0.19),
        (0.42, 0.265),
        (0.32, 0.34),
        (0.235, 0.41),
        (0.17, 0.465),
        (0.13, 0.495),
        (0.11, 0.5),
    ];
    let tones = ["rock_dark", "rock_mid", "rock_light", "ash_mid"].map(|name| b.color(name));
    let green = b.color("grass_dark");
    let (hot, glow) = (b.color("lava_hot"), b.color("lava_dark"));
    let point = |ring: usize, k: usize| -> [f32; 3] {
        let k = k % SIDES;
        let (far, high) = RINGS[ring];
        let a = k as f32 * TAU / SIDES as f32;
        // The same ridges run all the way up, sharper in the middle of the slope.
        let ridge = (crate::relief::scatter(k * 13 + 3) % 100) as f32 / 100.0 - 0.5;
        let own = (crate::relief::scatter(k * 29 + ring * 71) % 100) as f32 / 100.0 - 0.5;
        let rough = if ring > 7 { 0.1 } else { 0.22 };
        let far = far * (1.0 + rough * ridge + 0.1 * own);
        [far * a.sin(), high * (1.0 + 0.05 * own), far * a.cos()]
    };
    for ring in 0..RINGS.len() - 1 {
        for k in 0..SIDES {
            let luck = crate::relief::scatter(k * 5 + ring * 17) as usize;
            // Cracks that glow under the lip.
            let crack = (ring > 6 && k % 7 == 2) || (ring > 7 && k % 7 == 3);
            // Each ridge has a side in the light and one in the shade, all the way up.
            let side =
                crate::relief::scatter((k + 1) * 13 + 3) > crate::relief::scatter(k * 13 + 3);
            let tone = match ring {
                _ if crack && ring > 7 => hot,
                _ if crack => glow,
                0 => green,
                1 if !luck.is_multiple_of(3) => green,
                8.. => tones[3],
                _ if side => tones[usize::from(luck.is_multiple_of(4))],
                _ => tones[1 + usize::from(luck.is_multiple_of(3))],
            };
            let (a, c) = (point(ring, k), point(ring, k + 1));
            let (d, e) = (point(ring + 1, k + 1), point(ring + 1, k));
            let inside = [0.0, a[1] - 0.4, 0.0];
            b.face(&[a, c, d], tone, inside);
            b.face(&[a, d, e], tone, inside);
        }
    }
    let lip = RINGS.len() - 1;
    let pool: Vec<_> = (0..SIDES)
        .map(|k| {
            let [x, y, z] = point(lip, k);
            [x * 0.9, y - 0.012, z * 0.9]
        })
        .collect();
    b.face(&pool, hot, [0.0, 0.0, 0.0]);
}
