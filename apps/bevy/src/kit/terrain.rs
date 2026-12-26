//! Terrain as single hex tiles, one per kind of ground the island has (ART_BIBLE §08: terrain
//! tells elevation, fertility, water and hazard). Each is a hex column like those of `relief`,
//! with the few shapes that make the biome readable from far away. Water, lava and the river
//! move; grass and reeds bend in the wind.
use super::set;
use super::shapes::{ball, boughs, leafy, tube};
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
    let (trunk, low, mid, high) = (
        b.color("wood_dark"),
        b.color("leaf_dark"),
        b.color("leaf_mid"),
        b.color("leaf_light"),
    );
    let lean = 0.008 * size * b.wave(at[0] + at[2] * 2.0);
    b.beam(at, [at[0], at[1] + 0.05 * size, at[2]], 0.014 * size, trunk);
    // Three tiers of drooping boughs, as the kit's pine has five: a tile holds a whole wood.
    for (n, (y, r, h, color)) in [
        (0.032, 0.054, 0.058, low),
        (0.07, 0.041, 0.054, mid),
        (0.104, 0.027, 0.056, high),
    ]
    .into_iter()
    .enumerate()
    {
        let tones = [b.shade(color), color, b.tint(color)];
        boughs(
            b,
            [at[0] + lean * (n + 1) as f32 / 3.0, at[1] + y * size, at[2]],
            r * size,
            h * size,
            6,
            n as f32 * 0.5 + at[0] * 9.0,
            tones,
        );
    }
}

/// A stone that has lain where it is long enough to gather moss on its top.
fn rock(b: &mut Builder, at: Point, size: f32, turn: f32) {
    let (stone, light, moss) = (
        b.color("rock_mid"),
        b.color("rock_light"),
        b.color("grass_dark"),
    );
    b.prism(at, size, size * 0.8, 5, stone, light, turn);
    b.prism(
        [at[0] + size * 0.9, at[1], at[2] + size * 0.5],
        size * 0.5,
        size * 0.45,
        5,
        stone,
        light,
        turn + 1.0,
    );
    b.prism(
        [at[0] - size * 0.1, at[1] + size * 0.8, at[2]],
        size * 0.6,
        size * 0.08,
        5,
        moss,
        moss,
        turn,
    );
}

/// A butterfly over a flower: two wings that open and close through the loop.
fn butterfly(b: &mut Builder, at: Point, color: &str, beat: f32) {
    let color = b.color(color);
    let open = 0.009 * (0.4 + 0.6 * b.wave(beat).abs());
    let rise = 0.004 * b.wave(beat + 0.3);
    let body = [at[0], at[1] + rise, at[2]];
    for side in [-1.0, 1.0] {
        super::buildings::card(
            b,
            &[
                body,
                [
                    body[0] + side * open,
                    body[1] + 0.012 - open * 0.6,
                    body[2] - 0.006,
                ],
                [
                    body[0] + side * open,
                    body[1] + 0.012 - open * 0.6,
                    body[2] + 0.007,
                ],
            ],
            color,
        );
    }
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
    // A fishing boat is out, and a gull keeps a rock the swell breaks on.
    set(
        b,
        "prop_fishing_boat",
        [0.05, top - 0.006, -0.03],
        0.5,
        0.85,
    );
    let (stone, wet, foam) = (
        b.color("rock_mid"),
        b.color("rock_dark"),
        b.color("water_foam"),
    );
    b.prism([-0.23, top, 0.17], 0.04, 0.032, 5, wet, stone, 0.4);
    b.prism([-0.19, top, 0.2], 0.022, 0.018, 5, wet, stone, 1.2);
    let wash = 0.006 * b.wave(0.4);
    b.prism([-0.23, top, 0.17], 0.052 + wash, 0.003, 7, foam, foam, 0.2);
    set(b, "nature_gull", [-0.23, top + 0.032, 0.17], 1.1, 1.2);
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
    // A palm leans over the spit, a boat is drawn up on it, and the surf leaves a line of
    // foam along its edge that comes and goes.
    set(b, "nature_palm", [-0.02, sand, -0.24], 0.7, 0.8);
    set(b, "prop_rowboat", [-0.06, sand, -0.1], 0.5, 1.0);
    let foam = b.color("water_foam");
    let wash = 0.008 * b.wave(0.1);
    for (from, to) in [
        ([-0.26, -0.06], [-0.1, 0.03]),
        ([-0.1, 0.03], [0.08, -0.04]),
    ] {
        strip(
            b,
            [from[0], from[1] + wash],
            [to[0], to[1] + wash],
            0.016,
            top + 0.003,
            foam,
        );
    }
    let star = b.color("cloth_madder_light");
    for k in 0..5 {
        let a = k as f32 * std::f32::consts::TAU / 5.0;
        b.beam(
            [0.0, sand + 0.002, -0.2],
            [0.014 * a.cos(), sand + 0.002, -0.2 + 0.014 * a.sin()],
            0.005,
            star,
        );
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
    // A palm on the dune, a net hung to dry between two poles, shells, and the footprints of
    // whoever went down to the water.
    set(b, "nature_palm", [0.17, dune, -0.06], 2.4, 0.85);
    let (pole, net, pink, print) = (
        b.color("wood_dark"),
        b.color("dust"),
        b.color("cloth_madder_light"),
        b.color("sand_dark"),
    );
    for x in [-0.24, -0.1] {
        b.beam([x, top, -0.12], [x, top + 0.07, -0.12], 0.008, pole);
    }
    let sag = 0.006 * b.wave(0.2);
    super::buildings::card(
        b,
        &[
            [-0.24, top + 0.066, -0.12],
            [-0.1, top + 0.066, -0.12],
            [-0.1, top + 0.02, -0.11 + sag],
            [-0.24, top + 0.016, -0.11 + sag],
        ],
        net,
    );
    for (x, z, color) in [(-0.05, 0.08, pink), (0.2, 0.14, shell), (0.05, 0.02, pink)] {
        b.cone([x, top, z], 0.009, 0.006, 5, color, x * 30.0);
    }
    for n in 0..5 {
        let side = if n % 2 == 0 { -0.012 } else { 0.012 };
        let z = -0.02 + n as f32 * 0.045;
        b.block(
            [-0.16 + side, top, z],
            0.2,
            [0.012, 0.0015, 0.02],
            print,
            Some(print),
        );
    }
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
    // A sheep grazes, a mossy stone lies in the grass, more flowers have opened and
    // butterflies work them.
    set(b, "animal_sheep", [0.14, top, 0.1], 2.2, 1.0);
    rock(b, [-0.22, top, -0.02], 0.03, 0.4);
    let (white, blue) = (b.color("bone"), b.color("cloth_indigo_light"));
    for (x, z, color) in [
        (-0.02, -0.14, white),
        (0.1, -0.08, blue),
        (-0.14, 0.2, white),
        (0.24, 0.16, blue),
    ] {
        b.beam([x, top, z], [x, top + 0.018, z], 0.004, heart);
        b.cone([x, top + 0.016, z], 0.009, 0.01, 5, color, x * 20.0);
    }
    butterfly(b, [0.02, top + 0.05, 0.03], "pale_gold", 0.0);
    butterfly(b, [-0.14, top + 0.045, 0.0], "bone", 0.37);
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
    // A scarecrow watches the rows, a hoe was left standing at the end of one and a basket
    // waits for what is pulled.
    set(b, "prop_scarecrow", [0.02, top + 0.012, 0.0], 0.4, 1.0);
    super::tools::hoe(
        b,
        &super::Frame::at([-0.2, top, 0.14], super::tools::U, 0.2, 1.0),
    );
    let (wicker, rim, green) = (
        b.color("thatch_mid"),
        b.color("thatch_dark"),
        b.color("leaf_light"),
    );
    b.prism([0.2, top, 0.14], 0.02, 0.016, 8, wicker, rim, 0.0);
    leafy(
        b,
        [0.2, top + 0.02, 0.14],
        [0.016, 0.008, 0.016],
        0.3,
        [green; 3],
    );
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
    // The floor of the wood: a stump where one was felled, a fallen trunk with moss on it,
    // undergrowth and mushrooms.
    set(b, "nature_stump", [0.24, top, -0.1], 0.8, 0.7);
    let (bark, moss, cap, stalk) = (
        b.color("wood_dark"),
        b.color("grass_mid"),
        b.color("terracotta"),
        b.color("bone"),
    );
    tube(
        b,
        &[
            ([-0.3, top + 0.012, 0.24], 0.014),
            ([-0.12, top + 0.014, 0.3], 0.011),
        ],
        6,
        bark,
    );
    leafy(
        b,
        [-0.22, top + 0.026, 0.265],
        [0.03, 0.006, 0.012],
        0.4,
        [moss; 3],
    );
    let under = b.color("leaf_dark");
    let tones = [b.shade(under), under, b.tint(under)];
    for (x, z) in [(0.14, 0.14), (-0.3, -0.02), (0.02, -0.28)] {
        leafy(b, [x, top + 0.014, z], [0.03, 0.016, 0.026], x * 9.0, tones);
    }
    for (x, z) in [(0.1, 0.28), (0.13, 0.3), (-0.1, 0.12)] {
        b.beam([x, top, z], [x, top + 0.01, z], 0.004, stalk);
        b.cone([x, top + 0.009, z], 0.008, 0.006, 6, cap, 0.2);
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
    // Lily pads lie on the pools, one in flower; a heron stands in the shallows and a dead
    // tree leans where the ground went under.
    let (pad, bloom, grey, pale, snag, bill) = (
        b.color("leaf_light"),
        b.color("bone"),
        b.color("rock_mid"),
        b.color("rock_light"),
        b.color("wood_dark"),
        b.color("pale_gold"),
    );
    for (x, z, r) in [
        (-0.14, 0.02, 0.022),
        (-0.06, 0.1, 0.018),
        (0.17, -0.12, 0.02),
        (-0.16, 0.11, 0.014),
    ] {
        b.prism([x, top + 0.004, z], r, 0.0015, 7, pad, pad, x * 20.0);
    }
    b.cone([-0.14, top + 0.0055, 0.02], 0.008, 0.008, 5, bloom, 0.4);
    // The heron: long legs, a grey body, an S of a neck and a spear of a bill that dips.
    let dip = 0.012 * (b.wave(0.0)).max(0.0);
    let at = [0.13, top, -0.06];
    for dx in [-0.004, 0.004] {
        b.beam(
            [at[0] + dx, at[1], at[2]],
            [at[0] + dx, at[1] + 0.032, at[2]],
            0.0022,
            bill,
        );
    }
    ball(
        b,
        [at[0], at[1] + 0.04, at[2]],
        [0.009, 0.009, 0.016],
        0.3,
        [grey, grey, pale],
    );
    let head = [at[0], at[1] + 0.068 - dip, at[2] + 0.02 + dip * 0.5];
    tube(
        b,
        &[
            ([at[0], at[1] + 0.045, at[2] + 0.012], 0.004),
            ([at[0], at[1] + 0.058, at[2] + 0.008], 0.003),
            (head, 0.003),
        ],
        4,
        pale,
    );
    b.beam(
        head,
        [head[0], head[1] - 0.004, head[2] + 0.02],
        0.0028,
        bill,
    );
    b.beam([-0.26, top, 0.16], [-0.23, top + 0.13, 0.17], 0.014, snag);
    b.beam(
        [-0.24, top + 0.08, 0.167],
        [-0.19, top + 0.11, 0.15],
        0.007,
        snag,
    );
    b.beam(
        [-0.235, top + 0.1, 0.168],
        [-0.28, top + 0.125, 0.19],
        0.006,
        snag,
    );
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
    // A plank bridge crosses where the banks are near, stones stand in the current with the
    // water curling round them, and reeds grow on the bank.
    let (plank, post, stone, wet) = (
        b.color("wood_light"),
        b.color("wood_dark"),
        b.color("rock_light"),
        b.color("rock_mid"),
    );
    let (x, z0, z1) = (-0.01, -0.1, 0.14);
    for dx in [-0.03, 0.03] {
        b.beam(
            [x + dx, top + 0.022, z0],
            [x + dx, top + 0.022, z1],
            0.007,
            post,
        );
        for z in [z0, z1] {
            b.beam([x + dx, top, z], [x + dx, top + 0.045, z], 0.008, post);
        }
        b.beam(
            [x + dx, top + 0.045, z0],
            [x + dx, top + 0.045, z1],
            0.005,
            post,
        );
    }
    for n in 0..7 {
        let z = z0 + 0.02 + n as f32 * (z1 - z0 - 0.04) / 6.0;
        b.block(
            [x, top + 0.024, z],
            0.0,
            [0.07, 0.004, 0.026],
            plank,
            Some(plank),
        );
    }
    for (n, (sx, sz)) in [(0.2, 0.03), (0.25, 0.0), (-0.22, 0.02)]
        .into_iter()
        .enumerate()
    {
        b.prism([sx, top + 0.003, sz], 0.014, 0.012, 5, wet, stone, n as f32);
        let curl = 0.004 * b.wave(n as f32 * 0.3);
        b.beam(
            [sx + 0.016, top + 0.008, sz - 0.01],
            [sx + 0.03 + curl, top + 0.008, sz],
            0.005,
            foam,
        );
    }
    set(b, "nature_reeds", [-0.2, top, 0.16], 0.4, 0.45);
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
    // A cart is on its way, a signpost names where the road goes and the grass grows long
    // on the crown between the ruts.
    set(b, "prop_cart", [-0.1, top + 0.004, 0.0], 0.0, 1.0);
    set(b, "prop_signpost", [0.2, top, -0.14], 0.3, 1.0);
    for (gx, gz) in [(0.12, 0.0), (0.24, 0.005), (-0.3, -0.004)] {
        tuft(b, [gx, top + 0.004, gz], 0.018, "grass_light");
    }
    rock(b, [-0.24, top, -0.2], 0.022, 0.8);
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
        let tones = [b.shade(bush), bush, b.tint(bush)];
        leafy(
            b,
            [x + lean, top + 0.03 * size, z],
            [0.042 * size, 0.024 * size, 0.038 * size],
            x * 9.0,
            tones,
        );
    }
    b.prism([0.0, top, 0.0], 0.03, 0.025, 5, stone, stone, 0.5);
    tuft(b, [-0.24, top, 0.08], 0.035, "thatch_mid");
    // A cactus stands over the brush, and the bones of something that did not find water
    // lie bleaching.
    set(b, "nature_cactus", [0.24, top, -0.04], 0.6, 0.75);
    let bone = b.color("bone");
    for (n, dz) in [-0.012, -0.004, 0.004, 0.012].into_iter().enumerate() {
        let arch = 0.012 + 0.003 * (n % 2) as f32;
        b.beam(
            [-0.05, top, -0.2 + dz],
            [-0.05, top + arch, -0.2 + dz],
            0.003,
            bone,
        );
        b.beam(
            [-0.05, top + arch, -0.2 + dz],
            [-0.02, top + arch * 0.6, -0.2 + dz],
            0.003,
            bone,
        );
    }
    b.beam(
        [-0.06, top + 0.004, -0.22],
        [-0.01, top + 0.004, -0.18],
        0.004,
        bone,
    );
    b.block(
        [-0.075, top, -0.225],
        0.6,
        [0.014, 0.01, 0.01],
        bone,
        Some(bone),
    );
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
    // A cairn marks the top, a path of bare earth climbs to it, and stones show through the
    // turf of the slopes.
    let (stone, light, path) = (
        b.color("rock_mid"),
        b.color("rock_light"),
        b.color("soil_light"),
    );
    for (n, r) in [0.016_f32, 0.012, 0.008].into_iter().enumerate() {
        b.prism(
            [-0.06, second + n as f32 * 0.011, -0.04],
            r,
            0.011,
            5,
            stone,
            light,
            n as f32,
        );
    }
    for (x, y, z) in [
        (0.22, top, -0.02),
        (0.14, top, 0.06),
        (0.08, first, 0.02),
        (0.0, first, -0.01),
    ] {
        b.block([x, y, z], x * 6.0, [0.03, 0.002, 0.02], path, Some(path));
    }
    rock(b, [-0.26, top, 0.1], 0.026, 0.3);
    rock(b, [0.02, first, 0.12], 0.016, 1.1);
    tuft(b, [0.26, top, 0.04], 0.03, "grass_hi");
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
    // The wall shows its beds of rock, a fall of water comes over it into a pool at the
    // foot, and a gull has the ledge.
    let (water, pool, foam) = (
        b.color("water_shallow"),
        b.color("water_mid"),
        b.color("water_foam"),
    );
    for y in [0.07, 0.15, 0.21] {
        b.block(
            [0.0, low + y, -0.14],
            0.0,
            [0.604, 0.008, 0.304],
            rock,
            None,
        );
    }
    b.block(
        [0.24, low, -0.14],
        0.0,
        [0.05, 0.262, 0.31],
        water,
        Some(water),
    );
    b.prism([0.24, low, 0.05], 0.06, 0.004, 8, pool, water, 0.0);
    let fall = b.phase();
    for n in 0..3 {
        let y = low + 0.26 * (1.0 - ((n as f32 + fall) / 3.0));
        b.block(
            [0.24, y - 0.01, 0.012],
            0.0,
            [0.036, 0.02, 0.004],
            foam,
            Some(foam),
        );
    }
    let churn = 0.008 * b.wave(0.2);
    b.prism(
        [0.24, low + 0.004, 0.03],
        0.03 + churn,
        0.003,
        7,
        foam,
        foam,
        0.3,
    );
    set(b, "nature_gull", [-0.12, low + 0.12, 0.03], 0.6, 1.2);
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
    // Crags break the terraces, snow lies in the gullies near the top and scree has come
    // down to the foot.
    let (dark, mid, white) = (
        b.color("rock_dark"),
        b.color("rock_mid"),
        b.color("water_foam"),
    );
    for (x, y, z, r, h, turn) in [
        (0.27, top, -0.2, 0.05, 0.15, 0.2),
        (-0.31, top, -0.1, 0.045, 0.12, 1.1),
        (0.16, first, 0.2, 0.045, 0.11, 0.7),
        (-0.24, first, 0.1, 0.04, 0.09, 1.6),
    ] {
        b.cone([x, y, z], r, h, 5, if h > 0.1 { mid } else { dark }, turn);
    }
    for (x, z, r) in [(-0.02, 0.02, 0.03), (-0.1, -0.02, 0.022)] {
        b.prism([x, second, z], r, 0.004, 6, white, white, x * 9.0);
    }
    b.cone([-0.05, second + 0.15, -0.05], 0.036, 0.052, 6, white, 0.4);
    for (x, z, r) in [
        (0.3, 0.06, 0.018),
        (0.26, 0.12, 0.012),
        (-0.06, 0.3, 0.016),
        (0.02, 0.32, 0.01),
    ] {
        b.prism([x, top, z], r, r * 0.7, 5, dark, mid, x * 7.0);
    }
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
    // Crags of bare rock stand out of the snow, drifts lie against them in blue shadow, and
    // one pine holds on at the tree line under its load.
    let (shade, dark) = (b.color("water_shallow"), b.color("rock_mid"));
    for (x, y, z, r, h, turn) in [
        (0.27, top, -0.2, 0.05, 0.15, 0.3),
        (-0.31, top, -0.1, 0.045, 0.12, 1.2),
        (0.16, first, 0.18, 0.04, 0.1, 0.8),
    ] {
        b.cone([x, y, z], r, h, 5, dark, turn);
        b.cone([x, y + h * 0.62, z], r * 0.42, h * 0.4, 5, white, turn);
    }
    for (x, z, r) in [(-0.3, 0.16, 0.045), (0.08, 0.33, 0.035), (0.33, 0.05, 0.03)] {
        b.prism([x, top, z], r, 0.012, 6, shade, white, x * 5.0);
    }
    set(b, "nature_snow_pine", [-0.12, top, 0.31], 0.3, 0.7);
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
    // The ash is still warm in places: embers glow and fade under it, thin smoke rises, and a
    // chimney is all that stands of a house.
    let (ember, brick, soot) = (
        b.color("lava_hot"),
        b.color("rock_mid"),
        b.color("soft_black"),
    );
    for (n, (x, z)) in [(-0.14, 0.12), (-0.08, 0.06), (0.2, -0.02), (0.0, 0.24)]
        .into_iter()
        .enumerate()
    {
        let glow = 0.006 + 0.004 * b.wave(n as f32 * 0.23);
        b.prism([x, top + 0.011, z], glow, 0.002, 5, ember, ember, n as f32);
    }
    b.block(
        [-0.02, top, -0.2],
        0.2,
        [0.04, 0.11, 0.035],
        brick,
        Some(soot),
    );
    b.block(
        [-0.02, top, -0.2],
        0.2,
        [0.075, 0.016, 0.06],
        brick,
        Some(brick),
    );
    super::disasters::smoke(b, [-0.11, top + 0.012, 0.09], 2, 0.35);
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
    // The melt spits where the crust breaks, and smoke rises off the plates.
    for (n, (x, z)) in [(-0.08, 0.02), (0.06, -0.16), (0.02, 0.2)]
        .into_iter()
        .enumerate()
    {
        let leap = (b.wave(n as f32 * 0.33)).max(0.0);
        b.cone([x, top, z], 0.014, 0.012 + 0.03 * leap, 5, melt, n as f32);
        b.block(
            [x + 0.012, top + 0.02 + 0.05 * leap, z + 0.006],
            0.4,
            [0.006; 3],
            melt,
            Some(melt),
        );
    }
    super::disasters::smoke(b, [0.16, top + 0.02, 0.0], 2, 0.4);
}
