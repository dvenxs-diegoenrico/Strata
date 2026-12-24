//! Buildings: homes and the civic and working buildings of a town (ART_BIBLE §09), plus the two
//! states every building passes through on the map (under construction, in ruins), since every
//! visible state comes from the simulation. A house is 0.24 wide and a person 0.075 tall, so a
//! door is about 0.08. The shapes the kit's buildings, nature and objects share (drums, cylinders,
//! slabs, cards, doors and windows) live at the end of this file.
use super::props::barrel_at;
use super::{extrude, Builder, Frame, Model, Point};
use crate::scenery::{cross, dot, normalize, sub};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, FRAC_PI_8, TAU};

pub const MODELS: &[Model] = &[
    Model {
        id: "building_hut",
        nombre: "Choza",
        build: hut,
    },
    Model {
        id: "building_house",
        nombre: "Casa",
        build: house,
    },
    Model {
        id: "building_townhouse",
        nombre: "Casa de dos plantas",
        build: townhouse,
    },
    Model {
        id: "building_civic",
        nombre: "Ayuntamiento",
        build: town_hall,
    },
    Model {
        id: "building_chapel",
        nombre: "Capilla",
        build: chapel,
    },
    Model {
        id: "building_school",
        nombre: "Escuela",
        build: school,
    },
    Model {
        id: "building_inn",
        nombre: "Posada",
        build: inn,
    },
    Model {
        id: "building_market",
        nombre: "Mercado cubierto",
        build: market,
    },
    Model {
        id: "building_bakery",
        nombre: "Panadería",
        build: bakery,
    },
    Model {
        id: "building_workshop",
        nombre: "Herrería",
        build: smithy,
    },
    Model {
        id: "building_mill",
        nombre: "Molino",
        build: windmill,
    },
    Model {
        id: "building_granary",
        nombre: "Granero",
        build: granary,
    },
    Model {
        id: "building_farm",
        nombre: "Establo",
        build: barn,
    },
    Model {
        id: "building_fishing_hut",
        nombre: "Cabaña de pescadores",
        build: fishing_hut,
    },
    Model {
        id: "building_lighthouse",
        nombre: "Faro",
        build: lighthouse,
    },
    Model {
        id: "building_watchtower",
        nombre: "Torre de vigía",
        build: watchtower,
    },
    Model {
        id: "building_construction",
        nombre: "Casa en obras",
        build: construction,
    },
    Model {
        id: "building_ruin",
        nombre: "Casa en ruinas",
        build: ruin,
    },
];

/// The round hut of the first settlers: daub walls under a tall thatch cone.
fn hut(b: &mut Builder) {
    let (wall, thatch, knot, dark, post) = (
        b.color("soil_light"),
        b.color("thatch_mid"),
        b.color("thatch_dark"),
        b.color("soft_black"),
        b.color("wood_dark"),
    );
    b.prism([0.0; 3], 0.08, 0.07, 8, wall, wall, FRAC_PI_8);
    b.cone([0.0, 0.06, 0.0], 0.11, 0.12, 8, thatch, FRAC_PI_8);
    b.cone([0.0, 0.15, 0.0], 0.03, 0.05, 8, knot, 0.0);
    let z = 0.08 * FRAC_PI_8.cos() + 0.003;
    front(b, [-0.018, 0.018], [0.0, 0.05], z, dark);
    for x in [-0.022, 0.022] {
        b.beam([x, 0.0, z], [x, 0.056, z], 0.008, post);
    }
}

/// The house of the town sprites: one storey, gable to the street, a door, windows and a chimney.
fn house(b: &mut Builder) {
    let size = [0.24, 0.13, 0.18];
    let (wall, roof, ends, wood, step) = (
        b.color("bone"),
        b.color("terracotta"),
        b.color("wood_mid"),
        b.color("wood_dark"),
        b.color("rock_light"),
    );
    b.block([0.0; 3], 0.0, size, wall, None);
    b.gable([0.0; 3], 0.0, size, 0.1, roof, ends);
    let z = size[2] / 2.0 + 0.004;
    door(b, [-0.05, 0.0], [0.05, 0.08], z, wood);
    b.block(
        [-0.05, 0.0, z + 0.008],
        0.0,
        [0.064, 0.008, 0.02],
        step,
        Some(step),
    );
    window(b, [0.055, 0.04], [0.045, 0.045], z);
    side_window(b, [size[0] / 2.0 + 0.004, 0.0], 0.045, [0.05, 0.04], 1.0);
    chimney(b, [0.065, 0.1, -0.045], 0.26);
}

/// Two storeys: a stone ground floor and a plastered upper floor that juts out over the street.
fn townhouse(b: &mut Builder) {
    let (stone, plaster, roof, ends, wood) = (
        b.color("rock_light"),
        b.color("parchment"),
        b.color("roof_dark"),
        b.color("wood_mid"),
        b.color("wood_dark"),
    );
    b.block([0.0; 3], 0.0, [0.18, 0.11, 0.16], stone, None);
    let upper = [0.2, 0.11, 0.18];
    b.block([0.0, 0.11, 0.0], 0.0, upper, plaster, None);
    b.gable([0.0, 0.11, 0.0], 0.0, upper, 0.1, roof, ends);
    b.beam([-0.1, 0.11, 0.092], [0.1, 0.11, 0.092], 0.01, wood);
    let z = 0.08 + 0.004;
    door(b, [-0.04, 0.0], [0.045, 0.08], z, wood);
    window(b, [0.045, 0.035], [0.035, 0.04], z);
    let z = 0.09 + 0.004;
    for x in [-0.045, 0.045] {
        window(b, [x, 0.135], [0.035, 0.05], z);
    }
    side_window(b, [0.1 + 0.004, 0.0], 0.14, [0.04, 0.045], 1.0);
    chimney(b, [-0.06, 0.2, -0.03], 0.34);
}

/// The town hall: a long hall with its facade to the square and a bell tower with a clock.
fn town_hall(b: &mut Builder) {
    let hall = [0.34, 0.15, 0.22];
    let (wall, roof, ends, wood, stone, spire, dark, brass) = (
        b.color("parchment"),
        b.color("terracotta"),
        b.color("plaster_shadow"),
        b.color("wood_dark"),
        b.color("rock_light"),
        b.color("roof_dark"),
        b.color("soft_black"),
        b.color("brass"),
    );
    b.block([0.0; 3], 0.0, hall, wall, None);
    roof_x(b, [0.0; 3], hall, 0.11, roof, ends);
    let z = hall[2] / 2.0 + 0.004;
    door(b, [0.0, 0.0], [0.06, 0.1], z, wood);
    front(b, [-0.04, 0.04], [0.1, 0.112], z, brass);
    for x in [-0.13, -0.07, 0.07] {
        window(b, [x, 0.055], [0.03, 0.055], z);
    }
    let steps = b.color("rock_mid");
    b.block(
        [0.0, 0.0, z + 0.012],
        0.0,
        [0.1, 0.01, 0.026],
        steps,
        Some(stone),
    );
    // The bell tower stands forward at the right corner.
    let (tx, tz, side) = (0.19, 0.08, 0.1);
    b.block([tx, 0.0, tz], 0.0, [side, 0.36, side], stone, None);
    let face = tz + side / 2.0 + 0.003;
    front(b, [tx - 0.025, tx + 0.025], [0.26, 0.32], face, dark);
    bell(b, [tx, 0.268, face + 0.002], brass);
    let right = tx + side / 2.0 + 0.003;
    flank(b, right, [tz - 0.025, tz + 0.025], [0.26, 0.32], 1.0, dark);
    let dial: Vec<Point> = (0..8)
        .map(|k| {
            let a = k as f32 * TAU / 8.0 + FRAC_PI_8;
            [tx + 0.02 * a.cos(), 0.215 + 0.02 * a.sin(), face]
        })
        .collect();
    b.face(&dial, brass, [tx, 0.215, face - 1.0]);
    b.beam([tx, 0.215, face], [tx + 0.008, 0.226, face], 0.004, wood);
    b.cone([tx, 0.36, tz], 0.085, 0.13, 4, spire, FRAC_PI_4);
}

/// A bell seen through a belfry opening, on the plane z = `at[2]`.
fn bell(b: &mut Builder, at: Point, color: Color) {
    let [x, y, z] = at;
    b.face(
        &[
            [x - 0.013, y, z],
            [x + 0.013, y, z],
            [x + 0.007, y + 0.03, z],
            [x - 0.007, y + 0.03, z],
        ],
        color,
        [x, y, z - 1.0],
    );
}

/// A small chapel: a nave behind a stone tower with a spire, a pointed door and a rose window.
fn chapel(b: &mut Builder) {
    let nave = [0.15, 0.14, 0.24];
    let (wall, roof, stone, wood, glass, brass) = (
        b.color("bone"),
        b.color("roof_dark"),
        b.color("rock_light"),
        b.color("wood_dark"),
        b.color("window_glass"),
        b.color("brass"),
    );
    let at = [0.0, 0.0, -0.02];
    b.block(at, 0.0, nave, wall, None);
    b.gable(at, 0.0, nave, 0.1, roof, wall);
    let (tz, side, high) = (0.12, 0.08, 0.27);
    b.block([0.0, 0.0, tz], 0.0, [side, high, side], stone, None);
    b.cone([0.0, high, tz], 0.062, 0.17, 4, roof, FRAC_PI_4);
    let top = high + 0.17;
    b.beam([0.0, top - 0.005, tz], [0.0, top + 0.04, tz], 0.006, brass);
    b.beam(
        [-0.013, top + 0.025, tz],
        [0.013, top + 0.025, tz],
        0.006,
        brass,
    );
    let z = tz + side / 2.0 + 0.004;
    b.face(
        &[
            [-0.018, 0.0, z],
            [0.018, 0.0, z],
            [0.018, 0.05, z],
            [0.0, 0.07, z],
            [-0.018, 0.05, z],
        ],
        wood,
        [0.0, 0.03, z - 1.0],
    );
    let rose: Vec<Point> = (0..8)
        .map(|k| {
            let a = k as f32 * TAU / 8.0 + FRAC_PI_8;
            [0.019 * a.cos(), 0.17 + 0.019 * a.sin(), z]
        })
        .collect();
    b.face(&rose, glass, [0.0, 0.17, z - 1.0]);
    let x = nave[0] / 2.0 + 0.004;
    for wz in [-0.1, -0.03] {
        b.face(
            &[
                [x, 0.045, wz - 0.012],
                [x, 0.045, wz + 0.012],
                [x, 0.095, wz + 0.012],
                [x, 0.112, wz],
                [x, 0.095, wz - 0.012],
            ],
            glass,
            [x - 1.0, 0.07, wz],
        );
    }
}

/// The school: one long room with big windows, a slate roof and a bell on the ridge.
fn school(b: &mut Builder) {
    let body = [0.3, 0.12, 0.17];
    let (wall, slate, wood, door_color, brass) = (
        b.color("aged_paper"),
        b.color("muted_blue"),
        b.color("wood_dark"),
        b.color("cloth_indigo"),
        b.color("brass"),
    );
    b.block([0.0; 3], 0.0, body, wall, None);
    roof_x(b, [0.0; 3], body, 0.09, slate, wall);
    let z = body[2] / 2.0 + 0.004;
    door(b, [0.0, 0.0], [0.045, 0.08], z, door_color);
    card(
        b,
        &[
            [-0.035, 0.095, z - 0.004],
            [0.035, 0.095, z - 0.004],
            [0.035, 0.083, z + 0.03],
            [-0.035, 0.083, z + 0.03],
        ],
        slate,
    );
    for x in [-0.115, -0.06, 0.06, 0.115] {
        window(b, [x, 0.035], [0.036, 0.055], z);
    }
    // The bell cote on the ridge.
    let ridge = body[1] + 0.09;
    for x in [-0.02, 0.02] {
        b.beam([x, ridge - 0.03, 0.0], [x, ridge + 0.05, 0.0], 0.007, wood);
    }
    b.gable(
        [0.0, ridge + 0.05, 0.0],
        0.0,
        [0.03, 0.0, 0.016],
        0.025,
        slate,
        wood,
    );
    b.cone([0.0, ridge + 0.008, 0.0], 0.014, 0.03, 6, brass, 0.0);
}

/// The inn: two timbered storeys, a sign on a bracket and a barrel by the door.
fn inn(b: &mut Builder) {
    let size = [0.26, 0.2, 0.18];
    let (wall, roof, ends, wood, board, mug) = (
        b.color("parchment"),
        b.color("roof_light"),
        b.color("wood_mid"),
        b.color("wood_dark"),
        b.color("brass"),
        b.color("wood_dark"),
    );
    b.block([0.0; 3], 0.0, size, wall, None);
    roof_x(b, [0.0; 3], size, 0.1, roof, ends);
    let z = size[2] / 2.0 + 0.003;
    for x in [-0.124, 0.124] {
        b.beam([x, 0.0, z], [x, 0.2, z], 0.012, wood);
    }
    for y in [0.1, 0.195] {
        b.beam([-0.13, y, z], [0.13, y, z], 0.01, wood);
    }
    b.beam([-0.124, 0.1, z], [-0.085, 0.195, z], 0.008, wood);
    b.beam([0.124, 0.1, z], [0.085, 0.195, z], 0.008, wood);
    let z = z + 0.002;
    door(b, [0.0, 0.0], [0.05, 0.082], z, wood);
    for x in [-0.075, 0.075] {
        window(b, [x, 0.035], [0.04, 0.035], z);
    }
    for x in [-0.05, 0.0, 0.05] {
        window(b, [x, 0.125], [0.03, 0.045], z);
    }
    // The sign hangs from a bracket at the right corner, facing the street.
    let (sx, sy, sz) = (0.17, 0.165, 0.06);
    b.beam([0.13, sy, sz], [0.2, sy, sz], 0.007, wood);
    b.beam([0.13, sy - 0.04, sz], [0.16, sy, sz], 0.005, wood);
    for x in [sx - 0.016, sx + 0.016] {
        b.beam([x, sy, sz], [x, sy - 0.015, sz], 0.003, wood);
    }
    b.block(
        [sx, sy - 0.055, sz],
        0.0,
        [0.044, 0.04, 0.005],
        board,
        Some(board),
    );
    front(
        b,
        [sx - 0.008, sx + 0.008],
        [sy - 0.047, sy - 0.025],
        sz + 0.0035,
        mug,
    );
    barrel_at(b, [-0.09, 0.0, 0.115]);
    chimney(b, [-0.08, 0.2, -0.03], 0.35);
}

/// A covered market: a hipped roof on posts over counters of produce.
fn market(b: &mut Builder) {
    let (paving, edge, post, roof, counter, top) = (
        b.color("road_light"),
        b.color("rock_mid"),
        b.color("wood_dark"),
        b.color("roof_light"),
        b.color("wood_mid"),
        b.color("wood_light"),
    );
    b.block([0.0; 3], 0.0, [0.32, 0.012, 0.22], edge, Some(paving));
    let height = 0.13;
    for x in [-0.14, 0.0, 0.14] {
        for z in [-0.09, 0.09] {
            b.beam([x, 0.0, z], [x, height, z], 0.014, post);
        }
    }
    hip(b, [0.0; 3], [0.3, height, 0.2], 0.09, roof);
    // A louvred vent on the ridge lets the smoke and heat of the stalls out.
    let (vent, slat) = (b.color("roof_dark"), b.color("wood_dark"));
    let ridge = [0.0, height + 0.075, 0.0];
    b.block(ridge, 0.0, [0.07, 0.03, 0.035], slat, None);
    hip(
        b,
        [0.0, ridge[1] - 0.008, 0.0],
        [0.05, 0.038, 0.015],
        0.025,
        vent,
    );
    let goods = [
        b.color("terracotta"),
        b.color("leaf_light"),
        b.color("pale_gold"),
        b.color("berry"),
    ];
    for (n, x) in [-0.075, 0.075].into_iter().enumerate() {
        b.block(
            [x, 0.012, 0.02],
            0.0,
            [0.09, 0.035, 0.04],
            counter,
            Some(top),
        );
        for k in 0..3 {
            let color = goods[(n * 2 + k) % goods.len()];
            let gx = x - 0.028 + k as f32 * 0.028;
            b.cone([gx, 0.047, 0.02], 0.013, 0.016, 6, color, k as f32);
        }
    }
    let sack = b.color("aged_paper");
    for (x, yaw) in [(-0.05, 0.2), (0.03, -0.3), (0.1, 0.5)] {
        b.block(
            [x, 0.012, -0.05],
            yaw,
            [0.03, 0.03, 0.024],
            sack,
            Some(sack),
        );
    }
}

/// The bakery: a shop window under an awning, a domed oven glowing at the side and a tall stack.
fn bakery(b: &mut Builder) {
    let size = [0.22, 0.12, 0.17];
    let (wall, roof, ends, wood, cloth, stone, brick, ember, soot) = (
        b.color("sand_light"),
        b.color("roof_dark"),
        b.color("wood_mid"),
        b.color("wood_dark"),
        b.color("cloth_ochre"),
        b.color("rock_light"),
        b.color("terracotta"),
        b.color("lava_hot"),
        b.color("ash_dark"),
    );
    b.block([0.0; 3], 0.0, size, wall, None);
    b.gable([0.0; 3], 0.0, size, 0.09, roof, ends);
    let z = size[2] / 2.0 + 0.004;
    door(b, [-0.055, 0.0], [0.045, 0.08], z, wood);
    window(b, [0.04, 0.03], [0.06, 0.045], z);
    card(
        b,
        &[
            [0.0, 0.098, z],
            [0.08, 0.098, z],
            [0.08, 0.078, z + 0.035],
            [0.0, 0.078, z + 0.035],
        ],
        cloth,
    );
    // The oven: a stone drum with a dome, its mouth glowing.
    let oven = [0.14, 0.0, -0.02];
    b.prism(oven, 0.045, 0.035, 8, stone, stone, FRAC_PI_8);
    b.cone([oven[0], 0.035, oven[2]], 0.048, 0.04, 8, stone, FRAC_PI_8);
    let mouth = oven[2] + 0.045 * FRAC_PI_8.cos() + 0.003;
    front(b, [0.125, 0.155], [0.004, 0.026], mouth, ember);
    // The stack rises against the left wall, above the roof.
    b.block(
        [-0.13, 0.0, -0.02],
        0.0,
        [0.04, 0.3, 0.06],
        brick,
        Some(soot),
    );
}

/// The smithy: a stone shop and, beside it in the yard, the forge with its glowing embers, its
/// tall stack and the anvil in front.
fn smithy(b: &mut Builder) {
    let (stone, roof, ends, wood, iron, ember, soot, floor) = (
        b.color("rock_mid"),
        b.color("roof_dark"),
        b.color("wood_mid"),
        b.color("wood_dark"),
        b.color("rock_dark"),
        b.color("lava_hot"),
        b.color("ash_dark"),
        b.color("soil_dark"),
    );
    let shop = [0.15, 0.12, 0.17];
    let at = [-0.06, 0.0, 0.0];
    b.block(at, 0.0, shop, stone, None);
    b.gable(at, 0.0, shop, 0.085, roof, ends);
    let z = shop[2] / 2.0 + 0.004;
    door(b, [at[0], 0.0], [0.045, 0.078], z, wood);
    side_window(
        b,
        [-0.06 - shop[0] / 2.0 - 0.004, 0.0],
        0.045,
        [0.04, 0.035],
        -1.0,
    );
    b.block(
        [0.075, 0.0, 0.01],
        0.0,
        [0.13, 0.003, 0.17],
        floor,
        Some(floor),
    );
    b.block(
        [0.075, 0.0, 0.03],
        0.0,
        [0.075, 0.04, 0.07],
        iron,
        Some(ember),
    );
    b.block(
        [0.075, 0.0, -0.03],
        0.0,
        [0.055, 0.25, 0.045],
        stone,
        Some(soot),
    );
    b.block(
        [0.075, 0.12, -0.03],
        0.0,
        [0.065, 0.012, 0.055],
        iron,
        Some(iron),
    );
    b.block(
        [0.1, 0.0, 0.115],
        0.0,
        [0.024, 0.02, 0.024],
        wood,
        Some(wood),
    );
    let anvil = Frame::at([0.1, 0.0, 0.115], 1.0, 0.0, 0.0);
    let outline = [
        (-0.018, 0.02),
        (0.012, 0.02),
        (0.026, 0.032),
        (0.012, 0.037),
        (-0.018, 0.037),
    ];
    extrude(b, &anvil, &outline, -0.007, 0.007, iron);
    barrel_at(b, [0.0, 0.0, 0.12]);
    // The fire of the forge: two tongues over the coals that leap out of step with each other.
    super::disasters::flame(b, [0.068, 0.04, 0.028], 0.5, 0.1);
    super::disasters::flame(b, [0.088, 0.04, 0.042], 0.38, 0.62);
}

/// A tower mill: a whitewashed drum, a dark cap and four sails.
fn windmill(b: &mut Builder) {
    let (wall, cap, wood, sail) = (
        b.color("bone"),
        b.color("roof_dark"),
        b.color("wood_dark"),
        b.color("parchment"),
    );
    let tower = Drum::new([0.0; 3], [0.075, 0.05], 0.22, 8).twist(FRAC_PI_8);
    tower.draw(b, wall, None);
    b.cone([0.0, 0.22, 0.0], 0.066, 0.075, 8, cap, FRAC_PI_8);
    tower.panel(b, 1, [0.3, 0.7], [0.0, 0.3], wood);
    let glass = b.color("window_glass");
    tower.panel(b, 0, [0.35, 0.65], [0.5, 0.62], glass);
    tower.panel(b, 2, [0.35, 0.65], [0.5, 0.62], glass);
    let hub = [0.0, 0.19, 0.08];
    b.beam([0.0, 0.19, 0.03], hub, 0.014, wood);
    for k in 0..4 {
        // The sails turn a quarter of the way round in a loop, so the loop closes on itself.
        let a = FRAC_PI_4 + k as f32 * FRAC_PI_2 - b.phase() * FRAC_PI_2;
        let (dx, dy) = (a.cos(), a.sin());
        let at = |r: f32, side: f32, z: f32| -> Point {
            [hub[0] + dx * r - dy * side, hub[1] + dy * r + dx * side, z]
        };
        b.beam(at(0.0, 0.0, 0.082), at(0.15, 0.0, 0.082), 0.007, wood);
        card(
            b,
            &[
                at(0.035, 0.005, 0.078),
                at(0.15, 0.005, 0.078),
                at(0.15, 0.04, 0.078),
                at(0.035, 0.04, 0.078),
            ],
            sail,
        );
        b.beam(at(0.035, 0.04, 0.079), at(0.15, 0.04, 0.079), 0.004, wood);
    }
}

/// The granary: a timber store raised on posts and mushroom stones, out of reach of rats.
fn granary(b: &mut Builder) {
    let (post, stone, wall, roof, ends, wood, rung) = (
        b.color("wood_dark"),
        b.color("rock_light"),
        b.color("wood_mid"),
        b.color("thatch_mid"),
        b.color("wood_light"),
        b.color("wood_dark"),
        b.color("wood_light"),
    );
    let lift = 0.058;
    for x in [-0.07, 0.0, 0.07] {
        for z in [-0.05, 0.05] {
            b.beam([x, 0.0, z], [x, lift - 0.008, z], 0.014, post);
            b.prism([x, lift - 0.008, z], 0.017, 0.008, 6, stone, stone, 0.0);
        }
    }
    let size = [0.18, 0.09, 0.13];
    b.block([0.0, lift, 0.0], 0.0, size, wall, Some(wall));
    roof_x(b, [0.0, lift, 0.0], size, 0.08, roof, ends);
    let z = size[2] / 2.0 + 0.004;
    for y in [lift + 0.03, lift + 0.06] {
        b.beam([-0.09, y, z - 0.002], [0.09, y, z - 0.002], 0.004, wood);
    }
    door(b, [0.0, lift + 0.008], [0.04, 0.065], z, wood);
    let rail = |x: f32, t: f32| -> Point { [x, lift * t, 0.115 - 0.045 * t] };
    for x in [-0.016, 0.016] {
        b.beam(rail(x, 0.0), rail(x, 1.15), 0.006, rung);
    }
    for t in [0.3, 0.6, 0.9] {
        b.beam(rail(-0.016, t), rail(0.016, t), 0.005, rung);
    }
}

/// The farm barn: red board walls under a two-pitch (gambrel) roof, a braced double door and a
/// hay loft.
fn barn(b: &mut Builder) {
    let size = [0.26, 0.13, 0.2];
    let (wall, roof, wood, trim, hay, dark) = (
        b.color("terracotta"),
        b.color("rock_mid"),
        b.color("wood_dark"),
        b.color("bone"),
        b.color("thatch_mid"),
        b.color("soft_black"),
    );
    b.block([0.0; 3], 0.0, size, wall, None);
    gambrel(b, [0.0; 3], size, 0.12, roof, wall);
    let z = size[2] / 2.0 + 0.004;
    door(b, [0.0, 0.0], [0.1, 0.1], z, wood);
    for (x0, x1) in [(-0.05, 0.0), (0.0, 0.05)] {
        b.beam([x0, 0.004, z + 0.002], [x1, 0.096, z + 0.002], 0.006, trim);
        b.beam([x1, 0.004, z + 0.002], [x0, 0.096, z + 0.002], 0.006, trim);
    }
    b.beam(
        [-0.052, 0.1, z + 0.002],
        [0.052, 0.1, z + 0.002],
        0.006,
        trim,
    );
    front(b, [-0.028, 0.028], [0.15, 0.2], z, dark);
    front(b, [-0.024, 0.024], [0.15, 0.172], z + 0.002, hay);
    side_window(b, [size[0] / 2.0 + 0.004, 0.0], 0.06, [0.05, 0.035], 1.0);
}

/// The fishers' hut: a small thatched cabin on a deck on stilts, a ladder to the water and nets
/// hung to dry.
fn fishing_hut(b: &mut Builder) {
    let (stilt, deck, plank, wall, roof, ends, wood, net) = (
        b.color("wood_dark"),
        b.color("wood_mid"),
        b.color("wood_light"),
        b.color("wood_mid"),
        b.color("thatch_mid"),
        b.color("thatch_dark"),
        b.color("wood_dark"),
        b.color("dust"),
    );
    let lift = 0.06;
    for x in [-0.085, 0.0, 0.085] {
        for z in [-0.07, 0.07] {
            b.beam([x, 0.0, z], [x, lift, z], 0.012, stilt);
        }
    }
    b.block(
        [0.0, lift, 0.0],
        0.0,
        [0.21, 0.012, 0.17],
        deck,
        Some(plank),
    );
    let floor = lift + 0.012;
    let hut = [0.12, 0.08, 0.1];
    let at = [-0.025, floor, -0.02];
    b.block(at, 0.0, hut, wall, None);
    b.gable(at, 0.0, hut, 0.07, roof, ends);
    let z = at[2] + hut[2] / 2.0 + 0.004;
    door(b, [at[0], floor], [0.03, 0.058], z, wood);
    // The net rack at the front corner.
    for x in [0.045, 0.095] {
        b.beam([x, floor, 0.07], [x, floor + 0.075, 0.07], 0.006, stilt);
    }
    b.beam(
        [0.04, floor + 0.072, 0.07],
        [0.1, floor + 0.072, 0.07],
        0.005,
        stilt,
    );
    card(
        b,
        &[
            [0.048, floor + 0.07, 0.07],
            [0.092, floor + 0.07, 0.07],
            [0.088, floor + 0.02, 0.07],
            [0.052, floor + 0.02, 0.07],
        ],
        net,
    );
    for x in [-0.075, -0.055] {
        b.beam([x, 0.0, 0.09], [x, floor + 0.01, 0.09], 0.005, plank);
    }
    for y in [0.015, 0.035, 0.055] {
        b.beam([-0.075, y, 0.09], [-0.055, y, 0.09], 0.004, plank);
    }
}

/// The lighthouse: a striped tower on a rock base, a gallery and a lantern of pale gold.
fn lighthouse(b: &mut Builder) {
    let (rock, top_rock, white, red, iron, lamp, cap, wood, dark) = (
        b.color("rock_mid"),
        b.color("rock_dark"),
        b.color("bone"),
        b.color("terracotta"),
        b.color("rock_dark"),
        b.color("pale_gold"),
        b.color("roof_dark"),
        b.color("wood_dark"),
        b.color("soft_black"),
    );
    Drum::new([0.0; 3], [0.09, 0.078], 0.03, 8)
        .twist(FRAC_PI_8)
        .draw(b, rock, Some(top_rock));
    let (foot, head) = (0.03, 0.35);
    let bands = 4;
    let radius = |t: f32| 0.058 + (0.036 - 0.058) * t;
    for k in 0..bands {
        let (t0, t1) = (k as f32 / bands as f32, (k + 1) as f32 / bands as f32);
        let y0 = foot + (head - foot) * t0;
        let band = Drum::new(
            [0.0, y0, 0.0],
            [radius(t0), radius(t1)],
            (head - foot) / 4.0,
            8,
        )
        .twist(FRAC_PI_8);
        band.draw(b, if k % 2 == 0 { white } else { red }, None);
        match k {
            0 => band.panel(b, 1, [0.25, 0.75], [0.0, 0.55], wood),
            1 | 2 => band.panel(b, 1, [0.38, 0.62], [0.4, 0.7], dark),
            _ => {}
        }
    }
    b.prism([0.0, head, 0.0], 0.052, 0.012, 8, iron, iron, FRAC_PI_8);
    b.prism(
        [0.0, head + 0.012, 0.0],
        0.03,
        0.045,
        8,
        lamp,
        lamp,
        FRAC_PI_8,
    );
    b.cone([0.0, head + 0.057, 0.0], 0.04, 0.04, 8, cap, FRAC_PI_8);
    b.beam(
        [0.0, head + 0.09, 0.0],
        [0.0, head + 0.115, 0.0],
        0.005,
        iron,
    );
}

/// The watchtower: four leaning timber legs braced crosswise, an open platform with a parapet, a
/// ladder and a banner.
fn watchtower(b: &mut Builder) {
    let (leg, brace, deck, rail, flag) = (
        b.color("wood_dark"),
        b.color("wood_mid"),
        b.color("wood_mid"),
        b.color("wood_light"),
        b.color("cloth_madder"),
    );
    let top = 0.28;
    let at = |sx: f32, sz: f32, y: f32| -> Point {
        let r = 0.07 + (0.042 - 0.07) * y / top;
        [sx * r, y, sz * r]
    };
    let corners = [(-1.0, 1.0), (1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)];
    for &(sx, sz) in &corners {
        b.beam(at(sx, sz, 0.0), at(sx, sz, top), 0.013, leg);
    }
    for k in 0..4 {
        let (ax, az) = corners[k];
        let (bx, bz) = corners[(k + 1) % 4];
        for (y0, y1) in [(0.02, 0.14), (0.14, 0.26)] {
            b.beam(at(ax, az, y0), at(bx, bz, y1), 0.006, brace);
            b.beam(at(bx, bz, y0), at(ax, az, y1), 0.006, brace);
        }
    }
    b.block([0.0, top, 0.0], 0.0, [0.12, 0.012, 0.12], deck, Some(rail));
    let wall = top + 0.012;
    for z in [-0.055, 0.055] {
        b.block([0.0, wall, z], 0.0, [0.12, 0.035, 0.01], rail, Some(rail));
    }
    for x in [-0.055, 0.055] {
        b.block([x, wall, 0.0], 0.0, [0.01, 0.035, 0.1], rail, Some(rail));
    }
    let pole = [0.05, wall + 0.035, -0.05];
    b.beam(pole, [pole[0], pole[1] + 0.09, pole[2]], 0.005, leg);
    card(
        b,
        &[
            [pole[0], pole[1] + 0.088, pole[2]],
            [pole[0] - 0.065, pole[1] + 0.07, pole[2]],
            [pole[0], pole[1] + 0.05, pole[2]],
        ],
        flag,
    );
    let ladder = |x: f32, t: f32| -> Point { [x, top * t, 0.11 - 0.045 * t] };
    for x in [-0.014, 0.014] {
        b.beam(ladder(x, 0.0), ladder(x, 1.08), 0.005, rail);
    }
    for k in 1..6 {
        let t = k as f32 / 6.0;
        b.beam(ladder(-0.014, t), ladder(0.014, t), 0.004, rail);
    }
}

/// A house being built: a stone footing, the timber frame and rafters, the stone walls just begun, a
/// ladder and planks waiting.
fn construction(b: &mut Builder) {
    let (stone, footing, timber, rafter, wall, plank) = (
        b.color("rock_mid"),
        b.color("rock_light"),
        b.color("wood_light"),
        b.color("wood_mid"),
        b.color("rock_light"),
        b.color("wood_light"),
    );
    let (w, d, h, rise) = (0.11, 0.08, 0.13, 0.1);
    let earth = b.color("soil_dark");
    b.block([0.0; 3], 0.0, [0.2, 0.004, 0.14], earth, Some(earth));
    for z in [-d, d] {
        b.block([0.0, 0.0, z], 0.0, [0.24, 0.02, 0.02], stone, Some(footing));
    }
    for x in [-w, w] {
        b.block([x, 0.0, 0.0], 0.0, [0.02, 0.02, 0.14], stone, Some(footing));
    }
    for x in [-w, 0.0, w] {
        for z in [-d, d] {
            b.beam([x, 0.02, z], [x, h, z], 0.012, timber);
        }
    }
    for z in [-d, d] {
        b.beam([-w - 0.006, h, z], [w + 0.006, h, z], 0.011, timber);
    }
    for x in [-w, w] {
        b.beam([x, h, -d - 0.006], [x, h, d + 0.006], 0.011, timber);
        b.beam([x, 0.02, -d], [x, h, 0.0], 0.007, rafter);
    }
    for z in [-d, 0.0, d] {
        for x in [-w, w] {
            b.beam([x, h, z], [0.0, h + rise, z], 0.009, rafter);
        }
    }
    b.beam(
        [0.0, h + rise, -d - 0.01],
        [0.0, h + rise, d + 0.01],
        0.01,
        rafter,
    );
    b.block([0.0, 0.02, -d], 0.0, [0.21, 0.05, 0.014], wall, Some(stone));
    b.block(
        [-w, 0.02, -0.01],
        0.0,
        [0.014, 0.03, 0.13],
        wall,
        Some(stone),
    );
    let ladder = |x: f32, t: f32| -> Point { [x, 0.15 * t, 0.15 - 0.06 * t] };
    for x in [0.05, 0.078] {
        b.beam(ladder(x, 0.0), ladder(x, 1.0), 0.005, rafter);
    }
    for k in 1..5 {
        let t = k as f32 / 5.0;
        b.beam(ladder(0.05, t), ladder(0.078, t), 0.004, rafter);
    }
    for (k, yaw) in [0.05, -0.08, 0.12].into_iter().enumerate() {
        let y = k as f32 * 0.007;
        b.block(
            [-0.07, y, 0.125],
            yaw,
            [0.1, 0.007, 0.024],
            plank,
            Some(plank),
        );
    }
}

/// A ruined house: broken stone walls with gaps where the door and a window were, fallen
/// charred beams and rubble.
fn ruin(b: &mut Builder) {
    let (stone, broken, floor, beam, rubble) = (
        b.color("rock_light"),
        b.color("rock_mid"),
        b.color("soil_mid"),
        b.color("ash_dark"),
        b.color("rock_mid"),
    );
    b.block([0.0; 3], 0.0, [0.24, 0.006, 0.18], floor, Some(floor));
    let t = 0.018;
    let (w, d) = (0.12, 0.09);
    // Pieces of wall along x at the back and the front: (from, to, height).
    for (z, pieces) in [
        (
            -d + t / 2.0,
            [(-w, -0.03, 0.11), (-0.03, 0.05, 0.07), (0.05, w, 0.125)],
        ),
        (
            d - t / 2.0,
            [(-w, -0.065, 0.075), (-0.01, 0.05, 0.035), (0.05, w, 0.06)],
        ),
    ] {
        for (x0, x1, h) in pieces {
            let at = [(x0 + x1) / 2.0, 0.0, z];
            b.block(at, 0.0, [x1 - x0, h, t], stone, Some(broken));
        }
    }
    // Pieces along z on the left and right, between the back and front walls.
    let inner = d - t;
    for (x, pieces) in [
        (
            -w + t / 2.0,
            [
                (-inner, -0.01, 0.1),
                (-0.01, 0.035, 0.05),
                (0.035, inner, 0.03),
            ],
        ),
        (
            w - t / 2.0,
            [
                (-inner, 0.0, 0.09),
                (0.0, 0.035, 0.012),
                (0.035, inner, 0.045),
            ],
        ),
    ] {
        for (z0, z1, h) in pieces {
            let at = [x, 0.0, (z0 + z1) / 2.0];
            b.block(at, 0.0, [t, h, z1 - z0], stone, Some(broken));
        }
    }
    b.beam([-0.1, 0.105, -0.07], [0.05, 0.008, 0.03], 0.012, beam);
    b.beam([0.09, 0.006, 0.05], [0.0, 0.006, -0.04], 0.011, beam);
    for (x, z, s, yaw) in [
        (0.03, 0.0, 0.026, 0.4),
        (-0.05, -0.03, 0.03, 1.1),
        (0.07, -0.05, 0.02, 0.2),
        (-0.03, 0.115, 0.022, 0.7),
        (0.15, 0.03, 0.024, 0.9),
        (0.02, 0.11, 0.016, 0.3),
    ] {
        b.block([x, 0.0, z], yaw, [s, s * 0.6, s], rubble, Some(stone));
    }
}

// Shapes shared by the kit's buildings, nature and objects.

pub(crate) type Color = [f32; 4];

/// A flat rectangle on the plane z = `z`, facing +z: doors, windows and signs on a front wall.
pub(crate) fn front(b: &mut Builder, x: [f32; 2], y: [f32; 2], z: f32, color: Color) {
    b.face(
        &[
            [x[0], y[0], z],
            [x[1], y[0], z],
            [x[1], y[1], z],
            [x[0], y[1], z],
        ],
        color,
        [(x[0] + x[1]) / 2.0, (y[0] + y[1]) / 2.0, z - 1.0],
    );
}

/// The same on the plane x = `x`, facing +x (`facing` 1) or -x (`facing` -1).
pub(crate) fn flank(b: &mut Builder, x: f32, z: [f32; 2], y: [f32; 2], facing: f32, color: Color) {
    b.face(
        &[
            [x, y[0], z[0]],
            [x, y[0], z[1]],
            [x, y[1], z[1]],
            [x, y[1], z[0]],
        ],
        color,
        [x - facing, (y[0] + y[1]) / 2.0, (z[0] + z[1]) / 2.0],
    );
}

/// A door on a front wall: `at` is the middle of its sill. It has a frame a tone lighter than
/// its boards, the seam between two boards, a brass handle and, on a tall door, a lintel.
pub(crate) fn door(b: &mut Builder, at: [f32; 2], size: [f32; 2], z: f32, color: Color) {
    let [x, y] = at;
    let (w, h) = (size[0] / 2.0, size[1]);
    let (frame, seam, handle) = (b.tint(color), b.shade(color), b.color("brass"));
    let rim = (size[0] * 0.12).clamp(0.003, 0.008);
    front(b, [x - w - rim, x + w + rim], [y, y + h + rim], z, frame);
    front(b, [x - w, x + w], [y, y + h], z + 0.0015, color);
    if size[0] > 0.03 {
        front(
            b,
            [x - rim * 0.25, x + rim * 0.25],
            [y, y + h],
            z + 0.003,
            seam,
        );
        let grip = rim * 0.6;
        front(
            b,
            [x + w * 0.45, x + w * 0.45 + grip],
            [y + h * 0.45, y + h * 0.45 + grip],
            z + 0.003,
            handle,
        );
    }
}

/// A window on a front wall: a dark frame, glass in two tones with a cross of glazing bars, a
/// stone sill that stands out from the wall and, when it is wide enough, a shutter on each side.
/// `at` is the middle of its sill.
pub(crate) fn window(b: &mut Builder, at: [f32; 2], size: [f32; 2], z: f32) {
    let (frame, glass, low, sill, shutter) = (
        b.color("wood_dark"),
        b.color("window_glass"),
        b.color("window_glass_lo"),
        b.color("rock_light"),
        b.color("wood_mid"),
    );
    let ([x, y], w, h, rim) = (at, size[0] / 2.0, size[1], 0.005);
    front(
        b,
        [x - w - rim, x + w + rim],
        [y - rim, y + h + rim],
        z,
        frame,
    );
    // The upper pane catches the sky; the lower one is in the shade of the room.
    front(b, [x - w, x + w], [y + h * 0.45, y + h], z + 0.002, glass);
    front(b, [x - w, x + w], [y, y + h * 0.45], z + 0.002, low);
    let bar = rim * 0.45;
    front(b, [x - bar, x + bar], [y, y + h], z + 0.003, frame);
    front(
        b,
        [x - w, x + w],
        [y + h * 0.45 - bar, y + h * 0.45 + bar],
        z + 0.003,
        frame,
    );
    let ledge = [size[0] + rim * 4.0, rim * 1.2, 0.012];
    b.block([x, y - rim * 2.2, z + 0.004], 0.0, ledge, sill, Some(sill));
    if size[0] >= 0.04 {
        for side in [-1.0, 1.0] {
            let inner = x + side * (w + rim);
            let outer = inner + side * w * 0.7;
            front(
                b,
                [inner.min(outer), inner.max(outer)],
                [y - rim, y + h + rim],
                z + 0.001,
                shutter,
            );
        }
    }
}

/// A window on a side wall at `at` (x, z), facing `facing` along x: the same frame, two-tone
/// glass, glazing bars and sill as on a front wall.
pub(crate) fn side_window(b: &mut Builder, at: [f32; 2], y: f32, size: [f32; 2], facing: f32) {
    let (frame, glass, low, sill) = (
        b.color("wood_dark"),
        b.color("window_glass"),
        b.color("window_glass_lo"),
        b.color("rock_light"),
    );
    let ([x, z], w, h, rim) = (at, size[0] / 2.0, size[1], 0.005);
    flank(
        b,
        x,
        [z - w - rim, z + w + rim],
        [y - rim, y + h + rim],
        facing,
        frame,
    );
    let pane = x + facing * 0.002;
    flank(
        b,
        pane,
        [z - w, z + w],
        [y + h * 0.45, y + h],
        facing,
        glass,
    );
    flank(b, pane, [z - w, z + w], [y, y + h * 0.45], facing, low);
    let (bars, bar) = (x + facing * 0.003, rim * 0.45);
    flank(b, bars, [z - bar, z + bar], [y, y + h], facing, frame);
    flank(
        b,
        bars,
        [z - w, z + w],
        [y + h * 0.45 - bar, y + h * 0.45 + bar],
        facing,
        frame,
    );
    let ledge = [0.012, rim * 1.2, size[0] + rim * 4.0];
    b.block(
        [x + facing * 0.004, y - rim * 2.2, z],
        0.0,
        ledge,
        sill,
        Some(sill),
    );
}

/// A stone chimney from `at` (inside the roof) up to `top`: a shaft, a wider cap a tone lighter
/// and the sooty mouth.
fn chimney(b: &mut Builder, at: Point, top: f32) {
    let (stone, soot) = (b.color("rock_mid"), b.color("ash_dark"));
    let cap = b.tint(stone);
    b.block(
        at,
        0.0,
        [0.032, top - at[1] - 0.012, 0.032],
        stone,
        Some(stone),
    );
    b.block(
        [at[0], top - 0.012, at[2]],
        0.0,
        [0.042, 0.012, 0.042],
        cap,
        Some(cap),
    );
    b.block(
        [at[0], top, at[2]],
        0.0,
        [0.024, 0.002, 0.024],
        soot,
        Some(soot),
    );
    // A lit hearth: when the model moves, a wisp of smoke climbs from the chimney. At rest it
    // has none, so a town can light its own hearths one by one (`life`).
    if b.step.is_some() {
        super::disasters::smoke(b, [at[0], top + 0.004, at[2]], 3, 0.42);
    }
}

/// A gable roof whose ridge runs along x, over a `size` block: the long side faces the street.
pub(crate) fn roof_x(b: &mut Builder, at: Point, size: Point, rise: f32, roof: Color, ends: Color) {
    b.gable(at, FRAC_PI_2, [size[2], size[1], size[0]], rise, roof, ends);
}

/// A hipped roof over a `size` block, ridge along x, with the same eaves as `gable`.
pub(crate) fn hip(b: &mut Builder, at: Point, size: Point, rise: f32, roof: Color) {
    let (w, h, d) = (size[0] / 2.0 + 0.02, size[1], size[2] / 2.0 + 0.02);
    let ridge = (w - d).max(0.0);
    let p = |x: f32, y: f32, z: f32| -> Point { [at[0] + x, at[1] + y, at[2] + z] };
    let inside = p(0.0, h + rise / 3.0, 0.0);
    let top = h + rise;
    for side in [-1.0, 1.0] {
        b.face(
            &[
                p(-w, h, side * d),
                p(w, h, side * d),
                p(ridge, top, 0.0),
                p(-ridge, top, 0.0),
            ],
            roof,
            inside,
        );
        b.face(
            &[
                p(side * w, h, -d),
                p(side * w, h, d),
                p(side * ridge, top, 0.0),
            ],
            roof,
            inside,
        );
    }
}

/// A two-pitch barn roof over a `size` block, ridge along z: steep low slopes, flat high ones.
fn gambrel(b: &mut Builder, at: Point, size: Point, rise: f32, roof: Color, ends: Color) {
    let (h, d) = (size[1], size[2] / 2.0 + 0.015);
    let profile = |w: f32| -> [(f32, f32); 5] {
        [
            (-w, h),
            (-0.62 * w, h + 0.68 * rise),
            (0.0, h + rise),
            (0.62 * w, h + 0.68 * rise),
            (w, h),
        ]
    };
    let p = |x: f32, y: f32, z: f32| -> Point { [at[0] + x, at[1] + y, at[2] + z] };
    let inside = p(0.0, h + rise * 0.4, 0.0);
    let eaves = profile(size[0] / 2.0 + 0.015);
    for pair in eaves.windows(2) {
        let ((ax, ay), (bx, by)) = (pair[0], pair[1]);
        b.face(
            &[p(ax, ay, -d), p(bx, by, -d), p(bx, by, d), p(ax, ay, d)],
            roof,
            inside,
        );
    }
    let wall = profile(size[0] / 2.0);
    for z in [-size[2] / 2.0, size[2] / 2.0] {
        let end: Vec<Point> = wall.iter().map(|&(x, y)| p(x, y, z)).collect();
        b.face(&end, ends, inside);
    }
}

/// An upright drum: a prism that narrows from `radii[0]` at its foot to `radii[1]` at its top,
/// whose top may lean over by `shift` (x, z). Towers, barrels, rocks, stumps.
#[derive(Clone, Copy)]
pub(crate) struct Drum {
    at: Point,
    radii: [f32; 2],
    height: f32,
    sides: usize,
    twist: f32,
    shift: [f32; 2],
}

impl Drum {
    pub(crate) fn new(at: Point, radii: [f32; 2], height: f32, sides: usize) -> Self {
        Self {
            at,
            radii,
            height,
            sides,
            twist: 0.0,
            shift: [0.0; 2],
        }
    }

    pub(crate) fn twist(self, twist: f32) -> Self {
        Self { twist, ..self }
    }

    pub(crate) fn shift(self, shift: [f32; 2]) -> Self {
        Self { shift, ..self }
    }

    /// The corners of the ring at `t` (0 foot, 1 top).
    fn ring(&self, t: f32) -> Vec<Point> {
        let radius = self.radii[0] + (self.radii[1] - self.radii[0]) * t;
        (0..self.sides)
            .map(|k| {
                let a = self.twist + k as f32 * TAU / self.sides as f32;
                [
                    self.at[0] + self.shift[0] * t + radius * a.cos(),
                    self.at[1] + self.height * t,
                    self.at[2] + self.shift[1] * t + radius * a.sin(),
                ]
            })
            .collect()
    }

    fn middle(&self) -> Point {
        [
            self.at[0] + self.shift[0] / 2.0,
            self.at[1] + self.height / 2.0,
            self.at[2] + self.shift[1] / 2.0,
        ]
    }

    pub(crate) fn draw(&self, b: &mut Builder, walls: Color, lid: Option<Color>) {
        let (low, high) = (self.ring(0.0), self.ring(1.0));
        let inside = self.middle();
        for k in 0..self.sides {
            let n = (k + 1) % self.sides;
            b.face(&[low[k], low[n], high[n], high[k]], walls, inside);
        }
        if let Some(lid) = lid {
            b.face(&high, lid, inside);
        }
    }

    /// A panel on side `side` (a door, a window), from `u[0]` to `u[1]` across the side and
    /// from `v[0]` to `v[1]` up it, a hair in front of the wall. Side `k` faces the angle
    /// `twist + (k + 0.5) * TAU / sides`.
    pub(crate) fn panel(
        &self,
        b: &mut Builder,
        side: usize,
        u: [f32; 2],
        v: [f32; 2],
        color: Color,
    ) {
        let n = (side + 1) % self.sides;
        let (low, high) = (self.ring(0.0), self.ring(1.0));
        let lerp = |p: Point, q: Point, t: f32| [0, 1, 2].map(|i| p[i] + (q[i] - p[i]) * t);
        let at = |s: f32, t: f32| -> Point {
            lerp(lerp(low[side], low[n], s), lerp(high[side], high[n], s), t)
        };
        let corners = [
            at(u[0], v[0]),
            at(u[1], v[0]),
            at(u[1], v[1]),
            at(u[0], v[1]),
        ];
        let normal = normalize(cross(
            sub(corners[1], corners[0]),
            sub(corners[3], corners[0]),
        ));
        let axis = self.middle();
        let outward = if dot(normal, sub(corners[0], axis)) < 0.0 {
            normal.map(|c| -c)
        } else {
            normal
        };
        let lifted: Vec<Point> = corners
            .iter()
            .map(|p| [0, 1, 2].map(|i| p[i] + outward[i] * 0.003))
            .collect();
        b.face(&lifted, color, axis);
    }
}

/// A cylinder (or a prism with `sides` faces) between two points at any angle: logs, wheels,
/// axles. With 8 or 12 sides and a level axis it rests on a corner, `radius` below the axis.
pub(crate) fn cylinder(
    b: &mut Builder,
    a: Point,
    c: Point,
    radius: f32,
    sides: usize,
    walls: Color,
    ends: Option<Color>,
) {
    let along = normalize(sub(c, a));
    let up = if along[1].abs() > 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let u = normalize(cross(along, up));
    let v = cross(along, u);
    let ring = |p: Point| -> Vec<Point> {
        (0..sides)
            .map(|k| {
                let t = k as f32 * TAU / sides as f32;
                let (s, co) = t.sin_cos();
                [0, 1, 2].map(|i| p[i] + radius * (co * u[i] + s * v[i]))
            })
            .collect()
    };
    let (low, high) = (ring(a), ring(c));
    let inside = [0, 1, 2].map(|i| (a[i] + c[i]) / 2.0);
    for k in 0..sides {
        let n = (k + 1) % sides;
        b.face(&[low[k], low[n], high[n], high[k]], walls, inside);
    }
    if let Some(ends) = ends {
        b.face(&low, ends, inside);
        b.face(&high, ends, inside);
    }
}

/// A flat board from `a` to `c`, `size[0]` wide along `across` and `size[1]` thick: planks,
/// boards, oar blades, sails.
pub(crate) fn slab(
    b: &mut Builder,
    a: Point,
    c: Point,
    across: Point,
    size: [f32; 2],
    color: Color,
) {
    let along = normalize(sub(c, a));
    let lateral = sub(across, along.map(|v| v * dot(across, along)));
    let u = normalize(lateral).map(|v| v * size[0] / 2.0);
    let v = normalize(cross(along, u)).map(|v| v * size[1].max(0.002) / 2.0);
    let corner =
        |p: Point, su: f32, sv: f32| -> Point { [0, 1, 2].map(|i| p[i] + su * u[i] + sv * v[i]) };
    let signs = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    let inside = [0, 1, 2].map(|i| (a[i] + c[i]) / 2.0);
    for k in 0..4 {
        let (au, av) = signs[k];
        let (bu, bv) = signs[(k + 1) % 4];
        b.face(
            &[
                corner(a, au, av),
                corner(a, bu, bv),
                corner(c, bu, bv),
                corner(c, au, av),
            ],
            color,
            inside,
        );
    }
    for end in [a, c] {
        let cap: Vec<Point> = signs.iter().map(|&(su, sv)| corner(end, su, sv)).collect();
        b.face(&cap, color, inside);
    }
}

/// A thin sheet seen from both sides (sails, awnings, leaves, flags, nets): two faces back to
/// back, so whichever side faces the camera is drawn.
pub(crate) fn card(b: &mut Builder, points: &[Point], color: Color) {
    let normal = normalize(cross(sub(points[1], points[0]), sub(points[2], points[0])));
    let n = points.len() as f32;
    let centre = points.iter().fold([0.0; 3], |acc, p| {
        [acc[0] + p[0] / n, acc[1] + p[1] / n, acc[2] + p[2] / n]
    });
    // Each face sits a hair out on its own side, so the one facing the camera is always the
    // nearer one, whether or not back faces are culled.
    for side in [-1.0, 1.0] {
        let lifted: Vec<Point> = points
            .iter()
            .map(|p| [0, 1, 2].map(|i| p[i] + normal[i] * side * 0.0008))
            .collect();
        b.face(&lifted, color, centre);
    }
}
