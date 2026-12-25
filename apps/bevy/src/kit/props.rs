//! Objects: what stands in streets, fields and harbours (carts, barrels, fences, boats...), and
//! the marks of the game's systems on the land: graves for funerals, a levee against floods, a
//! cistern against fires. Long objects (carts, boats, fences, levees) lie along x, so their
//! readable side faces the camera.
use super::buildings::{card, cylinder, front, slab, Color, Drum};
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
    Drum::new([at[0], at[1] + half, at[2]], [0.023, 0.02], half, 10).draw(b, staves, Some(lid));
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
}

/// A sack at `at`: upright with a tied neck, or lying when `size` is longer than tall.
fn sack(b: &mut Builder, at: Point, yaw: f32, size: Point, color: Color) {
    b.block(at, yaw, size, color, Some(color));
    if size[1] > size[0] {
        let tie = b.color("thatch_dark");
        let top = [at[0], at[1] + size[1], at[2]];
        b.cone(top, size[0] * 0.5, 0.012, 4, color, yaw + FRAC_PI_4);
        b.prism(top, 0.004, 0.004, 4, tie, tie, yaw);
    }
}

fn sacks(b: &mut Builder) {
    let (light, dark, grain) = (b.color("aged_paper"), b.color("dust"), b.color("pale_gold"));
    let upright = [0.026, 0.034, 0.02];
    for (x, yaw, color) in [(-0.03, 0.1, light), (0.0, -0.2, dark), (0.03, 0.25, light)] {
        sack(b, [x, 0.0, -0.015], yaw, upright, color);
    }
    let lying = [0.036, 0.018, 0.024];
    sack(b, [-0.018, 0.0, 0.022], 0.3, lying, dark);
    sack(b, [0.022, 0.0, 0.026], -0.2, lying, light);
    // An open sack spilling its grain.
    b.block(
        [0.06, 0.0, 0.02],
        0.0,
        [0.026, 0.028, 0.022],
        light,
        Some(grain),
    );
    b.cone([0.07, 0.0, 0.042], 0.014, 0.008, 6, grain, 0.3);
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
        for k in 0..2 {
            let a = k as f32 * FRAC_PI_2 + FRAC_PI_4;
            let (dx, dy) = (a.cos() * r * 0.85, a.sin() * r * 0.85);
            b.beam(
                [axle_x - dx, r - dy, face],
                [axle_x + dx, r + dy, face],
                0.004,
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
    for (x, z, yaw) in [(-0.03, -0.01, 0.3), (0.005, 0.01, -0.2)] {
        b.block([x, top, z], yaw, [0.03, 0.02, 0.022], load, Some(load));
    }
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
    for k in 0..stripes {
        let x0 = -0.07 + 0.14 * k as f32 / stripes as f32;
        let x1 = -0.07 + 0.14 * (k + 1) as f32 / stripes as f32;
        let color = if k % 2 == 0 { red } else { white };
        card(
            b,
            &[
                [x0, back.1, back.0],
                [x1, back.1, back.0],
                [x1, fore.1, fore.0],
                [x0, fore.1, fore.0],
            ],
            color,
        );
        card(
            b,
            &[
                [x0, fore.1, fore.0],
                [x1, fore.1, fore.0],
                [(x0 + x1) / 2.0, fore.1 - 0.014, fore.0],
            ],
            color,
        );
    }
    let goods = [
        b.color("terracotta"),
        b.color("leaf_light"),
        b.color("pale_gold"),
    ];
    for (k, color) in goods.into_iter().enumerate() {
        let x = -0.035 + k as f32 * 0.035;
        b.cone([x, 0.04, 0.01], 0.015, 0.016, 6, color, k as f32);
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
    b.beam([0.0, 0.075, 0.0], [0.0, 0.057, 0.0], 0.002, rope);
    tools::bucket(b, &Frame::at([0.0, 0.04, 0.0], U * 0.85, 0.0, 0.0));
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
    b.block(
        [0.0, 0.034, -0.013],
        0.0,
        [0.085, 0.016, 0.005],
        seat,
        Some(seat),
    );
}

/// A street lamp: an iron post and a glazed lantern that lights up at night.
fn lamp(b: &mut Builder) {
    let (iron, glass) = (b.color("rock_dark"), b.color("window_glass"));
    Drum::new([0.0; 3], [0.011, 0.007], 0.012, 6).draw(b, iron, Some(iron));
    b.beam([0.0; 3], [0.0, 0.09, 0.0], 0.006, iron);
    b.block(
        [0.0, 0.088, 0.0],
        FRAC_PI_4,
        [0.016, 0.004, 0.016],
        iron,
        Some(iron),
    );
    b.prism([0.0, 0.092, 0.0], 0.0105, 0.02, 4, glass, glass, FRAC_PI_4);
    for k in 0..4 {
        let a = FRAC_PI_4 + k as f32 * FRAC_PI_2;
        let (x, z) = (0.0105 * a.cos(), 0.0105 * a.sin());
        b.beam([x, 0.092, z], [x, 0.112, z], 0.0025, iron);
    }
    b.cone([0.0, 0.112, 0.0], 0.015, 0.014, 4, iron, 0.0);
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
    b.cone([0.0, 0.058, 0.0], 0.008, 0.026, 5, coals, 0.2);
    b.cone([0.008, 0.056, 0.005], 0.005, 0.016, 4, coals, 0.9);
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
}

/// A haystack around its pole, and a bale beside it.
fn haystack(b: &mut Builder) {
    let (hay, dark, pole) = (
        b.color("thatch_mid"),
        b.color("thatch_dark"),
        b.color("wood_dark"),
    );
    Drum::new([0.0; 3], [0.04, 0.047], 0.03, 9).draw(b, hay, None);
    b.cone([0.0, 0.03, 0.0], 0.049, 0.055, 9, hay, 0.0);
    b.cone([0.0, 0.068, 0.0], 0.018, 0.02, 9, dark, 0.2);
    b.beam([0.0, 0.07, 0.0], [0.0, 0.1, 0.0], 0.005, pole);
    b.block(
        [0.062, 0.0, 0.03],
        0.3,
        [0.036, 0.022, 0.024],
        hay,
        Some(dark),
    );
}

/// A standing stone, leaning a little, with a smaller stone at its foot.
fn menhir(b: &mut Builder) {
    let (stone, top, moss) = (
        b.color("rock_light"),
        b.color("rock_mid"),
        b.color("grass_dark"),
    );
    Drum::new([0.0; 3], [0.024, 0.013], 0.11, 5)
        .twist(0.3)
        .shift([0.006, 0.002])
        .draw(b, stone, Some(top));
    Drum::new([0.03, 0.0, 0.018], [0.013, 0.008], 0.018, 5)
        .twist(1.0)
        .draw(b, top, Some(stone));
    b.crown([-0.02, 0.0, 0.012], 0.014, 0.012, moss, 0.4);
}

/// A boat hull along x, bow toward +x: painted outside, a rim on top, planks and a floor inside.
/// `size` is length, depth and beam; `paint` is outside, rim, inside and floor.
fn hull(b: &mut Builder, size: Point, paint: [Color; 4]) {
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
}

/// A poorer grave: a wooden cross over a mound.
fn grave_cross(b: &mut Builder) {
    let (wood, flower) = (b.color("wood_mid"), b.color("berry"));
    mound(b, 0.06);
    b.beam([0.0, 0.0, -0.022], [0.0, 0.055, -0.022], 0.006, wood);
    b.beam([-0.015, 0.04, -0.022], [0.015, 0.04, -0.022], 0.006, wood);
    b.crown([0.006, 0.008, 0.02], 0.007, 0.008, flower, 0.5);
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
    for k in 0..6 {
        let x = -0.083 + k as f32 * 0.033;
        b.block([x, 0.048, 0.0], 0.0, [0.03, 0.012, 0.02], bags, Some(bags));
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
}
