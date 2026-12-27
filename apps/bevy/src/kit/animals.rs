//! The animals of a village: hens, sheep, a dog and a cat. They are set dressing, not agents of
//! the simulation, but they keep the world's proportions (a hen comes up to a shin, a sheep to
//! a hip) and each has one small movement of its own, so a yard is never quite still. They are
//! modelled from round shapes (`shapes`), with the anatomy that makes each one read at a
//! glance: the hen's comb and fanned tail, the sheep's dark face out of a ball of wool, the
//! dog's muzzle and pricked ears, the cat's upright sit and curled tail.
use super::shapes::{ball, tube};
use super::{Builder, Model, Point};

pub const MODELS: &[Model] = &[
    Model {
        id: "animal_hen",
        nombre: "Gallina",
        build: hen,
    },
    Model {
        id: "animal_sheep",
        nombre: "Oveja",
        build: sheep,
    },
    Model {
        id: "animal_dog",
        nombre: "Perro",
        build: dog,
    },
    Model {
        id: "animal_cat",
        nombre: "Gato",
        build: cat,
    },
    Model {
        id: "animal_hen_walking",
        nombre: "Gallina andando",
        build: |b| on_the_move(b, hen),
    },
    Model {
        id: "animal_sheep_walking",
        nombre: "Oveja andando",
        build: |b| on_the_move(b, sheep),
    },
    Model {
        id: "animal_dog_walking",
        nombre: "Perro andando",
        build: |b| on_the_move(b, dog),
    },
    Model {
        id: "animal_cat_walking",
        nombre: "Gato andando",
        build: |b| on_the_move(b, cat),
    },
];

/// How fast an animal goes through its loop while it stands: a ewe raises her head every few
/// seconds and a cat flicks its tail when it feels like it, not once a second like a clock. Its
/// walk always goes at full speed, to keep time with the ground it covers.
pub fn tempo(id: &str) -> f32 {
    match id {
        "animal_sheep" => 0.25,
        "animal_cat" => 0.34,
        "animal_hen" => 0.5,
        // It stands like a post for seconds and strikes once.
        "wild_heron" => 0.2,
        _ => 1.0,
    }
}

/// Where a walking foot is in its stride: how far ahead of its rest, and how far off the ground.
/// It is lifted only while it travels forward.
fn footfall(b: &Builder, offset: f32, stride: f32, lift: f32) -> (f32, f32) {
    if !b.walks() {
        return (0.0, 0.0);
    }
    (
        stride * b.wave(offset),
        lift * b.wave(offset + 0.25).max(0.0),
    )
}

/// An animal drawn at its walk, for the catalog: on the island the flock asks for it itself
/// (`motion::WALKING`) while it is going somewhere. At rest it is caught in mid stride.
fn on_the_move(b: &mut Builder, animal: fn(&mut Builder)) {
    let asked = b.step;
    b.step = Some(asked.unwrap_or(2) | super::motion::WALKING);
    animal(b);
    b.step = asked;
}

fn add(a: Point, b: Point) -> Point {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

/// A white hen that pecks at the ground: twice in a loop the head goes down and comes back.
fn hen(b: &mut Builder) {
    let (feather, under, comb, beak, leg, ink) = (
        b.color("bone"),
        b.color("plaster_shadow"),
        b.color("berry"),
        b.color("pale_gold"),
        b.color("brass"),
        b.color("ink"),
    );
    // Walking, the feet go one before the other and the one that travels is picked up.
    let walks = b.walks();
    for (n, x) in [-0.0024, 0.0024].into_iter().enumerate() {
        let swing = if walks { b.wave(n as f32 * 0.5) } else { 0.0 };
        // A slanted leg dips a hair at the foot: a walking foot is carried that much higher.
        let (ahead, up) = (
            0.003 * swing,
            0.0016 * swing.max(0.0) * (1.0 - swing.max(0.0)) * 4.0
                + if walks { 0.0003 } else { 0.0 },
        );
        b.beam([x, up, ahead], [x, 0.0062, -0.0006], 0.0013, leg);
        // Three toes spread on the ground.
        for (dx, dz) in [(0.0, 0.0042), (-0.0018, 0.0032), (0.0018, 0.0032)] {
            b.beam(
                [x, up + 0.0004, ahead],
                [x + dx, up + 0.0004, ahead + dz],
                0.0009,
                leg,
            );
        }
    }
    // The body: a plump egg, breast forward and a little raised.
    ball(
        b,
        [0.0, 0.0098, -0.001],
        [0.0052, 0.0048, 0.0084],
        0.22,
        [under, feather, feather],
    );
    for side in [-1.0, 1.0] {
        ball(
            b,
            [side * 0.0044, 0.0102, -0.0018],
            [0.0016, 0.0031, 0.0054],
            0.1,
            [under, under, feather],
        );
    }
    // The tail stands up in a fan of three feathers.
    for (dx, high) in [(0.0, 0.019), (-0.0026, 0.0172), (0.0026, 0.0172)] {
        tube(
            b,
            &[
                ([dx * 0.3, 0.0108, -0.0066], 0.0026),
                ([dx * 0.8, 0.0152, -0.0102], 0.0022),
                ([dx, high, -0.0122], 0.0009),
            ],
            5,
            if dx == 0.0 { feather } else { under },
        );
    }
    // Down to peck for part of the loop, then up again.
    // Walking, the head is carried high and thrust forward with each step, as hens do.
    let down = if walks {
        0.0
    } else {
        (b.wave(0.0) * 2.0).clamp(0.0, 1.0) * if b.wave(0.25) > 0.0 { 1.0 } else { 0.0 }
    };
    let thrust = if walks {
        0.0016 * (b.wave(0.0) * 2.0).clamp(-1.0, 1.0)
    } else {
        0.0
    };
    let head = [0.0, 0.0148 - 0.0098 * down, 0.0082 + 0.003 * down + thrust];
    tube(
        b,
        &[([0.0, 0.0112, 0.0048], 0.0032), (head, 0.0023)],
        6,
        feather,
    );
    ball(b, head, [0.0026, 0.0026, 0.0029], 0.0, [feather; 3]);
    tube(
        b,
        &[
            (add(head, [0.0, 0.0022, 0.0018]), 0.0011),
            (add(head, [0.0, 0.0033, 0.0002]), 0.0014),
            (add(head, [0.0, 0.0024, -0.0016]), 0.0009),
        ],
        4,
        comb,
    );
    ball(
        b,
        add(head, [0.0, -0.0022, 0.0022]),
        [0.0009, 0.0013, 0.0009],
        0.0,
        [comb; 3],
    );
    tube(
        b,
        &[
            (add(head, [0.0, 0.0002, 0.0024]), 0.0011),
            (add(head, [0.0, -0.0003, 0.0052]), 0.0002),
        ],
        4,
        beak,
    );
    for side in [-1.0, 1.0] {
        let eye = add(head, [side * 0.0023, 0.0008, 0.0012]);
        b.beam(eye, add(eye, [side * 0.0004, 0.0, 0.0]), 0.0009, ink);
    }
}

/// A sheep that grazes: a ball of wool on four dark legs, the dark head down in the grass most
/// of the time and up to look around now and then.
fn sheep(b: &mut Builder) {
    let (wool, under, top, face, hoof) = (
        b.color("bone"),
        b.color("plaster_shadow"),
        b.color("hair_white"),
        b.color("warm_charcoal"),
        b.color("soft_black"),
    );
    // Walking, the legs go in diagonal pairs and the hoof that travels is lifted.
    let walks = b.walks();
    for (n, (x, z)) in [
        (-0.0062, 0.0105),
        (0.0062, 0.0105),
        (-0.0062, -0.0115),
        (0.0062, -0.0115),
    ]
    .into_iter()
    .enumerate()
    {
        let swing = if walks {
            b.wave(if n == 0 || n == 3 { 0.0 } else { 0.5 })
        } else {
            0.0
        };
        let (ahead, up) = (
            0.0042 * swing,
            0.0026 * swing.max(0.0) * (1.0 - swing.max(0.0)) * 4.0,
        );
        tube(
            b,
            &[
                ([x, 0.0165, z], 0.0032),
                ([x, 0.007 + up, z + ahead * 0.55], 0.0019),
                ([x, 0.0022 + up, z + ahead], 0.0021),
            ],
            6,
            face,
        );
        b.beam(
            [x, up, z + ahead + 0.0004],
            [x, up + 0.0024, z + ahead + 0.0004],
            0.0044,
            hoof,
        );
    }
    // The fleece: one big body and the lumps that make it wool and not a barrel.
    let fleece = [under, wool, top];
    ball(b, [0.0, 0.0228, 0.0], [0.0104, 0.0102, 0.0182], 0.0, fleece);
    ball(
        b,
        [0.0, 0.0252, 0.0115],
        [0.0096, 0.0094, 0.0088],
        0.0,
        fleece,
    );
    ball(
        b,
        [0.0, 0.0246, -0.0125],
        [0.0098, 0.009, 0.0086],
        0.0,
        fleece,
    );
    ball(
        b,
        [0.0, 0.0302, -0.0005],
        [0.0078, 0.0048, 0.0118],
        0.0,
        fleece,
    );
    for side in [-1.0, 1.0] {
        ball(
            b,
            [side * 0.0066, 0.0222, 0.002],
            [0.0052, 0.0072, 0.0098],
            0.0,
            fleece,
        );
    }
    ball(
        b,
        [0.0, 0.0232, -0.0196],
        [0.0028, 0.0034, 0.0026],
        0.0,
        fleece,
    );
    // Up to look around for a third of the loop, down grazing for the rest.
    // Going somewhere, it looks where it goes.
    // The head goes up and comes down through every place between; down, it nibbles.
    let up = if walks {
        1.0
    } else {
        let t = ((b.wave(0.1) - 0.1) / 0.75).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let nibble = 0.0011 * (1.0 - up) * (b.phase() * 3.0 * std::f32::consts::TAU).sin().abs();
    let head = [0.0, 0.0092 + 0.0188 * up + nibble, 0.0262 - 0.0012 * up];
    tube(
        b,
        &[
            ([0.0, 0.0238, 0.0152], 0.0062),
            (add(head, [0.0, 0.0034, -0.0048]), 0.0044),
        ],
        6,
        wool,
    );
    // The face: long, dark, nose toward the grass when it grazes.
    ball(
        b,
        head,
        [0.0041, 0.0043, 0.0068],
        -0.95 + 0.7 * up,
        [hoof, face, face],
    );
    ball(
        b,
        add(head, [0.0, 0.0042, -0.0038]),
        [0.0042, 0.0026, 0.0036],
        0.0,
        [wool, wool, top],
    );
    for side in [-1.0, 1.0] {
        tube(
            b,
            &[
                (add(head, [side * 0.003, 0.0032, -0.0042]), 0.0014),
                (add(head, [side * 0.0084, 0.0022, -0.0048]), 0.0009),
            ],
            4,
            face,
        );
    }
}

/// A village dog, standing: brown, with a pale muzzle and paws, pricked ears, a red collar and
/// a tail that wags.
fn dog(b: &mut Builder) {
    let (coat, pale, chalk, dark, collar, ink) = (
        b.color("wood_mid"),
        b.color("wood_light"),
        b.color("bone"),
        b.color("wood_dark"),
        b.color("berry"),
        b.color("ink"),
    );
    // Forelegs straight under the shoulder; hind legs bent at the hock. Walking, they go in
    // diagonal pairs.
    for (x, pair) in [(-0.0048, 0.0), (0.0048, 0.5)] {
        let (ahead, up) = footfall(b, pair, 0.0044, 0.0026);
        tube(
            b,
            &[
                ([x, 0.0185, 0.011], 0.0033),
                ([x, 0.008 + up * 0.8, 0.0114 + ahead * 0.45], 0.0021),
                ([x, 0.0016 + up, 0.0118 + ahead], 0.0019),
            ],
            6,
            coat,
        );
        let (back, high) = footfall(b, pair + 0.5, 0.0044, 0.0026);
        tube(
            b,
            &[
                ([x, 0.0195, -0.011], 0.0042),
                ([x, 0.0095 + high * 0.6, -0.0148 + back * 0.5], 0.0023),
                ([x, 0.0016 + high, -0.0122 + back], 0.0019),
            ],
            6,
            coat,
        );
        for (y, z) in [(up, 0.0132 + ahead), (high, -0.0108 + back)] {
            ball(
                b,
                [x, 0.0015 + y, z],
                [0.0025, 0.0015, 0.0034],
                0.0,
                [chalk; 3],
            );
        }
    }
    // Deep chest, tucked waist.
    tube(
        b,
        &[
            ([0.0, 0.0208, 0.0128], 0.0066),
            ([0.0, 0.0206, 0.0], 0.0062),
            ([0.0, 0.0212, -0.0128], 0.0054),
        ],
        8,
        coat,
    );
    ball(
        b,
        [0.0, 0.0198, 0.0112],
        [0.0066, 0.0078, 0.0078],
        0.0,
        [pale, coat, coat],
    );
    tube(
        b,
        &[
            ([0.0, 0.0238, 0.0138], 0.0052),
            ([0.0, 0.0296, 0.0192], 0.0041),
        ],
        6,
        coat,
    );
    tube(
        b,
        &[
            ([0.0, 0.0254, 0.015], 0.006),
            ([0.0, 0.0274, 0.0168], 0.0056),
        ],
        6,
        collar,
    );
    // A white blaze down the breast.
    ball(
        b,
        [0.0, 0.0196, 0.0178],
        [0.0036, 0.0058, 0.0026],
        0.15,
        [pale, chalk, chalk],
    );
    // It nods a little at each pair of steps.
    let nod = if b.walks() {
        0.0007 * (b.phase() * 2.0 * std::f32::consts::TAU).sin()
    } else {
        0.0
    };
    let head = [0.0, 0.031 + nod, 0.021];
    ball(b, head, [0.0046, 0.0044, 0.0054], 0.0, [coat, coat, coat]);
    tube(
        b,
        &[
            (add(head, [0.0, -0.0012, 0.0036]), 0.003),
            (add(head, [0.0, -0.0018, 0.01]), 0.0021),
        ],
        6,
        pale,
    );
    ball(
        b,
        add(head, [0.0, -0.0012, 0.0108]),
        [0.0012, 0.0011, 0.001],
        0.0,
        [ink; 3],
    );
    for side in [-1.0, 1.0] {
        let eye = add(head, [side * 0.0028, 0.0014, 0.0038]);
        b.beam(eye, add(eye, [side * 0.0005, 0.0, 0.0003]), 0.0012, ink);
        b.cone(
            add(head, [side * 0.0031, 0.0032, -0.0018]),
            0.0021,
            0.0048,
            4,
            dark,
            0.5,
        );
    }
    // The tail wags wide at the door; on the move it only swings with the hips.
    let wag = if b.walks() { 0.003 } else { 0.008 } * b.wave(0.0);
    let bend = [wag * 0.5, 0.029, -0.021];
    tube(
        b,
        &[([0.0, 0.0226, -0.0166], 0.0024), (bend, 0.0018)],
        5,
        coat,
    );
    // The tip is white, so the wag is seen from across the street.
    tube(
        b,
        &[(bend, 0.0018), ([wag, 0.0345, -0.0214], 0.0011)],
        5,
        chalk,
    );
}

/// A ginger cat sitting upright with its tail curled round, watching: a pale bib, muzzle and
/// paws, darker ears and tail tip, and only the tip of the tail moves.
fn cat(b: &mut Builder) {
    let (coat, pale, dark, nose, ink) = (
        b.color("cloth_ochre"),
        b.color("bone"),
        b.color("cloth_ochre_dark"),
        b.color("berry"),
        b.color("ink"),
    );
    if b.walks() {
        return prowling(b, [coat, pale, dark, nose, ink]);
    }
    // Haunches on the ground, the chest rising out of them.
    ball(
        b,
        [0.0, 0.006, -0.003],
        [0.0068, 0.0062, 0.0075],
        0.0,
        [dark, coat, coat],
    );
    tube(
        b,
        &[
            ([0.0, 0.005, 0.001], 0.0055),
            ([0.0, 0.0125, 0.0034], 0.0042),
            ([0.0, 0.0168, 0.0046], 0.0034),
        ],
        8,
        coat,
    );
    ball(
        b,
        [0.0, 0.0106, 0.0064],
        [0.003, 0.0046, 0.0021],
        0.25,
        [pale; 3],
    );
    for x in [-0.0024, 0.0024] {
        tube(
            b,
            &[([x, 0.0112, 0.0052], 0.0019), ([x, 0.0012, 0.0068], 0.0015)],
            5,
            coat,
        );
        ball(
            b,
            [x, 0.0011, 0.0078],
            [0.0018, 0.0011, 0.0024],
            0.0,
            [pale; 3],
        );
    }
    cat_head(b, [0.0, 0.0196, 0.0054], [coat, pale, dark, nose, ink]);
    // The tail comes round the right flank and its dark tip flicks.
    let flick = 0.004 * b.wave(0.0);
    tube(
        b,
        &[
            ([0.002, 0.002, -0.009], 0.002),
            ([0.0082, 0.002, -0.006], 0.0019),
            ([0.0104, 0.002, 0.001], 0.0017),
        ],
        5,
        coat,
    );
    tube(
        b,
        &[
            ([0.0104, 0.002, 0.001], 0.0017),
            ([0.0074 + flick, 0.0022, 0.0066], 0.0006),
        ],
        5,
        dark,
    );
}

/// The cat's head, the same sitting and walking. Colors: coat, pale, dark, nose, ink.
fn cat_head(b: &mut Builder, head: Point, [coat, pale, dark, nose, ink]: [[f32; 4]; 5]) {
    ball(b, head, [0.0052, 0.0044, 0.0046], 0.0, [coat, coat, coat]);
    ball(
        b,
        add(head, [0.0, -0.0014, 0.0038]),
        [0.0025, 0.0017, 0.0015],
        0.0,
        [pale; 3],
    );
    ball(
        b,
        add(head, [0.0, -0.0006, 0.0052]),
        [0.0007, 0.0006, 0.0005],
        0.0,
        [nose; 3],
    );
    for side in [-1.0, 1.0] {
        let eye = add(head, [side * 0.0023, 0.0008, 0.0039]);
        b.beam(eye, add(eye, [0.0, 0.0, 0.0004]), 0.0012, ink);
        b.cone(
            add(head, [side * 0.003, 0.0032, -0.0004]),
            0.002,
            0.0043,
            4,
            dark,
            0.5,
        );
    }
}

/// The cat on its way somewhere: long and low, the shoulders level with the back, each foot set
/// down in line with the last, and the tail carried up like a flag.
fn prowling(b: &mut Builder, colors: [[f32; 4]; 5]) {
    let [coat, pale, dark, ..] = colors;
    for (x, z, offset) in [
        (-0.0026, 0.0068, 0.0),
        (0.0026, 0.0068, 0.5),
        (-0.0028, -0.0072, 0.75),
        (0.0028, -0.0072, 0.25),
    ] {
        let (ahead, up) = footfall(b, offset, 0.0034, 0.0018);
        // Hind legs bend back at the hock, forelegs hang straight.
        let bend = if z < 0.0 { -0.0016 } else { 0.0004 };
        tube(
            b,
            &[
                ([x, 0.0098, z], 0.0024),
                ([x, 0.0052 + up * 0.7, z + bend + ahead * 0.5], 0.0016),
                ([x * 0.8, 0.0013 + up, z + ahead], 0.0013),
            ],
            5,
            coat,
        );
        ball(
            b,
            [x * 0.8, 0.0011 + up, z + ahead + 0.0008],
            [0.0017, 0.0011, 0.0022],
            0.0,
            [pale; 3],
        );
    }
    // The back ripples a hair as the weight goes from shoulder to hip.
    let roll = 0.0005 * b.wave(0.0);
    tube(
        b,
        &[
            ([0.0, 0.0116, -0.0104], 0.0032),
            ([0.0, 0.0118 - roll, -0.006], 0.0043),
            ([0.0, 0.0112, 0.0], 0.0041),
            ([0.0, 0.0118 + roll, 0.0062], 0.0041),
            ([0.0, 0.0138, 0.0098], 0.003),
        ],
        8,
        coat,
    );
    cat_head(b, [0.0, 0.0162, 0.0128], colors);
    let swing = 0.0022 * b.wave(0.2);
    tube(
        b,
        &[
            ([0.0, 0.0124, -0.0112], 0.0017),
            ([swing * 0.3, 0.0168, -0.0158], 0.0015),
            ([swing * 0.7, 0.0222, -0.0166], 0.0014),
        ],
        5,
        coat,
    );
    tube(
        b,
        &[
            ([swing * 0.7, 0.0222, -0.0166], 0.0014),
            ([swing, 0.0258, -0.0148], 0.0006),
        ],
        5,
        dark,
    );
}
