//! What a town lends and saves with: notched sticks, signed papers, the counter of a bank, its
//! safe and its front. Each says how much there is, or whether it is open.
use std::f32::consts::{PI, TAU};

use crate::kit::buildings::{cylinder, front, slab, Drum};
use crate::kit::shapes::{ball, tube};
use crate::scenery::{Builder, Point};

use super::tables::{legs, top};
use super::{Make, TABLE};

type Color = [f32; 4];

/// Sticks on a full rack, and papers on full shelves.
pub const TALLIES: u8 = 12;
pub const DEEDS: u8 = 24;

/// Coins one on another, none quite over the one below.
fn pile(b: &mut Builder, [x, y, z]: Point, count: usize) {
    let (gold, bright) = (b.color("brass"), b.color("pale_gold"));
    for n in 0..count {
        let a = n as f32 * 2.4 + x * 90.0;
        let at = [x + 0.0004 * a.cos(), y + 0.0014 * n as f32, z];
        Drum::new(at, [0.0036, 0.0036], 0.0012, 14).draw(b, gold, Some(bright));
    }
}

/// A stick with a notch for each part of a debt, from `a` to `c`.
fn stick(b: &mut Builder, a: Point, c: Point, notches: usize, wood: Color) {
    b.beam(a, c, 0.0036, wood);
    let dark = b.color("wood_dark");
    for n in 0..notches {
        let t = 0.18 + 0.1 * n as f32;
        let at = |t: f32| [0, 1, 2].map(|k| a[k] + (c[k] - a[k]) * t);
        b.beam(at(t), at(t + 0.035), 0.0042, dark);
    }
}

/// A pair of scales with a coin on one side.
fn scales(b: &mut Builder, [x, y, z]: Point, metal: Color) {
    let (gold, bright) = (b.color("brass"), b.color("pale_gold"));
    Drum::new([x, y, z], [0.0065, 0.005], 0.0018, 16).draw(b, metal, Some(metal));
    b.beam([x, y + 0.001, z], [x, y + 0.0215, z], 0.0018, metal);
    let tip = 0.0018;
    b.beam(
        [x - 0.012, y + 0.0195 + tip, z],
        [x + 0.012, y + 0.0195 - tip, z],
        0.0015,
        metal,
    );
    for (side, low) in [(-1.0, tip), (1.0, -tip)] {
        let (px, py) = (x + side * 0.0118, y + 0.0195 + low);
        for lean in [-0.0035, 0.0035] {
            b.beam([px, py, z], [px + lean, py - 0.0105, z], 0.0006, gold);
        }
        let dish = [px, py - 0.012, z];
        Drum::new(dish, [0.0025, 0.0048], 0.0016, 14).draw(b, gold, Some(bright));
    }
    pile(b, [x + 0.0118, y + 0.0075, z], 2);
}

/// Where a loan is agreed: over sticks, a knife and coins, or over papers with their seals.
pub(super) fn bench(b: &mut Builder, make: &Make, papers: bool) {
    legs(b, make, [0.088, 0.044], TABLE - 0.005);
    top(b, make, [0.088, 0.044], TABLE - 0.005);
    let y = TABLE + 0.0006;
    for (x, z, count) in [(0.018, 0.012, 5), (0.026, 0.009, 3), (0.0225, 0.0165, 1)] {
        pile(b, [x, y, z], count);
    }
    if !papers {
        let (light, mid, iron) = (b.color("wood_light"), b.color("wood_mid"), make.metal);
        for (n, (x, z, turn)) in [
            (-0.022, 0.006, 0.16),
            (-0.018, -0.003, -0.1),
            (0.004, 0.011, 0.5),
        ]
        .into_iter()
        .enumerate()
        {
            let (s, c) = f32::sin_cos(turn);
            let (a, e) = (
                [x - 0.012 * c, y + 0.0018, z + 0.012 * s],
                [x + 0.012 * c, y + 0.0018, z - 0.012 * s],
            );
            stick(b, a, e, 3 + n, if n == 1 { mid } else { light });
        }
        // The knife that cuts them, and what it has cut.
        b.beam(
            [-0.03, y + 0.001, -0.012],
            [-0.021, y + 0.001, -0.0135],
            0.0026,
            make.leg,
        );
        slab(
            b,
            [-0.021, y + 0.0012, -0.0135],
            [-0.0095, y + 0.0012, -0.015],
            [0.0, 0.0, 1.0],
            [0.0028, 0.001],
            iron,
        );
        for n in 0..5 {
            let a = n as f32 * 2.1;
            let at = [-0.006 + 0.005 * a.cos(), y, -0.002 + 0.004 * a.sin()];
            b.block(at, a, [0.0022, 0.0006, 0.0011], light, Some(light));
        }
        return;
    }
    let (page, ink, seal) = (
        b.color("bone"),
        b.color("soft_black"),
        b.color("cloth_madder"),
    );
    for (n, (x, z, turn)) in [
        (-0.0235, 0.004, 0.18),
        (-0.022, 0.005, -0.08),
        (0.0, 0.0095, 0.05),
    ]
    .into_iter()
    .enumerate()
    {
        let h = y + 0.0009 * n as f32;
        b.block([x, h, z], turn, [0.0165, 0.0008, 0.021], page, Some(page));
        let (s, c) = f32::sin_cos(turn);
        if n > 0 {
            let on = |dx: f32, dz: f32| [x + dx * c - dz * s, h + 0.0012, z + dx * s + dz * c];
            for line in 0..4 {
                let dz = -0.0075 + 0.0031 * line as f32;
                let long = [0.0055, 0.0045, 0.0055, 0.002][line];
                b.beam(on(-0.0055, dz), on(long, dz), 0.0007, ink);
            }
            let at = on(0.0045, 0.0075);
            Drum::new([at[0], h + 0.0008, at[2]], [0.0026, 0.0024], 0.001, 14).draw(
                b,
                seal,
                Some(seal),
            );
        }
    }
    if make.look >= 4 {
        // A small machine that reads the hand.
        b.soft(
            [0.031, y, -0.01],
            -0.25,
            [0.013, 0.0035, 0.017],
            0.0012,
            make.metal,
            make.metal,
        );
        let glass = b.color("window_glass");
        b.block(
            [0.031, y + 0.0034, -0.0125],
            -0.25,
            [0.0095, 0.0006, 0.0075],
            glass,
            Some(glass),
        );
        for n in 0..3 {
            let at = [0.0285 + 0.003 * n as f32, y + 0.0034, -0.0035];
            b.block(at, -0.25, [0.0018, 0.0008, 0.0018], page, Some(page));
        }
    } else {
        scales(b, [0.028, y, -0.01], make.metal);
        Drum::new([0.0065, y, -0.0125], [0.0034, 0.0028], 0.005, 12).draw(b, ink, Some(ink));
        b.beam(
            [0.0065, y + 0.004, -0.0125],
            [0.011, y + 0.0175, -0.015],
            0.0011,
            page,
        );
    }
}

/// A bar with a stick for each home that owes.
pub(super) fn tallies(b: &mut Builder, make: &Make, count: u8) {
    let (half, high) = (0.062, 0.088);
    for x in [-half, half] {
        b.beam([x, 0.0, -0.012], [x, high, 0.0], 0.0048, make.leg);
        b.beam([x, 0.0, 0.012], [x, high, 0.0], 0.0048, make.leg);
    }
    b.beam(
        [-half - 0.006, high, 0.0],
        [half + 0.006, high, 0.0],
        0.0052,
        make.top,
    );
    b.beam([-half, 0.018, 0.0], [half, 0.018, 0.0], 0.0034, make.leg);
    let cord = b.color("cloth_undyed");
    let woods = ["wood_light", "wood_mid", "bone"].map(|name| b.color(name));
    let count = usize::from(count.min(TALLIES));
    for n in 0..count {
        // From the middle to both ends, so a few do not hang all at one side.
        let side = if n % 2 == 0 { 1.0 } else { -1.0 };
        let x = side * (0.0046 + 0.0092 * (n / 2) as f32);
        let luck = (crate::relief::scatter(n * 17 + 3) % 100) as f32 / 100.0;
        let (low, long) = (high - 0.014 - 0.006 * luck, 0.03 + 0.012 * luck);
        let lean = 0.004 * (luck - 0.5);
        tube(
            b,
            &[([x, high + 0.003, 0.0], 0.0007), ([x, low, 0.0005], 0.0007)],
            4,
            cord,
        );
        stick(
            b,
            [x, low + 0.002, 0.0005],
            [x + lean, low - long, 0.001],
            2 + n * 5 % 6,
            woods[n % 3],
        );
    }
}

/// Pigeonholes with a rolled paper for each home that owes; drawers once papers are kept flat.
pub(super) fn deeds(b: &mut Builder, make: &Make, count: u8) {
    const WIDE: usize = 6;
    let rows = usize::from(DEEDS) / WIDE;
    let (cell, tall) = (0.0168, 0.0172);
    let w = cell * WIDE as f32;
    let foot = 0.026;
    let h = tall * rows as f32;
    b.soft(
        [0.0, 0.0, 0.0],
        0.0,
        [w + 0.008, foot, 0.024],
        0.0012,
        make.leg,
        make.top,
    );
    for n in 0..3 {
        let x = (n as f32 - 1.0) * w / 3.0;
        front(
            b,
            [x - 0.0145, x + 0.0145],
            [0.006, foot - 0.006],
            0.0124,
            make.top,
        );
        ball(
            b,
            [x, foot / 2.0, 0.0136],
            [0.0017; 3],
            0.0,
            [make.metal; 3],
        );
    }
    let dark = b.shade(make.leg);
    b.block([0.0, foot, -0.0095], 0.0, [w, h, 0.002], dark, Some(dark));
    for n in 0..=WIDE {
        let x = (n as f32 - WIDE as f32 / 2.0) * cell;
        b.block(
            [x, foot, 0.0],
            0.0,
            [0.0017, h, 0.018],
            make.leg,
            Some(make.leg),
        );
    }
    for n in 0..=rows {
        let y = foot + tall * n as f32;
        b.block(
            [0.0, y - 0.0008, 0.0],
            0.0,
            [w, 0.0017, 0.0182],
            make.leg,
            Some(make.leg),
        );
    }
    b.soft(
        [0.0, foot + h, 0.0],
        0.0,
        [w + 0.01, 0.0045, 0.023],
        0.001,
        make.top,
        make.top,
    );
    let papers = ["bone", "parchment", "cloth_undyed"].map(|name| b.color(name));
    let ties = ["cloth_madder", "cloth_indigo", "cloth_moss"].map(|name| b.color(name));
    let dim = b.color("plaster_shadow");
    for n in 0..usize::from(count.min(DEEDS)) {
        // Which hole is next does not go in order: papers are put where there is room.
        let hole = n * 11 % usize::from(DEEDS);
        let (row, column) = (hole / WIDE, hole % WIDE);
        let x = (column as f32 - (WIDE as f32 - 1.0) / 2.0) * cell;
        let y = foot + tall * row as f32 + 0.001;
        let out = 0.0085 + 0.0022 * (n % 3) as f32;
        let (paper, tie) = (papers[n % 3], ties[(n / 2) % 3]);
        if make.look >= 3 {
            // Folders, on their edge.
            for k in 0..3 {
                let at = [x - 0.0045 + 0.0042 * k as f32, y, out - 0.009];
                b.block(
                    at,
                    0.0,
                    [0.0032, 0.0125, 0.016],
                    if k == n % 3 { tie } else { paper },
                    Some(paper),
                );
            }
            continue;
        }
        for (dx, dy) in [(-0.0032, 0.0034), (0.0034, 0.0034), (0.0, 0.0088)] {
            let (a, c) = ([x + dx, y + dy, -0.007], [x + dx, y + dy, out]);
            cylinder(b, a, c, 0.0031, 12, paper, Some(dim));
            cylinder(
                b,
                [a[0], a[1], out - 0.0035],
                [a[0], a[1], out - 0.0018],
                0.0034,
                12,
                tie,
                Some(tie),
            );
        }
    }
}

/// The counter of a bank: a grille with its window, or glass once there are no thieves to stop.
pub(super) fn counter(b: &mut Builder, make: &Make) {
    let (w, d, h) = (0.17, 0.03, 0.036);
    let stone = b.color(
        [
            "wood_mid",
            "wood_mid",
            "rock_light",
            "bone",
            "rock_light",
            "bone",
            "bone",
        ][usize::from(make.look)],
    );
    b.soft(
        [0.0, 0.0, 0.0],
        0.0,
        [w - 0.006, h, d - 0.006],
        0.001,
        make.leg,
        make.leg,
    );
    b.soft([0.0, 0.0, 0.0], 0.0, [w, 0.005, d], 0.001, stone, stone);
    b.soft(
        [0.0, h, 0.0],
        0.0,
        [w + 0.004, 0.0045, d + 0.004],
        0.0014,
        stone,
        stone,
    );
    for n in 0..5 {
        let x = (n as f32 - 2.0) * 0.032;
        front(
            b,
            [x - 0.0135, x + 0.0135],
            [0.0085, h - 0.004],
            0.0127,
            make.top,
        );
        if make.look < 5 {
            front(
                b,
                [x - 0.0095, x + 0.0095],
                [0.0125, h - 0.008],
                0.0131,
                make.leg,
            );
        }
    }
    let y = h + 0.0045;
    let gold = b.color("brass");
    let bar = if make.look < 4 { gold } else { make.metal };
    let high = [0.036, 0.04, 0.044, 0.04, 0.032, 0.026, 0.022][usize::from(make.look)];
    let z = -0.004;
    let opening = 0.0165;
    let ends = [-w / 2.0 + 0.004, w / 2.0 - 0.004];
    for x in ends.into_iter().chain([-opening, opening]) {
        b.beam([x, y, z], [x, y + high, z], 0.0032, bar);
        if make.look < 4 {
            ball(b, [x, y + high + 0.0024, z], [0.0026; 3], 0.0, [gold; 3]);
        }
    }
    b.beam([ends[0], y + high, z], [ends[1], y + high, z], 0.0032, bar);
    for (from, to) in [(ends[0], -opening), (opening, ends[1])] {
        if make.look < 4 {
            b.beam([from, y + 0.004, z], [to, y + 0.004, z], 0.0018, bar);
            let count = 9;
            for n in 1..count {
                let x = from + (to - from) * n as f32 / count as f32;
                b.beam([x, y + 0.004, z], [x, y + high, z], 0.0013, bar);
            }
        } else {
            // Glass, told by its edge and two gleams.
            let gleam = b.color("window_glass");
            b.beam([from, y + 0.0012, z], [to, y + 0.0012, z], 0.0022, bar);
            for t in [0.3, 0.42] {
                let x = from + (to - from) * t;
                b.beam(
                    [x, y + 0.005, z],
                    [x + 0.009, y + high - 0.004, z],
                    0.0009,
                    gleam,
                );
            }
        }
    }
    if make.look < 4 {
        // The arch over the window.
        let arc: Vec<(Point, f32)> = (0..=10)
            .map(|k| {
                let a = PI * k as f32 / 10.0;
                let up = y + high * 0.56 + 0.011 * a.sin();
                ([opening * a.cos(), up, z], 0.0011)
            })
            .collect();
        tube(b, &arc, 6, bar);
    }
    // On the counter: the book of accounts, coins being told and a bell.
    let page = b.color("bone");
    let cover = b.color("cloth_indigo");
    b.block(
        [-0.045, y, -0.0095],
        0.1,
        [0.021, 0.0016, 0.009],
        cover,
        Some(cover),
    );
    b.block(
        [-0.045, y + 0.0016, -0.0095],
        0.1,
        [0.0195, 0.0012, 0.008],
        page,
        Some(page),
    );
    for (x, count) in [(-0.006, 6), (0.0025, 4), (0.0105, 2)] {
        pile(b, [x, y, 0.0045], count);
    }
    ball(
        b,
        [0.046, y + 0.0014, 0.007],
        [0.0044, 0.0042, 0.0044],
        0.0,
        [gold; 3],
    );
    ball(b, [0.046, y + 0.0064, 0.007], [0.001; 3], 0.0, [gold; 3]);
}

/// The safe of a bank with its door open: 0 bare shelves, 3 shelves that hold no more.
pub(super) fn vault(b: &mut Builder, make: &Make, full: u8) {
    let look = usize::from(make.look);
    let shell = b.color(
        [
            "wood_mid",
            "wood_dark",
            "warm_charcoal",
            "cloth_slate",
            "rock_mid",
            "rock_light",
            "bone",
        ][look],
    );
    let trim = if look < 2 {
        make.metal
    } else {
        b.color("brass")
    };
    let (dark, gold) = (b.color("soft_black"), b.color("brass"));
    let (w, h, d, wall) = (0.086, 0.094, 0.05, 0.007);
    for x in [-w / 2.0 + wall / 2.0, w / 2.0 - wall / 2.0] {
        b.block([x, 0.0, 0.0], 0.0, [wall, h, d], shell, Some(shell));
    }
    b.block([0.0, 0.0, 0.0], 0.0, [w, wall, d], shell, Some(shell));
    b.block([0.0, h - wall, 0.0], 0.0, [w, wall, d], shell, Some(shell));
    b.block(
        [0.0, 0.0, -d / 2.0 + 0.002],
        0.0,
        [w, h, 0.004],
        dark,
        Some(dark),
    );
    if look < 4 {
        b.soft(
            [0.0, h, 0.0],
            0.0,
            [w + 0.006, 0.005, d + 0.006],
            0.0012,
            trim,
            shell,
        );
        for sx in [-1.0, 1.0] {
            b.beam(
                [sx * (w / 2.0 + 0.0004), 0.0, d / 2.0],
                [sx * (w / 2.0 + 0.0004), h, d / 2.0],
                0.0038,
                trim,
            );
        }
    }
    let board = b.color(if look < 2 { "wood_light" } else { "rock_light" });
    let inner = w - wall * 2.0;
    let sack = b.color("cloth_undyed");
    let bright = b.color("pale_gold");
    for shelf in 0..3 {
        let y = wall + 0.0262 * shelf as f32;
        if shelf > 0 {
            b.block(
                [0.0, y - 0.002, -0.004],
                0.0,
                [inner, 0.002, d - 0.012],
                board,
                Some(board),
            );
        }
        // From the lowest shelf up, and what is on each by how much there is.
        let here =
            [0, [4, 0, 0][shelf], [7, 6, 2][shelf], [7, 7, 7][shelf]][usize::from(full.min(3))];
        for n in 0..here {
            let x = (n as f32 - 3.0) * 0.0098;
            let z = 0.004 - 0.009 * (n % 2) as f32;
            let luck = crate::relief::scatter(n * 7 + shelf * 31) as usize % 5;
            if (n + shelf).is_multiple_of(4) {
                ball(
                    b,
                    [x, y + 0.006, z],
                    [0.0052, 0.0062, 0.005],
                    0.0,
                    [b.shade(sack), sack, sack],
                );
                tube(
                    b,
                    &[([x, y + 0.0112, z], 0.0018), ([x, y + 0.0152, z], 0.0031)],
                    6,
                    sack,
                );
            } else if look >= 3 && n % 3 == 1 {
                for bar in 0..2 + luck / 2 {
                    let at = [x, y + 0.0036 * bar as f32, z];
                    b.block(
                        at,
                        0.08 * bar as f32,
                        [0.0085, 0.0034, 0.0125],
                        gold,
                        Some(bright),
                    );
                }
            } else {
                pile(b, [x, y, z], 5 + luck);
            }
        }
    }
    if look < 4 {
        door(b, make, shell, trim, [w, h, d]);
    } else {
        round_door(b, make, shell, [w, h, d]);
    }
}

/// The door of a square safe, open to the right, with its bolts and its wheel.
fn door(b: &mut Builder, make: &Make, shell: Color, trim: Color, [w, h, d]: Point) {
    let turn = 1.05_f32;
    let (s, c) = turn.sin_cos();
    let hinge = [w / 2.0, d / 2.0];
    let wide = w - 0.004;
    let at = |t: f32, y: f32, out: f32| [hinge[0] + t * c + out * s, y, hinge[1] + t * s - out * c];
    let middle = at(wide / 2.0, 0.003, 0.0);
    b.block(middle, turn, [wide, h - 0.006, 0.0062], shell, Some(shell));
    for y in [0.014, h / 2.0, h - 0.014] {
        // What holds the door on, and the bolts at its free edge.
        b.beam(
            at(0.0, y - 0.004, 0.0),
            at(0.0, y + 0.004, 0.0),
            0.0056,
            trim,
        );
        b.beam(
            at(wide - 0.002, y, 0.0),
            at(wide + 0.0055, y, 0.0),
            0.0036,
            make.metal,
        );
        if make.look < 2 {
            b.beam(
                at(0.002, y, -0.0034),
                at(wide - 0.003, y, -0.0034),
                0.0036,
                trim,
            );
        }
    }
    if make.look >= 2 {
        let hub = at(wide * 0.55, h / 2.0, -0.0036);
        for k in 0..5 {
            let a = k as f32 * TAU / 5.0;
            let tip = at(
                wide * 0.55 + 0.011 * a.cos(),
                h / 2.0 + 0.011 * a.sin(),
                -0.0055,
            );
            b.beam(hub, tip, 0.0018, trim);
            ball(b, tip, [0.0021; 3], 0.0, [trim; 3]);
        }
        ball(
            b,
            at(wide * 0.55, h / 2.0, -0.0062),
            [0.0036; 3],
            0.0,
            [trim; 3],
        );
    }
}

/// A round mouth in a wall of steel, and the thick round door that fits it.
fn round_door(b: &mut Builder, make: &Make, shell: Color, [w, h, d]: Point) {
    const SIDES: usize = 32;
    let (y, r, z) = (h / 2.0, 0.037, d / 2.0);
    let behind = [0.0, y, -1.0];
    let on = |k: usize| {
        let a = (k as f32 + 0.5) * TAU / SIDES as f32;
        let (s, c) = a.sin_cos();
        let far = (w / 2.0 / c.abs().max(1e-3)).min(h / 2.0 / s.abs().max(1e-3));
        (
            [r * c, y + r * s, z],
            [far * c, y + far * s, z],
            [(r + 0.004) * c, y + (r + 0.004) * s, z + 0.0018],
        )
    };
    for k in 0..SIDES {
        let ((near, far, lip), (near2, far2, lip2)) = (on(k), on(k + 1));
        b.face(&[near, near2, far2, far], shell, behind);
        b.face(&[near, near2, lip2, lip], make.metal, behind);
        let deep = |[x, y, _]: Point| [x, y, z - 0.01];
        b.face(&[near, near2, deep(near2), deep(near)], b.shade(shell), {
            // Seen from inside the mouth.
            [near[0] * 2.0, y + (near[1] - y) * 2.0, z]
        });
    }
    // The four corners the ring does not reach.
    for (sx, sy) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
        let corner = [sx * w / 2.0, y + sy * h / 2.0, z];
        let k = |a: f32| {
            let (s, c) = a.sin_cos();
            let far = (w / 2.0 / c.abs().max(1e-3)).min(h / 2.0 / s.abs().max(1e-3));
            [far * c, y + far * s, z]
        };
        let a = f32::atan2(sy * h, sx * w);
        let step = TAU / SIDES as f32;
        b.face(&[corner, k(a - step), k(a + step)], shell, behind);
    }
    // The door stands open to the right, its inner face to whoever looks.
    let turn = 0.95_f32;
    let (s, c) = turn.sin_cos();
    let hinge = [w / 2.0 + 0.002, z + 0.004];
    let at = |t: f32, up: f32, out: f32| {
        [
            hinge[0] + t * c + out * s,
            y + up,
            hinge[1] + t * s - out * c,
        ]
    };
    let steel = make.metal;
    let pale = b.color("rock_light");
    let gold = b.color("brass");
    cylinder(
        b,
        at(r, 0.0, -0.005),
        at(r, 0.0, 0.006),
        r - 0.001,
        32,
        steel,
        Some(shell),
    );
    cylinder(
        b,
        at(r, 0.0, -0.0078),
        at(r, 0.0, -0.005),
        r * 0.72,
        32,
        pale,
        Some(steel),
    );
    for k in 0..12 {
        let a = k as f32 * TAU / 12.0;
        let (sin, cos) = a.sin_cos();
        let rim = |far: f32| at(r + far * cos, far * sin, 0.0005);
        b.beam(rim(r - 0.004), rim(r + 0.0035), 0.0034, pale);
    }
    for k in 0..3 {
        let a = k as f32 * TAU / 3.0 + 0.4;
        let (sin, cos) = a.sin_cos();
        let end = at(r + 0.016 * cos, 0.016 * sin, -0.0095);
        b.beam(at(r, 0.0, -0.0088), end, 0.0022, gold);
        ball(b, end, [0.0026; 3], 0.0, [gold; 3]);
    }
    b.beam(
        [w / 2.0, y - 0.012, z],
        at(0.004, -0.012, 0.0),
        0.007,
        steel,
    );
    b.beam([w / 2.0, y + 0.012, z], at(0.004, 0.012, 0.0), 0.007, steel);
}

/// The front of a bank, wide and with columns: its doors open, or shut with boards across.
pub(super) fn bank_front(b: &mut Builder, make: &Make, shut: bool) {
    let look = usize::from(make.look);
    let wall = b.color(
        [
            "wood_light",
            "cloth_undyed_light",
            "rock_light",
            "terracotta",
            "cloth_undyed_light",
            "bone",
            "bone",
        ][look],
    );
    let post = b.color(
        [
            "wood_dark",
            "wood_mid",
            "bone",
            "bone",
            "rock_mid",
            "cloth_slate_light",
            "wood_light",
        ][look],
    );
    let step = b.color(if look == 0 { "wood_mid" } else { "rock_mid" });
    let (gold, bright, dark) = (
        b.color("brass"),
        b.color("pale_gold"),
        b.color("soft_black"),
    );
    let glass = b.color("window_glass");
    let (w, h, d) = (0.3, 0.145, 0.05);
    let base = 0.012;
    for (n, grow) in [0.034, 0.018].into_iter().enumerate() {
        let size = [w + grow, base / 2.0, d + grow * 2.0];
        b.soft(
            [0.0, base / 2.0 * n as f32, 0.006],
            0.0,
            size,
            0.0012,
            step,
            step,
        );
    }
    b.soft(
        [0.0, base, -0.012],
        0.0,
        [w, h, d - 0.016],
        0.0015,
        wall,
        wall,
    );
    let face = d / 2.0 - 0.0195;
    // Two windows at each side of the door.
    for x in [-0.108, -0.066, 0.066, 0.108] {
        let (x0, x1) = (x - 0.0125, x + 0.0125);
        front(
            b,
            [x0 - 0.0025, x1 + 0.0025],
            [base + 0.036, base + 0.1],
            face + 0.0004,
            post,
        );
        front(
            b,
            [x0, x1],
            [base + 0.0385, base + 0.0975],
            face + 0.0008,
            if shut { dark } else { glass },
        );
        b.beam(
            [x, base + 0.038, face + 0.001],
            [x, base + 0.098, face + 0.001],
            0.0014,
            post,
        );
        b.beam(
            [x0, base + 0.069, face + 0.001],
            [x1, base + 0.069, face + 0.001],
            0.0014,
            post,
        );
        b.block(
            [x, base + 0.033, face + 0.0015],
            0.0,
            [0.033, 0.003, 0.006],
            post,
            Some(post),
        );
    }
    // The door.
    let tall = base + 0.092;
    front(
        b,
        [-0.034, 0.034],
        [base, tall + 0.005],
        face + 0.0005,
        post,
    );
    if shut {
        for side in [-1.0, 1.0] {
            let x = side * 0.0148;
            b.block(
                [x, base, face + 0.0015],
                0.0,
                [0.0285, 0.092, 0.003],
                make.leg,
                Some(make.leg),
            );
            for (low, high) in [(0.008, 0.04), (0.048, 0.084)] {
                front(
                    b,
                    [x - 0.0095, x + 0.0095],
                    [base + low, base + high],
                    face + 0.0034,
                    make.top,
                );
            }
            ball(
                b,
                [side * 0.0035, base + 0.044, face + 0.0046],
                [0.0018; 3],
                0.0,
                [gold; 3],
            );
        }
        // Boards nailed across, and the notice.
        let plank = b.color("wood_light");
        for (from, to) in [(0.024, 0.066), (0.07, 0.03)] {
            slab(
                b,
                [-0.04, base + from, face + 0.0062],
                [0.04, base + to, face + 0.0062],
                [0.0, 1.0, 0.0],
                [0.0088, 0.0026],
                plank,
            );
            for (x, y) in [(-0.036, from), (0.036, to)] {
                ball(b, [x, base + y, face + 0.0078], [0.0012; 3], 0.0, [dark; 3]);
            }
        }
        let page = b.color("bone");
        b.block(
            [0.004, base + 0.047, face + 0.009],
            0.0,
            [0.021, 0.026, 0.001],
            page,
            Some(page),
        );
        for n in 0..4 {
            let y = base + 0.0665 - 0.0045 * n as f32;
            let long = [0.007, 0.0062, 0.007, 0.001][n];
            b.beam(
                [-0.003, y, face + 0.0099],
                [0.004 + long, y, face + 0.0099],
                0.0011,
                dark,
            );
        }
    } else {
        front(b, [-0.0285, 0.0285], [base, tall], face + 0.0008, dark);
        let glow = b.color("pale_gold");
        front(b, [-0.017, 0.017], [base, tall - 0.02], face + 0.0012, glow);
        for side in [-1.0, 1.0] {
            slab(
                b,
                [side * 0.03, base + 0.046, face + 0.001],
                [side * 0.046, base + 0.046, face + 0.0235],
                [0.0, 1.0, 0.0],
                [0.092, 0.003],
                make.top,
            );
            ball(
                b,
                [side * 0.0425, base + 0.044, face + 0.0215],
                [0.002; 3],
                0.0,
                [gold; 3],
            );
        }
    }
    // Columns, and what they hold up.
    let top = base + h;
    let out = d / 2.0 + 0.004;
    for x in [-0.142, -0.05, 0.05, 0.142] {
        if (2..=3).contains(&look) {
            b.block(
                [x, base, out],
                0.0,
                [0.0165, 0.005, 0.0165],
                post,
                Some(post),
            );
            Drum::new([x, base + 0.005, out], [0.0066, 0.0056], h - 0.012, 20).draw(b, post, None);
            for k in 0..5 {
                let a = PI * (0.1 + 0.2 * k as f32);
                let (s, c) = a.sin_cos();
                b.beam(
                    [x + 0.0065 * c, base + 0.007, out + 0.0065 * s],
                    [x + 0.0055 * c, top - 0.009, out + 0.0055 * s],
                    0.0009,
                    b.shade(post),
                );
            }
            b.block(
                [x, top - 0.007, out],
                0.0,
                [0.0165, 0.007, 0.0165],
                post,
                Some(post),
            );
        } else {
            let thick = [0.0105, 0.0095, 0.0, 0.0, 0.0085, 0.006, 0.0075][look];
            b.soft([x, base, out], 0.0, [thick, h, thick], 0.001, post, post);
        }
    }
    b.soft(
        [0.0, top, 0.002],
        0.0,
        [w + 0.014, 0.012, d + 0.014],
        0.0015,
        post,
        post,
    );
    let roof = top + 0.012;
    let badge: Point = if look <= 2 {
        // A gable with a coin in the middle.
        let (half, rise, z) = (w / 2.0 + 0.012, 0.05, d / 2.0 + 0.006);
        let ends = [[-half, roof, z], [half, roof, z], [0.0, roof + rise, z]];
        b.face(&ends, wall, [0.0, roof, -1.0]);
        let tile = b.color(["thatch_mid", "terracotta", "cloth_slate"][look]);
        for side in [-1.0, 1.0] {
            slab(
                b,
                [side * (half + 0.004), roof + 0.001, 0.002],
                [0.0, roof + rise + 0.003, 0.002],
                [0.0, 0.0, 1.0],
                [d + 0.02, 0.006],
                tile,
            );
        }
        [0.0, roof + rise * 0.36, z]
    } else if look == 3 {
        // Steps towards the sky.
        for (n, wide) in [0.2, 0.13, 0.07].into_iter().enumerate() {
            let at = [0.0, roof + 0.014 * n as f32, -0.004];
            b.soft(
                at,
                0.0,
                [wide, 0.014, d - 0.006 * n as f32],
                0.0012,
                wall,
                post,
            );
        }
        [0.0, roof + 0.022, d / 2.0 - 0.0035]
    } else {
        // A roof as thin as a sheet, with the coin standing on it.
        b.soft(
            [0.0, roof, 0.01],
            0.0,
            [w + 0.04, 0.005, d + 0.04],
            0.002,
            post,
            wall,
        );
        if look == 6 {
            let moss = b.color("cloth_moss_light");
            for n in 0..9 {
                let x = (n as f32 - 4.0) * 0.034;
                let r = 0.009 + 0.004 * (n % 3) as f32;
                ball(b, [x, roof + 0.005, 0.0], [0.02, r, 0.018], 0.0, [moss; 3]);
            }
        }
        [0.0, roof + 0.02, 0.026]
    };
    let [x, y, z] = badge;
    cylinder(
        b,
        [x, y, z - 0.002],
        [x, y, z + 0.0026],
        0.0148,
        28,
        gold,
        Some(gold),
    );
    cylinder(
        b,
        [x, y, z + 0.0026],
        [x, y, z + 0.0034],
        0.0112,
        28,
        bright,
        Some(bright),
    );
    // An ear of grain on it: the island's coin.
    b.beam(
        [x, y - 0.0075, z + 0.0042],
        [x, y + 0.007, z + 0.0042],
        0.0013,
        gold,
    );
    for n in 0..3 {
        for side in [-1.0, 1.0] {
            let low = y - 0.002 + 0.0035 * n as f32;
            b.beam(
                [x, low, z + 0.0042],
                [x + side * 0.0042, low + 0.0036, z + 0.0042],
                0.0015,
                gold,
            );
        }
    }
}
