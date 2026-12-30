//! The first era, before anyone squares a stone: walls of logs, roofs of thatch, hides for
//! doors, clay and basketwork, a ring of stones for a fire. The agrarian look (`buildings`,
//! `props`) comes after it; `forms::in_look` picks between them.
use super::buildings::{card, cylinder, front, Color, Drum};
use super::disasters::smoke;
use super::later::flooded;
use super::props::SEAT;
use super::shapes::ball;
use super::{set, Builder, Model, Point};
use std::f32::consts::{FRAC_PI_2, TAU};

pub const MODELS: &[Model] = &[
    Model {
        id: "building_cabin",
        nombre: "Cabaña de troncos",
        build: cabin,
    },
    Model {
        id: "building_longhouse",
        nombre: "Casa larga",
        build: longhouse,
    },
    Model {
        id: "era0_civic",
        nombre: "Casa del consejo",
        build: moot_hall,
    },
    Model {
        id: "era0_market",
        nombre: "Cobertizo del trueque",
        build: barter_shed,
    },
    Model {
        id: "era0_workshop",
        nombre: "Fragua al aire",
        build: open_forge,
    },
    Model {
        id: "era0_granary",
        nombre: "Hórreo de troncos",
        build: stilt_store,
    },
    Model {
        id: "era0_mill",
        nombre: "Molino de rodezno",
        build: rill_mill,
    },
    Model {
        id: "era0_watchtower",
        nombre: "Atalaya de troncos",
        build: lookout,
    },
    Model {
        id: "era0_school",
        nombre: "Corro de los mayores",
        build: story_ring,
    },
    Model {
        id: "era0_farm",
        nombre: "Cercado con choza",
        build: pen,
    },
    Model {
        id: "era0_fishing_hut",
        nombre: "Palafito de pesca",
        build: stilt_hut,
    },
    Model {
        id: "era0_flood_house",
        nombre: "Cabaña inundada",
        build: |b| flooded(b, "building_cabin"),
    },
    Model {
        id: "era0_yard",
        nombre: "Patio de tierra",
        build: trodden_yard,
    },
    Model {
        id: "prop_shadoof",
        nombre: "Poza con cigoñal",
        build: shadoof,
    },
    Model {
        id: "prop_log_seat",
        nombre: "Tronco para sentarse",
        build: log_seat,
    },
    Model {
        id: "prop_barter_mat",
        nombre: "Estera de trueque",
        build: barter_mat,
    },
    Model {
        id: "prop_torch",
        nombre: "Antorcha",
        build: torch,
    },
    Model {
        id: "prop_stick_balance",
        nombre: "Balanza de palo",
        build: stick_balance,
    },
    Model {
        id: "prop_hide_frame",
        nombre: "Piel puesta a secar",
        build: hide_frame,
    },
    Model {
        id: "prop_brushwood",
        nombre: "Haz de ramas",
        build: brushwood,
    },
    Model {
        id: "prop_clay_jars",
        nombre: "Vasijas de barro",
        build: clay_jars,
    },
    Model {
        id: "prop_sheaves",
        nombre: "Gavillas",
        build: sheaves,
    },
    Model {
        id: "prop_baskets",
        nombre: "Cestos de grano",
        build: baskets,
    },
    Model {
        id: "prop_raft",
        nombre: "Balsa con vela",
        build: raft,
    },
];

/// Walls of logs laid one on another, their ends crossing at the corners. `at` is the middle
/// of the foot and `size` the inside of the walls.
pub(super) fn log_walls(b: &mut Builder, at: Point, size: Point) {
    let (log, chink, cut) = (
        b.color("wood_mid"),
        b.color("wood_dark"),
        b.color("wood_light"),
    );
    b.block(at, 0.0, size, chink, None);
    let courses = (size[1] / 0.02).round().max(1.0) as usize;
    let (w, d) = (size[0] / 2.0, size[2] / 2.0);
    let r = size[1] / courses as f32 * 0.5;
    for n in 0..courses {
        let y = at[1] + r + n as f32 * 2.0 * r;
        for side in [-1.0, 1.0] {
            let z = at[2] + side * d;
            let x = at[0] + side * w;
            // Each course sits half a log over the one it crosses.
            if n % 2 == 0 {
                cylinder(
                    b,
                    [at[0] - w - 0.012, y, z],
                    [at[0] + w + 0.012, y, z],
                    r * 0.96,
                    6,
                    log,
                    Some(cut),
                );
                b.beam([x, y, at[2] - d], [x, y, at[2] + d], r * 1.5, log);
            } else {
                b.beam([at[0] - w, y, z], [at[0] + w, y, z], r * 1.5, log);
                cylinder(
                    b,
                    [x, y, at[2] - d - 0.012],
                    [x, y, at[2] + d + 0.012],
                    r * 0.96,
                    6,
                    log,
                    Some(cut),
                );
            }
        }
    }
}

/// A steep roof of thatch, its ridge along z when `along_z`, tied down by bands of rope with
/// the poles of the frame crossing over both ends.
pub(super) fn thatch(b: &mut Builder, at: Point, size: Point, rise: f32, along_z: bool) {
    let (straw, knot, pole) = (
        b.color("thatch_mid"),
        b.color("thatch_dark"),
        b.color("wood_dark"),
    );
    let (yaw, plan) = if along_z {
        (0.0, size)
    } else {
        (FRAC_PI_2, [size[2], size[1], size[0]])
    };
    b.gable(at, yaw, plan, rise, straw, knot);
    let half = plan[0] / 2.0;
    let reach = plan[2] / 2.0;
    let on = |across: f32, up: f32, along: f32| -> Point {
        let y = at[1] + size[1] + up;
        if along_z {
            [at[0] + across, y, at[2] + along]
        } else {
            [at[0] + along, y, at[2] + across]
        }
    };
    for t in [0.35, 0.7] {
        for side in [-1.0, 1.0] {
            let across = side * half * (1.0 - t);
            b.beam(
                on(across, rise * t + 0.008, -reach),
                on(across, rise * t + 0.008, reach),
                0.006,
                knot,
            );
        }
    }
    for end in [-1.0, 1.0] {
        let z = end * (reach + 0.004);
        for side in [-1.0, 1.0] {
            b.beam(
                on(-side * half * 0.5, rise * 0.55, z),
                on(side * 0.022, rise + 0.022, z),
                0.007,
                pole,
            );
        }
    }
}

/// A doorway with a hide hung in it, tied to one side.
pub(super) fn hide_door(b: &mut Builder, x: f32, y: f32, z: f32, size: [f32; 2]) {
    let (dark, post, hide) = (
        b.color("soft_black"),
        b.color("wood_dark"),
        b.color("cloth_undyed"),
    );
    let half = size[0] / 2.0;
    b.doorway(x, y, size[0], size[1], z);
    front(b, [x - half, x + half], [y, y + size[1]], z, dark);
    for side in [-1.0, 1.0] {
        b.beam(
            [x + side * half, y, z],
            [x + side * half, y + size[1] + 0.006, z],
            0.008,
            post,
        );
    }
    b.beam(
        [x - half - 0.006, y + size[1], z],
        [x + half + 0.006, y + size[1], z],
        0.008,
        post,
    );
    card(
        b,
        &[
            [x - half, y + size[1] - 0.004, z + 0.003],
            [x + half * 0.2, y + size[1] - 0.004, z + 0.003],
            [x - half * 0.1, y + 0.008, z + 0.008],
            [x - half, y + 0.004, z + 0.005],
        ],
        hide,
    );
}

/// Flames over a ring of stones, that lick up and die down.
pub(super) fn fire(b: &mut Builder, at: Point, size: f32) {
    let (stone, ember, flame, log) = (
        b.color("rock_mid"),
        b.color("lava_hot"),
        b.color("pale_gold"),
        b.color("wood_dark"),
    );
    for n in 0..7 {
        let a = n as f32 * TAU / 7.0;
        let r = 0.024 * size;
        ball(
            b,
            [
                at[0] + r * a.cos(),
                at[1] + 0.004 * size,
                at[2] + r * a.sin(),
            ],
            [0.007 * size, 0.006 * size, 0.007 * size],
            0.0,
            [stone; 3],
        );
    }
    for a in [0.3_f32, 1.4, 2.5] {
        let (dx, dz) = (0.017 * size * a.cos(), 0.017 * size * a.sin());
        b.beam(
            [at[0] - dx, at[1] + 0.005, at[2] - dz],
            [at[0] + dx, at[1] + 0.008, at[2] + dz],
            0.006 * size,
            log,
        );
    }
    let lick = 1.0 + 0.2 * b.wave(at[0]);
    b.cone(
        [at[0], at[1] + 0.006, at[2]],
        0.015 * size,
        0.034 * size * lick,
        5,
        ember,
        0.4,
    );
    b.cone(
        [at[0] + 0.002, at[1] + 0.008, at[2] + 0.002],
        0.008 * size,
        0.024 * size * (2.0 - lick),
        5,
        flame,
        0.0,
    );
}

/// A pot of clay: a round belly, a narrow neck and a dark mouth.
pub(super) fn pot(b: &mut Builder, at: Point, r: f32, clay: Color) {
    let (mouth, band) = (b.color("soft_black"), b.color("bone"));
    Drum::new(at, [r * 0.6, r], r * 0.9, 9).draw(b, clay, None);
    let top = [at[0], at[1] + r * 0.9, at[2]];
    Drum::new(top, [r, r * 0.55], r * 0.7, 9).draw(b, clay, None);
    let neck = [at[0], at[1] + r * 1.6, at[2]];
    Drum::new(neck, [r * 0.55, r * 0.7], r * 0.3, 9).draw(b, clay, Some(mouth));
    b.prism(
        [at[0], at[1] + r * 0.8, at[2]],
        r * 1.02,
        r * 0.16,
        9,
        band,
        band,
        0.0,
    );
}

/// A basket, heaped with whatever color it carries.
pub(super) fn basket(b: &mut Builder, at: Point, r: f32, load: Color) {
    let (wicker, rim) = (b.color("thatch_mid"), b.color("thatch_dark"));
    Drum::new(at, [r * 0.75, r], r * 1.1, 9).draw(b, wicker, Some(rim));
    let y = at[1] + r * 0.45;
    b.prism([at[0], y, at[2]], r * 0.93, r * 0.14, 9, rim, rim, 0.0);
    let heap = [at[0], at[1] + r * 1.05, at[2]];
    let light = b.tint(load);
    ball(
        b,
        heap,
        [r * 0.85, r * 0.45, r * 0.85],
        0.0,
        [load, load, light],
    );
}

/// A house of the first era: logs under steep thatch, with a hole at the ridge for the smoke.
fn cabin(b: &mut Builder) {
    let size = [0.18, 0.08, 0.17];
    log_walls(b, [0.0; 3], size);
    thatch(b, [0.0; 3], size, 0.12, true);
    let z = size[2] / 2.0 + 0.012;
    hide_door(b, 0.0, 0.0, z, [0.042, 0.062]);
    let clay = b.color("terracotta");
    pot(b, [0.052, 0.0, z + 0.012], 0.011, clay);
    // Split wood against the wall.
    let (bark, cut) = (b.color("wood_dark"), b.color("wood_light"));
    for (x, y) in [(-0.075, 0.007), (-0.06, 0.007), (-0.068, 0.019)] {
        cylinder(b, [x, y, z], [x, y, z + 0.03], 0.007, 6, bark, Some(cut));
    }
}

/// The big house of the old quarter: several families under one roof, with a loft for the hay.
fn longhouse(b: &mut Builder) {
    let size = [0.17, 0.115, 0.21];
    log_walls(b, [0.0; 3], size);
    thatch(b, [0.0; 3], size, 0.15, true);
    let z = size[2] / 2.0 + 0.012;
    hide_door(b, 0.0, 0.0, z, [0.05, 0.07]);
    let (dark, post, carved, red) = (
        b.color("soft_black"),
        b.color("wood_dark"),
        b.color("wood_light"),
        b.color("cloth_madder"),
    );
    // The hatch of the loft, and two carved posts at the door.
    front(b, [-0.018, 0.018], [0.135, 0.165], z + 0.002, dark);
    b.beam(
        [-0.024, 0.133, z + 0.006],
        [0.024, 0.133, z + 0.006],
        0.007,
        post,
    );
    for x in [-0.05, 0.05] {
        b.beam([x, 0.0, z + 0.016], [x, 0.09, z + 0.016], 0.011, carved);
        for y in [0.03, 0.06] {
            b.beam([x, y, z + 0.016], [x, y + 0.008, z + 0.016], 0.0135, red);
        }
        b.cone([x, 0.09, z + 0.016], 0.01, 0.016, 5, post, 0.0);
    }
}

/// Where the elders meet: a hall of logs with its long side open to the plaza, a carved pole
/// and a fire that is kept.
fn moot_hall(b: &mut Builder) {
    let size = [0.32, 0.09, 0.17];
    let at = [0.0, 0.0, -0.03];
    log_walls(b, at, size);
    thatch(b, at, size, 0.16, false);
    let z = at[2] + size[2] / 2.0 + 0.012;
    let (dark, post, carved, red, bone) = (
        b.color("soft_black"),
        b.color("wood_dark"),
        b.color("wood_light"),
        b.color("cloth_madder"),
        b.color("bone"),
    );
    front(b, [-0.1, 0.1], [0.0, 0.074], z, dark);
    for x in [-0.1, -0.035, 0.035, 0.1] {
        b.beam([x, 0.0, z], [x, 0.09, z], 0.012, carved);
        b.beam([x, 0.05, z], [x, 0.06, z], 0.0145, red);
    }
    // The pole of the clans: three carved heads, one over another, and horns on top.
    let (px, pz) = (0.17, z + 0.035);
    Drum::new([px, 0.0, pz], [0.017, 0.014], 0.2, 7).draw(b, post, Some(carved));
    for (n, paint) in [red, bone, red].into_iter().enumerate() {
        let y = 0.045 + n as f32 * 0.052;
        b.soft(
            [px, y, pz],
            0.0,
            [0.038, 0.036, 0.036],
            0.006,
            paint,
            carved,
        );
        for side in [-1.0, 1.0] {
            front(
                b,
                [px + side * 0.009 - 0.003, px + side * 0.009 + 0.003],
                [y + 0.018, y + 0.025],
                pz + 0.0185,
                dark,
            );
        }
    }
    for side in [-1.0, 1.0] {
        b.beam([px, 0.2, pz], [px + side * 0.03, 0.225, pz], 0.007, bone);
        b.beam(
            [px + side * 0.03, 0.225, pz],
            [px + side * 0.034, 0.25, pz],
            0.005,
            bone,
        );
    }
    fire(b, [0.0, 0.0, z + 0.05], 1.2);
    for x in [-0.075, 0.075] {
        cylinder(
            b,
            [x, 0.011, z + 0.03],
            [x, 0.011, z + 0.07],
            0.011,
            7,
            post,
            Some(carved),
        );
    }
}

/// A roof on poles where people bring what they have over: mats, baskets, hides and pots.
fn barter_shed(b: &mut Builder) {
    let (pole, mat, stripe) = (
        b.color("wood_dark"),
        b.color("thatch_mid"),
        b.color("cloth_madder"),
    );
    let size = [0.3, 0.1, 0.18];
    for x in [-0.13, 0.0, 0.13] {
        for z in [-0.075, 0.075] {
            b.beam([x, 0.0, z], [x, 0.104, z], 0.01, pole);
        }
    }
    thatch(b, [0.0; 3], size, 0.09, false);
    for (n, x) in [-0.085, 0.0, 0.085].into_iter().enumerate() {
        b.block([x, 0.0, 0.05], 0.0, [0.07, 0.004, 0.06], mat, Some(mat));
        b.block(
            [x, 0.004, 0.074],
            0.0,
            [0.07, 0.001, 0.006],
            stripe,
            Some(stripe),
        );
        let (grain, fruit, clay) = (
            b.color("pale_gold"),
            b.color("berry"),
            b.color("terracotta"),
        );
        match n {
            0 => {
                basket(b, [x - 0.017, 0.004, 0.045], 0.014, grain);
                basket(b, [x + 0.017, 0.004, 0.052], 0.013, fruit);
            }
            1 => {
                pot(b, [x - 0.018, 0.004, 0.045], 0.012, clay);
                pot(b, [x + 0.012, 0.004, 0.05], 0.015, clay);
            }
            _ => {
                let (hide, fur) = (b.color("wood_light"), b.color("cloth_undyed"));
                b.soft(
                    [x, 0.004, 0.048],
                    0.2,
                    [0.042, 0.01, 0.032],
                    0.003,
                    hide,
                    hide,
                );
                b.soft(
                    [x, 0.014, 0.048],
                    -0.1,
                    [0.038, 0.009, 0.03],
                    0.003,
                    fur,
                    fur,
                );
            }
        }
    }
}

/// A hearth of stones and clay under a lean-to, blown by hand: where the first metal is worked.
fn open_forge(b: &mut Builder) {
    let (pole, straw, knot, stone, ember, dark) = (
        b.color("wood_dark"),
        b.color("thatch_mid"),
        b.color("thatch_dark"),
        b.color("rock_mid"),
        b.color("lava_hot"),
        b.color("soft_black"),
    );
    log_walls(b, [-0.065, 0.0, -0.02], [0.12, 0.08, 0.14]);
    thatch(b, [-0.065, 0.0, -0.02], [0.12, 0.08, 0.14], 0.1, true);
    hide_door(b, -0.065, 0.0, 0.062, [0.04, 0.06]);
    // The lean-to: a slope of thatch on four poles.
    for (x, z, top) in [
        (0.02, -0.07, 0.115),
        (0.02, 0.05, 0.115),
        (0.14, -0.07, 0.085),
        (0.14, 0.05, 0.085),
    ] {
        b.beam([x, 0.0, z], [x, top, z], 0.009, pole);
    }
    for (y, paint) in [(0.0, knot), (0.008, straw)] {
        card(
            b,
            &[
                [0.005, 0.116 + y, -0.09],
                [0.005, 0.116 + y, 0.07],
                [0.155, 0.082 + y, 0.07],
                [0.155, 0.082 + y, -0.09],
            ],
            paint,
        );
    }
    // The furnace: a chimney of clay with its mouth red.
    let clay = b.color("soil_light");
    Drum::new([0.08, 0.0, -0.01], [0.036, 0.022], 0.07, 9).draw(b, clay, Some(dark));
    front(b, [0.066, 0.094], [0.004, 0.024], 0.026, dark);
    let glow = 0.003 * b.wave(0.0);
    front(b, [0.07, 0.09], [0.005, 0.016 + glow], 0.0268, ember);
    smoke(b, [0.08, 0.13, -0.01], 3, 0.5);
    // A flat stone for an anvil, and the skins that blow the fire.
    b.soft(
        [0.115, 0.0, 0.055],
        0.3,
        [0.03, 0.024, 0.026],
        0.005,
        stone,
        stone,
    );
    let (skin, push) = (b.color("wood_light"), 0.004 * b.wave(0.25));
    ball(
        b,
        [0.13, 0.014, 0.0],
        [0.02, 0.013 + push, 0.014],
        0.0,
        [skin; 3],
    );
}

/// The grain up on posts with flat stones under it, so neither damp nor mice get to it.
fn stilt_store(b: &mut Builder) {
    let (post, cap, step_wood) = (
        b.color("wood_dark"),
        b.color("rock_light"),
        b.color("wood_light"),
    );
    let lift = 0.055;
    for x in [-0.07, 0.07] {
        for z in [-0.055, 0.055] {
            b.beam([x, 0.0, z], [x, lift - 0.008, z], 0.014, post);
            b.prism([x, lift - 0.01, z], 0.018, 0.006, 8, cap, cap, 0.0);
        }
    }
    let size = [0.18, 0.075, 0.15];
    b.block(
        [0.0, lift - 0.004, 0.0],
        0.0,
        [0.21, 0.008, 0.18],
        post,
        Some(post),
    );
    log_walls(b, [0.0, lift + 0.004, 0.0], size);
    thatch(b, [0.0, lift + 0.004, 0.0], size, 0.1, true);
    let z = size[2] / 2.0 + 0.012;
    hide_door(b, 0.0, lift + 0.004, z, [0.036, 0.055]);
    // A notched log to climb by.
    b.beam(
        [0.0, 0.0, z + 0.06],
        [0.0, lift, z + 0.012],
        0.012,
        step_wood,
    );
    for n in 1..4 {
        let t = n as f32 / 4.0;
        b.beam(
            [-0.012, lift * t, z + 0.06 - 0.048 * t],
            [0.012, lift * t, z + 0.06 - 0.048 * t],
            0.006,
            post,
        );
    }
}

/// A little mill over a rill: the wheel lies flat under the floor and turns the stone above.
fn rill_mill(b: &mut Builder) {
    let (stone, water, foam, wood, pale) = (
        b.color("rock_mid"),
        b.color("water_mid"),
        b.color("water_foam"),
        b.color("wood_mid"),
        b.color("wood_light"),
    );
    // The rill, between two banks of stones.
    b.block(
        [0.09, 0.0, 0.0],
        0.0,
        [0.09, 0.008, 0.26],
        water,
        Some(water),
    );
    for n in 0..5 {
        let z = -0.112 + n as f32 * 0.056;
        for x in [0.043, 0.137] {
            ball(b, [x, 0.006, z], [0.012, 0.011, 0.022], 0.0, [stone; 3]);
        }
        let run = 0.008 * b.wave(n as f32 * 0.17);
        b.beam(
            [0.07 + (n % 3) as f32 * 0.02, 0.009, z + run],
            [0.07 + (n % 3) as f32 * 0.02, 0.009, z + 0.018 + run],
            0.003,
            foam,
        );
    }
    let size = [0.13, 0.08, 0.13];
    log_walls(b, [-0.045, 0.0, -0.01], size);
    thatch(b, [-0.045, 0.0, -0.01], size, 0.1, true);
    hide_door(b, -0.045, 0.0, 0.067, [0.038, 0.06]);
    // The flat wheel on its shaft, with a paddle at each turn.
    let hub = [0.09, 0.03, 0.02];
    b.beam(
        [hub[0], 0.004, hub[2]],
        [hub[0], 0.085, hub[2]],
        0.009,
        wood,
    );
    let turn = b.phase() * TAU / 4.0;
    for n in 0..8 {
        let a = turn + n as f32 * TAU / 8.0;
        let (dx, dz) = (a.cos(), a.sin());
        b.beam(
            [hub[0], hub[1], hub[2]],
            [hub[0] + 0.036 * dx, hub[1], hub[2] + 0.036 * dz],
            0.006,
            pale,
        );
        b.beam(
            [hub[0] + 0.036 * dx, hub[1] - 0.009, hub[2] + 0.036 * dz],
            [hub[0] + 0.036 * dx, hub[1] + 0.009, hub[2] + 0.036 * dz],
            0.012,
            wood,
        );
    }
    // The shaft goes in under the eave by a beam.
    b.beam([hub[0], 0.082, hub[2]], [0.0, 0.082, hub[2]], 0.009, wood);
}

/// A platform on four trunks, with a ladder, a rail, a roof and a horn to blow.
fn lookout(b: &mut Builder) {
    let (trunk, rail, plank, horn) = (
        b.color("wood_dark"),
        b.color("wood_mid"),
        b.color("wood_light"),
        b.color("bone"),
    );
    let deck = 0.2;
    let foot = |s: f32| s * 0.062;
    let head = |s: f32| s * 0.042;
    let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    for (n, (sx, sz)) in corners.into_iter().enumerate() {
        b.beam(
            [foot(sx), 0.0, foot(sz)],
            [head(sx), deck + 0.075, head(sz)],
            0.012,
            trunk,
        );
        let (tx, tz) = corners[(n + 1) % 4];
        // Braces that cross on every side.
        b.beam(
            [foot(sx) * 0.95, 0.04, foot(sz) * 0.95],
            [head(tx) * 1.1, 0.15, head(tz) * 1.1],
            0.006,
            rail,
        );
        b.beam(
            [head(sx) * 1.1, deck + 0.03, head(sz) * 1.1],
            [head(tx) * 1.1, deck + 0.03, head(tz) * 1.1],
            0.007,
            rail,
        );
    }
    b.block(
        [0.0, deck, 0.0],
        0.0,
        [0.11, 0.008, 0.11],
        rail,
        Some(plank),
    );
    b.cone(
        [0.0, deck + 0.072, 0.0],
        0.085,
        0.062,
        8,
        b.color("thatch_mid"),
        0.4,
    );
    for x in [-0.013, 0.013] {
        b.beam([x, 0.0, 0.09], [x, deck + 0.02, 0.058], 0.005, trunk);
    }
    for n in 0..8 {
        let t = (n as f32 + 0.7) / 8.5;
        let z = 0.09 - 0.032 * t;
        b.beam(
            [-0.014, (deck + 0.02) * t, z],
            [0.014, (deck + 0.02) * t, z],
            0.004,
            plank,
        );
    }
    b.beam(
        [0.036, deck + 0.034, 0.05],
        [0.058, deck + 0.044, 0.062],
        0.009,
        horn,
    );
}

/// Where the old tell the young what they know: a fire, seats of log in a ring, and a roof of
/// thatch on poles over the ones who come early.
fn story_ring(b: &mut Builder) {
    let (pole, bark, cut, straw, knot) = (
        b.color("wood_dark"),
        b.color("wood_mid"),
        b.color("wood_light"),
        b.color("thatch_mid"),
        b.color("thatch_dark"),
    );
    for n in 0..6 {
        let a = (n as f32 + 0.5) * TAU / 6.0;
        let (x, z) = (0.105 * a.cos(), 0.105 * a.sin());
        b.beam([x, 0.0, z], [x, 0.1, z], 0.01, pole);
    }
    // A roof with a wide hole in the middle: two rings of thatch.
    Drum::new([0.0, 0.095, 0.0], [0.135, 0.05], 0.075, 12).draw(b, straw, None);
    Drum::new([0.0, 0.17, 0.0], [0.052, 0.038], 0.014, 12).draw(b, knot, None);
    Drum::new([0.0, 0.125, 0.0], [0.103, 0.099], 0.006, 12).draw(b, knot, None);
    fire(b, [0.0; 3], 1.1);
    for n in 0..5 {
        let a = 0.35 + n as f32 * TAU / 5.0;
        let (dx, dz) = (a.cos(), a.sin());
        let (x, z) = (0.066 * dx, 0.066 * dz);
        cylinder(
            b,
            [x - 0.02 * dz, 0.011, z + 0.02 * dx],
            [x + 0.02 * dz, 0.011, z - 0.02 * dx],
            0.011,
            7,
            bark,
            Some(cut),
        );
    }
    // The tally marks cut in a board by the way in.
    let marks = b.color("soft_black");
    b.block([0.1, 0.0, 0.115], -0.5, [0.05, 0.05, 0.007], cut, Some(cut));
    for n in 0..5 {
        let x = 0.083 + n as f32 * 0.008;
        b.beam(
            [x, 0.022, 0.111 + n as f32 * 0.0046],
            [x, 0.038, 0.111 + n as f32 * 0.0046],
            0.0024,
            marks,
        );
    }
}

/// A fence of hurdles round a choza, with what the first harvest gave stacked inside.
fn pen(b: &mut Builder) {
    let (post, rail) = (b.color("wood_dark"), b.color("wood_mid"));
    let corners = [(-0.13, -0.11), (0.13, -0.11), (0.13, 0.11), (-0.13, 0.11)];
    for n in 0..4 {
        let (from, to) = (corners[n], corners[(n + 1) % 4]);
        let at = |t: f32, y: f32| -> Point {
            [
                from.0 + (to.0 - from.0) * t,
                y,
                from.1 + (to.1 - from.1) * t,
            ]
        };
        for k in 0..6 {
            // The way in is a gap in the front.
            if n == 2 && (k == 2 || k == 3) {
                continue;
            }
            b.beam(
                at(k as f32 / 6.0, 0.0),
                at(k as f32 / 6.0, 0.042),
                0.007,
                post,
            );
        }
        let spans: &[(f32, f32)] = if n == 2 {
            &[(0.0, 0.2), (0.66, 1.0)]
        } else {
            &[(0.0, 1.0)]
        };
        for &(s, e) in spans {
            for y in [0.014, 0.025, 0.036] {
                b.beam(at(s, y), at(e, y), 0.005, rail);
            }
        }
    }
    let size = [0.11, 0.07, 0.1];
    log_walls(b, [-0.05, 0.0, -0.035], size);
    thatch(b, [-0.05, 0.0, -0.035], size, 0.09, true);
    hide_door(b, -0.05, 0.0, 0.027, [0.034, 0.052]);
    set(b, "prop_sheaves", [0.075, 0.0, -0.04], 0.4, 0.8);
    set(b, "prop_baskets", [0.07, 0.0, 0.05], 0.8, 0.8);
}

/// A hut on stakes over the water, with the catch split and drying in the wind.
fn stilt_hut(b: &mut Builder) {
    let (stake, deck, plank, fish, cord) = (
        b.color("wood_dark"),
        b.color("wood_mid"),
        b.color("wood_light"),
        b.color("rock_light"),
        b.color("thatch_dark"),
    );
    let lift = 0.05;
    for x in [-0.09, 0.0, 0.09] {
        for z in [-0.07, 0.07] {
            b.beam([x, 0.0, z], [x * 0.95, lift, z * 0.95], 0.011, stake);
        }
    }
    for n in 0..9 {
        let x = -0.1 + n as f32 * 0.025;
        b.block(
            [x, lift, 0.0],
            0.0,
            [0.022, 0.009, 0.17],
            deck,
            Some(if n % 2 == 0 { plank } else { deck }),
        );
    }
    let floor = lift + 0.009;
    let size = [0.1, 0.06, 0.1];
    log_walls(b, [-0.045, floor, -0.02], size);
    thatch(b, [-0.045, floor, -0.02], size, 0.085, true);
    hide_door(b, -0.045, floor, 0.042, [0.034, 0.048]);
    for z in [-0.06, 0.06] {
        for side in [-1.0, 1.0] {
            b.beam(
                [0.07 + side * 0.014, floor, z],
                [0.07, floor + 0.062, z],
                0.005,
                stake,
            );
        }
    }
    b.beam(
        [0.07, floor + 0.06, -0.066],
        [0.07, floor + 0.06, 0.066],
        0.005,
        cord,
    );
    for n in 0..6 {
        let z = -0.045 + n as f32 * 0.018;
        let sway = 0.003 * b.wave(n as f32 * 0.15);
        card(
            b,
            &[
                [0.07, floor + 0.058, z],
                [0.07 + sway, floor + 0.044, z + 0.005],
                [0.07 + sway * 2.0, floor + 0.026, z],
                [0.07 + sway, floor + 0.044, z - 0.005],
            ],
            fish,
        );
    }
}

/// The bare earth round a door, worn by feet: nothing grows where people cross all day.
fn trodden_yard(b: &mut Builder) {
    let (earth, worn, pebble) = (
        b.color("soil_light"),
        b.color("sand_dark"),
        b.color("rock_mid"),
    );
    b.prism([0.0; 3], 0.19, 0.0025, 11, earth, earth, 0.2);
    b.prism([0.03, 0.0025, 0.06], 0.1, 0.0008, 9, worn, worn, 0.5);
    for (x, z) in [(-0.12, 0.09), (0.13, 0.06), (0.05, 0.15), (-0.1, -0.12)] {
        ball(b, [x, 0.005, z], [0.009, 0.007, 0.008], 0.0, [pebble; 3]);
    }
}

/// A pool ringed with stones and a long pole that tips a skin bucket into it.
fn shadoof(b: &mut Builder) {
    let (stone, water, pole, weight, cord, skin) = (
        b.color("rock_mid"),
        b.color("water_mid"),
        b.color("wood_mid"),
        b.color("soil_mid"),
        b.color("thatch_dark"),
        b.color("wood_light"),
    );
    b.prism([0.012, 0.0, 0.0], 0.036, 0.007, 10, water, water, 0.0);
    for n in 0..10 {
        let a = n as f32 * TAU / 10.0;
        let tall = 0.009 + (n % 3) as f32 * 0.002;
        ball(
            b,
            [0.012 + 0.037 * a.cos(), 0.006, 0.037 * a.sin()],
            [0.0105, tall, 0.0105],
            0.0,
            [stone, stone, b.tint(stone)],
        );
    }
    // Two stakes hold the sweep; the clay at its foot lifts the full skin.
    for z in [-0.008, 0.008] {
        b.beam(
            [-0.045, 0.0, z * 2.0],
            [-0.045, 0.082, z * 0.4],
            0.006,
            pole,
        );
    }
    let dip = 0.008 * b.wave(0.0);
    let (butt, tip): (Point, Point) = ([-0.075, 0.062 + dip * 0.5, 0.0], [0.014, 0.112 - dip, 0.0]);
    b.beam(butt, tip, 0.006, pole);
    ball(b, butt, [0.011, 0.011, 0.011], 0.0, [weight; 3]);
    b.beam(tip, [tip[0], 0.04 - dip, 0.0], 0.0022, cord);
    Drum::new([tip[0], 0.022 - dip, 0.0], [0.007, 0.0105], 0.018, 8).draw(b, skin, Some(water));
}

/// Half a trunk, flat side up, on two short logs.
fn log_seat(b: &mut Builder) {
    let (bark, cut) = (b.color("wood_dark"), b.color("wood_light"));
    b.block([0.0, SEAT, 0.0], 0.0, [0.094, 0.006, 0.024], cut, Some(cut));
    cylinder(
        b,
        [-0.046, SEAT - 0.006, 0.0],
        [0.046, SEAT - 0.006, 0.0],
        0.0105,
        8,
        bark,
        Some(cut),
    );
    for x in [-0.03, 0.03] {
        cylinder(
            b,
            [x, 0.0065, -0.014],
            [x, 0.0065, 0.014],
            0.0065,
            7,
            bark,
            Some(cut),
        );
    }
}

/// What someone has over, laid out on a mat to swap: grain, a pot, a pelt and a string of shells.
fn barter_mat(b: &mut Builder) {
    let (mat, edge, grain, clay, fur, shell) = (
        b.color("thatch_mid"),
        b.color("cloth_madder"),
        b.color("pale_gold"),
        b.color("terracotta"),
        b.color("wood_light"),
        b.color("bone"),
    );
    b.block([0.0; 3], 0.0, [0.12, 0.004, 0.075], mat, Some(mat));
    for z in [-0.032, 0.032] {
        b.block([0.0, 0.004, z], 0.0, [0.12, 0.001, 0.005], edge, Some(edge));
    }
    basket(b, [-0.038, 0.004, -0.008], 0.015, grain);
    pot(b, [0.0, 0.004, -0.012], 0.014, clay);
    pot(b, [0.018, 0.004, 0.012], 0.009, clay);
    b.soft(
        [0.042, 0.004, -0.006],
        0.3,
        [0.03, 0.009, 0.036],
        0.003,
        fur,
        fur,
    );
    for n in 0..5 {
        ball(
            b,
            [-0.036 + n as f32 * 0.009, 0.0065, 0.022],
            [0.0034, 0.0028, 0.0034],
            0.0,
            [shell; 3],
        );
    }
    // A shade of hide on two sticks behind it.
    let (stick, hide) = (b.color("wood_dark"), b.color("cloth_undyed"));
    for x in [-0.055, 0.055] {
        b.beam([x, 0.0, -0.036], [x, 0.092, -0.03], 0.005, stick);
    }
    let sag = 0.003 * b.wave(0.1);
    card(
        b,
        &[
            [-0.058, 0.092, -0.03],
            [0.058, 0.092, -0.03],
            [0.052, 0.078 + sag, 0.03],
            [-0.052, 0.078 + sag, 0.03],
        ],
        hide,
    );
    for x in [-0.052, 0.052] {
        b.beam([x, 0.0, 0.03], [x, 0.079, 0.03], 0.004, stick);
    }
}

/// A stake with burning pitch at its head.
fn torch(b: &mut Builder) {
    let (stake, wrap, ember, flame, stone) = (
        b.color("wood_dark"),
        b.color("thatch_dark"),
        b.color("lava_hot"),
        b.color("pale_gold"),
        b.color("rock_mid"),
    );
    for n in 0..4 {
        let a = n as f32 * TAU / 4.0;
        ball(
            b,
            [0.009 * a.cos(), 0.004, 0.009 * a.sin()],
            [0.007, 0.006, 0.007],
            0.0,
            [stone; 3],
        );
    }
    b.beam([0.0; 3], [0.0, 0.1, 0.0], 0.007, stake);
    Drum::new([0.0, 0.092, 0.0], [0.006, 0.0095], 0.017, 7).draw(b, wrap, Some(ember));
    let lick = 1.0 + 0.25 * b.wave(0.0);
    b.cone([0.0, 0.108, 0.0], 0.0085, 0.026 * lick, 5, ember, 0.3);
    b.cone(
        [0.001, 0.109, 0.002],
        0.005,
        0.02 * (2.0 - lick),
        5,
        flame,
        0.0,
    );
}

/// A stick hung by its middle from a forked branch, with a basket at each end.
fn stick_balance(b: &mut Builder) {
    let (wood, pale, cord, stone, grain) = (
        b.color("wood_dark"),
        b.color("wood_light"),
        b.color("thatch_dark"),
        b.color("rock_mid"),
        b.color("pale_gold"),
    );
    for z in [-0.022, 0.022] {
        b.beam([0.0, 0.0, z], [0.0, 0.084, z * 0.15], 0.006, wood);
    }
    let tip = 0.006 * b.wave(0.0);
    let high = 0.076;
    b.beam(
        [-0.042, high + tip, 0.0],
        [0.042, high - tip, 0.0],
        0.005,
        pale,
    );
    for (x, dy, load) in [(-0.042, tip, stone), (0.042, -tip, grain)] {
        b.beam(
            [x, high + dy, 0.0],
            [x, high - 0.034 + dy, 0.0],
            0.002,
            cord,
        );
        basket(b, [x, high - 0.05 + dy, 0.0], 0.013, load);
    }
}

/// A pelt laced into a frame of poles to dry.
fn hide_frame(b: &mut Builder) {
    let (pole, hide, inner, lace) = (
        b.color("wood_dark"),
        b.color("wood_light"),
        b.color("cloth_undyed"),
        b.color("thatch_dark"),
    );
    for x in [-0.036, 0.036] {
        b.beam([x, 0.0, 0.01], [x, 0.094, -0.008], 0.006, pole);
        b.beam([x, 0.0, -0.034], [x, 0.066, -0.003], 0.005, pole);
    }
    for (y, z) in [(0.016, 0.007), (0.086, -0.0065)] {
        b.beam([-0.042, y, z], [0.042, y, z], 0.005, pole);
    }
    let on = |x: f32, y: f32, out: f32| -> Point { [x, y, 0.01 - 0.19 * y + out] };
    let ring = [
        (-0.012, 0.026),
        (-0.026, 0.02),
        (-0.022, 0.046),
        (-0.027, 0.074),
        (-0.01, 0.07),
        (0.0, 0.08),
        (0.01, 0.07),
        (0.027, 0.074),
        (0.022, 0.046),
        (0.026, 0.02),
        (0.012, 0.026),
    ];
    // The pelt with its legs stretched out, laced at each point; fanned from its middle.
    for k in 0..ring.len() {
        let (p, q) = (ring[k], ring[(k + 1) % ring.len()]);
        card(
            b,
            &[
                on(0.0, 0.048, 0.003),
                on(p.0, p.1, 0.003),
                on(q.0, q.1, 0.003),
            ],
            if k % 5 == 0 { inner } else { hide },
        );
    }
    for (x, y, tx, ty) in [
        (-0.026, 0.02, -0.036, 0.012),
        (0.026, 0.02, 0.036, 0.012),
        (-0.027, 0.074, -0.036, 0.084),
        (0.027, 0.074, 0.036, 0.084),
    ] {
        b.beam(on(x, y, 0.002), on(tx, ty, 0.0), 0.0018, lace);
    }
}

/// Branches gathered from the wood, heaped and tied.
fn brushwood(b: &mut Builder) {
    let (dark, mid, pale, tie) = (
        b.color("wood_dark"),
        b.color("wood_mid"),
        b.color("wood_light"),
        b.color("thatch_mid"),
    );
    for n in 0..13 {
        let row = n % 5;
        let y = 0.006 + (n / 5) as f32 * 0.011;
        let z = -0.022 + row as f32 * 0.011 + (n / 5) as f32 * 0.004;
        let skew = ((n * 7) % 5) as f32 * 0.004 - 0.008;
        let paint = [dark, mid, pale][n % 3];
        b.beam(
            [-0.044 + skew, y, z + skew * 0.5],
            [0.042 + skew, y + 0.003, z - skew * 0.5],
            0.007,
            paint,
        );
    }
    for x in [-0.02, 0.022] {
        b.beam([x, 0.002, -0.028], [x, 0.036, -0.01], 0.003, tie);
        b.beam([x, 0.036, -0.01], [x, 0.034, 0.012], 0.003, tie);
        b.beam([x, 0.034, 0.012], [x, 0.002, 0.028], 0.003, tie);
    }
}

fn clay_jars(b: &mut Builder) {
    let (red, brown) = (b.color("terracotta"), b.color("soil_light"));
    pot(b, [-0.018, 0.0, -0.006], 0.019, red);
    pot(b, [0.018, 0.0, -0.01], 0.015, brown);
    pot(b, [0.006, 0.0, 0.018], 0.011, red);
}

/// Bundles of cut grain stood on end against each other.
fn sheaves(b: &mut Builder) {
    let (straw, ear, tie) = (
        b.color("thatch_mid"),
        b.color("pale_gold"),
        b.color("thatch_dark"),
    );
    for n in 0..5 {
        let a = n as f32 * TAU / 5.0 + 0.3;
        let (dx, dz) = (a.cos(), a.sin());
        let foot = [0.028 * dx, 0.0, 0.028 * dz];
        let lean = [-0.018 * dx, -0.018 * dz];
        Drum::new(foot, [0.016, 0.0085], 0.046, 7)
            .shift(lean)
            .draw(b, straw, None);
        let waist = [foot[0] + lean[0], 0.046, foot[2] + lean[1]];
        Drum::new(waist, [0.0095, 0.0095], 0.005, 7).draw(b, tie, None);
        Drum::new([waist[0], 0.05, waist[2]], [0.0085, 0.0165], 0.02, 7).draw(b, ear, Some(ear));
    }
}

fn baskets(b: &mut Builder) {
    let (grain, chaff) = (b.color("pale_gold"), b.color("thatch_mid"));
    basket(b, [-0.024, 0.0, 0.0], 0.021, grain);
    basket(b, [0.021, 0.0, -0.012], 0.018, chaff);
    basket(b, [0.014, 0.0, 0.024], 0.015, grain);
}

/// Trunks lashed together, with a steering oar and a sail of sewn hides.
fn raft(b: &mut Builder) {
    let (log, cut, lash, mast, hide, seam) = (
        b.color("wood_mid"),
        b.color("wood_light"),
        b.color("thatch_dark"),
        b.color("wood_dark"),
        b.color("cloth_undyed"),
        b.color("cloth_madder"),
    );
    for n in 0..6 {
        let z = -0.03 + n as f32 * 0.012;
        let long = 0.078 + (n % 3) as f32 * 0.006;
        cylinder(
            b,
            [-long, 0.012, z],
            [long, 0.012, z],
            0.0075,
            7,
            log,
            Some(cut),
        );
    }
    for x in [-0.05, 0.05] {
        b.beam([x, 0.021, -0.038], [x, 0.021, 0.038], 0.006, lash);
    }
    b.beam([0.012, 0.018, 0.0], [0.012, 0.142, 0.0], 0.006, mast);
    b.beam([0.012, 0.132, -0.042], [0.012, 0.132, 0.042], 0.004, mast);
    b.beam([0.012, 0.05, -0.036], [0.012, 0.05, 0.036], 0.004, mast);
    // The sail bellies toward the bow.
    let belly = 0.022 + 0.005 * b.wave(0.0);
    let (top, middle, foot): ([Point; 2], [Point; 2], [Point; 2]) = (
        [[0.014, 0.131, -0.04], [0.014, 0.131, 0.04]],
        [[0.014 + belly, 0.09, -0.038], [0.014 + belly, 0.09, 0.038]],
        [[0.014, 0.051, -0.034], [0.014, 0.051, 0.034]],
    );
    card(b, &[top[0], top[1], middle[1], middle[0]], hide);
    card(b, &[middle[0], middle[1], foot[1], foot[0]], hide);
    b.beam(middle[0], middle[1], 0.003, seam);
    b.beam([-0.062, 0.05, 0.004], [-0.105, 0.012, 0.012], 0.005, mast);
    // The catch in a basket amidships.
    let fish = b.color("rock_light");
    basket(b, [-0.03, 0.019, 0.004], 0.014, fish);
}
