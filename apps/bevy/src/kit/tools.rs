//! Tools of the trades (DESIGN §7 and the six professions of the art pipeline): each is written
//! once, upright with its handle along +y, in "figure units" (a person is 16 units tall), and a
//! `Frame` stands it on the ground for the catalog or puts it in a figure's hand.
use super::shapes::ball;
use super::{extrude, Builder, Frame, Model};

/// One figure unit in world units: a person (16 units) is 0.075 tall, as in `people::HEIGHT`.
pub(crate) const U: f32 = 0.075 / 16.0;

pub const MODELS: &[Model] = &[
    Model {
        id: "tool_axe",
        nombre: "Hacha",
        build: |b| axe(b, &Frame::ground(U)),
    },
    Model {
        id: "tool_hoe",
        nombre: "Azada",
        build: |b| hoe(b, &Frame::ground(U)),
    },
    Model {
        id: "tool_sickle",
        nombre: "Hoz",
        build: |b| sickle(b, &Frame::ground(U)),
    },
    Model {
        id: "tool_scythe",
        nombre: "Guadaña",
        build: |b| scythe(b, &Frame::ground(U)),
    },
    Model {
        id: "tool_hammer",
        nombre: "Martillo",
        build: |b| hammer(b, &Frame::ground(U)),
    },
    Model {
        id: "tool_pick",
        nombre: "Pico",
        build: |b| pick(b, &Frame::ground(U)),
    },
    Model {
        id: "tool_shovel",
        nombre: "Pala",
        build: |b| shovel(b, &Frame::ground(U)),
    },
    Model {
        id: "tool_pitchfork",
        nombre: "Horca",
        build: |b| pitchfork(b, &Frame::ground(U)),
    },
    Model {
        id: "tool_rod",
        nombre: "Caña de pescar",
        build: |b| rod(b, &Frame::ground(U)),
    },
    Model {
        id: "tool_bucket",
        nombre: "Cubo",
        build: |b| bucket(b, &Frame::ground(U)),
    },
    Model {
        id: "tool_mortar",
        nombre: "Mortero",
        build: |b| mortar(b, &Frame::ground(U)),
    },
    Model {
        id: "tool_scale",
        nombre: "Balanza",
        build: |b| scale(b, &Frame::ground(U)),
    },
    Model {
        id: "tool_staff",
        nombre: "Báculo",
        build: |b| staff(b, &Frame::ground(U)),
    },
    Model {
        id: "tool_spear",
        nombre: "Lanza",
        build: |b| spear(b, &Frame::ground(U)),
    },
    Model {
        id: "tool_torch",
        nombre: "Antorcha",
        build: |b| torch(b, &Frame::ground(U)),
    },
    Model {
        id: "tool_banner",
        nombre: "Estandarte",
        build: |b| banner(b, &Frame::ground(U)),
    },
    Model {
        id: "tool_bundle",
        nombre: "Hatillo",
        build: |b| bundle(b, &Frame::ground(U)),
    },
    Model {
        id: "tool_ledger",
        nombre: "Libro de cuentas",
        build: |b| ledger(b, &Frame::ground(U)),
    },
    Model {
        id: "tool_briefcase",
        nombre: "Maletín",
        build: |b| briefcase(b, &Frame::ground(U)),
    },
    Model {
        id: "tool_tablet",
        nombre: "Tableta",
        build: |b| tablet(b, &Frame::ground(U)),
    },
    Model {
        id: "tool_wrench",
        nombre: "Llave inglesa",
        build: |b| wrench(b, &Frame::ground(U)),
    },
    Model {
        id: "tool_bag",
        nombre: "Maletín de médico",
        build: |b| bag(b, &Frame::ground(U)),
    },
];

/// A wooden handle: the shaft, a darker grip wound round the lower hand's place and a knob at
/// the foot, so a tool is more than a stick with a head.
fn handle(b: &mut Builder, f: &Frame, from: f32, to: f32, wood: &str) {
    let color = b.color(wood);
    let grip = b.shade(color);
    b.beam(
        f.p(0.0, from, 0.0),
        f.p(0.0, to, 0.0),
        0.75 * f.scale,
        color,
    );
    let length = to - from;
    if length > 6.0 {
        let low = from + length * 0.16;
        b.beam(
            f.p(0.0, low, 0.0),
            f.p(0.0, low + length * 0.14, 0.0),
            0.95 * f.scale,
            grip,
        );
    }
    b.beam(
        f.p(0.0, from, 0.0),
        f.p(0.0, from + 0.45, 0.0),
        1.05 * f.scale,
        grip,
    );
}

/// The collar that holds a head on its handle.
fn collar(b: &mut Builder, f: &Frame, y: f32) {
    let iron = b.color("rock_dark");
    b.beam(
        f.p(0.0, y - 0.35, 0.0),
        f.p(0.0, y + 0.35, 0.0),
        1.15 * f.scale,
        iron,
    );
}

pub(crate) fn axe(b: &mut Builder, f: &Frame) {
    handle(b, f, 0.0, 11.0, "wood_mid");
    // The poll behind the handle and the collar that grips the head.
    let iron = b.color("rock_mid");
    extrude(
        b,
        f,
        &[(-1.1, 8.6), (0.3, 8.3), (0.3, 9.9), (-1.1, 9.6)],
        -0.45,
        0.45,
        iron,
    );
    collar(b, f, 9.1);
    let steel = b.color("rock_light");
    let edge = b.color("bone");
    extrude(
        b,
        f,
        &[(0.3, 8.3), (2.6, 7.7), (2.6, 10.5), (0.3, 9.9)],
        -0.4,
        0.4,
        steel,
    );
    extrude(
        b,
        f,
        &[(2.6, 7.7), (3.5, 7.3), (3.5, 10.9), (2.6, 10.5)],
        -0.25,
        0.25,
        edge,
    );
}

pub(crate) fn hoe(b: &mut Builder, f: &Frame) {
    handle(b, f, 0.0, 13.0, "wood_light");
    collar(b, f, 12.5);
    let iron = b.color("rock_mid");
    b.beam(
        f.p(0.0, 12.5, 0.0),
        f.p(0.0, 12.5, 2.4),
        0.6 * f.scale,
        iron,
    );
    let blade = b.color("rock_light");
    extrude(
        b,
        f,
        &[(-1.5, 10.2), (1.5, 10.2), (1.5, 12.8), (-1.5, 12.8)],
        2.2,
        2.6,
        blade,
    );
}

pub(crate) fn sickle(b: &mut Builder, f: &Frame) {
    handle(b, f, 0.0, 4.0, "wood_dark");
    let steel = b.color("rock_light");
    // The blade is an arc of short beams that opens to the right.
    let arc = |k: f32| -> (f32, f32) {
        let a = -1.2 + k * 0.55;
        (2.6 + 2.6 * -a.cos(), 6.4 + 2.6 * a.sin())
    };
    for k in 0..6 {
        let (ax, ay) = arc(k as f32);
        let (bx, by) = arc(k as f32 + 1.0);
        b.beam(f.p(ax, ay, 0.0), f.p(bx, by, 0.0), 0.55 * f.scale, steel);
    }
}

pub(crate) fn scythe(b: &mut Builder, f: &Frame) {
    handle(b, f, 0.0, 15.0, "wood_mid");
    collar(b, f, 14.6);
    let wood = b.color("wood_dark");
    b.beam(f.p(0.0, 6.0, 0.0), f.p(0.0, 6.0, 1.6), 0.6 * f.scale, wood);
    b.beam(
        f.p(0.0, 10.0, 0.0),
        f.p(0.0, 10.0, 1.6),
        0.6 * f.scale,
        wood,
    );
    let steel = b.color("rock_light");
    extrude(
        b,
        f,
        &[(0.0, 15.2), (7.5, 13.2), (0.0, 13.9)],
        -0.2,
        0.2,
        steel,
    );
}

pub(crate) fn hammer(b: &mut Builder, f: &Frame) {
    handle(b, f, 0.0, 9.0, "wood_mid");
    collar(b, f, 9.2);
    let iron = b.color("rock_dark");
    b.beam(f.p(-2.2, 9.2, 0.0), f.p(2.2, 9.2, 0.0), 2.0 * f.scale, iron);
    // The two striking faces, worn bright.
    let face = b.color("rock_light");
    for side in [-1.0, 1.0] {
        b.beam(
            f.p(side * 2.2, 9.2, 0.0),
            f.p(side * 2.5, 9.2, 0.0),
            1.7 * f.scale,
            face,
        );
    }
    // The wedge that holds the head on, and a band cut round each end of it by the smith.
    let (wedge, band) = (b.color("wood_light"), b.color("rock_mid"));
    b.beam(
        f.p(-0.45, 10.25, 0.0),
        f.p(0.45, 10.25, 0.0),
        0.55 * f.scale,
        wedge,
    );
    for side in [-1.0, 1.0] {
        b.beam(
            f.p(side * 1.3, 9.2, 0.0),
            f.p(side * 1.5, 9.2, 0.0),
            2.12 * f.scale,
            band,
        );
    }
}

pub(crate) fn pick(b: &mut Builder, f: &Frame) {
    handle(b, f, 0.0, 12.0, "wood_mid");
    collar(b, f, 12.1);
    let iron = b.color("rock_mid");
    for side in [-1.0, 1.0] {
        b.beam(
            f.p(0.0, 12.2, 0.0),
            f.p(side * 2.4, 12.0, 0.0),
            0.9 * f.scale,
            iron,
        );
        b.beam(
            f.p(side * 2.4, 12.0, 0.0),
            f.p(side * 4.4, 10.8, 0.0),
            0.6 * f.scale,
            iron,
        );
    }
}

pub(crate) fn shovel(b: &mut Builder, f: &Frame) {
    handle(b, f, 4.0, 14.0, "wood_light");
    let wood = b.color("wood_dark");
    b.beam(
        f.p(-1.1, 14.0, 0.0),
        f.p(1.1, 14.0, 0.0),
        0.7 * f.scale,
        wood,
    );
    let steel = b.color("rock_light");
    extrude(
        b,
        f,
        &[(-1.7, 4.6), (-1.4, 0.8), (0.0, 0.0), (1.4, 0.8), (1.7, 4.6)],
        -0.2,
        0.2,
        steel,
    );
    // The socket that holds the shaft and the rib it leaves down the blade.
    let iron = b.color("rock_mid");
    b.beam(f.p(0.0, 3.4, 0.0), f.p(0.0, 5.2, 0.0), 1.05 * f.scale, iron);
    b.beam(
        f.p(0.0, 1.2, 0.22),
        f.p(0.0, 3.6, 0.22),
        0.4 * f.scale,
        iron,
    );
}

pub(crate) fn pitchfork(b: &mut Builder, f: &Frame) {
    handle(b, f, 0.0, 10.5, "wood_light");
    collar(b, f, 10.5);
    let iron = b.color("rock_mid");
    b.beam(
        f.p(-1.9, 10.5, 0.0),
        f.p(1.9, 10.5, 0.0),
        0.5 * f.scale,
        iron,
    );
    for x in [-1.9, 0.0, 1.9] {
        b.beam(f.p(x, 10.5, 0.0), f.p(x, 14.5, 0.0), 0.4 * f.scale, iron);
    }
}

pub(crate) fn rod(b: &mut Builder, f: &Frame) {
    // The cane leans to the side, so its long line reads from the front and from above.
    let cane = b.color("wood_light");
    b.beam(f.p(0.0, 0.0, 0.0), f.p(4.2, 15.0, 0.0), 0.5 * f.scale, cane);
    let grip = b.color("wood_dark");
    b.beam(f.p(0.0, 0.0, 0.0), f.p(0.75, 2.7, 0.0), 0.9 * f.scale, grip);
    let line = b.color("bone");
    // The line hangs from the tip, however the cane is held.
    let tip = f.p(4.2, 15.0, 0.0);
    let below = |down: f32| [tip[0] + 0.4 * f.scale, tip[1] - down * f.scale, tip[2]];
    b.beam(tip, below(7.6), 0.22 * f.scale, line);
    let float = b.color("berry");
    b.beam(below(7.6), below(8.8), 0.9 * f.scale, float);
}

pub(crate) fn bucket(b: &mut Builder, f: &Frame) {
    let (staves, hoop, water) = (
        b.color("wood_mid"),
        b.color("rock_dark"),
        b.color("water_shallow"),
    );
    let k = f.scale;
    b.prism(f.p(0.0, 0.0, 0.0), 2.5 * k, 3.8 * k, 8, staves, water, 0.0);
    b.prism(f.p(0.0, 2.6, 0.0), 2.62 * k, 0.5 * k, 8, hoop, hoop, 0.0);
    let rope = b.color("thatch_dark");
    let points = [(-2.5, 3.8), (-1.5, 5.8), (1.5, 5.8), (2.5, 3.8)];
    for pair in points.windows(2) {
        b.beam(
            f.p(pair[0].0, pair[0].1, 0.0),
            f.p(pair[1].0, pair[1].1, 0.0),
            0.35 * k,
            rope,
        );
    }
    // A second hoop near the foot, a wooden grip on the rope, and light on the water.
    b.prism(f.p(0.0, 0.5, 0.0), 2.58 * k, 0.45 * k, 8, hoop, hoop, 0.0);
    let (grip, shine) = (b.color("wood_light"), b.color("water_foam"));
    b.beam(f.p(-0.9, 5.8, 0.0), f.p(0.9, 5.8, 0.0), 0.65 * k, grip);
    b.prism(f.p(0.5, 3.8, -0.4), 0.8 * k, 0.04 * k, 6, shine, shine, 0.3);
}

pub(crate) fn mortar(b: &mut Builder, f: &Frame) {
    let (stone, hollow, herb) = (
        b.color("rock_light"),
        b.color("rock_dark"),
        b.color("leaf_mid"),
    );
    let k = f.scale;
    b.prism(f.p(0.0, 0.0, 0.0), 1.6 * k, 0.6 * k, 8, stone, stone, 0.0);
    b.prism(f.p(0.0, 0.6, 0.0), 2.4 * k, 2.2 * k, 8, stone, hollow, 0.0);
    b.prism(f.p(0.0, 2.8, 0.0), 1.5 * k, 0.12 * k, 8, herb, herb, 0.3);
    let pestle = b.color("bone");
    b.beam(f.p(0.4, 2.6, 0.0), f.p(2.6, 6.0, 0.8), 0.9 * k, pestle);
    // A band turned round the bowl, sprigs of the herb waiting on its rim, and the end of the
    // pestle worn pale by the hand.
    let (band, worn) = (b.color("rock_mid"), b.color("rock_light"));
    b.prism(f.p(0.0, 1.5, 0.0), 2.46 * k, 0.3 * k, 8, band, band, 0.0);
    for (x, z) in [(-1.9, 0.6), (-1.5, -1.3)] {
        b.cone(f.p(x, 2.8, z), 0.45 * k, 0.9 * k, 4, herb, x);
    }
    b.beam(f.p(2.25, 5.45, 0.67), f.p(2.6, 6.0, 0.8), 1.05 * k, worn);
}

pub(crate) fn scale(b: &mut Builder, f: &Frame) {
    let (brass, gold, cord) = (
        b.color("brass"),
        b.color("pale_gold"),
        b.color("thatch_dark"),
    );
    let k = f.scale;
    b.prism(f.p(0.0, 0.0, 0.0), 1.8 * k, 0.6 * k, 6, brass, brass, 0.0);
    b.beam(f.p(0.0, 0.6, 0.0), f.p(0.0, 8.6, 0.0), 0.6 * k, brass);
    b.beam(f.p(-4.2, 8.2, 0.0), f.p(4.2, 8.2, 0.0), 0.5 * k, brass);
    for side in [-1.0, 1.0] {
        let x = side * 4.2;
        b.beam(f.p(x, 8.2, 0.0), f.p(x - 1.0, 4.4, 0.0), 0.16 * k, cord);
        b.beam(f.p(x, 8.2, 0.0), f.p(x + 1.0, 4.4, 0.0), 0.16 * k, cord);
        b.prism(f.p(x, 4.0, 0.0), 1.6 * k, 0.4 * k, 6, gold, gold, 0.0);
    }
}

pub(crate) fn staff(b: &mut Builder, f: &Frame) {
    handle(b, f, 0.0, 16.0, "wood_dark");
    let (brass, gold) = (b.color("brass"), b.color("pale_gold"));
    let k = f.scale;
    b.prism(f.p(0.0, 15.6, 0.0), 0.9 * k, 0.6 * k, 6, brass, brass, 0.0);
    b.cone(f.p(0.0, 16.2, 0.0), 1.1 * k, 1.8 * k, 4, gold, 0.0);
    // Two bands of brass where the hands have polished the wood.
    for y in [6.0, 10.5] {
        b.beam(f.p(0.0, y, 0.0), f.p(0.0, y + 0.5, 0.0), 1.0 * k, brass);
    }
}

/// A walking stick, cut to the hand of whoever leans on it, with a crook worn smooth.
pub(crate) fn cane(b: &mut Builder, f: &Frame) {
    handle(b, f, 0.0, 6.4, "wood_mid");
    let wood = b.color("wood_dark");
    let k = f.scale;
    b.beam(f.p(0.0, 6.5, -0.2), f.p(0.0, 6.5, 1.5), 0.9 * k, wood);
}

pub(crate) fn spear(b: &mut Builder, f: &Frame) {
    handle(b, f, 0.0, 15.0, "wood_mid");
    collar(b, f, 15.0);
    let steel = b.color("rock_light");
    extrude(
        b,
        f,
        &[(-0.9, 15.0), (0.9, 15.0), (0.0, 18.0)],
        -0.25,
        0.25,
        steel,
    );
}

pub(crate) fn torch(b: &mut Builder, f: &Frame) {
    handle(b, f, 0.0, 8.0, "wood_dark");
    let (pitch, fire, glow) = (
        b.color("soft_black"),
        b.color("lava_hot"),
        b.color("pale_gold"),
    );
    let k = f.scale;
    b.prism(f.p(0.0, 7.6, 0.0), 0.9 * k, 1.2 * k, 6, pitch, pitch, 0.0);
    // The flame leaps and leans, and its heart changes side.
    let leap = 1.0 + 0.3 * b.wave(0.0);
    let side = if b.wave(0.25) < 0.0 { -0.5 } else { 0.5 };
    let lean = 0.2 * b.wave(0.4);
    b.cone(f.p(lean, 8.8, 0.0), 1.2 * k, 2.6 * k * leap, 4, fire, 0.4);
    b.cone(
        f.p(side, 8.8, 0.4),
        0.6 * k,
        1.5 * k * (2.0 - leap),
        4,
        glow,
        0.0,
    );
    // Cord binds the pitch-soaked rag above and below.
    let cord = b.color("thatch_dark");
    b.prism(f.p(0.0, 7.5, 0.0), 1.0 * k, 0.25 * k, 6, cord, cord, 0.0);
    b.prism(f.p(0.0, 8.5, 0.0), 1.0 * k, 0.2 * k, 6, cord, cord, 0.0);
}

/// The flag of a town at war or of a rebellion: a pole and a cloth that hangs to the right.
pub(crate) fn banner(b: &mut Builder, f: &Frame) {
    handle(b, f, 0.0, 17.0, "wood_dark");
    let (cloth, trim) = (b.color("cloth_madder"), b.color("pale_gold"));
    // The free edge of the cloth lifts and falls in the wind.
    let fly = 0.9 * b.wave(0.0);
    extrude(
        b,
        f,
        &[
            (0.4, 10.5),
            (5.6, 11.5 + fly),
            (5.6, 16.5 + fly * 0.4),
            (0.4, 16.5),
        ],
        -0.15,
        0.15,
        cloth,
    );
    extrude(
        b,
        f,
        &[(0.4, 16.5), (5.6, 16.5), (5.6, 17.1), (0.4, 17.1)],
        -0.2,
        0.2,
        trim,
    );
    // The town's device sewn on both faces, a gilt finial and two tassels that swing.
    for (z0, z1) in [(-0.24, -0.16), (0.16, 0.24)] {
        extrude(
            b,
            f,
            &[
                (2.1, 13.4 + fly * 0.35),
                (3.0, 12.5 + fly * 0.5),
                (3.9, 13.6 + fly * 0.6),
                (3.0, 14.6 + fly * 0.45),
            ],
            z0,
            z1,
            trim,
        );
    }
    let k = f.scale;
    b.cone(f.p(0.0, 17.1, 0.0), 0.7 * k, 1.3 * k, 4, trim, 0.4);
    let swing = 0.4 * b.wave(0.3);
    for x in [1.2, 4.8] {
        b.beam(f.p(x, 16.5, 0.0), f.p(x + swing, 15.3, 0.0), 0.3 * k, trim);
    }
}

/// The long arm of the levies once there is powder: a stock, a lock and a barrel that spits when
/// it is fired (`shot`). `modern` ones are short and black, without a bayonet.
fn gun(b: &mut Builder, f: &Frame, modern: bool, shot: bool) {
    let k = f.scale;
    let (stock, steel, dark) = (
        b.color(if modern { "warm_charcoal" } else { "wood_mid" }),
        b.color(if modern { "soft_black" } else { "rock_mid" }),
        b.color("soft_black"),
    );
    let length = if modern { 10.5 } else { 14.0 };
    extrude(
        b,
        f,
        &[(-0.7, 0.6), (0.6, 0.0), (0.45, 4.6), (-0.35, 4.6)],
        -0.4,
        0.4,
        stock,
    );
    b.beam(
        f.p(0.0, 4.2, 0.0),
        f.p(0.0, length * 0.7, 0.0),
        0.75 * k,
        stock,
    );
    b.beam(
        f.p(-0.15, 4.6, 0.0),
        f.p(-0.15, length, 0.0),
        0.5 * k,
        steel,
    );
    b.beam(f.p(0.6, 4.7, 0.0), f.p(1.1, 5.4, 0.0), 0.35 * k, dark);
    if modern {
        // The magazine and the sight.
        b.beam(f.p(0.2, 6.0, 0.0), f.p(1.9, 5.5, 0.0), 0.7 * k, dark);
        b.beam(f.p(-0.8, 5.4, 0.0), f.p(-0.8, 6.6, 0.0), 0.4 * k, dark);
    } else {
        let bright = b.color("rock_light");
        let blade = [(0.1, length), (0.7, length), (0.45, length + 3.0)];
        extrude(b, f, &blade, -0.12, 0.12, bright);
    }
    if shot {
        let (fire, heart, smoke) = (
            b.color("lava_hot"),
            b.color("pale_gold"),
            b.color("rock_light"),
        );
        b.beam(
            f.p(-0.15, length, 0.0),
            f.p(-0.15, length + 3.4, 0.0),
            1.5 * k,
            fire,
        );
        b.beam(
            f.p(-0.15, length, 0.0),
            f.p(-0.15, length + 2.2, 0.0),
            0.8 * k,
            heart,
        );
        b.beam(
            f.p(0.5, length + 3.2, 0.4),
            f.p(1.0, length + 5.0, 0.8),
            1.6 * k,
            smoke,
        );
    }
}

pub(crate) fn musket(b: &mut Builder, f: &Frame) {
    gun(b, f, false, false);
}

pub(crate) fn musket_fired(b: &mut Builder, f: &Frame) {
    gun(b, f, false, true);
}

pub(crate) fn rifle(b: &mut Builder, f: &Frame) {
    gun(b, f, true, false);
}

pub(crate) fn rifle_fired(b: &mut Builder, f: &Frame) {
    gun(b, f, true, true);
}

/// The staff of the last eras: a white rod with a lit head that stuns instead of cutting.
pub(crate) fn prod(b: &mut Builder, f: &Frame) {
    let k = f.scale;
    let (white, grip, light) = (
        b.color("bone"),
        b.color("warm_charcoal"),
        b.color("water_foam"),
    );
    b.beam(f.p(0.0, 0.0, 0.0), f.p(0.0, 12.0, 0.0), 0.65 * k, white);
    b.beam(f.p(0.0, 4.4, 0.0), f.p(0.0, 7.0, 0.0), 0.9 * k, grip);
    let glow = 1.0 + 0.25 * b.wave(0.0);
    b.beam(
        f.p(0.0, 12.0, 0.0),
        f.p(0.0, 14.6, 0.0),
        1.1 * k * glow,
        light,
    );
}

/// All a household carries when it flees: a sack tied to a stick.
pub(crate) fn bundle(b: &mut Builder, f: &Frame) {
    handle(b, f, 0.0, 12.0, "wood_light");
    let (sack, knot, patch) = (
        b.color("cloth_undyed"),
        b.color("cloth_undyed_dark"),
        b.color("cloth_madder"),
    );
    let k = f.scale;
    // Everything a person owns, tied in a cloth: round and full, knotted over the stick, and
    // patched.
    ball(
        b,
        f.p(0.0, 10.3, -1.6),
        [2.3 * k, 1.9 * k, 2.3 * k],
        0.0,
        [knot, sack, sack],
    );
    b.cone(f.p(0.0, 11.9, -1.6), 0.9 * k, 1.0 * k, 5, knot, 0.3);
    b.beam(
        f.p(-0.8, 10.2, -3.85),
        f.p(0.6, 10.2, -3.85),
        0.9 * k,
        patch,
    );
}

/// An account book, carried by its spine: a cloth cover, a brass corner and the pages' edge.
pub(crate) fn ledger(b: &mut Builder, f: &Frame) {
    let (cover, page, brass) = (
        b.color("cloth_madder_dark"),
        b.color("bone"),
        b.color("brass"),
    );
    extrude(
        b,
        f,
        &[(-1.3, 0.0), (1.3, 0.0), (1.3, 3.2), (-1.3, 3.2)],
        -0.45,
        0.45,
        cover,
    );
    extrude(
        b,
        f,
        &[(-1.1, 0.15), (1.38, 0.15), (1.38, 3.05), (-1.1, 3.05)],
        -0.3,
        0.3,
        page,
    );
    extrude(
        b,
        f,
        &[(-1.3, 0.0), (-0.7, 0.0), (-0.7, 0.6), (-1.3, 0.6)],
        -0.5,
        0.5,
        brass,
    );
}

/// A leather case with a brass clasp, hung from its handle.
pub(crate) fn briefcase(b: &mut Builder, f: &Frame) {
    let (leather, dark, brass) = (b.color("wood_mid"), b.color("wood_dark"), b.color("brass"));
    let k = f.scale;
    extrude(
        b,
        f,
        &[(-1.9, 0.0), (1.9, 0.0), (1.9, 2.5), (-1.9, 2.5)],
        -0.55,
        0.55,
        leather,
    );
    extrude(
        b,
        f,
        &[(-1.95, 1.7), (1.95, 1.7), (1.95, 2.0), (-1.95, 2.0)],
        -0.6,
        0.6,
        dark,
    );
    extrude(
        b,
        f,
        &[(-0.3, 1.5), (0.3, 1.5), (0.3, 2.1), (-0.3, 2.1)],
        -0.66,
        0.66,
        brass,
    );
    b.beam(f.p(-0.7, 2.5, 0.0), f.p(-0.7, 3.1, 0.0), 0.3 * k, dark);
    b.beam(f.p(0.7, 2.5, 0.0), f.p(0.7, 3.1, 0.0), 0.3 * k, dark);
    b.beam(f.p(-0.7, 3.1, 0.0), f.p(0.7, 3.1, 0.0), 0.35 * k, dark);
}

/// A slate of glass that answers: a dark frame and a lit face with lines of writing on it.
pub(crate) fn tablet(b: &mut Builder, f: &Frame) {
    let (frame, screen, text) = (
        b.color("soft_black"),
        b.color("water_foam"),
        b.color("muted_blue"),
    );
    let lit = 0.15 * b.wave(0.0);
    extrude(
        b,
        f,
        &[(-1.2, 0.0), (1.2, 0.0), (1.2, 2.8), (-1.2, 2.8)],
        -0.15,
        0.15,
        frame,
    );
    extrude(
        b,
        f,
        &[(-1.0, 0.2), (1.0, 0.2), (1.0, 2.6), (-1.0, 2.6)],
        0.15,
        0.2,
        screen,
    );
    for (n, y) in [2.2, 1.7, 1.2, 0.7].into_iter().enumerate() {
        let wide = if n == 3 {
            0.3
        } else {
            0.75 + lit * (n % 2) as f32
        };
        extrude(
            b,
            f,
            &[
                (-0.8, y),
                (-0.8 + wide * 2.0, y),
                (-0.8 + wide * 2.0, y + 0.18),
                (-0.8, y + 0.18),
            ],
            0.2,
            0.23,
            text,
        );
    }
}

/// A spanner: a steel shaft with open jaws at one end and a ring at the other.
pub(crate) fn wrench(b: &mut Builder, f: &Frame) {
    let (steel, dark) = (b.color("rock_light"), b.color("rock_dark"));
    let k = f.scale;
    b.beam(f.p(0.0, 0.6, 0.0), f.p(0.0, 5.6, 0.0), 0.7 * k, steel);
    b.prism(f.p(0.0, 0.0, 0.0), 0.75 * k, 0.6 * k, 6, dark, dark, 0.0);
    extrude(
        b,
        f,
        &[(-1.1, 5.4), (-0.35, 5.4), (-0.35, 7.0), (-1.1, 6.6)],
        -0.35,
        0.35,
        steel,
    );
    extrude(
        b,
        f,
        &[(0.35, 5.4), (1.1, 5.4), (1.1, 6.6), (0.35, 7.0)],
        -0.35,
        0.35,
        steel,
    );
    extrude(
        b,
        f,
        &[(-1.1, 5.0), (1.1, 5.0), (1.1, 5.5), (-1.1, 5.5)],
        -0.4,
        0.4,
        dark,
    );
}

/// A doctor's bag: round-bellied black leather, a brass frame at its mouth and a short handle.
pub(crate) fn bag(b: &mut Builder, f: &Frame) {
    let (leather, shine, brass) = (
        b.color("soft_black"),
        b.color("warm_charcoal"),
        b.color("brass"),
    );
    let k = f.scale;
    ball(
        b,
        f.p(0.0, 1.3, 0.0),
        [2.0 * k, 1.35 * k, 1.1 * k],
        0.0,
        [leather, leather, shine],
    );
    extrude(
        b,
        f,
        &[(-1.7, 2.2), (1.7, 2.2), (1.7, 2.5), (-1.7, 2.5)],
        -0.5,
        0.5,
        brass,
    );
    b.beam(f.p(-0.6, 2.5, 0.0), f.p(-0.6, 3.2, 0.0), 0.3 * k, leather);
    b.beam(f.p(0.6, 2.5, 0.0), f.p(0.6, 3.2, 0.0), 0.3 * k, leather);
    b.beam(f.p(-0.6, 3.2, 0.0), f.p(0.6, 3.2, 0.0), 0.35 * k, leather);
}
