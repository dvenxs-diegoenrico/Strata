//! The town's library, one for every era. A town has one while it holds parchment and ink
//! (`yard::LIBRARY`): from then on there are books to keep. What tells it from any other house is
//! there in all of them: an open book on its sign, and windows with shelves of spines behind them.
//! Its door is noted as it is drawn (`Builder::doorway`), so whoever shuts it for the day
//! (`openings`) shuts the right one.
use std::f32::consts::{PI, TAU};

use super::automation::{drone, module, slide_door};
use super::buildings::{card, chimney, cylinder, door, front, hip, roof_x, Drum};
use super::eras::{banner, dress, green_roof, stuff};
use super::network::glazing;
use super::origins::{basket, hide_door, log_walls, thatch};
use super::shapes::{ball, leafy};
use super::works::portico;
use super::{set, Builder, Model, Point};

type Color = [f32; 4];

pub const MODELS: &[Model] = &[
    Model {
        id: "era0_library",
        nombre: "Casa de las tablillas",
        build: tablets,
    },
    Model {
        id: "building_library",
        nombre: "Biblioteca de piedra",
        build: stone,
    },
    Model {
        id: "era2_library",
        nombre: "Biblioteca de ladrillo",
        build: brick,
    },
    Model {
        id: "era3_library",
        nombre: "Biblioteca municipal",
        build: concrete,
    },
    Model {
        id: "era4_library",
        nombre: "Mediateca",
        build: glass,
    },
    Model {
        id: "era5_library",
        nombre: "Archivo automático",
        build: capsules,
    },
    Model {
        id: "era6_library",
        nombre: "Biblioteca jardín",
        build: garden,
    },
];

/// The colors of the spines on the shelves.
const SPINES: [&str; 5] = [
    "cloth_madder",
    "cloth_indigo",
    "cloth_moss",
    "cloth_ochre",
    "cloth_undyed",
];

/// Shelves full of books seen through an opening from `x[0]` to `x[1]` and `y[0]` to `y[1]`: the
/// dark of the room, a plank under each row and the spines standing on it, none as tall as the
/// next, with one leaning here and there.
fn shelves(b: &mut Builder, x: [f32; 2], y: [f32; 2], z: f32, rows: usize) {
    let (dark, plank) = (b.color("warm_charcoal"), b.color("wood_mid"));
    front(b, x, y, z, dark);
    let row = (y[1] - y[0]) / rows as f32;
    for r in 0..rows {
        let foot = y[0] + r as f32 * row;
        front(b, x, [foot, foot + row * 0.1], z + 0.001, plank);
        let mut at = x[0] + 0.002;
        let mut n = r * 3 + (x[0].abs() * 997.0) as usize;
        while at < x[1] - 0.006 {
            let wide = 0.0045 + (n % 3) as f32 * 0.0012;
            let high = row * (0.55 + 0.1 * ((n * 7) % 4) as f32);
            let spine = b.color(SPINES[n % SPINES.len()]);
            let right = (at + wide).min(x[1] - 0.002);
            front(
                b,
                [at, right],
                [foot + row * 0.1, foot + row * 0.1 + high],
                z + 0.0015,
                spine,
            );
            at = right + if n % 5 == 4 { 0.004 } else { 0.0008 };
            n += 1;
        }
    }
}

/// A window of the library: its frame and the shelves behind the glass.
fn book_window(b: &mut Builder, x: f32, y: f32, size: [f32; 2], z: f32, frame: Color) {
    let (w, h) = (size[0] / 2.0, size[1]);
    b.opening(x, y, size[0], size[1], z);
    front(
        b,
        [x - w - 0.004, x + w + 0.004],
        [y - 0.004, y + h + 0.004],
        z,
        frame,
    );
    shelves(b, [x - w, x + w], [y, y + h], z + 0.001, 3);
    b.beam([x, y, z + 0.004], [x, y + h, z + 0.004], 0.0028, frame);
    let sill = b.color("rock_light");
    b.block(
        [x, y - 0.01, z + 0.004],
        0.0,
        [size[0] + 0.014, 0.006, 0.012],
        sill,
        Some(sill),
    );
}

/// An open book, its two leaves lifted from the spine, facing +z: the mark of the library.
fn open_book(b: &mut Builder, at: Point, r: f32) {
    let (leaf, ink, cover) = (
        b.color("parchment"),
        b.color("soft_black"),
        b.color("cloth_madder_dark"),
    );
    let [x, y, z] = at;
    for side in [-1.0, 1.0] {
        let far = x + side * r;
        card(
            b,
            &[
                [x, y - r * 0.62, z],
                [far, y - r * 0.45, z],
                [far, y + r * 0.62, z],
                [x, y + r * 0.45, z],
            ],
            cover,
        );
        card(
            b,
            &[
                [x, y - r * 0.5, z + 0.001],
                [x + side * r * 0.88, y - r * 0.34, z + 0.001],
                [x + side * r * 0.88, y + r * 0.5, z + 0.001],
                [x, y + r * 0.34, z + 0.001],
            ],
            leaf,
        );
        for k in 0..3 {
            let line = y - r * 0.2 + k as f32 * r * 0.24;
            b.beam(
                [x + side * r * 0.16, line, z + 0.0018],
                [x + side * r * 0.7, line + r * 0.07, z + 0.0018],
                r * 0.06,
                ink,
            );
        }
    }
}

/// The sign with the book, hung from an arm out of the wall.
fn book_sign(b: &mut Builder, at: Point) {
    let (iron, board) = (b.color("rock_dark"), b.color("wood_light"));
    let end = [at[0] + 0.052, at[1], at[2]];
    b.beam(at, end, 0.005, iron);
    let swing = 0.003 * b.wave(0.3);
    let mid = [at[0] + 0.03, at[1] - 0.03, at[2] + swing];
    for dx in [-0.016, 0.016] {
        b.beam(
            [mid[0] + dx, at[1], at[2]],
            [mid[0] + dx, mid[1] + 0.018, mid[2]],
            0.0022,
            iron,
        );
    }
    b.block(
        [mid[0], mid[1] - 0.019, mid[2]],
        0.0,
        [0.048, 0.038, 0.005],
        board,
        Some(iron),
    );
    open_book(b, [mid[0], mid[1], mid[2] + 0.0035], 0.019);
}

/// A bench for whoever reads out of doors.
fn reading_bench(b: &mut Builder, x: f32, z: f32, wood: Color) {
    let leg = b.color("wood_dark");
    b.block([x, 0.022, z], 0.0, [0.075, 0.006, 0.026], wood, Some(wood));
    for dx in [-0.03, 0.03] {
        b.beam([x + dx, 0.0, z], [x + dx, 0.022, z], 0.006, leg);
    }
    // A book left open on the seat.
    let (page, cover) = (b.color("parchment"), b.color("cloth_indigo"));
    b.block(
        [x + 0.014, 0.028, z],
        0.3,
        [0.022, 0.003, 0.016],
        cover,
        Some(page),
    );
}

/// The first one: a low hut of logs under thatch, a rack of tally sticks and a shelf of clay
/// tablets by the hide in its door.
fn tablets(b: &mut Builder) {
    let size = [0.22, 0.09, 0.16];
    log_walls(b, [0.0; 3], size);
    thatch(b, [0.0; 3], size, 0.085, false);
    let z = size[2] / 2.0 + 0.014;
    hide_door(b, -0.035, 0.0, z, [0.045, 0.078]);
    // The tablets on a shelf of planks against the wall, in rows.
    let (wood, clay, mark) = (
        b.color("wood_light"),
        b.color("sand_mid"),
        b.color("soil_dark"),
    );
    for y in [0.028, 0.056] {
        b.block(
            [0.055, y, z + 0.008],
            0.0,
            [0.09, 0.005, 0.022],
            wood,
            Some(wood),
        );
        for k in 0..5 {
            let x = 0.022 + k as f32 * 0.017;
            b.block(
                [x, y + 0.005, z + 0.008],
                0.1 * (k as f32 - 2.0),
                [0.013, 0.019, 0.006],
                clay,
                Some(clay),
            );
            for line in [0.01, 0.017] {
                front(
                    b,
                    [x - 0.004, x + 0.004],
                    [y + line, y + line + 0.002],
                    z + 0.0115,
                    mark,
                );
            }
        }
    }
    for x in [0.008, 0.102] {
        b.beam([x, 0.0, z + 0.014], [x, 0.062, z + 0.014], 0.006, wood);
    }
    // The tally sticks, tied by their heads to a pole.
    let (pole, stick, cord) = (
        b.color("wood_dark"),
        b.color("wood_light"),
        b.color("cloth_ochre"),
    );
    for x in [-0.16, -0.095] {
        b.beam([x, 0.0, 0.12], [x, 0.085, 0.12], 0.007, pole);
    }
    b.beam([-0.165, 0.083, 0.12], [-0.09, 0.083, 0.12], 0.006, pole);
    for k in 0..5 {
        let x = -0.152 + k as f32 * 0.012;
        let sway = 0.003 * b.wave(k as f32 * 0.17);
        b.beam([x, 0.083, 0.12], [x + sway, 0.07, 0.12], 0.0016, cord);
        b.beam(
            [x + sway, 0.07, 0.12],
            [x + sway, 0.028, 0.12],
            0.0045,
            stick,
        );
    }
    // The sign: a board on a post by the way in.
    b.beam(
        [-0.075, 0.0, z + 0.04],
        [-0.075, 0.05, z + 0.04],
        0.007,
        pole,
    );
    b.block(
        [-0.075, 0.046, z + 0.04],
        0.0,
        [0.042, 0.032, 0.005],
        stick,
        Some(pole),
    );
    open_book(b, [-0.075, 0.062, z + 0.044], 0.017);
    basket(b, [0.135, 0.0, 0.1], 0.022, b.color("sand_mid"));
}

/// The library of stone: two tall windows full of shelves, a porch with a round light in its
/// gable over a double door, and the book on its sign.
fn stone(b: &mut Builder) {
    let body = [0.32, 0.15, 0.18];
    let (wall, slate, wood, trim) = (
        b.color("aged_paper"),
        b.color("muted_blue"),
        b.color("cloth_moss_dark"),
        b.color("rock_light"),
    );
    b.block([0.0; 3], 0.0, body, wall, None);
    roof_x(b, [0.0; 3], body, 0.085, slate, wall);
    let z = body[2] / 2.0 + 0.004;
    // The porch stands out under a gable of its own.
    b.block([0.0, 0.0, z], 0.0, [0.104, 0.155, 0.03], wall, None);
    b.gable([0.0, 0.0, z], 0.0, [0.104, 0.155, 0.03], 0.055, slate, wall);
    let face = z + 0.016;
    door(b, [0.0, 0.0], [0.056, 0.092], face, wood);
    let (rim, glass) = (b.color("wood_dark"), b.color("window_glass"));
    for (r, color, lift) in [(0.022, rim, 0.0), (0.017, glass, 0.001)] {
        let points: Vec<Point> = (0..10)
            .map(|k| {
                let a = k as f32 * TAU / 10.0;
                [r * a.cos(), 0.138 + r * a.sin(), face + lift + 0.001]
            })
            .collect();
        card(b, &points, color);
    }
    for x in [-0.109, 0.109] {
        book_window(b, x, 0.035, [0.062, 0.085], z, rim);
    }
    for x in [-0.162, 0.162] {
        b.beam([x, 0.0, z - 0.004], [x, body[1], z - 0.004], 0.014, trim);
    }
    b.block(
        [0.0, 0.0, face + 0.012],
        0.0,
        [0.08, 0.008, 0.026],
        trim,
        Some(trim),
    );
    book_sign(b, [0.052, 0.12, face + 0.002]);
    reading_bench(b, -0.112, z + 0.05, b.color("wood_mid"));
    chimney(b, [0.11, 0.16, -0.035], 0.275);
}

/// The library of brick: steps up to a row of columns, a pediment with the book in it and tall
/// windows of shelves to either side.
fn brick(b: &mut Builder) {
    let (wall, trim, roof) = stuff(b, 2);
    let body = [0.34, 0.16, 0.18];
    let z = body[2] / 2.0 + 0.004;
    dress(b, 1, body, -0.15);
    b.block([0.0; 3], 0.0, body, wall, None);
    hip(b, [0.0; 3], body, 0.065, roof);
    portico(b, 0.055, z - 0.004, 0.128, 4);
    door(
        b,
        [0.0, 0.012],
        [0.048, 0.092],
        z + 0.001,
        b.color("wood_dark"),
    );
    let stone = b.color("bone");
    card(
        b,
        &[
            [-0.078, 0.144, z + 0.045],
            [0.078, 0.144, z + 0.045],
            [0.0, 0.196, z + 0.045],
        ],
        stone,
    );
    b.beam(
        [-0.078, 0.144, z + 0.046],
        [0.0, 0.196, z + 0.046],
        0.008,
        trim,
    );
    b.beam(
        [0.078, 0.144, z + 0.046],
        [0.0, 0.196, z + 0.046],
        0.008,
        trim,
    );
    open_book(b, [0.0, 0.162, z + 0.047], 0.022);
    for x in [-0.122, 0.122] {
        book_window(b, x, 0.03, [0.06, 0.105], z, b.color("bone"));
    }
    b.block(
        [0.0, 0.0, z + 0.075],
        0.0,
        [0.12, 0.006, 0.03],
        stone,
        Some(stone),
    );
}

/// The municipal library: a long low block of concrete with a band of shelves behind its glass,
/// a canopy over the door and the box where books are given back.
fn concrete(b: &mut Builder) {
    let (wall, trim, roof) = stuff(b, 3);
    let body = [0.36, 0.13, 0.19];
    let z = body[2] / 2.0 + 0.004;
    dress(b, 2, body, 0.11);
    b.block([0.0; 3], 0.0, body, wall, Some(roof));
    front(b, [-0.168, 0.058], [0.036, 0.108], z, roof);
    shelves(b, [-0.163, 0.053], [0.04, 0.104], z + 0.001, 3);
    for n in 0..=4 {
        let x = -0.163 + n as f32 * 0.054;
        b.beam([x, 0.04, z + 0.004], [x, 0.104, z + 0.004], 0.004, trim);
    }
    door(
        b,
        [0.11, 0.0],
        [0.056, 0.085],
        z,
        b.color("cloth_slate_dark"),
    );
    b.block(
        [0.11, 0.096, z + 0.022],
        0.0,
        [0.09, 0.008, 0.05],
        roof,
        Some(trim),
    );
    // The box for what is given back: a slot and a pile that did not fit.
    let (box_color, slot) = (b.color("cloth_indigo"), b.color("soft_black"));
    b.block(
        [0.165, 0.0, z + 0.035],
        0.0,
        [0.028, 0.05, 0.022],
        box_color,
        Some(trim),
    );
    front(b, [0.157, 0.173], [0.038, 0.042], z + 0.047, slot);
    banner(b, [-0.185, 0.0, z + 0.04], 0.13, "cloth_indigo");
    let board = b.color("bone");
    b.block(
        [0.0, 0.138, z - 0.004],
        0.0,
        [0.085, 0.04, 0.006],
        board,
        Some(trim),
    );
    open_book(b, [0.0, 0.158, z], 0.017);
}

/// The media library: a house of glass with shelves all the way up, a screen by the door and
/// panels on a roof of pale timber.
fn glass(b: &mut Builder) {
    let (timber, white, trim) = (
        b.color("wood_light"),
        b.color("bone"),
        b.color("plaster_shadow"),
    );
    let body = [0.34, 0.15, 0.17];
    let z = body[2] / 2.0 + 0.004;
    b.block([0.0; 3], 0.0, body, white, Some(trim));
    shelves(b, [-0.162, 0.05], [0.006, 0.138], z, 5);
    glazing_frame(b, [-0.162, 0.05], [0.006, 0.138], z + 0.004, 4);
    glazing(b, [0.062, 0.16], [0.09, 0.138], z, 2);
    door(b, [0.11, 0.0], [0.06, 0.084], z, b.color("cloth_slate"));
    b.block(
        [-0.01, 0.15, 0.01],
        0.0,
        [0.38, 0.012, 0.215],
        timber,
        Some(timber),
    );
    let panel = b.color("muted_blue");
    for n in 0..4 {
        let x = -0.13 + n as f32 * 0.075;
        card(
            b,
            &[
                [x - 0.03, 0.164, 0.04],
                [x + 0.03, 0.164, 0.04],
                [x + 0.03, 0.19, -0.03],
                [x - 0.03, 0.19, -0.03],
            ],
            panel,
        );
    }
    let (frame, lit) = (b.color("soft_black"), b.color("water_shallow"));
    b.beam(
        [0.165, 0.0, z + 0.035],
        [0.165, 0.045, z + 0.035],
        0.006,
        trim,
    );
    front(b, [0.147, 0.183], [0.045, 0.085], z + 0.038, frame);
    front(b, [0.151, 0.179], [0.049, 0.081], z + 0.039, lit);
    open_book(b, [0.165, 0.065, z + 0.04], 0.012);
    set(b, "prop_bench_solar", [-0.1, 0.0, z + 0.05], 0.0, 0.85);
}

/// The thin uprights of a wall of glass, with nothing painted between them: what is inside shows.
fn glazing_frame(b: &mut Builder, x: [f32; 2], y: [f32; 2], z: f32, bays: usize) {
    let frame = b.color("bone");
    let step = (x[1] - x[0]) / bays as f32;
    for n in 0..=bays {
        let at = x[0] + n as f32 * step;
        b.beam([at, y[0], z], [at, y[1], z], 0.004, frame);
    }
    for height in [y[0], (y[0] + y[1]) / 2.0, y[1]] {
        b.beam([x[0], height, z], [x[1], height, z], 0.003, frame);
    }
}

/// The automatic archive: white modules, a round hatch where a small craft takes a book out,
/// and the shelves in a tall window.
fn capsules(b: &mut Builder) {
    module(b, [-0.085, 0.0, 0.0], [0.17, 0.1, 0.16], false);
    module(b, [-0.085, 0.1, -0.01], [0.13, 0.07, 0.13], true);
    module(b, [0.09, 0.0, 0.0], [0.16, 0.13, 0.17], false);
    let z = 0.0885;
    slide_door(b, 0.09, 0.008, z, [0.054, 0.085]);
    let left = 0.0835;
    shelves(b, [-0.15, -0.02], [0.03, 0.086], left, 2);
    glazing_frame(b, [-0.15, -0.02], [0.03, 0.086], left + 0.004, 3);
    let (white, dark) = (b.color("bone"), b.color("soft_black"));
    let hatch: Vec<Point> = (0..10)
        .map(|k| {
            let a = k as f32 * TAU / 10.0;
            [0.152 + 0.018 * a.cos(), 0.06 + 0.018 * a.sin(), z + 0.002]
        })
        .collect();
    card(b, &hatch, dark);
    let hover = 0.006 * b.wave(0.0);
    let craft = [0.165, 0.145 + hover, 0.11];
    drone(b, craft, 1.0);
    b.block(
        [craft[0], craft[1] - 0.026, craft[2]],
        0.0,
        [0.018, 0.012, 0.014],
        b.color("cloth_madder"),
        Some(white),
    );
    cylinder(
        b,
        [-0.01, 0.1, 0.06],
        [-0.01, 0.175, 0.06],
        0.004,
        6,
        white,
        None,
    );
    open_book(b, [-0.01, 0.195, 0.065], 0.024);
}

/// The library in a garden: a white dome under turf, an arc of shelves to either side of the way
/// in and a deck with cushions for whoever reads out of doors.
fn garden(b: &mut Builder) {
    let (white, trim, deck) = (
        b.color("bone"),
        b.color("plaster_shadow"),
        b.color("wood_light"),
    );
    let body = [0.3, 0.11, 0.17];
    let z = body[2] / 2.0 + 0.004;
    dress(b, 6, body, 0.0);
    b.block([0.0; 3], 0.0, body, white, Some(trim));
    green_roof(b, body, 0);
    Drum::new([0.0, 0.115, -0.01], [0.075, 0.062], 0.03, 12).draw(b, white, None);
    let glass = b.color("window_glass");
    ball(
        b,
        [0.0, 0.145, -0.01],
        [0.062, 0.04, 0.062],
        0.0,
        [glass; 3],
    );
    for x in [-0.092, 0.092] {
        // A window with a rounded head and shelves in it.
        shelves(b, [x - 0.038, x + 0.038], [0.014, 0.078], z, 3);
        let head: Vec<Point> = (0..=8)
            .map(|k| {
                let a = k as f32 * PI / 8.0;
                [x + 0.038 * a.cos(), 0.078 + 0.018 * a.sin(), z + 0.001]
            })
            .collect();
        for pair in head.windows(2) {
            b.beam(pair[0], pair[1], 0.006, trim);
        }
    }
    door(b, [0.0, 0.0], [0.052, 0.088], z, b.color("cloth_moss"));
    b.block(
        [-0.1, 0.0, z + 0.05],
        0.0,
        [0.11, 0.008, 0.07],
        deck,
        Some(deck),
    );
    for (x, cloth) in [(-0.125, "cloth_berry"), (-0.075, "cloth_ochre")] {
        let color = b.color(cloth);
        leafy(
            b,
            [x, 0.016, z + 0.055],
            [0.017, 0.009, 0.017],
            0.0,
            [color; 3],
        );
    }
    let leaf = b.color("leaf_mid");
    let greens = [b.shade(leaf), leaf, b.tint(leaf)];
    for (x, r) in [(0.135, 0.03), (0.16, 0.02)] {
        leafy(b, [x, r, z + 0.02], [r, r * 1.1, r], x, greens);
    }
    open_book(b, [0.0, 0.11, z + 0.006], 0.022);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::forms::{in_look, LOOKS};
    use crate::kit::{bounds, build, find, metres, PERSON};
    use crate::palette::Palette;

    #[test]
    fn every_era_has_a_library_of_its_own() {
        let ids: std::collections::BTreeSet<&str> = (0..LOOKS)
            .map(|look| in_look("building_library", look))
            .collect();
        assert_eq!(ids.len(), usize::from(LOOKS), "{ids:?}");
        for id in ids {
            assert!(find(id).is_some(), "{id}");
        }
    }

    #[test]
    fn a_library_fits_its_tile_and_stays_under_the_lighthouse() {
        let palette = Palette::load().unwrap();
        let tall = |id: &str| metres(&build(find(id).unwrap(), &palette).0);
        for model in MODELS {
            let (mut mesh, missing) = build(model, &palette);
            assert!(missing.is_empty(), "{}: {missing:?}", model.id);
            assert!(
                tall(model.id) <= tall("building_lighthouse"),
                "{} is {} m",
                model.id,
                tall(model.id)
            );
            crate::kit::centre(&mut mesh);
            let (low, high) = bounds(&mesh);
            let reach = low[0].abs().max(high[0]).hypot(low[2].abs().max(high[2]));
            assert!(reach <= 0.45, "{} reaches {reach}", model.id);
        }
    }

    /// Books are seen from the street, and there is one door a person can go in by.
    #[test]
    fn a_library_shows_its_books_and_has_a_door() {
        let palette = Palette::load().unwrap();
        for model in MODELS {
            let mut b = Builder::new(&palette);
            (model.build)(&mut b);
            // The oldest keeps tablets, not bound books.
            if model.id != "era0_library" {
                let spines = SPINES
                    .iter()
                    .filter(|name| b.mesh.colors.contains(&b.color(name)))
                    .count();
                assert!(spines >= 4, "{}: {spines} colors of spine", model.id);
            }
            assert_eq!(b.doors.len(), 1, "{}", model.id);
            let door = b.doors[0];
            assert!(
                door.height >= PERSON * 0.95 && door.width >= PERSON * 0.45,
                "{}: nobody gets through {door:?}",
                model.id
            );
        }
    }
}
