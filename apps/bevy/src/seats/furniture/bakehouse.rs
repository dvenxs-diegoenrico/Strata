//! What grain becomes bread and beer in: hand mills and millstones, ovens, troughs and vats, and
//! what comes out of them. Each says how much there is, or whether it is at work.
use std::f32::consts::TAU;

use crate::kit::buildings::{cylinder, front, Drum};
use crate::kit::disasters::flame;
use crate::kit::shapes::{ball, tube};
use crate::kit::shops::{cask, half_ball, kettle, loaf};
use crate::scenery::{Builder, Point};

use super::tables::{legs, top};
use super::Make;

type Color = [f32; 4];

/// Loaves on a full rack, and casks in a full pile.
pub const RACK: u8 = 24;
pub const CELLAR: u8 = 6;
/// The drawings of an oven that is being made, before it is one.
pub const RISING: u8 = 4;

/// The arch of an oven's mouth, its fire inside while it is lit. `at` is the middle of the sill.
fn mouth(b: &mut Builder, at: Point, r: f32, lip: Color, lit: bool) {
    let arch = |r: f32, z: f32| {
        let mut out = vec![[at[0] + r, at[1], z], [at[0] - r, at[1], z]];
        out.extend((0..=8).map(|k| {
            let a = std::f32::consts::PI * (1.0 - k as f32 / 8.0);
            [at[0] + r * a.cos(), at[1] + r * (0.2 + a.sin()), z]
        }));
        out
    };
    let behind = [at[0], at[1], at[2] - 1.0];
    b.face(&arch(r * 1.28, at[2]), lip, behind);
    let dark = b.color("soft_black");
    b.face(&arch(r, at[2] + 0.0006), dark, behind);
    if lit {
        let (ember, gold) = (b.color("lava_hot"), b.color("pale_gold"));
        let lick = 0.72 + 0.07 * b.wave(0.2);
        b.face(&arch(r * lick, at[2] + 0.0012), ember, behind);
        b.face(&arch(r * lick * 0.5, at[2] + 0.0018), gold, behind);
    }
}

/// Steam or thin smoke that rises from something.
fn steam(b: &mut Builder, at: Point, size: f32) {
    let (up, pale) = (b.phase(), crate::surface::airy(b.color("water_foam")));
    for k in 0..3 {
        let t = (up + k as f32 / 3.0).fract();
        let r = (0.0028 + 0.0045 * t) * size * (1.0 - 0.5 * t * t);
        let on = [
            at[0] + 0.004 * size * (t * TAU).sin(),
            at[1] + 0.034 * size * t,
            at[2],
        ];
        ball(b, on, [r; 3], 0.0, [pale; 3]);
    }
}

/// An oven for bread, with its mouth to the front. `part` is how much of it there is, up to
/// `RISING`, when it is whole.
pub(super) fn oven(b: &mut Builder, make: &Make, lit: bool, part: u8) {
    let (stone, light, dark, iron) = (
        b.color("rock_mid"),
        b.color("rock_light"),
        b.color("soft_black"),
        b.color("rock_dark"),
    );
    if make.look >= 3 {
        return deck_oven(b, make, lit, part);
    }
    let (body, dome) = match make.look {
        0 => (stone, b.color("soil_light")),
        1 => (light, b.color("sand_light")),
        _ => (b.color("terracotta"), b.color("terracotta")),
    };
    // The foot, with the wood under it.
    let foot = if part == 0 { 0.012 } else { 0.026 };
    b.soft([0.0; 3], 0.0, [0.094, foot, 0.074], 0.003, body, light);
    if part == 0 {
        // The stones and the clay that are still to go up.
        for (n, (x, z)) in [(0.062, 0.03), (0.073, 0.012), (0.066, -0.008)]
            .into_iter()
            .enumerate()
        {
            b.prism([x, 0.0, z], 0.0095, 0.011, 6, stone, light, n as f32 * 0.3);
        }
        Drum::new([-0.066, 0.0, 0.02], [0.02, 0.014], 0.007, 12).draw(b, dome, None);
        Drum::new([-0.066, 0.007, 0.02], [0.014, 0.004], 0.006, 12).draw(b, dome, Some(dome));
        return;
    }
    front(b, [-0.026, 0.026], [0.003, 0.02], 0.0376, dark);
    for (n, x) in [-0.018, -0.006, 0.006, 0.018].into_iter().enumerate() {
        let y = 0.007 + 0.006 * (n % 2) as f32;
        cylinder(
            b,
            [x, y, 0.028],
            [x, y, 0.041],
            0.0046,
            10,
            make.leg,
            Some(b.color("wood_light")),
        );
    }
    // The dome goes up in rings of clay or brick, from the outside in.
    let shade = b.shade(dome);
    let rings = [(0.041, 0.0), (0.038, 0.013), (0.0315, 0.026), (0.02, 0.037)];
    let tall = [0.013, 0.013, 0.011, 0.008];
    for (n, (r, y)) in rings.into_iter().enumerate().take(usize::from(part)) {
        let next = rings.get(n + 1).map_or(0.008, |ring| ring.0);
        Drum::new([0.0, foot + y, -0.002], [r, next], tall[n], 20).draw(
            b,
            if n % 2 == 0 { dome } else { shade },
            Some(if part < RISING { dark } else { dome }),
        );
    }
    if part < RISING {
        return;
    }
    // Its mouth, on a porch that comes out of the dome, and the slab before it.
    b.soft(
        [0.0, foot, 0.03],
        0.0,
        [0.046, 0.032, 0.014],
        0.004,
        dome,
        dome,
    );
    mouth(b, [0.0, foot + 0.002, 0.0376], 0.0165, light, lit);
    b.soft(
        [0.0, foot - 0.001, 0.042],
        0.0,
        [0.06, 0.0035, 0.014],
        0.001,
        light,
        light,
    );
    // The flue: a hole over the mouth in the oldest, a chimney of the same stuff later.
    if make.look == 0 {
        b.prism(
            [0.0, foot + 0.045, -0.002],
            0.008,
            0.007,
            10,
            shade,
            dark,
            0.0,
        );
    } else {
        let wide = if make.look == 1 { 0.026 } else { 0.03 };
        b.soft(
            [0.0, foot + 0.03, -0.022],
            0.0,
            [wide, 0.088, 0.02],
            0.002,
            body,
            iron,
        );
    }
    if lit && make.look == 0 {
        steam(b, [0.0, foot + 0.054, -0.002], 1.1);
    }
}

/// An oven of steel with decks one over another, or the white shell that came after it.
fn deck_oven(b: &mut Builder, make: &Make, lit: bool, part: u8) {
    let (dark, body, glow) = (
        b.color("soft_black"),
        b.color(if make.look == 3 { "rock_light" } else { "bone" }),
        b.color("lava_hot"),
    );
    if part < RISING {
        // It comes in a crate and is put together where it will stand.
        b.soft(
            [0.0; 3],
            0.0,
            [0.082, 0.014 + 0.02 * f32::from(part), 0.06],
            0.002,
            body,
            dark,
        );
        for x in [-0.04, 0.04] {
            b.beam([x, 0.0, 0.03], [x, 0.09, 0.03], 0.004, make.leg);
        }
        return;
    }
    if make.look == 6 {
        // Round again: a white dome on a foot of wood, with a ring of light for a mouth.
        Drum::new([0.0; 3], [0.03, 0.044], 0.026, 20).draw(b, make.top, Some(make.top));
        half_ball(b, [0.0, 0.026, 0.0], [0.044, 0.044], [body, body]);
        b.soft(
            [0.0, 0.027, 0.032],
            0.0,
            [0.046, 0.03, 0.014],
            0.005,
            body,
            body,
        );
        mouth(b, [0.0, 0.03, 0.0396], 0.0155, b.color("brass"), lit);
        let steel = b.color("brass");
        cylinder(
            b,
            [0.0, 0.066, 0.0],
            [0.0, 0.118, 0.0],
            0.005,
            12,
            steel,
            Some(dark),
        );
        return;
    }
    b.soft(
        [0.0, 0.006, 0.0],
        0.0,
        [0.086, 0.094, 0.062],
        0.003,
        body,
        body,
    );
    for x in [-0.036, 0.036] {
        b.beam([x, 0.0, 0.0], [x, 0.008, 0.0], 0.008, dark);
    }
    for n in 0..3 {
        let y = 0.017 + 0.026 * n as f32;
        front(b, [-0.036, 0.036], [y, y + 0.018], 0.0318, dark);
        if lit {
            let warm = if n == 1 { b.color("pale_gold") } else { glow };
            let high = 0.0045 + 0.0015 * b.wave(n as f32 * 0.31);
            front(
                b,
                [-0.033, 0.033],
                [y + 0.003, y + 0.003 + high],
                0.0322,
                warm,
            );
        }
        b.beam(
            [-0.026, y + 0.021, 0.0345],
            [0.026, y + 0.021, 0.0345],
            0.0022,
            make.metal,
        );
    }
    let gauge = if lit { glow } else { make.metal };
    cylinder(
        b,
        [0.034, 0.095, 0.031],
        [0.034, 0.095, 0.0335],
        0.0028,
        10,
        gauge,
        Some(gauge),
    );
    if lit {
        steam(b, [-0.026, 0.152, -0.012], 0.9);
    }
    cylinder(
        b,
        [-0.026, 0.1, -0.012],
        [-0.026, 0.15, -0.012],
        0.006,
        12,
        make.metal,
        None,
    );
}

/// Two round stones on a stand, with a handle that somebody turns while it `works`.
pub(super) fn hand_mill(b: &mut Builder, make: &Make, works: bool) {
    let (stone, light, flour) = (b.color("rock_mid"), b.color("rock_light"), b.color("bone"));
    let high = 0.024;
    for k in 0..3 {
        let a = 0.5 + k as f32 * TAU / 3.0;
        b.beam(
            [0.018 * a.cos(), 0.0, 0.018 * a.sin()],
            [0.012 * a.cos(), high, 0.012 * a.sin()],
            0.0052,
            make.leg,
        );
    }
    // The tray where the flour falls, and the stones.
    Drum::new([0.0, high - 0.002, 0.0], [0.021, 0.024], 0.005, 18).draw(b, make.top, Some(flour));
    Drum::new([0.0, high + 0.003, 0.0], [0.0165, 0.0165], 0.005, 18).draw(b, stone, Some(stone));
    Drum::new([0.0, high + 0.0085, 0.0], [0.0162, 0.0158], 0.0055, 18).draw(b, light, Some(light));
    let dark = b.color("soft_black");
    Drum::new([0.0, high + 0.0138, 0.0], [0.0032, 0.0032], 0.0006, 10).draw(b, dark, Some(dark));
    let a = if works { b.phase() * TAU } else { 0.7 };
    let peg = [0.0115 * a.cos(), high + 0.0135, 0.0115 * a.sin()];
    b.beam(peg, [peg[0], peg[1] + 0.013, peg[2]], 0.0034, make.leg);
}

/// The town's stones: the hopper over them, the shaft that comes down from the wheel or from the
/// belt and turns, and the spout where the flour runs into its bin.
pub(super) fn millstones(b: &mut Builder, make: &Make, works: bool) {
    let (stone, light, grain, flour, dark) = (
        b.color("rock_mid"),
        b.color("rock_light"),
        b.color("pale_gold"),
        b.color("bone"),
        b.color("soft_black"),
    );
    let turn = if works { b.phase() * TAU } else { 0.4 };
    if make.look >= 3 {
        return rollers(b, make, works);
    }
    // The platform and the case of the stones.
    b.soft(
        [0.0; 3],
        0.0,
        [0.12, 0.018, 0.088],
        0.002,
        make.leg,
        make.top,
    );
    Drum::new([0.0, 0.018, 0.0], [0.042, 0.042], 0.011, 24).draw(b, stone, Some(stone));
    Drum::new([0.0, 0.0305, 0.0], [0.041, 0.0405], 0.012, 24).draw(b, light, Some(light));
    // The furrows of the runner, which show that it turns.
    for k in 0..8 {
        let a = turn + k as f32 * TAU / 8.0;
        b.beam(
            [0.012 * a.cos(), 0.0427, 0.012 * a.sin()],
            [0.037 * a.cos(), 0.0427, 0.037 * a.sin()],
            0.0016,
            stone,
        );
    }
    // The shaft with its lantern gear, up to the beams.
    let iron = make.metal;
    cylinder(
        b,
        [0.0, 0.042, 0.0],
        [0.0, 0.15, 0.0],
        0.0042,
        10,
        make.leg,
        None,
    );
    for y in [0.112, 0.128] {
        Drum::new([0.0, y, 0.0], [0.017, 0.017], 0.003, 18).draw(b, make.top, Some(make.top));
    }
    for k in 0..8 {
        let a = turn + k as f32 * TAU / 8.0;
        let (x, z) = (0.0142 * a.cos(), 0.0142 * a.sin());
        b.beam([x, 0.113, z], [x, 0.13, z], 0.0026, iron);
    }
    // The hopper on its frame, off to the back so the stones are seen.
    for sx in [-1.0, 1.0] {
        b.beam(
            [sx * 0.05, 0.018, -0.03],
            [sx * 0.05, 0.078, -0.03],
            0.0052,
            make.leg,
        );
    }
    b.beam(
        [-0.05, 0.062, -0.03],
        [0.05, 0.062, -0.03],
        0.0046,
        make.leg,
    );
    b.prism(
        [-0.018, 0.058, -0.022],
        0.007,
        0.006,
        4,
        make.top,
        dark,
        0.78,
    );
    Drum::new([-0.018, 0.062, -0.022], [0.009, 0.026], 0.022, 4)
        .twist(0.78)
        .draw(b, make.top, Some(grain));
    ball(
        b,
        [-0.018, 0.084, -0.022],
        [0.014, 0.005, 0.014],
        0.0,
        [grain; 3],
    );
    // The spout and the bin.
    b.beam(
        [0.036, 0.024, 0.026],
        [0.058, 0.016, 0.044],
        0.011,
        make.top,
    );
    b.soft(
        [0.066, 0.0, 0.052],
        0.0,
        [0.036, 0.016, 0.03],
        0.002,
        make.leg,
        flour,
    );
    if works {
        b.beam([0.058, 0.018, 0.046], [0.062, 0.016, 0.05], 0.007, flour);
        for k in 0..3 {
            let t = (b.phase() + k as f32 / 3.0).fract();
            let on = [0.058 + 0.004 * t, 0.018 - 0.004 * t, 0.045 + 0.005 * t];
            ball(b, on, [0.0034 - 0.001 * t; 3], 0.0, [flour; 3]);
        }
    }
    ball(
        b,
        [0.066, 0.015, 0.052],
        [0.013, 0.006, 0.01],
        0.0,
        [b.color("plaster_shadow"), flour, flour],
    );
}

/// A mill of steel rollers: the glass where the grain is seen falling, a belt and a sack on the
/// spout.
fn rollers(b: &mut Builder, make: &Make, works: bool) {
    let (body, dark, grain, flour, glass) = (
        b.color(if make.look == 3 { "rock_light" } else { "bone" }),
        b.color("soft_black"),
        b.color("pale_gold"),
        b.color("bone"),
        b.color("window_glass"),
    );
    let tint = if make.look == 3 {
        b.color("leaf_dark")
    } else {
        make.cloth
    };
    b.soft([0.0; 3], 0.0, [0.1, 0.012, 0.066], 0.002, dark, dark);
    b.soft(
        [0.0, 0.012, 0.0],
        0.0,
        [0.09, 0.058, 0.058],
        0.005,
        tint,
        tint,
    );
    front(b, [-0.034, 0.034], [0.03, 0.058], 0.0294, glass);
    // Two rollers behind the glass, and the grain that goes between them.
    let turn = if works { b.phase() * TAU } else { 0.0 };
    for (n, x) in [-0.0145, 0.0145].into_iter().enumerate() {
        cylinder(
            b,
            [x, 0.044, 0.0296],
            [x, 0.044, 0.0304],
            0.0125,
            18,
            body,
            Some(body),
        );
        let a = if n == 0 { turn } else { -turn };
        for k in 0..3 {
            let a = a + k as f32 * TAU / 3.0;
            b.beam(
                [x, 0.044, 0.0308],
                [x + 0.011 * a.cos(), 0.044 + 0.011 * a.sin(), 0.0308],
                0.0018,
                dark,
            );
        }
    }
    if works {
        for k in 0..4 {
            let t = (b.phase() + k as f32 / 4.0).fract();
            ball(
                b,
                [0.0, 0.058 - 0.026 * t, 0.031],
                [0.0016; 3],
                0.0,
                [grain; 3],
            );
        }
    }
    Drum::new([0.0, 0.07, 0.0], [0.014, 0.034], 0.028, 16).draw(b, body, Some(grain));
    // The spout to the sack.
    tube(
        b,
        &[
            ([0.044, 0.034, 0.0], 0.008),
            ([0.062, 0.032, 0.006], 0.008),
            ([0.066, 0.024, 0.01], 0.008),
        ],
        8,
        body,
    );
    let shadow = b.color("plaster_shadow");
    ball(
        b,
        [0.067, 0.012, 0.011],
        [0.0135, 0.014, 0.012],
        0.0,
        [shadow, flour, flour],
    );
}

/// The trough where dough is worked, and what waits on the board beside it.
pub(super) fn trough(b: &mut Builder, make: &Make) {
    let size = [0.12, 0.05];
    let high = super::TABLE;
    legs(b, make, size, high - 0.005);
    top(b, make, size, high - 0.005);
    let (dough, shade, flour) = (
        b.color("bone"),
        b.color("plaster_shadow"),
        b.color("water_foam"),
    );
    // Flour on the board, the big dough being worked and the small ones that rise in a row.
    b.soft(
        [-0.024, high, 0.002],
        0.1,
        [0.05, 0.0008, 0.036],
        0.0002,
        flour,
        flour,
    );
    let press = 0.0015 * b.wave(0.0);
    ball(
        b,
        [-0.024, high + 0.004, 0.0],
        [0.0145 + press, 0.0075 - press, 0.011 + press * 0.5],
        0.0,
        [shade, dough, dough],
    );
    for (n, x) in [0.014, 0.03, 0.046].into_iter().enumerate() {
        for z in [-0.011, 0.007] {
            let r = 0.0062 - 0.0004 * n as f32;
            ball(
                b,
                [x, high + 0.003, z],
                [r, 0.0042, r],
                0.0,
                [shade, dough, dough],
            );
        }
    }
    Drum::new([-0.05, high, -0.012], [0.0055, 0.0085], 0.007, 14).draw(b, make.cloth, Some(flour));
    cylinder(
        b,
        [-0.012, high + 0.0035, 0.018],
        [0.012, high + 0.0035, 0.02],
        0.0032,
        10,
        make.top,
        Some(make.leg),
    );
}

/// Shelves for bread, with so many loaves on them from the top board down.
pub(super) fn rack(b: &mut Builder, make: &Make, loaves: u8) {
    let (wide, high) = (0.096, 0.1);
    for x in [-wide / 2.0, wide / 2.0] {
        for z in [-0.011, 0.011] {
            b.beam([x, 0.0, z], [x, high, z], 0.0042, make.leg);
        }
    }
    let mut left = loaves.min(RACK);
    for board in 0..4 {
        let y = 0.082 - 0.023 * board as f32;
        b.soft(
            [0.0, y, 0.0],
            0.0,
            [wide, 0.003, 0.026],
            0.0008,
            make.top,
            make.top,
        );
        for k in 0..6 {
            if left == 0 {
                break;
            }
            left -= 1;
            let x = (k as f32 - 2.5) * 0.0152;
            loaf(b, [x, y + 0.003, 0.002 - 0.003 * (k % 2) as f32], 0.0074);
        }
    }
}

/// Where the beer is boiled: a cauldron on its fire, a copper on brick, or a tank of steel.
pub(super) fn boiler(b: &mut Builder, make: &Make, lit: bool) {
    let (iron, dark, stone, mash, copper) = (
        b.color("rock_dark"),
        b.color("soft_black"),
        b.color("rock_mid"),
        b.color("cloth_ochre"),
        b.color("brass"),
    );
    match make.look {
        0 => {
            for k in 0..10 {
                let a = k as f32 * TAU / 10.0;
                let on = [0.034 * a.cos(), 0.004, 0.034 * a.sin()];
                ball(b, on, [0.0085, 0.0065, 0.007], 0.0, [stone; 3]);
            }
            if lit {
                flame(b, [-0.008, 0.004, 0.006], 0.5, 0.0);
                flame(b, [0.01, 0.004, 0.0], 0.42, 0.5);
            }
            for k in 0..3 {
                let a = 0.5 + k as f32 * TAU / 3.0;
                let foot = [0.042 * a.cos(), 0.0, 0.042 * a.sin()];
                b.beam(foot, [0.0, 0.105, 0.0], 0.0046, make.leg);
            }
            b.beam([0.0, 0.1, 0.0], [0.0, 0.05, 0.0], 0.0018, iron);
            ball(
                b,
                [0.0, 0.037, 0.0],
                [0.026, 0.0185, 0.026],
                0.0,
                [dark, iron, iron],
            );
            Drum::new([0.0, 0.048, 0.0], [0.0225, 0.0245], 0.005, 18).draw(b, iron, Some(mash));
            if lit {
                steam(b, [0.0, 0.056, 0.004], 1.4);
            }
        }
        1 | 2 => {
            let brick = b.color("terracotta");
            b.soft([0.0; 3], 0.0, [0.076, 0.028, 0.066], 0.003, brick, stone);
            mouth(b, [0.0, 0.003, 0.0337], 0.0115, stone, lit);
            kettle(b, [0.0, 0.028, 0.0], 0.029, copper);
            if lit {
                steam(b, [0.032, 0.09, 0.0], 1.2);
            }
        }
        _ => {
            let steel = b.color(if make.look == 3 { "rock_light" } else { "bone" });
            for k in 0..3 {
                let a = 0.5 + k as f32 * TAU / 3.0;
                let (x, z) = (0.024 * a.cos(), 0.024 * a.sin());
                b.beam([x, 0.0, z], [x, 0.022, z], 0.0042, make.metal);
            }
            let metal = if make.look == 6 { copper } else { steel };
            Drum::new([0.0, 0.012, 0.0], [0.012, 0.032], 0.014, 18).draw(b, b.shade(metal), None);
            Drum::new([0.0, 0.026, 0.0], [0.032, 0.032], 0.052, 18).draw(b, metal, None);
            ball(b, [0.0, 0.078, 0.0], [0.032, 0.014, 0.032], 0.0, [metal; 3]);
            cylinder(
                b,
                [0.0, 0.056, 0.0315],
                [0.0, 0.056, 0.0335],
                0.0105,
                16,
                make.metal,
                Some(if lit { mash } else { dark }),
            );
            cylinder(
                b,
                [0.0, 0.088, 0.0],
                [0.0, 0.118, 0.0],
                0.0055,
                12,
                metal,
                Some(dark),
            );
            if lit {
                steam(b, [0.0, 0.12, 0.0], 1.1);
            }
        }
    }
}

/// An open tub where the beer works, with foam on it while there is beer in it.
pub(super) fn tub(b: &mut Builder, make: &Make, full: bool) {
    let (foam, beer, dark) = (
        b.color("water_foam"),
        b.color("cloth_ochre"),
        b.color("soft_black"),
    );
    let (wall, hoop) = if make.look == 0 {
        (b.color("terracotta"), b.color("roof_dark"))
    } else if make.look < 3 {
        (make.top, make.metal)
    } else {
        (b.color("bone"), make.metal)
    };
    Drum::new([0.0; 3], [0.027, 0.03], 0.036, 18).draw(
        b,
        wall,
        Some(if full { beer } else { dark }),
    );
    for y in [0.006, 0.026] {
        let r = 0.0275 + 0.003 * y / 0.036;
        b.prism([0.0, y, 0.0], r + 0.0012, 0.0032, 18, hoop, hoop, 0.0);
    }
    if full {
        for k in 0..9 {
            let a = k as f32 * 2.4;
            let far = 0.0065 * (k as f32).sqrt();
            let swell = 1.0 + 0.2 * b.wave(k as f32 * 0.23);
            let on = [far * a.cos(), 0.0365, far * a.sin()];
            ball(
                b,
                on,
                [0.0072 * swell, 0.0034 * swell, 0.0068],
                0.0,
                [foam; 3],
            );
        }
    }
    b.beam(
        [0.012, 0.02, -0.004],
        [0.034, 0.07, -0.012],
        0.0036,
        make.leg,
    );
}

/// So many casks, the lowest row first; jars before there were coopers.
pub(super) fn casks(b: &mut Builder, make: &Make, count: u8) {
    let places = [
        (-0.036, 0.0),
        (0.0, 0.0),
        (0.036, 0.0),
        (-0.018, 0.031),
        (0.018, 0.031),
        (0.0, 0.062),
    ];
    for (x, y) in places.into_iter().take(usize::from(count.min(CELLAR))) {
        if make.look == 0 {
            // Tall jars stand side by side, in two rows.
            let (x, z) = if y > 0.0 { (x, 0.026) } else { (x, -0.004) };
            let x = if y > 0.05 { 0.05 } else { x };
            let (clay, lid) = (b.color("terracotta"), b.color("cloth_undyed"));
            Drum::new([x, 0.0, z], [0.008, 0.0145], 0.02, 14).draw(b, clay, None);
            Drum::new([x, 0.02, z], [0.0145, 0.008], 0.012, 14).draw(b, clay, None);
            Drum::new([x, 0.032, z], [0.0095, 0.0085], 0.0035, 14).draw(b, lid, Some(lid));
            continue;
        }
        if make.look < 3 {
            // On their side, with the head to the front.
            let mut one = b.child();
            cask(&mut one, [0.0; 3], 0.017, 0.042);
            let turn = std::f32::consts::FRAC_PI_2;
            crate::kit::place(&mut b.mesh, &one.mesh, [x, y, 0.0], turn);
            continue;
        }
        let (steel, band) = (
            b.color(if make.look == 3 { "rock_light" } else { "bone" }),
            make.cloth,
        );
        let from = [x, y + 0.0155, -0.018];
        let to = [x, y + 0.0155, 0.018];
        cylinder(b, from, to, 0.0152, 16, steel, Some(b.shade(steel)));
        for z in [-0.008, 0.008] {
            let at = |dz: f32| [x, y + 0.0155, z + dz];
            cylinder(b, at(-0.0016), at(0.0016), 0.0165, 16, band, Some(band));
        }
    }
}
