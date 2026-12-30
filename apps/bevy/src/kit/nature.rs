//! Nature: trees, bushes, rocks, crops and water plants of the island's biomes (ART_BIBLE §08),
//! with the states the simulation gives them (a ripe field, a burnt tree, a felled stump, lava).
//! Trees stand 0.15 to 0.3 tall against a 0.075 person, like the trees of `scenery`.
use super::buildings::{card, Color, Drum};
use super::shapes::{ball, boughs, leafy, tube};
use super::tools::{self, U};
use super::{Builder, Frame, Model, Point};
use std::f32::consts::{FRAC_PI_2, TAU};

pub const MODELS: &[Model] = &[
    Model {
        id: "nature_pine",
        nombre: "Pino",
        build: pine,
    },
    Model {
        id: "nature_snow_pine",
        nombre: "Pino nevado",
        build: snow_pine,
    },
    Model {
        id: "nature_oak",
        nombre: "Roble",
        build: oak,
    },
    Model {
        id: "nature_oak_bare",
        nombre: "Roble en invierno",
        build: bare_oak,
    },
    Model {
        id: "nature_palm",
        nombre: "Palmera",
        build: palm,
    },
    Model {
        id: "nature_jungle_tree",
        nombre: "Árbol de la selva",
        build: jungle_tree,
    },
    Model {
        id: "nature_burnt_tree",
        nombre: "Árbol quemado",
        build: burnt_tree,
    },
    Model {
        id: "nature_stump",
        nombre: "Tocón talado",
        build: stump,
    },
    Model {
        id: "nature_bush",
        nombre: "Arbusto",
        build: bush,
    },
    Model {
        id: "nature_bush_bare",
        nombre: "Arbusto en invierno",
        build: bare_bush,
    },
    Model {
        id: "nature_scrub",
        nombre: "Matorral seco",
        build: scrub,
    },
    Model {
        id: "nature_cactus",
        nombre: "Cactus",
        build: cactus,
    },
    Model {
        id: "nature_reeds",
        nombre: "Juncos",
        build: reeds,
    },
    Model {
        id: "nature_flowers",
        nombre: "Flores",
        build: flowers,
    },
    Model {
        id: "nature_wheat",
        nombre: "Trigo maduro",
        build: wheat,
    },
    Model {
        id: "nature_vegetables",
        nombre: "Huerto",
        build: vegetables,
    },
    Model {
        id: "nature_outcrop",
        nombre: "Afloramiento rocoso",
        build: outcrop,
    },
    Model {
        id: "nature_boulders",
        nombre: "Peñascos",
        build: boulders,
    },
    Model {
        id: "nature_lava_rock",
        nombre: "Roca volcánica",
        build: lava_rock,
    },
    Model {
        id: "nature_gull",
        nombre: "Gaviota",
        build: gull,
    },
];

/// Four tiers of needles over a short trunk, each with a dark skirt underneath so the tiers read
/// as layers of boughs; `snow` caps each tier.
fn conifer(b: &mut Builder, snow: bool) {
    // A straight trunk that shows between the lowest boughs, on spreading roots.
    let bark = b.color("wood_dark");
    tube(
        b,
        &[
            ([0.0, 0.0, 0.0], 0.017),
            ([0.0, 0.018, 0.0], 0.011),
            ([0.0, 0.19, 0.0], 0.004),
        ],
        6,
        bark,
    );
    for k in 0..4 {
        let a = 0.5 + k as f32 * FRAC_PI_2;
        tube(
            b,
            &[
                ([0.006 * a.cos(), 0.014, 0.006 * a.sin()], 0.006),
                ([0.026 * a.cos(), 0.0, 0.026 * a.sin()], 0.003),
            ],
            4,
            bark,
        );
    }
    // Five tiers of drooping boughs, darker and wider below, lighter and tighter at the top.
    let tiers = [
        (0.042, 0.09, 0.07, "leaf_dark"),
        (0.076, 0.078, 0.066, "leaf_dark"),
        (0.108, 0.064, 0.062, "leaf_mid"),
        (0.139, 0.05, 0.057, "leaf_mid"),
        (0.168, 0.034, 0.058, "leaf_light"),
    ];
    let white = b.color("bone");
    let frost = b.color("plaster_shadow");
    for (k, &(y, r, h, name)) in tiers.iter().enumerate() {
        let turn = k as f32 * 0.52;
        let color = b.color(if snow { "leaf_dark" } else { name });
        let tones = [b.shade(color), color, b.tint(color)];
        boughs(b, [0.0, y, 0.0], r, h, 7, turn, tones);
        if snow {
            // Snow lies on the upper part of every tier and slides off its tips.
            let t = 0.36;
            boughs(
                b,
                [0.0, y + h * t, 0.0],
                r * (1.0 - t) + 0.005,
                h * (1.0 - t) + 0.002,
                7,
                turn,
                [frost, white, white],
            );
        }
    }
}

fn pine(b: &mut Builder) {
    conifer(b, false);
}

fn snow_pine(b: &mut Builder) {
    conifer(b, true);
}

/// What a plant is in a winter: one that drops its leaves shows its branches, on the island, on
/// the stage and on the table of the lab alike.
pub fn wintered(id: &'static str) -> &'static str {
    match id {
        "nature_oak" => "nature_oak_bare",
        "nature_bush" => "nature_bush_bare",
        _ => id,
    }
}

/// The trunk and the roots of the oak, the same all year.
fn oak_foot(b: &mut Builder, bark: Color) {
    // A thick trunk that leans a little, on roots that grip the ground.
    tube(
        b,
        &[
            ([0.0, 0.0, 0.0], 0.031),
            ([0.001, 0.022, 0.0], 0.021),
            ([0.005, 0.07, 0.0], 0.0175),
            ([0.0, 0.118, 0.0], 0.015),
        ],
        7,
        bark,
    );
    for k in 0..5 {
        let a = 0.3 + k as f32 * TAU / 5.0;
        tube(
            b,
            &[
                ([0.014 * a.cos(), 0.02, 0.014 * a.sin()], 0.0105),
                ([0.05 * a.cos(), 0.0, 0.05 * a.sin()], 0.004),
            ],
            5,
            bark,
        );
    }
}

/// The oak in winter: limbs that fork twice into a crown as wide and as tall as the one it had,
/// a few leaves it never dropped and last year's nest.
fn bare_oak(b: &mut Builder) {
    let (bark, twig, dead, nest) = (
        b.color("wood_dark"),
        b.color("wood_mid"),
        b.color("cloth_ochre_dark"),
        b.color("thatch_dark"),
    );
    oak_foot(b, bark);
    // Limbs go round the trunk by the golden angle, the low ones wide and the high ones steep.
    const LIMBS: usize = 7;
    for n in 0..LIMBS {
        let up = n as f32 / (LIMBS - 1) as f32;
        let a = 0.5 + n as f32 * 2.4;
        let foot = [0.003, 0.076 + 0.036 * up, 0.0];
        let (out, high) = (0.088 - 0.066 * up, 0.128 + 0.066 * up);
        let fork = [
            foot[0] + out * 0.52 * a.cos(),
            foot[1] + (high - foot[1]) * 0.62,
            out * 0.52 * a.sin(),
        ];
        tube(b, &[(foot, 0.0095), (fork, 0.0062)], 5, bark);
        for (k, side) in [-0.62_f32, 0.05, 0.68].into_iter().enumerate() {
            let turn = a + side;
            let far = out * (1.0 - 0.12 * side.abs()) + 0.012;
            let tip = [
                far * turn.cos(),
                high + [0.012, 0.03, 0.004][k],
                far * turn.sin(),
            ];
            tube(b, &[(fork, 0.0052), (tip, 0.0026)], 4, bark);
            // Twigs reach up and out from the end of each branch.
            for bend in [-0.5_f32, 0.45] {
                let end = [
                    tip[0] + 0.03 * (turn + bend).cos(),
                    tip[1] + 0.014 - 0.008 * bend,
                    tip[2] + 0.03 * (turn + bend).sin(),
                ];
                b.beam(tip, end, 0.0034, twig);
            }
            if (n + k) % 4 == 1 {
                let tones = greens(b, dead);
                leafy(b, tip, [0.011, 0.008, 0.011], turn, tones);
            }
        }
    }
    let hold = [0.026, 0.142, 0.018];
    ball(b, hold, [0.014, 0.008, 0.014], 0.3, [nest; 3]);
}

/// A broadleaf tree: a stout trunk with two limbs and a canopy of four rounded crowns.
fn oak(b: &mut Builder) {
    let (bark, mid, light, dark) = (
        b.color("wood_dark"),
        b.color("leaf_mid"),
        b.color("leaf_light"),
        b.color("leaf_dark"),
    );
    oak_foot(b, bark);
    // Three limbs hold the crown.
    for (x, y, z) in [
        (-0.062, 0.128, 0.026),
        (0.066, 0.138, -0.018),
        (0.016, 0.125, 0.062),
    ] {
        tube(
            b,
            &[([0.003, 0.078, 0.0], 0.0105), ([x, y, z], 0.006)],
            5,
            bark,
        );
    }
    // The crown is many clumps, not one: a dark heart, a ring of leaves around it at uneven
    // heights, and the lightest ones on top where the sun reaches.
    let (deep, leaves, sunlit) = (greens(b, dark), greens(b, mid), greens(b, light));
    leafy(b, [0.0, 0.14, 0.0], [0.092, 0.058, 0.088], 0.3, deep);
    for (n, (at, r)) in [
        ([-0.07, 0.132, 0.03], [0.056, 0.045, 0.055]),
        ([0.074, 0.142, -0.02], [0.058, 0.048, 0.055]),
        ([0.02, 0.127, 0.072], [0.05, 0.04, 0.046]),
        ([-0.022, 0.142, -0.07], [0.05, 0.042, 0.048]),
    ]
    .into_iter()
    .enumerate()
    {
        leafy(b, at, r, n as f32 * 0.9, leaves);
    }
    for (n, (at, r)) in [
        ([0.002, 0.187, 0.01], [0.06, 0.038, 0.056]),
        ([-0.046, 0.174, -0.022], [0.04, 0.03, 0.04]),
        ([0.052, 0.18, 0.03], [0.038, 0.028, 0.036]),
    ]
    .into_iter()
    .enumerate()
    {
        leafy(b, at, r, 0.5 + n as f32 * 1.3, sunlit);
    }
}

/// A coconut palm on the coast: a curved ringed trunk, drooping fronds and nuts.
fn palm(b: &mut Builder) {
    let (light, mid, nut) = (
        b.color("wood_light"),
        b.color("wood_mid"),
        b.color("wood_dark"),
    );
    let spine = [
        (0.0, 0.0),
        (0.004, 0.045),
        (0.012, 0.09),
        (0.026, 0.13),
        (0.044, 0.165),
        (0.062, 0.19),
    ];
    for (k, pair) in spine.windows(2).enumerate() {
        let thick = 0.019 - k as f32 * 0.0015;
        let color = if k % 2 == 0 { light } else { mid };
        b.beam(
            [pair[0].0, pair[0].1, 0.0],
            [pair[1].0, pair[1].1, 0.0],
            thick,
            color,
        );
    }
    let crown = [0.062, 0.19, 0.0];
    let leaves = [b.color("leaf_light"), b.color("grass_light")];
    for k in 0..7 {
        let a = 0.25 + k as f32 * TAU / 7.0;
        let (dx, dz) = (a.cos(), a.sin());
        let at = |out: f32, up: f32, side: f32| -> Point {
            [
                crown[0] + dx * out - dz * side,
                crown[1] + up,
                crown[2] + dz * out + dx * side,
            ]
        };
        let color = leaves[k % 2];
        card(
            b,
            &[
                at(0.0, 0.0, -0.004),
                at(0.0, 0.0, 0.004),
                at(0.055, 0.022, 0.02),
                at(0.055, 0.022, -0.02),
            ],
            color,
        );
        card(
            b,
            &[
                at(0.055, 0.022, -0.02),
                at(0.055, 0.022, 0.02),
                at(0.115, -0.03, 0.0),
            ],
            color,
        );
    }
    for (x, z) in [(-0.007, 0.006), (0.006, 0.007), (0.0, -0.008)] {
        ball(
            b,
            [crown[0] + x, crown[1] - 0.012, crown[2] + z],
            [0.0066, 0.0072, 0.0066],
            0.0,
            [nut; 3],
        );
    }
    // Two old fronds hang dry against the trunk, and the boot of each shed one rings it.
    let dry = b.color("thatch_mid");
    for a in [2.2_f32, 4.4] {
        let (dx, dz) = (a.cos(), a.sin());
        card(
            b,
            &[
                [
                    crown[0] - dz * 0.004,
                    crown[1] - 0.006,
                    crown[2] + dx * 0.004,
                ],
                [
                    crown[0] + dz * 0.004,
                    crown[1] - 0.006,
                    crown[2] - dx * 0.004,
                ],
                [
                    crown[0] + dx * 0.03 + dz * 0.012,
                    crown[1] - 0.05,
                    crown[2] + dz * 0.03 - dx * 0.012,
                ],
                [
                    crown[0] + dx * 0.03 - dz * 0.012,
                    crown[1] - 0.05,
                    crown[2] + dz * 0.03 + dx * 0.012,
                ],
            ],
            dry,
        );
    }
    for (x, y) in [(0.002, 0.03), (0.008, 0.07), (0.019, 0.11), (0.034, 0.148)] {
        b.prism([x, y, 0.0], 0.0112, 0.003, 6, nut, nut, y * 30.0);
    }
}

/// A jungle giant: buttress roots, a tall bare trunk that forks into flat pads of leaves above
/// the rest of the forest, hanging vines and ferns at its foot.
fn jungle_tree(b: &mut Builder) {
    let (bark, dark, mid, light, fern) = (
        b.color("wood_light"),
        b.color("leaf_dark"),
        b.color("leaf_mid"),
        b.color("leaf_light"),
        b.color("grass_dark"),
    );
    b.beam([0.0; 3], [0.0, 0.24, 0.0], 0.03, bark);
    for k in 0..5 {
        let a = 0.4 + k as f32 * TAU / 5.0;
        b.beam(
            [0.05 * a.cos(), 0.0, 0.05 * a.sin()],
            [0.008 * a.cos(), 0.055, 0.008 * a.sin()],
            0.012,
            bark,
        );
    }
    let pads = [
        ([-0.065, 0.24, 0.015], 0.1, mid, 0.0),
        ([0.07, 0.255, -0.01], 0.095, dark, 0.5),
        ([0.0, 0.28, -0.005], 0.08, light, 0.2),
    ];
    for &(at, r, color, twist) in &pads {
        b.beam(
            [0.0, 0.2, 0.0],
            [at[0] * 0.8, at[1] + 0.01, at[2]],
            0.014,
            bark,
        );
        let tones = greens(b, color);
        leafy(
            b,
            [at[0], at[1] + 0.024, at[2]],
            [r, 0.03, r * 0.9],
            twist,
            tones,
        );
        leafy(
            b,
            [at[0] + r * 0.2, at[1] + 0.05, at[2] - r * 0.15],
            [r * 0.55, 0.02, r * 0.5],
            twist + 0.8,
            [tones[1], tones[2], tones[2]],
        );
        for k in 0..2 {
            let a = twist + 1.0 + k as f32 * 2.6;
            let (x, z) = (at[0] + r * 0.7 * a.cos(), at[2] + r * 0.7 * a.sin());
            let drop = 0.06 + 0.03 * k as f32;
            b.beam([x, at[1] + 0.01, z], [x, at[1] - drop, z], 0.005, light);
        }
    }
    let low = greens(b, mid);
    leafy(b, [0.055, 0.147, 0.03], [0.04, 0.02, 0.036], 0.3, low);
    b.beam([0.0, 0.11, 0.0], [0.05, 0.14, 0.028], 0.01, bark);
    // Ferns at its foot: fronds that arch out from a middle and droop at the tips.
    let frond = b.tint(fern);
    for (x, z) in [(-0.05, 0.05), (0.06, 0.06), (0.0, -0.065)] {
        for k in 0..6 {
            let a = x * 20.0 + k as f32 * TAU / 6.0;
            let (dx, dz) = (a.cos(), a.sin());
            let color = if k % 2 == 0 { fern } else { frond };
            card(
                b,
                &[
                    [x - dz * 0.004, 0.002, z + dx * 0.004],
                    [x + dz * 0.004, 0.002, z - dx * 0.004],
                    [
                        x + dx * 0.02 + dz * 0.008,
                        0.026,
                        z + dz * 0.02 - dx * 0.008,
                    ],
                    [
                        x + dx * 0.02 - dz * 0.008,
                        0.026,
                        z + dz * 0.02 + dx * 0.008,
                    ],
                ],
                color,
            );
            card(
                b,
                &[
                    [
                        x + dx * 0.02 - dz * 0.008,
                        0.026,
                        z + dz * 0.02 + dx * 0.008,
                    ],
                    [
                        x + dx * 0.02 + dz * 0.008,
                        0.026,
                        z + dz * 0.02 - dx * 0.008,
                    ],
                    [x + dx * 0.04, 0.012, z + dz * 0.04],
                ],
                color,
            );
        }
    }
}

/// A tree killed by fire: a charred trunk and bare limbs over ash, a last ember glowing.
fn burnt_tree(b: &mut Builder) {
    let (char_, ash, ember) = (b.color("ash_dark"), b.color("ash_mid"), b.color("lava_hot"));
    b.prism([0.0; 3], 0.065, 0.004, 7, ash, ash, 0.2);
    Drum::new([0.0; 3], [0.02, 0.011], 0.17, 6)
        .shift([0.006, 0.0])
        .draw(b, char_, Some(ash));
    for (from, to) in [
        ([0.002, 0.1, 0.0], [0.05, 0.15, 0.01]),
        ([0.003, 0.12, 0.0], [-0.045, 0.175, -0.01]),
        ([0.03, 0.128, 0.006], [0.06, 0.19, 0.02]),
        ([0.005, 0.15, 0.0], [-0.012, 0.2, 0.02]),
        ([0.0, 0.07, 0.0], [-0.035, 0.1, 0.02]),
    ] {
        b.beam(from, to, 0.008, char_);
    }
    b.beam([0.02, 0.008, 0.04], [0.09, 0.006, 0.005], 0.01, char_);
    b.block(
        [0.03, 0.004, 0.028],
        0.4,
        [0.009, 0.005, 0.009],
        ember,
        Some(ember),
    );
    b.block(
        [-0.03, 0.004, 0.02],
        1.0,
        [0.007, 0.004, 0.007],
        ember,
        Some(ember),
    );
}

/// A felled tree's stump, its top cut on a slant, roots and chips around it and the axe laid
/// beside it.
fn stump(b: &mut Builder) {
    let (bark, cut, chip) = (
        b.color("wood_mid"),
        b.color("wood_light"),
        b.color("pale_gold"),
    );
    let (r, h, slope, sides) = (0.035, 0.036, 0.25, 9);
    let ring = |y: Option<f32>| -> Vec<Point> {
        (0..sides)
            .map(|k| {
                let a = k as f32 * TAU / sides as f32;
                let (x, z) = (r * a.cos(), r * a.sin());
                [x, y.unwrap_or(h + slope * x), z]
            })
            .collect()
    };
    let (low, high) = (ring(Some(0.0)), ring(None));
    let inside = [0.0, h / 2.0, 0.0];
    for k in 0..sides {
        let n = (k + 1) % sides;
        b.face(&[low[k], low[n], high[n], high[k]], bark, inside);
    }
    b.face(&high, cut, inside);
    for k in 0..4 {
        let a = 0.6 + k as f32 * FRAC_PI_2;
        b.beam(
            [0.055 * a.cos(), 0.002, 0.055 * a.sin()],
            [0.02 * a.cos(), 0.024, 0.02 * a.sin()],
            0.012,
            bark,
        );
    }
    for (x, z, yaw) in [(0.05, 0.03, 0.3), (-0.04, 0.045, 1.2), (0.02, 0.06, 2.0)] {
        b.block([x, 0.0, z], yaw, [0.012, 0.004, 0.006], chip, Some(chip));
    }
    tools::axe(b, &Frame::at([-0.05, 0.002, -0.02], U, FRAC_PI_2, 0.5));
    // The years of the tree show on the cut; mushrooms have found its shady side and a shoot
    // is trying again.
    let (ring_dark, cap, stalk, shoot) = (
        b.color("wood_mid"),
        b.color("terracotta"),
        b.color("bone"),
        b.color("leaf_light"),
    );
    for (n, radius) in [0.026_f32, 0.017, 0.008].into_iter().enumerate() {
        let points: Vec<Point> = (0..sides)
            .map(|k| {
                let a = k as f32 * TAU / sides as f32;
                let (x, z) = (radius * a.cos(), radius * a.sin());
                [x, h + slope * x + 0.0006 + n as f32 * 0.0004, z]
            })
            .collect();
        let color = if n % 2 == 0 { ring_dark } else { cut };
        b.face(&points, color, inside);
    }
    for (x, z, size) in [
        (-0.034, 0.02, 0.006),
        (-0.04, 0.008, 0.0045),
        (-0.03, 0.03, 0.0038),
    ] {
        b.beam([x, 0.0, z], [x, size * 1.3, z], size * 0.45, stalk);
        b.cone([x, size * 1.2, z], size, size * 0.7, 6, cap, 0.2);
    }
    b.beam([0.024, 0.0, -0.03], [0.026, 0.03, -0.032], 0.0024, shoot);
    for (dx, dy) in [(0.008, 0.022), (-0.007, 0.028)] {
        card(
            b,
            &[
                [0.0255, dy, -0.0318],
                [0.0255 + dx, dy + 0.006, -0.03],
                [0.0255 + dx * 0.6, dy + 0.001, -0.035],
            ],
            shoot,
        );
    }
}

/// A round bush of three crowns with berries.
fn bush(b: &mut Builder) {
    let (mid, light, dark, berry, twig) = (
        b.color("leaf_mid"),
        b.color("leaf_light"),
        b.color("leaf_dark"),
        b.color("berry"),
        b.color("wood_dark"),
    );
    // Stems show at the foot; over them the bush is a heap of clumps, darkest inside.
    for k in 0..4 {
        let a = 0.4 + k as f32 * FRAC_PI_2;
        b.beam(
            [0.012 * a.cos(), 0.0, 0.012 * a.sin()],
            [0.03 * a.cos(), 0.022, 0.03 * a.sin()],
            0.005,
            twig,
        );
    }
    let (deep, leaves, sunlit) = (greens(b, dark), greens(b, mid), greens(b, light));
    leafy(b, [0.0, 0.032, 0.0], [0.05, 0.03, 0.045], 0.0, deep);
    leafy(b, [-0.04, 0.026, 0.018], [0.033, 0.024, 0.03], 0.4, leaves);
    leafy(b, [0.042, 0.03, -0.006], [0.036, 0.027, 0.033], 0.8, leaves);
    leafy(b, [0.006, 0.03, 0.036], [0.03, 0.022, 0.026], 1.3, leaves);
    leafy(b, [0.004, 0.054, 0.004], [0.032, 0.018, 0.029], 0.2, sunlit);
    leafy(b, [-0.03, 0.045, -0.012], [0.02, 0.013, 0.019], 1.0, sunlit);
    // Berries in clusters where the light gets in.
    for (x, y, z) in [
        (0.03, 0.05, 0.02),
        (0.036, 0.044, 0.026),
        (-0.022, 0.044, 0.036),
        (-0.016, 0.04, 0.042),
        (0.05, 0.036, 0.02),
        (-0.05, 0.036, 0.034),
    ] {
        ball(b, [x, y, z], [0.0042, 0.0042, 0.0042], 0.0, [berry; 3]);
    }
}

/// The bush in winter: a fan of twigs that still holds its berries.
fn bare_bush(b: &mut Builder) {
    let (twig, tip, berry) = (b.color("wood_dark"), b.color("wood_mid"), b.color("berry"));
    for n in 0..11 {
        let a = n as f32 * 2.4;
        let out = 0.022 + 0.042 * ((n * 5 % 11) as f32 / 10.0);
        let high = 0.07 - out * 0.5;
        let half = [out * 0.45 * a.cos(), high * 0.6, out * 0.45 * a.sin()];
        b.beam([0.2 * half[0], 0.0, 0.2 * half[2]], half, 0.0052, twig);
        for side in [-0.5_f32, 0.4] {
            let end = [
                out * (a + side).cos(),
                high + 0.008 * side,
                out * (a + side).sin(),
            ];
            b.beam(half, end, 0.0034, tip);
            if n % 2 == 0 && side > 0.0 {
                ball(b, end, [0.0044, 0.0044, 0.0044], 0.0, [berry; 3]);
            }
        }
    }
}

/// A blade of grass or a reed's leaf: from its root it rises, arches over toward `a` and comes
/// to a point `out` away and at most `tall` up. It starts from a point as well, so the blades of
/// one root are a single part, and a tussock far away is drawn as one thing.
fn blade(b: &mut Builder, root: Point, a: f32, out: f32, tall: f32, wide: f32, color: Color) {
    let (s, c) = a.sin_cos();
    let at = |along: f32, up: f32, side: f32| -> Point {
        [
            root[0] + c * along - s * side,
            root[1] + up,
            root[2] + s * along + c * side,
        ]
    };
    // Folded along the middle, like a leaf of grass: two edges and the keel under them.
    let (along, up) = (out * 0.38, tall * 0.68);
    let ring = [
        at(along, up, -wide * 0.5),
        at(along, up, wide * 0.5),
        at(along + wide * 0.3, up - wide * 0.1, 0.0),
    ];
    // What reaches far comes down again at its tip.
    let droop = if out > tall * 0.5 { 0.82 } else { 1.0 };
    let tip = at(out, tall * droop, 0.0);
    let heart = at(along + wide * 0.1, up, 0.0);
    for k in 0..3 {
        let (p, q) = (ring[k], ring[(k + 1) % 3]);
        for end in [root, tip] {
            let inside = [0, 1, 2].map(|n| 0.7 * heart[n] + 0.3 * end[n]);
            b.face(&[p, q, end], color, inside);
        }
    }
}

/// Dry scrub of the arid land: tufts of grey-green and straw-colored leaves, bare twigs
/// poking out.
fn scrub(b: &mut Builder) {
    let (sand, straw, pale, sage, twig) = (
        b.color("sand_dark"),
        b.color("thatch_mid"),
        b.color("pale_gold"),
        b.color("grass_light"),
        b.color("wood_mid"),
    );
    // Three tussocks of dry grass, each a fan of blades that arch over and out from one root.
    for (n, (x, z, size, inner)) in [
        (-0.004, -0.012, 1.0, sage),
        (-0.036, 0.016, 0.66, straw),
        (0.034, 0.018, 0.74, sage),
    ]
    .into_iter()
    .enumerate()
    {
        b.crown([x, 0.0, z], 0.017 * size, 0.012 * size, sand, n as f32);
        for k in 0..15 {
            // The golden angle, so that no two blades of a tussock lie along the same line.
            let a = n as f32 + k as f32 * 2.4;
            let out = (0.014 + 0.0024 * k as f32) * size;
            let tall = (0.074 - 0.0034 * k as f32) * size;
            let color = [inner, straw, pale][k % 3];
            blade(b, [x, 0.0, z], a, out, tall, 0.0075 * size, color);
        }
    }
    // The wiry stems of last year's bush stand out of it, forked, with a dry seed head or two.
    for (a, tall) in [(0.7_f32, 0.082), (2.9, 0.07), (4.7, 0.076)] {
        let (s, c) = a.sin_cos();
        let fork = [0.016 * c, tall * 0.62, 0.016 * s - 0.01];
        b.beam([0.004 * c, 0.0, 0.004 * s - 0.01], fork, 0.0034, twig);
        for (turn, reach) in [(0.5_f32, 1.0), (-0.6, 0.8)] {
            let (s, c) = (a + turn).sin_cos();
            let tip = [
                fork[0] + 0.017 * reach * c,
                tall * (0.8 + 0.2 * reach),
                fork[2] + 0.017 * reach * s,
            ];
            b.beam(fork, tip, 0.0026, twig);
            b.crown([tip[0], tip[1] - 0.002, tip[2]], 0.0045, 0.007, pale, a);
        }
    }
}

/// A column cactus with two arms, on a patch of sand.
fn cactus(b: &mut Builder) {
    let (sand, green, top, bloom) = (
        b.color("sand_mid"),
        b.color("grass_mid"),
        b.color("grass_light"),
        b.color("berry"),
    );
    b.prism([0.0; 3], 0.06, 0.004, 7, sand, sand, 0.0);
    let column = |b: &mut Builder, at: Point, r: f32, h: f32| {
        b.prism(at, r, h, 8, green, top, 0.0);
        b.cone([at[0], at[1] + h, at[2]], r, r * 0.8, 8, top, 0.0);
    };
    column(b, [0.0; 3], 0.017, 0.13);
    b.beam([0.0, 0.06, 0.0], [-0.04, 0.06, 0.0], 0.02, green);
    column(b, [-0.04, 0.05, 0.0], 0.012, 0.05);
    b.beam([0.0, 0.085, 0.0], [0.034, 0.085, 0.0], 0.018, green);
    column(b, [0.034, 0.076, 0.0], 0.011, 0.035);
    b.crown([0.0, 0.14, 0.0], 0.01, 0.01, bloom, 0.0);
}

/// Reeds and bulrushes growing in a marsh pool.
fn reeds(b: &mut Builder) {
    let (pool, shine, stalk, green, pale, head) = (
        b.color("water_shallow"),
        b.color("water_foam"),
        b.color("grass_light"),
        b.color("grass_mid"),
        b.color("thatch_mid"),
        b.color("wood_mid"),
    );
    b.prism([0.0; 3], 0.06, 0.003, 12, pool, pool, 0.0);
    // Long leaves that rise together and bow over, the outer ones the most.
    for (n, (x, z)) in [(-0.016, 0.004), (0.017, -0.008), (0.004, 0.022)]
        .into_iter()
        .enumerate()
    {
        for k in 0..8 {
            let a = 0.8 * n as f32 + k as f32 * 2.4;
            let out = 0.008 + 0.0046 * k as f32;
            let tall = 0.112 - 0.0062 * k as f32 - 0.01 * n as f32;
            let color = [green, stalk, pale][(k + n) % 3];
            blade(b, [x, 0.002, z], a, out, tall, 0.0085, color);
        }
        // A ring on the water where each clump comes out of it.
        b.prism([x, 0.003, z], 0.011, 0.0006, 8, shine, shine, 0.0);
    }
    // Bulrushes: a stiff stem, the brown velvet head and the bare spike over it.
    for (x, z, h, lean) in [
        (-0.018, 0.012, 0.122, -0.012),
        (-0.004, -0.012, 0.142, 0.002),
        (0.014, 0.008, 0.13, 0.008),
        (0.026, -0.014, 0.108, 0.016),
    ] {
        let at = |t: f32| -> Point { [x + lean * t, h * t, z + lean * 0.4 * t] };
        b.beam(at(0.0), at(0.78), 0.0034, stalk);
        tube(
            b,
            &[
                (at(0.72), 0.003),
                (at(0.75), 0.0056),
                (at(0.88), 0.0056),
                (at(0.91), 0.003),
            ],
            5,
            head,
        );
        b.beam(at(0.9), at(1.0), 0.0022, pale);
    }
}

/// A patch of wildflowers in a grass tuft.
fn flowers(b: &mut Builder) {
    let (grass, tuft, stem, heart) = (
        b.color("grass_mid"),
        b.color("grass_light"),
        b.color("grass_dark"),
        b.color("pale_gold"),
    );
    let petals: [Color; 5] = [
        b.color("cloth_berry"),
        b.color("cloth_ochre"),
        b.color("bone"),
        b.color("terracotta"),
        b.color("muted_blue"),
    ];
    // A low cushion of grass, blades round its edge, and flowers that lean out to the light.
    b.crown([0.0; 3], 0.05, 0.012, grass, 0.0);
    for k in 0..14 {
        let a = k as f32 * TAU / 14.0;
        let root = [0.038 * a.cos(), 0.003, 0.038 * a.sin()];
        let color = if k % 2 == 0 { tuft } else { grass };
        blade(
            b,
            root,
            a,
            0.014,
            0.022 + 0.004 * (k % 3) as f32,
            0.006,
            color,
        );
    }
    for k in 0..9 {
        let a = k as f32 * 2.4;
        let reach = 0.008 + 0.0042 * k as f32;
        let (s, c) = a.sin_cos();
        let h = 0.056 - 0.0022 * k as f32 + 0.006 * (k % 2) as f32;
        let top = [(reach + 0.007) * c, h, (reach + 0.007) * s];
        b.beam([reach * c, 0.004, reach * s], top, 0.0026, stem);
        // Five petals round a gold heart, open to the sky.
        for n in 0..5 {
            let (ps, pc) = (n as f32 * TAU / 5.0 + a).sin_cos();
            b.prism(
                [top[0] + 0.0052 * pc, h, top[2] + 0.0052 * ps],
                0.0042,
                0.0014,
                5,
                petals[k % petals.len()],
                petals[k % petals.len()],
                a,
            );
        }
        b.prism(top, 0.003, 0.003, 5, heart, heart, 0.0);
    }
}

/// A field of ripe wheat: golden rows over furrows of soil.
fn wheat(b: &mut Builder) {
    let (soil, furrow, straw, ear) = (
        b.color("soil_mid"),
        b.color("soil_dark"),
        b.color("thatch_dark"),
        b.color("pale_gold"),
    );
    b.block([0.0; 3], 0.0, [0.28, 0.012, 0.28], soil, Some(furrow));
    let top = 0.012 + 0.035;
    for row in 0..5 {
        let x = -0.11 + row as f32 * 0.055;
        b.block([x, 0.012, 0.0], 0.0, [0.04, 0.035, 0.26], straw, Some(ear));
        for k in 0..6 {
            let z = -0.1 + k as f32 * 0.04;
            let twist = (row * 7 + k) as f32 * 0.7;
            b.cone([x, top, z], 0.014, 0.018, 5, ear, twist);
        }
    }
}

/// A kitchen garden: beans on stakes, a row of cabbages and pumpkins among their leaves.
fn vegetables(b: &mut Builder) {
    let (soil, ridge, ridge_top, stake, bean, cabbage, pumpkin, leaf) = (
        b.color("soil_dark"),
        b.color("soil_mid"),
        b.color("soil_light"),
        b.color("wood_light"),
        b.color("leaf_mid"),
        b.color("grass_hi"),
        b.color("terracotta"),
        b.color("grass_mid"),
    );
    b.block([0.0; 3], 0.0, [0.26, 0.008, 0.22], soil, Some(soil));
    let ground = 0.02;
    for z in [-0.07, 0.0, 0.07] {
        b.block(
            [0.0, 0.008, z],
            0.0,
            [0.24, 0.012, 0.045],
            ridge,
            Some(ridge_top),
        );
    }
    for x in [-0.09, -0.03, 0.03, 0.09] {
        b.beam([x, ground, -0.07], [x, 0.1, -0.07], 0.005, stake);
        b.crown([x, ground + 0.01, -0.07], 0.022, 0.07, bean, x * 30.0);
    }
    for k in 0..5 {
        let x = -0.1 + k as f32 * 0.05;
        b.crown([x, ground - 0.004, 0.0], 0.02, 0.026, cabbage, k as f32);
    }
    for k in 0..4 {
        let x = -0.09 + k as f32 * 0.06;
        b.crown(
            [x + 0.02, ground - 0.004, 0.075],
            0.022,
            0.014,
            leaf,
            k as f32,
        );
        b.prism(
            [x, ground, 0.07],
            0.017,
            0.016,
            7,
            pumpkin,
            pumpkin,
            k as f32,
        );
        b.beam(
            [x, ground + 0.016, 0.07],
            [x + 0.003, ground + 0.024, 0.07],
            0.004,
            leaf,
        );
    }
}

/// A craggy outcrop: a leaning block of rock with a second tier and smaller stones at its foot.
fn outcrop(b: &mut Builder) {
    let (mid, light, dark, grass) = (
        b.color("rock_mid"),
        b.color("rock_light"),
        b.color("rock_dark"),
        b.color("grass_mid"),
    );
    Drum::new([0.0; 3], [0.09, 0.055], 0.1, 6)
        .twist(0.3)
        .shift([0.015, -0.01])
        .draw(b, mid, Some(light));
    Drum::new([0.02, 0.1, -0.015], [0.045, 0.018], 0.05, 5)
        .twist(1.1)
        .shift([0.008, 0.004])
        .draw(b, mid, Some(light));
    Drum::new([0.085, 0.0, 0.045], [0.05, 0.025], 0.06, 5)
        .twist(1.0)
        .shift([-0.01, 0.005])
        .draw(b, dark, Some(mid));
    Drum::new([-0.075, 0.0, 0.055], [0.035, 0.02], 0.035, 5)
        .twist(0.2)
        .draw(b, light, Some(light));
    b.crown([-0.03, 0.0, 0.08], 0.025, 0.02, grass, 0.0);
}

/// A rounded boulder: a bellied drum under a low cone; `top` paints the cone (moss or stone).
fn boulder(b: &mut Builder, at: Point, r: f32, h: f32, twist: f32, paint: [Color; 2]) {
    let [stone, top] = paint;
    Drum::new(at, [r * 0.8, r], h * 0.35, 7)
        .twist(twist)
        .draw(b, stone, None);
    Drum::new([at[0], at[1] + h * 0.35, at[2]], [r, r * 0.7], h * 0.35, 7)
        .twist(twist)
        .draw(b, stone, None);
    b.cone(
        [at[0], at[1] + h * 0.7, at[2]],
        r * 0.7,
        h * 0.3,
        7,
        top,
        twist,
    );
}

/// Boulders left by a glacier or a landslide, one of them mossy.
fn boulders(b: &mut Builder) {
    let (light, mid, moss) = (
        b.color("rock_light"),
        b.color("rock_mid"),
        b.color("grass_dark"),
    );
    boulder(b, [0.0; 3], 0.07, 0.11, 0.0, [light, moss]);
    boulder(b, [0.085, 0.0, 0.03], 0.045, 0.07, 0.5, [mid, mid]);
    boulder(b, [-0.07, 0.0, 0.05], 0.035, 0.05, 1.0, [light, light]);
    boulder(b, [0.03, 0.0, 0.085], 0.022, 0.03, 0.3, [mid, mid]);
}

/// Volcanic ground: dark rocks split by a glowing crack of lava that runs into a pool.
fn lava_rock(b: &mut Builder) {
    let (ash, rock, top, crust, lava) = (
        b.color("ash_mid"),
        b.color("ash_dark"),
        b.color("ash_mid"),
        b.color("lava_dark"),
        b.color("lava_hot"),
    );
    b.prism([0.0; 3], 0.125, 0.005, 9, ash, ash, 0.0);
    b.block(
        [0.003, 0.0, -0.01],
        0.0,
        [0.022, 0.009, 0.2],
        crust,
        Some(lava),
    );
    b.prism([0.003, 0.0, 0.09], 0.028, 0.009, 7, crust, lava, 0.3);
    let left = Drum::new([-0.06, 0.0, -0.01], [0.05, 0.03], 0.075, 6)
        .twist(0.4)
        .shift([-0.008, 0.004]);
    left.draw(b, rock, Some(top));
    Drum::new([0.068, 0.0, -0.02], [0.052, 0.03], 0.06, 6)
        .twist(1.1)
        .shift([0.008, -0.004])
        .draw(b, rock, Some(top));
    // A thin crack glowing on the top of the left rock.
    let y = 0.0752;
    b.face(
        &[
            [-0.078, y, -0.01],
            [-0.072, y, -0.016],
            [-0.05, y, 0.0],
            [-0.056, y, 0.006],
        ],
        lava,
        [-0.064, y - 1.0, -0.005],
    );
}

/// A gull: a pale body, a grey back, a yellow bill and two wings that beat through the loop. It
/// stands on the ground here; over the coast the island lifts it into the air (`life`).
fn gull(b: &mut Builder) {
    let (white, grey, bill, leg) = (
        b.color("bone"),
        b.color("rock_light"),
        b.color("pale_gold"),
        b.color("brass"),
    );
    for x in [-0.004, 0.004] {
        b.beam([x, 0.0, 0.0], [x, 0.008, 0.0], 0.0022, leg);
    }
    // Body along z, head forward.
    b.soft(
        [0.0, 0.008, 0.0],
        0.0,
        [0.012, 0.011, 0.03],
        0.003,
        white,
        grey,
    );
    b.soft(
        [0.0, 0.014, 0.014],
        0.0,
        [0.009, 0.009, 0.01],
        0.002,
        white,
        white,
    );
    b.beam([0.0, 0.018, 0.019], [0.0, 0.017, 0.027], 0.003, bill);
    b.beam([0.0, 0.014, -0.014], [0.0, 0.016, -0.024], 0.006, grey);
    // Wings: up at one end of the beat, down at the other, never flat for long.
    let beat = b.wave(0.0);
    let lift = 0.006 + 0.012 * beat;
    for side in [-1.0, 1.0] {
        let (root, elbow, tip) = (
            [side * 0.006, 0.017, 0.002],
            [side * 0.022, 0.017 + lift * 0.6, 0.004],
            [side * 0.04, 0.017 + lift, -0.002],
        );
        card(
            b,
            &[
                root,
                elbow,
                [side * 0.022, 0.017 + lift * 0.6, -0.01],
                [side * 0.006, 0.017, -0.01],
            ],
            grey,
        );
        card(
            b,
            &[elbow, tip, [side * 0.022, 0.017 + lift * 0.6, -0.01]],
            white,
        );
    }
}

/// The three tones of a clump of leaves of this color: its shade, itself, its sunlit top.
fn greens(b: &Builder, color: Color) -> [Color; 3] {
    [b.shade(color), color, b.tint(color)]
}
