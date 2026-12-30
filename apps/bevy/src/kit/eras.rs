//! The town hall and the buildings of a town's work as later eras build them. The agrarian look
//! is the kit's own (`buildings`); here are brick and iron for the industrial era, concrete and
//! glass for the electric one, and white walls, turf and panels for the last. The other three
//! have a file each (`origins`, `network`, `automation`). `forms::in_look` picks the one a town
//! shows.
use super::buildings::{card, chimney, cylinder, door, front, hip, pane, roof_x, Drum};
use super::disasters::smoke;
use super::forms::AGRARIAN;
use super::shapes::{ball, leafy};
use super::works::portico;
use super::{set, Builder, Model};
use std::f32::consts::TAU;

/// The buildings that change with the era, by the id of their first form.
pub const CHANGING: [&str; 8] = [
    "building_civic",
    "building_market",
    "building_workshop",
    "building_granary",
    "building_mill",
    "building_watchtower",
    "building_school",
    "building_library",
];

/// The building named `era<look>_<name>`, or the building itself in the agrarian look and when it
/// has no such form. `forms::in_look` is what the view asks.
pub(super) fn building_in_look(id: &'static str, look: u8) -> &'static str {
    match id.strip_prefix("building_") {
        Some(name) if look != AGRARIAN => {
            super::find(&format!("era{look}_{name}")).map_or(id, |model| model.id)
        }
        _ => id,
    }
}

pub const MODELS: &[Model] = &[
    Model {
        id: "era2_civic",
        nombre: "Casa consistorial",
        build: |b| hall(b, 2),
    },
    Model {
        id: "era3_civic",
        nombre: "Ayuntamiento moderno",
        build: |b| hall(b, 3),
    },
    Model {
        id: "era6_civic",
        nombre: "Asamblea",
        build: |b| hall(b, 6),
    },
    Model {
        id: "era2_market",
        nombre: "Mercado de hierro",
        build: |b| market(b, 2),
    },
    Model {
        id: "era3_market",
        nombre: "Supermercado",
        build: |b| market(b, 3),
    },
    Model {
        id: "era6_market",
        nombre: "Mercado bajo placas",
        build: |b| market(b, 6),
    },
    Model {
        id: "era2_workshop",
        nombre: "Taller mecánico",
        build: |b| workshop(b, 2),
    },
    Model {
        id: "era3_workshop",
        nombre: "Taller",
        build: |b| workshop(b, 3),
    },
    Model {
        id: "era6_workshop",
        nombre: "Taller de fabricación",
        build: |b| workshop(b, 6),
    },
    Model {
        id: "era2_granary",
        nombre: "Almacén de grano",
        build: |b| granary(b, 2),
    },
    Model {
        id: "era3_granary",
        nombre: "Elevador de grano",
        build: |b| granary(b, 3),
    },
    Model {
        id: "era6_granary",
        nombre: "Depósito climatizado",
        build: |b| granary(b, 6),
    },
    Model {
        id: "era2_mill",
        nombre: "Molino de vapor",
        build: |b| mill(b, 2),
    },
    Model {
        id: "era3_mill",
        nombre: "Harinera",
        build: |b| mill(b, 3),
    },
    Model {
        id: "era6_mill",
        nombre: "Molino eléctrico",
        build: |b| mill(b, 6),
    },
    Model {
        id: "era6_power",
        nombre: "Aerogenerador",
        build: turbine,
    },
    Model {
        id: "era2_watchtower",
        nombre: "Cuartelillo",
        build: |b| watch(b, 2),
    },
    Model {
        id: "era3_watchtower",
        nombre: "Puesto de guardia",
        build: |b| watch(b, 3),
    },
    Model {
        id: "era6_watchtower",
        nombre: "Mástil de vigilancia",
        build: |b| watch(b, 6),
    },
    Model {
        id: "era2_school",
        nombre: "Escuela de ladrillo",
        build: |b| school(b, 2),
    },
    Model {
        id: "era3_school",
        nombre: "Colegio",
        build: |b| school(b, 3),
    },
    Model {
        id: "era6_school",
        nombre: "Aula abierta",
        build: |b| school(b, 6),
    },
];

/// The walls, trim and roof of a look: brick and slate, concrete and tar, white and turf.
pub(super) fn stuff(b: &Builder, look: u8) -> ([f32; 4], [f32; 4], [f32; 4]) {
    match look {
        2 => (
            b.color("terracotta"),
            b.color("cloth_madder_dark"),
            b.color("rock_mid"),
        ),
        3 => (
            b.color("plaster_shadow"),
            b.color("rock_light"),
            b.color("rock_dark"),
        ),
        _ => (
            b.color("bone"),
            b.color("plaster_shadow"),
            b.color("grass_mid"),
        ),
    }
}

/// A roof of turf over a block, with panels tilted to the sun on it.
pub(super) fn green_roof(b: &mut Builder, size: [f32; 3], panels: usize) {
    let turf = b.color("grass_mid");
    let tones = [b.shade(turf), turf, b.tint(turf)];
    leafy(
        b,
        [0.0, size[1] + 0.005, 0.0],
        [size[0] * 0.53, 0.02, size[2] * 0.54],
        0.2,
        tones,
    );
    let panel = b.color("muted_blue");
    for n in 0..panels {
        let x = (n as f32 - (panels - 1) as f32 / 2.0) * 0.07;
        card(
            b,
            &[
                [x - 0.028, size[1] + 0.028, 0.02],
                [x + 0.028, size[1] + 0.028, 0.02],
                [x + 0.028, size[1] + 0.052, -0.02],
                [x - 0.028, size[1] + 0.052, -0.02],
            ],
            panel,
        );
    }
}

/// What each era leaves round the foot and the top of its buildings, so that none is a bare
/// box: a stone plinth, a string course, a doorstep, a downpipe and a lamp for brick; a
/// parapet, plant on the roof, a doorstep and planters for concrete; planters, a strip of
/// light along the foot and a seat for the last eras. `size` is the body, `door` where its
/// door is along the front.
pub(super) fn dress(b: &mut Builder, look: u8, size: [f32; 3], door: f32) {
    let z = size[2] / 2.0;
    let leaf = b.color("leaf_mid");
    let greens = [b.shade(leaf), leaf, b.tint(leaf)];
    match look {
        1 => {
            let (stone, iron) = (b.color("rock_light"), b.color("rock_dark"));
            b.block(
                [0.0; 3],
                0.0,
                [size[0] + 0.01, 0.012, size[2] + 0.01],
                stone,
                Some(stone),
            );
            b.block(
                [0.0, size[1] * 0.52, 0.0],
                0.0,
                [size[0] + 0.006, 0.005, size[2] + 0.006],
                stone,
                Some(stone),
            );
            b.block(
                [door, 0.0, z + 0.014],
                0.0,
                [0.06, 0.007, 0.022],
                stone,
                Some(stone),
            );
            let x = size[0] / 2.0 - 0.008;
            b.beam([x, 0.012, z + 0.004], [x, size[1], z + 0.004], 0.004, iron);
            set(b, "prop_gaslamp", [door + 0.06, 0.0, z + 0.04], 0.0, 0.7);
        }
        2 => {
            let (rim, plant, soft) = (b.color("rock_light"), b.color("rock_mid"), b.color("bone"));
            // A parapet round the flat roof, and what stands on it.
            for (at, long) in [
                ([0.0, size[1], z], [size[0] + 0.008, 0.012, 0.008]),
                ([0.0, size[1], -z], [size[0] + 0.008, 0.012, 0.008]),
                (
                    [size[0] / 2.0, size[1], 0.0],
                    [0.008, 0.012, size[2] + 0.008],
                ),
                (
                    [-size[0] / 2.0, size[1], 0.0],
                    [0.008, 0.012, size[2] + 0.008],
                ),
            ] {
                b.block(at, 0.0, long, rim, Some(rim));
            }
            b.block(
                [size[0] * 0.22, size[1], -size[2] * 0.2],
                0.0,
                [0.04, 0.02, 0.03],
                plant,
                Some(rim),
            );
            let mast = [-size[0] * 0.3, size[1], -size[2] * 0.25];
            b.beam(mast, [mast[0], mast[1] + 0.05, mast[2]], 0.003, plant);
            b.beam(
                [mast[0] - 0.014, mast[1] + 0.04, mast[2]],
                [mast[0] + 0.014, mast[1] + 0.04, mast[2]],
                0.002,
                plant,
            );
            b.block(
                [door, 0.0, z + 0.016],
                0.0,
                [0.07, 0.006, 0.026],
                rim,
                Some(rim),
            );
            for side in [-1.0, 1.0] {
                let x = door + side * 0.05;
                b.block(
                    [x, 0.0, z + 0.02],
                    0.0,
                    [0.022, 0.014, 0.022],
                    soft,
                    Some(rim),
                );
                leafy(b, [x, 0.028, z + 0.02], [0.013, 0.014, 0.013], side, greens);
            }
        }
        _ => {
            let (shell, light) = (b.color("bone"), b.color("water_foam"));
            b.block(
                [0.0, 0.0, z + 0.002],
                0.0,
                [size[0] * 0.9, 0.004, 0.004],
                light,
                Some(light),
            );
            for side in [-1.0, 1.0] {
                let x = door + side * 0.055;
                b.block(
                    [x, 0.0, z + 0.022],
                    0.0,
                    [0.024, 0.016, 0.024],
                    shell,
                    Some(shell),
                );
                leafy(
                    b,
                    [x, 0.032, z + 0.022],
                    [0.015, 0.018, 0.015],
                    side * 1.3,
                    greens,
                );
            }
        }
    }
}

/// A banner that hangs from a bar on a pole. A building stands every way round, so whatever
/// flies from it by itself would fly against the wind of the island: only `prop_flag` does,
/// which `streets.rs` turns.
pub(super) fn banner(b: &mut Builder, foot: [f32; 3], high: f32, color: &str) {
    let (pole, cloth) = (b.color("rock_light"), b.color(color));
    let top = foot[1] + high;
    b.beam(foot, [foot[0], top + 0.006, foot[2]], 0.005, pole);
    let front = foot[2] + 0.005;
    b.beam(
        [foot[0] - 0.02, top, front],
        [foot[0] + 0.02, top, front],
        0.004,
        pole,
    );
    // Only its foot stirs.
    let stir = 0.005 + 0.005 * b.wave(foot[0] * 20.0);
    let low = top - (high * 0.5).min(0.055);
    card(
        b,
        &[
            [foot[0] - 0.017, top, front + 0.002],
            [foot[0] - 0.017, low, front + stir],
            [foot[0], low - 0.008, front + stir],
            [foot[0] + 0.017, low, front + stir],
            [foot[0] + 0.017, top, front + 0.002],
        ],
        cloth,
    );
}

fn hall(b: &mut Builder, look: u8) {
    let (wall, trim, roof) = stuff(b, look);
    let size = [0.34, 0.16, 0.22];
    let z = size[2] / 2.0 + 0.004;
    match look {
        2 => {
            // Brick and stone, a clock tower over the door and columns before it.
            dress(b, 1, size, -0.145);
            b.block([0.0; 3], 0.0, size, wall, None);
            roof_x(b, [0.0; 3], size, 0.07, roof, trim);
            let stone = b.color("rock_light");
            b.block(
                [0.0, 0.0, z - 0.03],
                0.0,
                [0.08, 0.3, 0.08],
                stone,
                Some(trim),
            );
            b.cone(
                [0.0, 0.3, z - 0.03],
                0.058,
                0.07,
                4,
                roof,
                std::f32::consts::FRAC_PI_4,
            );
            let face = b.color("bone");
            cylinder(
                b,
                [0.0, 0.25, z + 0.012],
                [0.0, 0.25, z + 0.016],
                0.024,
                10,
                face,
                Some(face),
            );
            let hand = b.color("soft_black");
            let turn = b.phase() * TAU;
            b.beam(
                [0.0, 0.25, z + 0.018],
                [0.016 * turn.sin(), 0.25 + 0.016 * turn.cos(), z + 0.018],
                0.003,
                hand,
            );
            b.beam(
                [0.0, 0.25, z + 0.018],
                [0.008, 0.258, z + 0.018],
                0.004,
                hand,
            );
            door(
                b,
                [0.0, 0.012],
                [0.05, 0.09],
                z + 0.012,
                b.color("wood_dark"),
            );
            for x in [-0.12, -0.07, 0.07, 0.12] {
                pane(b, x, 0.035, [0.03, 0.05], z);
                pane(b, x, 0.105, [0.03, 0.04], z);
            }
            portico(b, 0.13, z + 0.012, 0.12, 6);
        }
        3 => {
            // Concrete and a wall of glass, a canopy on thin posts and a row of banners.
            dress(b, 2, size, 0.0);
            // The town's arms over the door, and steps up to it.
            let (gold, stone) = (b.color("pale_gold"), b.color("rock_light"));
            cylinder(
                b,
                [0.0, 0.115, z + 0.003],
                [0.0, 0.115, z + 0.006],
                0.018,
                8,
                gold,
                Some(gold),
            );
            for (n, deep) in [0.05, 0.035].into_iter().enumerate() {
                let y = n as f32 * 0.006;
                b.block(
                    [0.0, y, z + 0.075 + deep / 2.0],
                    0.0,
                    [0.16, 0.006, deep],
                    stone,
                    Some(stone),
                );
            }
            b.block([0.0; 3], 0.0, size, wall, Some(roof));
            b.block(
                [0.0, size[1], 0.0],
                0.0,
                [size[0] + 0.02, 0.012, size[2] + 0.02],
                trim,
                Some(roof),
            );
            let glass = b.color("window_glass");
            front(b, [-0.15, 0.15], [0.02, 0.14], z, glass);
            for n in 0..7 {
                let x = -0.15 + n as f32 * 0.05;
                b.beam([x, 0.02, z + 0.001], [x, 0.14, z + 0.001], 0.004, trim);
            }
            b.beam(
                [-0.15, 0.08, z + 0.001],
                [0.15, 0.08, z + 0.001],
                0.004,
                trim,
            );
            b.block(
                [0.0, 0.075, z + 0.04],
                0.0,
                [0.12, 0.008, 0.08],
                trim,
                Some(trim),
            );
            for x in [-0.055, 0.055] {
                b.beam([x, 0.0, z + 0.075], [x, 0.075, z + 0.075], 0.006, roof);
            }
            door(b, [0.0, 0.0], [0.05, 0.07], z + 0.002, b.color("rock_dark"));
            for (n, x) in [-0.14, -0.1, 0.1, 0.14].into_iter().enumerate() {
                banner(
                    b,
                    [x, 0.0, z + 0.09],
                    0.14,
                    ["cloth_madder", "cloth_indigo", "cloth_ochre", "bone"][n],
                );
            }
        }
        _ => {
            // A round hall of white walls and glass under turf, open to whoever walks in.
            Drum::new([0.0; 3], [0.15, 0.15], 0.1, 12).draw(b, wall, Some(trim));
            let glass = b.color("window_glass");
            Drum::new([0.0, 0.03, 0.0], [0.152, 0.152], 0.05, 12).draw(b, glass, None);
            let turf = b.color("grass_mid");
            ball(
                b,
                [0.0, 0.1, 0.0],
                [0.15, 0.07, 0.15],
                0.0,
                [trim, turf, b.tint(turf)],
            );
            Drum::new([0.0, 0.16, 0.0], [0.04, 0.03], 0.02, 8).draw(b, glass, Some(wall));
            front(
                b,
                [-0.03, 0.03],
                [0.0, 0.075],
                0.15 * (TAU / 24.0).cos() + 0.004,
                b.color("wood_light"),
            );
            for a in [0.9_f32, 2.2] {
                let panel = b.color("muted_blue");
                let (dx, dz) = (a.cos(), a.sin());
                b.beam(
                    [0.2 * dx, 0.0, 0.2 * dz],
                    [0.2 * dx, 0.05, 0.2 * dz],
                    0.005,
                    trim,
                );
                card(
                    b,
                    &[
                        [0.2 * dx - 0.03, 0.04, 0.2 * dz + 0.02],
                        [0.2 * dx + 0.03, 0.04, 0.2 * dz + 0.02],
                        [0.2 * dx + 0.03, 0.07, 0.2 * dz - 0.02],
                        [0.2 * dx - 0.03, 0.07, 0.2 * dz - 0.02],
                    ],
                    panel,
                );
            }
        }
    }
}

fn market(b: &mut Builder, look: u8) {
    let (wall, trim, roof) = stuff(b, look);
    let size = [0.32, 0.12, 0.22];
    let z = size[2] / 2.0 + 0.004;
    match look {
        2 => {
            // An iron market hall: thin columns, glass between them, a roof with a lantern.
            let (iron, glass) = (b.color("rock_dark"), b.color("window_glass"));
            b.block([0.0; 3], 0.0, [size[0], 0.03, size[2]], wall, Some(trim));
            b.block(
                [0.0, 0.03, 0.0],
                0.0,
                [size[0] - 0.01, 0.09, size[2] - 0.01],
                glass,
                None,
            );
            for n in 0..7 {
                let x = -0.155 + n as f32 * 0.0517;
                b.beam([x, 0.0, z], [x, size[1], z], 0.006, iron);
            }
            b.beam([-0.16, 0.075, z], [0.16, 0.075, z], 0.004, iron);
            roof_x(b, [0.0; 3], size, 0.06, roof, iron);
            b.block(
                [0.0, size[1] + 0.05, 0.0],
                0.0,
                [0.16, 0.025, 0.05],
                glass,
                Some(roof),
            );
            door(b, [0.0, 0.0], [0.06, 0.09], z + 0.002, iron);
        }
        3 => {
            // A supermarket: a long box, a glass front, a sign over it and trolleys outside.
            dress(b, 2, size, -0.11);
            b.block([0.0; 3], 0.0, size, wall, Some(roof));
            let (glass, sign, iron) = (
                b.color("window_glass"),
                b.color("cloth_madder"),
                b.color("rock_light"),
            );
            front(b, [-0.15, 0.15], [0.0, 0.07], z, glass);
            for x in [-0.075, 0.0, 0.075] {
                b.beam([x, 0.0, z + 0.001], [x, 0.07, z + 0.001], 0.004, trim);
            }
            front(b, [-0.11, 0.11], [0.08, 0.112], z, sign);
            front(b, [-0.09, 0.09], [0.09, 0.102], z + 0.001, b.color("bone"));
            for n in 0..3 {
                let x = 0.07 + n as f32 * 0.022;
                b.block([x, 0.008, z + 0.05], 0.0, [0.016, 0.018, 0.022], iron, None);
                b.beam(
                    [x - 0.008, 0.0, z + 0.05],
                    [x + 0.008, 0.0, z + 0.05],
                    0.006,
                    roof,
                );
            }
            b.block(
                [-0.1, size[1], -0.03],
                0.0,
                [0.06, 0.025, 0.05],
                trim,
                Some(roof),
            );
        }
        _ => {
            // Stalls again, as at the beginning, but under a canopy of panels among planters.
            let (post, panel, wood) = (
                b.color("bone"),
                b.color("muted_blue"),
                b.color("wood_light"),
            );
            b.block([0.0; 3], 0.0, [size[0], 0.01, size[2]], trim, Some(wall));
            for x in [-0.14, 0.0, 0.14] {
                for pz in [-0.09, 0.09] {
                    b.beam([x, 0.0, pz], [x, 0.13, pz], 0.008, post);
                }
            }
            card(
                b,
                &[
                    [-0.17, 0.13, 0.12],
                    [0.17, 0.13, 0.12],
                    [0.17, 0.16, -0.12],
                    [-0.17, 0.16, -0.12],
                ],
                panel,
            );
            for n in 1..6 {
                let x = -0.17 + n as f32 * 0.0567;
                b.beam([x, 0.131, 0.12], [x, 0.161, -0.12], 0.003, post);
            }
            let goods = [
                b.color("berry"),
                b.color("leaf_light"),
                b.color("pale_gold"),
            ];
            for (n, x) in [-0.08, 0.08].into_iter().enumerate() {
                b.block([x, 0.01, 0.02], 0.0, [0.09, 0.03, 0.04], wood, Some(wood));
                for k in 0..3 {
                    leafy(
                        b,
                        [x - 0.028 + k as f32 * 0.028, 0.048, 0.02],
                        [0.011, 0.009, 0.011],
                        k as f32,
                        [goods[(n + k) % 3]; 3],
                    );
                }
            }
            let leaf = b.color("leaf_mid");
            for x in [-0.15, 0.15] {
                b.block([x, 0.01, 0.1], 0.0, [0.03, 0.02, 0.03], wall, Some(wall));
                leafy(
                    b,
                    [x, 0.045, 0.1],
                    [0.018, 0.02, 0.018],
                    x,
                    [b.shade(leaf), leaf, b.tint(leaf)],
                );
            }
        }
    }
}

fn workshop(b: &mut Builder, look: u8) {
    let (wall, trim, roof) = stuff(b, look);
    let size = [0.24, 0.12, 0.18];
    let z = size[2] / 2.0 + 0.004;
    b.block(
        [0.0; 3],
        0.0,
        size,
        wall,
        if look == 2 { None } else { Some(trim) },
    );
    let iron = b.color("rock_dark");
    match look {
        2 => {
            // A machine shop: a sawtooth of north lights, a short stack, a belt wheel turning.
            dress(b, 1, size, 0.06);
            // The north lights: a row of glazed ridges along the roof.
            let glass = b.color("window_glass");
            for n in 0..3 {
                let x = -0.07 + n as f32 * 0.07;
                card(
                    b,
                    &[
                        [x - 0.022, size[1] + 0.034, 0.05],
                        [x - 0.022, size[1] + 0.034, -0.05],
                        [x - 0.022, size[1] + 0.058, -0.05],
                        [x - 0.022, size[1] + 0.058, 0.05],
                    ],
                    glass,
                );
                card(
                    b,
                    &[
                        [x - 0.022, size[1] + 0.058, 0.05],
                        [x - 0.022, size[1] + 0.058, -0.05],
                        [x + 0.022, size[1] + 0.034, -0.05],
                        [x + 0.022, size[1] + 0.034, 0.05],
                    ],
                    roof,
                );
            }
            roof_x(b, [0.0; 3], size, 0.05, roof, trim);
            front(
                b,
                [-0.1, -0.02],
                [0.03, 0.09],
                z,
                b.color("window_glass_lo"),
            );
            door(b, [0.06, 0.0], [0.06, 0.085], z, iron);
            Drum::new([-0.09, size[1], -0.04], [0.02, 0.015], 0.13, 8).draw(b, wall, Some(iron));
            if b.step.is_some() {
                smoke(b, [-0.09, size[1] + 0.14, -0.04], 2, 0.5);
            }
            let hub = [size[0] / 2.0 + 0.008, 0.05, 0.0];
            cylinder(
                b,
                [hub[0] - 0.004, hub[1], hub[2]],
                [hub[0] + 0.004, hub[1], hub[2]],
                0.035,
                10,
                iron,
                Some(trim),
            );
            let turn = b.phase() * TAU;
            b.beam(
                [
                    hub[0] + 0.005,
                    hub[1] - 0.03 * turn.sin(),
                    hub[2] - 0.03 * turn.cos(),
                ],
                [
                    hub[0] + 0.005,
                    hub[1] + 0.03 * turn.sin(),
                    hub[2] + 0.03 * turn.cos(),
                ],
                0.005,
                b.color("bone"),
            );
        }
        3 => {
            // A garage: a roller door half up, a workbench inside, a sign and tyres outside.
            dress(b, 2, size, 0.075);
            // An oil drum and a jack by the door: work spills out on to the yard.
            Drum::new([0.11, 0.0, z + 0.03], [0.012, 0.012], 0.03, 8).draw(
                b,
                b.color("cloth_indigo"),
                Some(iron),
            );
            b.block(
                [-0.03, 0.0, z + 0.05],
                0.0,
                [0.04, 0.008, 0.016],
                b.color("cloth_madder"),
                Some(iron),
            );
            front(b, [-0.09, 0.03], [0.0, 0.085], z, b.color("soft_black"));
            let lift = 0.01 * b.wave(0.0).max(0.0);
            front(b, [-0.09, 0.03], [0.055 + lift, 0.09], z + 0.001, trim);
            for y in [0.065, 0.075, 0.085] {
                b.beam(
                    [-0.09, y + lift * 0.5, z + 0.002],
                    [0.03, y + lift * 0.5, z + 0.002],
                    0.0018,
                    iron,
                );
            }
            door(b, [0.075, 0.0], [0.034, 0.07], z, iron);
            front(b, [-0.09, 0.1], [0.096, 0.114], z, b.color("cloth_ochre"));
            for (x, y) in [(-0.105, 0.012), (-0.105, 0.03)] {
                cylinder(
                    b,
                    [x, y, z + 0.02],
                    [x, y, z + 0.032],
                    0.014,
                    8,
                    b.color("soft_black"),
                    Some(iron),
                );
            }
            b.block(
                [0.05, size[1], -0.02],
                0.0,
                [0.05, 0.02, 0.05],
                trim,
                Some(roof),
            );
        }
        _ => {
            // A fabrication shop: glass, turf, and an arm that builds without a smith.
            dress(b, 3, size, 0.075);
            green_roof(b, size, 2);
            front(b, [-0.1, 0.04], [0.012, 0.09], z, b.color("window_glass"));
            door(b, [0.075, 0.0], [0.034, 0.07], z, b.color("wood_light"));
            let arm = b.color("pale_gold");
            let reach = 0.5 + 0.5 * b.wave(0.0);
            let base = [-0.03, 0.0, z + 0.05];
            Drum::new(base, [0.014, 0.011], 0.02, 8).draw(b, iron, Some(arm));
            let elbow = [base[0] + 0.012, 0.07 - 0.015 * reach, base[2]];
            let hand = [base[0] + 0.04, 0.05 - 0.02 * reach, base[2] + 0.01];
            b.beam([base[0], 0.02, base[2]], elbow, 0.008, arm);
            b.beam(elbow, hand, 0.006, arm);
            b.block(
                [0.03, 0.0, z + 0.06],
                0.0,
                [0.03, 0.012 + 0.01 * reach, 0.03],
                trim,
                Some(trim),
            );
        }
    }
}

fn granary(b: &mut Builder, look: u8) {
    let (wall, trim, roof) = stuff(b, look);
    match look {
        2 => {
            // A brick grain store on a stone plinth, a hoist over its loading door.
            dress(b, 1, [0.2, 0.16, 0.15], 0.0);
            let size = [0.2, 0.16, 0.15];
            b.block([0.0; 3], 0.0, size, wall, None);
            b.gable([0.0; 3], 0.0, size, 0.06, roof, trim);
            let z = size[2] / 2.0 + 0.004;
            door(b, [0.0, 0.0], [0.05, 0.07], z, b.color("wood_dark"));
            door(b, [0.0, 0.095], [0.04, 0.05], z, b.color("wood_dark"));
            let wood = b.color("wood_dark");
            b.beam([0.0, 0.2, z - 0.02], [0.0, 0.2, z + 0.04], 0.008, wood);
            let swing = 0.006 * b.wave(0.0);
            b.beam(
                [0.0, 0.2, z + 0.035],
                [swing, 0.12, z + 0.035],
                0.002,
                b.color("thatch_dark"),
            );
            ball(
                b,
                [swing, 0.11, z + 0.035],
                [0.014, 0.012, 0.012],
                0.0,
                [
                    b.color("dust"),
                    b.color("aged_paper"),
                    b.color("aged_paper"),
                ],
            );
        }
        3 => {
            // A grain elevator: concrete bins in a row and the head house over them.
            for x in [-0.07, 0.0, 0.07] {
                Drum::new([x, 0.0, 0.0], [0.04, 0.04], 0.24, 10).draw(b, wall, Some(trim));
            }
            b.block([0.0, 0.24, 0.0], 0.0, [0.2, 0.05, 0.05], trim, Some(roof));
            b.block([0.12, 0.0, 0.0], 0.0, [0.05, 0.32, 0.06], wall, Some(roof));
            b.beam([0.12, 0.3, 0.0], [0.0, 0.29, 0.0], 0.012, roof);
        }
        _ => {
            // A cool store sunk in the ground, turf over it, a vent turning and a wide door.
            dress(b, 3, [0.22, 0.08, 0.16], 0.0);
            let size = [0.22, 0.08, 0.16];
            b.block([0.0; 3], 0.0, size, wall, Some(trim));
            green_roof(b, size, 1);
            let z = size[2] / 2.0 + 0.004;
            front(b, [-0.05, 0.05], [0.0, 0.065], z, b.color("rock_light"));
            for y in [0.02, 0.04] {
                b.beam([-0.05, y, z + 0.001], [0.05, y, z + 0.001], 0.002, trim);
            }
            let turn = b.phase() * TAU;
            let hub = [0.08, size[1] + 0.05, -0.03];
            b.beam([hub[0], size[1], hub[2]], hub, 0.008, trim);
            b.beam(
                [
                    hub[0] - 0.02 * turn.cos(),
                    hub[1],
                    hub[2] - 0.02 * turn.sin(),
                ],
                [
                    hub[0] + 0.02 * turn.cos(),
                    hub[1],
                    hub[2] + 0.02 * turn.sin(),
                ],
                0.006,
                roof,
            );
        }
    }
}

fn mill(b: &mut Builder, look: u8) {
    let (wall, trim, roof) = stuff(b, look);
    match look {
        2 => {
            // A steam mill: four floors of brick, small windows, a stack and sacks at the door.
            dress(b, 1, [0.16, 0.26, 0.14], 0.0);
            // The firm's name in a painted band under the eaves, and a hoist door in the gable.
            front(b, [-0.06, 0.06], [0.235, 0.252], 0.074, b.color("bone"));
            b.beam(
                [-0.045, 0.2435, 0.0745],
                [0.045, 0.2435, 0.0745],
                0.003,
                b.color("soft_black"),
            );
            let size = [0.16, 0.26, 0.14];
            b.block([0.0; 3], 0.0, size, wall, None);
            b.gable([0.0; 3], 0.0, size, 0.05, roof, trim);
            let z = size[2] / 2.0 + 0.004;
            door(b, [0.0, 0.0], [0.04, 0.065], z, b.color("wood_dark"));
            for floor in 0..3 {
                for x in [-0.045, 0.045] {
                    pane(b, x, 0.085 + floor as f32 * 0.055, [0.022, 0.03], z);
                }
            }
            chimney(b, [0.1, 0.0, -0.03], 0.3);
            for (x, pz) in [(-0.05, z + 0.03), (-0.03, z + 0.045)] {
                ball(
                    b,
                    [x, 0.012, pz],
                    [0.016, 0.013, 0.012],
                    0.0,
                    [
                        b.color("dust"),
                        b.color("aged_paper"),
                        b.color("aged_paper"),
                    ],
                );
            }
        }
        3 => {
            // A flour mill: a tall concrete block, a silo beside it and a pipe between them.
            // Windows down its side, a loading dock under a canopy with a lorry's worth of
            // sacks, the firm's name, and a ladder up the silo.
            let (glass, rim, sack, dark) = (
                b.color("window_glass"),
                b.color("rock_light"),
                b.color("aged_paper"),
                b.color("rock_dark"),
            );
            for (at, long) in [
                ([-0.04, 0.3, 0.07], [0.148, 0.012, 0.008]),
                ([-0.04, 0.3, -0.07], [0.148, 0.012, 0.008]),
                ([0.03, 0.3, 0.0], [0.008, 0.012, 0.148]),
                ([-0.11, 0.3, 0.0], [0.008, 0.012, 0.148]),
            ] {
                b.block(at, 0.0, long, rim, Some(rim));
            }
            b.block(
                [-0.07, 0.3, -0.02],
                0.0,
                [0.04, 0.03, 0.04],
                trim,
                Some(rim),
            );
            front(
                b,
                [-0.1, 0.02],
                [0.262, 0.286],
                0.0742,
                b.color("cloth_madder"),
            );
            front(b, [-0.085, 0.005], [0.27, 0.278], 0.0748, b.color("bone"));
            b.block(
                [-0.04, 0.0, 0.095],
                0.0,
                [0.12, 0.016, 0.05],
                rim,
                Some(trim),
            );
            b.block(
                [-0.04, 0.085, 0.1],
                0.0,
                [0.13, 0.006, 0.06],
                dark,
                Some(dark),
            );
            for (x, y) in [
                (-0.075, 0.016),
                (-0.05, 0.016),
                (-0.062, 0.034),
                (0.0, 0.016),
            ] {
                ball(
                    b,
                    [x, y + 0.01, 0.1],
                    [0.014, 0.01, 0.011],
                    x,
                    [b.color("dust"), sack, sack],
                );
            }
            for floor in 0..4 {
                let y = 0.07 + floor as f32 * 0.055;
                card(
                    b,
                    &[
                        [-0.1105, y, -0.04],
                        [-0.1105, y, 0.04],
                        [-0.1105, y + 0.025, 0.04],
                        [-0.1105, y + 0.025, -0.04],
                    ],
                    glass,
                );
            }
            for side in [-0.008, 0.008] {
                b.beam(
                    [0.09 + side, 0.0, 0.046],
                    [0.09 + side, 0.24, 0.046],
                    0.002,
                    dark,
                );
            }
            for rung in 0..9 {
                let y = 0.02 + rung as f32 * 0.026;
                b.beam([0.082, y, 0.046], [0.098, y, 0.046], 0.0016, dark);
            }
            b.block([-0.04, 0.0, 0.0], 0.0, [0.14, 0.3, 0.14], wall, Some(roof));
            for floor in 0..4 {
                front(
                    b,
                    [-0.095, 0.015],
                    [0.07 + floor as f32 * 0.055, 0.095 + floor as f32 * 0.055],
                    0.074,
                    b.color("window_glass"),
                );
            }
            Drum::new([0.09, 0.0, 0.0], [0.045, 0.045], 0.24, 10).draw(b, trim, Some(roof));
            b.beam([0.03, 0.27, 0.0], [0.09, 0.24, 0.0], 0.014, roof);
            door(b, [-0.04, 0.0], [0.045, 0.06], 0.074, b.color("rock_dark"));
        }
        _ => {
            // It still grinds: a stone turning behind glass, grain coming up from its drum and
            // flour going out in sacks, all on the current.
            let size = [0.2, 0.13, 0.15];
            b.block([0.0; 3], 0.0, size, wall, Some(trim));
            green_roof(b, size, 2);
            let z = size[2] / 2.0 + 0.004;
            front(
                b,
                [-0.085, 0.015],
                [0.02, 0.105],
                z,
                b.color("window_glass"),
            );
            let (stone, groove) = (b.color("rock_light"), b.color("rock_dark"));
            let eye = [-0.035, 0.062];
            let at = |a: f32, r: f32| [eye[0] + r * a.cos(), eye[1] + r * a.sin(), z + 0.007];
            cylinder(
                b,
                [eye[0], eye[1], z],
                [eye[0], eye[1], z + 0.006],
                0.036,
                12,
                stone,
                Some(stone),
            );
            let turn = b.phase() * TAU / 6.0;
            for n in 0..6 {
                let a = turn + n as f32 * TAU / 6.0;
                b.beam(at(a, 0.009), at(a + 0.35, 0.033), 0.004, groove);
            }
            door(b, [0.06, 0.0], [0.045, 0.07], z, b.color("rock_mid"));
            // The grain drum with its level showing, and the pipe up to the hopper.
            let grain = b.color("pale_gold");
            Drum::new([0.15, 0.0, -0.02], [0.034, 0.034], 0.16, 12).draw(b, wall, Some(trim));
            b.block(
                [0.15, 0.03, 0.013],
                0.0,
                [0.012, 0.09, 0.006],
                grain,
                Some(grain),
            );
            b.beam([0.15, 0.165, -0.02], [0.07, 0.185, -0.02], 0.014, trim);
            b.block(
                [0.06, size[1], -0.02],
                0.0,
                [0.04, 0.06, 0.04],
                trim,
                Some(wall),
            );
            // Sacks of flour ride out on a belt.
            let (belt, flour) = (b.color("rock_dark"), b.color("aged_paper"));
            b.block(
                [0.0, 0.0, 0.115],
                0.0,
                [0.17, 0.014, 0.03],
                belt,
                Some(belt),
            );
            for n in 0..3 {
                let x = -0.075 + (n as f32 + b.phase()) * 0.05;
                b.block(
                    [x, 0.014, 0.115],
                    0.0,
                    [0.026, 0.02, 0.02],
                    flour,
                    Some(flour),
                );
            }
        }
    }
}

/// The wind turbine that gives a town its current in the last eras: a village one, 17 m to the
/// hub and 22 to the tip of a blade, so it is the one thing that stands over the lighthouse.
fn turbine(b: &mut Builder) {
    // Pale all over, as they are painted: in grey, so thin a thing is only its ink from afar and
    // reads as a dead tree.
    let (wall, trim) = (b.color("bone"), b.color("rock_light"));
    let hub = [0.0, 0.75, 0.03];
    Drum::new([0.0; 3], [0.045, 0.045], 0.016, 12).draw(b, trim, Some(trim));
    Drum::new([0.0; 3], [0.036, 0.022], hub[1], 12).draw(b, wall, Some(trim));
    b.block(
        [0.0, hub[1] - 0.016, 0.0],
        0.0,
        [0.046, 0.044, 0.09],
        trim,
        Some(wall),
    );
    let front_of = hub[2] + 0.02;
    ball(
        b,
        [0.0, hub[1], front_of],
        [0.02, 0.02, 0.014],
        0.0,
        [trim; 3],
    );
    // Long blades, broad near the hub and fine at the tip.
    let turn = b.phase() * TAU / 3.0 + TAU / 4.0;
    for n in 0..3 {
        let a = turn + n as f32 * TAU / 3.0;
        let (along, across) = ([a.cos(), a.sin()], [-a.sin(), a.cos()]);
        let at = |r: f32, side: f32| {
            [
                along[0] * r + across[0] * side,
                hub[1] + along[1] * r + across[1] * side,
                front_of,
            ]
        };
        card(
            b,
            &[
                at(0.01, -0.012),
                at(0.06, -0.032),
                at(0.236, -0.008),
                at(0.236, 0.006),
                at(0.01, 0.012),
            ],
            wall,
        );
    }
    // The cabinet that feeds the town, its light, and the door in the foot of the tower.
    let panel = b.color("rock_mid");
    b.block(
        [0.09, 0.0, 0.03],
        0.0,
        [0.05, 0.045, 0.035],
        wall,
        Some(panel),
    );
    front(b, [-0.01, 0.01], [0.016, 0.06], 0.0375, panel);
    let lit = if b.wave(0.0) > 0.0 {
        b.color("pale_gold")
    } else {
        trim
    };
    ball(b, [0.09, 0.05, 0.03], [0.004; 3], 0.0, [lit; 3]);
}

fn watch(b: &mut Builder, look: u8) {
    let (wall, trim, roof) = stuff(b, look);
    match look {
        2 => {
            // A guard house with a lookout turret, a lamp over the door and a barred window.
            dress(b, 1, [0.16, 0.11, 0.13], -0.03);
            // Bars on the window and a notice board by the door.
            for k in 0..3 {
                let x = 0.027 + k as f32 * 0.008;
                b.beam(
                    [x, 0.035, 0.0705],
                    [x, 0.07, 0.0705],
                    0.0015,
                    b.color("rock_dark"),
                );
            }
            front(b, [-0.072, -0.052], [0.04, 0.07], 0.0702, b.color("bone"));
            let size = [0.16, 0.11, 0.13];
            b.block([0.0; 3], 0.0, size, wall, None);
            hip(b, [0.0; 3], size, 0.05, roof);
            b.block(
                [0.05, 0.0, -0.02],
                0.0,
                [0.05, 0.26, 0.05],
                wall,
                Some(trim),
            );
            b.cone(
                [0.05, 0.26, -0.02],
                0.04,
                0.05,
                4,
                roof,
                std::f32::consts::FRAC_PI_4,
            );
            let z = size[2] / 2.0 + 0.004;
            door(b, [-0.03, 0.0], [0.04, 0.07], z, b.color("cloth_indigo"));
            pane(b, 0.035, 0.035, [0.026, 0.035], z);
            let lit = if b.wave(0.0) > -0.5 {
                b.color("pale_gold")
            } else {
                trim
            };
            ball(
                b,
                [-0.03, 0.085, z + 0.008],
                [0.006, 0.006, 0.006],
                0.0,
                [lit; 3],
            );
        }
        3 => {
            // A concrete post with a glazed lookout on top and a siren that turns.
            // A barrier across the way, a rail round the lookout, a lamp and the post's number.
            let (red, white, rail) = (
                b.color("cloth_madder"),
                b.color("bone"),
                b.color("rock_dark"),
            );
            b.beam([-0.05, 0.0, 0.07], [-0.05, 0.035, 0.07], 0.006, rail);
            let lift = 0.02 + 0.02 * b.wave(0.0);
            for k in 0..4 {
                let (x0, x1) = (-0.05 + k as f32 * 0.03, -0.05 + (k + 1) as f32 * 0.03);
                let y = |x: f32| 0.032 + (x + 0.05) * lift / 0.12;
                b.beam(
                    [x0, y(x0), 0.07],
                    [x1, y(x1), 0.07],
                    0.004,
                    if k % 2 == 0 { red } else { white },
                );
            }
            for (a, c) in [
                ([-0.062, 0.062], [0.062, 0.062]),
                ([0.062, 0.062], [0.062, -0.062]),
                ([0.062, -0.062], [-0.062, -0.062]),
                ([-0.062, -0.062], [-0.062, 0.062]),
            ] {
                b.beam([a[0], 0.275, a[1]], [c[0], 0.275, c[1]], 0.0025, rail);
            }
            front(b, [-0.02, 0.02], [0.075, 0.095], 0.0362, white);
            b.block([0.0; 3], 0.0, [0.07, 0.26, 0.07], wall, Some(trim));
            b.block(
                [0.0, 0.26, 0.0],
                0.0,
                [0.11, 0.045, 0.11],
                b.color("window_glass"),
                Some(roof),
            );
            b.block(
                [0.0, 0.305, 0.0],
                0.0,
                [0.125, 0.008, 0.125],
                trim,
                Some(roof),
            );
            let turn = b.phase() * TAU;
            let red = b.color("lava_hot");
            b.block(
                [0.02 * turn.cos(), 0.313, 0.02 * turn.sin()],
                -turn,
                [0.02, 0.014, 0.012],
                red,
                Some(red),
            );
            door(b, [0.0, 0.0], [0.035, 0.06], 0.039, b.color("rock_dark"));
            b.block([0.08, 0.0, 0.02], 0.0, [0.07, 0.05, 0.06], wall, Some(roof));
        }
        _ => {
            // A slim mast with an eye that sweeps the town and a ring of lights.
            Drum::new([0.0; 3], [0.016, 0.008], 0.34, 8).draw(b, wall, Some(trim));
            let sweep = 1.2 * b.wave(0.0);
            let eye = [0.03 * sweep.cos(), 0.35, 0.03 * sweep.sin()];
            ball(
                b,
                [0.0, 0.35, 0.0],
                [0.018, 0.014, 0.018],
                0.0,
                [trim, wall, wall],
            );
            b.beam([0.0, 0.35, 0.0], eye, 0.008, b.color("rock_dark"));
            let lit = if b.wave(0.3) > 0.0 {
                b.color("water_foam")
            } else {
                b.color("muted_blue")
            };
            Drum::new([0.0, 0.3, 0.0], [0.022, 0.022], 0.006, 8).draw(b, lit, None);
            b.block([0.05, 0.0, 0.0], 0.0, [0.04, 0.03, 0.04], trim, Some(roof));
        }
    }
}

fn school(b: &mut Builder, look: u8) {
    let (wall, trim, roof) = stuff(b, look);
    let size = [0.3, 0.12, 0.17];
    let z = size[2] / 2.0 + 0.004;
    match look {
        2 => {
            // A brick school: tall windows, two doors, a bell cote and a railed yard.
            dress(b, 1, size, -0.12);
            b.block([0.0; 3], 0.0, size, wall, None);
            roof_x(b, [0.0; 3], size, 0.07, roof, trim);
            for x in [-0.12, 0.12] {
                door(b, [x, 0.0], [0.034, 0.07], z, b.color("cloth_indigo"));
            }
            for x in [-0.06, -0.02, 0.02, 0.06] {
                pane(b, x, 0.03, [0.026, 0.065], z);
            }
            let (wood, brass, iron) =
                (b.color("wood_dark"), b.color("brass"), b.color("rock_dark"));
            let ridge = size[1] + 0.07;
            for x in [-0.018, 0.018] {
                b.beam([x, ridge - 0.02, 0.0], [x, ridge + 0.045, 0.0], 0.006, wood);
            }
            b.gable(
                [0.0, ridge + 0.045, 0.0],
                0.0,
                [0.05, 0.0, 0.02],
                0.02,
                roof,
                wood,
            );
            let ring = 0.008 * b.wave(0.0);
            b.cone([ring, ridge + 0.008, 0.0], 0.012, 0.026, 6, brass, 0.0);
            for n in 0..9 {
                let x = -0.16 + n as f32 * 0.04;
                b.beam([x, 0.0, z + 0.06], [x, 0.03, z + 0.06], 0.003, iron);
            }
            b.beam([-0.16, 0.03, z + 0.06], [0.16, 0.03, z + 0.06], 0.003, iron);
        }
        3 => {
            // A long low school: a band of windows, a porch, and a yard with a goal and a ball.
            dress(b, 2, size, 0.0);
            // A banner by the gate, a bench in the yard and the hopscotch chalked on it.
            banner(b, [-0.13, 0.0, z + 0.05], 0.12, "cloth_ochre");
            set(b, "prop_bench_concrete", [0.03, 0.0, z + 0.035], 0.0, 0.8);
            let chalk = b.color("bone");
            for k in 0..4 {
                let x = -0.1 + k as f32 * 0.016;
                b.block(
                    [x, 0.0, z + 0.09],
                    0.0,
                    [0.012, 0.0012, 0.012],
                    chalk,
                    Some(chalk),
                );
            }
            b.block([0.0; 3], 0.0, size, wall, Some(roof));
            front(b, [-0.14, 0.14], [0.05, 0.095], z, b.color("window_glass"));
            for n in 0..8 {
                let x = -0.14 + n as f32 * 0.04;
                b.beam([x, 0.05, z + 0.001], [x, 0.095, z + 0.001], 0.003, trim);
            }
            door(b, [0.0, 0.0], [0.05, 0.045], z, b.color("cloth_madder"));
            b.block(
                [0.0, 0.048, z + 0.02],
                0.0,
                [0.08, 0.006, 0.04],
                trim,
                Some(trim),
            );
            let post = b.color("bone");
            for x in [0.08, 0.13] {
                b.beam([x, 0.0, z + 0.08], [x, 0.035, z + 0.08], 0.004, post);
            }
            b.beam(
                [0.08, 0.035, z + 0.08],
                [0.13, 0.035, z + 0.08],
                0.004,
                post,
            );
            let roll = 0.02 * b.wave(0.0);
            ball(
                b,
                [-0.06 + roll, 0.008, z + 0.07],
                [0.008, 0.008, 0.008],
                0.0,
                [b.color("bone"); 3],
            );
        }
        _ => {
            // An open classroom: a ring of seats under a canopy of leaves and panels.
            let (wood, leaf) = (b.color("wood_light"), b.color("leaf_mid"));
            b.block([0.0; 3], 0.0, [0.3, 0.008, 0.24], trim, Some(wall));
            for n in 0..7 {
                let a = 0.4 + n as f32 * 0.38;
                b.block(
                    [0.09 * a.cos(), 0.008, 0.02 + 0.09 * a.sin()],
                    -a,
                    [0.03, 0.014, 0.014],
                    wood,
                    Some(wood),
                );
            }
            b.block(
                [0.0, 0.008, 0.02],
                0.0,
                [0.03, 0.03, 0.02],
                wall,
                Some(wood),
            );
            for (x, pz) in [(-0.13, -0.1), (0.13, -0.1), (-0.13, 0.1), (0.13, 0.1)] {
                b.beam([x, 0.0, pz], [x, 0.12, pz], 0.008, wall);
            }
            let tones = [b.shade(leaf), leaf, b.tint(leaf)];
            leafy(b, [0.0, 0.135, 0.0], [0.17, 0.022, 0.135], 0.3, tones);
            green_roof(b, [0.2, 0.13, 0.14], 2);
            let _ = roof;
        }
    }
}
