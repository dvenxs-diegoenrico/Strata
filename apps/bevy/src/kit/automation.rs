//! The automated era: white modules set down by a crane, glasshouses that tend themselves and
//! machines that go about alone. It follows the glass of the network look (`network`); the turf
//! and wind of the last one (`eras`) come after.
use super::buildings::{card, cylinder, front, Color, Drum};
use super::later::{blink, flooded, panel};
use super::props::{hull, seat};
use super::shapes::{ball, leafy};
use super::{set, Builder, Model, Point};
use std::f32::consts::TAU;

pub const MODELS: &[Model] = &[
    Model {
        id: "building_house_module",
        nombre: "Casa modular",
        build: module_house,
    },
    Model {
        id: "building_module_stack",
        nombre: "Torre de módulos",
        build: module_stack,
    },
    Model {
        id: "era5_civic",
        nombre: "Consejo automático",
        build: ring_hall,
    },
    Model {
        id: "era5_market",
        nombre: "Almacén de drones",
        build: drone_store,
    },
    Model {
        id: "era5_workshop",
        nombre: "Taller de robots",
        build: robot_works,
    },
    Model {
        id: "era5_granary",
        nombre: "Cápsulas de grano",
        build: grain_capsules,
    },
    Model {
        id: "era5_mill",
        nombre: "Molino autónomo",
        build: ring_mill,
    },
    Model {
        id: "era5_watchtower",
        nombre: "Nido de drones",
        build: drone_nest,
    },
    Model {
        id: "era5_school",
        nombre: "Cúpulas de aprender",
        build: domes,
    },
    Model {
        id: "era5_farm",
        nombre: "Huerto en pisos",
        build: vertical_farm,
    },
    Model {
        id: "era5_fishing_hut",
        nombre: "Piscifactoría autónoma",
        build: fish_rig,
    },
    Model {
        id: "era5_flood_house",
        nombre: "Casa modular inundada",
        build: |b| flooded(b, "building_house_module"),
    },
    Model {
        id: "prop_water_column",
        nombre: "Columna de agua",
        build: water_column,
    },
    Model {
        id: "prop_bench_module",
        nombre: "Banco modular",
        build: module_bench,
    },
    Model {
        id: "prop_vending_robot",
        nombre: "Robot vendedor",
        build: vending_robot,
    },
    Model {
        id: "prop_light_column",
        nombre: "Columna de luz",
        build: light_column,
    },
    Model {
        id: "prop_drone_box",
        nombre: "Buzón de dron",
        build: drone_box,
    },
    Model {
        id: "prop_crop_drone",
        nombre: "Dron de cultivo",
        build: crop_drone,
    },
    Model {
        id: "prop_drone_ship",
        nombre: "Barco sin tripulación",
        build: drone_ship,
    },
];

/// White, its shadow, the dark of openings and the light that runs along the seams.
pub(super) fn shell(b: &Builder) -> [Color; 4] {
    ["bone", "plaster_shadow", "soft_black", "water_shallow"].map(|name| b.color(name))
}

/// A module: a white box with rounded edges, a wide window with rounded corners and a seam of
/// light under it. `at` is the middle of its foot; it faces +z.
pub(super) fn module(b: &mut Builder, at: Point, size: Point, window: bool) {
    let [white, trim, dark, light] = shell(b);
    b.soft(at, 0.0, size, 0.014, white, white);
    let z = at[2] + size[2] / 2.0 + 0.003;
    let (w, y, h) = (size[0], at[1], size[1]);
    if window {
        let glass = b.color("window_glass_lo");
        front(
            b,
            [at[0] - w * 0.36, at[0] + w * 0.36],
            [y + h * 0.36, y + h * 0.78],
            z,
            trim,
        );
        front(
            b,
            [at[0] - w * 0.33, at[0] + w * 0.33],
            [y + h * 0.4, y + h * 0.74],
            z + 0.001,
            glass,
        );
        b.beam(
            [at[0], y + h * 0.4, z + 0.0015],
            [at[0], y + h * 0.74, z + 0.0015],
            0.003,
            trim,
        );
    }
    // The joint where one module meets the next, and the light in it.
    b.beam(
        [at[0] - w * 0.44, y + 0.004, z],
        [at[0] + w * 0.44, y + 0.004, z],
        0.004,
        dark,
    );
    b.beam(
        [at[0] - w * 0.36, y + h * 0.24, z],
        [at[0] + w * 0.36, y + h * 0.24, z],
        0.003,
        light,
    );
}

/// A door that slides: dark, with a light over it.
pub(super) fn slide_door(b: &mut Builder, x: f32, y: f32, z: f32, size: [f32; 2]) {
    let [_, trim, dark, light] = shell(b);
    let half = size[0] / 2.0;
    b.doorway(x, y, size[0], size[1], z);
    front(
        b,
        [x - half - 0.004, x + half + 0.004],
        [y, y + size[1] + 0.004],
        z,
        trim,
    );
    front(b, [x - half, x + half], [y, y + size[1]], z + 0.001, dark);
    front(
        b,
        [x - 0.0012, x + 0.0012],
        [y, y + size[1]],
        z + 0.0015,
        trim,
    );
    b.beam(
        [x - half, y + size[1] + 0.007, z],
        [x + half, y + size[1] + 0.007, z],
        0.004,
        light,
    );
}

/// A flying machine: a body with an eye, four arms and a disc that spins at the end of each.
pub(super) fn drone(b: &mut Builder, at: Point, size: f32) {
    let [white, _, dark, light] = shell(b);
    ball(
        b,
        at,
        [0.013 * size, 0.007 * size, 0.013 * size],
        0.0,
        [dark, white, white],
    );
    ball(
        b,
        [at[0], at[1] - 0.002 * size, at[2] + 0.012 * size],
        [0.003 * size; 3],
        0.0,
        [light; 3],
    );
    let turn = b.phase() * TAU;
    for n in 0..4 {
        let a = (n as f32 + 0.5) * TAU / 4.0;
        let tip = [
            at[0] + 0.027 * size * a.cos(),
            at[1] + 0.004 * size,
            at[2] + 0.027 * size * a.sin(),
        ];
        b.beam(
            [at[0], at[1] + 0.002 * size, at[2]],
            tip,
            0.004 * size,
            white,
        );
        let (dx, dz) = (
            0.015 * size * (turn + n as f32).cos(),
            0.015 * size * (turn + n as f32).sin(),
        );
        let y = tip[1] + 0.004 * size;
        b.beam(
            [tip[0] - dx, y, tip[2] - dz],
            [tip[0] + dx, y, tip[2] + dz],
            0.003 * size,
            dark,
        );
    }
}

/// Two modules, the upper one turned out over the door, a panel and a step.
fn module_house(b: &mut Builder) {
    let [white, trim, dark, _] = shell(b);
    for x in [-0.08, 0.0, 0.08] {
        b.block([x, 0.0, 0.0], 0.0, [0.018, 0.008, 0.1], trim, Some(trim));
    }
    module(b, [0.0, 0.008, 0.0], [0.21, 0.066, 0.14], false);
    let z = 0.07 + 0.003;
    slide_door(b, 0.062, 0.008, z, [0.034, 0.05]);
    // A round window by the door.
    let glass = b.color("window_glass_lo");
    for (r, paint, out) in [(0.021, trim, 0.0), (0.017, glass, 0.001)] {
        cylinder(
            b,
            [-0.04, 0.046, z - 0.004],
            [-0.04, 0.046, z + 0.001 + out],
            r,
            12,
            paint,
            Some(paint),
        );
    }
    b.block(
        [0.062, 0.0, z + 0.014],
        0.0,
        [0.046, 0.005, 0.024],
        trim,
        Some(white),
    );
    module(b, [-0.026, 0.074, 0.008], [0.14, 0.062, 0.148], true);
    panel(b, [-0.026, 0.138, 0.06], 0.1, 0.09, 0.012);
    // The machine that keeps the outside clean goes up and down the wall.
    let climb = 0.03 + 0.012 * b.wave(0.0);
    b.block(
        [0.012, climb, z + 0.002],
        0.0,
        [0.014, 0.009, 0.006],
        dark,
        Some(dark),
    );
    let leaf = b.color("leaf_mid");
    let tones = [b.shade(leaf), leaf, b.tint(leaf)];
    b.block(
        [0.078, 0.074, 0.0],
        0.0,
        [0.034, 0.008, 0.09],
        trim,
        Some(trim),
    );
    for zed in [-0.025, 0.005, 0.034] {
        leafy(
            b,
            [0.078, 0.087, zed],
            [0.013, 0.012, 0.014],
            zed * 30.0,
            tones,
        );
    }
}

/// Modules stacked and turned against each other on a mast, as the crane left them.
fn module_stack(b: &mut Builder) {
    let [white, trim, _, light] = shell(b);
    b.block(
        [0.0, 0.0, -0.045],
        0.0,
        [0.05, 0.33, 0.05],
        trim,
        Some(trim),
    );
    b.block([0.0; 3], 0.0, [0.12, 0.012, 0.12], trim, Some(trim));
    for (n, (x, z)) in [(0.0, 0.0), (0.024, 0.006), (-0.024, 0.004), (0.016, 0.0)]
        .into_iter()
        .enumerate()
    {
        module(
            b,
            [x, 0.012 + n as f32 * 0.074, z],
            [0.15, 0.07, 0.13],
            n > 0,
        );
    }
    slide_door(b, 0.0, 0.012, 0.068, [0.036, 0.05]);
    // The gardens the turned modules leave.
    let leaf = b.color("leaf_mid");
    let tones = [b.shade(leaf), leaf, b.tint(leaf)];
    for (x, y) in [(-0.062, 0.088), (0.082, 0.164), (-0.082, 0.236)] {
        leafy(b, [x, y, 0.02], [0.013, 0.013, 0.026], y * 9.0, tones);
    }
    panel(b, [0.016, 0.31, 0.05], 0.11, 0.08, 0.014);
    b.beam(
        [-0.012, 0.33, -0.045],
        [-0.012, 0.372, -0.045],
        0.005,
        white,
    );
    b.beam(
        [-0.012, 0.346, -0.045],
        [-0.012, 0.36, -0.045],
        0.009,
        light,
    );
}

/// The hall where the counting is done by itself: a white drum with a ring that floats round it
/// and carries the business of the day.
fn ring_hall(b: &mut Builder) {
    let [white, trim, _, light] = shell(b);
    let glass = b.color("window_glass");
    Drum::new([0.0; 3], [0.17, 0.165], 0.012, 16).draw(b, trim, Some(trim));
    Drum::new([0.0, 0.012, 0.0], [0.13, 0.13], 0.06, 16).draw(b, glass, None);
    for n in 0..16 {
        let a = n as f32 * TAU / 16.0;
        let (x, z) = (0.131 * a.cos(), 0.131 * a.sin());
        b.beam([x, 0.012, z], [x, 0.072, z], 0.005, white);
    }
    Drum::new([0.0, 0.072, 0.0], [0.15, 0.142], 0.05, 16).draw(b, white, Some(trim));
    Drum::new([0.0, 0.122, 0.0], [0.1, 0.07], 0.035, 16).draw(b, white, None);
    Drum::new([0.0, 0.157, 0.0], [0.07, 0.03], 0.018, 16).draw(b, glass, Some(white));
    // The ring: lights run round it.
    let run = b.phase() * TAU / 4.0;
    for n in 0..24 {
        let at = |k: f32| {
            let a = k * TAU / 24.0 + run;
            [0.157 * a.cos(), 0.1, 0.157 * a.sin()]
        };
        let paint = if n % 6 < 2 { light } else { trim };
        b.beam(at(n as f32), at(n as f32 + 1.0), 0.009, paint);
    }
    slide_door(b, 0.0, 0.0, 0.134, [0.055, 0.062]);
    b.block(
        [0.0, 0.0, 0.17],
        0.0,
        [0.09, 0.006, 0.05],
        white,
        Some(white),
    );
    b.beam([0.0, 0.175, 0.0], [0.0, 0.25, 0.0], 0.006, trim);
    blink(b, [0.0, 0.253, 0.0], 0.1);
}

/// A store nobody works in: the goods go up through the roof and off by air.
fn drone_store(b: &mut Builder) {
    let [white, trim, dark, light] = shell(b);
    let kraft = b.color("wood_light");
    let size = [0.3, 0.1, 0.17];
    b.soft([0.0, 0.0, -0.02], 0.0, size, 0.016, white, trim);
    let z = -0.02 + size[2] / 2.0 + 0.003;
    // Shelves behind glass, and a carriage that goes along them.
    front(b, [-0.13, 0.05], [0.016, 0.082], z, b.color("window_glass"));
    for y in [0.02, 0.041, 0.062] {
        b.beam([-0.13, y, z + 0.001], [0.05, y, z + 0.001], 0.003, trim);
        for n in 0..7 {
            if (n * 5 + (y * 100.0) as usize).is_multiple_of(3) {
                continue;
            }
            let x = -0.12 + n as f32 * 0.025;
            let paint = [kraft, b.color("cloth_indigo_light"), b.color("cloth_ochre")][n % 3];
            front(b, [x, x + 0.015], [y + 0.002, y + 0.014], z + 0.0014, paint);
        }
    }
    let run = -0.04 + 0.07 * b.wave(0.0);
    b.beam(
        [run, 0.016, z + 0.005],
        [run, 0.082, z + 0.005],
        0.007,
        dark,
    );
    b.block(
        [run, 0.044, z + 0.007],
        0.0,
        [0.02, 0.012, 0.01],
        light,
        Some(light),
    );
    slide_door(b, 0.1, 0.0, z, [0.05, 0.062]);
    // Pads on the roof: one drone waits, another takes a parcel up.
    for x in [-0.08, 0.05] {
        b.prism([x, 0.1, -0.02], 0.046, 0.005, 14, trim, dark, 0.0);
        b.prism([x, 0.1052, -0.02], 0.03, 0.0008, 14, light, trim, 0.0);
    }
    drone(b, [-0.08, 0.118, -0.02], 1.3);
    let up = 0.165 + 0.014 * b.wave(0.25);
    drone(b, [0.05, up, -0.02], 1.3);
    b.block(
        [0.05, up - 0.024, -0.02],
        0.0,
        [0.02, 0.014, 0.018],
        kraft,
        Some(kraft),
    );
}

/// Where machines make machines: an arm over a bench, and what it finished standing outside.
fn robot_works(b: &mut Builder) {
    let [white, trim, dark, light] = shell(b);
    let orange = b.color("cloth_ochre");
    b.soft(
        [-0.03, 0.0, -0.025],
        0.0,
        [0.23, 0.1, 0.15],
        0.016,
        white,
        trim,
    );
    let z = 0.05 + 0.003;
    front(
        b,
        [-0.13, -0.02],
        [0.018, 0.078],
        z,
        b.color("window_glass"),
    );
    front(b, [0.005, 0.075], [0.0, 0.08], z, dark);
    b.beam([0.005, 0.085, z], [0.075, 0.085, z], 0.005, light);
    panel(b, [-0.08, 0.102, 0.03], 0.1, 0.09, 0.014);
    panel(b, [0.03, 0.102, 0.03], 0.09, 0.09, 0.014);
    // The arm: it bends over the bench, welds and lifts away.
    b.block(
        [0.075, 0.0, 0.065],
        0.0,
        [0.06, 0.018, 0.04],
        trim,
        Some(white),
    );
    let foot = [0.12, 0.0, 0.03];
    Drum::new(foot, [0.02, 0.015], 0.03, 10).draw(b, dark, Some(trim));
    let bend = 0.008 * b.wave(0.0);
    let (elbow, wrist): (Point, Point) = (
        [0.125, 0.096 + bend, 0.034],
        [0.082 - bend, 0.066 - bend, 0.062],
    );
    b.beam([foot[0], 0.028, foot[2]], elbow, 0.014, orange);
    b.beam(elbow, wrist, 0.011, orange);
    b.beam(wrist, [wrist[0], wrist[1] - 0.02, wrist[2]], 0.007, dark);
    ball(b, elbow, [0.01; 3], 0.0, [dark; 3]);
    set(b, "prop_vending_robot", [-0.08, 0.0, 0.1], 0.0, 0.7);
}

/// Three white capsules on a cradle, cool and dry, and a line of light that says how full.
fn grain_capsules(b: &mut Builder) {
    let [white, trim, dark, light] = shell(b);
    for z in [-0.055, 0.055] {
        b.block([0.0, 0.0, z], 0.0, [0.25, 0.016, 0.02], trim, Some(trim));
    }
    for (n, (x, y)) in [(-0.058, 0.066), (0.058, 0.066), (0.0, 0.158)]
        .into_iter()
        .enumerate()
    {
        let r = 0.053;
        cylinder(b, [x, y, -0.085], [x, y, 0.085], r, 14, white, None);
        for side in [-1.0, 1.0] {
            // Rounded ends: a narrower step and a cap.
            cylinder(
                b,
                [x, y, side * 0.085],
                [x, y, side * 0.1],
                r * 0.8,
                14,
                trim,
                Some(white),
            );
        }
        cylinder(b, [x, y, 0.099], [x, y, 0.103], 0.022, 10, dark, Some(dark));
        let full = 0.006 + 0.004 * n as f32 + 0.003 * b.wave(n as f32 * 0.3);
        front(
            b,
            [x - 0.012, x + 0.012],
            [y - 0.012, y - 0.012 + full],
            0.104,
            light,
        );
        for z in [-0.04, 0.04] {
            cylinder(
                b,
                [x, y, z - 0.003],
                [x, y, z + 0.003],
                r * 1.02,
                14,
                trim,
                None,
            );
        }
    }
    set(b, "prop_grain_box", [0.0, 0.0, 0.135], 0.0, 0.6);
}

/// A mill with nobody in it: a ring goes round a white drum and the flour leaves in boxes.
fn ring_mill(b: &mut Builder) {
    let [white, trim, dark, light] = shell(b);
    let (gold, kraft) = (b.color("pale_gold"), b.color("wood_light"));
    b.soft(
        [-0.03, 0.0, 0.0],
        0.0,
        [0.2, 0.07, 0.16],
        0.014,
        white,
        trim,
    );
    let z = 0.083;
    slide_door(b, -0.09, 0.0, z, [0.034, 0.05]);
    front(
        b,
        [-0.05, 0.05],
        [0.026, 0.052],
        z,
        b.color("window_glass_lo"),
    );
    let glass = b.color("window_glass");
    Drum::new([-0.03, 0.07, 0.0], [0.05, 0.05], 0.1, 14).draw(b, glass, None);
    Drum::new([-0.03, 0.075, 0.0], [0.034, 0.034], 0.06, 12).draw(b, gold, Some(gold));
    Drum::new([-0.03, 0.17, 0.0], [0.056, 0.04], 0.022, 14).draw(b, white, Some(trim));
    // The ring that mills: it goes round and carries its rollers with it.
    let turn = b.phase() * TAU / 6.0;
    for n in 0..12 {
        let at = |k: f32| {
            let a = k * TAU / 12.0 + turn;
            [-0.03 + 0.062 * a.cos(), 0.12, 0.062 * a.sin()]
        };
        b.beam(at(n as f32), at(n as f32 + 1.0), 0.01, trim);
        if n % 2 == 0 {
            let p = at(n as f32);
            b.beam([p[0], 0.104, p[2]], [p[0], 0.136, p[2]], 0.011, dark);
        }
    }
    // The boxes that leave by the side.
    b.block([0.1, 0.0, 0.0], 0.0, [0.07, 0.024, 0.034], trim, Some(dark));
    let run = b.phase() * 0.026;
    for n in 0..2 {
        let x = 0.08 + n as f32 * 0.026 + run * 0.9;
        b.block(
            [x, 0.024, 0.0],
            0.0,
            [0.018, 0.016, 0.02],
            kraft,
            Some(kraft),
        );
    }
    b.beam(
        [0.068, 0.056, z - 0.02],
        [0.068, 0.062, z - 0.02],
        0.004,
        light,
    );
}

/// A white pole with a nest on top: one drone rests while another goes round.
fn drone_nest(b: &mut Builder) {
    let [white, trim, dark, light] = shell(b);
    b.soft([0.0; 3], 0.0, [0.09, 0.05, 0.08], 0.012, white, trim);
    slide_door(b, 0.0, 0.0, 0.043, [0.028, 0.038]);
    Drum::new([0.0, 0.05, 0.0], [0.016, 0.01], 0.13, 10).draw(b, white, None);
    for y in [0.08, 0.12, 0.16] {
        b.prism([0.0, y, 0.0], 0.0155, 0.004, 10, light, light, 0.0);
    }
    Drum::new([0.0, 0.18, 0.0], [0.02, 0.05], 0.022, 12).draw(b, white, Some(dark));
    drone(b, [0.0, 0.212, 0.0], 1.0);
    let a = b.phase() * TAU;
    drone(
        b,
        [0.08 * a.cos(), 0.245 + 0.006 * b.wave(0.3), 0.08 * a.sin()],
        0.8,
    );
}

/// Glass domes on white rings, joined by a passage: one to learn in, one to grow things in.
fn domes(b: &mut Builder) {
    let [white, trim, _, light] = shell(b);
    let (glass, low, leaf) = (
        b.color("window_glass"),
        b.color("window_glass_lo"),
        b.color("leaf_mid"),
    );
    for (n, (x, z, r)) in [
        (-0.075, -0.01, 0.075),
        (0.075, -0.02, 0.058),
        (0.04, 0.075, 0.036),
    ]
    .into_iter()
    .enumerate()
    {
        Drum::new([x, 0.0, z], [r, r], 0.022, 14).draw(b, white, Some(trim));
        let y = 0.022;
        let paint = if n == 1 { leaf } else { glass };
        // The dome in three rings, ribbed.
        let rings = [(0.97, 0.0), (0.84, 0.5), (0.52, 0.84), (0.0, 1.0)];
        for k in 0..3 {
            let (from, to) = (rings[k], rings[k + 1]);
            Drum::new(
                [x, y + r * 0.85 * from.1, z],
                [r * from.0, r * to.0.max(0.02)],
                r * 0.85 * (to.1 - from.1),
                14,
            )
            .draw(b, if k == 1 { low } else { paint }, None);
            b.prism(
                [x, y + r * 0.85 * from.1, z],
                r * from.0 + 0.0014,
                0.0035,
                14,
                white,
                white,
                0.0,
            );
        }
        blink(b, [x, y + r * 0.85 + 0.003, z], n as f32 * 0.3);
    }
    b.block(
        [0.0, 0.0, -0.012],
        0.0,
        [0.05, 0.034, 0.034],
        white,
        Some(trim),
    );
    slide_door(b, -0.075, 0.0, 0.066, [0.03, 0.04]);
    b.beam([-0.1, 0.012, 0.0645], [-0.05, 0.012, 0.0645], 0.003, light);
}

/// Beds of green one over another behind glass, and the robot that carries the trays.
fn vertical_farm(b: &mut Builder) {
    let [white, trim, _, light] = shell(b);
    let (glass, leaf) = (b.color("window_glass"), b.color("leaf_mid"));
    let (wide, deep) = (0.17, 0.11);
    b.block(
        [-0.03, 0.0, -0.02],
        0.0,
        [wide + 0.02, 0.01, deep + 0.02],
        trim,
        Some(trim),
    );
    for floor in 0..3 {
        let y = 0.01 + floor as f32 * 0.054;
        b.block([-0.03, y, -0.02], 0.0, [wide, 0.046, deep], glass, None);
        b.block(
            [-0.03, y + 0.046, -0.02],
            0.0,
            [wide + 0.012, 0.008, deep + 0.012],
            white,
            Some(white),
        );
        let z = -0.02 + deep / 2.0 + 0.002;
        for n in 0..6 {
            let x = -0.115 + 0.006 + n as f32 * 0.0285;
            let tone = if (n + floor) % 2 == 0 {
                leaf
            } else {
                b.tint(leaf)
            };
            front(
                b,
                [x, x + 0.02],
                [y + 0.004, y + 0.02 + 0.003 * (n % 3) as f32],
                z,
                tone,
            );
            // The lamps that never go out.
            front(b, [x, x + 0.02], [y + 0.038, y + 0.041], z, light);
        }
        for x in [-0.115, -0.03, 0.055] {
            b.beam([x, y, z + 0.001], [x, y + 0.046, z + 0.001], 0.004, white);
        }
    }
    panel(b, [-0.03, 0.174, 0.03], 0.16, 0.09, 0.02);
    b.soft(
        [0.1, 0.0, -0.02],
        0.0,
        [0.07, 0.06, 0.08],
        0.01,
        white,
        trim,
    );
    slide_door(b, 0.1, 0.0, 0.023, [0.034, 0.046]);
    set(b, "prop_field_robot", [0.04, 0.0, 0.1], 1.3, 0.9);
}

/// Pens in the open water under a gantry that feeds them and lifts the catch.
fn fish_rig(b: &mut Builder) {
    let [white, trim, dark, light] = shell(b);
    let (water, fish) = (b.color("water_shallow"), b.color("cloth_ochre"));
    let lift = 0.05;
    for x in [-0.09, 0.09] {
        for z in [-0.07, 0.07] {
            Drum::new([x, 0.0, z], [0.012, 0.01], lift, 9).draw(b, white, None);
            b.prism([x, 0.016, z], 0.0125, 0.006, 9, light, light, 0.0);
        }
    }
    b.block(
        [0.0, lift, 0.0],
        0.0,
        [0.22, 0.012, 0.17],
        trim,
        Some(white),
    );
    let floor = lift + 0.012;
    b.soft(
        [-0.075, floor, -0.03],
        0.0,
        [0.055, 0.055, 0.07],
        0.01,
        white,
        trim,
    );
    slide_door(b, -0.075, floor, 0.008, [0.026, 0.04]);
    for (n, z) in [-0.038, 0.038].into_iter().enumerate() {
        Drum::new([0.035, floor, z], [0.034, 0.034], 0.018, 14).draw(b, trim, Some(water));
        let a = b.phase() * TAU + n as f32 * 2.4;
        ball(
            b,
            [0.035 + 0.02 * a.cos(), floor + 0.0185, z + 0.02 * a.sin()],
            [0.005, 0.002, 0.004],
            0.0,
            [fish; 3],
        );
    }
    // The gantry: a carriage slides along it over the pens.
    for z in [-0.075, 0.075] {
        b.beam([0.035, floor, z], [0.035, floor + 0.075, z], 0.007, white);
    }
    b.beam(
        [0.035, floor + 0.075, -0.079],
        [0.035, floor + 0.075, 0.079],
        0.008,
        white,
    );
    let run = 0.036 * b.wave(0.0);
    b.block(
        [0.035, floor + 0.062, run],
        0.0,
        [0.018, 0.014, 0.018],
        dark,
        Some(dark),
    );
    b.beam(
        [0.035, floor + 0.03, run],
        [0.035, floor + 0.064, run],
        0.002,
        dark,
    );
    ball(
        b,
        [0.035, floor + 0.029, run],
        [0.006, 0.004, 0.006],
        0.0,
        [light; 3],
    );
}

/// A white column that opens its arch of water when someone comes near.
fn water_column(b: &mut Builder) {
    let [white, trim, _, light] = shell(b);
    let water = b.color("water_foam");
    b.prism([0.0; 3], 0.036, 0.006, 14, trim, light, 0.0);
    Drum::new([-0.02, 0.0, 0.0], [0.012, 0.009], 0.09, 12).draw(b, white, Some(trim));
    b.prism([-0.02, 0.05, 0.0], 0.0118, 0.004, 12, light, light, 0.0);
    // The arch, from the head of the column to the basin.
    let swell = 0.003 * b.wave(0.0);
    let arc = [
        [-0.011, 0.082, 0.0],
        [0.0, 0.088 + swell, 0.0],
        [0.011, 0.076 + swell, 0.0],
        [0.017, 0.05, 0.0],
        [0.019, 0.007, 0.0],
    ];
    for pair in arc.windows(2) {
        b.beam(pair[0], pair[1], 0.0042, water);
    }
    ball(
        b,
        [0.019, 0.007, 0.0],
        [0.008, 0.003, 0.008],
        0.0,
        [water; 3],
    );
}

/// Seats that click together, one of them lit from inside.
fn module_bench(b: &mut Builder) {
    let [white, trim, _, light] = shell(b);
    seat(b, 0.09, white, None);
    for x in [-0.03, 0.0, 0.03] {
        let paint = if x == 0.0 { light } else { trim };
        b.block([x, 0.0, 0.0], 0.0, [0.024, 0.02, 0.018], paint, Some(paint));
    }
    // A post at the end that charges whatever is set on it.
    b.soft(
        [0.056, 0.0, -0.002],
        0.0,
        [0.016, 0.05, 0.016],
        0.004,
        white,
        light,
    );
}

/// A shop on wheels that comes to whoever calls it: a glass front, a face and an open hatch.
fn vending_robot(b: &mut Builder) {
    let [white, trim, dark, light] = shell(b);
    let glass = b.color("window_glass");
    for x in [-0.036, 0.036] {
        for z in [-0.016, 0.016] {
            cylinder(
                b,
                [x - 0.005, 0.009, z],
                [x + 0.005, 0.009, z],
                0.009,
                10,
                dark,
                Some(trim),
            );
        }
    }
    b.soft(
        [0.0, 0.01, 0.0],
        0.0,
        [0.098, 0.074, 0.05],
        0.01,
        white,
        white,
    );
    let z = 0.0275;
    front(b, [-0.038, 0.012], [0.024, 0.07], z, glass);
    for (row, y) in [0.026, 0.042, 0.057].into_iter().enumerate() {
        b.beam(
            [-0.038, y - 0.001, z + 0.001],
            [0.012, y - 0.001, z + 0.001],
            0.0016,
            trim,
        );
        for n in 0..4 {
            let paint = ["berry", "cloth_ochre", "leaf_light", "cloth_indigo_light"][(n + row) % 4];
            let paint = b.color(paint);
            let x = -0.035 + n as f32 * 0.012;
            front(b, [x, x + 0.007], [y, y + 0.009], z + 0.0014, paint);
        }
    }
    front(b, [0.019, 0.041], [0.022, 0.034], z, dark);
    // The face: two eyes that blink over the hatch, on a head that turns up.
    b.soft(
        [0.0, 0.086, 0.0],
        0.0,
        [0.05, 0.024, 0.034],
        0.008,
        white,
        white,
    );
    front(b, [-0.019, 0.019], [0.091, 0.104], 0.0195, dark);
    let open = 0.0025 + 0.0018 * b.wave(0.0);
    for x in [-0.009, 0.009] {
        front(
            b,
            [x - 0.003, x + 0.003],
            [0.0975 - open, 0.0975 + open],
            0.0202,
            light,
        );
    }
    b.beam([0.018, 0.11, 0.0], [0.018, 0.126, 0.0], 0.003, trim);
    blink(b, [0.018, 0.128, 0.0], 0.4);
}

/// A column that is all lamp from the knee up.
fn light_column(b: &mut Builder) {
    let [white, trim, _, light] = shell(b);
    let glow = b.color("pale_gold");
    Drum::new([0.0; 3], [0.014, 0.011], 0.024, 12).draw(b, white, Some(trim));
    Drum::new([0.0, 0.024, 0.0], [0.0075, 0.0075], 0.12, 12).draw(b, glow, None);
    for y in [0.054, 0.084, 0.114] {
        b.prism([0.0, y, 0.0], 0.0082, 0.003, 12, white, white, 0.0);
    }
    Drum::new([0.0, 0.144, 0.0], [0.012, 0.009], 0.01, 12).draw(b, white, Some(light));
}

/// The box by the door with a pad for a lid: it takes what comes by air.
fn drone_box(b: &mut Builder) {
    let [white, trim, dark, light] = shell(b);
    b.soft([0.0; 3], 0.0, [0.05, 0.036, 0.044], 0.006, white, trim);
    b.prism([0.0, 0.036, 0.0], 0.026, 0.004, 12, trim, dark, 0.0);
    b.prism([0.0, 0.0402, 0.0], 0.013, 0.0006, 12, light, light, 0.0);
    front(b, [-0.012, 0.012], [0.01, 0.024], 0.0235, trim);
    let settle = 0.056 + 0.003 * b.wave(0.0);
    drone(b, [0.0, settle, 0.0], 0.8);
}

/// It hangs over the crop, looks at each row and goes back to its mat.
fn crop_drone(b: &mut Builder) {
    let [_, trim, dark, light] = shell(b);
    b.prism([0.0; 3], 0.026, 0.004, 12, trim, dark, 0.0);
    b.prism([0.0, 0.004, 0.0], 0.012, 0.0008, 12, light, light, 0.0);
    b.beam([0.034, 0.0, 0.0], [0.034, 0.05, 0.0], 0.004, trim);
    blink(b, [0.034, 0.053, 0.0], 0.0);
    let (sweep, high) = (0.012 * b.wave(0.25), 0.082 + 0.004 * b.wave(0.0));
    drone(b, [sweep, high, 0.0], 1.2);
    // The mist it lets fall on the leaves.
    let mist = b.color("water_foam");
    for x in [-0.01, 0.0, 0.01] {
        b.beam(
            [sweep + x * 0.4, high - 0.01, 0.0],
            [sweep + x, high - 0.028, 0.0],
            0.0016,
            mist,
        );
    }
}

/// A white hull with no bridge: cargo under hatches, an eye that sweeps and light at the seams.
fn drone_ship(b: &mut Builder) {
    let paint = ["bone", "plaster_shadow", "rock_light", "plaster_shadow"].map(|n| b.color(n));
    let d = 0.034;
    hull(b, [0.2, d, 0.06], paint);
    let [white, trim, dark, light] = shell(b);
    b.block(
        [-0.012, d * 0.5, 0.0],
        0.0,
        [0.15, 0.022, 0.046],
        white,
        Some(trim),
    );
    for n in 0..4 {
        let x = -0.062 + n as f32 * 0.032;
        b.soft(
            [x, d * 0.5 + 0.022, 0.0],
            0.0,
            [0.027, 0.01, 0.038],
            0.004,
            trim,
            white,
        );
    }
    for z in [-0.0245, 0.0245] {
        b.beam([-0.08, 0.034, z], [0.058, 0.034, z], 0.004, light);
    }
    // The mast of eyes at the bow, and a fin aft with the panels on it.
    Drum::new([0.062, d * 0.5, 0.0], [0.008, 0.005], 0.07, 9).draw(b, white, Some(trim));
    let a = b.phase() * TAU;
    let (dx, dz) = (0.014 * a.cos(), 0.014 * a.sin());
    b.beam(
        [0.062 - dx, 0.092, -dz],
        [0.062 + dx, 0.092, dz],
        0.006,
        dark,
    );
    let blue = b.color("muted_blue");
    card(
        b,
        &[
            [-0.088, 0.04, 0.0],
            [-0.05, 0.05, 0.0],
            [-0.066, 0.118, 0.0],
            [-0.088, 0.118, 0.0],
        ],
        blue,
    );
    blink(b, [0.062, 0.1, 0.0], 0.2);
}
