//! Where the town brews, from pots sunk in the ground to a glass dome among the hops.
use super::super::automation::{drone, module, shell, slide_door};
use super::super::buildings::{
    card, chimney, cylinder, door, front, roof_x, side_window, window, Drum,
};
use super::super::disasters::{hearth_smoke, smoke};
use super::super::eras::{dress, green_roof, stuff};
use super::super::later::{blink, panel};
use super::super::network::glazing;
use super::super::origins::{basket, fire, pot, thatch};
use super::super::props::barrel_at;
use super::super::shapes::{ball, leafy, tube};
use super::super::{set, Builder, Point};
use super::{cask, hanging_sign, heap, kettle, ledge, mug, tank, Sold};
use std::f32::consts::TAU;

/// Hops climbing a pole: leaves all the way up, and the pale cones among them.
fn hop_pole(b: &mut Builder, foot: Point, high: f32, turn: f32) {
    let (wood, leaf, cone) = (
        b.color("wood_dark"),
        b.color("leaf_mid"),
        b.color("leaf_light"),
    );
    let top = [foot[0], foot[1] + high, foot[2]];
    b.beam(foot, top, 0.005, wood);
    let tones = [b.shade(leaf), leaf, b.tint(leaf)];
    let count = (high / 0.026) as usize;
    for n in 0..count {
        let a = turn + n as f32 * 2.1;
        let y = foot[1] + 0.02 + n as f32 * 0.026;
        let at = [foot[0] + 0.006 * a.cos(), y, foot[2] + 0.006 * a.sin()];
        leafy(b, at, [0.014, 0.017, 0.014], a, tones);
        let hang = [
            foot[0] + 0.017 * a.cos(),
            y - 0.004,
            foot[2] + 0.017 * a.sin(),
        ];
        let low = [hang[0], hang[1] - 0.006, hang[2]];
        Drum::new(low, [0.0008, 0.0045], 0.006, 6).draw(b, cone, None);
        Drum::new(hang, [0.0045, 0.0015], 0.005, 6).draw(b, cone, Some(cone));
    }
}

/// Steam off something hot, while it is hot.
fn steam(b: &mut Builder, at: Point, size: f32) {
    if b.step.is_some() {
        smoke(b, at, 2, size);
    }
}

/// Great pots up to the belly in the earth under a roof of thatch, the cauldron on its fire and
/// the barley spread on a hide to sprout.
pub(super) fn malt_shed(b: &mut Builder) {
    let (pole, clay, dark, grain, hide, iron) = (
        b.color("wood_dark"),
        b.color("terracotta"),
        b.color("soft_black"),
        b.color("pale_gold"),
        b.color("cloth_undyed"),
        b.color("rock_dark"),
    );
    let (at, size) = ([-0.05, 0.0, -0.05], [0.17, 0.1, 0.11]);
    for x in [-0.128, -0.05, 0.028] {
        for z in [-0.098, -0.002] {
            b.beam([x, 0.0, z], [x, size[1], z], 0.009, pole);
        }
    }
    // Wattle at the back, open in front.
    for n in 0..4 {
        let y = 0.012 + n as f32 * 0.022;
        for k in 0..6 {
            let (from, to) = (-0.128 + k as f32 * 0.026, -0.102 + k as f32 * 0.026);
            let out = if (n + k) % 2 == 0 { 0.004 } else { -0.004 };
            b.beam([from, y, -0.098 + out], [to, y, -0.098 - out], 0.012, pole);
        }
    }
    thatch(b, at, size, 0.095, false);
    for (n, x) in [-0.103, -0.05, 0.003].into_iter().enumerate() {
        pot(b, [x, -0.001, -0.048], 0.023, clay);
        // A lid of wood on those that are left to work.
        if n != 1 {
            Drum::new([x, 0.0425, -0.048], [0.0165, 0.0165], 0.004, 12).draw(b, pole, Some(pole));
        }
    }
    steam(b, [-0.05, 0.05, -0.048], 0.2);
    // The cauldron hangs from three poles over the fire.
    let hearth = [0.1, 0.0, 0.02];
    if b.step.is_some() {
        fire(b, hearth, 0.95);
    } else {
        Drum::new(hearth, [0.02, 0.012], 0.004, 12).draw(b, iron, Some(iron));
    }
    let peak = [hearth[0], 0.118, hearth[2]];
    for k in 0..3 {
        let a = 0.5 + k as f32 * TAU / 3.0;
        let foot = [hearth[0] + 0.05 * a.cos(), 0.0, hearth[2] + 0.05 * a.sin()];
        b.beam(foot, [peak[0], peak[1] + 0.012, peak[2]], 0.0055, pole);
    }
    b.beam(peak, [peak[0], 0.07, peak[2]], 0.0025, iron);
    let belly = [hearth[0], 0.052, hearth[2]];
    ball(b, belly, [0.027, 0.02, 0.027], 0.0, [dark, iron, iron]);
    Drum::new([belly[0], 0.064, belly[2]], [0.024, 0.026], 0.007, 14).draw(
        b,
        iron,
        Some(b.color("cloth_ochre")),
    );
    steam(b, [belly[0], 0.08, belly[2]], 0.36);
    // Barley on a hide, a rake across it, and what is ready in baskets and jars.
    b.soft(
        [-0.075, 0.0, 0.075],
        0.15,
        [0.1, 0.003, 0.06],
        0.001,
        hide,
        hide,
    );
    heap(b, [-0.09, 0.003, 0.075], 0.026, grain);
    heap(b, [-0.055, 0.003, 0.08], 0.022, b.color("thatch_mid"));
    b.beam([-0.11, 0.006, 0.108], [-0.035, 0.03, 0.05], 0.004, pole);
    basket(b, [0.0, 0.0, 0.082], 0.017, grain);
    mug(b, [0.045, 0.0, 0.085], 0.008);
    mug(b, [0.062, 0.0, 0.092], 0.0075);
}

/// Timber and plaster beside the round tower where the malt dries, under its white cowl; hops on
/// their poles, casks at the door and the mug on the sign.
pub(super) fn oast_house(b: &mut Builder) {
    let (wall, roof, ends, wood, tile, brick, white, board) = (
        b.color("parchment"),
        b.color("roof_light"),
        b.color("wood_mid"),
        b.color("wood_dark"),
        b.color("roof_dark"),
        b.color("terracotta"),
        b.color("bone"),
        b.color("cloth_moss"),
    );
    let (at, size) = ([-0.045, 0.0, 0.0], [0.19, 0.135, 0.15]);
    b.block(at, 0.0, size, wall, None);
    ledge(
        b,
        [at[0], 0.0, 0.0],
        [0.198, 0.02, 0.158],
        b.color("rock_mid"),
    );
    roof_x(b, at, size, 0.085, roof, ends);
    let z = size[2] / 2.0 + 0.003;
    let (left, right) = (at[0] - 0.09, at[0] + 0.09);
    for x in [left, -0.09, 0.0, right] {
        b.beam([x, 0.02, z], [x, size[1], z], 0.009, wood);
    }
    for y in [0.084, 0.131] {
        b.beam([left, y, z], [right, y, z], 0.009, wood);
    }
    b.beam([left, 0.086, z], [-0.09, 0.13, z], 0.007, wood);
    b.beam([right, 0.086, z], [0.0, 0.13, z], 0.007, wood);
    // A door wide enough for a cask, in two leaves.
    front(b, [-0.078, -0.012], [0.0, 0.074], z + 0.002, wood);
    for x in [-0.045, -0.076, -0.014] {
        b.beam([x, 0.002, z + 0.003], [x, 0.074, z + 0.003], 0.003, ends);
    }
    window(b, [0.022, 0.034], [0.03, 0.032], z + 0.002);
    window(b, [-0.045, 0.092], [0.034, 0.03], z + 0.002);
    side_window(b, [left - 0.008, 0.0], 0.05, [0.036, 0.034], -1.0);
    // The kiln.
    let kiln = [0.1, 0.0, -0.022];
    Drum::new(kiln, [0.054, 0.05], 0.135, 18).draw(b, brick, None);
    for y in [0.045, 0.092] {
        b.prism(
            [kiln[0], y, kiln[2]],
            0.0535,
            0.005,
            18,
            b.shade(brick),
            brick,
            0.0,
        );
    }
    Drum::new([kiln[0], 0.133, kiln[2]], [0.06, 0.016], 0.102, 18).draw(b, tile, None);
    // The cowl turns its back to the wind.
    let lean = 0.35 + 0.18 * b.wave(0.0);
    let crown = [kiln[0], 0.235, kiln[2]];
    Drum::new(crown, [0.016, 0.018], 0.014, 14).draw(b, white, Some(b.color("soft_black")));
    let tip = [
        crown[0] + 0.012 * lean.sin(),
        crown[1] + 0.052,
        crown[2] - 0.012 * lean.cos(),
    ];
    tube(
        b,
        &[
            ([crown[0], crown[1] + 0.012, crown[2]], 0.0175),
            (tip, 0.003),
        ],
        12,
        white,
    );
    b.beam(
        [tip[0], tip[1] - 0.008, tip[2]],
        [
            tip[0] + 0.036 * lean.sin(),
            tip[1] - 0.004,
            tip[2] - 0.036 * lean.cos(),
        ],
        0.003,
        wood,
    );
    let hatch = kiln[2] + 0.0535;
    front(
        b,
        [kiln[0] - 0.014, kiln[0] + 0.014],
        [0.0, 0.036],
        hatch,
        b.color("soft_black"),
    );
    if b.step.is_some() {
        front(
            b,
            [kiln[0] - 0.009, kiln[0] + 0.009],
            [0.002, 0.016 + 0.003 * b.wave(0.3)],
            hatch + 0.001,
            b.color("lava_hot"),
        );
        smoke(b, [crown[0], crown[1] + 0.03, crown[2]], 3, 0.4);
    }
    chimney(b, [-0.1, size[1], -0.03], 0.25);
    // Casks, a mug on the head of one, and the hops.
    cask(b, [0.035, 0.0, 0.115], 0.019, 0.05);
    cask(b, [0.035, 0.0, 0.153], 0.019, 0.05);
    cask(b, [0.035, 0.036, 0.134], 0.019, 0.05);
    barrel_at(b, [-0.112, 0.0, 0.105]);
    mug(b, [-0.112, 0.05, 0.105], 0.0085);
    for (n, (x, zed)) in [(0.105, 0.085), (0.14, 0.066), (0.142, 0.106)]
        .into_iter()
        .enumerate()
    {
        hop_pole(b, [x, 0.0, zed], 0.13 - 0.012 * n as f32, n as f32);
    }
    hanging_sign(
        b,
        [right - 0.004, 0.115, z + 0.012],
        Sold::Beer,
        board,
        wood,
    );
}

/// A brewhouse of brick, tall as three floors, with its kettle behind an arched window, the stack
/// at its back and the dray loaded at the door.
pub(super) fn brick_brewery(b: &mut Builder) {
    let (wall, trim, roof) = stuff(b, 2);
    let (iron, stone, glass, copper, wood) = (
        b.color("rock_dark"),
        b.color("rock_light"),
        b.color("window_glass_lo"),
        b.color("brass"),
        b.color("wood_dark"),
    );
    // The low wing with its arched windows, and the tower.
    let (low, size) = ([0.045, 0.0, -0.01], [0.19, 0.11, 0.16]);
    b.block(low, 0.0, size, wall, None);
    roof_x(b, low, size, 0.06, roof, trim);
    ledge(b, [low[0], 0.0, low[2]], [0.198, 0.013, 0.168], stone);
    let tower = [-0.092, 0.0, -0.01];
    b.block(tower, 0.0, [0.1, 0.225, 0.14], wall, Some(roof));
    for y in [0.0, 0.112, 0.208] {
        ledge(b, [tower[0], y, tower[2]], [0.108, 0.011, 0.148], stone);
    }
    for x in [-0.045, 0.0, 0.045] {
        ledge(b, [tower[0] + x, 0.219, 0.056], [0.017, 0.016, 0.017], trim);
        ledge(
            b,
            [tower[0] + x, 0.219, -0.076],
            [0.017, 0.016, 0.017],
            trim,
        );
    }
    let z = 0.0635;
    arched(b, [tower[0], 0.02, z], [0.03, 0.07], stone, glass);
    kettle(b, [tower[0], 0.022, z - 0.012], 0.021, copper);
    for y in [0.13, 0.17] {
        for x in [-0.022, 0.022] {
            arched(b, [tower[0] + x, y, z], [0.011, 0.024], stone, glass);
        }
    }
    let z = 0.0735;
    for x in [0.078, 0.114] {
        arched(b, [x, 0.03, z], [0.012, 0.044], stone, glass);
    }
    front(b, [-0.004, 0.056], [0.0, 0.08], z, wood);
    for x in [0.026, -0.002, 0.054] {
        b.beam([x, 0.0, z + 0.001], [x, 0.08, z + 0.001], 0.003, iron);
    }
    // The hoist over the door, with a sack going up.
    b.beam([0.026, 0.108, 0.0], [0.026, 0.108, 0.104], 0.007, wood);
    let load = 0.062 + 0.012 * b.wave(0.0);
    b.beam([0.026, 0.108, 0.1], [0.026, load, 0.1], 0.0022, iron);
    ball(
        b,
        [0.026, load - 0.012, 0.1],
        [0.013, 0.014, 0.012],
        0.0,
        ["cloth_undyed_dark", "cloth_undyed", "cloth_undyed_light"].map(|n| b.color(n)),
    );
    // The stack.
    let stack = [0.105, 0.0, -0.06];
    Drum::new(stack, [0.025, 0.018], 0.33, 12).draw(b, wall, Some(iron));
    for y in [0.24, 0.312] {
        b.prism([stack[0], y, stack[2]], 0.0225, 0.01, 12, trim, trim, 0.0);
    }
    // The dray: a flat bed on four wheels, with casks.
    let (dray, bed) = ([-0.075, 0.0, 0.125], b.color("cloth_moss"));
    ledge(b, [dray[0], 0.018, dray[2]], [0.11, 0.007, 0.046], bed);
    for dx in [-0.034, 0.036] {
        for dz in [-0.025, 0.025] {
            let hub = [dray[0] + dx, 0.0145, dray[2] + dz];
            cylinder(
                b,
                [hub[0], hub[1], hub[2] - 0.002],
                [hub[0], hub[1], hub[2] + 0.002],
                0.0145,
                14,
                iron,
                Some(bed),
            );
        }
    }
    b.beam(
        [dray[0] + 0.055, 0.02, dray[2]],
        [dray[0] + 0.1, 0.012, dray[2]],
        0.005,
        wood,
    );
    for (n, x) in [-0.036, -0.001, 0.034].into_iter().enumerate() {
        let dz = 0.004 * (n % 2) as f32 - 0.002;
        cask(b, [dray[0] + x, 0.025, dray[2] + dz], 0.0145, 0.032);
    }
    hanging_sign(b, [0.134, 0.096, z - 0.004], Sold::Beer, bed, iron);
    if b.step.is_some() {
        hearth_smoke(b, [stack[0], 0.336, stack[2]], 4, 0.55);
        smoke(b, [tower[0], 0.24, tower[2]], 2, 0.4);
    }
}

/// A tall window with a round head in a frame of stone: `at` is the middle of its sill.
fn arched(b: &mut Builder, at: Point, [half, high]: [f32; 2], stone: [f32; 4], glass: [f32; 4]) {
    for (grow, out, paint) in [(0.004, 0.0, stone), (0.0, 0.001, glass)] {
        let (r, z) = (half + grow, at[2] + out);
        let spring = at[1] + high - half;
        let mut points = vec![[at[0] + r, at[1] - grow, z], [at[0] - r, at[1] - grow, z]];
        for k in 0..=8 {
            let a = std::f32::consts::PI * (1.0 - k as f32 / 8.0);
            points.push([at[0] + r * a.cos(), spring + r * a.sin(), z]);
        }
        card(b, &points, paint);
    }
    let z = at[2] + 0.002;
    b.beam([at[0], at[1], z], [at[0], at[1] + high, z], 0.0024, stone);
}

/// A plant of concrete with its row of steel tanks out in the open, the pipes that join them, the
/// crates of bottles and a mug of neon over the door.
pub(super) fn tank_brewery(b: &mut Builder) {
    let (wall, trim, roof) = stuff(b, 3);
    let (steel, iron, amber, pipe) = (
        b.color("rock_light"),
        b.color("rock_dark"),
        b.color("cloth_ochre"),
        b.color("bone"),
    );
    let (at, size) = ([-0.06, 0.0, -0.04], [0.16, 0.13, 0.13]);
    b.block(at, 0.0, size, wall, Some(roof));
    for side in [-1.0, 1.0] {
        ledge(
            b,
            [at[0], size[1], at[2] + side * 0.063],
            [0.166, 0.01, 0.007],
            trim,
        );
        ledge(
            b,
            [at[0] + side * 0.079, size[1], at[2]],
            [0.007, 0.01, 0.13],
            trim,
        );
    }
    let z = at[2] + size[2] / 2.0 + 0.003;
    // A band of windows, and the kettles behind it.
    front(b, [-0.13, 0.01], [0.078, 0.11], z, b.color("window_glass"));
    for n in 0..5 {
        let x = -0.13 + n as f32 * 0.035;
        b.beam([x, 0.078, z + 0.001], [x, 0.11, z + 0.001], 0.003, trim);
    }
    // The loading door, half up, and the office door.
    front(b, [-0.125, -0.055], [0.0, 0.062], z, b.color("soft_black"));
    let lift = 0.03 + 0.006 * b.wave(0.4).max(0.0);
    front(b, [-0.125, -0.055], [lift, 0.064], z + 0.001, trim);
    for n in 1..4 {
        let y = lift + n as f32 * (0.062 - lift) / 4.0;
        b.beam([-0.125, y, z + 0.002], [-0.055, y, z + 0.002], 0.0016, iron);
    }
    door(b, [-0.018, 0.0], [0.032, 0.06], z, iron);
    // The tanks.
    for (n, (x, zed)) in [(0.055, -0.065), (0.115, -0.065), (0.055, 0.0), (0.115, 0.0)]
        .into_iter()
        .enumerate()
    {
        tank(b, [x, 0.0, zed], 0.0265, 0.185, steel, amber);
        if n < 2 {
            b.beam([x, 0.18, zed], [x, 0.18, zed + 0.065], 0.005, pipe);
        }
    }
    b.beam([0.055, 0.182, -0.033], [0.115, 0.182, -0.033], 0.005, pipe);
    b.beam([0.055, 0.182, -0.033], [0.0, 0.182, -0.033], 0.005, pipe);
    b.beam([0.0, 0.184, -0.033], [0.0, size[1], -0.033], 0.005, pipe);
    // A ladder up the near one.
    for dx in [-0.006, 0.006] {
        b.beam(
            [0.055 + dx, 0.0, 0.031],
            [0.055 + dx, 0.165, 0.028],
            0.0022,
            iron,
        );
    }
    for n in 0..9 {
        let y = 0.012 + n as f32 * 0.018;
        b.beam([0.049, y, 0.03], [0.061, y, 0.03], 0.002, iron);
    }
    // The mug on the roof, lit from behind.
    let sign = [-0.02, size[1] + 0.012, 0.0];
    b.beam([sign[0], size[1], 0.0], sign, 0.006, iron);
    mug(b, sign, 0.02);
    blink(b, [sign[0] - 0.03, sign[1] + 0.012, 0.004], 0.0);
    blink(b, [sign[0] + 0.044, sign[1] + 0.012, 0.004], 0.5);
    // Crates with their bottles.
    let (crate_, bottle) = (b.color("cloth_madder"), b.color("leaf_dark"));
    for (x, zed, y) in [
        (-0.11, 0.085, 0.0),
        (-0.11, 0.085, 0.017),
        (-0.07, 0.09, 0.0),
    ] {
        ledge(b, [x, y, zed], [0.034, 0.015, 0.024], crate_);
        for k in 0..6 {
            let on = [
                x - 0.011 + (k % 3) as f32 * 0.011,
                y + 0.012,
                zed - 0.005 + (k / 3) as f32 * 0.01,
            ];
            Drum::new(on, [0.0034, 0.0014], 0.012, 8).draw(b, bottle, Some(amber));
        }
    }
    steam(b, [-0.1, size[1] + 0.02, -0.05], 0.45);
    set(b, "prop_crate", [-0.012, 0.0, 0.095], 0.3, 0.7);
}

/// Copper behind glass, kegs by the door and long tables under a string of lights.
pub(super) fn craft_brewery(b: &mut Builder) {
    let (timber, dark, trim, copper, iron, steel) = (
        b.color("wood_mid"),
        b.color("wood_dark"),
        b.color("bone"),
        b.color("brass"),
        b.color("rock_dark"),
        b.color("rock_light"),
    );
    let (at, size) = ([0.0, 0.0, -0.045], [0.27, 0.125, 0.13]);
    // Floor, back, ends and roof; the front is all glass, so what is inside is really inside.
    ledge(b, [at[0], 0.0, at[2]], [0.27, 0.006, 0.13], steel);
    ledge(b, [at[0], 0.0, -0.107], [0.27, 0.125, 0.007], timber);
    ledge(b, [-0.132, 0.0, at[2]], [0.007, 0.125, 0.13], timber);
    b.block(
        [0.095, 0.0, at[2]],
        0.0,
        [0.08, 0.125, 0.128],
        timber,
        Some(trim),
    );
    for n in 0..7 {
        let x = 0.061 + n as f32 * 0.0115;
        b.beam([x, 0.0, 0.0205], [x, size[1], 0.0205], 0.005, dark);
    }
    ledge(b, [0.0, size[1], -0.035], [0.29, 0.008, 0.16], trim);
    for x in [-0.09, 0.0, 0.09] {
        panel(b, [x, size[1] + 0.009, 0.02], 0.08, 0.085, 0.024);
    }
    kettle(b, [-0.085, 0.006, -0.045], 0.031, copper);
    kettle(b, [-0.008, 0.006, -0.045], 0.031, copper);
    let z = 0.0205;
    for n in 0..5 {
        let x = -0.132 + n as f32 * 0.0465;
        b.beam([x, 0.0, z], [x, size[1], z], 0.0045, iron);
    }
    for y in [0.004, 0.084] {
        b.beam([-0.132, y, z], [0.054, y, z], 0.0045, iron);
    }
    glazing(b, [0.066, 0.094], [0.045, 0.085], 0.0245, 2);
    slide_door(b, 0.114, 0.0, 0.0245, [0.034, 0.074]);
    mug(b, [0.112, 0.09, 0.03], 0.0125);
    // Kegs in a pyramid.
    for (x, y) in [(-0.128, 0.0), (-0.098, 0.0), (-0.113, 0.026)] {
        Drum::new([x, y, 0.052], [0.0125, 0.0135], 0.013, 14).draw(b, steel, None);
        Drum::new([x, y + 0.013, 0.052], [0.0135, 0.0125], 0.013, 14).draw(b, steel, Some(iron));
        b.prism(
            [x, y + 0.011, 0.052],
            0.0142,
            0.003,
            14,
            copper,
            copper,
            0.0,
        );
    }
    // Two long tables with benches, and what is on them.
    for x in [-0.035, 0.062] {
        ledge(b, [x, 0.024, 0.09], [0.072, 0.004, 0.022], timber);
        for dx in [-0.028, 0.028] {
            b.beam([x + dx, 0.0, 0.081], [x + dx, 0.025, 0.099], 0.004, iron);
            b.beam([x + dx, 0.0, 0.099], [x + dx, 0.025, 0.081], 0.004, iron);
        }
        for dz in [-0.022, 0.022] {
            ledge(b, [x, 0.012, 0.09 + dz], [0.068, 0.0035, 0.009], timber);
            for dx in [-0.024, 0.024] {
                b.beam(
                    [x + dx, 0.0, 0.09 + dz],
                    [x + dx, 0.013, 0.09 + dz],
                    0.003,
                    iron,
                );
            }
        }
        mug(b, [x - 0.016, 0.028, 0.088], 0.0052);
        mug(b, [x + 0.014, 0.028, 0.093], 0.0052);
    }
    // The lights.
    for x in [-0.085, 0.112] {
        b.beam([x, 0.0, 0.118], [x, 0.092, 0.118], 0.0045, dark);
    }
    let glow = b.color("pale_gold");
    let mut last: Option<Point> = None;
    for k in 0..=10 {
        let t = k as f32 / 10.0;
        let sag = 0.018 * (1.0 - (2.0 * t - 1.0) * (2.0 * t - 1.0));
        let sway = 0.002 * b.wave(t);
        let on = [-0.085 + 0.197 * t, 0.092 - sag, 0.118 + sway];
        if let Some(before) = last {
            b.beam(before, on, 0.0016, iron);
        }
        if k % 2 == 1 {
            leafy(
                b,
                [on[0], on[1] - 0.005, on[2]],
                [0.0042; 3],
                0.0,
                [glow; 3],
            );
        }
        last = Some(on);
    }
    steam(b, [-0.046, 0.16, -0.06], 0.4);
}

/// Three clear columns where the beer works by itself, bubbles going up through it, and the
/// machine that takes the kegs away.
pub(super) fn capsule_brewery(b: &mut Builder) {
    let [white, trim, dark, light] = shell(b);
    let (amber, pale, foam) = (
        b.color("cloth_ochre"),
        b.color("pale_gold"),
        b.color("water_foam"),
    );
    module(b, [-0.085, 0.0, -0.035], [0.13, 0.1, 0.15], true);
    slide_door(b, -0.085, 0.0, 0.044, [0.036, 0.034]);
    mug(b, [-0.085, 0.1, 0.0], 0.021);
    b.soft(
        [0.07, 0.0, -0.035],
        0.0,
        [0.17, 0.02, 0.13],
        0.008,
        white,
        trim,
    );
    let run = b.phase();
    for (n, x) in [0.015, 0.07, 0.125].into_iter().enumerate() {
        let foot = [x, 0.02, -0.035];
        // How far each one has got: the last is nearly clear.
        let full = 0.115 - 0.02 * n as f32;
        Drum::new(foot, [0.0235, 0.0235], 0.012, 18).draw(b, trim, Some(dark));
        Drum::new([x, 0.032, -0.035], [0.021, 0.021], full, 18).draw(b, amber, Some(foam));
        let clear = 0.13 - full;
        Drum::new([x, 0.032 + full, -0.035], [0.0214, 0.0214], clear, 18).draw(
            b,
            b.color("window_glass"),
            None,
        );
        leafy(
            b,
            [x, 0.162, -0.035],
            [0.0245, 0.014, 0.0245],
            0.0,
            [trim, white, white],
        );
        for k in 0..5 {
            let t = (run + k as f32 / 5.0 + n as f32 * 0.21).fract();
            let a = k as f32 * 1.3 + n as f32;
            let on = [
                x + 0.0205 * (0.5 * a.sin()),
                0.034 + (full - 0.006) * t,
                -0.035 + 0.021 * (1.0 - 0.25 * a.sin() * a.sin()).sqrt(),
            ];
            let r = 0.0022 + 0.0012 * t;
            b.prism([on[0], on[1] - r, on[2]], r, r * 1.6, 7, pale, pale, 0.0);
        }
        b.beam(
            [x - 0.012, 0.024, -0.0105],
            [x + 0.012, 0.024, -0.0105],
            0.0035,
            light,
        );
    }
    tube(
        b,
        &[
            ([-0.024, 0.075, -0.05], 0.006),
            ([-0.006, 0.12, -0.05], 0.006),
            ([0.0, 0.158, -0.045], 0.006),
        ],
        8,
        white,
    );
    // The filler: a keg under the arm, one ready and one in the air.
    let keg = |b: &mut Builder, at: Point| {
        Drum::new(at, [0.0125, 0.0125], 0.024, 14).draw(b, white, Some(trim));
        b.prism(
            [at[0], at[1] + 0.01, at[2]],
            0.0131,
            0.004,
            14,
            light,
            light,
            0.0,
        );
    };
    b.soft(
        [0.055, 0.0, 0.085],
        0.0,
        [0.12, 0.014, 0.036],
        0.004,
        trim,
        dark,
    );
    keg(b, [0.015, 0.014, 0.085]);
    keg(b, [0.055, 0.014, 0.085]);
    b.beam([0.055, 0.014, 0.062], [0.055, 0.07, 0.062], 0.007, white);
    let dip = 0.048 + 0.006 * b.wave(0.0);
    b.beam([0.055, 0.068, 0.062], [0.055, 0.068, 0.088], 0.006, white);
    b.beam([0.055, 0.068, 0.085], [0.055, dip, 0.085], 0.004, amber);
    let up = [0.102, 0.128 + 0.008 * b.wave(0.3), 0.085];
    drone(b, up, 1.1);
    for dx in [-0.008, 0.008] {
        b.beam(
            [up[0] + dx, up[1], up[2]],
            [up[0] + dx, up[1] - 0.022, up[2]],
            0.0018,
            dark,
        );
    }
    keg(b, [up[0], up[1] - 0.046, up[2]]);
}

/// A copper kettle under a dome of glass, walls of hops and a pool that cools it.
pub(super) fn hop_house(b: &mut Builder) {
    let (shell, trim, wood, copper, water, stone) = (
        b.color("bone"),
        b.color("plaster_shadow"),
        b.color("wood_light"),
        b.color("brass"),
        b.color("water_shallow"),
        b.color("rock_light"),
    );
    let size = [0.16, 0.085, 0.12];
    // The house with its turf, drawn a little to the left.
    let mut house = b.child();
    house.soft([0.0; 3], 0.0, size, 0.018, shell, trim);
    green_roof(&mut house, size, 2);
    let z = size[2] / 2.0 + 0.003;
    front(
        &mut house,
        [-0.066, -0.004],
        [0.018, 0.064],
        z,
        b.color("window_glass"),
    );
    for x in [-0.045, -0.025] {
        house.beam([x, 0.018, z + 0.001], [x, 0.064, z + 0.001], 0.003, shell);
    }
    door(&mut house, [0.03, 0.0], [0.036, 0.066], z, wood);
    dress(&mut house, 6, size, 0.03);
    super::super::place(&mut b.mesh, &house.mesh, [-0.075, 0.0, -0.045], 0.0);
    // The dome: ribs and a few panes over the kettle, open to the front.
    let dome = [0.092, 0.0, -0.045];
    Drum::new(dome, [0.064, 0.062], 0.014, 20).draw(b, stone, Some(trim));
    kettle(b, [dome[0], 0.014, dome[2]], 0.029, copper);
    let r = 0.06;
    let rib = |a: f32, t: f32| -> Point {
        let lat = t * std::f32::consts::FRAC_PI_2;
        [
            dome[0] + r * lat.cos() * a.cos(),
            0.014 + r * 1.35 * lat.sin(),
            dome[2] + r * lat.cos() * a.sin(),
        ]
    };
    for k in 0..8 {
        let a = k as f32 * TAU / 8.0;
        for n in 0..5 {
            let (from, to) = (n as f32 / 5.0, (n + 1) as f32 / 5.0);
            b.beam(rib(a, from), rib(a, to), 0.0035, shell);
        }
        // Glass at the back only: the front stands open to let the steam out.
        if (4..8).contains(&k) {
            let next = (k + 1) as f32 * TAU / 8.0;
            for n in 0..4 {
                let (from, to) = (n as f32 / 5.0, (n + 1) as f32 / 5.0);
                card(
                    b,
                    &[rib(a, from), rib(next, from), rib(next, to), rib(a, to)],
                    b.color("window_glass"),
                );
            }
        }
    }
    ball(
        b,
        [dome[0], 0.098, dome[2]],
        [0.009, 0.005, 0.009],
        0.0,
        [copper; 3],
    );
    steam(b, [dome[0] + 0.02, 0.105, dome[2]], 0.34);
    // The hops along the front, on their wires.
    for n in 0..5 {
        let x = -0.14 + n as f32 * 0.034;
        hop_pole(b, [x, 0.0, 0.098], 0.095, n as f32 * 0.7);
    }
    b.beam([-0.146, 0.096, 0.098], [0.002, 0.096, 0.098], 0.003, wood);
    // The pool, and the cool jugs in it.
    b.soft(
        [0.085, 0.0, 0.082],
        0.0,
        [0.105, 0.014, 0.058],
        0.006,
        stone,
        water,
    );
    for (n, x) in [0.055, 0.083, 0.111].into_iter().enumerate() {
        Drum::new(
            [x, 0.008, 0.08 + 0.006 * (n % 2) as f32],
            [0.008, 0.0095],
            0.02,
            14,
        )
        .draw(b, copper, Some(shell));
    }
    mug(b, [0.03, 0.0, 0.082], 0.0085);
}
