//! Objects: what stands in streets, fields and harbours (carts, barrels, fences, boats...), and
//! the marks of the game's systems on the land: graves for funerals, a levee against floods, a
//! cistern against fires. Long objects (carts, boats, fences, levees) lie along x, so their
//! readable side faces the camera.
use super::buildings::{card, cylinder, front, slab, Color, Drum};
use super::shapes::{ball, tube};
use super::tools::{self, U};
use super::{extrude, Builder, Frame, Model, Point};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, TAU};

pub const MODELS: &[Model] = &[
    Model {
        id: "prop_barrel",
        nombre: "Barril",
        build: |b| barrel_at(b, [0.0; 3]),
    },
    Model {
        id: "prop_crate",
        nombre: "Cajas",
        build: crates,
    },
    Model {
        id: "prop_sacks",
        nombre: "Sacos de grano",
        build: sacks,
    },
    Model {
        id: "prop_cart",
        nombre: "Carro",
        build: cart,
    },
    Model {
        id: "prop_stall",
        nombre: "Puesto de mercado",
        build: stall,
    },
    Model {
        id: "prop_well",
        nombre: "Pozo",
        build: well,
    },
    Model {
        id: "prop_fence",
        nombre: "Valla",
        build: fence,
    },
    Model {
        id: "prop_signpost",
        nombre: "Poste indicador",
        build: signpost,
    },
    Model {
        id: "prop_bench",
        nombre: "Banco",
        build: bench,
    },
    Model {
        id: "prop_lamp",
        nombre: "Farol",
        build: lamp,
    },
    Model {
        id: "prop_campfire",
        nombre: "Hoguera",
        build: campfire,
    },
    Model {
        id: "prop_brazier",
        nombre: "Brasero",
        build: brazier,
    },
    Model {
        id: "prop_logpile",
        nombre: "Pila de leña",
        build: logpile,
    },
    Model {
        id: "prop_haystack",
        nombre: "Almiar",
        build: haystack,
    },
    Model {
        id: "prop_menhir",
        nombre: "Menhir",
        build: menhir,
    },
    Model {
        id: "prop_rowboat",
        nombre: "Bote de remos",
        build: rowboat,
    },
    Model {
        id: "prop_fishing_boat",
        nombre: "Barca de pesca",
        build: fishing_boat,
    },
    Model {
        id: "prop_dock",
        nombre: "Muelle",
        build: dock,
    },
    Model {
        id: "prop_grave",
        nombre: "Tumba",
        build: grave,
    },
    Model {
        id: "prop_grave_cross",
        nombre: "Cruz de madera",
        build: grave_cross,
    },
    Model {
        id: "prop_levee",
        nombre: "Dique",
        build: levee,
    },
    Model {
        id: "prop_cistern",
        nombre: "Aljibe",
        build: cistern,
    },
    Model {
        id: "prop_laundry",
        nombre: "Ropa tendida",
        build: laundry,
    },
    Model {
        id: "prop_scarecrow",
        nombre: "Espantapájaros",
        build: scarecrow,
    },
    Model {
        id: "prop_public_scale",
        nombre: "Peso público",
        build: public_scale,
    },
    Model {
        id: "prop_flag",
        nombre: "Bandera del ayuntamiento",
        build: flag,
    },
    Model {
        id: "prop_vane",
        nombre: "Veleta",
        build: vane,
    },
    Model {
        id: "prop_stele",
        nombre: "Estela escrita",
        build: stele,
    },
    Model {
        id: "prop_plough",
        nombre: "Arado de hierro",
        build: plough,
    },
    Model {
        id: "prop_streetlamp",
        nombre: "Farola eléctrica",
        build: streetlamp,
    },
    Model {
        id: "prop_pump",
        nombre: "Bomba de agua",
        build: pump,
    },
    Model {
        id: "prop_fountain",
        nombre: "Fuente",
        build: fountain,
    },
    Model {
        id: "prop_water_station",
        nombre: "Punto de agua",
        build: water_station,
    },
    Model {
        id: "prop_bench_iron",
        nombre: "Banco de hierro",
        build: bench_iron,
    },
    Model {
        id: "prop_bench_concrete",
        nombre: "Banco de hormigón",
        build: bench_concrete,
    },
    Model {
        id: "prop_bench_curved",
        nombre: "Banco con jardinera",
        build: bench_curved,
    },
    Model {
        id: "prop_kiosk",
        nombre: "Quiosco",
        build: kiosk,
    },
    Model {
        id: "prop_food_cart",
        nombre: "Puesto ambulante",
        build: food_cart,
    },
    Model {
        id: "prop_pod",
        nombre: "Cápsula de venta",
        build: pod,
    },
    Model {
        id: "prop_gaslamp",
        nombre: "Farol de gas",
        build: gaslamp,
    },
];

/// A barrel standing at `at`: bellied staves, two iron hoops and a lid.
pub(crate) fn barrel_at(b: &mut Builder, at: Point) {
    let (staves, hoop, lid) = (
        b.color("wood_mid"),
        b.color("rock_dark"),
        b.color("wood_light"),
    );
    let half = 0.025;
    Drum::new(at, [0.02, 0.023], half, 10).draw(b, staves, None);
    Drum::new([at[0], at[1] + half, at[2]], [0.023, 0.02], half, 10).draw(b, staves, Some(staves));
    let _ = lid;
    for y in [0.006, 0.039] {
        b.prism(
            [at[0], at[1] + y, at[2]],
            0.0222,
            0.005,
            10,
            hoop,
            hoop,
            0.0,
        );
    }
    // Two thinner hoops at the bilge, the head set inside the chime, and a bung in the side.
    for y in [0.0185, 0.0285] {
        b.prism(
            [at[0], at[1] + y, at[2]],
            0.0234,
            0.0028,
            10,
            hoop,
            hoop,
            0.0,
        );
    }
    let (head, seam, bung) = (
        b.color("wood_light"),
        b.color("wood_dark"),
        b.color("wood_dark"),
    );
    b.prism(
        [at[0], at[1] + half * 2.0, at[2]],
        0.0168,
        0.0006,
        10,
        head,
        head,
        0.0,
    );
    for x in [-0.0056, 0.0056] {
        b.beam(
            [at[0] + x, at[1] + half * 2.0 + 0.0007, at[2] - 0.0155],
            [at[0] + x, at[1] + half * 2.0 + 0.0007, at[2] + 0.0155],
            0.0009,
            seam,
        );
    }
    b.beam(
        [at[0], at[1] + 0.0235, at[2] + 0.0225],
        [at[0], at[1] + 0.0235, at[2] + 0.0272],
        0.0046,
        bung,
    );
}

/// A crate at `at`, `side` across: light boards with a darker brace on the front and the right.
fn crate_at(b: &mut Builder, at: Point, side: f32) {
    let (boards, brace) = (b.color("wood_light"), b.color("wood_mid"));
    b.block(at, 0.0, [side; 3], boards, Some(brace));
    let (h, e, t) = (side / 2.0, 0.003, side * 0.14);
    let [x, y, z] = at;
    for (p, q) in [
        ([x - h, y + e, z + h], [x + h, y + side - e, z + h]),
        ([x + h, y + e, z + h], [x + h, y + side - e, z - h]),
    ] {
        b.beam(p, q, t, brace);
    }
    for k in [0.0, 1.0] {
        let yy = y + e + k * (side - 2.0 * e);
        b.beam([x - h, yy, z + h], [x + h, yy, z + h], t, brace);
        b.beam([x + h, yy, z + h], [x + h, yy, z - h], t, brace);
    }
}

fn crates(b: &mut Builder) {
    crate_at(b, [0.0; 3], 0.05);
    crate_at(b, [0.055, 0.0, 0.012], 0.042);
    crate_at(b, [0.008, 0.05, -0.004], 0.038);
    // The top crate stands open: its lid leans against the pile and apples show inside.
    let (lid, inside, apple, leaf, rope) = (
        b.color("wood_light"),
        b.color("wood_dark"),
        b.color("berry"),
        b.color("leaf_light"),
        b.color("thatch_dark"),
    );
    b.block(
        [0.008, 0.086, -0.004],
        0.0,
        [0.032, 0.0022, 0.032],
        inside,
        Some(inside),
    );
    for (k, (x, z)) in [
        (-0.008, -0.008),
        (0.006, -0.01),
        (-0.002, 0.004),
        (0.011, 0.005),
        (-0.011, 0.006),
    ]
    .into_iter()
    .enumerate()
    {
        let color = if k == 2 { leaf } else { apple };
        ball(
            b,
            [0.008 + x, 0.0895, -0.004 + z],
            [0.0052, 0.0046, 0.0052],
            0.0,
            [color; 3],
        );
    }
    slab(
        b,
        [-0.034, 0.0, 0.04],
        [-0.03, 0.038, 0.03],
        [1.0, 0.0, 0.0],
        [0.038, 0.003],
        lid,
    );
    // A rope handle on the small crate.
    tube(
        b,
        &[
            ([0.0762, 0.03, 0.002], 0.0012),
            ([0.0795, 0.024, 0.012], 0.0012),
            ([0.0762, 0.03, 0.022], 0.0012),
        ],
        4,
        rope,
    );
}

/// A sack at `at`: upright with a tied neck, or lying when `size` is longer than tall.
/// A sack of burlap: a full, round belly, and on a standing one a gathered neck tied with cord.
pub(super) fn sack(b: &mut Builder, at: Point, yaw: f32, size: Point, tones: [Color; 3]) {
    let tie = b.color("thatch_dark");
    let (s, c) = yaw.sin_cos();
    if size[1] > size[0] {
        ball(
            b,
            [at[0], at[1] + size[1] * 0.5, at[2]],
            [size[0] * 0.64, size[1] * 0.56, size[2] * 0.76],
            0.0,
            tones,
        );
        let top = at[1] + size[1];
        tube(
            b,
            &[
                ([at[0], top - 0.004, at[2]], 0.0046),
                ([at[0], top + 0.0005, at[2]], 0.003),
                ([at[0] + 0.002 * s, top + 0.0048, at[2] + 0.002 * c], 0.005),
            ],
            6,
            tones[1],
        );
        b.prism(
            [at[0], top - 0.0005, at[2]],
            0.0036,
            0.0018,
            6,
            tie,
            tie,
            yaw,
        );
    } else {
        // Lying on its side, neck toward `yaw`.
        ball(
            b,
            [at[0], at[1] + size[1] * 0.5, at[2]],
            [size[0] * 0.56, size[1] * 0.56, size[2] * 0.56],
            0.0,
            tones,
        );
        let end = |d: f32| -> Point { [at[0] + d * c, at[1] + size[1] * 0.5, at[2] - d * s] };
        tube(
            b,
            &[
                (end(size[0] * 0.46), 0.0058),
                (end(size[0] * 0.56), 0.0032),
                (end(size[0] * 0.66), 0.0058),
            ],
            6,
            tones[1],
        );
    }
}

fn sacks(b: &mut Builder) {
    let pale = [
        b.color("thatch_dark"),
        b.color("dust"),
        b.color("aged_paper"),
    ];
    let brown = [
        b.color("cloth_undyed_dark"),
        b.color("cloth_undyed"),
        b.color("dust"),
    ];
    let grain = b.color("pale_gold");
    let upright = [0.026, 0.034, 0.02];
    for (x, yaw, tones) in [(-0.03, 0.1, pale), (0.0, -0.2, brown), (0.03, 0.25, pale)] {
        sack(b, [x, 0.0, -0.015], yaw, upright, tones);
    }
    let lying = [0.036, 0.018, 0.024];
    sack(b, [-0.018, 0.0, 0.022], 0.3, lying, brown);
    sack(b, [0.022, 0.0, 0.026], -0.2, lying, pale);
    // An open sack, its mouth rolled back, heaped with grain that has spilled round its foot,
    // and the scoop left in it.
    ball(
        b,
        [0.062, 0.014, 0.018],
        [0.0145, 0.0148, 0.0125],
        0.0,
        brown,
    );
    b.prism(
        [0.062, 0.0235, 0.018],
        0.0118,
        0.0052,
        8,
        brown[1],
        grain,
        0.2,
    );
    b.cone([0.062, 0.0287, 0.018], 0.0105, 0.0068, 8, grain, 0.2);
    b.cone([0.072, 0.0, 0.04], 0.015, 0.0072, 7, grain, 0.3);
    b.cone([0.056, 0.0, 0.044], 0.008, 0.004, 6, grain, 0.9);
    let (scoop, handle) = (b.color("wood_light"), b.color("wood_dark"));
    b.beam([0.064, 0.031, 0.02], [0.074, 0.043, 0.027], 0.0034, handle);
    b.beam([0.058, 0.0298, 0.0168], [0.064, 0.031, 0.02], 0.0068, scoop);
}

/// A two-wheeled hand cart with sacks in its bed, shafts toward +x.
fn cart(b: &mut Builder) {
    let (bed, rim, wheel, iron, shaft, load) = (
        b.color("wood_mid"),
        b.color("wood_dark"),
        b.color("wood_light"),
        b.color("rock_dark"),
        b.color("wood_light"),
        b.color("aged_paper"),
    );
    let (r, axle_x, track) = (0.03, -0.005, 0.042);
    b.block([-0.01, r, 0.0], 0.0, [0.09, 0.01, 0.066], bed, Some(bed));
    let top = r + 0.01;
    for z in [-0.03, 0.03] {
        b.block([-0.01, top, z], 0.0, [0.09, 0.022, 0.006], rim, Some(bed));
    }
    for x in [-0.052, 0.032] {
        b.block([x, top, 0.0], 0.0, [0.006, 0.022, 0.054], rim, Some(bed));
    }
    b.beam(
        [axle_x, r, -track - 0.012],
        [axle_x, r, track + 0.012],
        0.006,
        iron,
    );
    for side in [-1.0, 1.0] {
        let (z0, z1) = (side * track, side * (track + 0.007));
        cylinder(b, [axle_x, r, z0], [axle_x, r, z1], r, 8, rim, Some(wheel));
        let face = side * (track + 0.0075);
        for k in 0..4 {
            let a = k as f32 * FRAC_PI_4;
            let (dx, dy) = (a.cos() * r * 0.85, a.sin() * r * 0.85);
            b.beam(
                [axle_x - dx, r - dy, face],
                [axle_x + dx, r + dy, face],
                0.003,
                rim,
            );
        }
        cylinder(
            b,
            [axle_x, r, z1],
            [axle_x, r, z1 + side * 0.004],
            0.007,
            6,
            iron,
            Some(iron),
        );
        b.beam(
            [0.03, r + 0.005, side * 0.022],
            [0.1, 0.01, side * 0.024],
            0.006,
            shaft,
        );
    }
    b.beam([0.095, 0.011, -0.024], [0.095, 0.011, 0.024], 0.005, shaft);
    // The load: two sacks, a keg and a heap of hay at the tail.
    let _ = load;
    let burlap = [
        b.color("cloth_undyed_dark"),
        b.color("cloth_undyed"),
        b.color("dust"),
    ];
    sack(b, [0.012, top, -0.008], 0.4, [0.026, 0.03, 0.02], burlap);
    sack(b, [-0.006, top, 0.012], 1.2, [0.03, 0.017, 0.022], burlap);
    let (hay, straw) = (b.color("thatch_mid"), b.color("thatch_dark"));
    ball(
        b,
        [-0.036, top + 0.012, 0.0],
        [0.016, 0.014, 0.024],
        0.0,
        [straw, hay, hay],
    );
    b.cone([-0.036, top + 0.022, 0.004], 0.008, 0.01, 5, hay, 0.4);
}

/// A market stall: a counter of produce under a striped awning.
fn stall(b: &mut Builder) {
    let (wood, top, pole, red, white) = (
        b.color("wood_mid"),
        b.color("wood_light"),
        b.color("wood_dark"),
        b.color("cloth_madder"),
        b.color("bone"),
    );
    b.block([0.0, 0.0, 0.01], 0.0, [0.12, 0.04, 0.05], wood, Some(top));
    let cloth = b.color("cloth_madder_dark");
    front(b, [-0.058, 0.058], [0.012, 0.038], 0.0355, cloth);
    let (back, fore) = ((-0.025, 0.118), (0.068, 0.085));
    for x in [-0.058, 0.058] {
        b.beam([x, 0.0, -0.02], [x, back.1, -0.02], 0.006, pole);
        b.beam([x, 0.0, 0.045], [x, 0.09, 0.045], 0.006, pole);
    }
    let stripes = 6;
    // The free edge of the awning lifts in the wind, a ripple that runs along it.
    let gust = |b: &Builder, x: f32| 0.0035 * b.wave(x * 5.0);
    for k in 0..stripes {
        let x0 = -0.07 + 0.14 * k as f32 / stripes as f32;
        let x1 = -0.07 + 0.14 * (k + 1) as f32 / stripes as f32;
        let color = if k % 2 == 0 { red } else { white };
        let (g0, g1) = (gust(b, x0), gust(b, x1));
        card(
            b,
            &[
                [x0, back.1, back.0],
                [x1, back.1, back.0],
                [x1, fore.1 + g1, fore.0],
                [x0, fore.1 + g0, fore.0],
            ],
            color,
        );
        card(
            b,
            &[
                [x0, fore.1 + g0, fore.0],
                [x1, fore.1 + g1, fore.0],
                [(x0 + x1) / 2.0, fore.1 - 0.014 + g0, fore.0 + 2.0 * g1],
            ],
            color,
        );
    }
    // What it sells: loaves, a basket of apples, cabbages, a jug of oil and strings of onions.
    let (crust, crumb, apple, wicker, cabbage, heart, jug, onion) = (
        b.color("thatch_dark"),
        b.color("pale_gold"),
        b.color("berry"),
        b.color("thatch_mid"),
        b.color("leaf_mid"),
        b.color("leaf_light"),
        b.color("terracotta"),
        b.color("sand_light"),
    );
    for (x, z) in [(-0.046, 0.004), (-0.04, 0.02)] {
        ball(
            b,
            [x, 0.0448, z],
            [0.0105, 0.0052, 0.0062],
            0.0,
            [crust, crumb, crumb],
        );
    }
    Drum::new([-0.012, 0.04, 0.012], [0.0098, 0.0125], 0.0088, 8).draw(b, wicker, Some(crust));
    for (x, z) in [
        (-0.016, 0.009),
        (-0.008, 0.01),
        (-0.012, 0.017),
        (-0.012, 0.012),
    ] {
        ball(b, [x, 0.0505, z], [0.0042, 0.0038, 0.0042], 0.0, [apple; 3]);
    }
    for (x, z) in [(0.016, 0.006), (0.03, 0.018)] {
        ball(
            b,
            [x, 0.0462, z],
            [0.0078, 0.0066, 0.0078],
            0.0,
            [cabbage, cabbage, heart],
        );
    }
    Drum::new([0.048, 0.04, 0.008], [0.0052, 0.0074], 0.011, 8).draw(b, jug, None);
    Drum::new([0.048, 0.051, 0.008], [0.0074, 0.0032], 0.0062, 8).draw(b, jug, Some(crust));
    for x in [-0.03, 0.034] {
        b.beam([x, 0.086, 0.066], [x, 0.071, 0.066], 0.0012, crust);
        for n in 0..3 {
            let y = 0.0795 - n as f32 * 0.0052;
            ball(b, [x, y, 0.066], [0.003, 0.0028, 0.003], 0.0, [onion; 3]);
        }
    }
}

/// A stone well with a little roof, a windlass and a bucket on its rope.
fn well(b: &mut Builder) {
    let (stone, rim, water, post, roof, ends, rope) = (
        b.color("rock_light"),
        b.color("rock_mid"),
        b.color("water_deep"),
        b.color("wood_dark"),
        b.color("thatch_mid"),
        b.color("wood_mid"),
        b.color("thatch_dark"),
    );
    let h = 0.035;
    b.prism([0.0; 3], 0.04, h, 10, stone, rim, 0.0);
    b.prism([0.0; 3], 0.029, h + 0.001, 10, water, water, 0.0);
    for x in [-0.036, 0.036] {
        b.beam([x, h, 0.0], [x, 0.105, 0.0], 0.007, post);
    }
    b.gable(
        [0.0, 0.1, 0.0],
        FRAC_PI_2,
        [0.04, 0.0, 0.07],
        0.035,
        roof,
        ends,
    );
    b.beam([-0.04, 0.075, 0.0], [0.04, 0.075, 0.0], 0.006, ends);
    b.beam([0.04, 0.075, 0.0], [0.05, 0.065, 0.0], 0.004, post);
    // The bucket hangs over the mouth and swings a little on its rope.
    let swing = 0.12 * b.wave(0.0);
    let hung = [0.0, 0.075, 0.0];
    let below = |down: f32| [0.0, hung[1] - down * swing.cos(), -down * swing.sin()];
    b.beam(hung, below(0.018), 0.002, rope);
    tools::bucket(b, &Frame::at(below(0.035), U * 0.85, swing, 0.0));
    // A coping of darker stone round the mouth, a full bucket left on the ground, and the
    // green that grows where water is spilled every day.
    Drum::new([0.0, h - 0.0062, 0.0], [0.0432, 0.0432], 0.0062, 10).draw(b, rim, None);
    Drum::new([0.0, 0.0, 0.0], [0.0445, 0.0412], 0.0072, 10).draw(b, rim, None);
    tools::bucket(b, &Frame::at([0.056, 0.0, 0.03], U * 0.85, 0.0, 0.6));
    let moss = b.color("grass_dark");
    for (x, z) in [(-0.03, 0.03), (0.012, 0.041), (-0.041, -0.008)] {
        ball(b, [x, 0.004, z], [0.0085, 0.005, 0.007], 0.0, [moss; 3]);
    }
    tuft(b, [-0.05, 0.0, 0.018], 0.011);
    tuft(b, [0.03, 0.0, -0.046], 0.009);
}

/// A fence section along x: pointed posts and two rails.
fn fence(b: &mut Builder) {
    let (post, rail) = (b.color("wood_mid"), b.color("wood_light"));
    for x in [-0.08, 0.0, 0.08] {
        b.block([x, 0.0, 0.0], 0.0, [0.01, 0.045, 0.01], post, None);
        b.cone([x, 0.045, 0.0], 0.0075, 0.01, 4, post, FRAC_PI_4);
    }
    for y in [0.015, 0.033] {
        b.beam([-0.09, y, 0.008], [0.09, y, 0.008], 0.007, rail);
    }
    // A brace nailed across one bay, grass grown up at the feet of the posts, and a sparrow.
    b.beam([-0.074, 0.008, 0.0082], [-0.006, 0.04, 0.0082], 0.005, post);
    let nail = b.color("rock_dark");
    for x in [-0.08, 0.0, 0.08] {
        for y in [0.015, 0.033] {
            b.beam([x, y, 0.0116], [x, y, 0.0124], 0.0022, nail);
        }
        tuft(b, [x + 0.006, 0.0, 0.016], 0.009);
    }
    let sparrow = [
        b.color("wood_dark"),
        b.color("wood_mid"),
        b.color("wood_mid"),
    ];
    let beak = b.color("pale_gold");
    perched(b, [0.08, 0.0545, 0.0], 0.9, sparrow, beak);
}

/// A signpost with three arrows pointing three ways, on a little cairn.
fn signpost(b: &mut Builder) {
    let (post, light, pale, stone) = (
        b.color("wood_mid"),
        b.color("wood_light"),
        b.color("bone"),
        b.color("rock_mid"),
    );
    b.beam([0.0; 3], [0.0, 0.1, 0.0], 0.009, post);
    b.cone([0.0, 0.1, 0.0], 0.008, 0.008, 4, post, FRAC_PI_4);
    let arrow = [
        (0.003, -0.007),
        (0.04, -0.007),
        (0.05, 0.0),
        (0.04, 0.007),
        (0.003, 0.007),
    ];
    for (y, yaw, color) in [
        (0.085, 0.4, light),
        (0.067, 2.6, pale),
        (0.049, -0.8, light),
    ] {
        let frame = Frame::at([0.0, y, 0.0], 1.0, 0.0, yaw);
        extrude(b, &frame, &arrow, -0.0025, 0.0025, color);
    }
    for (x, z, r) in [
        (0.014, 0.008, 0.01),
        (-0.012, 0.01, 0.008),
        (0.0, -0.013, 0.009),
    ] {
        Drum::new([x, 0.0, z], [r, r * 0.6], r * 0.9, 5)
            .twist(x * 50.0)
            .draw(b, stone, Some(stone));
    }
    // Names burnt into the boards.
    let mark = b.color("wood_dark");
    for (y, yaw) in [(0.085, 0.4), (0.067, 2.6), (0.049, -0.8)] {
        let frame = Frame::at([0.0, y, 0.0], 1.0, 0.0, yaw);
        for face in [-0.0029, 0.0029] {
            for (x0, x1) in [(0.008, 0.016), (0.019, 0.024), (0.027, 0.037)] {
                b.beam(frame.p(x0, 0.0, face), frame.p(x1, 0.0, face), 0.0016, mark);
            }
        }
    }
    tuft(b, [-0.016, 0.0, -0.008], 0.01);
}

/// A plain wooden bench with a backrest.
fn bench(b: &mut Builder) {
    let (seat, legs) = (b.color("wood_light"), b.color("wood_dark"));
    b.block(
        [0.0, 0.02, 0.0],
        0.0,
        [0.085, 0.006, 0.024],
        seat,
        Some(seat),
    );
    for x in [-0.034, 0.034] {
        b.block([x, 0.0, 0.0], 0.0, [0.007, 0.02, 0.02], legs, Some(legs));
        b.beam([x, 0.02, -0.01], [x, 0.05, -0.014], 0.005, legs);
    }
    for y in [0.03, 0.041] {
        b.block(
            [0.0, y, -0.013],
            0.0,
            [0.085, 0.008, 0.004],
            seat,
            Some(seat),
        );
    }
    for x in [-0.04, 0.04] {
        b.beam([x, 0.02, 0.009], [x, 0.031, 0.009], 0.004, legs);
        b.beam([x, 0.031, -0.012], [x, 0.031, 0.011], 0.005, seat);
    }
    // Someone left a basket of eggs and went to talk.
    let (wicker, rim, egg) = (
        b.color("thatch_mid"),
        b.color("thatch_dark"),
        b.color("bone"),
    );
    Drum::new([0.02, 0.026, 0.002], [0.0068, 0.0092], 0.0072, 8).draw(b, wicker, Some(rim));
    for (x, z) in [(0.018, 0.0), (0.0225, 0.0035), (0.0205, -0.003)] {
        ball(b, [x, 0.0342, z], [0.0026, 0.0024, 0.0026], 0.0, [egg; 3]);
    }
}

/// A street lamp: an iron post and a glazed lantern that lights up at night.
fn lamp(b: &mut Builder) {
    let (iron, glass, glow) = (
        b.color("rock_dark"),
        b.color("pale_gold"),
        b.color("lava_hot"),
    );
    // A stepped foot, a post with two collars and a ladder bar, and a lantern whose panes glow.
    Drum::new([0.0; 3], [0.0125, 0.0105], 0.005, 6).draw(b, iron, Some(iron));
    Drum::new([0.0, 0.005, 0.0], [0.0092, 0.0052], 0.011, 6).draw(b, iron, Some(iron));
    b.beam([0.0, 0.016, 0.0], [0.0, 0.09, 0.0], 0.0054, iron);
    for y in [0.036, 0.07] {
        b.prism([0.0, y, 0.0], 0.0046, 0.003, 6, iron, iron, 0.0);
    }
    b.beam([-0.017, 0.078, 0.0], [0.017, 0.078, 0.0], 0.0032, iron);
    for x in [-0.017, 0.017] {
        ball(b, [x, 0.078, 0.0], [0.0024, 0.0024, 0.0024], 0.0, [iron; 3]);
    }
    b.block(
        [0.0, 0.088, 0.0],
        FRAC_PI_4,
        [0.016, 0.004, 0.016],
        iron,
        Some(iron),
    );
    Drum::new([0.0, 0.092, 0.0], [0.0088, 0.0118], 0.02, 4)
        .twist(FRAC_PI_4)
        .draw(b, glass, Some(glass));
    // The flame behind the glass: brighter low in the pane.
    b.prism([0.0, 0.0925, 0.0], 0.0098, 0.006, 4, glow, glow, FRAC_PI_4);
    for k in 0..4 {
        let a = FRAC_PI_4 + k as f32 * FRAC_PI_2;
        let (low, high) = (0.0092, 0.0122);
        b.beam(
            [low * a.cos(), 0.092, low * a.sin()],
            [high * a.cos(), 0.112, high * a.sin()],
            0.0026,
            iron,
        );
    }
    b.cone([0.0, 0.112, 0.0], 0.0165, 0.013, 4, iron, 0.0);
    ball(
        b,
        [0.0, 0.1265, 0.0],
        [0.0026, 0.0026, 0.0026],
        0.0,
        [iron; 3],
    );
}

/// A campfire: a ring of stones, crossed logs and a flame.
fn campfire(b: &mut Builder) {
    let (stone, top, ash, log, cut, flame) = (
        b.color("rock_mid"),
        b.color("rock_light"),
        b.color("ash_dark"),
        b.color("wood_dark"),
        b.color("wood_light"),
        b.color("lava_hot"),
    );
    b.prism([0.0; 3], 0.034, 0.003, 8, ash, ash, 0.0);
    for k in 0..9 {
        let a = k as f32 * TAU / 9.0;
        Drum::new(
            [0.042 * a.cos(), 0.0, 0.042 * a.sin()],
            [0.011, 0.007],
            0.011,
            5,
        )
        .twist(a)
        .draw(b, stone, Some(top));
    }
    for k in 0..4 {
        let a = 0.3 + k as f32 * FRAC_PI_2;
        b.beam(
            [0.03 * a.cos(), 0.003, 0.03 * a.sin()],
            [0.004 * a.cos(), 0.034, 0.004 * a.sin()],
            0.008,
            log,
        );
    }
    // The fire: a tongue of flame with a brighter heart, and a smaller one beside it, each
    // leaping in its own time.
    let _ = flame;
    super::disasters::flame(b, [0.0, 0.003, 0.0], 0.8, 0.0);
    super::disasters::flame(b, [0.008, 0.012, 0.006], 0.5, 0.45);
    cylinder(
        b,
        [-0.05, 0.009, 0.06],
        [0.04, 0.009, 0.07],
        0.009,
        8,
        log,
        Some(cut),
    );
    // A pot of stew hangs over it from three poles lashed at the top.
    let (pole, iron, stew) = (
        b.color("wood_dark"),
        b.color("rock_dark"),
        b.color("terracotta"),
    );
    for k in 0..3 {
        let a = 0.9 + k as f32 * TAU / 3.0;
        b.beam(
            [0.058 * a.cos(), 0.0, 0.058 * a.sin()],
            [-0.003 * a.cos(), 0.098, -0.003 * a.sin()],
            0.0044,
            pole,
        );
    }
    b.prism([0.0, 0.086, 0.0], 0.0056, 0.005, 6, log, log, 0.0);
    b.beam([0.0, 0.088, 0.0], [0.0, 0.07, 0.0], 0.0014, iron);
    Drum::new([0.0, 0.054, 0.0], [0.0105, 0.0138], 0.006, 8).draw(b, iron, None);
    Drum::new([0.0, 0.06, 0.0], [0.0138, 0.0122], 0.01, 8).draw(b, iron, Some(stew));
}

/// A brazier: an iron bowl of coals on three legs.
fn brazier(b: &mut Builder) {
    let (iron, coals) = (b.color("rock_dark"), b.color("lava_hot"));
    for k in 0..3 {
        let a = 0.5 + k as f32 * TAU / 3.0;
        b.beam(
            [0.026 * a.cos(), 0.0, 0.026 * a.sin()],
            [0.012 * a.cos(), 0.04, 0.012 * a.sin()],
            0.005,
            iron,
        );
    }
    let embers = b.color("lava_dark");
    Drum::new([0.0, 0.035, 0.0], [0.012, 0.026], 0.018, 8).draw(b, iron, Some(embers));
    b.cone([0.0, 0.053, 0.0], 0.018, 0.008, 7, coals, 0.0);
    // Two low flames that leap out of step, and a spark that goes up from them.
    super::disasters::flame(b, [-0.002, 0.056, -0.002], 0.4, 0.0);
    super::disasters::flame(b, [0.008, 0.055, 0.005], 0.24, 0.45);
    let up = b.phase();
    let spark = crate::surface::airy(b.color("pale_gold"));
    b.crown(
        [0.004 + 0.012 * up * up, 0.078 + 0.03 * up, 0.002],
        0.0022 * (1.0 - 0.8 * up),
        0.003,
        spark,
        0.0,
    );
    // Lumps of coal dark against the glow, a rolled rim, a ring to steady the legs and a poker.
    for (k, (x, z)) in [
        (0.012, -0.006),
        (-0.011, 0.004),
        (0.002, 0.013),
        (-0.004, -0.013),
    ]
    .into_iter()
    .enumerate()
    {
        let tone = if k % 2 == 0 { embers } else { iron };
        ball(b, [x, 0.0555, z], [0.0052, 0.0036, 0.0046], 0.0, [tone; 3]);
    }
    Drum::new([0.0, 0.0512, 0.0], [0.0272, 0.0272], 0.0026, 8).draw(b, iron, None);
    Drum::new([0.0, 0.016, 0.0], [0.0208, 0.0208], 0.0024, 8).draw(b, iron, None);
    b.beam([0.02, 0.054, 0.008], [0.046, 0.07, 0.02], 0.0022, iron);
}

/// A woodpile: split logs stacked between stakes, cut ends to the front.
fn logpile(b: &mut Builder) {
    let (bark, dark, cut, stake) = (
        b.color("wood_mid"),
        b.color("wood_dark"),
        b.color("wood_light"),
        b.color("wood_dark"),
    );
    let r = 0.014;
    let rows: [&[f32]; 4] = [
        &[-0.042, -0.014, 0.014, 0.042],
        &[-0.028, 0.0, 0.028],
        &[-0.014, 0.014],
        &[0.0],
    ];
    for (row, xs) in rows.iter().enumerate() {
        let y = r + row as f32 * r * 1.72;
        for (k, &x) in xs.iter().enumerate() {
            let jut = [0.0, 0.006, -0.004, 0.003][(row + k) % 4];
            let color = if (row + k) % 3 == 1 { dark } else { bark };
            cylinder(
                b,
                [x, y, -0.035 + jut],
                [x, y, 0.035 + jut],
                r,
                8,
                color,
                Some(cut),
            );
        }
    }
    for x in [-0.062, 0.062] {
        b.beam([x, 0.0, 0.0], [x, 0.075, 0.0], 0.007, stake);
    }
    // The chopping block at the end of the pile, the axe left in it, and the chips.
    let ring = b.color("wood_light");
    Drum::new([0.09, 0.0, 0.0], [0.0125, 0.0115], 0.02, 8).draw(b, dark, Some(ring));
    b.prism([0.09, 0.02, 0.0], 0.006, 0.0004, 8, cut, cut, 0.3);
    let iron = b.color("rock_light");
    b.beam([0.09, 0.024, 0.0], [0.098, 0.052, 0.014], 0.0036, cut);
    b.beam(
        [0.086, 0.0196, -0.0052],
        [0.094, 0.03, 0.0052],
        0.0062,
        iron,
    );
    for (x, z, yaw) in [(0.078, 0.02, 0.3), (0.1, 0.018, 1.4), (0.088, 0.027, 2.2)] {
        b.block([x, 0.0, z], yaw, [0.007, 0.0016, 0.0032], cut, Some(cut));
    }
}

/// A haystack around its pole, and a bale beside it.
fn haystack(b: &mut Builder) {
    let (hay, dark, pale, pole) = (
        b.color("thatch_mid"),
        b.color("thatch_dark"),
        b.color("pale_gold"),
        b.color("wood_dark"),
    );
    // Built in courses round its pole: each one overhangs the one below, so rain runs off.
    Drum::new([0.0; 3], [0.04, 0.047], 0.03, 9).draw(b, hay, None);
    b.cone([0.0, 0.03, 0.0], 0.049, 0.055, 9, hay, 0.0);
    for (y, radius, height) in [
        (0.026, 0.0508, 0.0052),
        (0.044, 0.0388, 0.0046),
        (0.059, 0.0262, 0.004),
    ] {
        Drum::new([0.0, y, 0.0], [radius, radius * 0.86], height, 9)
            .twist(0.17)
            .draw(b, dark, None);
    }
    b.cone([0.0, 0.068, 0.0], 0.018, 0.02, 9, pale, 0.2);
    b.beam([0.0, 0.07, 0.0], [0.0, 0.1, 0.0], 0.005, pole);
    // A bale bound with twine, loose hay fallen round the foot, and the fork left standing.
    b.block(
        [0.062, 0.0, 0.03],
        0.3,
        [0.036, 0.022, 0.024],
        hay,
        Some(pale),
    );
    for d in [-0.009, 0.009] {
        let (s, c) = 0.3_f32.sin_cos();
        b.block(
            [0.062 + d * c, 0.0, 0.03 - d * s],
            0.3,
            [0.0026, 0.0226, 0.0246],
            dark,
            Some(dark),
        );
    }
    for (x, z, size) in [
        (-0.05, 0.03, 0.012),
        (0.02, 0.055, 0.01),
        (-0.02, -0.055, 0.011),
    ] {
        b.cone([x, 0.0, z], size, size * 0.6, 5, pale, x * 40.0);
    }
    tools::pitchfork(b, &Frame::at([-0.052, 0.0, 0.012], U, 0.22, 1.2));
}

/// A standing stone, leaning a little, with a smaller stone at its foot.
fn menhir(b: &mut Builder) {
    let (stone, top, dark, moss, lichen) = (
        b.color("rock_light"),
        b.color("rock_mid"),
        b.color("rock_dark"),
        b.color("grass_dark"),
        b.color("pale_gold"),
    );
    // The standing stone, raised by people nobody remembers: weathered thinner toward the top,
    // leaning a little, banded where the frost has opened it.
    Drum::new([0.0; 3], [0.024, 0.0205], 0.042, 5)
        .twist(0.3)
        .shift([0.0022, 0.0008])
        .draw(b, stone, None);
    Drum::new([0.0022, 0.042, 0.0008], [0.0205, 0.0165], 0.04, 5)
        .twist(0.36)
        .shift([0.0024, 0.0008])
        .draw(b, stone, None);
    Drum::new([0.0046, 0.082, 0.0016], [0.0165, 0.0098], 0.03, 5)
        .twist(0.42)
        .shift([0.0018, 0.0006])
        .draw(b, stone, Some(top));
    for (y, radius) in [(0.0408, 0.0212), (0.0808, 0.0172)] {
        Drum::new([0.0034, y, 0.0012], [radius, radius], 0.0016, 5)
            .twist(0.36)
            .draw(b, dark, None);
    }
    // Lichen on the weather side, moss at the foot, a fallen companion, and a ring of small
    // stones someone still keeps.
    for (x, y, z, wide, high) in [
        (-0.013, 0.012, 0.0162, 0.0085, 0.0105),
        (0.011, 0.007, 0.0178, 0.006, 0.006),
    ] {
        ball(b, [x, y, z], [wide, high, 0.0032], 0.0, [moss; 3]);
    }
    let _ = lichen;
    Drum::new([0.034, 0.0, 0.016], [0.013, 0.008], 0.018, 5)
        .twist(1.0)
        .draw(b, top, Some(stone));
    ball(
        b,
        [-0.022, 0.004, 0.012],
        [0.014, 0.007, 0.011],
        0.0,
        [moss; 3],
    );
    for k in 0..7 {
        let a = 0.4 + k as f32 * TAU / 7.0;
        let r = 0.0042 + 0.0012 * (k % 3) as f32;
        Drum::new(
            [0.047 * a.cos(), 0.0, 0.047 * a.sin()],
            [r, r * 0.6],
            r * 0.9,
            5,
        )
        .twist(a)
        .draw(b, top, Some(stone));
    }
    // An offering at its foot: a bowl and a few flowers.
    let (bowl, milk, petal) = (b.color("terracotta"), b.color("bone"), b.color("berry"));
    Drum::new([0.004, 0.0, 0.034], [0.0044, 0.0072], 0.0046, 8).draw(b, bowl, Some(milk));
    for (x, z) in [(-0.008, 0.037), (-0.012, 0.031), (0.016, 0.036)] {
        ball(b, [x, 0.0022, z], [0.0026, 0.0022, 0.0026], 0.0, [petal; 3]);
    }
    tuft(b, [0.022, 0.0, -0.02], 0.011);
}

/// A boat hull along x, bow toward +x: painted outside, a rim on top, planks and a floor inside.
/// `size` is length, depth and beam; `paint` is outside, rim, inside and floor.
pub(crate) fn hull(b: &mut Builder, size: Point, paint: [Color; 4]) {
    let [outer, rim, inner, floor] = paint;
    let (l, d, w) = (size[0] / 2.0, size[1], size[2] / 2.0);
    let plan = [
        (1.0, 0.0),
        (0.55, 1.0),
        (-0.45, 1.0),
        (-0.85, 0.6),
        (-0.85, -0.6),
        (-0.45, -1.0),
        (0.55, -1.0),
    ];
    let ring = |sx: f32, sz: f32, y: f32| -> Vec<Point> {
        plan.iter().map(|&(x, z)| [x * sx, y, z * sz]).collect()
    };
    let top = ring(l, w, d);
    let keel = ring(l * 0.8, w * 0.35, 0.0);
    let lip = ring(l - 0.006, w - 0.005, d);
    let deck = ring(l * 0.75, w * 0.6, d * 0.4);
    let middle = [0.0, d * 0.5, 0.0];
    for k in 0..plan.len() {
        let m = (k + 1) % plan.len();
        b.face(&[top[k], top[m], keel[m]], outer, middle);
        b.face(&[top[k], keel[m], keel[k]], outer, middle);
        b.face(&[top[k], top[m], lip[m], lip[k]], rim, [0.0, d - 1.0, 0.0]);
        for tri in [[lip[k], lip[m], deck[m]], [lip[k], deck[m], deck[k]]] {
            // Inner planks face the middle of the boat: wound away from a point outside it.
            let c = [0, 1, 2].map(|i| (tri[0][i] + tri[1][i] + tri[2][i]) / 3.0);
            b.face(&tri, inner, [c[0] * 2.0, c[1], c[2] * 2.0]);
        }
    }
    b.face(&deck, floor, [0.0, -1.0, 0.0]);
}

fn rowboat(b: &mut Builder) {
    let paint = [
        b.color("muted_blue"),
        b.color("bone"),
        b.color("wood_mid"),
        b.color("wood_dark"),
    ];
    let (d, w) = (0.022, 0.036);
    hull(b, [0.11, d, w], paint);
    let seat = b.color("wood_light");
    for x in [-0.018, 0.02] {
        b.block(
            [x, d * 0.6, 0.0],
            0.0,
            [0.012, 0.004, w * 0.8],
            seat,
            Some(seat),
        );
    }
    // The oars are shipped: laid along the boat over the thwarts, blades out past the stern.
    for z in [-0.008, 0.008] {
        let (grip, neck) = ([0.04, d + 0.004, z], [-0.05, d + 0.004, z * 1.6]);
        b.beam(grip, neck, 0.003, seat);
        let tip = [-0.068, d + 0.004, z * 1.8];
        slab(b, neck, tip, [0.0, 0.0, 1.0], [0.009, 0.002], seat);
    }
    // The day's catch in a basket, and the painter coiled in the bow.
    let (wicker, rim, fish, rope) = (
        b.color("thatch_mid"),
        b.color("thatch_dark"),
        b.color("water_foam"),
        b.color("dust"),
    );
    Drum::new([0.0, d * 0.4, 0.0], [0.0058, 0.0078], 0.0066, 8).draw(b, wicker, Some(rim));
    for (x, z) in [(-0.002, -0.002), (0.0026, 0.002)] {
        ball(
            b,
            [x, d * 0.4 + 0.0078, z],
            [0.0042, 0.0016, 0.002],
            0.0,
            [fish; 3],
        );
    }
    b.prism([0.036, d * 0.4, 0.0], 0.0062, 0.0026, 8, rope, rope, 0.0);
    b.prism(
        [0.036, d * 0.4 + 0.0026, 0.0],
        0.0036,
        0.0016,
        8,
        rim,
        rim,
        0.0,
    );
}

fn fishing_boat(b: &mut Builder) {
    let paint = [
        b.color("wood_mid"),
        b.color("wood_dark"),
        b.color("wood_light"),
        b.color("wood_mid"),
    ];
    let (d, w) = (0.034, 0.064);
    hull(b, [0.2, d, w], paint);
    let (mast, sail, net) = (b.color("wood_dark"), b.color("parchment"), b.color("dust"));
    b.beam([-0.005, d * 0.4, 0.0], [-0.005, 0.2, 0.0], 0.006, mast);
    // A lateen sail on its yard, seen broadside.
    let (low, high, clew) = (
        [0.075, 0.06, 0.005],
        [-0.05, 0.198, 0.005],
        [-0.04, 0.05, 0.005],
    );
    b.beam(low, high, 0.004, mast);
    card(b, &[low, high, clew], sail);
    b.beam(clew, low, 0.003, mast);
    b.beam([-0.005, 0.2, 0.0], [0.1, d, 0.0], 0.0018, mast);
    b.crown([0.045, d * 0.4, 0.0], 0.018, 0.018, net, 0.3);
    // The sail is sewn of cloths: its seams run from the yard to the foot.
    let seam = b.color("dust");
    for t in [0.28, 0.52, 0.76] {
        let on_yard = [
            low[0] + (high[0] - low[0]) * t,
            low[1] + (high[1] - low[1]) * t,
            0.005,
        ];
        let on_foot = [
            low[0] + (clew[0] - low[0]) * t,
            low[1] + (clew[1] - low[1]) * t,
            0.005,
        ];
        for z in [0.0041, 0.0059] {
            b.beam(
                [on_yard[0], on_yard[1], z],
                [on_foot[0], on_foot[1], z],
                0.0013,
                seam,
            );
        }
    }
    // A pennant at the masthead that flies in the wind, a rudder, a painted sheer strake, and
    // the catch in a crate amidships.
    let (pennant, strake, fish, crate_wood) = (
        b.color("cloth_madder"),
        b.color("cloth_indigo"),
        b.color("water_foam"),
        b.color("wood_light"),
    );
    let fly = 0.006 * b.wave(0.0);
    card(
        b,
        &[
            [-0.005, 0.2, 0.0],
            [-0.005, 0.188, 0.0],
            [-0.034, 0.194, fly],
        ],
        pennant,
    );
    for side in [-1.0, 1.0] {
        b.beam(
            [-0.078, d - 0.003, side * w * 0.31],
            [0.05, d - 0.003, side * (w * 0.5 + 0.0006)],
            0.0036,
            strake,
        );
    }
    slab(
        b,
        [-0.088, d * 0.9, 0.0],
        [-0.1, -0.004, 0.0],
        [0.0, 0.0, 1.0],
        [0.003, 0.014],
        paint[1],
    );
    b.beam(
        [-0.086, d + 0.004, 0.0],
        [-0.066, d + 0.008, 0.0],
        0.0036,
        paint[1],
    );
    b.block(
        [-0.04, d * 0.4, 0.0],
        0.2,
        [0.022, 0.012, 0.02],
        crate_wood,
        Some(paint[1]),
    );
    for (x, z) in [(-0.043, -0.003), (-0.037, 0.003), (-0.04, 0.0)] {
        ball(
            b,
            [x, d * 0.4 + 0.013, z],
            [0.0062, 0.002, 0.0026],
            0.0,
            [fish; 3],
        );
    }
}

/// A section of pier: a plank deck on piles, with a bollard and a coil of rope.
fn dock(b: &mut Builder) {
    let (pile, light, mid, rope) = (
        b.color("wood_dark"),
        b.color("wood_light"),
        b.color("wood_mid"),
        b.color("thatch_dark"),
    );
    let deck = 0.045;
    for x in [-0.05, 0.05] {
        for z in [-0.09, 0.0, 0.09] {
            b.prism([x, 0.0, z], 0.008, deck, 6, pile, pile, 0.0);
        }
    }
    for k in 0..7 {
        let z = -0.1 + 0.2 * (k as f32 + 0.5) / 7.0;
        let color = if k % 2 == 0 { light } else { mid };
        let yaw = [0.0, 0.03, -0.02, 0.0, 0.02, -0.03, 0.01][k];
        b.block(
            [0.0, deck, z],
            yaw,
            [0.12, 0.008, 0.026],
            color,
            Some(color),
        );
    }
    for z in [-0.06, 0.06] {
        b.prism([0.05, deck + 0.008, z], 0.009, 0.02, 6, pile, mid, 0.0);
    }
    b.prism(
        [-0.025, deck + 0.008, 0.04],
        0.014,
        0.006,
        8,
        rope,
        rope,
        0.0,
    );
    b.prism(
        [-0.025, deck + 0.014, 0.04],
        0.008,
        0.002,
        8,
        pile,
        pile,
        0.0,
    );
    // A crate waiting for the next boat, a line made fast to a pile, and a gull that owns
    // the place.
    crate_at(b, [-0.03, deck + 0.008, -0.062], 0.026);
    tube(
        b,
        &[
            ([0.05, deck + 0.018, 0.06], 0.0016),
            ([0.062, deck + 0.004, 0.066], 0.0016),
            ([0.07, 0.008, 0.074], 0.0016),
        ],
        4,
        rope,
    );
    let gull = [
        b.color("rock_light"),
        b.color("bone"),
        b.color("rock_light"),
    ];
    let beak = b.color("pale_gold");
    perched(b, [0.05, deck + 0.028, -0.06], 2.2, gull, beak);
}

/// A low mound of earth, `long` along z, for graves.
fn mound(b: &mut Builder, long: f32) {
    let earth = b.color("soil_mid");
    let along = Frame::at([0.0, 0.0, 0.01], 1.0, 0.0, 0.0);
    let arch = [
        (-0.018, 0.0),
        (0.018, 0.0),
        (0.014, 0.007),
        (0.006, 0.011),
        (-0.006, 0.011),
        (-0.014, 0.007),
    ];
    extrude(b, &along, &arch, -long / 2.0, long / 2.0, earth);
}

/// A grave: a rounded headstone on its base, a mound and a few flowers.
fn grave(b: &mut Builder) {
    let (stone, base, flower) = (
        b.color("rock_light"),
        b.color("rock_mid"),
        b.color("pale_gold"),
    );
    mound(b, 0.06);
    b.block(
        [0.0, 0.0, -0.028],
        0.0,
        [0.04, 0.006, 0.016],
        base,
        Some(base),
    );
    let outline = [
        (-0.014, 0.0),
        (0.014, 0.0),
        (0.014, 0.03),
        (0.009, 0.038),
        (0.0, 0.041),
        (-0.009, 0.038),
        (-0.014, 0.03),
    ];
    let frame = Frame::at([0.0, 0.006, -0.028], 1.0, 0.0, 0.0);
    extrude(b, &frame, &outline, -0.004, 0.004, stone);
    for (x, z) in [(-0.008, 0.01), (0.007, 0.022)] {
        b.crown([x, 0.008, z], 0.006, 0.008, flower, x);
    }
    // A name cut in the stone, ivy climbing one shoulder, and a candle somebody lit.
    let (cut, ivy, wax, flame) = (
        b.color("rock_dark"),
        b.color("leaf_dark"),
        b.color("bone"),
        b.color("lava_hot"),
    );
    for (y, half) in [(0.034, 0.006), (0.028, 0.009), (0.022, 0.007)] {
        b.beam([-half, y, -0.0238], [half, y, -0.0238], 0.0014, cut);
    }
    for (x, y) in [
        (-0.0125, 0.012),
        (-0.0118, 0.022),
        (-0.0098, 0.031),
        (-0.013, 0.004),
    ] {
        ball(b, [x, y, -0.0236], [0.0034, 0.0034, 0.0016], 0.0, [ivy; 3]);
    }
    b.beam(
        [0.0115, 0.006, -0.0195],
        [0.0115, 0.0125, -0.0195],
        0.0026,
        wax,
    );
    let lit = 0.0006 * b.wave(0.0);
    b.cone(
        [0.0115 + lit, 0.0125, -0.0195],
        0.0013,
        0.0042,
        4,
        flame,
        0.3,
    );
}

/// A poorer grave: a wooden cross over a mound.
fn grave_cross(b: &mut Builder) {
    let (wood, flower) = (b.color("wood_mid"), b.color("berry"));
    mound(b, 0.06);
    b.beam([0.0, 0.0, -0.022], [0.0, 0.055, -0.022], 0.006, wood);
    b.beam([-0.015, 0.04, -0.022], [0.015, 0.04, -0.022], 0.006, wood);
    b.crown([0.006, 0.008, 0.02], 0.007, 0.008, flower, 0.5);
    // A name board, a wreath hung on the cross, and stones set round the mound.
    let (board, leaf, stone) = (
        b.color("wood_light"),
        b.color("leaf_mid"),
        b.color("rock_mid"),
    );
    b.block(
        [0.0, 0.024, -0.0186],
        0.0,
        [0.016, 0.007, 0.0012],
        board,
        Some(board),
    );
    for k in 0..6 {
        let a = k as f32 * TAU / 6.0;
        ball(
            b,
            [0.0062 * a.cos(), 0.04 + 0.0062 * a.sin(), -0.0184],
            [0.0026, 0.0026, 0.0014],
            0.0,
            [if k % 3 == 0 { flower } else { leaf }; 3],
        );
    }
    for k in 0..6 {
        let x = if k % 2 == 0 { -0.021 } else { 0.021 };
        let z = -0.012 + (k / 2) as f32 * 0.021;
        Drum::new([x, 0.0, z], [0.0042, 0.0028], 0.0036, 5)
            .twist(k as f32)
            .draw(b, stone, Some(stone));
    }
    tuft(b, [-0.016, 0.0, 0.046], 0.008);
}

/// A section of levee along x: an earth bank with grass on top, sandbags along the crest and a
/// stone foot on the river side (+z).
fn levee(b: &mut Builder) {
    let (earth, grass, stone, bags) = (
        b.color("soil_mid"),
        b.color("grass_mid"),
        b.color("rock_mid"),
        b.color("aged_paper"),
    );
    let along = Frame::at([0.0; 3], 1.0, 0.0, FRAC_PI_2);
    let bank = [(-0.06, 0.0), (0.06, 0.0), (0.025, 0.045), (-0.025, 0.045)];
    extrude(b, &along, &bank, -0.1, 0.1, earth);
    let turf = [(-0.03, 0.04), (0.03, 0.04), (0.025, 0.048), (-0.025, 0.048)];
    extrude(b, &along, &turf, -0.101, 0.101, grass);
    // Sandbags laid like bricks in two courses along the crest.
    let burlap = [b.color("dust"), bags, bags];
    for k in 0..6 {
        let x = -0.083 + k as f32 * 0.033;
        ball(b, [x, 0.0535, 0.0], [0.0172, 0.0068, 0.0112], 0.0, burlap);
    }
    for k in 0..5 {
        let x = -0.0665 + k as f32 * 0.033;
        ball(b, [x, 0.0635, 0.0], [0.0168, 0.0064, 0.0105], 0.0, burlap);
    }
    // Stakes driven into the dry side to hold the bank, and reeds where the water stands.
    let (stake, reed, head) = (
        b.color("wood_dark"),
        b.color("grass_light"),
        b.color("wood_mid"),
    );
    for k in 0..5 {
        let x = -0.08 + k as f32 * 0.04;
        b.beam([x, 0.0, -0.05], [x, 0.03, -0.043], 0.0046, stake);
    }
    for (k, x) in [-0.076, -0.03, 0.018, 0.064].into_iter().enumerate() {
        let sway = 0.003 * b.wave(k as f32 * 0.2);
        for dx in [-0.004, 0.0, 0.005] {
            b.beam(
                [x + dx, 0.0, 0.082],
                [x + dx * 1.6 + sway, 0.03 + dx, 0.084],
                0.0016,
                reed,
            );
        }
        b.beam(
            [x + sway, 0.03, 0.084],
            [x + sway, 0.04, 0.084],
            0.003,
            head,
        );
    }
    for k in 0..7 {
        let x = -0.09 + k as f32 * 0.03;
        Drum::new([x, 0.0, 0.065], [0.014, 0.009], 0.014, 5)
            .twist(k as f32)
            .draw(b, stone, Some(stone));
    }
}

/// A cistern kept full against fires: a stone tank of water, half covered, with a bucket.
fn cistern(b: &mut Builder) {
    let (stone, rim, water, lid) = (
        b.color("rock_light"),
        b.color("rock_mid"),
        b.color("water_mid"),
        b.color("wood_mid"),
    );
    let h = 0.045;
    b.prism([0.0; 3], 0.05, h, 10, stone, rim, 0.0);
    b.prism([0.0, 0.025, 0.0], 0.0525, 0.008, 10, rim, rim, 0.0);
    b.prism([0.0; 3], 0.039, h + 0.0012, 10, water, water, 0.0);
    b.block([0.022, h, 0.0], 0.0, [0.042, 0.004, 0.084], lid, Some(lid));
    tools::bucket(b, &Frame::at([-0.065, 0.0, 0.03], U, 0.0, 0.0));
    // The lid is three planks with a handle; damp darkens the foot and moss grows in it.
    let (seam, moss) = (b.color("wood_dark"), b.color("grass_dark"));
    for x in [0.008, 0.022, 0.036] {
        b.beam([x, h + 0.0042, -0.04], [x, h + 0.0042, 0.04], 0.0012, seam);
    }
    b.beam(
        [0.022, h + 0.004, -0.008],
        [0.022, h + 0.009, -0.008],
        0.0022,
        seam,
    );
    b.beam(
        [0.022, h + 0.004, 0.008],
        [0.022, h + 0.009, 0.008],
        0.0022,
        seam,
    );
    b.beam(
        [0.022, h + 0.009, -0.009],
        [0.022, h + 0.009, 0.009],
        0.0026,
        seam,
    );
    Drum::new([0.0; 3], [0.0545, 0.0512], 0.007, 10).draw(b, rim, None);
    for (x, z) in [(-0.04, 0.036), (0.046, 0.026), (-0.03, -0.046)] {
        ball(b, [x, 0.004, z], [0.009, 0.005, 0.007], 0.0, [moss; 3]);
    }
}

/// Washing on a line between two posts: four pieces of a household's dyes, each lifting in the
/// breeze in its own time.
fn laundry(b: &mut Builder) {
    let (post, cord) = (b.color("wood_dark"), b.color("thatch_dark"));
    let (left, right, high) = (-0.065, 0.065, 0.075);
    for x in [left, right] {
        b.beam([x, 0.0, 0.0], [x, high + 0.006, 0.0], 0.008, post);
    }
    b.beam([left, high, 0.0], [right, high, 0.0], 0.003, cord);
    let pieces = [
        (-0.046, 0.026, 0.04, "cloth_indigo_light"),
        (-0.014, 0.02, 0.052, "bone"),
        (0.014, 0.024, 0.034, "cloth_madder_light"),
        (0.044, 0.018, 0.046, "cloth_ochre_light"),
    ];
    for (n, &(x, wide, long, dye)) in pieces.iter().enumerate() {
        let color = b.color(dye);
        // The free hem swings out from under the line.
        let swing = 0.012 * b.wave(n as f32 * 0.23);
        card(
            b,
            &[
                [x - wide / 2.0, high, 0.0],
                [x + wide / 2.0, high, 0.0],
                [x + wide / 2.0, high - long, swing],
                [x - wide / 2.0, high - long, swing * 0.7],
            ],
            color,
        );
    }
    // Pegs on the line and the basket the washing came in.
    let (peg, wicker, rim, linen) = (
        b.color("wood_light"),
        b.color("thatch_mid"),
        b.color("thatch_dark"),
        b.color("bone"),
    );
    for &(x, wide, _, _) in &pieces {
        for side in [-0.36, 0.36] {
            b.beam(
                [x + wide * side, high - 0.003, 0.0],
                [x + wide * side, high + 0.004, 0.0],
                0.0022,
                peg,
            );
        }
    }
    Drum::new([-0.03, 0.0, 0.034], [0.0105, 0.0145], 0.012, 8).draw(b, wicker, Some(rim));
    ball(
        b,
        [-0.03, 0.0125, 0.034],
        [0.0105, 0.0052, 0.0105],
        0.0,
        [linen; 3],
    );
    tuft(b, [0.066, 0.0, 0.012], 0.009);
}

/// A scarecrow in a field: a post and a crossbar, an old shirt stuffed with straw, a straw head
/// under a hat, and sleeves that stir in the wind.
fn scarecrow(b: &mut Builder) {
    let (post, shirt, dark, straw, hat) = (
        b.color("wood_dark"),
        b.color("cloth_undyed"),
        b.color("cloth_undyed_dark"),
        b.color("thatch_mid"),
        b.color("thatch_dark"),
    );
    b.beam([0.0, 0.0, 0.0], [0.0, 0.07, 0.0], 0.007, post);
    b.beam([-0.034, 0.052, 0.0], [0.034, 0.052, 0.0], 0.006, post);
    b.soft(
        [0.0, 0.03, 0.0],
        0.0,
        [0.026, 0.03, 0.014],
        0.004,
        shirt,
        shirt,
    );
    b.soft(
        [0.0, 0.03, 0.0],
        0.0,
        [0.027, 0.004, 0.015],
        0.001,
        dark,
        dark,
    );
    let stir = 0.006 * b.wave(0.0);
    for side in [-1.0, 1.0] {
        let cuff = [side * 0.034, 0.05, 0.0];
        b.beam([side * 0.014, 0.053, 0.0], cuff, 0.01, shirt);
        // Straw sticks out of each cuff and hangs.
        b.beam(cuff, [side * 0.04, 0.038, stir * side], 0.004, straw);
        b.beam(cuff, [side * 0.036, 0.036, -stir * side], 0.003, straw);
    }
    b.soft(
        [0.0, 0.06, 0.0],
        0.0,
        [0.016, 0.015, 0.015],
        0.004,
        straw,
        straw,
    );
    b.prism([0.0, 0.074, 0.0], 0.016, 0.002, 8, hat, hat, 0.3);
    b.cone([0.0, 0.076, 0.0], 0.009, 0.01, 8, hat, 0.3);
    // A stitched face, a patch on the shirt, a scarf, and a crow that is not afraid of it.
    let (ink, patch, scarf) = (
        b.color("ink"),
        b.color("cloth_madder"),
        b.color("cloth_indigo"),
    );
    for x in [-0.0045, 0.0045] {
        b.beam([x, 0.0688, 0.0076], [x, 0.0688, 0.0082], 0.0024, ink);
    }
    b.beam(
        [-0.0048, 0.0638, 0.0078],
        [0.0048, 0.0638, 0.0078],
        0.0012,
        ink,
    );
    for x in [-0.003, 0.0, 0.003] {
        b.beam([x, 0.0626, 0.0079], [x, 0.065, 0.0079], 0.0008, ink);
    }
    b.block(
        [0.006, 0.04, 0.0072],
        0.0,
        [0.008, 0.008, 0.0008],
        patch,
        Some(patch),
    );
    b.soft(
        [0.0, 0.0575, 0.0],
        0.0,
        [0.019, 0.0036, 0.0165],
        0.001,
        scarf,
        scarf,
    );
    b.beam([0.006, 0.058, 0.008], [0.009, 0.044, 0.0092], 0.0046, scarf);
    let crow = [
        b.color("soft_black"),
        b.color("warm_charcoal"),
        b.color("warm_charcoal"),
    ];
    let beak = b.color("rock_dark");
    perched(b, [-0.03, 0.055, 0.0], -0.6, crow, beak);
}

/// A small bird perched at `at`, facing `yaw`: a round body, a head, a beak and a tail. A crow on
/// the scarecrow, a sparrow on the fence, a gull on the dock: something alive on a still thing.
/// Its head turns to look about through the loop.
fn perched(b: &mut Builder, at: Point, yaw: f32, plumage: [Color; 3], beak: Color) {
    let (s, c) = yaw.sin_cos();
    let to = |side: f32, up: f32, ahead: f32| -> Point {
        [
            at[0] + side * c + ahead * s,
            at[1] + up,
            at[2] - side * s + ahead * c,
        ]
    };
    for side in [-0.0012, 0.0012] {
        b.beam(to(side, 0.0, 0.0), to(side, 0.003, 0.0), 0.0008, beak);
    }
    ball(
        b,
        to(0.0, 0.0062, -0.0006),
        [0.0036, 0.0036, 0.0052],
        0.0,
        plumage,
    );
    tube(
        b,
        &[
            (to(0.0, 0.0062, -0.004), 0.0022),
            (to(0.0, 0.0052, -0.0098), 0.0009),
        ],
        4,
        plumage[0],
    );
    let look = 0.0022 * b.wave(0.3);
    let head = to(look, 0.0108, 0.0032);
    ball(b, head, [0.0026, 0.0025, 0.0027], 0.0, plumage);
    b.beam(
        [head[0] + 0.002 * s, head[1], head[2] + 0.002 * c],
        [head[0] + 0.0052 * s, head[1] - 0.0004, head[2] + 0.0052 * c],
        0.0012,
        beak,
    );
}

/// A tuft of grass at the foot of something that has stood there a while.
fn tuft(b: &mut Builder, at: Point, size: f32) {
    let (blade, tip) = (b.color("grass_mid"), b.color("grass_light"));
    for (k, (dx, dz)) in [(0.0, 0.0), (0.5, 0.3), (-0.45, 0.35), (0.1, -0.5)]
        .into_iter()
        .enumerate()
    {
        let foot = [at[0] + dx * size, at[1], at[2] + dz * size];
        let color = if k % 2 == 0 { blade } else { tip };
        b.cone(
            foot,
            size * 0.32,
            size * (1.0 + 0.3 * dx),
            4,
            color,
            k as f32,
        );
    }
}

/// The town's own scale, where every measure sold on the plaza can be checked: a post, a beam
/// that tips a little as the pans settle, and the stamped weights on a block beside it.
fn public_scale(b: &mut Builder) {
    let (post, brass, chain, stone, iron) = (
        b.color("wood_dark"),
        b.color("brass"),
        b.color("rock_dark"),
        b.color("rock_light"),
        b.color("rock_dark"),
    );
    b.block([0.0; 3], 0.0, [0.05, 0.012, 0.05], stone, Some(stone));
    b.beam([0.0, 0.012, 0.0], [0.0, 0.1, 0.0], 0.009, post);
    let tip = 0.008 * b.wave(0.0);
    let (left, right) = ([-0.05, 0.094 + tip, 0.0], [0.05, 0.094 - tip, 0.0]);
    b.beam(left, right, 0.005, brass);
    for end in [left, right] {
        let pan = [end[0], end[1] - 0.04, 0.0];
        for (dx, dz) in [(-0.012, 0.0), (0.012, 0.0), (0.0, 0.012)] {
            b.beam(end, [pan[0] + dx, pan[1], pan[2] + dz], 0.0014, chain);
        }
        b.prism(pan, 0.016, 0.003, 8, brass, brass, 0.0);
    }
    b.block(
        [0.06, 0.0, 0.03],
        0.0,
        [0.03, 0.02, 0.022],
        post,
        Some(post),
    );
    for (n, r) in [0.007_f32, 0.0055, 0.004].into_iter().enumerate() {
        b.prism(
            [0.051 + n as f32 * 0.0095, 0.02, 0.03],
            r,
            r * 1.3,
            6,
            iron,
            iron,
            0.0,
        );
    }
}

/// A standing stone with writing cut into it: the first thing a town that has learnt to write
/// sets down where everyone can see it.
fn stele(b: &mut Builder) {
    let (stone, face, cut, base) = (
        b.color("rock_mid"),
        b.color("rock_light"),
        b.color("rock_dark"),
        b.color("rock_dark"),
    );
    b.block([0.0; 3], 0.0, [0.06, 0.012, 0.03], base, Some(stone));
    let outline = [
        (-0.022, 0.0),
        (0.022, 0.0),
        (0.022, 0.07),
        (0.014, 0.084),
        (0.0, 0.089),
        (-0.014, 0.084),
        (-0.022, 0.07),
    ];
    let frame = Frame::at([0.0, 0.012, 0.0], 1.0, 0.0, 0.0);
    extrude(b, &frame, &outline, -0.006, 0.006, stone);
    front(b, [-0.018, 0.018], [0.02, 0.078], 0.0064, face);
    for (n, y) in [0.082, 0.073, 0.064, 0.055, 0.046, 0.037]
        .into_iter()
        .enumerate()
    {
        let half = if n == 5 { 0.008 } else { 0.014 };
        b.beam([-half, y, 0.0068], [half, y, 0.0068], 0.0022, cut);
    }
}

/// The heavy plough: a wheel and a beam, an iron share and coulter that turn the soil, and the
/// handles the ploughman leans on.
fn plough(b: &mut Builder) {
    let (wood, dark, iron, bright) = (
        b.color("wood_mid"),
        b.color("wood_dark"),
        b.color("rock_dark"),
        b.color("rock_light"),
    );
    b.beam([-0.06, 0.03, 0.0], [0.075, 0.034, 0.0], 0.008, wood);
    cylinder(
        b,
        [0.06, 0.018, -0.012],
        [0.06, 0.018, 0.012],
        0.018,
        8,
        dark,
        Some(wood),
    );
    for z in [-0.012, 0.012] {
        b.beam([0.06, 0.018, z], [0.066, 0.034, z * 0.3], 0.004, dark);
    }
    b.beam([-0.01, 0.032, 0.0], [-0.022, 0.0, 0.0], 0.005, iron);
    slab(
        b,
        [-0.05, 0.004, 0.0],
        [-0.012, 0.02, 0.006],
        [0.0, 0.0, 1.0],
        [0.016, 0.004],
        bright,
    );
    b.beam([-0.04, 0.03, 0.0], [-0.05, 0.004, 0.0], 0.007, dark);
    for z in [-0.014, 0.014] {
        b.beam([-0.05, 0.03, z * 0.4], [-0.11, 0.07, z], 0.005, wood);
    }
    b.beam([-0.11, 0.07, -0.016], [-0.11, 0.07, 0.016], 0.005, dark);
    // The furrow it has just opened.
    let soil = b.color("soil_dark");
    b.block(
        [-0.09, 0.0, 0.004],
        0.0,
        [0.07, 0.004, 0.012],
        soil,
        Some(soil),
    );
}

/// An electric street lamp: a tall iron post, a curved arm and a globe that glows, with the
/// wire that feeds it.
fn streetlamp(b: &mut Builder) {
    let (iron, glow, halo, wire) = (
        b.color("rock_dark"),
        b.color("pale_gold"),
        b.color("bone"),
        b.color("soft_black"),
    );
    Drum::new([0.0; 3], [0.012, 0.008], 0.014, 6).draw(b, iron, Some(iron));
    b.beam([0.0, 0.014, 0.0], [0.0, 0.15, 0.0], 0.006, iron);
    b.beam([0.0, 0.15, 0.0], [0.012, 0.166, 0.0], 0.005, iron);
    b.beam([0.012, 0.166, 0.0], [0.034, 0.166, 0.0], 0.005, iron);
    b.cone([0.034, 0.156, 0.0], 0.014, 0.012, 6, iron, 0.0);
    ball(
        b,
        [0.034, 0.149, 0.0],
        [0.009, 0.009, 0.009],
        0.0,
        [glow, glow, halo],
    );
    b.beam([0.0, 0.15, 0.0], [-0.03, 0.158, 0.0], 0.0014, wire);
}

/// How high a bench's seat is, whatever it is made of: a figure sits on it at this height.
pub(super) const SEAT: f32 = 0.02;

/// The pump that took the well's place: an iron column with a long handle that works up and
/// down, a spout, and a stone trough that the water falls into.
fn pump(b: &mut Builder) {
    let (iron, stone, water, rim) = (
        b.color("rock_dark"),
        b.color("rock_light"),
        b.color("water_mid"),
        b.color("rock_mid"),
    );
    b.block([0.0; 3], 0.0, [0.06, 0.012, 0.06], stone, Some(rim));
    Drum::new([0.0, 0.012, 0.0], [0.012, 0.009], 0.07, 8).draw(b, iron, Some(iron));
    b.cone([0.0, 0.082, 0.0], 0.012, 0.012, 8, iron, 0.0);
    let work = 0.018 * b.wave(0.0);
    b.beam([0.0, 0.075, 0.0], [-0.05, 0.085 + work, 0.0], 0.005, iron);
    b.beam([0.0, 0.06, 0.0], [0.028, 0.056, 0.0], 0.006, iron);
    b.block(
        [0.05, 0.0, 0.0],
        0.0,
        [0.05, 0.022, 0.036],
        stone,
        Some(water),
    );
    if work < 0.0 {
        b.beam([0.028, 0.054, 0.0], [0.034, 0.024, 0.0], 0.003, water);
    }
}

/// A fountain for a plaza that has water in pipes: a round basin, a stem and a jet that
/// rises and falls.
fn fountain(b: &mut Builder) {
    let (stone, rim, water, foam) = (
        b.color("rock_light"),
        b.color("rock_mid"),
        b.color("water_shallow"),
        b.color("water_foam"),
    );
    b.prism([0.0; 3], 0.06, 0.02, 10, stone, rim, 0.0);
    b.prism([0.0; 3], 0.05, 0.021, 10, water, water, 0.0);
    Drum::new([0.0, 0.02, 0.0], [0.012, 0.008], 0.04, 8).draw(b, stone, Some(rim));
    b.prism([0.0, 0.06, 0.0], 0.026, 0.006, 8, stone, water, 0.0);
    let jet = 0.03 + 0.012 * b.wave(0.0);
    b.beam([0.0, 0.066, 0.0], [0.0, 0.066 + jet, 0.0], 0.004, foam);
    for k in 0..4 {
        let a = k as f32 * FRAC_PI_2 + b.phase();
        b.beam(
            [0.0, 0.066 + jet, 0.0],
            [0.02 * a.cos(), 0.068, 0.02 * a.sin()],
            0.0022,
            foam,
        );
    }
}

/// The water point of the last eras: a white column with a tap, a panel over it and a planter
/// that drinks what is spilled.
fn water_station(b: &mut Builder) {
    let (shell, trim, panel, water, leaf) = (
        b.color("bone"),
        b.color("plaster_shadow"),
        b.color("muted_blue"),
        b.color("water_foam"),
        b.color("leaf_mid"),
    );
    Drum::new([0.0; 3], [0.02, 0.016], 0.08, 8).draw(b, shell, Some(trim));
    b.beam([0.0, 0.05, 0.016], [0.0, 0.046, 0.03], 0.005, trim);
    let lit = if b.wave(0.0) > 0.0 { water } else { panel };
    b.block(
        [0.0, 0.066, 0.0168],
        0.0,
        [0.012, 0.008, 0.002],
        lit,
        Some(lit),
    );
    card(
        b,
        &[
            [-0.03, 0.09, 0.02],
            [0.03, 0.09, 0.02],
            [0.03, 0.11, -0.02],
            [-0.03, 0.11, -0.02],
        ],
        panel,
    );
    b.beam([0.0, 0.08, 0.0], [0.0, 0.1, 0.0], 0.004, trim);
    b.block(
        [0.04, 0.0, 0.0],
        0.0,
        [0.03, 0.016, 0.04],
        shell,
        Some(trim),
    );
    let tones = [b.shade(leaf), leaf, b.tint(leaf)];
    crate::kit::shapes::leafy(b, [0.04, 0.03, 0.0], [0.016, 0.016, 0.02], 0.4, tones);
}

/// The plank of a bench at seat height, with a back behind it.
pub(super) fn seat(b: &mut Builder, long: f32, color: Color, back: Option<Color>) {
    b.block(
        [0.0, SEAT, 0.0],
        0.0,
        [long, 0.006, 0.024],
        color,
        Some(color),
    );
    if let Some(back) = back {
        for y in [0.03, 0.041] {
            b.block(
                [0.0, y, -0.013],
                0.0,
                [long, 0.008, 0.004],
                back,
                Some(back),
            );
        }
    }
}

/// A park bench of the industrial era: cast-iron ends with scrolled arms, wooden slats.
fn bench_iron(b: &mut Builder) {
    let (wood, iron) = (b.color("wood_mid"), b.color("rock_dark"));
    seat(b, 0.09, wood, Some(wood));
    for x in [-0.043, 0.043] {
        b.beam([x, 0.0, 0.009], [x, SEAT, 0.009], 0.005, iron);
        b.beam([x, 0.0, -0.011], [x, 0.052, -0.015], 0.005, iron);
        b.beam([x, 0.034, -0.012], [x, 0.034, 0.012], 0.004, iron);
        b.beam([x, 0.034, 0.012], [x, SEAT, 0.011], 0.004, iron);
    }
}

/// A concrete bench with a litter bin beside it.
fn bench_concrete(b: &mut Builder) {
    let (slab_color, foot, bin, lid) = (
        b.color("rock_light"),
        b.color("rock_mid"),
        b.color("leaf_dark"),
        b.color("rock_dark"),
    );
    seat(b, 0.09, slab_color, None);
    for x in [-0.03, 0.03] {
        b.block([x, 0.0, 0.0], 0.0, [0.012, SEAT, 0.02], foot, Some(foot));
    }
    Drum::new([0.062, 0.0, 0.0], [0.009, 0.011], 0.028, 8).draw(b, bin, Some(lid));
}

/// The bench of the last eras: a white sweep with a planter grown into one end.
fn bench_curved(b: &mut Builder) {
    let (shell, trim, leaf) = (
        b.color("bone"),
        b.color("plaster_shadow"),
        b.color("leaf_mid"),
    );
    seat(b, 0.09, shell, None);
    b.block([0.0, 0.0, 0.0], 0.0, [0.07, SEAT, 0.014], trim, Some(trim));
    b.block(
        [0.0, SEAT, -0.013],
        0.0,
        [0.09, 0.02, 0.004],
        shell,
        Some(shell),
    );
    b.block(
        [-0.058, 0.0, 0.0],
        0.0,
        [0.026, 0.03, 0.03],
        shell,
        Some(trim),
    );
    let tones = [b.shade(leaf), leaf, b.tint(leaf)];
    crate::kit::shapes::leafy(b, [-0.058, 0.044, 0.0], [0.016, 0.018, 0.018], 0.2, tones);
}

/// A newspaper kiosk: an eight-sided booth under a pointed roof, papers hung round it.
fn kiosk(b: &mut Builder) {
    let (wood, roof, paper, ink, dark) = (
        b.color("leaf_dark"),
        b.color("roof_dark"),
        b.color("bone"),
        b.color("soft_black"),
        b.color("soft_black"),
    );
    b.prism([0.0; 3], 0.045, 0.07, 8, wood, wood, FRAC_PI_4 / 2.0);
    b.cone([0.0, 0.07, 0.0], 0.06, 0.035, 8, roof, FRAC_PI_4 / 2.0);
    b.cone([0.0, 0.105, 0.0], 0.008, 0.012, 6, wood, 0.0);
    let z = 0.045 * (TAU / 16.0).cos() + 0.002;
    front(b, [-0.018, 0.018], [0.03, 0.06], z, dark);
    b.block(
        [0.0, 0.026, z + 0.006],
        0.0,
        [0.05, 0.004, 0.014],
        wood,
        Some(wood),
    );
    for (n, x) in [-0.03, 0.03].into_iter().enumerate() {
        let lift = 0.003 * b.wave(n as f32 * 0.4);
        card(
            b,
            &[
                [x - 0.008, 0.062, z + 0.004],
                [x + 0.008, 0.062, z + 0.004],
                [x + 0.008, 0.036, z + 0.006 + lift],
                [x - 0.008, 0.036, z + 0.006 + lift],
            ],
            paper,
        );
        b.beam(
            [x - 0.005, 0.054, z + 0.0062],
            [x + 0.005, 0.054, z + 0.0062],
            0.0014,
            ink,
        );
    }
}

/// A food cart: a counter on wheels under a striped parasol, a pot that steams.
fn food_cart(b: &mut Builder) {
    let (body, top, wheel, red, white, pole) = (
        b.color("plaster_shadow"),
        b.color("rock_light"),
        b.color("soft_black"),
        b.color("cloth_madder"),
        b.color("bone"),
        b.color("rock_dark"),
    );
    b.block([0.0, 0.014, 0.0], 0.0, [0.08, 0.036, 0.04], body, Some(top));
    for x in [-0.028, 0.028] {
        cylinder(
            b,
            [x, 0.014, 0.021],
            [x, 0.014, 0.025],
            0.014,
            8,
            wheel,
            Some(pole),
        );
    }
    b.beam([0.045, 0.04, 0.0], [0.065, 0.04, 0.0], 0.004, pole);
    b.beam([0.0, 0.05, 0.0], [0.0, 0.11, 0.0], 0.004, pole);
    for k in 0..8 {
        let (a0, a1) = (k as f32 * TAU / 8.0, (k + 1) as f32 * TAU / 8.0);
        card(
            b,
            &[
                [0.0, 0.118, 0.0],
                [0.055 * a0.cos(), 0.1, 0.055 * a0.sin()],
                [0.055 * a1.cos(), 0.1, 0.055 * a1.sin()],
            ],
            if k % 2 == 0 { red } else { white },
        );
    }
    Drum::new([-0.02, 0.05, 0.0], [0.009, 0.011], 0.012, 8).draw(b, pole, Some(white));
    if b.step.is_some() {
        super::disasters::hearth_smoke(b, [-0.02, 0.066, 0.0], 1, 0.22);
    }
}

/// A vending pod of the last eras: a white capsule with a lit window that serves by itself.
fn pod(b: &mut Builder) {
    let (shell, trim, glass, lit) = (
        b.color("bone"),
        b.color("plaster_shadow"),
        b.color("window_glass"),
        b.color("pale_gold"),
    );
    ball(
        b,
        [0.0, 0.045, 0.0],
        [0.04, 0.048, 0.036],
        0.0,
        [trim, shell, shell],
    );
    front(b, [-0.022, 0.022], [0.04, 0.07], 0.0345, glass);
    let glow = if b.wave(0.0) > 0.0 { lit } else { glass };
    front(b, [-0.016, 0.016], [0.024, 0.032], 0.0352, glow);
    b.block([0.0, 0.0, 0.0], 0.0, [0.05, 0.006, 0.045], trim, Some(trim));
    let goods = [
        b.color("berry"),
        b.color("leaf_light"),
        b.color("pale_gold"),
    ];
    for (n, x) in [-0.012, 0.0, 0.012].into_iter().enumerate() {
        front(b, [x - 0.004, x + 0.004], [0.048, 0.06], 0.0355, goods[n]);
    }
}

/// A gas lamp: a fluted iron post, a ladder bar for the lamplighter and a square lantern
/// whose flame trembles.
fn gaslamp(b: &mut Builder) {
    let (iron, glass, flame) = (
        b.color("rock_dark"),
        b.color("window_glass"),
        b.color("pale_gold"),
    );
    Drum::new([0.0; 3], [0.013, 0.009], 0.016, 8).draw(b, iron, Some(iron));
    b.beam([0.0, 0.016, 0.0], [0.0, 0.105, 0.0], 0.006, iron);
    b.beam([-0.018, 0.088, 0.0], [0.018, 0.088, 0.0], 0.003, iron);
    Drum::new([0.0, 0.105, 0.0], [0.008, 0.013], 0.024, 4)
        .twist(FRAC_PI_4)
        .draw(b, glass, Some(iron));
    let waver = 0.002 * b.wave(0.0);
    b.cone([waver, 0.108, 0.0], 0.005, 0.014, 4, flame, 0.3);
    b.cone([0.0, 0.129, 0.0], 0.017, 0.012, 4, iron, FRAC_PI_4);
    b.beam([0.0, 0.141, 0.0], [0.0, 0.15, 0.0], 0.003, iron);
}
/// The flag over a town hall: a pole with a brass knob and a cloth that the wind runs through,
/// stiff at the pole and loose at its end.
fn flag(b: &mut Builder) {
    const CUTS: usize = 6;
    let (pole, knob) = (b.color("wood_dark"), b.color("brass"));
    let (cloth, band) = (b.color("cloth_madder"), b.color("cloth_ochre"));
    b.beam([0.0; 3], [0.0, 0.098, 0.0], 0.0032, pole);
    ball(b, [0.0, 0.1, 0.0], [0.0034; 3], 0.0, [knob; 3]);
    let phase = b.phase();
    let edge = |n: usize| -> [f32; 3] {
        let u = n as f32 / CUTS as f32;
        let ripple = ((phase - u * 0.9) * TAU).sin();
        [
            0.002 + 0.058 * u,
            0.094 - 0.012 * u * u + 0.004 * u * ripple,
            0.011 * u * ripple,
        ]
    };
    for n in 0..CUTS {
        let (p, q) = (edge(n), edge(n + 1));
        for (from, to, color) in [
            (0.0, 0.012, cloth),
            (0.012, 0.024, band),
            (0.024, 0.036, cloth),
        ] {
            let down = |p: Point, by: f32| [p[0], p[1] - by, p[2]];
            card(
                b,
                &[down(p, from), down(q, from), down(q, to), down(p, to)],
                color,
            );
        }
    }
}

/// A weathercock: it swings to every gust and never comes to rest.
fn vane(b: &mut Builder) {
    let (iron, gilt) = (b.color("warm_charcoal"), b.color("brass"));
    b.beam([0.0; 3], [0.0, 0.036, 0.0], 0.0026, iron);
    let turn = 0.45 * b.wave(0.0) + 0.16 * (b.phase() * 2.0 * TAU).sin();
    let (sin, cos) = turn.sin_cos();
    let at = |x: f32, y: f32| [x * cos, y, -x * sin];
    b.beam(at(-0.02, 0.031), at(0.022, 0.031), 0.0024, iron);
    card(
        b,
        &[at(0.028, 0.031), at(0.018, 0.0365), at(0.018, 0.0255)],
        gilt,
    );
    // The cock: breast, tail and comb.
    card(
        b,
        &[
            at(-0.006, 0.033),
            at(0.006, 0.033),
            at(0.009, 0.046),
            at(-0.002, 0.04),
        ],
        gilt,
    );
    card(
        b,
        &[
            at(-0.006, 0.033),
            at(-0.002, 0.04),
            at(-0.016, 0.048),
            at(-0.018, 0.036),
        ],
        gilt,
    );
}
