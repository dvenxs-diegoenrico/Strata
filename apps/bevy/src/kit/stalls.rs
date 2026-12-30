//! A market stall that belongs to somebody, one form for every era: its awning is dyed in the
//! color of its owner's house, and it shows what is left to sell. Full, half sold, bare, or
//! covered for the night. What it sells and how much is left are the caller's to say (from the
//! day's own facts); this only draws them.
use std::f32::consts::{PI, TAU};

use super::buildings::{card, cylinder, front, Drum};
use super::forms::LOOKS;
use super::shapes::{ball, leafy, tube};
use super::shops::{half_ball, loaf};
use super::{Builder, Model, Point};

type Color = [f32; 4];

/// What a stall sells.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Ware {
    Fish,
    Bread,
    Greens,
    Grain,
    Pots,
}

impl Ware {
    pub const ALL: [Ware; 5] = [
        Ware::Fish,
        Ware::Bread,
        Ware::Greens,
        Ware::Grain,
        Ware::Pots,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Ware::Fish => "fish",
            Ware::Bread => "bread",
            Ware::Greens => "greens",
            Ware::Grain => "grain",
            Ware::Pots => "pots",
        }
    }
}

/// How much of it is on the counter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Level {
    Full,
    Half,
    Bare,
    /// A cloth tied over it: shut for the night.
    Covered,
}

impl Level {
    pub const ALL: [Level; 4] = [Level::Full, Level::Half, Level::Bare, Level::Covered];

    pub fn key(self) -> &'static str {
        match self {
            Level::Full => "full",
            Level::Half => "half",
            Level::Bare => "bare",
            Level::Covered => "covered",
        }
    }

    /// How many things lie on the counter.
    fn count(self) -> usize {
        match self {
            Level::Full => SPOTS.len(),
            Level::Half => SPOTS.len() * 2 / 5,
            Level::Bare | Level::Covered => 0,
        }
    }
}

/// Where things lie on a counter, against its middle and its top, back row first, filled from
/// the middle out so that what is half sold looks picked over.
const SPOTS: [[f32; 2]; 10] = [
    [0.0, -0.012],
    [-0.026, 0.012],
    [0.026, -0.012],
    [0.0, 0.012],
    [-0.026, -0.012],
    [0.026, 0.012],
    [-0.05, 0.0],
    [0.05, 0.0],
    [-0.05, -0.018],
    [0.05, -0.018],
];

/// How high the counter of each look stands, and how far it is from the middle to the front.
pub const COUNTER: f32 = 0.046;

/// The name of the shape of a stall: everything it depends on.
pub fn name(look: u8, ware: Ware, level: Level, dye: &str) -> String {
    format!("stall/{look}/{}/{}/{dye}", ware.key(), level.key())
}

/// A fish lying along x, its tail toward -x.
pub(super) fn fish(b: &mut Builder, at: Point, long: f32) {
    let (back, belly, fin) = (
        b.color("cloth_slate_light"),
        b.color("bone"),
        b.color("cloth_slate"),
    );
    let c = [at[0], at[1] + long * 0.16, at[2]];
    ball(
        b,
        c,
        [long * 0.42, long * 0.17, long * 0.2],
        0.0,
        [belly, back, back],
    );
    let tail = at[0] - long * 0.4;
    for side in [-1.0, 1.0] {
        card(
            b,
            &[
                [tail, c[1], at[2]],
                [
                    tail - long * 0.2,
                    c[1] + long * 0.14,
                    at[2] + side * long * 0.1,
                ],
                [
                    tail - long * 0.2,
                    c[1] - long * 0.1,
                    at[2] + side * long * 0.1,
                ],
            ],
            fin,
        );
    }
    let eye = b.color("soft_black");
    front(
        b,
        [at[0] + long * 0.22, at[0] + long * 0.27],
        [c[1] + long * 0.03, c[1] + long * 0.08],
        at[2] + long * 0.19,
        eye,
    );
}

/// One thing of the ware, lying at `at`; `n` tells it from its neighbours.
fn thing(b: &mut Builder, ware: Ware, at: Point, n: usize) {
    let [x, y, z] = at;
    match ware {
        Ware::Fish => fish(b, at, 0.04),
        Ware::Bread => loaf(b, at, 0.0155),
        Ware::Greens => {
            let tone = [
                "leaf_mid",
                "leaf_light",
                "terracotta",
                "berry",
                "cloth_ochre",
            ][n % 5];
            let color = b.color(tone);
            let tones = [b.shade(color), color, b.tint(color)];
            leafy(b, [x, y + 0.011, z], [0.013, 0.011, 0.013], n as f32, tones);
        }
        Ware::Grain => {
            let (sack, grain) = (b.color("thatch_mid"), b.color("pale_gold"));
            Drum::new(at, [0.0135, 0.0108], 0.02, 8).draw(b, sack, None);
            half_ball(b, [x, y + 0.0195, z], [0.0108, 0.007], [grain; 2]);
        }
        Ware::Pots => {
            let clay = b.color(if n.is_multiple_of(3) {
                "roof_dark"
            } else {
                "terracotta"
            });
            let neck = b.color("soft_black");
            ball(
                b,
                [x, y + 0.011, z],
                [0.0125, 0.011, 0.0125],
                0.0,
                [clay; 3],
            );
            Drum::new([x, y + 0.02, z], [0.0058, 0.0076], 0.008, 8).draw(b, clay, Some(neck));
        }
    }
}

/// The wares on a counter whose top is at `y`.
fn wares(b: &mut Builder, ware: Ware, level: Level, y: f32) {
    for (n, [x, z]) in SPOTS.iter().take(level.count()).enumerate() {
        thing(b, ware, [*x, y, *z], n);
    }
}

/// The cloth tied over a counter at night: it follows what is under it and hangs over the edge.
fn cover(b: &mut Builder, y: f32, half: f32, deep: f32) {
    let (cloth, rope) = (b.color("cloth_undyed"), b.color("thatch_dark"));
    let dark = b.shade(cloth);
    let top = [y + 0.008, y + 0.022, y + 0.012, y + 0.018, y + 0.008];
    for k in 0..4 {
        let at = |i: usize| -half + 2.0 * half * i as f32 / 4.0;
        card(
            b,
            &[
                [at(k), top[k], -deep],
                [at(k + 1), top[k + 1], -deep],
                [at(k + 1), top[k + 1], deep],
                [at(k), top[k], deep],
            ],
            cloth,
        );
        card(
            b,
            &[
                [at(k), top[k], deep],
                [at(k + 1), top[k + 1], deep],
                [at(k + 1), (y - 0.022).max(0.001), deep + 0.006],
                [at(k), (y - 0.018).max(0.001), deep + 0.006],
            ],
            if k % 2 == 0 { cloth } else { dark },
        );
    }
    for x in [-half * 0.5, half * 0.5] {
        b.beam(
            [x, y + 0.02, -deep],
            [x, y + 0.02, deep + 0.004],
            0.003,
            rope,
        );
        b.beam(
            [x, y + 0.02, deep + 0.004],
            [x, (y - 0.02).max(0.002), deep + 0.008],
            0.003,
            rope,
        );
    }
}

/// An awning of stripes in the owner's dye, on four poles, its free edge stirring.
fn awning(b: &mut Builder, dye: Color, pole: Color, high: [f32; 2], half: f32) {
    let white = b.color("bone");
    for x in [-half + 0.008, half - 0.008] {
        b.beam([x, 0.0, -0.046], [x, high[0], -0.046], 0.006, pole);
        b.beam([x, 0.0, -0.028], [x, high[1], -0.028], 0.005, pole);
    }
    let gust = |b: &Builder, x: f32| 0.0035 * b.wave(x * 5.0);
    for k in 0..6 {
        let x0 = -half + 2.0 * half * k as f32 / 6.0;
        let x1 = -half + 2.0 * half * (k + 1) as f32 / 6.0;
        let color = if k % 2 == 0 { dye } else { white };
        let (g0, g1) = (gust(b, x0), gust(b, x1));
        card(
            b,
            &[
                [x0, high[0], -0.052],
                [x1, high[0], -0.052],
                [x1, high[1] + g1, -0.008],
                [x0, high[1] + g0, -0.008],
            ],
            color,
        );
        card(
            b,
            &[
                [x0, high[1] + g0, -0.008],
                [x1, high[1] + g1, -0.008],
                [(x0 + x1) / 2.0, high[1] - 0.014 + g0, -0.008 + 2.0 * g1],
            ],
            color,
        );
    }
}

/// Draws the stall of `look` (the island's era by index) with the ware and how much of it there is.
pub(crate) fn stall(b: &mut Builder, look: u8, ware: Ware, level: Level, dye: &str) {
    let dye = b.color(&format!("cloth_{dye}"));
    let y = match look.min(LOOKS - 1) {
        0 => mat(b, dye),
        1 => bench_table(b, dye),
        2 => kiosk(b, dye),
        3 => cart(b, dye),
        4 => glass_case(b, dye),
        5 => robot(b, dye),
        _ => leaf_pod(b, dye),
    };
    if level == Level::Covered {
        cover(b, y, 0.064, 0.03);
    } else {
        wares(b, ware, level, y);
    }
}

/// The first one: a woven mat on a low platform of poles under a hide dyed at its edge.
fn mat(b: &mut Builder, dye: Color) -> f32 {
    let (pole, weave, weft, hide) = (
        b.color("wood_dark"),
        b.color("thatch_mid"),
        b.color("thatch_dark"),
        b.color("cloth_undyed"),
    );
    let y = 0.02;
    for x in [-0.064, 0.064] {
        for z in [-0.028, 0.028] {
            b.beam([x, 0.0, z], [x, y, z], 0.007, pole);
        }
    }
    b.block(
        [0.0, y - 0.006, 0.0],
        0.0,
        [0.14, 0.006, 0.07],
        weave,
        Some(weave),
    );
    for k in 0..6 {
        let z = -0.028 + k as f32 * 0.0112;
        b.beam([-0.068, y, z], [0.068, y, z], 0.0016, weft);
    }
    for x in [-0.068, 0.068] {
        b.beam([x, 0.0, -0.05], [x, 0.11, -0.05], 0.006, pole);
    }
    let flap = 0.003 * b.wave(0.2);
    card(
        b,
        &[
            [-0.072, 0.11, -0.055],
            [0.072, 0.11, -0.055],
            [0.07, 0.092 + flap, -0.012],
            [-0.07, 0.092 - flap, -0.012],
        ],
        hide,
    );
    card(
        b,
        &[
            [-0.07, 0.092 - flap, -0.012],
            [0.07, 0.092 + flap, -0.012],
            [0.07, 0.081 + flap, -0.009],
            [-0.07, 0.081 - flap, -0.009],
        ],
        dye,
    );
    y
}

/// The trestle table of a village market with its striped awning.
fn bench_table(b: &mut Builder, dye: Color) -> f32 {
    let (wood, top, pole) = (
        b.color("wood_mid"),
        b.color("wood_light"),
        b.color("wood_dark"),
    );
    b.block(
        [0.0, 0.0, 0.0],
        0.0,
        [0.128, COUNTER, 0.056],
        wood,
        Some(top),
    );
    front(b, [-0.062, 0.062], [0.012, 0.038], 0.0285, dye);
    awning(b, dye, pole, [0.124, 0.096], 0.074);
    COUNTER
}

/// A booth of painted boards with a hatch that props open and a signboard over it.
fn kiosk(b: &mut Builder, dye: Color) -> f32 {
    let (board, trim, roof) = (
        b.color("aged_paper"),
        b.color("wood_dark"),
        b.color("rock_dark"),
    );
    b.block(
        [0.0, 0.0, -0.004],
        0.0,
        [0.14, COUNTER, 0.062],
        board,
        Some(trim),
    );
    front(b, [-0.064, 0.064], [0.008, 0.038], 0.028, dye);
    for x in [-0.068, 0.068] {
        b.block([x, 0.0, -0.03], 0.0, [0.008, 0.11, 0.008], trim, Some(trim));
    }
    front(b, [-0.064, 0.064], [COUNTER, 0.098], -0.032, board);
    b.gable(
        [0.0, 0.108, -0.036],
        0.0,
        [0.16, 0.0, 0.026],
        0.022,
        roof,
        board,
    );
    b.block(
        [0.0, 0.092, -0.02],
        0.0,
        [0.11, 0.016, 0.006],
        dye,
        Some(trim),
    );
    awning(b, dye, trim, [0.105, 0.087], 0.078);
    COUNTER
}

/// A cart on two wheels with a parasol in the owner's color.
fn cart(b: &mut Builder, dye: Color) -> f32 {
    let (body, trim, tyre, hub) = (
        b.color("bone"),
        b.color("rock_mid"),
        b.color("soft_black"),
        b.color("rock_light"),
    );
    b.block(
        [0.0, 0.016, 0.0],
        0.0,
        [0.132, COUNTER - 0.016, 0.056],
        body,
        Some(trim),
    );
    front(b, [-0.064, 0.064], [0.022, 0.04], 0.0285, dye);
    for x in [-0.046, 0.046] {
        for z in [-0.03, 0.03] {
            cylinder(
                b,
                [x, 0.016, z - 0.004],
                [x, 0.016, z + 0.004],
                0.016,
                10,
                tyre,
                Some(hub),
            );
        }
    }
    b.beam([-0.066, 0.04, 0.0], [-0.09, 0.052, 0.0], 0.005, trim);
    let pole = b.color("rock_dark");
    b.beam(
        [0.056, COUNTER, -0.028],
        [0.056, 0.128, -0.046],
        0.005,
        pole,
    );
    let white = b.color("bone");
    let sway = 0.002 * b.wave(0.4);
    let top: Point = [0.02, 0.146, -0.048];
    let rim = |k: usize| -> Point {
        let a = k as f32 * TAU / 10.0;
        [
            0.02 + 0.074 * a.cos(),
            0.118 + sway,
            -0.048 + 0.038 * a.sin(),
        ]
    };
    for k in 0..10 {
        card(
            b,
            &[top, rim(k), rim(k + 1)],
            if k % 2 == 0 { dye } else { white },
        );
    }
    b.beam([0.056, 0.128, -0.046], top, 0.004, pole);
    COUNTER
}

/// A counter under glass with a little screen for the price and a lit fascia.
fn glass_case(b: &mut Builder, dye: Color) -> f32 {
    let (white, trim, dark, lit) = (
        b.color("bone"),
        b.color("plaster_shadow"),
        b.color("soft_black"),
        b.color("water_shallow"),
    );
    b.block([0.0; 3], 0.0, [0.14, COUNTER, 0.06], white, Some(trim));
    front(b, [-0.068, 0.068], [0.006, 0.016], 0.031, dye);
    front(b, [-0.068, 0.068], [0.03, 0.038], 0.031, lit);
    let frame = b.color("rock_light");
    for x in [-0.07, 0.07] {
        for z in [-0.03, 0.03] {
            b.beam([x, COUNTER, z], [x, 0.078, z], 0.003, frame);
        }
    }
    for z in [-0.03, 0.03] {
        b.beam([-0.07, 0.078, z], [0.07, 0.078, z], 0.003, frame);
    }
    b.beam(
        [-0.07, COUNTER, -0.032],
        [-0.07, 0.126, -0.032],
        0.006,
        trim,
    );
    b.beam([0.07, COUNTER, -0.032], [0.07, 0.126, -0.032], 0.006, trim);
    b.block(
        [0.0, 0.11, -0.032],
        0.0,
        [0.16, 0.022, 0.012],
        dye,
        Some(white),
    );
    front(b, [0.035, 0.065], [0.082, 0.1], -0.025, dark);
    let part = 0.014 + 0.006 * b.wave(0.0);
    front(b, [0.04, 0.04 + part], [0.089, 0.093], -0.024, lit);
    COUNTER
}

/// A machine on tracks that keeps the stall: a flat back to lay things on and a head that nods.
fn robot(b: &mut Builder, dye: Color) -> f32 {
    let (white, trim, dark, light) = (
        b.color("bone"),
        b.color("plaster_shadow"),
        b.color("soft_black"),
        b.color("water_foam"),
    );
    for x in [-0.052, 0.052] {
        b.soft([x, 0.0, 0.0], 0.0, [0.032, 0.014, 0.068], 0.006, dark, dark);
    }
    b.soft(
        [0.0, 0.012, 0.0],
        0.0,
        [0.138, COUNTER - 0.012, 0.062],
        0.008,
        white,
        trim,
    );
    front(b, [-0.05, 0.05], [0.02, 0.028], 0.0315, dye);
    b.beam(
        [-0.052, 0.026, 0.0318],
        [0.052, 0.026, 0.0318],
        0.002,
        light,
    );
    let nod = 0.003 * b.wave(0.1);
    b.beam([0.082, 0.04, -0.02], [0.082, 0.1 + nod, -0.02], 0.01, trim);
    b.soft(
        [0.082, 0.096 + nod, -0.012],
        0.0,
        [0.038, 0.032, 0.032],
        0.01,
        white,
        white,
    );
    front(b, [0.07, 0.094], [0.106 + nod, 0.118 + nod], 0.0045, dark);
    for x in [0.077, 0.087] {
        front(
            b,
            [x - 0.0025, x + 0.0025],
            [0.11 + nod, 0.114 + nod],
            0.0048,
            light,
        );
    }
    // A banner of the owner's color hung from an arm, so that a buyer finds whose it is: a flag
    // would fly against the island's wind whichever way the stall stands.
    b.beam(
        [-0.07, COUNTER, -0.028],
        [-0.07, 0.122, -0.028],
        0.004,
        trim,
    );
    b.beam([-0.07, 0.12, -0.028], [-0.034, 0.12, -0.028], 0.003, trim);
    let stir = 0.003 * b.wave(0.3);
    card(
        b,
        &[
            [-0.066, 0.12, -0.026],
            [-0.038, 0.12, -0.026],
            [-0.038, 0.09, -0.026 + stir],
            [-0.052, 0.082, -0.026 + stir],
            [-0.066, 0.09, -0.026 + stir],
        ],
        dye,
    );
    COUNTER
}

/// A curved counter of pale timber under a great leaf that shades it.
fn leaf_pod(b: &mut Builder, dye: Color) -> f32 {
    let (timber, white, stem, leaf) = (
        b.color("wood_light"),
        b.color("bone"),
        b.color("wood_mid"),
        b.color("leaf_mid"),
    );
    b.soft([0.0; 3], 0.0, [0.138, COUNTER, 0.064], 0.024, white, timber);
    for k in 0..7 {
        let x = -0.048 + k as f32 * 0.016;
        b.beam(
            [x, 0.008, 0.033],
            [x, COUNTER - 0.008, 0.033],
            0.004,
            timber,
        );
    }
    front(b, [-0.05, 0.05], [0.02, 0.028], 0.0345, dye);
    tube(
        b,
        &[
            ([-0.06, 0.0, -0.04], 0.0075),
            ([-0.064, 0.08, -0.05], 0.0058),
            ([-0.038, 0.128, -0.048], 0.0042),
        ],
        6,
        stem,
    );
    let sway = 0.003 * b.wave(0.0);
    let tones = [b.shade(leaf), leaf, b.tint(leaf)];
    leafy(
        b,
        [0.006, 0.132 + sway, -0.048],
        [0.078, 0.01, 0.03],
        0.25,
        tones,
    );
    for k in 0..5 {
        let a = PI * (0.15 + k as f32 * 0.17);
        ball(
            b,
            [
                0.006 + 0.07 * a.cos(),
                0.122 + sway,
                -0.048 + 0.028 * a.sin(),
            ],
            [0.006; 3],
            0.0,
            [dye; 3],
        );
    }
    COUNTER
}

macro_rules! sample {
    ($look:literal, $ware:ident, $level:ident) => {
        Model {
            id: concat!(
                "stall_",
                $look,
                "_",
                stringify!($ware),
                "_",
                stringify!($level)
            ),
            nombre: "Puesto",
            build: |b| stall(b, $look, Ware::$ware, Level::$level, "madder"),
        }
    };
}

/// What the catalog shows: every era in every state, and every ware on the village table.
pub const MODELS: &[Model] = &[
    sample!(0, Fish, Full),
    sample!(0, Fish, Half),
    sample!(0, Fish, Bare),
    sample!(0, Fish, Covered),
    sample!(1, Fish, Full),
    sample!(1, Fish, Half),
    sample!(1, Fish, Bare),
    sample!(1, Fish, Covered),
    sample!(2, Bread, Full),
    sample!(2, Bread, Half),
    sample!(2, Bread, Bare),
    sample!(2, Bread, Covered),
    sample!(3, Greens, Full),
    sample!(3, Greens, Half),
    sample!(3, Greens, Bare),
    sample!(3, Greens, Covered),
    sample!(4, Grain, Full),
    sample!(4, Grain, Half),
    sample!(4, Grain, Bare),
    sample!(4, Grain, Covered),
    sample!(5, Pots, Full),
    sample!(5, Pots, Half),
    sample!(5, Pots, Bare),
    sample!(5, Pots, Covered),
    sample!(6, Fish, Full),
    sample!(6, Fish, Half),
    sample!(6, Fish, Bare),
    sample!(6, Fish, Covered),
    sample!(1, Bread, Full),
    sample!(1, Greens, Full),
    sample!(1, Grain, Full),
    sample!(1, Pots, Full),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::{bounds, build, metres};
    use crate::palette::Palette;

    fn drawn(look: u8, ware: Ware, level: Level, dye: &str) -> crate::relief::ReliefMesh {
        let palette = Palette::load().unwrap();
        let mut b = Builder::new(&palette);
        stall(&mut b, look, ware, level, dye);
        let missing = b.missing.borrow().clone();
        assert!(missing.is_empty(), "{missing:?}");
        b.mesh
    }

    #[test]
    fn what_is_sold_and_how_much_is_left_can_be_seen_in_every_era() {
        for look in 0..LOOKS {
            for ware in Ware::ALL {
                let [full, half, bare, covered] =
                    Level::ALL.map(|level| drawn(look, ware, level, "indigo"));
                assert!(
                    full.positions.len() > half.positions.len()
                        && half.positions.len() > bare.positions.len(),
                    "{look} {ware:?}"
                );
                assert_ne!(covered, bare, "{look} {ware:?}");
                assert_ne!(covered, full, "{look} {ware:?}");
                // Covered is covered: nobody can tell what is under.
                assert_eq!(covered, drawn(look, Ware::Fish, Level::Covered, "indigo"));
            }
            // Each ware looks like itself.
            for a in 0..Ware::ALL.len() {
                for b in a + 1..Ware::ALL.len() {
                    assert_ne!(
                        drawn(look, Ware::ALL[a], Level::Full, "indigo"),
                        drawn(look, Ware::ALL[b], Level::Full, "indigo")
                    );
                }
            }
        }
    }

    #[test]
    fn a_stall_wears_its_owners_color_and_each_era_builds_its_own() {
        for look in 0..LOOKS {
            assert_ne!(
                drawn(look, Ware::Fish, Level::Full, "indigo"),
                drawn(look, Ware::Fish, Level::Full, "ochre"),
                "{look}"
            );
        }
        for a in 0..LOOKS {
            for b in a + 1..LOOKS {
                assert_ne!(
                    drawn(a, Ware::Fish, Level::Bare, "moss"),
                    drawn(b, Ware::Fish, Level::Bare, "moss")
                );
            }
        }
    }

    #[test]
    fn a_stall_is_the_size_of_a_stall_and_has_a_name_for_every_state() {
        let palette = Palette::load().unwrap();
        let mut names = std::collections::BTreeSet::new();
        for look in 0..LOOKS {
            for ware in Ware::ALL {
                for level in Level::ALL {
                    names.insert(name(look, ware, level, "moss"));
                }
            }
        }
        assert_eq!(names.len(), 7 * 5 * 4);
        for model in MODELS {
            let mesh = build(model, &palette).0;
            assert!(
                (1.0..4.0).contains(&metres(&mesh)),
                "{} is {} m",
                model.id,
                metres(&mesh)
            );
            let (low, high) = bounds(&mesh);
            assert!(high[0] - low[0] < 0.24 && low[1] > -0.002, "{}", model.id);
        }
    }
}
