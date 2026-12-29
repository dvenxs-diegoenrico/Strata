//! The network era: glass and pale panels over timber, aerials on every roof, the first solar
//! panels, bicycles by the door and screens on the plaza. It stands between the concrete of the
//! electric look (`eras`) and the white modules of the automated one (`automation`).
use super::buildings::{card, cylinder, door, front, Drum};
use super::eras::banner;
use super::later::{blink, flooded, panel};
use super::props::{hull, seat};
use super::shapes::leafy;
use super::{set, Builder, Model, Point};
use std::f32::consts::TAU;

pub const MODELS: &[Model] = &[
    Model {
        id: "building_house_glass",
        nombre: "Casa de cristal",
        build: glass_house,
    },
    Model {
        id: "building_block_glass",
        nombre: "Bloque de cristal",
        build: glass_block,
    },
    Model {
        id: "era4_civic",
        nombre: "Casa abierta",
        build: open_hall,
    },
    Model {
        id: "era4_market",
        nombre: "Centro de reparto",
        build: parcel_hub,
    },
    Model {
        id: "era4_workshop",
        nombre: "Taller compartido",
        build: maker_space,
    },
    Model {
        id: "era4_granary",
        nombre: "Silos con sensores",
        build: smart_silos,
    },
    Model {
        id: "era4_mill",
        nombre: "Harinera automática",
        build: flour_plant,
    },
    Model {
        id: "era4_watchtower",
        nombre: "Torre de cámaras",
        build: camera_tower,
    },
    Model {
        id: "era4_school",
        nombre: "Campus",
        build: campus,
    },
    Model {
        id: "era4_farm",
        nombre: "Nave con placas",
        build: solar_barn,
    },
    Model {
        id: "era4_fishing_hut",
        nombre: "Lonja conectada",
        build: smart_pier,
    },
    Model {
        id: "era4_power",
        nombre: "Campo solar",
        build: solar_field,
    },
    Model {
        id: "era4_flood_house",
        nombre: "Casa de cristal inundada",
        build: |b| flooded(b, "building_house_glass"),
    },
    Model {
        id: "prop_bottle_tap",
        nombre: "Fuente de botellas",
        build: bottle_tap,
    },
    Model {
        id: "prop_bench_solar",
        nombre: "Banco con enchufe",
        build: solar_bench,
    },
    Model {
        id: "prop_parcel_lockers",
        nombre: "Taquillas de paquetes",
        build: parcel_lockers,
    },
    Model {
        id: "prop_plaza_screen",
        nombre: "Pantalla de la plaza",
        build: plaza_screen,
    },
    Model {
        id: "prop_heat_pump",
        nombre: "Bomba de calor",
        build: heat_pump,
    },
    Model {
        id: "prop_bicycles",
        nombre: "Bicicletas",
        build: bicycles,
    },
    Model {
        id: "prop_ferry",
        nombre: "Catamarán",
        build: ferry,
    },
];

/// A wall of glass from `x[0]` to `x[1]` with thin uprights between its bays.
pub(super) fn glazing(b: &mut Builder, x: [f32; 2], y: [f32; 2], z: f32, bays: usize) {
    let (glass, low, frame) = (
        b.color("window_glass"),
        b.color("window_glass_lo"),
        b.color("bone"),
    );
    let step = (x[1] - x[0]) / bays as f32;
    for n in 0..bays {
        let from = x[0] + n as f32 * step;
        front(
            b,
            [from, from + step],
            y,
            z,
            if n % 3 == 1 { low } else { glass },
        );
    }
    for n in 0..=bays {
        let at = x[0] + n as f32 * step;
        b.beam([at, y[0], z + 0.001], [at, y[1], z + 0.001], 0.003, frame);
    }
}

/// A mast of the network: three pale antennas round a pole and a light at its head.
fn cell_mast(b: &mut Builder, foot: Point, high: f32) {
    let (pole, white) = (b.color("rock_mid"), b.color("bone"));
    let top = foot[1] + high;
    b.beam(foot, [foot[0], top, foot[2]], 0.0045, pole);
    for n in 0..3 {
        let a = n as f32 * TAU / 3.0 + 0.5;
        let (x, z) = (foot[0] + 0.011 * a.cos(), foot[2] + 0.011 * a.sin());
        b.beam([x, top - 0.03, z], [x, top - 0.006, z], 0.0055, white);
        b.beam(
            [foot[0], top - 0.018, foot[2]],
            [x, top - 0.018, z],
            0.0025,
            pole,
        );
    }
    blink(b, [foot[0], top + 0.003, foot[2]], foot[0] * 3.0);
}

/// A screen with something moving on it: a bar that grows and lines of text.
fn screen(b: &mut Builder, x: [f32; 2], y: [f32; 2], z: f32) {
    let (dark, light, warm) = (
        b.color("soft_black"),
        b.color("water_shallow"),
        b.color("pale_gold"),
    );
    front(b, x, y, z, dark);
    let (w, h) = (x[1] - x[0], y[1] - y[0]);
    for n in 0..3 {
        let part = 0.55 + 0.3 * b.wave(n as f32 * 0.3);
        let low = y[0] + h * (0.16 + n as f32 * 0.26);
        front(
            b,
            [x[0] + w * 0.1, x[0] + w * (0.1 + 0.8 * part)],
            [low, low + h * 0.14],
            z + 0.0008,
            if n == 1 { warm } else { light },
        );
    }
}

/// Glass below and a pale box above that slides out over the door, a dish and two panels.
fn glass_house(b: &mut Builder) {
    let (white, wood, trim, roof) = (
        b.color("bone"),
        b.color("wood_light"),
        b.color("plaster_shadow"),
        b.color("rock_light"),
    );
    let low = [0.21, 0.062, 0.15];
    b.block([0.0; 3], 0.0, low, wood, Some(trim));
    let z = low[2] / 2.0 + 0.004;
    glazing(b, [-0.1, 0.03], [0.004, 0.056], z, 4);
    door(
        b,
        [0.065, 0.0],
        [0.034, 0.055],
        z,
        b.color("cloth_moss_dark"),
    );
    // The upper box, pushed forward and to one side.
    let up = [-0.03, low[1], 0.006];
    let size = [0.16, 0.062, 0.156];
    b.block(up, 0.0, size, white, Some(roof));
    let z = up[2] + size[2] / 2.0 + 0.004;
    glazing(b, [up[0] - 0.066, up[0] + 0.02], [0.074, 0.114], z, 3);
    for n in 0..4 {
        let x = up[0] + 0.036 + n as f32 * 0.009;
        b.beam([x, 0.066, z], [x, 0.12, z], 0.004, wood);
    }
    let top = low[1] + size[1];
    for x in [-0.075, -0.015] {
        panel(b, [x, top + 0.004, 0.05], 0.052, 0.05, 0.02);
    }
    // The dish at the corner of the roof.
    let (dish, iron) = (b.color("bone"), b.color("rock_dark"));
    b.beam(
        [0.036, top, -0.05],
        [0.036, top + 0.022, -0.05],
        0.004,
        iron,
    );
    Drum::new([0.036, top + 0.018, -0.05], [0.004, 0.017], 0.01, 9)
        .shift([0.004, 0.008])
        .draw(b, dish, Some(trim));
    // Planting along the terrace that the lower roof leaves.
    let leaf = b.color("leaf_mid");
    let tones = [b.shade(leaf), leaf, b.tint(leaf)];
    for zed in [-0.04, 0.0, 0.04] {
        leafy(
            b,
            [0.078, low[1] + 0.008, zed],
            [0.014, 0.012, 0.015],
            zed * 20.0,
            tones,
        );
    }
}

/// Five floors of glass between pale slabs, a planted roof and a mast of the network.
fn glass_block(b: &mut Builder) {
    let (white, slab, core, low, glass) = (
        b.color("bone"),
        b.color("plaster_shadow"),
        b.color("rock_light"),
        b.color("window_glass_lo"),
        b.color("window_glass"),
    );
    let (wide, deep) = (0.18, 0.15);
    // The core of lifts and stairs runs up one side.
    b.block(
        [0.08, 0.0, -0.01],
        0.0,
        [0.036, 0.335, 0.12],
        core,
        Some(slab),
    );
    let mut y = 0.0;
    for floor in 0..5 {
        let shift = if floor % 2 == 0 { 0.0 } else { -0.008 };
        b.block(
            [shift - 0.008, y, 0.0],
            0.0,
            [wide, 0.05, deep],
            if floor % 2 == 0 { glass } else { low },
            None,
        );
        b.block(
            [shift - 0.008, y + 0.05, 0.0],
            0.0,
            [wide + 0.014, 0.011, deep + 0.014],
            white,
            Some(slab),
        );
        let z = deep / 2.0 + 0.002;
        for n in 0..6 {
            let x = shift - 0.008 - wide / 2.0 + 0.004 + n as f32 * (wide - 0.008) / 5.0;
            b.beam([x, y, z], [x, y + 0.05, z], 0.003, white);
        }
        y += 0.061;
    }
    door(
        b,
        [-0.01, 0.0],
        [0.04, 0.046],
        deep / 2.0 + 0.005,
        b.color("rock_dark"),
    );
    // A light left on, floor by floor.
    let lit = b.color("pale_gold");
    for (x, floor) in [(-0.06, 1), (0.02, 2), (-0.03, 3), (0.045, 4)] {
        let from = floor as f32 * 0.061 + 0.008;
        front(
            b,
            [x, x + 0.022],
            [from, from + 0.034],
            deep / 2.0 + 0.0035,
            lit,
        );
    }
    for x in [-0.055, 0.0] {
        panel(b, [x, y + 0.002, 0.045], 0.048, 0.05, 0.02);
    }
    cell_mast(b, [-0.06, y, -0.045], 0.07);
}

/// The hall of the network era: a glass front anyone sees through, a screen with the day's
/// votes over the door and a roof of panels that tips to the sun.
fn open_hall(b: &mut Builder) {
    let (white, trim, wood, blue, rim) = (
        b.color("bone"),
        b.color("plaster_shadow"),
        b.color("wood_light"),
        b.color("muted_blue"),
        b.color("rock_light"),
    );
    let size = [0.34, 0.13, 0.19];
    b.block([0.0; 3], 0.0, size, white, Some(trim));
    let z = size[2] / 2.0 + 0.004;
    glazing(b, [-0.16, -0.055], [0.006, 0.122], z, 4);
    glazing(b, [0.055, 0.16], [0.006, 0.122], z, 4);
    b.block([0.0, 0.0, 0.075], 0.0, [0.11, 0.2, 0.07], wood, Some(trim));
    let zed = 0.11 + 0.004;
    door(b, [0.0, 0.0], [0.05, 0.07], zed, b.color("rock_dark"));
    screen(b, [-0.043, 0.043], [0.105, 0.175], zed);
    // The roof: one plane of panels over the whole hall, on short props.
    let (low, high) = (0.142, 0.2);
    for side in [-1.0, 1.0] {
        let (from, to) = (side * 0.06, side * 0.185);
        card(
            b,
            &[
                [from, low, 0.12],
                [to, low, 0.12],
                [to, high, -0.11],
                [from, high, -0.11],
            ],
            blue,
        );
        for n in 0..4 {
            let x = from + (to - from) * n as f32 / 3.0;
            b.beam([x, low + 0.001, 0.12], [x, high + 0.001, -0.11], 0.003, rim);
        }
        for x in [from, to] {
            b.beam([x, 0.13, -0.09], [x, high - 0.004, -0.095], 0.005, rim);
        }
    }
    b.beam([-0.185, low, 0.12], [-0.06, low, 0.12], 0.004, rim);
    b.beam([0.06, low, 0.12], [0.185, low, 0.12], 0.004, rim);
    cell_mast(b, [0.036, 0.2, 0.06], 0.08);
    banner(b, [-0.036, 0.2, 0.09], 0.09, "cloth_indigo");
    for x in [-0.12, 0.12] {
        let leaf = b.color("leaf_mid");
        let tones = [b.shade(leaf), leaf, b.tint(leaf)];
        b.block(
            [x, 0.0, z + 0.03],
            0.0,
            [0.07, 0.014, 0.02],
            trim,
            Some(trim),
        );
        leafy(
            b,
            [x - 0.015, 0.02, z + 0.03],
            [0.019, 0.013, 0.012],
            0.4,
            tones,
        );
        leafy(
            b,
            [x + 0.016, 0.021, z + 0.03],
            [0.018, 0.015, 0.011],
            1.4,
            tones,
        );
    }
}

/// Where what is bought on a screen arrives: docks, parcels on a belt and the van that takes
/// them round.
fn parcel_hub(b: &mut Builder) {
    let (white, trim, band, dark, kraft, belt) = (
        b.color("bone"),
        b.color("plaster_shadow"),
        b.color("cloth_ochre"),
        b.color("rock_dark"),
        b.color("wood_light"),
        b.color("soft_black"),
    );
    let size = [0.32, 0.11, 0.17];
    let at = [0.0, 0.0, -0.03];
    b.block(at, 0.0, size, white, Some(trim));
    let z = at[2] + size[2] / 2.0 + 0.004;
    front(b, [-0.16, 0.16], [0.088, 0.106], z, band);
    front(b, [-0.05, 0.05], [0.092, 0.102], z + 0.001, white);
    for x in [-0.11, -0.045] {
        front(b, [x - 0.024, x + 0.024], [0.012, 0.066], z, dark);
        b.beam(
            [x - 0.028, 0.068, z + 0.006],
            [x + 0.028, 0.068, z + 0.006],
            0.009,
            band,
        );
    }
    glazing(b, [0.015, 0.075], [0.006, 0.076], z, 2);
    // The belt that brings the parcels out: they come one after another.
    b.block(
        [0.115, 0.0, 0.085],
        0.0,
        [0.034, 0.022, 0.09],
        trim,
        Some(belt),
    );
    let run = b.phase() * 0.03;
    for n in 0..3 {
        b.block(
            [0.115, 0.022, 0.056 + n as f32 * 0.03 - 0.008 + run * 0.9],
            0.0,
            [0.02, 0.014, 0.015],
            kraft,
            Some(kraft),
        );
    }
    front(b, [0.095, 0.135], [0.01, 0.06], z, dark);
    for n in 0..4 {
        let x = -0.12 + n as f32 * 0.07;
        panel(b, [x, 0.114, 0.02], 0.06, 0.06, 0.022);
    }
    // The van, backed up to the first dock.
    let (van, glass, tyre) = (
        b.color("bone"),
        b.color("window_glass_lo"),
        b.color("soft_black"),
    );
    let (x, nose) = (-0.11, 0.115);
    b.block([x, 0.01, 0.092], 0.0, [0.04, 0.044, 0.052], van, Some(trim));
    b.block([x, 0.01, 0.126], 0.0, [0.038, 0.026, 0.018], van, Some(van));
    front(
        b,
        [x - 0.015, x + 0.015],
        [0.036, 0.05],
        nose + 0.0036,
        glass,
    );
    b.beam(
        [x - 0.0205, 0.028, 0.068],
        [x - 0.0205, 0.028, 0.116],
        0.004,
        band,
    );
    b.beam(
        [x + 0.0205, 0.028, 0.068],
        [x + 0.0205, 0.028, 0.116],
        0.004,
        band,
    );
    for side in [-1.0, 1.0] {
        for zed in [0.08, 0.124] {
            cylinder(
                b,
                [x + side * 0.016, 0.009, zed],
                [x + side * 0.022, 0.009, zed],
                0.009,
                9,
                tyre,
                Some(trim),
            );
        }
    }
}

/// A shed with a sawtooth roof where anyone can make things: benches, a printer at work and
/// the big door open to the street.
fn maker_space(b: &mut Builder) {
    let (wall, trim, glass, blue, dark, orange) = (
        b.color("plaster_shadow"),
        b.color("bone"),
        b.color("window_glass"),
        b.color("muted_blue"),
        b.color("soft_black"),
        b.color("cloth_ochre"),
    );
    let size = [0.3, 0.09, 0.17];
    b.block([0.0, 0.0, -0.02], 0.0, size, wall, Some(trim));
    // Three teeth: glass to the light, panels on the slope.
    for n in 0..3 {
        let from = -0.15 + n as f32 * 0.1;
        let (y, up) = (size[1], 0.045);
        for zed in [-0.105, 0.065] {
            b.face(
                &[[from, y, zed], [from + 0.1, y, zed], [from, y + up, zed]],
                trim,
                [from + 0.03, y, -0.02],
            );
        }
        b.face(
            &[
                [from, y, -0.105],
                [from, y, 0.065],
                [from, y + up, 0.065],
                [from, y + up, -0.105],
            ],
            glass,
            [from + 1.0, y, 0.0],
        );
        b.face(
            &[
                [from, y + up, -0.105],
                [from, y + up, 0.065],
                [from + 0.1, y, 0.065],
                [from + 0.1, y, -0.105],
            ],
            blue,
            [from, y - 1.0, 0.0],
        );
    }
    let z = 0.065 + 0.004;
    glazing(b, [-0.14, -0.02], [0.008, 0.07], z, 4);
    // The open door, and the printer that lays its work down line by line.
    front(b, [0.03, 0.12], [0.0, 0.074], z, dark);
    b.beam(
        [0.026, 0.078, z + 0.008],
        [0.124, 0.078, z + 0.008],
        0.011,
        orange,
    );
    let (iron, made) = (b.color("rock_light"), b.color("cloth_madder"));
    let (x, zed) = (0.075, 0.1);
    b.block([x, 0.0, zed], 0.0, [0.05, 0.016, 0.034], iron, Some(trim));
    for side in [-1.0, 1.0] {
        b.beam(
            [x + side * 0.022, 0.016, zed],
            [x + side * 0.022, 0.062, zed],
            0.004,
            iron,
        );
    }
    b.beam([x - 0.022, 0.06, zed], [x + 0.022, 0.06, zed], 0.004, iron);
    let head = x + 0.013 * b.wave(0.0);
    b.beam([head, 0.034, zed], [head, 0.06, zed], 0.006, orange);
    b.prism([x, 0.016, zed], 0.011, 0.016, 8, made, made, 0.2);
    set(b, "prop_bicycles", [-0.1, 0.0, 0.11], 0.0, 0.8);
}

/// Two slim silos that report what they hold, joined by a gantry.
fn smart_silos(b: &mut Builder) {
    let (white, trim, iron, lit, pad) = (
        b.color("bone"),
        b.color("plaster_shadow"),
        b.color("rock_mid"),
        b.color("water_shallow"),
        b.color("rock_light"),
    );
    b.block([0.0; 3], 0.0, [0.28, 0.01, 0.17], pad, Some(pad));
    for (n, x) in [-0.075, 0.03].into_iter().enumerate() {
        Drum::new([x, 0.01, 0.0], [0.045, 0.045], 0.2, 14).draw(b, white, None);
        b.cone([x, 0.21, 0.0], 0.047, 0.026, 14, trim, 0.0);
        for y in [0.07, 0.135] {
            b.prism([x, y, 0.0], 0.0456, 0.004, 14, trim, trim, 0.0);
        }
        // The gauge on the front: how full, in light.
        let z = 0.047;
        front(b, [x - 0.006, x + 0.006], [0.03, 0.18], z, iron);
        let full = 0.08 + 0.04 * n as f32 + 0.012 * b.wave(n as f32 * 0.4);
        front(
            b,
            [x - 0.004, x + 0.004],
            [0.033, 0.033 + full],
            z + 0.001,
            lit,
        );
        blink(b, [x, 0.239, 0.0], n as f32 * 0.5);
    }
    b.beam([-0.075, 0.232, 0.0], [0.03, 0.232, 0.0], 0.008, iron);
    b.beam([0.098, 0.01, 0.0], [0.03, 0.232, 0.0], 0.008, iron);
    b.block(
        [0.108, 0.01, 0.0],
        0.0,
        [0.05, 0.05, 0.06],
        white,
        Some(trim),
    );
    screen(b, [0.092, 0.124], [0.03, 0.05], 0.034);
    panel(b, [0.108, 0.062, 0.03], 0.05, 0.055, 0.02);
}

/// Grain in at the top, flour out at the bottom, and one person at a desk.
fn flour_plant(b: &mut Builder) {
    let (white, trim, glass, pipe, grain, iron) = (
        b.color("bone"),
        b.color("plaster_shadow"),
        b.color("window_glass"),
        b.color("rock_light"),
        b.color("pale_gold"),
        b.color("rock_mid"),
    );
    b.block(
        [-0.04, 0.0, 0.0],
        0.0,
        [0.16, 0.11, 0.15],
        white,
        Some(trim),
    );
    let z = 0.079;
    glazing(b, [-0.112, 0.032], [0.05, 0.1], z, 5);
    door(b, [-0.085, 0.0], [0.03, 0.045], z, b.color("rock_dark"));
    front(b, [-0.04, 0.03], [0.008, 0.038], z, b.color("cloth_ochre"));
    // The tower where it is milled: rollers turn behind the glass.
    b.block(
        [0.08, 0.0, -0.01],
        0.0,
        [0.08, 0.2, 0.11],
        glass,
        Some(trim),
    );
    for x in [0.04, 0.12] {
        for zed in [-0.065, 0.045] {
            b.beam([x, 0.0, zed], [x, 0.2, zed], 0.006, white);
        }
    }
    for y in [0.066, 0.132] {
        b.block(
            [0.08, y, -0.01],
            0.0,
            [0.084, 0.007, 0.114],
            white,
            Some(white),
        );
    }
    for (n, y) in [0.035, 0.1, 0.165].into_iter().enumerate() {
        let a = b.phase() * TAU / 2.0 + n as f32;
        for x in [0.062, 0.098] {
            for k in 0..2 {
                let t = a + k as f32 * TAU / 4.0;
                let (dx, dy) = (0.013 * t.cos(), 0.013 * t.sin());
                b.beam([x - dx, y - dy, 0.05], [x + dx, y + dy, 0.05], 0.005, iron);
            }
        }
    }
    front(b, [0.05, 0.11], [0.004, 0.012], 0.0505, grain);
    b.beam([0.08, 0.215, -0.01], [-0.03, 0.12, -0.03], 0.012, pipe);
    b.block(
        [0.08, 0.2, -0.01],
        0.0,
        [0.03, 0.02, 0.03],
        pipe,
        Some(trim),
    );
    for x in [-0.085, -0.02] {
        panel(b, [x, 0.114, 0.05], 0.056, 0.05, 0.02);
    }
}

/// A slim tower that watches with cameras: one of them turns.
fn camera_tower(b: &mut Builder) {
    let (white, trim, iron, lens, glass) = (
        b.color("bone"),
        b.color("plaster_shadow"),
        b.color("rock_mid"),
        b.color("soft_black"),
        b.color("window_glass"),
    );
    b.block([0.0; 3], 0.0, [0.11, 0.055, 0.09], white, Some(trim));
    let z = 0.049;
    door(b, [-0.028, 0.0], [0.03, 0.045], z, b.color("cloth_indigo"));
    front(b, [0.002, 0.046], [0.018, 0.045], z, glass);
    b.beam(
        [-0.055, 0.052, z + 0.001],
        [0.055, 0.052, z + 0.001],
        0.005,
        b.color("cloth_indigo"),
    );
    Drum::new([0.0, 0.055, -0.01], [0.013, 0.008], 0.17, 9).draw(b, trim, Some(trim));
    for (y, a) in [(0.13, 0.6_f32), (0.165, 3.6)] {
        let (dx, dz) = (a.cos(), a.sin());
        b.beam(
            [0.0, y, -0.01],
            [0.022 * dx, y, -0.01 + 0.022 * dz],
            0.004,
            iron,
        );
        b.beam(
            [0.018 * dx, y - 0.006, -0.01 + 0.018 * dz],
            [0.04 * dx, y - 0.01, -0.01 + 0.04 * dz],
            0.01,
            white,
        );
    }
    // The dome that looks all round, and the one that sweeps.
    let a = b.phase() * TAU;
    let (dx, dz) = (a.cos(), a.sin());
    Drum::new([0.0, 0.225, -0.01], [0.02, 0.02], 0.006, 10).draw(b, trim, Some(white));
    b.beam(
        [-0.012 * dx, 0.242, -0.01 - 0.012 * dz],
        [0.02 * dx, 0.24, -0.01 + 0.02 * dz],
        0.014,
        white,
    );
    b.beam(
        [0.02 * dx, 0.24, -0.01 + 0.02 * dz],
        [0.024 * dx, 0.2395, -0.01 + 0.024 * dz],
        0.009,
        lens,
    );
    blink(b, [0.0, 0.256, -0.01], 0.2);
}

/// Classrooms behind glass round a stepped court, with a screen where the board was.
fn campus(b: &mut Builder) {
    let (white, trim, wood) = (
        b.color("bone"),
        b.color("plaster_shadow"),
        b.color("wood_light"),
    );
    b.block(
        [-0.075, 0.0, -0.01],
        0.0,
        [0.13, 0.13, 0.15],
        white,
        Some(trim),
    );
    let z = 0.069;
    glazing(b, [-0.134, -0.016], [0.006, 0.058], z, 4);
    glazing(b, [-0.134, -0.016], [0.07, 0.122], z, 4);
    b.block(
        [0.075, 0.0, -0.04],
        0.0,
        [0.17, 0.07, 0.09],
        wood,
        Some(trim),
    );
    screen(b, [0.03, 0.12], [0.016, 0.062], 0.009);
    // Steps to sit on, facing the screen.
    for n in 0..3 {
        b.block(
            [0.075, 0.0, 0.05 + n as f32 * 0.02],
            0.0,
            [0.13, 0.007 + n as f32 * 0.007, 0.02],
            trim,
            Some(wood),
        );
    }
    for x in [-0.105, -0.045] {
        panel(b, [x, 0.134, 0.03], 0.054, 0.05, 0.022);
    }
    for x in [0.03, 0.1] {
        panel(b, [x, 0.074, -0.01], 0.056, 0.05, 0.018);
    }
    cell_mast(b, [-0.13, 0.13, -0.07], 0.06);
}

/// A long shed whose whole roof makes current, and the tractor that steers itself by it.
fn solar_barn(b: &mut Builder) {
    let (wall, trim, blue, rim, rib) = (
        b.color("bone"),
        b.color("plaster_shadow"),
        b.color("muted_blue"),
        b.color("rock_light"),
        b.color("cloth_moss"),
    );
    let size = [0.2, 0.075, 0.12];
    let at = [-0.03, 0.0, -0.03];
    b.block(at, 0.0, size, wall, Some(trim));
    let (left, right) = (at[0] - 0.108, at[0] + 0.108);
    card(
        b,
        &[
            [left, 0.078, 0.04],
            [right, 0.078, 0.04],
            [right, 0.128, -0.096],
            [left, 0.128, -0.096],
        ],
        blue,
    );
    for n in 0..6 {
        let x = left + (right - left) * n as f32 / 5.0;
        b.beam([x, 0.0795, 0.04], [x, 0.1295, -0.096], 0.003, rim);
    }
    b.beam([left, 0.103, -0.028], [right, 0.103, -0.028], 0.003, rim);
    for x in [left + 0.008, right - 0.008] {
        b.beam([x, 0.0, -0.09], [x, 0.126, -0.09], 0.006, rim);
    }
    let z = at[2] + size[2] / 2.0 + 0.004;
    front(b, [-0.09, 0.0], [0.0, 0.06], z, rib);
    glazing(b, [0.012, 0.064], [0.02, 0.055], z, 2);
    set(b, "prop_tractor", [0.02, 0.0, 0.1], 1.2, 0.9);
    set(b, "prop_field_sensor", [0.12, 0.0, 0.05], 0.4, 0.9);
}

/// A pier with a glazed cabin that knows where the shoals are.
fn smart_pier(b: &mut Builder) {
    let (leg, deck, plank, white, trim) = (
        b.color("rock_mid"),
        b.color("plaster_shadow"),
        b.color("wood_light"),
        b.color("bone"),
        b.color("plaster_shadow"),
    );
    let lift = 0.05;
    for x in [-0.09, 0.0, 0.09] {
        for z in [-0.07, 0.07] {
            Drum::new([x, 0.0, z], [0.008, 0.008], lift, 8).draw(b, leg, None);
        }
    }
    b.block(
        [0.0, lift, 0.0],
        0.0,
        [0.22, 0.012, 0.17],
        deck,
        Some(plank),
    );
    let floor = lift + 0.012;
    b.block(
        [-0.035, floor, -0.02],
        0.0,
        [0.12, 0.065, 0.09],
        white,
        Some(trim),
    );
    let z = -0.02 + 0.045 + 0.004;
    glazing(b, [-0.09, -0.012], [floor + 0.006, floor + 0.055], z, 3);
    door(b, [0.006, floor], [0.026, 0.05], z, b.color("cloth_indigo"));
    for x in [-0.065, -0.008] {
        panel(b, [x, floor + 0.069, 0.012], 0.05, 0.05, 0.02);
    }
    cell_mast(b, [0.07, floor, -0.05], 0.1);
    let (crate_blue, fish) = (b.color("cloth_indigo_light"), b.color("rock_light"));
    for (x, zed) in [(0.05, 0.05), (0.085, 0.045)] {
        b.block(
            [x, floor, zed],
            0.1,
            [0.03, 0.016, 0.024],
            crate_blue,
            Some(fish),
        );
    }
}

/// Rows of panels that follow the sun, and the cabinet they feed.
fn solar_field(b: &mut Builder) {
    let (blue, rim, post, box_color, trim, warn) = (
        b.color("muted_blue"),
        b.color("rock_light"),
        b.color("rock_mid"),
        b.color("bone"),
        b.color("plaster_shadow"),
        b.color("pale_gold"),
    );
    let tilt = 0.03 + 0.006 * b.wave(0.0);
    for row in 0..3 {
        let z = -0.1 + row as f32 * 0.08;
        for x in [-0.115, -0.02] {
            for side in [-0.03, 0.03] {
                b.beam([x + side, 0.0, z], [x + side, 0.052, z], 0.006, post);
            }
            let corners = [
                [x - 0.044, 0.055 - tilt, z + 0.032],
                [x + 0.044, 0.055 - tilt, z + 0.032],
                [x + 0.044, 0.055 + tilt, z - 0.032],
                [x - 0.044, 0.055 + tilt, z - 0.032],
            ];
            card(b, &corners, blue);
            for k in 0..4 {
                b.beam(corners[k], corners[(k + 1) % 4], 0.003, rim);
            }
            b.beam(
                [x, 0.056 - tilt, z + 0.032],
                [x, 0.056 + tilt, z - 0.032],
                0.002,
                rim,
            );
        }
    }
    b.block(
        [0.095, 0.0, -0.04],
        0.0,
        [0.08, 0.07, 0.08],
        box_color,
        Some(trim),
    );
    front(b, [0.065, 0.09], [0.0, 0.055], 0.004, trim);
    front(b, [0.1, 0.122], [0.026, 0.05], 0.004, warn);
    for x in [0.075, 0.095, 0.115] {
        Drum::new([x, 0.07, -0.04], [0.006, 0.004], 0.018, 7).draw(b, post, Some(rim));
    }
    b.beam([0.095, 0.0, 0.06], [0.095, 0.17, 0.06], 0.008, post);
    b.beam([0.07, 0.155, 0.06], [0.12, 0.155, 0.06], 0.005, post);
    for x in [0.072, 0.118] {
        b.beam(
            [x, 0.153, 0.06],
            [x, 0.088, -0.04],
            0.002,
            b.color("soft_black"),
        );
    }
}

/// A post that fills a bottle and says how many it has saved.
fn bottle_tap(b: &mut Builder) {
    let (shell, trim, steel, water, dark) = (
        b.color("bone"),
        b.color("plaster_shadow"),
        b.color("rock_light"),
        b.color("water_shallow"),
        b.color("rock_dark"),
    );
    b.block(
        [0.0, 0.0, 0.006],
        0.0,
        [0.06, 0.006, 0.05],
        trim,
        Some(steel),
    );
    b.block(
        [0.0, 0.006, -0.006],
        0.0,
        [0.044, 0.09, 0.02],
        shell,
        Some(trim),
    );
    front(b, [-0.015, 0.015], [0.036, 0.066], 0.0045, dark);
    screen(b, [-0.016, 0.016], [0.074, 0.09], 0.0048);
    b.block(
        [0.0, 0.03, 0.012],
        0.0,
        [0.036, 0.007, 0.022],
        steel,
        Some(water),
    );
    b.beam([0.0, 0.066, 0.003], [0.0, 0.066, 0.012], 0.005, steel);
    // The water falls, and the bottle under it fills.
    let full = 0.006 + 0.005 * b.wave(0.0);
    b.beam(
        [0.0, 0.037 + full, 0.011],
        [0.0, 0.064, 0.011],
        0.0024,
        water,
    );
    Drum::new([0.0, 0.037, 0.011], [0.0052, 0.0052], full, 8).draw(b, water, Some(water));
    // The strip in the ground beside it, for dogs.
    b.prism([0.036, 0.0, 0.018], 0.011, 0.006, 8, steel, water, 0.0);
}

/// A plank of wood on pale feet with a panel over it, and somewhere to plug in.
fn solar_bench(b: &mut Builder) {
    let (wood, foot, dark, lit) = (
        b.color("wood_light"),
        b.color("bone"),
        b.color("rock_mid"),
        b.color("water_shallow"),
    );
    seat(b, 0.09, wood, None);
    for x in [-0.034, 0.034] {
        b.block([x, 0.0, 0.0], 0.0, [0.014, 0.02, 0.02], foot, Some(foot));
    }
    b.beam([0.0, 0.0, -0.022], [0.0, 0.092, -0.022], 0.006, dark);
    panel(b, [0.0, 0.086, 0.014], 0.086, 0.05, 0.018);
    b.block(
        [0.0, 0.03, -0.018],
        0.0,
        [0.016, 0.014, 0.006],
        foot,
        Some(foot),
    );
    front(b, [-0.004, 0.004], [0.034, 0.04], -0.0142, lit);
}

/// Doors in rows, one of them open: what was bought last night is in it.
fn parcel_lockers(b: &mut Builder) {
    let (shell, trim, band, kraft, dark) = (
        b.color("cloth_ochre"),
        b.color("cloth_ochre_dark"),
        b.color("bone"),
        b.color("wood_light"),
        b.color("soft_black"),
    );
    b.block([0.0; 3], 0.0, [0.124, 0.084, 0.034], shell, Some(trim));
    b.block(
        [0.0, 0.084, 0.004],
        0.0,
        [0.136, 0.006, 0.052],
        band,
        Some(band),
    );
    let z = 0.0185;
    for col in 0..5 {
        for row in 0..3 {
            let (x, y) = (-0.049 + col as f32 * 0.0245, 0.006 + row as f32 * 0.026);
            if col == 2 {
                continue;
            }
            front(b, [x - 0.0105, x + 0.0105], [y, y + 0.023], z, band);
            front(
                b,
                [x + 0.005, x + 0.008],
                [y + 0.01, y + 0.014],
                z + 0.0008,
                trim,
            );
        }
    }
    screen(b, [-0.0095, 0.0095], [0.042, 0.066], z);
    // The open door, and the parcel behind it.
    let (x, y) = (0.0245, 0.032);
    front(b, [x - 0.0105, x + 0.0105], [y, y + 0.023], z + 0.001, dark);
    b.block(
        [x, y + 0.001, 0.013],
        0.0,
        [0.015, 0.012, 0.014],
        kraft,
        Some(kraft),
    );
    card(
        b,
        &[
            [x + 0.0105, y, z],
            [x + 0.0105, y + 0.023, z],
            [x + 0.018, y + 0.023, z + 0.02],
            [x + 0.018, y, z + 0.02],
        ],
        band,
    );
    blink(b, [0.0, 0.034, z], 0.3);
}

/// The screen where the town reads its news, lit day and night, in place of the lamp.
fn plaza_screen(b: &mut Builder) {
    let (post, shell, foot) = (
        b.color("rock_mid"),
        b.color("bone"),
        b.color("plaster_shadow"),
    );
    b.block([0.0; 3], 0.0, [0.06, 0.008, 0.034], foot, Some(foot));
    b.beam([0.0, 0.0, 0.0], [0.0, 0.17, 0.0], 0.009, post);
    b.block(
        [0.0, 0.06, 0.004],
        0.0,
        [0.1, 0.078, 0.012],
        shell,
        Some(shell),
    );
    screen(b, [-0.045, 0.045], [0.065, 0.133], 0.0112);
    // A light on top for whoever crosses at night.
    b.beam([0.0, 0.168, 0.0], [0.0, 0.168, 0.036], 0.006, post);
    let lit = b.color("pale_gold");
    b.block(
        [0.0, 0.161, 0.03],
        0.0,
        [0.016, 0.004, 0.02],
        lit,
        Some(shell),
    );
}

/// The box outside that warms the house without burning anything: its fan turns.
fn heat_pump(b: &mut Builder) {
    let (shell, trim, dark, blade) = (
        b.color("bone"),
        b.color("plaster_shadow"),
        b.color("rock_dark"),
        b.color("rock_light"),
    );
    for x in [-0.03, 0.03] {
        b.block([x, 0.0, 0.0], 0.0, [0.01, 0.006, 0.03], dark, Some(dark));
    }
    b.block(
        [0.0, 0.006, 0.0],
        0.0,
        [0.086, 0.06, 0.03],
        shell,
        Some(trim),
    );
    let z = 0.0165;
    let centre = [-0.012, 0.036];
    cylinder(
        b,
        [centre[0], centre[1], z - 0.002],
        [centre[0], centre[1], z],
        0.024,
        12,
        dark,
        Some(dark),
    );
    let turn = b.phase() * TAU / 2.0;
    for n in 0..2 {
        let a = turn + n as f32 * TAU / 4.0;
        let (dx, dy) = (0.02 * a.cos(), 0.02 * a.sin());
        b.beam(
            [centre[0] - dx, centre[1] - dy, z + 0.002],
            [centre[0] + dx, centre[1] + dy, z + 0.002],
            0.006,
            blade,
        );
    }
    for n in 0..4 {
        let y = 0.02 + n as f32 * 0.01;
        b.beam([0.02, y, z], [0.037, y, z], 0.003, trim);
    }
    b.beam([0.043, 0.024, -0.006], [0.054, 0.024, -0.02], 0.005, dark);
}

/// A bicycle along x at `z`: two wheels, a frame, a saddle and a bar.
fn bicycle(b: &mut Builder, z: f32, paint: &str) {
    let (tyre, frame, dark) = (b.color("soft_black"), b.color(paint), b.color("wood_dark"));
    let r = 0.0145;
    for x in [-0.024, 0.024] {
        for n in 0..8 {
            let (a, c) = (n as f32 * TAU / 8.0, (n + 1) as f32 * TAU / 8.0);
            b.beam(
                [x + r * a.cos(), r + 0.0012 + r * a.sin(), z],
                [x + r * c.cos(), r + 0.0012 + r * c.sin(), z],
                0.003,
                tyre,
            );
        }
        b.beam([x, 0.004, z], [x, 0.028, z], 0.0014, tyre);
    }
    let hub = |x: f32| [x, r + 0.001, z];
    let (seat_at, crank, bar) = ([-0.009, 0.036, z], [0.0, 0.013, z], [0.017, 0.038, z]);
    for (from, to) in [
        (hub(-0.024), seat_at),
        (hub(-0.024), crank),
        (crank, seat_at),
        (crank, bar),
        (seat_at, bar),
        (hub(0.024), bar),
    ] {
        b.beam(from, to, 0.0034, frame);
    }
    b.block(
        [-0.01, 0.038, z],
        0.0,
        [0.013, 0.004, 0.006],
        dark,
        Some(dark),
    );
    b.beam(
        [0.016, 0.042, z - 0.011],
        [0.016, 0.042, z + 0.011],
        0.003,
        dark,
    );
    b.beam(bar, [0.016, 0.042, z], 0.003, dark);
}

/// Two bicycles left at a rack.
fn bicycles(b: &mut Builder) {
    let rack = b.color("rock_light");
    bicycle(b, -0.012, "cloth_madder");
    bicycle(b, 0.014, "cloth_indigo");
    for x in [-0.036, 0.036] {
        b.beam([x, 0.0, -0.022], [x, 0.02, -0.022], 0.004, rack);
        b.beam([x, 0.0, 0.024], [x, 0.02, 0.024], 0.004, rack);
        b.beam([x, 0.02, -0.022], [x, 0.02, 0.024], 0.004, rack);
    }
}

/// Two slim hulls under one deck, a glazed saloon and panels on its roof.
fn ferry(b: &mut Builder) {
    let paint = ["bone", "plaster_shadow", "water_shallow", "plaster_shadow"].map(|n| b.color(n));
    for side in [-1.0, 1.0] {
        let start = b.mesh.positions.len();
        hull(b, [0.2, 0.026, 0.026], paint);
        for p in &mut b.mesh.positions[start..] {
            p[2] += side * 0.024;
        }
    }
    let (white, trim, stripe) = (
        b.color("bone"),
        b.color("plaster_shadow"),
        b.color("cloth_indigo"),
    );
    b.block(
        [-0.01, 0.024, 0.0],
        0.0,
        [0.16, 0.007, 0.07],
        trim,
        Some(trim),
    );
    let size = [0.11, 0.03, 0.058];
    b.block([-0.02, 0.031, 0.0], 0.0, size, white, Some(white));
    for z in [-1.0, 1.0] {
        let at = z * (size[2] / 2.0 + 0.0015);
        let glass = b.color("window_glass_lo");
        b.beam([-0.066, 0.049, at], [0.026, 0.049, at], 0.011, glass);
        b.beam([-0.074, 0.034, at], [0.034, 0.034, at], 0.004, stripe);
    }
    // The bridge looks over the bow.
    let glass = b.color("window_glass");
    b.block(
        [0.018, 0.061, 0.0],
        0.0,
        [0.03, 0.02, 0.04],
        glass,
        Some(white),
    );
    for x in [-0.052, -0.02] {
        panel(b, [x, 0.063, 0.02], 0.028, 0.04, 0.005);
    }
    cell_mast(b, [-0.003, 0.061, 0.0], 0.055);
}
