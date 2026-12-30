//! What a town keeps the hour by, one for each era: a stake and its shadow, a sundial, a bell in
//! its frame, the whistle of a works, a public clock, a board of lights and a column of them. Each
//! shows the hour it is drawn at.
use std::f32::consts::TAU;

use super::buildings::front;
use super::{Builder, Model};

/// Draws the timepiece of a look at an hour of the day.
pub(crate) fn draw(b: &mut Builder, look: u8, hour: u32) {
    match look {
        0 => gnomon(b, hour),
        1 => sundial(b, hour),
        2 => bell_tower(b),
        3 => whistle(b, hour),
        4 => public_clock(b, hour),
        5 => board(b, hour),
        _ => column(b, hour),
    }
}

/// The turn of the day round a dial: noon points away, six o'clock to each side.
fn turn(hour: u32) -> (f32, f32) {
    let angle = (hour as f32 - 12.0) / 24.0 * TAU;
    (angle.sin(), angle.cos())
}

/// A stake in a ring of stones: its shadow is the hour.
fn gnomon(b: &mut Builder, hour: u32) {
    let (stone, side, wood, shade) = (
        b.color("rock_light"),
        b.color("rock_mid"),
        b.color("wood_dark"),
        b.color("soft_black"),
    );
    for n in 0..8 {
        let a = n as f32 / 8.0 * TAU;
        let at = [a.sin() * 0.05, 0.0, a.cos() * 0.05];
        b.block(at, a, [0.014, 0.01, 0.012], side, Some(stone));
    }
    b.beam([0.0, 0.0, 0.0], [0.0, 0.07, 0.0], 0.009, wood);
    let (x, z) = turn(hour);
    b.beam(
        [0.0, 0.002, 0.0],
        [x * 0.045, 0.002, -z * 0.045],
        0.005,
        shade,
    );
}

/// A dial of stone on a pillar.
fn sundial(b: &mut Builder, hour: u32) {
    let (stone, side, brass, shade) = (
        b.color("rock_light"),
        b.color("rock_mid"),
        b.color("brass"),
        b.color("soft_black"),
    );
    b.prism([0.0; 3], 0.02, 0.008, 8, side, stone, 0.0);
    b.prism([0.0, 0.008, 0.0], 0.011, 0.04, 8, stone, stone, 0.0);
    b.prism([0.0, 0.048, 0.0], 0.03, 0.008, 12, side, stone, 0.0);
    let top = 0.057;
    let (x, z) = turn(hour);
    b.beam([0.0, top, 0.0], [x * 0.027, top, -z * 0.027], 0.004, shade);
    b.beam([0.0, top, 0.012], [0.0, top + 0.022, -0.008], 0.004, brass);
}

/// A bell under its own little roof, with the rope it is rung by.
fn bell_tower(b: &mut Builder) {
    let (post, roof, ends, brass, rope, stone) = (
        b.color("wood_dark"),
        b.color("terracotta"),
        b.color("wood_mid"),
        b.color("brass"),
        b.color("thatch_mid"),
        b.color("rock_mid"),
    );
    b.block([0.0; 3], 0.0, [0.085, 0.015, 0.06], stone, Some(stone));
    for x in [-0.033, 0.033] {
        b.beam([x, 0.015, 0.0], [x, 0.17, 0.0], 0.011, post);
    }
    b.beam([-0.038, 0.155, 0.0], [0.038, 0.155, 0.0], 0.008, ends);
    b.gable(
        [0.0, 0.17, 0.0],
        TAU / 4.0,
        [0.05, 0.0, 0.085],
        0.04,
        roof,
        ends,
    );
    b.prism([0.0, 0.115, 0.0], 0.022, 0.012, 10, brass, brass, 0.0);
    b.prism([0.0, 0.127, 0.0], 0.015, 0.022, 10, brass, brass, 0.0);
    b.beam([0.0, 0.115, 0.0], [0.006, 0.045, 0.006], 0.003, rope);
}

/// The whistle of a works on its boiler; it blows at the change of shift.
fn whistle(b: &mut Builder, hour: u32) {
    let (brick, top, iron, brass, steam) = (
        b.color("terracotta"),
        b.color("rock_mid"),
        b.color("rock_dark"),
        b.color("brass"),
        b.color("bone"),
    );
    b.block([0.0; 3], 0.0, [0.06, 0.05, 0.05], brick, Some(top));
    b.prism([0.0, 0.05, 0.0], 0.012, 0.09, 8, iron, iron, 0.0);
    b.prism([0.0, 0.14, 0.0], 0.017, 0.022, 8, brass, brass, 0.0);
    b.beam([0.012, 0.12, 0.0], [0.035, 0.11, 0.0], 0.004, iron);
    if matches!(hour, 6 | 12 | 18) {
        for (x, y, r) in [
            (0.012, 0.18, 0.014),
            (0.03, 0.2, 0.019),
            (0.056, 0.215, 0.016),
        ] {
            b.prism([x, y, 0.0], r, r * 1.3, 8, steam, steam, 0.0);
        }
    }
}

/// A clock on a post, its hands at the hour.
fn public_clock(b: &mut Builder, hour: u32) {
    let (iron, face, ink, stone) = (
        b.color("rock_dark"),
        b.color("bone"),
        b.color("ink"),
        b.color("rock_mid"),
    );
    b.prism([0.0; 3], 0.018, 0.012, 8, stone, stone, 0.0);
    b.beam([0.0, 0.0, 0.0], [0.0, 0.135, 0.0], 0.009, iron);
    b.block(
        [0.0, 0.135, 0.0],
        0.0,
        [0.072, 0.072, 0.02],
        iron,
        Some(iron),
    );
    let (z, mid) = (0.0112, 0.171);
    front(b, [-0.029, 0.029], [mid - 0.029, mid + 0.029], z, face);
    let a = (hour % 12) as f32 / 12.0 * TAU;
    let hand = [a.sin() * 0.017, mid + a.cos() * 0.017, z + 0.001];
    b.beam([0.0, mid, z + 0.001], hand, 0.004, ink);
    b.beam(
        [0.0, mid, z + 0.002],
        [0.0, mid + 0.025, z + 0.002],
        0.003,
        ink,
    );
}

/// A board on two legs that lights a bar for each hour of the half day.
fn board(b: &mut Builder, hour: u32) {
    let (metal, dark, lit, off) = (
        b.color("rock_mid"),
        b.color("soft_black"),
        b.color("pale_gold"),
        b.color("rock_dark"),
    );
    for x in [-0.04, 0.04] {
        b.beam([x, 0.0, 0.0], [x, 0.09, 0.0], 0.007, metal);
    }
    b.block(
        [0.0, 0.085, 0.0],
        0.0,
        [0.11, 0.06, 0.012],
        metal,
        Some(metal),
    );
    front(b, [-0.05, 0.05], [0.09, 0.14], 0.0068, dark);
    let bars = (hour + 11) % 12 + 1;
    for n in 0..12 {
        let x = -0.0455 + n as f32 * 0.008;
        let color = if n < bars { lit } else { off };
        front(b, [x, x + 0.005], [0.103, 0.127], 0.0076, color);
    }
}

/// A column of rings, lit up to the hour.
fn column(b: &mut Builder, hour: u32) {
    let (shell, dark, lit) = (
        b.color("bone"),
        b.color("rock_dark"),
        b.color("water_shallow"),
    );
    b.prism([0.0; 3], 0.026, 0.012, 12, shell, shell, 0.0);
    let bars = (hour + 11) % 12 + 1;
    for n in 0..12 {
        let y = 0.012 + n as f32 * 0.0135;
        let color = if n < bars { lit } else { dark };
        b.prism([0.0, y, 0.0], 0.014, 0.01, 10, color, color, 0.0);
        b.prism([0.0, y + 0.01, 0.0], 0.017, 0.0035, 10, shell, shell, 0.0);
    }
    b.prism([0.0, 0.176, 0.0], 0.012, 0.012, 10, shell, shell, 0.0);
}

macro_rules! clock {
    ($id:literal, $name:literal, $look:literal) => {
        Model {
            id: $id,
            nombre: $name,
            build: |b| draw(b, $look, 10),
        }
    };
}

pub const MODELS: &[Model] = &[
    clock!("prop_gnomon", "Estaca de sombra", 0),
    clock!("prop_sundial", "Reloj de sol", 1),
    clock!("prop_bell_tower", "Campana del pueblo", 2),
    clock!("prop_works_whistle", "Sirena de fábrica", 3),
    clock!("prop_public_clock", "Reloj público", 4),
    clock!("prop_time_board", "Panel de la hora", 5),
    clock!("prop_time_column", "Columna de la hora", 6),
];
