//! What those who live off the land and those who hold a post carry (`callings`): the shepherd's
//! crook, the guard's lantern, the judge's gavel… Drawn like `tools`, in the frame of a hand.
use super::shapes::ball;
use super::tools::U;
use super::{Builder, Frame, Model};

pub const MODELS: &[Model] = &[
    Model {
        id: "gear_crook",
        nombre: "Cayado",
        build: |b| crook(b, &Frame::ground(U)),
    },
    Model {
        id: "gear_lantern",
        nombre: "Farol de ronda",
        build: |b| lantern(b, &Frame::ground(U)),
    },
    Model {
        id: "gear_scroll",
        nombre: "Pliego",
        build: |b| scroll(b, &Frame::ground(U)),
    },
    Model {
        id: "gear_gavel",
        nombre: "Mazo de juez",
        build: |b| gavel(b, &Frame::ground(U)),
    },
    Model {
        id: "gear_purse",
        nombre: "Bolsa del fisco",
        build: |b| purse(b, &Frame::ground(U)),
    },
    Model {
        id: "gear_spyglass",
        nombre: "Catalejo",
        build: |b| spyglass(b, &Frame::ground(U)),
    },
    Model {
        id: "gear_musket",
        nombre: "Mosquete",
        build: |b| super::tools::musket(b, &Frame::ground(U)),
    },
    Model {
        id: "gear_rifle",
        nombre: "Fusil",
        build: |b| super::tools::rifle(b, &Frame::ground(U)),
    },
    Model {
        id: "gear_prod",
        nombre: "Vara aturdidora",
        build: |b| super::tools::prod(b, &Frame::ground(U)),
    },
    Model {
        id: "gear_baton",
        nombre: "Porra",
        build: |b| baton(b, &Frame::ground(U)),
    },
    Model {
        id: "gear_sword",
        nombre: "Espada",
        build: |b| sword(b, &Frame::ground(U)),
    },
    Model {
        id: "gear_megaphone",
        nombre: "Altavoz de mano",
        build: |b| megaphone(b, &Frame::ground(U)),
    },
    Model {
        id: "gear_chainsaw",
        nombre: "Motosierra",
        build: |b| chainsaw(b, &Frame::ground(U)),
    },
    Model {
        id: "gear_drill",
        nombre: "Barrena",
        build: |b| drill(b, &Frame::ground(U)),
    },
    Model {
        id: "gear_rope",
        nombre: "Rollo de cabo",
        build: |b| rope(b, &Frame::ground(U)),
    },
    Model {
        id: "gear_tally",
        nombre: "Palo de muescas",
        build: |b| tally(b, &Frame::ground(U)),
    },
];

/// A long stick bent over at the top, to catch a sheep by the leg.
pub(super) fn crook(b: &mut Builder, f: &Frame) {
    let (wood, dark, horn) = (b.color("wood_light"), b.color("wood_mid"), b.color("bone"));
    let k = f.scale;
    b.beam(f.p(0.0, 0.0, 0.0), f.p(0.0, 13.4, 0.0), 0.75 * k, wood);
    b.beam(f.p(0.0, 5.0, 0.0), f.p(0.0, 6.8, 0.0), 0.95 * k, dark);
    let bend = [
        (0.0, 13.3),
        (0.35, 14.7),
        (1.4, 15.4),
        (2.5, 14.9),
        (2.8, 13.8),
        (2.3, 12.9),
    ];
    for pair in bend.windows(2) {
        let [a, z] = [pair[0], pair[1]].map(|(x, y)| f.p(x, y, 0.0));
        b.beam(a, z, 0.8 * k, wood);
    }
    b.beam(f.p(2.4, 13.0, 0.0), f.p(1.9, 12.6, 0.0), 0.95 * k, horn);
}

/// Four posts of iron round a flame, hung from a ring.
pub(super) fn lantern(b: &mut Builder, f: &Frame) {
    let (iron, light, hot) = (
        b.color("warm_charcoal"),
        b.color("pale_gold"),
        b.color("lava_hot"),
    );
    let k = f.scale;
    b.prism(f.p(0.0, 0.0, 0.0), 1.5 * k, 0.4 * k, 6, iron, iron, 0.0);
    b.prism(f.p(0.0, 0.4, 0.0), 1.0 * k, 2.2 * k, 6, light, light, 0.0);
    b.cone(f.p(0.0, 0.7, 0.0), 1.12 * k, 1.5 * k, 5, hot, 0.4);
    for n in 0..4 {
        let (s, c) = (n as f32 * std::f32::consts::FRAC_PI_2 + 0.5).sin_cos();
        let post = |y: f32| f.p(1.25 * c, y, 1.25 * s);
        b.beam(post(0.3), post(2.7), 0.25 * k, iron);
    }
    b.cone(f.p(0.0, 2.6, 0.0), 1.7 * k, 1.3 * k, 6, iron, 0.0);
    b.beam(f.p(0.0, 3.7, 0.0), f.p(0.0, 4.9, 0.0), 0.3 * k, iron);
    b.beam(f.p(-0.7, 4.9, 0.0), f.p(0.7, 4.9, 0.0), 0.35 * k, iron);
}

/// An order written on parchment, half unrolled, with its seal of wax.
pub(super) fn scroll(b: &mut Builder, f: &Frame) {
    let (sheet, shade, ink, wax) = (
        b.color("bone"),
        b.color("cloth_undyed_dark"),
        b.color("warm_charcoal"),
        b.color("cloth_madder"),
    );
    let k = f.scale;
    super::extrude(
        b,
        f,
        &[(-1.5, 0.2), (1.5, 0.2), (1.5, 3.6), (-1.5, 3.6)],
        -0.1,
        0.1,
        sheet,
    );
    for y in [0.2, 3.6] {
        b.beam(f.p(-1.9, y, 0.0), f.p(1.9, y, 0.0), 0.65 * k, shade);
        b.beam(f.p(-2.1, y, 0.0), f.p(-1.7, y, 0.0), 0.8 * k, wax);
        b.beam(f.p(1.7, y, 0.0), f.p(2.1, y, 0.0), 0.8 * k, wax);
    }
    for (n, y) in [1.3, 1.9, 2.5, 3.0].into_iter().enumerate() {
        let end = if n % 2 == 0 { 1.0 } else { 0.6 };
        b.beam(f.p(-1.1, y, 0.14), f.p(end, y, 0.14), 0.16 * k, ink);
    }
    b.beam(f.p(0.7, 0.75, 0.16), f.p(1.2, 0.75, 0.16), 0.5 * k, wax);
}

pub(super) fn gavel(b: &mut Builder, f: &Frame) {
    let (wood, dark, brass) = (b.color("wood_mid"), b.color("wood_dark"), b.color("brass"));
    let k = f.scale;
    b.beam(f.p(0.0, 0.0, 0.0), f.p(0.0, 4.6, 0.0), 0.6 * k, wood);
    b.beam(f.p(0.0, 0.0, 0.0), f.p(0.0, 0.5, 0.0), 0.9 * k, dark);
    b.beam(f.p(0.0, 5.0, -1.6), f.p(0.0, 5.0, 1.6), 1.5 * k, wood);
    for z in [-1.7, 1.3] {
        b.beam(f.p(0.0, 5.0, z), f.p(0.0, 5.0, z + 0.4), 1.8 * k, dark);
    }
    b.beam(f.p(0.0, 5.0, -0.2), f.p(0.0, 5.0, 0.2), 1.65 * k, brass);
}

/// A leather pouch, heavy at the bottom, with coin showing at its mouth.
pub(super) fn purse(b: &mut Builder, f: &Frame) {
    let (leather, dark, gold) = (
        b.color("wood_mid"),
        b.color("wood_dark"),
        b.color("pale_gold"),
    );
    let k = f.scale;
    let round = [1.7 * k, 1.5 * k, 1.4 * k];
    ball(b, f.p(0.0, 1.5, 0.0), round, 0.0, [dark, leather, leather]);
    b.prism(f.p(0.0, 2.7, 0.0), 0.8 * k, 0.5 * k, 6, dark, gold, 0.0);
    b.prism(f.p(0.0, 3.1, 0.0), 1.1 * k, 0.4 * k, 6, leather, gold, 0.3);
    for x in [-0.7, 0.7] {
        b.beam(f.p(x, 3.3, 0.0), f.p(0.0, 5.0, 0.0), 0.2 * k, dark);
    }
    b.beam(f.p(-0.5, 1.6, 1.45), f.p(0.5, 1.6, 1.45), 0.75 * k, gold);
}

/// Three tubes of brass, pulled out, pointing ahead and a little up.
pub(super) fn spyglass(b: &mut Builder, f: &Frame) {
    let (leather, brass, glass) = (
        b.color("wood_dark"),
        b.color("brass"),
        b.color("water_foam"),
    );
    let k = f.scale;
    for (from, to, wide, color) in [
        (-1.4, 0.4, 0.9, brass),
        (0.4, 2.6, 1.2, leather),
        (2.6, 4.6, 1.5, brass),
        (4.6, 4.8, 1.25, glass),
    ] {
        let up = |z: f32| f.p(0.0, 2.0 + 0.4 * z, z);
        b.beam(up(from), up(to), wide * k, color);
    }
}

pub(super) fn baton(b: &mut Builder, f: &Frame) {
    let (black, grip, brass) = (
        b.color("soft_black"),
        b.color("wood_dark"),
        b.color("brass"),
    );
    let k = f.scale;
    b.beam(f.p(0.0, 0.0, 0.0), f.p(0.0, 1.9, 0.0), 0.8 * k, grip);
    b.beam(f.p(0.0, 1.9, 0.0), f.p(0.0, 2.2, 0.0), 1.15 * k, brass);
    b.beam(f.p(0.0, 2.2, 0.0), f.p(0.0, 7.0, 0.0), 0.85 * k, black);
    b.beam(f.p(0.0, 6.8, 0.0), f.p(0.0, 7.2, 0.0), 1.0 * k, black);
}

pub(super) fn sword(b: &mut Builder, f: &Frame) {
    let (grip, brass, steel, edge) = (
        b.color("wood_dark"),
        b.color("brass"),
        b.color("rock_light"),
        b.color("bone"),
    );
    let k = f.scale;
    b.beam(f.p(0.0, 0.0, 0.0), f.p(0.0, 0.5, 0.0), 1.0 * k, brass);
    b.beam(f.p(0.0, 0.5, 0.0), f.p(0.0, 2.2, 0.0), 0.65 * k, grip);
    b.beam(f.p(-1.7, 2.4, 0.0), f.p(1.7, 2.4, 0.0), 0.6 * k, brass);
    super::extrude(
        b,
        f,
        &[
            (-0.6, 2.6),
            (0.6, 2.6),
            (0.5, 10.6),
            (0.0, 12.0),
            (-0.5, 10.6),
        ],
        -0.2,
        0.2,
        steel,
    );
    b.beam(f.p(0.0, 2.8, 0.0), f.p(0.0, 10.2, 0.0), 0.5 * k, edge);
}

pub(super) fn megaphone(b: &mut Builder, f: &Frame) {
    let (white, red, dark) = (
        b.color("bone"),
        b.color("cloth_madder"),
        b.color("soft_black"),
    );
    let k = f.scale;
    b.beam(f.p(0.0, 0.4, 0.4), f.p(0.0, 2.2, 0.4), 0.6 * k, dark);
    for (from, to, wide, color) in [
        (-1.2, -0.7, 1.3, dark),
        (-0.7, 0.7, 1.0, white),
        (0.7, 1.8, 1.5, white),
        (1.8, 2.8, 2.1, white),
        (2.8, 3.4, 2.8, red),
    ] {
        b.beam(f.p(0.0, 2.8, from), f.p(0.0, 2.8, to), wide * k, color);
    }
}

pub(super) fn chainsaw(b: &mut Builder, f: &Frame) {
    let (body, dark, steel, chain) = (
        b.color("cloth_madder"),
        b.color("soft_black"),
        b.color("rock_light"),
        b.color("rock_dark"),
    );
    let k = f.scale;
    b.beam(f.p(0.0, 1.2, -1.4), f.p(0.0, 1.2, 1.3), 2.0 * k, body);
    b.beam(f.p(0.0, 0.5, -1.0), f.p(0.0, 0.5, 1.0), 1.3 * k, dark);
    // The bow of the handle over the motor, and the grip behind.
    b.beam(f.p(0.0, 2.1, 0.8), f.p(0.0, 3.0, 0.4), 0.4 * k, dark);
    b.beam(f.p(0.0, 3.0, 0.5), f.p(0.0, 3.0, -1.2), 0.5 * k, dark);
    b.beam(f.p(0.0, 3.0, -1.1), f.p(0.0, 1.9, -1.5), 0.4 * k, dark);
    b.beam(f.p(0.0, 1.2, 1.3), f.p(0.0, 1.2, 6.6), 0.8 * k, steel);
    for y in [0.75, 1.65] {
        b.beam(f.p(0.0, y, 1.3), f.p(0.0, y, 6.5), 0.3 * k, chain);
        for n in 0..5 {
            let z = 1.9 + n as f32;
            b.beam(f.p(0.0, y, z), f.p(0.0, y, z + 0.35), 0.5 * k, steel);
        }
    }
    b.beam(f.p(0.0, 0.8, 6.7), f.p(0.0, 1.6, 6.7), 0.5 * k, chain);
}

/// A rock drill, leaned on by its two handles.
pub(super) fn drill(b: &mut Builder, f: &Frame) {
    let (body, dark, steel) = (
        b.color("pale_gold"),
        b.color("soft_black"),
        b.color("rock_light"),
    );
    let k = f.scale;
    b.cone(f.p(0.0, 0.9, 0.0), 0.5 * k, 0.4 * k, 4, steel, 0.0);
    b.beam(f.p(0.0, 0.0, 0.0), f.p(0.0, 3.6, 0.0), 0.55 * k, steel);
    b.beam(f.p(0.0, 3.4, 0.0), f.p(0.0, 4.4, 0.0), 1.3 * k, dark);
    b.beam(f.p(0.0, 4.4, 0.0), f.p(0.0, 7.6, 0.0), 1.9 * k, body);
    b.beam(f.p(0.0, 5.6, 0.0), f.p(0.0, 6.1, 0.0), 2.05 * k, dark);
    b.beam(f.p(-2.2, 7.9, 0.0), f.p(2.2, 7.9, 0.0), 0.7 * k, dark);
}

pub(super) fn rope(b: &mut Builder, f: &Frame) {
    let (hemp, shade) = (b.color("thatch_mid"), b.color("thatch_dark"));
    let k = f.scale;
    for (n, z) in [-0.5, 0.0, 0.5].into_iter().enumerate() {
        let color = if n == 1 { hemp } else { shade };
        let at = |n: usize| {
            let (s, c) = (n as f32 * std::f32::consts::TAU / 8.0).sin_cos();
            f.p(1.7 * c, 2.2 + 1.9 * s, z)
        };
        for n in 0..8 {
            b.beam(at(n), at(n + 1), 0.55 * k, color);
        }
    }
    b.beam(f.p(-0.2, 3.3, 0.0), f.p(-0.2, 4.6, 0.0), 1.1 * k, shade);
}

/// Debts and shares before anyone wrote: a stick with a notch for each.
pub(super) fn tally(b: &mut Builder, f: &Frame) {
    let (wood, cut, cord) = (
        b.color("wood_light"),
        b.color("wood_dark"),
        b.color("cloth_madder"),
    );
    let k = f.scale;
    b.beam(f.p(0.0, 0.0, 0.0), f.p(0.0, 7.2, 0.0), 1.0 * k, wood);
    for n in 0..6 {
        let y = 2.6 + 0.7 * n as f32;
        b.beam(f.p(0.1, y, 0.45), f.p(0.6, y, 0.45), 0.3 * k, cut);
    }
    b.beam(f.p(0.0, 1.9, 0.0), f.p(0.0, 2.2, 0.0), 1.2 * k, cord);
}
