//! Terrain as single hex tiles, one per kind of ground the island has (ART_BIBLE §08: terrain
//! tells elevation, fertility, water and hazard). Each is a hex column like those of `relief`,
//! with the few shapes that make the biome readable from far away. Water, lava and the river
//! move; grass and reeds bend in the wind.
use super::{Builder, Model, Point};

/// Half the width of a tile across its corners, so tiles stand apart on a sheet.
const R: f32 = 0.42;
const HEX: f32 = std::f32::consts::FRAC_PI_6;

pub const MODELS: &[Model] = &[
    Model {
        id: "terrain_sea",
        nombre: "Mar abierto",
        build: sea,
    },
    Model {
        id: "terrain_coast",
        nombre: "Costa",
        build: coast,
    },
    Model {
        id: "terrain_beach",
        nombre: "Playa",
        build: beach,
    },
    Model {
        id: "terrain_meadow",
        nombre: "Pradera",
        build: meadow,
    },
    Model {
        id: "terrain_farmland",
        nombre: "Campo de cultivo",
        build: farmland,
    },
    Model {
        id: "terrain_forest",
        nombre: "Bosque",
        build: forest,
    },
    Model {
        id: "terrain_marsh",
        nombre: "Pantano",
        build: marsh,
    },
    Model {
        id: "terrain_river",
        nombre: "Río",
        build: river,
    },
    Model {
        id: "terrain_road",
        nombre: "Camino",
        build: road,
    },
    Model {
        id: "terrain_scrub",
        nombre: "Matorral seco",
        build: scrub,
    },
    Model {
        id: "terrain_hills",
        nombre: "Colinas",
        build: hills,
    },
    Model {
        id: "terrain_cliff",
        nombre: "Acantilado",
        build: cliff,
    },
    Model {
        id: "terrain_mountain",
        nombre: "Montaña",
        build: mountain,
    },
    Model {
        id: "terrain_snow",
        nombre: "Cumbre nevada",
        build: snow,
    },
    Model {
        id: "terrain_ash",
        nombre: "Campo de ceniza",
        build: ash,
    },
    Model {
        id: "terrain_lava",
        nombre: "Colada de lava",
        build: lava,
    },
];

/// The tile itself: a hex column of `height` whose side shows its strata, a darker bed under the
/// soil, and whose top has a lip that hangs a little over the edge. Returns the top.
fn tile(b: &mut Builder, height: f32, side: &str, top: &str) -> f32 {
    let (side, top) = (b.color(side), b.color(top));
    let (bed, lip) = (b.shade(side), b.shade(top));
    let bedrock = height * 0.45;
    let rim = (height * 0.16).min(0.014);
    b.prism([0.0; 3], R - 0.012, bedrock, 6, bed, bed, HEX);
    b.prism(
        [0.0, bedrock, 0.0],
        R - 0.006,
        height - bedrock - rim,
        6,
        side,
        side,
        HEX,
    );
    b.prism([0.0, height - rim, 0.0], R, rim, 6, lip, top, HEX);
    height
}

/// A smaller hex terrace on top of the tile, off centre by `at`.
fn terrace(b: &mut Builder, at: Point, radius: f32, height: f32, side: &str, top: &str) -> f32 {
    let (side, top) = (b.color(side), b.color(top));
    b.prism(at, radius, height, 6, side, top, HEX + 0.3);
    at[1] + height
}

/// A flat strip lying on the ground from `from` to `to` (x, z), `width` wide, at height `y`:
/// river beds, roads and ruts.
fn strip(b: &mut Builder, from: [f32; 2], to: [f32; 2], width: f32, y: f32, color: [f32; 4]) {
    let (dx, dz) = (to[0] - from[0], to[1] - from[1]);
    let length = (dx * dx + dz * dz).sqrt().max(1e-6);
    let (nx, nz) = (-dz / length * width / 2.0, dx / length * width / 2.0);
    b.face(
        &[
            [from[0] - nx, y, from[1] - nz],
            [to[0] - nx, y, to[1] - nz],
            [to[0] + nx, y, to[1] + nz],
            [from[0] + nx, y, from[1] + nz],
        ],
        color,
        [(from[0] + to[0]) / 2.0, y - 1.0, (from[1] + to[1]) / 2.0],
    );
}

/// A tuft that bends in the wind: three blades from one foot.
fn tuft(b: &mut Builder, at: Point, height: f32, color: &str) {
    let color = b.color(color);
    let lean = 0.012 * b.wave(at[0] * 2.0 + at[2]);
    for (dx, dz) in [(-0.012, 0.0), (0.012, 0.004), (0.0, -0.01)] {
        let tip = [at[0] + dx * 1.6 + lean, at[1] + height, at[2] + dz * 1.6];
        b.beam([at[0] + dx, at[1], at[2] + dz], tip, 0.008, color);
    }
}

/// A small conifer, for forests and hillsides.
fn conifer(b: &mut Builder, at: Point, size: f32) {
    let (trunk, low, high) = (
        b.color("wood_dark"),
        b.color("leaf_dark"),
        b.color("leaf_mid"),
    );
    let lean = 0.008 * size * b.wave(at[0] + at[2] * 2.0);
    b.beam(at, [at[0], at[1] + 0.05 * size, at[2]], 0.016 * size, trunk);
    b.cone(
        [at[0] + lean * 0.5, at[1] + 0.035 * size, at[2]],
        0.05 * size,
        0.08 * size,
        6,
        low,
        0.2,
    );
    b.cone(
        [at[0] + lean, at[1] + 0.085 * size, at[2]],
        0.036 * size,
        0.07 * size,
        6,
        high,
        0.7,
    );
}

/// A crest of foam on water: a short bar that rides the swell.
fn crest(b: &mut Builder, at: Point, length: f32, beat: f32) {
    let foam = b.color("water_foam");
    let swell = 0.004 + 0.004 * b.wave(beat);
    let slide = 0.03 * b.wave(beat + 0.25);
    let (x, z) = (at[0] + slide, at[2]);
    b.beam(
        [x - length / 2.0, at[1] + swell, z],
        [x + length / 2.0, at[1] + swell, z + 0.02],
        0.012,
        foam,
    );
}

fn sea(b: &mut Builder) {
    let top = tile(b, 0.05, "water_deep", "water_mid");
    for (n, (x, z)) in [
        (-0.16, -0.14),
        (0.12, -0.03),
        (-0.05, 0.13),
        (0.2, 0.17),
        (-0.22, 0.05),
    ]
    .into_iter()
    .enumerate()
    {
        crest(b, [x, top, z], 0.1, n as f32 * 0.21);
    }
}

fn coast(b: &mut Builder) {
    let top = tile(b, 0.06, "water_mid", "water_shallow");
    // A spit of sand comes in from the back, and the surf breaks along it.
    let sand = terrace(b, [-0.08, top, -0.17], 0.2, 0.02, "sand_dark", "sand_light");
    let rock = b.color("rock_mid");
    b.prism([-0.14, sand, -0.2], 0.035, 0.03, 5, rock, rock, 0.4);
    for (n, (x, z)) in [(-0.1, 0.07), (0.14, -0.02), (0.02, 0.2)]
        .into_iter()
        .enumerate()
    {
        crest(b, [x, top, z], 0.12, n as f32 * 0.3);
    }
}

fn beach(b: &mut Builder) {
    let top = tile(b, 0.07, "sand_dark", "sand_light");
    let dune = terrace(b, [0.1, top, -0.1], 0.16, 0.018, "sand_mid", "sand_light");
    tuft(b, [0.12, dune, -0.12], 0.045, "grass_light");
    tuft(b, [0.03, dune, -0.16], 0.035, "grass_mid");
    let (shell, wood) = (b.color("bone"), b.color("wood_light"));
    b.prism([-0.15, top, 0.1], 0.02, 0.012, 5, shell, shell, 0.0);
    b.beam(
        [-0.02, top + 0.008, 0.17],
        [0.12, top + 0.008, 0.2],
        0.014,
        wood,
    );
}

fn meadow(b: &mut Builder) {
    let top = tile(b, 0.09, "soil_mid", "grass_mid");
    terrace(
        b,
        [-0.1, top, 0.06],
        0.17,
        0.006,
        "grass_mid",
        "grass_light",
    );
    for (x, z) in [
        (-0.2, -0.1),
        (0.05, -0.2),
        (0.18, 0.02),
        (-0.06, 0.12),
        (0.12, 0.2),
        (-0.22, 0.14),
    ] {
        tuft(b, [x, top, z], 0.04, "grass_hi");
    }
    let (petal, heart) = (b.color("berry"), b.color("pale_gold"));
    for (x, z) in [(0.02, 0.03), (-0.14, 0.0), (0.2, -0.12)] {
        b.cone([x, top, z], 0.014, 0.03, 4, petal, 0.0);
        b.cone([x, top + 0.026, z], 0.006, 0.012, 4, heart, 0.5);
    }
}

fn farmland(b: &mut Builder) {
    let top = tile(b, 0.09, "soil_dark", "soil_mid");
    // Ridges of tilled earth with a young crop on each.
    let (ridge, crop) = (b.color("soil_light"), b.color("grass_light"));
    for row in 0..5 {
        let z = -0.2 + row as f32 * 0.1;
        let half = 0.3 - (z.abs() * 0.5);
        b.beam([-half, top + 0.008, z], [half, top + 0.008, z], 0.03, ridge);
        let plants = 5;
        for n in 0..plants {
            let x = -half + 0.04 + n as f32 * (2.0 * half - 0.08) / (plants - 1) as f32;
            let lean = 0.006 * b.wave(x * 2.0 + z);
            b.beam([x, top + 0.02, z], [x + lean, top + 0.055, z], 0.012, crop);
        }
    }
}

fn forest(b: &mut Builder) {
    let top = tile(b, 0.1, "soil_dark", "grass_dark");
    for (x, z, size) in [
        (-0.18, -0.12, 1.5),
        (0.1, -0.18, 1.2),
        (0.2, 0.06, 1.6),
        (-0.04, 0.02, 1.9),
        (-0.2, 0.14, 1.3),
        (0.04, 0.22, 1.4),
    ] {
        conifer(b, [x, top, z], size);
    }
}

fn marsh(b: &mut Builder) {
    let top = tile(b, 0.06, "soil_dark", "grass_dark");
    let (pool, deep) = (b.color("water_shallow"), b.color("water_mid"));
    b.prism([-0.1, top, 0.05], 0.14, 0.004, 7, deep, pool, 0.3);
    b.prism([0.16, top, -0.1], 0.09, 0.004, 6, deep, pool, 0.9);
    let head = b.color("wood_dark");
    for (x, z) in [
        (-0.22, -0.1),
        (0.02, -0.18),
        (0.08, 0.14),
        (0.24, 0.06),
        (-0.02, 0.2),
    ] {
        tuft(b, [x, top, z], 0.07, "grass_light");
        let lean = 0.012 * b.wave(x * 2.0 + z);
        b.beam(
            [x + lean, top + 0.06, z],
            [x + lean, top + 0.085, z],
            0.014,
            head,
        );
    }
}

fn river(b: &mut Builder) {
    let top = tile(b, 0.09, "soil_mid", "grass_mid");
    // The channel crosses the tile; streaks of foam run down it through the loop.
    let (bank, water, foam) = (
        b.color("sand_mid"),
        b.color("water_shallow"),
        b.color("water_foam"),
    );
    let course = [[-0.34, 0.06], [-0.12, -0.02], [0.1, 0.07], [0.34, -0.02]];
    for pair in course.windows(2) {
        strip(b, pair[0], pair[1], 0.2, top + 0.002, bank);
        strip(b, pair[0], pair[1], 0.14, top + 0.004, water);
    }
    for bend in &course[1..3] {
        let at = [bend[0], top, bend[1]];
        b.prism(at, 0.1, 0.002, 8, bank, bank, 0.0);
        b.prism(at, 0.07, 0.004, 8, water, water, 0.0);
    }
    let run = b.phase();
    for n in 0..4 {
        // Each streak travels a quarter of the course and hands over to the next.
        let along = ((n as f32 + run) / 4.0 * 3.0).min(2.999);
        let (leg, t) = (along as usize, along.fract());
        let (from, to) = (course[leg], course[leg + 1]);
        let x = from[0] + (to[0] - from[0]) * t;
        let side = if n % 2 == 0 { 0.03 } else { -0.03 };
        let z = from[1] + (to[1] - from[1]) * t + side;
        b.beam(
            [x - 0.03, top + 0.008, z],
            [x + 0.03, top + 0.008, z],
            0.008,
            foam,
        );
    }
    tuft(b, [-0.18, top, -0.2], 0.04, "grass_hi");
    tuft(b, [0.2, top, 0.22], 0.04, "grass_hi");
}

fn road(b: &mut Builder) {
    let top = tile(b, 0.09, "soil_mid", "grass_mid");
    let (bed, ruts) = (b.color("road_light"), b.color("road_dark"));
    strip(b, [-0.36, 0.0], [0.36, 0.0], 0.16, top + 0.002, bed);
    for z in [-0.035, 0.035] {
        strip(b, [-0.34, z], [0.34, z], 0.014, top + 0.004, ruts);
    }
    let stone = b.color("rock_light");
    b.prism([0.1, top, 0.14], 0.022, 0.04, 5, stone, stone, 0.3);
    tuft(b, [-0.15, top, -0.18], 0.04, "grass_hi");
    tuft(b, [-0.2, top, 0.2], 0.04, "grass_hi");
}

fn scrub(b: &mut Builder) {
    let top = tile(b, 0.08, "sand_dark", "sand_mid");
    let (bush, twig, stone) = (
        b.color("leaf_dark"),
        b.color("wood_mid"),
        b.color("rock_mid"),
    );
    for (x, z, size) in [
        (-0.16, -0.08, 1.0),
        (0.12, -0.16, 0.8),
        (0.14, 0.12, 1.2),
        (-0.08, 0.18, 0.9),
    ] {
        let lean = 0.006 * b.wave(x * 2.0 + z);
        b.beam([x, top, z], [x, top + 0.02 * size, z], 0.012, twig);
        b.crown(
            [x + lean, top + 0.012 * size, z],
            0.045 * size,
            0.06 * size,
            bush,
            x * 9.0,
        );
    }
    b.prism([0.0, top, 0.0], 0.03, 0.025, 5, stone, stone, 0.5);
    tuft(b, [-0.24, top, 0.08], 0.035, "thatch_mid");
}

fn hills(b: &mut Builder) {
    let top = tile(b, 0.1, "soil_mid", "grass_mid");
    let first = terrace(
        b,
        [-0.04, top, -0.03],
        0.28,
        0.06,
        "soil_mid",
        "grass_light",
    );
    let second = terrace(b, [-0.08, first, -0.06], 0.16, 0.05, "rock_mid", "grass_hi");
    conifer(b, [0.2, top, 0.18], 1.2);
    conifer(b, [0.12, first, -0.12], 1.0);
    tuft(b, [-0.1, second, -0.08], 0.035, "grass_light");
}

fn cliff(b: &mut Builder) {
    // Half the tile stands high above the other: a wall of bare rock with grass on top.
    let low = tile(b, 0.07, "sand_dark", "sand_mid");
    let (rock, face, grass) = (
        b.color("rock_dark"),
        b.color("rock_mid"),
        b.color("grass_mid"),
    );
    b.block([0.0, low, -0.14], 0.0, [0.6, 0.26, 0.3], face, Some(grass));
    b.block([-0.12, low, 0.03], 0.0, [0.22, 0.12, 0.1], rock, Some(face));
    b.block([0.16, low, 0.02], 0.0, [0.14, 0.07, 0.08], rock, Some(face));
    tuft(b, [-0.1, low + 0.26, -0.14], 0.04, "grass_hi");
    conifer(b, [0.14, low + 0.26, -0.18], 1.1);
    let stone = b.color("rock_light");
    b.prism([0.05, low, 0.2], 0.03, 0.03, 5, stone, stone, 0.2);
}

fn mountain(b: &mut Builder) {
    let top = tile(b, 0.1, "rock_dark", "rock_mid");
    let first = terrace(b, [0.0, top, 0.0], 0.31, 0.1, "rock_dark", "rock_mid");
    let second = terrace(
        b,
        [-0.03, first, -0.03],
        0.21,
        0.1,
        "rock_mid",
        "rock_light",
    );
    let peak = b.color("rock_light");
    b.cone([-0.05, second, -0.05], 0.14, 0.2, 6, peak, 0.4);
    conifer(b, [0.24, top, 0.14], 1.0);
    conifer(b, [-0.26, top, 0.1], 0.9);
}

fn snow(b: &mut Builder) {
    let top = tile(b, 0.1, "rock_dark", "rock_light");
    let first = terrace(b, [0.0, top, 0.0], 0.3, 0.12, "rock_mid", "water_foam");
    let second = terrace(
        b,
        [-0.02, first, -0.02],
        0.2,
        0.12,
        "rock_light",
        "water_foam",
    );
    let (rock, white) = (b.color("rock_light"), b.color("water_foam"));
    b.cone([-0.03, second, -0.03], 0.14, 0.14, 6, rock, 0.4);
    b.cone([-0.03, second + 0.09, -0.03], 0.055, 0.1, 6, white, 0.4);
    b.prism([0.22, top, 0.16], 0.05, 0.02, 6, white, white, 0.2);
}

fn ash(b: &mut Builder) {
    let top = tile(b, 0.08, "ash_dark", "ash_mid");
    let (drift, char_wood) = (b.color("ash_dark"), b.color("soft_black"));
    b.prism([-0.12, top, 0.1], 0.12, 0.012, 7, drift, drift, 0.4);
    // What the eruption left standing: two burnt trunks.
    b.beam([0.08, top, -0.1], [0.1, top + 0.14, -0.1], 0.022, char_wood);
    b.beam(
        [0.1, top + 0.09, -0.1],
        [0.16, top + 0.13, -0.08],
        0.012,
        char_wood,
    );
    b.beam(
        [-0.18, top, -0.14],
        [-0.18, top + 0.08, -0.13],
        0.02,
        char_wood,
    );
    let stone = b.color("rock_dark");
    b.prism([0.18, top, 0.16], 0.035, 0.03, 5, stone, stone, 0.6);
}

fn lava(b: &mut Builder) {
    let top = tile(b, 0.08, "rock_dark", "lava_dark");
    // Plates of cooled crust drift on the melt; the glow between them swells and dims.
    let (crust, melt) = (b.color("rock_dark"), b.color("lava_hot"));
    let glow = 0.022 + 0.008 * b.wave(0.0);
    let cracks = [
        ([-0.3, -0.05], [-0.08, 0.02]),
        ([-0.08, 0.02], [0.06, -0.16]),
        ([-0.08, 0.02], [0.02, 0.2]),
        ([0.06, -0.16], [0.28, -0.08]),
        ([0.02, 0.2], [0.24, 0.12]),
    ];
    for (from, to) in cracks {
        b.beam(
            [from[0], top - 0.004, from[1]],
            [to[0], top - 0.004, to[1]],
            glow,
            melt,
        );
    }
    for (n, (x, z)) in [(-0.2, -0.18), (0.16, 0.0), (-0.16, 0.16), (0.14, -0.24)]
        .into_iter()
        .enumerate()
    {
        let ride = 0.004 * b.wave(n as f32 * 0.27);
        b.prism([x, top, z], 0.06, 0.016 + ride, 5, crust, crust, n as f32);
    }
}
