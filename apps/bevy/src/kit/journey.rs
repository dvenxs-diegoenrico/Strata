//! What a family takes with it when it leaves a town for good: everything it can move, on
//! whatever its era has to move it. Each goes towards +x, and what goes ahead of it pulls there.
use std::f32::consts::FRAC_PI_2;

use super::buildings::{cylinder, Color};
use super::props::sack;
use super::shapes::{ball, tube};
use super::{Builder, Model, Point};

pub const MODELS: &[Model] = &[
    Model {
        id: "prop_travois",
        nombre: "Rastra de mudanza",
        build: travois,
    },
    Model {
        id: "prop_moving_cart",
        nombre: "Carro de mudanza",
        build: moving_cart,
    },
    Model {
        id: "prop_luggage_trolley",
        nombre: "Carrito de maletas",
        build: luggage_trolley,
    },
    Model {
        id: "prop_luggage_rover",
        nombre: "Portaequipajes autónomo",
        build: luggage_rover,
    },
];

/// Bedding rolled up and tied with cord, along z.
fn bedroll(b: &mut Builder, at: Point, half: f32, thick: f32, cloth: [Color; 2]) {
    let cord = b.color("aged_paper");
    let end = |z: f32| [at[0], at[1] + thick, at[2] + z];
    cylinder(b, end(-half), end(half), thick, 9, cloth[0], Some(cloth[1]));
    for z in [-half * 0.5, half * 0.5] {
        cylinder(
            b,
            end(z - 0.0015),
            end(z + 0.0015),
            thick * 1.08,
            9,
            cord,
            None,
        );
    }
}

/// A suitcase standing on its long side, with its handle and its corners.
fn case(b: &mut Builder, at: Point, yaw: f32, size: Point, shell: Color, trim: Color) {
    b.block(at, yaw, size, shell, Some(shell));
    let (s, c) = yaw.sin_cos();
    let along = |x: f32, y: f32| [at[0] + x * c, at[1] + y, at[2] + x * s];
    for x in [-0.28, 0.28] {
        let strap = along(x * size[0], 0.0);
        b.block(
            strap,
            yaw,
            [0.003, size[1] + 0.0012, size[2] + 0.0024],
            trim,
            Some(trim),
        );
    }
    let top = size[1] + 0.005;
    b.beam(along(-0.008, top), along(0.008, top), 0.0028, trim);
    for x in [-0.008, 0.008] {
        b.beam(along(x, size[1]), along(x, top), 0.0025, trim);
    }
}

fn wheel(b: &mut Builder, at: Point, r: f32, side: f32, tyre: Color, face: Color) {
    let out = [at[0], at[1], at[2] + side * 0.006];
    cylinder(b, at, out, r, 10, tyre, Some(face));
}

/// Two poles tied at the front and dragging behind, with hides and a basket lashed across.
fn travois(b: &mut Builder) {
    let (pole, bark, cord) = (
        b.color("wood_light"),
        b.color("wood_dark"),
        b.color("aged_paper"),
    );
    let (hide, fur, pot) = (
        b.color("cloth_undyed_dark"),
        b.color("cloth_undyed"),
        b.color("soil_light"),
    );
    // The poles rise from the ground behind to the hands in front.
    let at = |t: f32, side: f32| {
        [
            -0.09 + 0.19 * t,
            0.004 + 0.036 * t,
            side * (0.036 - 0.018 * t),
        ]
    };
    for side in [-1.0, 1.0] {
        tube(
            b,
            &[(at(0.0, side), 0.004), (at(1.0, side), 0.003)],
            6,
            pole,
        );
    }
    for t in [0.12, 0.32, 0.52] {
        b.beam(at(t, -1.1), at(t, 1.1), 0.005, bark);
    }
    // The load lies on the crosspieces, hides under and the best on top.
    ball(
        b,
        [-0.036, 0.026, 0.0],
        [0.034, 0.012, 0.03],
        0.18,
        [hide, fur, fur],
    );
    bedroll(b, [-0.05, 0.03, 0.0], 0.026, 0.0085, [fur, hide]);
    b.prism([-0.018, 0.03, -0.006], 0.012, 0.018, 9, pot, hide, 0.2);
    ball(
        b,
        [-0.016, 0.034, 0.016],
        [0.009, 0.01, 0.009],
        0.0,
        [pot, pot, hide],
    );
    for x in [-0.055, -0.018] {
        let up = |z: f32, y: f32| [x, y, z];
        tube(
            b,
            &[
                (up(-0.032, 0.018), 0.0014),
                (up(-0.016, 0.049), 0.0014),
                (up(0.016, 0.049), 0.0014),
                (up(0.032, 0.018), 0.0014),
            ],
            4,
            cord,
        );
    }
}

/// A handcart piled with a household: a chest, bedding, a chair with its legs in the air.
fn moving_cart(b: &mut Builder) {
    let (bed, rim, light, iron) = (
        b.color("wood_mid"),
        b.color("wood_dark"),
        b.color("wood_light"),
        b.color("rock_dark"),
    );
    let (r, track) = (0.03, 0.042);
    b.block([-0.01, r, 0.0], 0.0, [0.1, 0.01, 0.066], bed, Some(bed));
    let top = r + 0.01;
    // Slatted sides.
    for z in [-0.031, 0.031] {
        for x in [-0.054, -0.01, 0.034] {
            b.beam([x, top, z], [x, top + 0.026, z], 0.005, rim);
        }
        for y in [0.01, 0.022] {
            b.beam([-0.058, top + y, z], [0.038, top + y, z], 0.004, light);
        }
    }
    b.beam(
        [-0.01, r, -track - 0.01],
        [-0.01, r, track + 0.01],
        0.006,
        iron,
    );
    // The wheels turn as it goes.
    let turn = -b.phase() * std::f32::consts::TAU;
    for side in [-1.0, 1.0] {
        let hub = [-0.01, r, side * track];
        wheel(b, hub, r, side, rim, light);
        let face = side * (track + 0.0068);
        for k in 0..3 {
            let a = turn + k as f32 * std::f32::consts::FRAC_PI_3;
            let (dx, dy) = (a.cos() * r * 0.84, a.sin() * r * 0.84);
            b.beam(
                [-0.01 - dx, r - dy, face],
                [-0.01 + dx, r + dy, face],
                0.0032,
                rim,
            );
        }
        b.beam(
            [0.036, r + 0.006, side * 0.022],
            [0.108, 0.036, side * 0.02],
            0.006,
            light,
        );
    }
    b.beam([0.106, 0.036, -0.022], [0.106, 0.036, 0.022], 0.005, light);
    // The chest, with its bands and lock.
    let brass = b.color("cloth_ochre");
    b.block(
        [0.012, top, 0.0],
        0.0,
        [0.034, 0.024, 0.048],
        rim,
        Some(bed),
    );
    for z in [-0.014, 0.014] {
        b.block(
            [0.012, top, z],
            0.0,
            [0.0352, 0.0252, 0.004],
            iron,
            Some(iron),
        );
    }
    b.block(
        [0.03, top + 0.012, 0.0],
        0.0,
        [0.002, 0.006, 0.006],
        brass,
        Some(brass),
    );
    let cloth = [b.color("cloth_madder"), b.color("cloth_undyed")];
    bedroll(b, [0.012, top + 0.024, 0.0], 0.027, 0.0095, cloth);
    let burlap = [
        b.color("cloth_undyed_dark"),
        b.color("cloth_undyed"),
        b.color("dust"),
    ];
    sack(b, [-0.022, top, 0.014], 0.5, [0.024, 0.026, 0.02], burlap);
    sack(b, [-0.024, top, -0.014], 1.3, [0.022, 0.03, 0.02], burlap);
    // The chair, upside down on the sacks at the tail.
    let seat = top + 0.034;
    b.block(
        [-0.044, seat, 0.0],
        0.0,
        [0.022, 0.003, 0.022],
        light,
        Some(light),
    );
    for x in [-0.053, -0.035] {
        for z in [-0.009, 0.009] {
            b.beam([x, seat, z], [x, seat + 0.024, z], 0.003, light);
        }
        b.beam(
            [-0.055, seat, -0.009 + (x + 0.053)],
            [-0.06, seat - 0.026, -0.009 + (x + 0.053)],
            0.003,
            light,
        );
    }
}

/// A steel trolley on small wheels under the family's suitcases.
fn luggage_trolley(b: &mut Builder) {
    let (steel, dark, tyre) = (
        b.color("rock_light"),
        b.color("rock_dark"),
        b.color("warm_charcoal"),
    );
    let (deck, r) = (0.022, 0.011);
    b.block(
        [-0.012, deck, 0.0],
        0.0,
        [0.104, 0.005, 0.058],
        dark,
        Some(steel),
    );
    for x in [-0.05, 0.026] {
        for side in [-1.0, 1.0] {
            wheel(b, [x, r, side * 0.026], r, side, tyre, steel);
            b.beam([x, r, side * 0.026], [x, deck, side * 0.022], 0.005, dark);
        }
    }
    // The bar it is pulled by.
    for z in [-0.02, 0.02] {
        b.beam([0.038, deck, z], [0.1, 0.044, z], 0.004, steel);
    }
    b.beam([0.1, 0.044, -0.022], [0.1, 0.044, 0.022], 0.005, dark);
    let top = deck + 0.005;
    let (red, blue, sand, green) = (
        b.color("cloth_madder"),
        b.color("cloth_indigo"),
        b.color("aged_paper"),
        b.color("cloth_moss"),
    );
    case(
        b,
        [0.012, top, 0.0],
        FRAC_PI_2,
        [0.05, 0.036, 0.02],
        red,
        sand,
    );
    case(
        b,
        [-0.012, top, 0.002],
        FRAC_PI_2,
        [0.046, 0.044, 0.018],
        blue,
        steel,
    );
    case(
        b,
        [-0.044, top, 0.0],
        0.0,
        [0.032, 0.022, 0.046],
        sand,
        dark,
    );
    case(
        b,
        [-0.044, top + 0.022, 0.0],
        0.0,
        [0.028, 0.018, 0.04],
        green,
        sand,
    );
}

/// A low carrier on six wheels that follows the family by itself, its lamp swinging as it looks.
fn luggage_rover(b: &mut Builder) {
    let (shell, dark, light, tyre) = (
        b.color("cloth_undyed"),
        b.color("rock_dark"),
        b.color("water_foam"),
        b.color("warm_charcoal"),
    );
    let r = 0.012;
    b.block(
        [-0.004, 0.014, 0.0],
        0.0,
        [0.118, 0.014, 0.056],
        shell,
        Some(dark),
    );
    for x in [-0.046, -0.004, 0.038] {
        for side in [-1.0, 1.0] {
            wheel(b, [x, r, side * 0.028], r, side, tyre, shell);
        }
    }
    b.block(
        [0.0555, 0.018, 0.0],
        0.0,
        [0.002, 0.004, 0.036],
        light,
        Some(light),
    );
    // The eye on its stalk.
    let look = 0.012 * b.wave(0.0);
    b.beam([0.046, 0.028, 0.0], [0.046, 0.062, 0.0], 0.004, dark);
    b.block(
        [0.047, 0.06, look * 0.2],
        look * 20.0,
        [0.01, 0.009, 0.018],
        shell,
        Some(shell),
    );
    b.block(
        [0.053, 0.0625, look],
        0.0,
        [0.0015, 0.004, 0.006],
        light,
        Some(light),
    );
    let top = 0.028;
    let (blue, amber, green) = (
        b.color("muted_blue"),
        b.color("cloth_ochre"),
        b.color("cloth_moss"),
    );
    case(
        b,
        [0.018, top, 0.0],
        FRAC_PI_2,
        [0.046, 0.034, 0.02],
        blue,
        shell,
    );
    case(
        b,
        [-0.02, top, 0.0],
        0.0,
        [0.044, 0.024, 0.046],
        shell,
        dark,
    );
    case(
        b,
        [-0.02, top + 0.024, 0.0],
        0.0,
        [0.036, 0.018, 0.038],
        amber,
        dark,
    );
    case(
        b,
        [-0.052, top, 0.0],
        FRAC_PI_2,
        [0.04, 0.03, 0.014],
        green,
        dark,
    );
}
