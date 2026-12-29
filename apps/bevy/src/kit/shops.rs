//! The town's oven and its brewery, one of each for every era: what tells them from any other
//! house is there in all of them (the oven's mouth, the vats and the barrels, and the loaf or the
//! mug on the sign), made of what each era builds with. An oven only glows, and a kettle only
//! steams, in the drawings of its loop: a workshop with nobody in it is drawn at rest (`yard`).
use super::buildings::{card, cylinder, Drum};
use super::shapes::{ball, leafy, tube};
use super::{Builder, Model, Point};
pub(crate) use bread::half_ball;

mod beer;
mod bread;

type Color = [f32; 4];

pub const MODELS: &[Model] = &[
    Model {
        id: "era0_bakery",
        nombre: "Horno de barro",
        build: bread::clay_oven,
    },
    Model {
        id: "era2_bakery",
        nombre: "Tahona de ladrillo",
        build: bread::brick_bakery,
    },
    Model {
        id: "era3_bakery",
        nombre: "Panadería con furgoneta",
        build: bread::corner_bakery,
    },
    Model {
        id: "era4_bakery",
        nombre: "Obrador a la vista",
        build: bread::glass_bakery,
    },
    Model {
        id: "era5_bakery",
        nombre: "Horno automático",
        build: bread::belt_bakery,
    },
    Model {
        id: "era6_bakery",
        nombre: "Horno del jardín",
        build: bread::garden_bakery,
    },
    Model {
        id: "era0_brewery",
        nombre: "Cobertizo de la malta",
        build: beer::malt_shed,
    },
    Model {
        id: "building_brewery",
        nombre: "Cervecería con secadero",
        build: beer::oast_house,
    },
    Model {
        id: "era2_brewery",
        nombre: "Fábrica de cerveza",
        build: beer::brick_brewery,
    },
    Model {
        id: "era3_brewery",
        nombre: "Cervecera de tanques",
        build: beer::tank_brewery,
    },
    Model {
        id: "era4_brewery",
        nombre: "Cervecería artesana",
        build: beer::craft_brewery,
    },
    Model {
        id: "era5_brewery",
        nombre: "Cervecera de cápsulas",
        build: beer::capsule_brewery,
    },
    Model {
        id: "era6_brewery",
        nombre: "Cervecería del lúpulo",
        build: beer::hop_house,
    },
];

/// A round loaf of `r`, its crust cut across.
pub(crate) fn loaf(b: &mut Builder, at: Point, r: f32) {
    let (under, crust, crumb) = (
        b.color("thatch_dark"),
        b.color("cloth_ochre"),
        b.color("pale_gold"),
    );
    let c = [at[0], at[1] + r * 0.55, at[2]];
    leafy(b, c, [r, r * 0.6, r * 0.78], 0.0, [under, crust, crust]);
    for dx in [-0.34, 0.0, 0.34] {
        let x = at[0] + dx * r;
        let y = at[1] + r * (1.13 - 0.35 * dx * dx * 4.0);
        b.beam(
            [x - r * 0.1, y, at[2] - r * 0.3],
            [x + r * 0.1, y, at[2] + r * 0.3],
            r * 0.13,
            crumb,
        );
    }
}

/// A mug of beer with its head of foam.
pub(crate) fn mug(b: &mut Builder, at: Point, r: f32) {
    let (beer, foam, clay) = (
        b.color("cloth_ochre"),
        b.color("water_foam"),
        b.color("bone"),
    );
    Drum::new(at, [r, r * 0.92], r * 1.9, 12).draw(b, beer, Some(foam));
    let top = [at[0], at[1] + r * 1.95, at[2]];
    leafy(b, top, [r * 1.05, r * 0.4, r * 1.05], 0.0, [foam; 3]);
    let x = at[0] + r;
    let (low, high) = (at[1] + r * 0.45, at[1] + r * 1.5);
    tube(
        b,
        &[
            ([x - r * 0.1, high, at[2]], r * 0.17),
            ([x + r * 0.6, high - r * 0.12, at[2]], r * 0.17),
            ([x + r * 0.6, low + r * 0.12, at[2]], r * 0.17),
            ([x - r * 0.1, low, at[2]], r * 0.17),
        ],
        6,
        clay,
    );
}

/// What a sign shows.
#[derive(Clone, Copy)]
enum Sold {
    Bread,
    Beer,
}

/// A sign that hangs from an arm out of the wall: `at` is where the arm leaves it, facing +z.
/// The loaf or the mug stands out of the board on both sides, and the board swings a little.
fn hanging_sign(b: &mut Builder, at: Point, sold: Sold, board: Color, iron: Color) {
    let end = [at[0] + 0.056, at[1], at[2]];
    b.beam(at, end, 0.005, iron);
    b.beam(
        [at[0], at[1] - 0.026, at[2]],
        [at[0] + 0.026, at[1], at[2]],
        0.004,
        iron,
    );
    let swing = 0.004 * b.wave(0.15);
    let mid = [at[0] + 0.034, at[1] - 0.031, at[2] + swing];
    for dx in [-0.014, 0.014] {
        b.beam(
            [mid[0] + dx, at[1], at[2]],
            [mid[0] + dx, mid[1] + 0.017, mid[2]],
            0.0022,
            iron,
        );
    }
    b.block(
        [mid[0], mid[1] - 0.018, mid[2]],
        0.0,
        [0.046, 0.036, 0.005],
        board,
        Some(iron),
    );
    match sold {
        Sold::Bread => loaf(b, [mid[0], mid[1] - 0.008, mid[2] + 0.002], 0.014),
        Sold::Beer => mug(b, [mid[0] - 0.002, mid[1] - 0.012, mid[2] + 0.002], 0.0085),
    }
}

/// The mouth of an oven in a wall that faces +z: an arch of stone over the dark, and the fire
/// inside while it is at work. `at` is the middle of its sill.
fn oven_mouth(b: &mut Builder, at: Point, r: f32, stone: Color) {
    let (dark, ember, flame) = (
        b.color("soft_black"),
        b.color("lava_hot"),
        b.color("pale_gold"),
    );
    let arch = |r: f32, z: f32| -> Vec<Point> {
        let mut out = vec![[at[0] + r, at[1], z], [at[0] - r, at[1], z]];
        for k in 0..=8 {
            let a = std::f32::consts::PI * (1.0 - k as f32 / 8.0);
            out.push([at[0] + r * a.cos(), at[1] + r * (0.25 + a.sin()), z]);
        }
        out
    };
    card(b, &arch(r * 1.3, at[2]), stone);
    card(b, &arch(r, at[2] + 0.001), dark);
    if b.step.is_some() {
        let lick = 0.62 + 0.08 * b.wave(at[0] * 7.0);
        card(b, &arch(r * lick, at[2] + 0.002), ember);
        card(b, &arch(r * lick * 0.55, at[2] + 0.003), flame);
    }
}

/// A copper kettle on its ring: a round belly, a shoulder and the neck that carries the steam
/// off to one side.
pub(crate) fn kettle(b: &mut Builder, at: Point, r: f32, copper: Color) {
    let (dark, light) = (b.shade(copper), b.tint(copper));
    Drum::new(at, [r * 0.92, r], r * 0.8, 16).draw(b, copper, None);
    b.prism(
        [at[0], at[1] + r * 0.76, at[2]],
        r * 1.05,
        r * 0.1,
        16,
        dark,
        dark,
        0.0,
    );
    let dome = [at[0], at[1] + r * 0.84, at[2]];
    ball(b, dome, [r, r * 0.62, r], 0.0, [copper, copper, light]);
    let top = at[1] + r * 1.4;
    tube(
        b,
        &[
            ([at[0], top - r * 0.1, at[2]], r * 0.3),
            ([at[0], top + r * 0.35, at[2]], r * 0.17),
            ([at[0] + r * 0.3, top + r * 0.6, at[2]], r * 0.13),
            ([at[0] + r * 1.1, top + r * 0.45, at[2]], r * 0.11),
        ],
        8,
        copper,
    );
}

/// A tank of steel that stands on three legs, with its cone below, a gauge and a band of light.
fn tank(b: &mut Builder, at: Point, r: f32, high: f32, steel: Color, band: Color) {
    let (shade, dark) = (b.shade(steel), b.color("rock_dark"));
    let foot = at[1] + high * 0.14;
    for k in 0..3 {
        let a = 0.5 + k as f32 * std::f32::consts::TAU / 3.0;
        let (x, z) = (at[0] + r * 0.72 * a.cos(), at[2] + r * 0.72 * a.sin());
        b.beam([x, at[1], z], [x, foot + 0.012, z], 0.005, dark);
    }
    let up = |y: f32| [at[0], y, at[2]];
    Drum::new(up(foot - high * 0.06), [r * 0.3, r], high * 0.12, 14).draw(b, shade, None);
    Drum::new(up(foot + high * 0.06), [r, r], high * 0.72, 14).draw(b, steel, None);
    let top = foot + high * 0.78;
    ball(b, up(top), [r, r * 0.4, r], 0.0, [steel; 3]);
    b.prism(up(foot + high * 0.5), r * 1.02, 0.005, 14, band, band, 0.0);
    b.prism(up(top - 0.004), r * 1.02, 0.004, 14, shade, shade, 0.0);
    cylinder(
        b,
        [at[0], foot + high * 0.28, at[2] + r * 0.98],
        [at[0], foot + high * 0.28, at[2] + r * 1.08],
        r * 0.2,
        10,
        dark,
        Some(b.color("bone")),
    );
}

/// A cask lying on its side along x, on two blocks.
pub(crate) fn cask(b: &mut Builder, at: Point, r: f32, long: f32) {
    let (stave, hoop, head) = (
        b.color("wood_mid"),
        b.color("rock_dark"),
        b.color("wood_light"),
    );
    let y = at[1] + r;
    let on = |t: f32| [at[0] + long * t, y, at[2]];
    tube(
        b,
        &[
            (on(-0.5), r * 0.8),
            (on(-0.22), r * 0.97),
            (on(0.0), r),
            (on(0.22), r * 0.97),
            (on(0.5), r * 0.8),
        ],
        8,
        stave,
    );
    for (t, size) in [(-0.4, 0.89), (-0.17, 1.02), (0.17, 1.02), (0.4, 0.89)] {
        cylinder(
            b,
            on(t - 0.02),
            on(t + 0.02),
            r * size,
            14,
            hoop,
            Some(hoop),
        );
    }
    for side in [-1.0, 1.0] {
        cylinder(
            b,
            on(side * 0.49),
            on(side * 0.505),
            r * 0.72,
            14,
            head,
            Some(head),
        );
    }
}

/// Grain, malt or dough heaped in a trough: a little hill with a paler top.
fn heap(b: &mut Builder, at: Point, r: f32, tone: Color) {
    let light = b.tint(tone);
    leafy(b, at, [r, r * 0.45, r * 0.8], 0.0, [tone, tone, light]);
}

/// A plank or a sill: a box whose lid is of the same stuff.
fn ledge(b: &mut Builder, at: Point, size: Point, tone: Color) {
    b.block(at, 0.0, size, tone, Some(tone));
}
