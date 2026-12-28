//! The small things of the land that nobody built: a heron in the shallows, lily pads on a
//! lake, a fall of water where a river drops, a gull's rock, driftwood on a beach, a cairn on
//! a summit. The island sets them down where its terrain says they belong (`crate::wild`).
//! Things that span a tile (the bridge, the fall) lie along x or face +z.
use super::buildings::card;
use super::shapes::{ball, leafy, tube};
use super::{set, Builder, Model, Point};
use std::f32::consts::TAU;

pub const MODELS: &[Model] = &[
    Model {
        id: "wild_heron",
        nombre: "Garza",
        build: heron,
    },
    Model {
        id: "wild_lilies",
        nombre: "Nenúfares",
        build: lilies,
    },
    Model {
        id: "wild_stones",
        nombre: "Pasaderas",
        build: stones,
    },
    Model {
        id: "wild_waterfall",
        nombre: "Cascada",
        build: waterfall,
    },
    Model {
        id: "wild_bridge",
        nombre: "Puente",
        build: bridge,
    },
    Model {
        id: "wild_bridge_stone",
        nombre: "Puente de piedra",
        build: bridge_stone,
    },
    Model {
        id: "wild_bridge_steel",
        nombre: "Puente de acero",
        build: bridge_steel,
    },
    Model {
        id: "wild_sea_rock",
        nombre: "Roca de las gaviotas",
        build: sea_rock,
    },
    Model {
        id: "wild_driftwood",
        nombre: "Resaca",
        build: driftwood,
    },
    Model {
        id: "wild_nets",
        nombre: "Redes al sol",
        build: nets,
    },
    Model {
        id: "wild_log",
        nombre: "Tronco caído",
        build: log,
    },
    Model {
        id: "wild_butterflies",
        nombre: "Mariposas",
        build: butterflies,
    },
    Model {
        id: "wild_bones",
        nombre: "Osamenta",
        build: bones,
    },
    Model {
        id: "wild_cairn",
        nombre: "Mojón",
        build: cairn,
    },
    Model {
        id: "wild_crag",
        nombre: "Riscos",
        build: crag,
    },
    Model {
        id: "wild_ice",
        nombre: "Hielo",
        build: ice,
    },
];

/// A grey heron standing in the shallows on one straight leg and one bent: a long grey back that
/// ends in black flight feathers, an S of a white neck, a black crest and a spear of a bill.
/// It waits, still, and once a loop the neck shoots out and the bill goes in the water.
fn heron(b: &mut Builder) {
    let (grey, pale, white, bill, dark) = (
        b.color("rock_mid"),
        b.color("rock_light"),
        b.color("bone"),
        b.color("pale_gold"),
        b.color("rock_dark"),
    );
    // Neck, bill and legs are thinner than a pen line: a full outline would leave only ink.
    let [white, bill, dark] = [white, bill, dark].map(crate::surface::airy);
    // Two drawings down, one on the way there and two coming back.
    let strike = match b.step.map(|step| step % super::motion::STEPS) {
        Some(5) => 0.45,
        Some(6 | 7) => 1.0,
        Some(8) => 0.6,
        Some(9) => 0.25,
        _ => 0.0,
    };
    for (dx, knee, foot) in [(-0.0042, 0.0, 0.0), (0.0042, 0.007, 0.003)] {
        tube(
            b,
            &[
                ([dx, 0.036, 0.001], 0.0019),
                ([dx, 0.019 + knee * 0.3, -0.001 + knee], 0.0016),
                ([dx, 0.0016, foot], 0.0013),
            ],
            4,
            bill,
        );
        // Long toes spread on the mud.
        for (tx, tz) in [(0.0, 0.007), (-0.004, 0.005), (0.004, 0.005)] {
            b.beam(
                [dx, 0.0008, foot],
                [dx + tx, 0.0008, foot + tz],
                0.0014,
                bill,
            );
        }
    }
    // The body tips forward with the strike.
    let tip = 0.004 * strike;
    ball(
        b,
        [0.0, 0.044, -0.002],
        [0.0096, 0.0088, 0.019],
        0.32 - 0.25 * strike,
        [white, pale, pale],
    );
    for side in [-1.0, 1.0] {
        // The folded wing, and the black feathers that hang past the tail.
        ball(
            b,
            [side * 0.0068, 0.0452, -0.005],
            [0.004, 0.0068, 0.0165],
            0.36 - 0.25 * strike,
            [grey, grey, pale],
        );
        tube(
            b,
            &[
                ([side * 0.006, 0.0425, -0.0165], 0.0036),
                ([side * 0.003, 0.0365, -0.029], 0.0013),
            ],
            5,
            dark,
        );
    }
    let mix = |rest: Point, struck: Point| -> Point {
        std::array::from_fn(|i| rest[i] + (struck[i] - rest[i]) * strike)
    };
    let head = mix([0.0, 0.082, 0.02], [0.0, 0.0285, 0.05]);
    tube(
        b,
        &[
            ([0.0, 0.0485 - tip, 0.012], 0.0052),
            (mix([0.0, 0.0555, 0.0205], [0.0, 0.05, 0.026]), 0.004),
            (mix([0.0, 0.0655, 0.0135], [0.0, 0.044, 0.038]), 0.0033),
            (mix([0.0, 0.0765, 0.0135], [0.0, 0.0345, 0.0455]), 0.003),
            (head, 0.0031),
        ],
        6,
        white,
    );
    ball(b, head, [0.0036, 0.0034, 0.0052], 0.0, [white; 3]);
    // The bill points where it looks: ahead, or down into the water.
    let point = mix([0.0, -0.003, 0.026], [0.0, -0.0225, 0.012]);
    tube(
        b,
        &[
            (add(head, [0.0, -0.0004, 0.0032]), 0.0021),
            (add(head, point), 0.0005),
        ],
        5,
        bill,
    );
    // The black stripe over the eye runs back into two long plumes.
    for side in [-1.0, 1.0] {
        tube(
            b,
            &[
                (add(head, [side * 0.0026, 0.0018, 0.002]), 0.0013),
                (add(head, [side * 0.0022, 0.0028, -0.0045]), 0.0014),
                (add(head, [side * 0.001, -0.0005, -0.0145]), 0.0005),
            ],
            4,
            dark,
        );
    }
}

fn add(a: Point, b: Point) -> Point {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

/// Lily pads lying on still water, two of them in flower, rocking a little on the ripples.
fn lilies(b: &mut Builder) {
    let (pad, edge, bloom, heart) = (
        b.color("leaf_light"),
        b.color("leaf_mid"),
        b.color("bone"),
        b.color("pale_gold"),
    );
    for (n, (x, z, r)) in [
        (-0.06, -0.03, 0.026),
        (0.03, 0.05, 0.022),
        (0.08, -0.06, 0.02),
        (-0.05, 0.08, 0.016),
        (0.0, -0.09, 0.014),
    ]
    .into_iter()
    .enumerate()
    {
        let rock = 0.0008 * b.wave(n as f32 * 0.21);
        b.prism(
            [x, 0.002 + rock, z],
            r,
            0.0016,
            7,
            edge,
            pad,
            n as f32 * 0.8,
        );
        if n < 2 {
            b.cone([x, 0.0036 + rock, z], 0.009, 0.008, 6, bloom, 0.3);
            b.cone([x, 0.008 + rock, z], 0.004, 0.005, 5, heart, 0.9);
        }
    }
}

/// Stones standing in a stream, the water curling white round each of them.
fn stones(b: &mut Builder) {
    let (stone, wet, foam) = (
        b.color("rock_light"),
        b.color("rock_mid"),
        b.color("water_foam"),
    );
    for (n, (x, z, r)) in [
        (-0.12, 0.02, 0.022),
        (0.0, -0.03, 0.028),
        (0.11, 0.03, 0.02),
    ]
    .into_iter()
    .enumerate()
    {
        b.prism([x, 0.0, z], r, r * 0.7, 6, wet, stone, n as f32);
        let curl = 0.006 * b.wave(n as f32 * 0.3);
        b.beam(
            [x - r, 0.004, z + r + 0.004],
            [x + r * 0.6 + curl, 0.004, z + r + 0.012],
            0.006,
            foam,
        );
    }
}

/// How far one fall of water drops: a terrace of the island.
pub const DROP: f32 = 0.22;

/// How high one ledge of a fall stands: the land slopes now, so a river comes down a terrace
/// over a low ledge of rock and a run of white water, not down a wall.
pub const LEDGE: f32 = 0.06;

/// One ledge of a fall, facing +z (downstream), its foot at the origin: water sliding over a
/// lip of wet rock between two shoulders, white streaks running down it, a churn at the foot
/// and spray hanging over it.
fn waterfall(b: &mut Builder) {
    let (water, deep, foam, rock, wet) = (
        b.color("water_shallow"),
        b.color("water_mid"),
        b.color("water_foam"),
        b.color("rock_mid"),
        b.color("rock_dark"),
    );
    // The lip, and the water going over it: a slope, not a sheer face.
    b.block([0.0, 0.0, -0.02], 0.0, [0.2, LEDGE, 0.04], wet, Some(deep));
    let face = [
        [-0.085, LEDGE + 0.002, -0.005],
        [0.085, LEDGE + 0.002, -0.005],
        [0.095, 0.003, 0.05],
        [-0.095, 0.003, 0.05],
    ];
    card(b, &face, water);
    // Shoulders of rock the water has not worn away, and boulders it breaks on.
    for side in [-1.0, 1.0] {
        ball(
            b,
            [side * 0.125, LEDGE * 0.62, -0.005],
            [0.04, LEDGE * 0.62, 0.045],
            side * 0.3,
            [wet, rock, rock],
        );
        ball(
            b,
            [side * 0.15, 0.022, 0.045],
            [0.028, 0.022, 0.026],
            side,
            [wet, rock, rock],
        );
    }
    ball(
        b,
        [0.03, 0.018, 0.062],
        [0.02, 0.018, 0.018],
        0.7,
        [wet, wet, rock],
    );
    // White water running down the face.
    let fall = b.phase();
    for n in 0..5 {
        let t = (n as f32 * 0.2 + fall).fract();
        let x = [-0.055, 0.02, 0.06, -0.015, 0.04][n];
        let (y, z) = (LEDGE * (1.0 - t), -0.005 + 0.055 * t);
        b.beam(
            [x, y + 0.004, z],
            [x * 1.08, y - 0.01, z + 0.012],
            0.005,
            foam,
        );
    }
    // The churn at the foot, and the run of broken water below it.
    let churn = 0.01 * b.wave(0.2);
    b.prism([0.0, 0.0, 0.07], 0.075 + churn, 0.004, 8, foam, foam, 0.2);
    b.prism(
        [-0.03, 0.0, 0.115],
        0.04 - churn * 0.5,
        0.003,
        7,
        foam,
        foam,
        0.9,
    );
    b.prism(
        [0.04, 0.0, 0.15],
        0.026 + churn * 0.5,
        0.003,
        6,
        foam,
        foam,
        1.7,
    );
    // Spray: a few drops thrown up, each in its turn.
    for n in 0..3 {
        let t = (fall + n as f32 / 3.0).fract();
        let x = [-0.03, 0.035, 0.0][n];
        let up = 0.03 * (1.0 - (2.0 * t - 1.0) * (2.0 * t - 1.0));
        b.prism(
            [x, 0.006 + up, 0.07 + 0.02 * t],
            0.004,
            0.004,
            4,
            foam,
            foam,
            t,
        );
    }
}

/// A plank footbridge over a stream, lying along x: piles driven into the bed, a deck of boards
/// worn uneven that rises a little to the middle, and a rail on each side.
fn bridge(b: &mut Builder) {
    let (pile, light, mid, rail) = (
        b.color("wood_dark"),
        b.color("wood_light"),
        b.color("wood_mid"),
        b.color("wood_dark"),
    );
    // A stream is a third of a tile wide: the bridge spans it bank to bank, with a step of
    // deck on the land at each end.
    let (half, deck, rise) = BRIDGE;
    let wide = 0.045;
    // How much higher the deck is over the middle of the stream than at the banks.
    let hump = |x: f32| rise * (1.0 - (x / half) * (x / half));
    for x in [-0.2, -0.07, 0.07, 0.2] {
        for z in [-wide, wide] {
            b.beam([x, 0.0, z], [x, deck + hump(x) + 0.04, z], 0.011, pile);
        }
        b.beam(
            [x, deck + hump(x) - 0.012, -wide],
            [x, deck + hump(x) - 0.012, wide],
            0.008,
            pile,
        );
    }
    let boards = 14;
    for n in 0..boards {
        let x = -half + (n as f32 + 0.5) * 2.0 * half / boards as f32;
        let color = if n % 3 == 1 { mid } else { light };
        let lift = [0.0, 0.0012, -0.0008, 0.0006][n % 4];
        b.block(
            [x, deck + hump(x) + lift, 0.0],
            0.0,
            [
                2.0 * half / boards as f32 - 0.004,
                0.006,
                2.0 * wide + 0.016,
            ],
            color,
            Some(color),
        );
    }
    // The rails follow the rise of the deck, post to post.
    let posts = [-half, -0.2, -0.07, 0.07, 0.2, half];
    for z in [-wide, wide] {
        for pair in posts.windows(2) {
            b.beam(
                [pair[0], deck + hump(pair[0]) + 0.036, z],
                [pair[1], deck + hump(pair[1]) + 0.036, z],
                0.007,
                rail,
            );
        }
        for end in [-half, half] {
            b.beam([end, 0.0, z], [end, deck + 0.036, z], 0.009, pile);
        }
    }
}

/// Half the length of a bridge, how high its deck is at the banks and how much higher in the
/// middle: the same for all three, for whoever walks over them (`roads`).
pub const BRIDGE: (f32, f32, f32) = (0.27, 0.045, 0.018);

/// How high the deck is over the water `x` from the middle of the bridge.
pub fn deck(x: f32) -> f32 {
    let (half, deck, hump) = BRIDGE;
    let t = (x / half).clamp(-1.0, 1.0);
    deck + hump * (1.0 - t * t)
}

/// One arch of cut stone with a parapet, as the masons of the third era leave them.
fn bridge_stone(b: &mut Builder) {
    let (light, mid, dark, cobble) = (
        b.color("rock_light"),
        b.color("rock_mid"),
        b.color("rock_dark"),
        b.color("road_light"),
    );
    let (half, wide) = (BRIDGE.0, 0.055);
    // The opening the water runs through: half a round, from bank to bank.
    let hollow = |x: f32| {
        let t = x / (half * 0.62);
        if t.abs() < 1.0 {
            0.042 * (1.0 - t * t).sqrt()
        } else {
            0.0
        }
    };
    let blocks = 18;
    let step = 2.0 * half / blocks as f32;
    for n in 0..blocks {
        let x = -half + (n as f32 + 0.5) * step;
        let (low, high) = (hollow(x), deck(x));
        let color = [mid, light, mid][n % 3];
        b.block(
            [x, low, 0.0],
            0.0,
            [step, high - low, 2.0 * wide],
            color,
            Some(cobble),
        );
        // The ring of the arch, and the parapet with its coping.
        for z in [-wide, wide] {
            if low > 0.0 {
                b.block([x, low, z], 0.0, [step * 0.9, 0.009, 0.006], dark, None);
            }
            b.block([x, high, z], 0.0, [step, 0.018, 0.012], color, Some(light));
        }
    }
    for x in [-half, half] {
        for z in [-wide, wide] {
            b.block(
                [x, 0.0, z],
                0.0,
                [0.026, deck(x) + 0.03, 0.026],
                mid,
                Some(light),
            );
        }
    }
}

/// A steel truss with an asphalt deck, for the eras of wheels.
fn bridge_steel(b: &mut Builder) {
    let (steel, dark, road, line, stone) = (
        b.color("muted_blue"),
        b.color("rock_dark"),
        b.color("warm_charcoal"),
        b.color("road_light"),
        b.color("rock_light"),
    );
    let (half, wide) = (BRIDGE.0, 0.06);
    let panels = 6;
    let step = 2.0 * half / panels as f32;
    for n in 0..panels {
        let (a, c) = (-half + n as f32 * step, -half + (n + 1) as f32 * step);
        let x = (a + c) / 2.0;
        b.block(
            [x, deck(x) - 0.01, 0.0],
            0.0,
            [step + 0.004, 0.01, 2.0 * wide],
            dark,
            Some(road),
        );
        b.block(
            [x, deck(x), 0.0],
            0.0,
            [step * 0.5, 0.0012, 0.005],
            line,
            Some(line),
        );
        for z in [-wide, wide] {
            let top = |x: f32| 0.045 + 0.02 * (1.0 - (x / half) * (x / half));
            let (low, high) = (|x: f32| [x, deck(x), z], |x: f32| [x, deck(x) + top(x), z]);
            b.beam(low(a), low(c), 0.008, steel);
            b.beam(high(a), high(c), 0.008, steel);
            // Each panel leans to the middle.
            if n < panels / 2 {
                b.beam(low(a), high(c), 0.005, steel);
            } else {
                b.beam(high(a), low(c), 0.005, steel);
            }
            b.beam(low(c), high(c), 0.006, steel);
            if n == 0 {
                b.beam(low(a), high(a), 0.008, steel);
            }
        }
    }
    for x in [-half + 0.02, half - 0.02] {
        b.block(
            [x, 0.0, 0.0],
            0.0,
            [0.04, deck(x) - 0.01, 2.0 * wide + 0.012],
            stone,
            Some(stone),
        );
    }
}

/// A rock the sea breaks on, white where the swell washes it, and the gull that owns it.
fn sea_rock(b: &mut Builder) {
    let (stone, wet, foam, weed) = (
        b.color("rock_mid"),
        b.color("rock_dark"),
        b.color("water_foam"),
        b.color("leaf_dark"),
    );
    b.prism([0.0; 3], 0.07, 0.05, 6, wet, stone, 0.4);
    b.prism([0.05, 0.0, 0.05], 0.04, 0.028, 5, wet, stone, 1.2);
    b.prism([-0.06, 0.0, -0.04], 0.03, 0.02, 5, wet, wet, 2.0);
    b.prism([0.0, 0.012, 0.0], 0.073, 0.006, 6, weed, weed, 0.4);
    let wash = 0.012 * b.wave(0.4);
    b.prism([0.01, 0.0, 0.01], 0.1 + wash, 0.003, 8, foam, foam, 0.2);
    set(b, "nature_gull", [0.0, 0.05, 0.0], 1.1, 1.2);
}

/// What the tide leaves on an empty beach: a bleached trunk, shells and a starfish.
fn driftwood(b: &mut Builder) {
    let (wood, shell, pink, star) = (
        b.color("wood_light"),
        b.color("bone"),
        b.color("cloth_madder_light"),
        b.color("cloth_madder"),
    );
    tube(
        b,
        &[
            ([-0.1, 0.01, 0.0], 0.011),
            ([0.04, 0.012, 0.03], 0.009),
            ([0.1, 0.02, 0.02], 0.004),
        ],
        5,
        wood,
    );
    b.beam([0.02, 0.012, 0.026], [0.05, 0.035, 0.0], 0.005, wood);
    for (x, z, color) in [
        (-0.06, 0.07, shell),
        (0.08, -0.06, pink),
        (-0.01, -0.08, shell),
    ] {
        b.cone([x, 0.0, z], 0.011, 0.007, 5, color, x * 30.0);
    }
    for k in 0..5 {
        let a = k as f32 * TAU / 5.0;
        b.beam(
            [-0.11, 0.002, -0.07],
            [-0.11 + 0.016 * a.cos(), 0.002, -0.07 + 0.016 * a.sin()],
            0.006,
            star,
        );
    }
}

/// The beach of a town that fishes: nets hung to dry between poles, a boat drawn up above the
/// tide line, and the footprints of whoever hauled it.
fn nets(b: &mut Builder) {
    let (pole, net, float, print) = (
        b.color("wood_dark"),
        b.color("dust"),
        b.color("cloth_madder"),
        b.color("sand_dark"),
    );
    for x in [-0.13, 0.0, 0.13] {
        b.beam([x, 0.0, -0.08], [x, 0.075, -0.08], 0.009, pole);
    }
    let sag = 0.008 * b.wave(0.2);
    for (x0, x1) in [(-0.13, 0.0), (0.0, 0.13)] {
        card(
            b,
            &[
                [x0, 0.07, -0.08],
                [x1, 0.07, -0.08],
                [x1, 0.018, -0.07 + sag],
                [x0, 0.014, -0.07 + sag],
            ],
            net,
        );
        for n in 0..3 {
            let x = x0 + (x1 - x0) * (n as f32 + 0.5) / 3.0;
            b.beam([x, 0.066, -0.078], [x, 0.074, -0.078], 0.006, float);
        }
    }
    set(b, "prop_rowboat", [0.03, 0.0, 0.06], 0.3, 1.0);
    for n in 0..5 {
        let side = if n % 2 == 0 { -0.012 } else { 0.012 };
        b.block(
            [-0.1 + side, 0.0, 0.0 + n as f32 * 0.04],
            0.2,
            [0.012, 0.0015, 0.02],
            print,
            Some(print),
        );
    }
}

/// A trunk that came down in some storm, moss on its upper side, mushrooms in its shade.
fn log(b: &mut Builder) {
    let (bark, moss, cap, stalk) = (
        b.color("wood_dark"),
        b.color("grass_mid"),
        b.color("terracotta"),
        b.color("bone"),
    );
    tube(
        b,
        &[([-0.12, 0.016, 0.0], 0.017), ([0.12, 0.014, 0.02], 0.013)],
        7,
        bark,
    );
    b.beam([0.02, 0.02, 0.01], [0.05, 0.05, -0.02], 0.007, bark);
    leafy(
        b,
        [-0.03, 0.033, 0.004],
        [0.05, 0.007, 0.014],
        0.4,
        [moss; 3],
    );
    for (x, z, size) in [
        (-0.07, 0.04, 0.01),
        (-0.04, 0.05, 0.007),
        (0.06, 0.05, 0.008),
    ] {
        b.beam([x, 0.0, z], [x, size * 1.3, z], size * 0.45, stalk);
        b.cone([x, size * 1.2, z], size, size * 0.7, 6, cap, 0.2);
    }
}

/// Wild flowers on bent stems, and the butterflies that work them: two pairs of bright wings
/// that open and close three times while the insect goes round its flower.
fn butterflies(b: &mut Builder) {
    let (stem, leaf, heart) = (
        b.color("grass_light"),
        b.color("leaf_light"),
        b.color("pale_gold"),
    );
    let (white, red, gold, dark) = (
        b.color("bone"),
        b.color("terracotta"),
        b.color("cloth_ochre"),
        crate::surface::airy(b.color("wood_mid")),
    );
    for (n, (x, z, tall, color)) in [
        (-0.055, 0.0, 0.03, red),
        (0.03, 0.045, 0.026, white),
        (0.062, -0.05, 0.032, gold),
        (-0.022, -0.07, 0.024, white),
        (-0.005, 0.01, 0.02, gold),
    ]
    .into_iter()
    .enumerate()
    {
        let nod = 0.0015 * b.wave(n as f32 * 0.21);
        let top = [x + 0.004 + nod, tall, z];
        tube(b, &[([x, 0.0, z], 0.0016), (top, 0.0012)], 4, stem);
        for side in [-1.0, 1.0] {
            b.cone(
                [x + side * 0.005, 0.0, z + side * 0.002],
                0.0034,
                0.013,
                4,
                leaf,
                n as f32,
            );
        }
        // Five round petals and a gold heart.
        for k in 0..5 {
            let (s, c) = (k as f32 * std::f32::consts::TAU / 5.0 + n as f32).sin_cos();
            b.prism(
                [top[0] + 0.0052 * c, top[1], top[2] + 0.0052 * s],
                0.0036,
                0.0012,
                6,
                color,
                color,
                k as f32,
            );
        }
        b.prism(top, 0.0028, 0.0026, 6, heart, heart, 0.0);
    }
    for (n, (around, color)) in [
        ([-0.05, 0.056, 0.004], gold),
        ([0.034, 0.05, 0.04], white),
        ([0.03, 0.064, -0.055], red),
    ]
    .into_iter()
    .enumerate()
    {
        let color = crate::surface::airy(color);
        let own = n as f32 * 0.37;
        // Its round, once a loop, and the way it is flying along it.
        let (s, c) = ((b.phase() + own) * std::f32::consts::TAU).sin_cos();
        let body = [
            around[0] + 0.013 * c,
            around[1] + 0.005 * (2.0 * (b.phase() + own) * std::f32::consts::TAU).sin(),
            around[2] + 0.013 * s,
        ];
        let (ahead, right) = ([-s, c], [c, s]);
        // Wings from nearly shut over the back to spread flat.
        let lift = 0.55 + 0.6 * ((b.phase() * 3.0 + own) * std::f32::consts::TAU).sin();
        let (up, out) = lift.sin_cos();
        let place = |along: f32, away: f32, side: f32| -> Point {
            [
                body[0] + ahead[0] * along + right[0] * away * out * side,
                body[1] + away * up,
                body[2] + ahead[1] * along + right[1] * away * out * side,
            ]
        };
        for side in [-1.0, 1.0] {
            // The fore wing reaches forward and out, the hind wing is rounder and trails.
            wing(
                b,
                &[
                    place(0.002, 0.0008, side),
                    place(0.0095, 0.012, side),
                    place(0.004, 0.0165, side),
                    place(-0.0006, 0.011, side),
                ],
                color,
            );
            wing(
                b,
                &[
                    place(-0.0004, 0.0008, side),
                    place(-0.0012, 0.0115, side),
                    place(-0.0065, 0.0115, side),
                    place(-0.009, 0.006, side),
                ],
                color,
            );
        }
        tube(
            b,
            &[
                (place(0.0055, 0.0, 1.0), 0.001),
                (place(-0.006, 0.0, 1.0), 0.0007),
            ],
            4,
            dark,
        );
    }
}

/// A butterfly's wing, seen from both sides. It is lit as if it lay open to the sky, like the
/// meadow behind it: with its own slant, the pen would ink the grass all round it, and the wing
/// is only a few pixels wide.
fn wing(b: &mut Builder, corners: &[Point], color: [f32; 4]) {
    let up = [0.0, 1.0, 0.0];
    let [p, q, r] = [corners[0], corners[1], corners[2]];
    let (u, v): (Point, Point) = (
        std::array::from_fn(|i| q[i] - p[i]),
        std::array::from_fn(|i| r[i] - p[i]),
    );
    let across = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    let long = across.iter().map(|a| a * a).sum::<f32>().sqrt().max(1e-9);
    for side in [-1.0, 1.0] {
        // Each face a hair out on its own side: two in the same place would hide each other.
        let out = across.map(|a| a / long * side * 0.0006);
        let sheet: Vec<(Point, Point)> = corners.iter().map(|&c| (add(c, out), up)).collect();
        b.curved(&sheet, color, p);
    }
}

/// The bones of a beast that did not find water, bleaching.
fn bones(b: &mut Builder) {
    let bone = b.color("bone");
    for (n, dz) in [-0.02, -0.007, 0.007, 0.02].into_iter().enumerate() {
        let arch = 0.02 + 0.005 * (n % 2) as f32;
        b.beam([0.0, 0.0, dz], [0.0, arch, dz], 0.004, bone);
        b.beam([0.0, arch, dz], [0.04, arch * 0.6, dz], 0.004, bone);
    }
    b.beam([-0.02, 0.006, -0.03], [0.07, 0.006, 0.03], 0.006, bone);
    b.block(
        [-0.045, 0.0, -0.04],
        0.6,
        [0.022, 0.016, 0.016],
        bone,
        Some(bone),
    );
    for side in [-1.0, 1.0] {
        b.beam(
            [-0.045 + side * 0.008, 0.014, -0.04],
            [-0.05 + side * 0.03, 0.03, -0.05],
            0.004,
            bone,
        );
    }
}

/// Stones piled by everyone who ever reached the top.
fn cairn(b: &mut Builder) {
    let (stone, light, dark) = (
        b.color("rock_mid"),
        b.color("rock_light"),
        b.color("rock_dark"),
    );
    for (n, r) in [0.034_f32, 0.027, 0.02, 0.013].into_iter().enumerate() {
        let lean = [0.0, 0.004, -0.003, 0.002][n];
        let color = if n % 2 == 0 { stone } else { dark };
        b.prism(
            [lean, n as f32 * 0.02, -lean],
            r,
            0.02,
            5,
            color,
            light,
            n as f32 * 0.9,
        );
    }
    for (x, z, r) in [
        (0.05, 0.02, 0.012),
        (-0.045, 0.03, 0.01),
        (0.01, -0.05, 0.011),
    ] {
        b.prism([x, 0.0, z], r, r * 0.7, 5, dark, stone, x * 30.0);
    }
}

/// Bare rock breaking out of a mountainside, with the scree it has shed.
fn crag(b: &mut Builder) {
    let (dark, mid, light) = (
        b.color("rock_dark"),
        b.color("rock_mid"),
        b.color("rock_light"),
    );
    for (x, z, r, h, turn, color) in [
        (0.0, 0.0, 0.11, 0.3, 0.2, mid),
        (0.12, 0.05, 0.075, 0.2, 1.1, dark),
        (-0.11, 0.06, 0.065, 0.16, 0.7, dark),
        (0.02, -0.11, 0.07, 0.22, 1.6, light),
    ] {
        b.cone([x, 0.0, z], r, h, 5, color, turn);
    }
    for (x, z, r) in [
        (0.2, 0.14, 0.022),
        (-0.17, 0.17, 0.018),
        (0.08, 0.2, 0.014),
        (-0.04, 0.22, 0.02),
    ] {
        b.prism([x, 0.0, z], r, r * 0.7, 5, dark, mid, x * 7.0);
    }
}

/// Ice standing out of a glacier: white on top, blue in its shadow.
fn ice(b: &mut Builder) {
    let (white, blue, deep) = (
        b.color("water_foam"),
        b.color("water_shallow"),
        b.color("water_mid"),
    );
    for (x, z, r, h, turn) in [
        (0.0, 0.0, 0.1, 0.22, 0.3),
        (0.13, 0.04, 0.06, 0.14, 1.0),
        (-0.1, 0.08, 0.07, 0.17, 1.7),
    ] {
        b.cone([x, 0.0, z], r, h, 5, blue, turn);
        b.cone([x, h * 0.45, z], r * 0.56, h * 0.56, 5, white, turn);
    }
    b.prism([0.04, 0.0, 0.17], 0.08, 0.008, 6, deep, blue, 0.4);
    b.prism([-0.16, 0.0, -0.08], 0.05, 0.012, 6, blue, white, 1.2);
}
