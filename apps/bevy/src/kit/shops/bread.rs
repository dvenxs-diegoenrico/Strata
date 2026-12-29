//! Where the town bakes, from a dome of clay in the open to an oven in a garden.
use super::super::automation::{drone, module, shell, slide_door};
use super::super::buildings::{card, cylinder, door, front, roof_x, Drum};
use super::super::disasters::{hearth_smoke, smoke};
use super::super::eras::{dress, stuff};
use super::super::later::panel;
use super::super::network::glazing;
use super::super::origins::{basket, hide_door, log_walls, thatch};
use super::super::props::sack;
use super::super::shapes::{ball, leafy};
use super::super::{set, Builder, Point};
use super::{hanging_sign, ledge, loaf, oven_mouth, Sold};
use std::f32::consts::TAU;

/// Loaves in a row along x on something `long`.
fn row(b: &mut Builder, from: Point, long: f32, count: usize, r: f32) {
    for n in 0..count {
        let x = from[0] + long * (n as f32 + 0.5) / count as f32;
        loaf(b, [x, from[1], from[2]], r * (1.0 - 0.06 * (n % 3) as f32));
    }
}

/// The dome of an oven: half a ball as wide and as high as `size`, in rings that lean in more and
/// more, its crown of the second tone.
pub(crate) fn half_ball(
    b: &mut Builder,
    at: Point,
    [wide, high]: [f32; 2],
    [side, crown]: [[f32; 4]; 2],
) {
    let turn = |k: usize| k as f32 * TAU / 4.0 / 6.0;
    for k in 0..6 {
        let (low, up) = (turn(k), turn(k + 1));
        let on = [at[0], at[1] + high * low.sin(), at[2]];
        let tone = if k < 4 { side } else { crown };
        let rings = [wide * low.cos(), (wide * up.cos()).max(0.004)];
        Drum::new(on, rings, high * (up.sin() - low.sin()), 18).draw(b, tone, Some(tone));
    }
}

/// A shovel for bread leaning on something: its blade up, its handle on the ground.
fn peel(b: &mut Builder, foot: Point, head: Point) {
    let wood = b.color("wood_light");
    b.beam(foot, head, 0.0045, wood);
    b.block(
        [head[0], head[1] - 0.004, head[2]],
        0.0,
        [0.024, 0.032, 0.004],
        wood,
        Some(wood),
    );
}

/// A store of logs for the flour, and beside it a great dome of clay under a roof of thatch on poles.
pub(super) fn clay_oven(b: &mut Builder) {
    let (pole, knot, straw, clay, pale, stone) = (
        b.color("wood_dark"),
        b.color("thatch_dark"),
        b.color("thatch_mid"),
        b.color("soil_light"),
        b.color("sand_light"),
        b.color("rock_mid"),
    );
    let store = [-0.105, 0.0, -0.03];
    log_walls(b, store, [0.09, 0.075, 0.12]);
    thatch(b, store, [0.09, 0.075, 0.12], 0.08, true);
    hide_door(b, store[0], 0.0, 0.044, [0.036, 0.056]);
    // The oven: a ring of stones, the dome in two coats of clay and the hole at its crown.
    let at = [0.07, 0.0, -0.03];
    for k in 0..15 {
        let a = k as f32 * TAU / 15.0;
        let c = [at[0] + 0.068 * a.cos(), 0.0, at[2] + 0.068 * a.sin()];
        let tall = 0.013 + 0.003 * (k % 3) as f32;
        b.prism(c, 0.013, tall, 6, stone, stone, a);
    }
    half_ball(b, [at[0], 0.02, at[2]], [0.062, 0.064], [clay, pale]);
    Drum::new(at, [0.066, 0.062], 0.02, 18).draw(b, clay, Some(clay));
    b.prism([at[0], 0.08, at[2]], 0.012, 0.01, 8, clay, pale, 0.0);
    // The mouth comes out of the dome on a porch of clay, with a sill to rest the bread on.
    b.soft(
        [at[0], 0.0, at[2] + 0.054],
        0.0,
        [0.062, 0.05, 0.03],
        0.008,
        clay,
        pale,
    );
    oven_mouth(b, [at[0], 0.012, at[2] + 0.071], 0.018, stone);
    ledge(b, [at[0], 0.0, at[2] + 0.084], [0.07, 0.012, 0.024], stone);
    row(b, [at[0] - 0.03, 0.012, at[2] + 0.088], 0.024, 1, 0.0095);
    // The roof that keeps the rain off it.
    let posts = [(0.0, -0.11), (0.0, 0.05), (0.155, -0.11), (0.155, 0.05)];
    for (x, z) in posts {
        let top = if x > 0.1 { 0.128 } else { 0.15 };
        b.beam([x, 0.0, z], [x, top, z], 0.009, pole);
    }
    for z in [-0.11, 0.05] {
        b.beam([-0.006, 0.15, z], [0.162, 0.127, z], 0.008, pole);
    }
    for (y, paint) in [(0.0, knot), (0.009, straw)] {
        card(
            b,
            &[
                [-0.02, 0.155 + y, -0.132],
                [-0.02, 0.155 + y, 0.028],
                [0.176, 0.126 + y, 0.028],
                [0.176, 0.126 + y, -0.132],
            ],
            paint,
        );
    }
    peel(b, [0.16, 0.0, 0.068], [0.156, 0.108, 0.053]);
    set(b, "prop_logpile", [0.165, 0.0, -0.03], 1.5, 0.55);
    // Bread to cool on a board, and the grain it comes from.
    for x in [-0.02, 0.03] {
        b.beam([x, 0.0, 0.112], [x, 0.022, 0.112], 0.008, pole);
    }
    b.soft(
        [0.005, 0.022, 0.112],
        0.0,
        [0.08, 0.005, 0.03],
        0.001,
        knot,
        b.color("wood_light"),
    );
    row(b, [-0.03, 0.027, 0.112], 0.07, 3, 0.0115);
    basket(b, [-0.065, 0.0, 0.085], 0.016, b.color("pale_gold"));
    if b.step.is_some() {
        smoke(b, [at[0], 0.16, at[2]], 3, 0.5);
    }
}

/// A long house of brick: the shop with its striped awning at one end, three arched ovens in a
/// row at the other, one great stack for all of them and the handcart that takes the bread round.
pub(super) fn brick_bakery(b: &mut Builder) {
    let (wall, trim, roof) = stuff(b, 2);
    let (iron, stone, bone, cloth, glass, wood) = (
        b.color("rock_dark"),
        b.color("rock_light"),
        b.color("bone"),
        b.color("cloth_ochre"),
        b.color("window_glass_lo"),
        b.color("wood_dark"),
    );
    let size = [0.3, 0.12, 0.16];
    let z = size[2] / 2.0 + 0.004;
    b.block([0.0; 3], 0.0, size, wall, None);
    dress(b, 1, size, -0.112);
    roof_x(b, [0.0; 3], size, 0.07, roof, trim);
    door(b, [-0.112, 0.0], [0.042, 0.08], z, wood);
    // The shop window, with today's bread in two rows.
    front(b, [-0.082, 0.0], [0.024, 0.086], z, bone);
    front(b, [-0.078, -0.004], [0.028, 0.082], z + 0.001, glass);
    for y in [0.028, 0.055] {
        ledge(b, [-0.041, y, z + 0.004], [0.074, 0.003, 0.01], wood);
        row(b, [-0.076, y + 0.003, z + 0.005], 0.07, 4, 0.0088);
    }
    for n in 0..6 {
        let (from, to) = (-0.092 + n as f32 * 0.0165, -0.092 + (n + 1) as f32 * 0.0165);
        let paint = if n % 2 == 0 { cloth } else { bone };
        card(
            b,
            &[
                [from, 0.108, z],
                [to, 0.108, z],
                [to, 0.088, z + 0.036],
                [from, 0.088, z + 0.036],
            ],
            paint,
        );
        card(
            b,
            &[
                [from, 0.088, z + 0.036],
                [to, 0.088, z + 0.036],
                [(from + to) / 2.0, 0.08, z + 0.036],
            ],
            paint,
        );
    }
    // The ovens, each behind its arch.
    for x in [0.036, 0.081, 0.126] {
        oven_mouth(b, [x, 0.028, z], 0.0145, stone);
        b.block(
            [x, 0.02, z + 0.006],
            0.0,
            [0.034, 0.006, 0.014],
            stone,
            Some(stone),
        );
    }
    // The stack, banded in stone, with a crown.
    let stack = [0.09, 0.0, -0.05];
    Drum::new(stack, [0.027, 0.02], 0.31, 12).draw(b, wall, Some(iron));
    for y in [0.2, 0.25, 0.3] {
        b.prism([stack[0], y, stack[2]], 0.0245, 0.008, 12, trim, trim, 0.0);
    }
    hanging_sign(b, [0.15, 0.108, z - 0.01], Sold::Bread, cloth, iron);
    // The handcart, loaded.
    let cart = [0.075, 0.0, z + 0.052];
    b.soft(
        [cart[0], 0.017, cart[2]],
        0.0,
        [0.062, 0.02, 0.034],
        0.002,
        b.color("cloth_madder"),
        wood,
    );
    for dz in [-0.02, 0.02] {
        let hub = [cart[0] - 0.01, 0.016, cart[2] + dz];
        cylinder(
            b,
            [hub[0], hub[1], hub[2] - 0.002],
            [hub[0], hub[1], hub[2] + 0.002],
            0.016,
            14,
            iron,
            Some(stone),
        );
        b.beam(
            [cart[0] + 0.03, 0.028, cart[2] + dz * 0.6],
            [cart[0] + 0.066, 0.036, cart[2] + dz * 0.6],
            0.0035,
            wood,
        );
    }
    row(b, [cart[0] - 0.03, 0.036, cart[2] - 0.007], 0.06, 4, 0.009);
    row(b, [cart[0] - 0.026, 0.036, cart[2] + 0.009], 0.05, 3, 0.009);
    if b.step.is_some() {
        hearth_smoke(b, [stack[0], 0.314, stack[2]], 4, 0.55);
    }
}

/// The corner shop of the electric years: a round window of glass, a loaf lit up on the roof,
/// a steel flue and the van at the kerb.
pub(super) fn corner_bakery(b: &mut Builder) {
    let (wall, trim, roof) = stuff(b, 3);
    let (iron, bone, glass, low, cloth, steel) = (
        b.color("rock_dark"),
        b.color("bone"),
        b.color("window_glass"),
        b.color("window_glass_lo"),
        b.color("cloth_madder"),
        b.color("rock_light"),
    );
    let size = [0.25, 0.125, 0.16];
    let at = [0.02, 0.0, -0.01];
    b.block(at, 0.0, size, wall, Some(roof));
    let z = at[2] + size[2] / 2.0 + 0.003;
    // The rounded end: a drum of glass between two bands.
    let end = [at[0] - size[0] / 2.0, 0.0, at[2]];
    Drum::new(end, [0.08, 0.08], 0.03, 20).draw(b, wall, Some(wall));
    Drum::new([end[0], 0.03, end[2]], [0.077, 0.077], 0.058, 20).draw(b, glass, None);
    Drum::new([end[0], 0.088, end[2]], [0.084, 0.084], 0.009, 20).draw(b, cloth, Some(cloth));
    Drum::new([end[0], 0.097, end[2]], [0.08, 0.08], 0.028, 20).draw(b, wall, Some(roof));
    for k in 0..6 {
        let a = 0.75 + k as f32 * 0.42;
        let (x, zed) = (end[0] + 0.079 * a.cos(), end[2] + 0.079 * a.sin());
        b.beam([x, 0.03, zed], [x, 0.088, zed], 0.0035, bone);
    }
    // What is on show inside, against the glass.
    for k in 0..5 {
        let a = 1.0 + k as f32 * 0.42;
        let on = [end[0] + 0.082 * a.cos(), 0.032, end[2] + 0.082 * a.sin()];
        loaf(b, on, 0.0098);
    }
    // The long side: a window on the bakers, their steel ovens behind it, and the door.
    front(b, [-0.02, 0.075], [0.03, 0.088], z, low);
    for n in 0..2 {
        let x = 0.004 + n as f32 * 0.046;
        front(b, [x - 0.018, x + 0.018], [0.034, 0.078], z + 0.001, steel);
        let lit = if b.step.is_some() {
            b.color("lava_hot")
        } else {
            iron
        };
        for y in [0.04, 0.054, 0.068] {
            front(b, [x - 0.013, x + 0.013], [y, y + 0.007], z + 0.002, lit);
        }
    }
    door(b, [0.108, 0.0], [0.04, 0.082], z, iron);
    front(b, [-0.04, 0.145], [0.094, 0.103], z + 0.002, cloth);
    // The loaf on the roof.
    for dx in [-0.03, 0.03] {
        b.beam(
            [0.0 + dx, size[1], 0.03],
            [0.0 + dx, size[1] + 0.03, 0.03],
            0.004,
            iron,
        );
    }
    loaf(b, [0.0, size[1] + 0.024, 0.03], 0.036);
    // The flue.
    cylinder(
        b,
        [0.105, size[1], -0.05],
        [0.105, 0.24, -0.05],
        0.011,
        12,
        steel,
        Some(iron),
    );
    b.prism([0.105, 0.24, -0.05], 0.016, 0.006, 12, trim, trim, 0.0);
    van(b, [0.085, 0.0, z + 0.06]);
    if b.step.is_some() {
        hearth_smoke(b, [0.105, 0.25, -0.05], 2, 0.4);
    }
}

/// A delivery van with round corners, a loaf on its side.
fn van(b: &mut Builder, at: Point) {
    let (paint, band, glass, tyre, chrome) = (
        b.color("bone"),
        b.color("cloth_ochre"),
        b.color("window_glass"),
        b.color("soft_black"),
        b.color("rock_light"),
    );
    b.soft(
        [at[0] - 0.012, 0.011, at[2]],
        0.0,
        [0.088, 0.054, 0.046],
        0.009,
        paint,
        paint,
    );
    b.soft(
        [at[0] + 0.036, 0.011, at[2]],
        0.0,
        [0.04, 0.028, 0.044],
        0.008,
        paint,
        paint,
    );
    let z = at[2] + 0.0235;
    front(b, [at[0] - 0.052, at[0] + 0.028], [0.018, 0.026], z, band);
    front(b, [at[0] + 0.008, at[0] + 0.028], [0.038, 0.056], z, glass);
    loaf(b, [at[0] - 0.024, 0.032, z - 0.004], 0.0125);
    for dx in [-0.034, 0.036] {
        for dz in [-0.02, 0.02] {
            let hub = [at[0] + dx, 0.0115, at[2] + dz];
            cylinder(
                b,
                [hub[0], hub[1], hub[2] - 0.004],
                [hub[0], hub[1], hub[2] + 0.004],
                0.0115,
                14,
                tyre,
                Some(chrome),
            );
        }
    }
}

/// Bakers behind glass under a roof of panels: pale timber, a counter to the street, and tables
/// out in the sun.
pub(super) fn glass_bakery(b: &mut Builder) {
    let (timber, dark, trim, steel, leaf, cloth) = (
        b.color("wood_light"),
        b.color("wood_mid"),
        b.color("bone"),
        b.color("rock_light"),
        b.color("leaf_mid"),
        b.color("cloth_ochre"),
    );
    let size = [0.28, 0.11, 0.15];
    let at = [0.0, 0.0, -0.03];
    b.block(at, 0.0, size, timber, Some(trim));
    let z = at[2] + size[2] / 2.0 + 0.004;
    // Slats over the closed end.
    for n in 0..9 {
        let x = 0.05 + n as f32 * 0.0105;
        b.beam([x, 0.0, z], [x, size[1], z], 0.005, dark);
    }
    glazing(b, [-0.136, 0.04], [0.006, 0.09], z, 6);
    // The deck ovens and the racks, seen through it.
    for (x, wide) in [(-0.105, 0.046), (-0.052, 0.046)] {
        front(
            b,
            [x - wide / 2.0, x + wide / 2.0],
            [0.008, 0.08],
            z + 0.001,
            steel,
        );
        let lit = if b.step.is_some() {
            b.color("lava_hot")
        } else {
            b.color("soft_black")
        };
        for y in [0.018, 0.038, 0.058] {
            front(b, [x - 0.018, x + 0.018], [y, y + 0.012], z + 0.002, lit);
        }
    }
    for y in [0.02, 0.043, 0.066] {
        ledge(b, [0.008, y, z + 0.003], [0.056, 0.003, 0.008], dark);
        row(b, [-0.02, y + 0.003, z + 0.004], 0.056, 3, 0.0085);
    }
    slide_door(b, 0.098, 0.0, z + 0.003, [0.04, 0.078]);
    // A roof that flies out over the counter, with its panels.
    b.block(
        [0.0, size[1], 0.0],
        0.0,
        [0.31, 0.008, 0.235],
        trim,
        Some(trim),
    );
    for x in [-0.09, 0.0, 0.09] {
        panel(b, [x, size[1] + 0.01, 0.03], 0.078, 0.09, 0.022);
    }
    for x in [-0.148, 0.148] {
        b.beam([x, 0.0, 0.108], [x, size[1], 0.108], 0.006, dark);
    }
    cylinder(
        b,
        [-0.08, size[1], -0.09],
        [-0.08, 0.18, -0.09],
        0.009,
        12,
        steel,
        Some(b.color("soft_black")),
    );
    // Bread in steel letters: the loaf over the door.
    loaf(b, [0.098, 0.09, z + 0.004], 0.018);
    // Two tables, a stool each and a plant between them.
    for (x, turn) in [(-0.1, 0.0_f32), (-0.02, 1.0)] {
        let zed = 0.115;
        Drum::new([x, 0.0, zed], [0.009, 0.004], 0.026, 10).draw(b, dark, None);
        Drum::new([x, 0.026, zed], [0.02, 0.02], 0.003, 16).draw(b, trim, Some(trim));
        loaf(b, [x + 0.004, 0.029, zed], 0.0075);
        for side in [-1.0_f32, 1.0] {
            let (dx, dz) = (side * 0.032 * turn.cos(), side * 0.032 * turn.sin());
            Drum::new([x + dx, 0.0, zed + dz], [0.006, 0.0095], 0.017, 10).draw(
                b,
                timber,
                Some(cloth),
            );
        }
    }
    b.block(
        [0.05, 0.0, 0.112],
        0.0,
        [0.03, 0.018, 0.022],
        trim,
        Some(dark),
    );
    leafy(
        b,
        [0.05, 0.034, 0.112],
        [0.02, 0.022, 0.016],
        0.4,
        [b.shade(leaf), leaf, b.tint(leaf)],
    );
    if b.step.is_some() {
        hearth_smoke(b, [-0.08, 0.19, -0.09], 2, 0.36);
    }
}

/// White modules with the oven as a tunnel between them: the bread comes out on a belt, and a
/// flying machine takes it from there.
pub(super) fn belt_bakery(b: &mut Builder) {
    let [white, trim, dark, light] = shell(b);
    module(b, [-0.09, 0.0, -0.035], [0.13, 0.115, 0.15], true);
    module(b, [0.085, 0.0, -0.035], [0.12, 0.085, 0.15], false);
    slide_door(b, -0.09, 0.0, 0.044, [0.036, 0.034]);
    // The tunnel: a glass arch between both, its heat seen through it.
    let warm = if b.step.is_some() {
        b.color("lava_hot")
    } else {
        dark
    };
    cylinder(
        b,
        [-0.028, 0.052, -0.02],
        [0.03, 0.052, -0.02],
        0.04,
        18,
        b.color("window_glass"),
        None,
    );
    for x in [-0.026, 0.001, 0.028] {
        cylinder(
            b,
            [x - 0.002, 0.052, -0.02],
            [x + 0.002, 0.052, -0.02],
            0.0425,
            18,
            white,
            Some(white),
        );
    }
    for x in [-0.012, 0.015] {
        b.beam([x, 0.05, 0.021], [x, 0.07, 0.016], 0.006, warm);
    }
    // The belt comes out of the second module and turns to the front.
    front(b, [0.055, 0.118], [0.02, 0.05], 0.043, dark);
    b.soft(
        [0.086, 0.0, 0.086],
        0.0,
        [0.05, 0.022, 0.09],
        0.004,
        trim,
        dark,
    );
    b.beam([0.06, 0.024, 0.045], [0.06, 0.024, 0.13], 0.004, light);
    b.beam([0.112, 0.024, 0.045], [0.112, 0.024, 0.13], 0.004, light);
    let run = b.phase();
    for n in 0..4 {
        let t = (n as f32 + run) / 4.0;
        loaf(b, [0.086, 0.023, 0.048 + 0.074 * t], 0.0125);
    }
    // The one that has just been picked up, in its net.
    let lift = 0.01 * b.wave(0.0);
    let up = [0.086, 0.165 + lift, 0.1];
    drone(b, up, 1.15);
    for dx in [-0.009, 0.009] {
        b.beam(
            [up[0] + dx, up[1], up[2]],
            [up[0], up[1] - 0.034, up[2]],
            0.0018,
            dark,
        );
    }
    loaf(b, [up[0], up[1] - 0.046, up[2]], 0.0115);
    // Flour in a white silo, with a line that says how full it is, and a loaf of light.
    Drum::new([-0.13, 0.115, -0.07], [0.027, 0.027], 0.07, 16).draw(b, white, None);
    ball(
        b,
        [-0.13, 0.185, -0.07],
        [0.027, 0.013, 0.027],
        0.0,
        [white; 3],
    );
    b.beam(
        [-0.13, 0.122, -0.0425],
        [-0.13, 0.165, -0.0425],
        0.005,
        light,
    );
    loaf(b, [-0.075, 0.118, 0.0], 0.026);
    panel(b, [0.085, 0.087, 0.02], 0.1, 0.09, 0.016);
    if b.step.is_some() {
        hearth_smoke(b, [0.001, 0.1, -0.02], 2, 0.3);
    }
}

/// The last era goes back to the dome: a white oven in the middle of a garden, under an arbour
/// with wheat on its roof, and a long table where the bread is broken.
pub(super) fn garden_bakery(b: &mut Builder) {
    let (shell, trim, wood, turf, brass, stone, glass) = (
        b.color("bone"),
        b.color("plaster_shadow"),
        b.color("wood_light"),
        b.color("grass_mid"),
        b.color("brass"),
        b.color("rock_light"),
        b.color("window_glass"),
    );
    // The house: low, white, half round, its roof a field.
    let at = [-0.075, 0.0, -0.045];
    b.soft(at, 0.0, [0.17, 0.085, 0.13], 0.02, shell, trim);
    leafy(
        b,
        [at[0], 0.088, at[2]],
        [0.088, 0.016, 0.068],
        0.3,
        [b.shade(turf), turf, b.tint(turf)],
    );
    let (stalk, ear) = (b.color("thatch_mid"), b.color("pale_gold"));
    for n in 0..26 {
        let (x, zed) = (
            at[0] - 0.066 + (n % 9) as f32 * 0.0165,
            at[2] - 0.036 + (n / 9) as f32 * 0.034 + 0.006 * (n % 2) as f32,
        );
        let bend = 0.004 * b.wave(n as f32 * 0.13);
        let top = [x + bend, 0.128 + 0.004 * (n % 3) as f32, zed];
        b.beam([x, 0.096, zed], top, 0.0024, stalk);
        let low = [top[0], top[1] - 0.006, top[2]];
        Drum::new(low, [0.0024, 0.0036], 0.006, 5).draw(b, ear, None);
        Drum::new(top, [0.0036, 0.0006], 0.008, 5).draw(b, ear, None);
    }
    let z = at[2] + 0.068;
    front(b, [-0.145, -0.068], [0.02, 0.066], z, glass);
    for x in [-0.12, -0.094] {
        b.beam([x, 0.02, z + 0.001], [x, 0.066, z + 0.001], 0.003, shell);
    }
    door(b, [-0.035, 0.0], [0.036, 0.066], z, wood);
    // The oven, with its crown of brass and mosaic round the mouth.
    let dome = [0.085, 0.0, -0.05];
    Drum::new(dome, [0.063, 0.06], 0.02, 20).draw(b, stone, Some(stone));
    half_ball(b, [dome[0], 0.02, dome[2]], [0.058, 0.058], [shell, shell]);
    b.soft(
        [dome[0], 0.0, dome[2] + 0.052],
        0.0,
        [0.056, 0.05, 0.026],
        0.008,
        shell,
        shell,
    );
    oven_mouth(b, [dome[0], 0.014, dome[2] + 0.067], 0.016, brass);
    cylinder(
        b,
        [dome[0], 0.07, dome[2]],
        [dome[0], 0.17, dome[2]],
        0.0085,
        14,
        brass,
        Some(b.color("soft_black")),
    );
    b.prism(
        [dome[0], 0.17, dome[2]],
        0.013,
        0.005,
        14,
        brass,
        brass,
        0.0,
    );
    peel(b, [0.15, 0.0, -0.02], [0.139, 0.088, -0.038]);
    // The arbour: slender hoops of wood over the table, with a vine on them.
    let leaf = b.color("leaf_mid");
    for x in [-0.08, 0.0, 0.08] {
        for dz in [0.05, 0.125] {
            b.beam([x, 0.0, dz], [x, 0.092, dz], 0.005, wood);
        }
        b.beam([x, 0.092, 0.045], [x, 0.092, 0.132], 0.005, wood);
    }
    for dz in [0.05, 0.088, 0.125] {
        b.beam([-0.088, 0.096, dz], [0.088, 0.096, dz], 0.004, wood);
    }
    for (n, x) in [-0.07, -0.03, 0.014, 0.058].into_iter().enumerate() {
        leafy(
            b,
            [x, 0.101, 0.07 + 0.03 * (n % 2) as f32],
            [0.027, 0.011, 0.024],
            n as f32,
            [b.shade(leaf), leaf, b.tint(leaf)],
        );
    }
    b.soft(
        [0.0, 0.026, 0.088],
        0.0,
        [0.15, 0.005, 0.034],
        0.0015,
        wood,
        wood,
    );
    for x in [-0.05, 0.05] {
        Drum::new([x, 0.0, 0.088], [0.011, 0.006], 0.026, 12).draw(b, shell, None);
    }
    for dz in [-0.03, 0.03] {
        ledge(b, [0.0, 0.0, 0.088 + dz], [0.13, 0.015, 0.012], stone);
    }
    row(b, [-0.06, 0.031, 0.088], 0.12, 5, 0.0105);
    if b.step.is_some() {
        hearth_smoke(b, [dome[0], 0.18, dome[2]], 2, 0.34);
    }
    // Flour from the mill.
    let tones = ["cloth_undyed_dark", "cloth_undyed", "cloth_undyed_light"].map(|n| b.color(n));
    sack(b, [0.025, 0.0, -0.02], 0.3, [0.018, 0.026, 0.016], tones);
}
