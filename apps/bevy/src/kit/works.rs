//! What a town builds when it learns something new: the buildings of the techniques the
//! simulation's discovery layer gives it, from the counting house of the first book-keepers to
//! the observatory of the last era. Each is raised only where the town holds its technique
//! (`crate::yard`), so a town's skyline tells how far its knowledge has come.
use super::buildings::{card, chimney, cylinder, door, front, hip, roof_x, window, Drum};
use super::disasters::smoke;
use super::shapes::{ball, leafy};
use super::{Builder, Model, Point};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, TAU};

pub const MODELS: &[Model] = &[
    Model {
        id: "works_counting_house",
        nombre: "Contaduría",
        build: counting_house,
    },
    Model {
        id: "works_court",
        nombre: "Juzgado",
        build: court,
    },
    Model {
        id: "works_press",
        nombre: "Imprenta",
        build: press,
    },
    Model {
        id: "works_factory",
        nombre: "Fábrica de vapor",
        build: factory,
    },
    Model {
        id: "works_bank",
        nombre: "Banco",
        build: bank,
    },
    Model {
        id: "works_power",
        nombre: "Central eléctrica",
        build: power,
    },
    Model {
        id: "works_mast",
        nombre: "Emisora",
        build: mast,
    },
    Model {
        id: "works_silos",
        nombre: "Silos de abono",
        build: silos,
    },
    Model {
        id: "works_computing",
        nombre: "Centro de cálculo",
        build: computing,
    },
    Model {
        id: "works_relay",
        nombre: "Repetidor",
        build: relay,
    },
    Model {
        id: "works_warehouse",
        nombre: "Almacén del puerto",
        build: warehouse,
    },
    Model {
        id: "works_plant",
        nombre: "Planta automática",
        build: plant,
    },
    Model {
        id: "works_greenhouse",
        nombre: "Invernadero",
        build: greenhouse,
    },
    Model {
        id: "works_observatory",
        nombre: "Observatorio",
        build: observatory,
    },
];

/// A row of columns along a front wall, on a step, under an entablature.
pub(crate) fn portico(b: &mut Builder, half: f32, z: f32, high: f32, count: usize) {
    let (stone, light) = (b.color("rock_light"), b.color("bone"));
    b.block(
        [0.0, 0.0, z + 0.02],
        0.0,
        [half * 2.0 + 0.03, 0.012, 0.05],
        stone,
        Some(light),
    );
    for n in 0..count {
        let x = -half + 2.0 * half * n as f32 / (count - 1).max(1) as f32;
        Drum::new([x, 0.012, z + 0.028], [0.011, 0.009], high - 0.012, 6).draw(b, light, None);
        b.block(
            [x, high - 0.006, z + 0.028],
            0.0,
            [0.028, 0.008, 0.028],
            stone,
            Some(stone),
        );
    }
    b.block(
        [0.0, high, z + 0.02],
        0.0,
        [half * 2.0 + 0.04, 0.016, 0.05],
        stone,
        Some(light),
    );
}

/// Where the first book-keepers work: a stone house with a strong door, barred windows and a
/// sign of a coin.
fn counting_house(b: &mut Builder) {
    let size = [0.2, 0.12, 0.16];
    let (wall, roof, wood, iron, coin) = (
        b.color("parchment"),
        b.color("roof_dark"),
        b.color("wood_dark"),
        b.color("rock_dark"),
        b.color("pale_gold"),
    );
    b.block([0.0; 3], 0.0, size, wall, None);
    hip(b, [0.0; 3], size, 0.07, roof);
    let z = size[2] / 2.0 + 0.004;
    door(b, [-0.04, 0.0], [0.045, 0.078], z, wood);
    window(b, [0.045, 0.04], [0.04, 0.045], z);
    for x in [0.035, 0.045, 0.055] {
        b.beam([x, 0.042, z + 0.006], [x, 0.083, z + 0.006], 0.0026, iron);
    }
    b.beam([-0.04, 0.1, z], [-0.04, 0.1, z + 0.03], 0.004, iron);
    cylinder(
        b,
        [-0.04, 0.086, z + 0.026],
        [-0.04, 0.086, z + 0.03],
        0.012,
        8,
        coin,
        Some(coin),
    );
    // The strongbox carried out to be counted, and the ledger on its desk.
    b.block(
        [0.06, 0.0, z + 0.03],
        0.2,
        [0.03, 0.022, 0.02],
        wood,
        Some(iron),
    );
    b.block(
        [0.012, 0.0, z + 0.03],
        0.0,
        [0.03, 0.026, 0.018],
        wood,
        Some(wall),
    );
}

/// Where the written law is kept and read out: a hall behind four columns, with the scales
/// over its door.
fn court(b: &mut Builder) {
    let size = [0.26, 0.15, 0.18];
    let (wall, roof, wood, gold) = (
        b.color("bone"),
        b.color("rock_mid"),
        b.color("wood_dark"),
        b.color("pale_gold"),
    );
    b.block([0.0; 3], 0.0, size, wall, None);
    roof_x(b, [0.0; 3], size, 0.07, roof, wall);
    let z = size[2] / 2.0 + 0.004;
    door(b, [0.0, 0.012], [0.05, 0.09], z, wood);
    for x in [-0.085, 0.085] {
        window(b, [x, 0.05], [0.034, 0.06], z);
    }
    portico(b, 0.1, z, 0.13, 4);
    // The balance: a beam and two pans.
    b.beam(
        [-0.022, 0.176, z + 0.046],
        [0.022, 0.176, z + 0.046],
        0.003,
        gold,
    );
    b.beam(
        [0.0, 0.166, z + 0.046],
        [0.0, 0.184, z + 0.046],
        0.003,
        gold,
    );
    for x in [-0.02, 0.02] {
        b.prism([x, 0.164, z + 0.046], 0.007, 0.002, 6, gold, gold, 0.0);
    }
}

/// The print shop: a wide shop window, the press seen through it, and fresh sheets hung out to
/// dry that lift in the wind.
fn press(b: &mut Builder) {
    let size = [0.24, 0.12, 0.18];
    let (wall, beam, roof, wood, paper, ink, glass) = (
        b.color("aged_paper"),
        b.color("wood_dark"),
        b.color("terracotta"),
        b.color("wood_mid"),
        b.color("bone"),
        b.color("soft_black"),
        b.color("window_glass_lo"),
    );
    b.block([0.0; 3], 0.0, size, wall, None);
    b.gable([0.0; 3], 0.0, size, 0.09, roof, wood);
    let z = size[2] / 2.0 + 0.004;
    for x in [-0.118, 0.0, 0.118] {
        b.beam([x, 0.0, z], [x, size[1], z], 0.008, beam);
    }
    door(b, [-0.075, 0.0], [0.04, 0.078], z, wood);
    front(b, [0.012, 0.106], [0.03, 0.09], z, glass);
    // The press in the window: a frame and its screw.
    b.beam(
        [0.04, 0.032, z + 0.003],
        [0.04, 0.082, z + 0.003],
        0.006,
        beam,
    );
    b.beam(
        [0.078, 0.032, z + 0.003],
        [0.078, 0.082, z + 0.003],
        0.006,
        beam,
    );
    b.beam(
        [0.036, 0.08, z + 0.003],
        [0.082, 0.08, z + 0.003],
        0.006,
        beam,
    );
    b.beam(
        [0.059, 0.05, z + 0.003],
        [0.059, 0.08, z + 0.003],
        0.004,
        ink,
    );
    // Sheets on a line.
    let line = z + 0.07;
    for x in [-0.1, 0.1] {
        b.beam([x, 0.0, line], [x, 0.075, line], 0.006, wood);
    }
    b.beam([-0.1, 0.072, line], [0.1, 0.072, line], 0.002, beam);
    for n in 0..5 {
        let x = -0.076 + n as f32 * 0.038;
        let lift = 0.008 * b.wave(n as f32 * 0.21);
        card(
            b,
            &[
                [x - 0.012, 0.072, line],
                [x + 0.012, 0.072, line],
                [x + 0.012, 0.04, line + lift],
                [x - 0.012, 0.04, line + lift],
            ],
            paper,
        );
        b.beam(
            [x - 0.007, 0.062, line + 0.001],
            [x + 0.007, 0.062, line + 0.001],
            0.0016,
            ink,
        );
        b.beam(
            [x - 0.007, 0.054, line + 0.001],
            [x + 0.005, 0.054, line + 0.001],
            0.0016,
            ink,
        );
    }
}

/// The steam works: a long brick hall under a sawtooth roof, a tall stack that smokes, a
/// flywheel that turns and a heap of coal.
fn factory(b: &mut Builder) {
    let size = [0.34, 0.13, 0.2];
    let (brick, dark, roof, glass, iron, coal, band) = (
        b.color("terracotta"),
        b.color("cloth_madder_dark"),
        b.color("rock_mid"),
        b.color("window_glass_lo"),
        b.color("rock_dark"),
        b.color("soft_black"),
        b.color("bone"),
    );
    b.block([0.0; 3], 0.0, size, brick, Some(dark));
    // Three bays of north-light roof.
    for n in 0..3 {
        let x = -0.113 + n as f32 * 0.113;
        b.gable(
            [x, size[1], 0.0],
            FRAC_PI_2,
            [size[2], 0.0, 0.113],
            0.045,
            roof,
            dark,
        );
    }
    let z = size[2] / 2.0 + 0.004;
    door(b, [0.0, 0.0], [0.07, 0.09], z, iron);
    for x in [-0.12, -0.065, 0.065, 0.12] {
        front(b, [x - 0.017, x + 0.017], [0.04, 0.1], z, glass);
        b.beam(
            [x - 0.02, 0.1, z + 0.002],
            [x + 0.02, 0.1, z + 0.002],
            0.006,
            dark,
        );
    }
    // The stack.
    let foot = [-0.2, 0.0, -0.04];
    Drum::new(foot, [0.034, 0.03], 0.05, 8).draw(b, dark, None);
    Drum::new([foot[0], 0.05, foot[2]], [0.028, 0.02], 0.33, 8).draw(b, brick, Some(coal));
    Drum::new([foot[0], 0.34, foot[2]], [0.0215, 0.0215], 0.012, 8).draw(b, band, None);
    if b.step.is_some() {
        smoke(b, [foot[0], 0.385, foot[2]], 4, 1.1);
    }
    // The flywheel of the engine, in its housing at the gable end.
    let hub = [size[0] / 2.0 + 0.012, 0.06, 0.03];
    cylinder(
        b,
        [hub[0] - 0.006, hub[1], hub[2]],
        [hub[0] + 0.006, hub[1], hub[2]],
        0.052,
        12,
        iron,
        Some(dark),
    );
    let turn = b.phase() * TAU;
    for n in 0..3 {
        let a = turn + n as f32 * TAU / 6.0;
        let (dy, dz) = (0.045 * a.sin(), 0.045 * a.cos());
        b.beam(
            [hub[0] + 0.0075, hub[1] - dy, hub[2] - dz],
            [hub[0] + 0.0075, hub[1] + dy, hub[2] + dz],
            0.006,
            band,
        );
    }
    b.cone([0.12, 0.0, z + 0.05], 0.045, 0.035, 7, coal, 0.4);
}

/// The bank: dressed stone, a flat roof behind its cornice, columns, a brass door.
fn bank(b: &mut Builder) {
    let size = [0.24, 0.16, 0.18];
    let (stone, light, brass, glass) = (
        b.color("rock_light"),
        b.color("bone"),
        b.color("brass"),
        b.color("window_glass_lo"),
    );
    b.block([0.0; 3], 0.0, size, stone, Some(b.color("rock_mid")));
    b.block(
        [0.0, size[1], 0.0],
        0.0,
        [size[0] + 0.02, 0.014, size[2] + 0.02],
        light,
        Some(stone),
    );
    let z = size[2] / 2.0 + 0.004;
    door(b, [0.0, 0.012], [0.05, 0.095], z, brass);
    for x in [-0.08, 0.08] {
        front(b, [x - 0.015, x + 0.015], [0.04, 0.11], z, glass);
    }
    portico(b, 0.095, z, 0.14, 4);
    // A pediment with a coin in it.
    card(
        b,
        &[
            [-0.115, 0.156, z + 0.046],
            [0.115, 0.156, z + 0.046],
            [0.0, 0.2, z + 0.046],
        ],
        light,
    );
    cylinder(
        b,
        [0.0, 0.17, z + 0.046],
        [0.0, 0.17, z + 0.05],
        0.011,
        8,
        brass,
        Some(brass),
    );
}

/// The power station: a hall with two short stacks, a pylon beside it and the line that
/// leaves for the town; a lamp over the door burns day and night.
fn power(b: &mut Builder) {
    let size = [0.22, 0.14, 0.18];
    let (wall, top, iron, glass, wire, glow, band) = (
        b.color("rock_mid"),
        b.color("rock_dark"),
        b.color("rock_dark"),
        b.color("window_glass"),
        b.color("soft_black"),
        b.color("pale_gold"),
        b.color("pale_gold"),
    );
    b.block([-0.03, 0.0, 0.0], 0.0, size, wall, Some(top));
    let z = size[2] / 2.0 + 0.004;
    door(b, [-0.03, 0.0], [0.05, 0.08], z, iron);
    for x in [-0.105, 0.045] {
        front(b, [x - 0.018, x + 0.018], [0.05, 0.115], z, glass);
    }
    front(b, [-0.14, 0.08], [0.122, 0.13], z, band);
    for x in [-0.09, -0.02] {
        Drum::new([x, size[1], -0.04], [0.02, 0.016], 0.1, 8).draw(b, iron, Some(wire));
        if b.step.is_some() {
            smoke(b, [x, size[1] + 0.11, -0.04], 2, 0.5);
        }
    }
    let lit = if b.wave(0.0) > -0.6 { glow } else { top };
    ball(
        b,
        [-0.03, 0.098, z + 0.01],
        [0.007, 0.007, 0.007],
        0.0,
        [lit; 3],
    );
    // The pylon: four legs to a point, cross arms, insulators, and the wires.
    let foot = [0.14, 0.0, 0.02];
    for (dx, dz) in [(-0.03, -0.03), (0.03, -0.03), (0.03, 0.03), (-0.03, 0.03)] {
        b.beam(
            [foot[0] + dx, 0.0, foot[2] + dz],
            [foot[0], 0.3, foot[2]],
            0.006,
            iron,
        );
    }
    for y in [0.08, 0.16] {
        let half = 0.03 * (1.0 - y / 0.3);
        b.beam(
            [foot[0] - half, y, foot[2] - half],
            [foot[0] + half, y, foot[2] + half],
            0.004,
            iron,
        );
        b.beam(
            [foot[0] + half, y, foot[2] - half],
            [foot[0] - half, y, foot[2] + half],
            0.004,
            iron,
        );
    }
    for y in [0.24, 0.28] {
        b.beam(
            [foot[0], y, foot[2] - 0.05],
            [foot[0], y, foot[2] + 0.05],
            0.005,
            iron,
        );
        for dz in [-0.05, 0.05] {
            b.beam(
                [foot[0], y, foot[2] + dz],
                [foot[0], y - 0.012, foot[2] + dz],
                0.006,
                glass,
            );
        }
    }
    b.beam(
        [foot[0], 0.228, foot[2] - 0.05],
        [0.07, size[1] + 0.004, -0.02],
        0.0016,
        wire,
    );
    b.beam(
        [foot[0], 0.228, foot[2] + 0.05],
        [0.07, size[1] + 0.004, 0.03],
        0.0016,
        wire,
    );
}

/// The broadcasting station: a hut and a lattice mast held by guy wires, a red light at its
/// top that goes on and off.
fn mast(b: &mut Builder) {
    let (wall, roof, iron, wire, red, dark) = (
        b.color("plaster_shadow"),
        b.color("rock_mid"),
        b.color("rock_light"),
        b.color("soft_black"),
        b.color("lava_hot"),
        b.color("cloth_madder_dark"),
    );
    b.block([-0.09, 0.0, 0.03], 0.0, [0.1, 0.06, 0.09], wall, Some(roof));
    front(
        b,
        [-0.105, -0.085],
        [0.0, 0.045],
        0.079,
        b.color("wood_dark"),
    );
    // Just under the lighthouse, which stays the tallest thing a town builds.
    let tall = 0.4;
    for (dx, dz) in [(-0.03, -0.03), (0.03, -0.03), (0.03, 0.03), (-0.03, 0.03)] {
        b.beam([dx, 0.0, dz], [dx * 0.15, tall, dz * 0.15], 0.006, iron);
    }
    for n in 1..8 {
        let y = tall * n as f32 / 8.0;
        let half = 0.03 * (1.0 - 0.85 * y / tall);
        let paint = if n % 2 == 0 { red } else { iron };
        b.beam([-half, y, -half], [half, y, half], 0.004, paint);
        b.beam([half, y, -half], [-half, y, half], 0.004, paint);
    }
    for (dx, dz) in [(0.2, 0.0), (-0.1, 0.17), (-0.1, -0.17)] {
        b.beam([dx, 0.0, dz], [0.0, tall * 0.72, 0.0], 0.0014, wire);
        b.block([dx, 0.0, dz], 0.0, [0.014, 0.008, 0.014], roof, Some(roof));
    }
    b.beam([0.0, tall, 0.0], [0.0, tall + 0.05, 0.0], 0.003, iron);
    let lit = if b.wave(0.0) > 0.0 { red } else { dark };
    ball(
        b,
        [0.0, tall + 0.055, 0.0],
        [0.007, 0.007, 0.007],
        0.0,
        [lit; 3],
    );
}

/// Fertilizer silos: three tall drums with conical caps, a ladder and the pipe that fills them.
fn silos(b: &mut Builder) {
    let (shell, cap, band, iron, shed, roof) = (
        b.color("rock_light"),
        b.color("rock_mid"),
        b.color("rock_dark"),
        b.color("rock_dark"),
        b.color("wood_mid"),
        b.color("roof_dark"),
    );
    for (n, x) in [-0.11, 0.0, 0.11].into_iter().enumerate() {
        let high = 0.24 + 0.02 * (n % 2) as f32;
        Drum::new([x, 0.0, -0.02], [0.05, 0.05], high, 10).draw(b, shell, None);
        b.cone([x, high, -0.02], 0.054, 0.045, 10, cap, 0.0);
        for y in [0.06, 0.14, 0.21] {
            Drum::new([x, y, -0.02], [0.0508, 0.0508], 0.005, 10).draw(b, band, None);
        }
    }
    b.beam([-0.11, 0.29, -0.02], [0.11, 0.3, -0.02], 0.008, iron);
    for y in 0..9 {
        let h = 0.02 + y as f32 * 0.026;
        b.beam([-0.012, h, 0.032], [0.012, h, 0.032], 0.003, iron);
    }
    for x in [-0.012, 0.012] {
        b.beam([x, 0.0, 0.032], [x, 0.25, 0.032], 0.003, iron);
    }
    b.block([0.14, 0.0, 0.07], 0.0, [0.08, 0.06, 0.07], shed, None);
    b.gable([0.14, 0.0, 0.07], 0.0, [0.08, 0.06, 0.07], 0.03, roof, shed);
    for (x, z) in [(-0.13, 0.08), (-0.1, 0.1)] {
        ball(
            b,
            [x, 0.012, z],
            [0.02, 0.013, 0.015],
            0.0,
            [
                b.color("dust"),
                b.color("aged_paper"),
                b.color("aged_paper"),
            ],
        );
    }
}

/// The computing centre: a low, wide, windowless block with a band of glass, machines on the
/// roof, and a row of lights that run along its front.
fn computing(b: &mut Builder) {
    let size = [0.32, 0.1, 0.2];
    let (wall, top, glass, vent, on, off, door_color) = (
        b.color("plaster_shadow"),
        b.color("rock_light"),
        b.color("window_glass"),
        b.color("rock_mid"),
        b.color("water_foam"),
        b.color("muted_blue"),
        b.color("rock_dark"),
    );
    b.block([0.0; 3], 0.0, size, wall, Some(top));
    let z = size[2] / 2.0 + 0.004;
    front(b, [-0.15, 0.15], [0.062, 0.082], z, glass);
    door(b, [0.0, 0.0], [0.045, 0.056], z, door_color);
    let running = (b.phase() * 8.0) as usize;
    for n in 0..8 {
        let x = -0.14 + n as f32 * 0.04;
        let lit = if n == running % 8 || n == (running + 4) % 8 {
            on
        } else {
            off
        };
        front(b, [x - 0.008, x + 0.008], [0.088, 0.094], z + 0.001, lit);
    }
    for (x, pz) in [(-0.09, -0.03), (0.02, 0.03), (0.11, -0.04)] {
        b.block([x, size[1], pz], 0.0, [0.06, 0.03, 0.05], vent, Some(top));
        let spin = b.phase() * TAU;
        b.beam(
            [
                x - 0.02 * spin.cos(),
                size[1] + 0.031,
                pz - 0.02 * spin.sin(),
            ],
            [
                x + 0.02 * spin.cos(),
                size[1] + 0.031,
                pz + 0.02 * spin.sin(),
            ],
            0.006,
            door_color,
        );
    }
}

/// The relay: a concrete tower hung with dishes that look to the other towns, a hut at its
/// foot and a light on top.
fn relay(b: &mut Builder) {
    let (tower, band, dish, back, red, dark, hut, roof) = (
        b.color("rock_light"),
        b.color("rock_mid"),
        b.color("bone"),
        b.color("rock_mid"),
        b.color("lava_hot"),
        b.color("cloth_madder_dark"),
        b.color("plaster_shadow"),
        b.color("rock_dark"),
    );
    Drum::new([0.0; 3], [0.032, 0.022], 0.34, 8).draw(b, tower, Some(band));
    Drum::new([0.0, 0.26, 0.0], [0.05, 0.05], 0.012, 8).draw(b, band, Some(band));
    for (n, a) in [0.4_f32, 2.3, 4.4].into_iter().enumerate() {
        let y = 0.2 + 0.045 * n as f32;
        let (dx, dz) = (a.cos(), a.sin());
        let centre = [0.036 * dx, y, 0.036 * dz];
        let rim: Vec<Point> = (0..8)
            .map(|k| {
                let t = k as f32 * TAU / 8.0;
                [
                    centre[0] + 0.02 * dx - 0.03 * dz * t.cos(),
                    y + 0.03 * t.sin(),
                    centre[2] + 0.02 * dz + 0.03 * dx * t.cos(),
                ]
            })
            .collect();
        for k in 0..8 {
            b.face(
                &[rim[k], rim[(k + 1) % 8], centre],
                if k % 2 == 0 { dish } else { back },
                [centre[0] + dx, y, centre[2] + dz],
            );
            b.face(&[rim[(k + 1) % 8], rim[k], centre], back, [0.0, y, 0.0]);
        }
    }
    b.beam([0.0, 0.34, 0.0], [0.0, 0.4, 0.0], 0.004, band);
    let lit = if b.wave(0.3) > 0.0 { red } else { dark };
    ball(b, [0.0, 0.405, 0.0], [0.007, 0.007, 0.007], 0.0, [lit; 3]);
    b.block([0.09, 0.0, 0.03], 0.0, [0.09, 0.055, 0.08], hut, Some(roof));
    front(b, [0.075, 0.1], [0.0, 0.042], 0.074, roof);
}

/// The port's warehouse: a great shed, its doors open on stacked crates, and a crane whose
/// load swings on its rope.
fn warehouse(b: &mut Builder) {
    let size = [0.34, 0.13, 0.22];
    let (wall, roof, wood, dark, crate_wood, rope, iron) = (
        b.color("wood_mid"),
        b.color("rock_mid"),
        b.color("wood_dark"),
        b.color("soft_black"),
        b.color("wood_light"),
        b.color("thatch_dark"),
        b.color("rock_dark"),
    );
    b.block([-0.04, 0.0, 0.0], 0.0, size, wall, None);
    roof_x(b, [-0.04, 0.0, 0.0], size, 0.08, roof, wall);
    let z = size[2] / 2.0 + 0.004;
    front(b, [-0.11, 0.03], [0.0, 0.1], z, dark);
    for (x, y, side) in [
        (-0.085, 0.0, 0.034),
        (-0.045, 0.0, 0.03),
        (-0.068, 0.034, 0.028),
        (-0.005, 0.0, 0.032),
    ] {
        b.block(
            [x, y, z + 0.004],
            0.0,
            [side, side, 0.004],
            crate_wood,
            Some(wall),
        );
    }
    for x in [-0.115, 0.035] {
        b.beam([x, 0.0, z + 0.002], [x, 0.105, z + 0.002], 0.008, wood);
    }
    // The crane: a post, a jib and its stay, the rope and the crate on it.
    let foot = [0.19, 0.0, 0.08];
    b.beam(foot, [foot[0], 0.24, foot[2]], 0.012, wood);
    let tip = [foot[0] - 0.02, 0.26, foot[2] + 0.13];
    b.beam([foot[0], 0.14, foot[2]], tip, 0.008, wood);
    b.beam([foot[0], 0.24, foot[2]], tip, 0.003, rope);
    let swing = 0.014 * b.wave(0.0);
    let load = [tip[0] + swing, 0.09, tip[2]];
    b.beam(tip, [load[0], load[1] + 0.03, load[2]], 0.002, rope);
    b.block(
        [load[0], load[1], load[2]],
        0.3,
        [0.032, 0.03, 0.032],
        crate_wood,
        Some(wall),
    );
    b.beam(
        [foot[0] - 0.03, 0.0, foot[2]],
        [foot[0] + 0.03, 0.0, foot[2]],
        0.014,
        iron,
    );
    super::props::barrel_at(b, [0.1, 0.0, z + 0.05]);
}

/// The automatic plant: a clean hall, a conveyor that carries boxes out of it, and an arm
/// that lifts them with nobody at it.
fn plant(b: &mut Builder) {
    let size = [0.28, 0.13, 0.2];
    let (wall, top, glass, belt, iron, arm, box_color, light) = (
        b.color("rock_light"),
        b.color("plaster_shadow"),
        b.color("window_glass"),
        b.color("soft_black"),
        b.color("rock_dark"),
        b.color("pale_gold"),
        b.color("wood_light"),
        b.color("water_foam"),
    );
    b.block([-0.04, 0.0, -0.02], 0.0, size, wall, Some(top));
    let z = -0.02 + size[2] / 2.0 + 0.004;
    front(b, [-0.16, 0.08], [0.085, 0.105], z, glass);
    front(b, [-0.02, 0.05], [0.0, 0.05], z, belt);
    for x in [-0.12, -0.04, 0.04] {
        b.block([x, size[1], -0.02], 0.0, [0.03, 0.02, 0.1], top, Some(wall));
    }
    // The conveyor, out of the door and along the front.
    b.block(
        [0.06, 0.03, z + 0.035],
        0.0,
        [0.2, 0.006, 0.03],
        belt,
        Some(belt),
    );
    for x in [-0.03, 0.06, 0.15] {
        b.beam([x, 0.0, z + 0.035], [x, 0.03, z + 0.035], 0.006, iron);
    }
    let along = b.phase();
    for n in 0..3 {
        let x = -0.03 + 0.18 * ((along + n as f32 / 3.0) % 1.0);
        b.block(
            [x, 0.036, z + 0.035],
            0.0,
            [0.02, 0.018, 0.02],
            box_color,
            Some(box_color),
        );
    }
    // The arm: a base, two limbs and a grip, dipping to the belt and back.
    let base = [0.16, 0.0, z + 0.075];
    Drum::new(base, [0.018, 0.014], 0.03, 8).draw(b, iron, Some(arm));
    let reach = 0.5 + 0.5 * b.wave(0.0);
    let elbow = [base[0] - 0.02, 0.1 - 0.02 * reach, base[2]];
    let hand = [base[0] - 0.045, 0.085 - 0.035 * reach, base[2] - 0.03];
    b.beam([base[0], 0.03, base[2]], elbow, 0.01, arm);
    b.beam(elbow, hand, 0.008, arm);
    b.beam(hand, [hand[0], hand[1] - 0.012, hand[2]], 0.012, iron);
    let lit = if b.wave(0.5) > 0.0 { light } else { glass };
    ball(
        b,
        [-0.04, size[1] + 0.006, z - 0.006],
        [0.006, 0.006, 0.006],
        0.0,
        [lit; 3],
    );
}

/// The greenhouse: glass on a low wall under a glass roof, white glazing bars, and beds of
/// seedlings set out in front of it.
fn greenhouse(b: &mut Builder) {
    let size = [0.28, 0.08, 0.16];
    let (base, glass, pane, bar, soil, leaf) = (
        b.color("rock_light"),
        b.color("window_glass"),
        b.color("water_foam"),
        b.color("bone"),
        b.color("soil_dark"),
        b.color("leaf_light"),
    );
    b.block(
        [0.0; 3],
        0.0,
        [size[0] + 0.01, 0.02, size[2] + 0.01],
        base,
        Some(base),
    );
    b.block([0.0, 0.02, 0.0], 0.0, size, glass, None);
    b.gable([0.0, 0.02, 0.0], 0.0, size, 0.06, pane, glass);
    let z = size[2] / 2.0 + 0.003;
    for n in 0..8 {
        let x = -size[0] / 2.0 + size[0] * n as f32 / 7.0;
        b.beam([x, 0.02, z], [x, 0.1, z], 0.004, bar);
    }
    b.beam(
        [-size[0] / 2.0, 0.1, z],
        [size[0] / 2.0, 0.1, z],
        0.005,
        bar,
    );
    b.beam(
        [-size[0] / 2.0, 0.062, z],
        [size[0] / 2.0, 0.062, z],
        0.003,
        bar,
    );
    front(b, [-0.018, 0.018], [0.02, 0.075], z + 0.001, bar);
    front(b, [-0.014, 0.014], [0.024, 0.071], z + 0.002, glass);
    // What grows inside shows green through the glass.
    let green = [b.shade(leaf), leaf, b.tint(leaf)];
    for x in [-0.09, -0.03, 0.05, 0.1] {
        leafy(
            b,
            [x, 0.05, z - 0.004],
            [0.022, 0.02, 0.004],
            x * 30.0,
            green,
        );
    }
    for bed in 0..2 {
        let pz = z + 0.05 + bed as f32 * 0.045;
        b.block([0.0, 0.0, pz], 0.0, [0.24, 0.008, 0.03], soil, Some(soil));
        for n in 0..7 {
            let x = -0.1 + n as f32 * 0.033;
            leafy(b, [x, 0.016, pz], [0.01, 0.009, 0.01], n as f32, green);
        }
    }
}

/// The observatory of the last era: a round hall under a dome, the slit open and the
/// instrument looking out of it, turning slowly through the loop.
fn observatory(b: &mut Builder) {
    let (wall, dome, shade, dark, brass, step) = (
        b.color("bone"),
        b.color("rock_light"),
        b.color("rock_mid"),
        b.color("soft_black"),
        b.color("brass"),
        b.color("rock_mid"),
    );
    Drum::new([0.0; 3], [0.1, 0.1], 0.1, 12).draw(b, wall, Some(shade));
    Drum::new([0.0, 0.1, 0.0], [0.104, 0.104], 0.01, 12).draw(b, shade, Some(shade));
    ball(
        b,
        [0.0, 0.11, 0.0],
        [0.098, 0.098, 0.098],
        0.0,
        [shade, dome, dome],
    );
    front(
        b,
        [-0.02, 0.02],
        [0.0, 0.07],
        0.1 * (TAU / 24.0).cos() + 0.004,
        b.color("wood_dark"),
    );
    b.block([0.0, 0.0, 0.11], 0.0, [0.07, 0.01, 0.04], step, Some(step));
    // The slit and the telescope, sweeping a little of the sky.
    let aim = FRAC_PI_4 + 0.25 * b.wave(0.0);
    let (dx, dz) = (aim.cos(), aim.sin());
    for t in 0..5 {
        let up = 0.3 + 0.28 * t as f32;
        let r = 0.1 * up.cos();
        b.block(
            [r * dx, 0.11 + 0.1 * up.sin() - 0.012, r * dz],
            -aim + FRAC_PI_2,
            [0.03, 0.03, 0.012],
            dark,
            Some(dark),
        );
    }
    b.beam(
        [0.03 * dx, 0.16, 0.03 * dz],
        [0.14 * dx, 0.25, 0.14 * dz],
        0.014,
        brass,
    );
    b.beam(
        [0.14 * dx, 0.25, 0.14 * dz],
        [0.15 * dx, 0.258, 0.15 * dz],
        0.018,
        dark,
    );
    let _ = chimney;
    let _ = window;
}
