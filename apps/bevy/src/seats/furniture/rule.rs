//! What a ruler has round them: the chair, the laws on the wall and the sacks of the granary.
//! Each says how things are going.
use crate::kit::buildings::{cylinder, front};
use crate::kit::shapes::{ball, tube};
use crate::scenery::Builder;

use super::Make;

/// How high the step the chair stands on is.
pub const DAIS: f32 = 0.016;
/// Sacks to a layer of the pile, from the ground up.
const LAYERS: [(usize, usize); 4] = [(4, 3), (3, 2), (2, 2), (2, 1)];
/// The sacks of a full pile.
pub const PILE: u8 = 24;

/// The chair of whoever rules, on two steps: 3 stands firm, 2 has lost a knob and is cracked,
/// 1 leans on a wedge, 0 is held up with a pole and its cloth is torn.
pub(super) fn throne(b: &mut Builder, make: &Make, firm: u8) {
    let (stone, gold, dark) = (
        b.color("rock_light"),
        b.color("brass"),
        b.color("soft_black"),
    );
    let step = if make.look == 0 { make.leg } else { stone };
    for (size, y) in [([0.15, 0.008, 0.115], 0.0), ([0.115, 0.008, 0.085], 0.008)] {
        b.soft([0.0, y, 0.004], 0.0, size, 0.0012, step, step);
    }
    // A carpet down the steps.
    let edge = b.shade(make.cloth);
    for (y, z, long) in [(DAIS, 0.03, 0.034), (0.008, 0.0535, 0.008)] {
        b.block(
            [0.0, y, z],
            0.0,
            [0.044, 0.0008, long],
            edge,
            Some(make.cloth),
        );
    }
    let lean = [0.012, 0.006, 0.0, 0.0][usize::from(firm.min(3))];
    let (half, deep, seat, high) = (0.0205, 0.017, DAIS + 0.0165, DAIS + 0.088);
    // The legs; one of a failing chair is short and stands on a wedge.
    for sx in [-1.0, 1.0] {
        for sz in [-1.0, 1.0] {
            let short = firm < 2 && sx > 0.0 && sz > 0.0;
            let foot = DAIS + if short { 0.007 } else { 0.0 };
            b.beam(
                [sx * half, foot, sz * deep],
                [sx * half, seat, sz * deep],
                0.0056,
                make.leg,
            );
            if short {
                b.soft(
                    [half, DAIS, deep],
                    0.3,
                    [0.013, 0.004, 0.01],
                    0.001,
                    stone,
                    stone,
                );
                b.soft(
                    [half, DAIS + 0.004, deep],
                    -0.2,
                    [0.009, 0.003, 0.008],
                    0.001,
                    stone,
                    stone,
                );
            }
        }
    }
    b.soft(
        [0.0, seat - 0.004, 0.0],
        0.0,
        [0.048, 0.005, 0.041],
        0.001,
        make.top,
        make.top,
    );
    b.soft(
        [0.0, seat, 0.002],
        0.0,
        [0.038, 0.0035, 0.032],
        0.0012,
        make.cloth,
        make.cloth,
    );
    // The back: two posts, a board and its cloth. It leans as the support goes.
    let z = -deep - 0.001;
    let post = |x: f32, y: f32| [x + lean * (y - seat) / (high - seat), y, z];
    for (n, x) in [-half, half].into_iter().enumerate() {
        b.beam(post(x, seat - 0.002), post(x, high), 0.0058, make.leg);
        if firm > 2 || (firm > 0 && n == 0) {
            let [px, py, pz] = post(x, high + 0.0035);
            ball(b, [px, py, pz], [0.0048, 0.0052, 0.0048], 0.0, [gold; 3]);
        }
    }
    let panel = |b: &mut Builder, [x0, x1]: [f32; 2], [y0, y1]: [f32; 2], near: f32, tone| {
        let at = |x: f32, y: f32| {
            let [px, py, pz] = post(x, y);
            [px, py, pz + near]
        };
        b.face(
            &[at(x0, y0), at(x1, y0), at(x1, y1), at(x0, y1)],
            tone,
            [0.0, y0, z - near.signum()],
        );
    };
    let (low, top) = (seat + 0.006, high - 0.003);
    panel(b, [-half, half], [low, top], 0.0022, make.top);
    panel(b, [-half, half], [low, top], -0.0022, make.leg);
    // Torn, the cloth ends at different heights.
    let cloth = 0.0135;
    if firm == 0 {
        for (n, cut) in [0.026, 0.009, 0.019].into_iter().enumerate() {
            let x = -cloth + 0.009 * n as f32;
            panel(
                b,
                [x, x + 0.009],
                [low + cut, top - 0.004],
                0.003,
                make.cloth,
            );
        }
    } else {
        panel(
            b,
            [-cloth, cloth],
            [low + 0.004, top - 0.004],
            0.003,
            make.cloth,
        );
        panel(
            b,
            [-cloth, cloth],
            [top - 0.009, top - 0.0065],
            0.0034,
            gold,
        );
        panel(
            b,
            [-0.0032, 0.0032],
            [low + 0.022, low + 0.034],
            0.0034,
            gold,
        );
    }
    // Its cracks run down the board.
    for (n, x) in [0.017, -0.0165, 0.008].into_iter().enumerate() {
        if n + usize::from(firm) < 3 {
            let mut y = top;
            let mut from = x;
            for k in 0..4 {
                let to = from + if k % 2 == 0 { 0.003 } else { -0.0038 };
                let (a, c) = (post(from, y), post(to, y - 0.01));
                b.beam(
                    [a[0], a[1], a[2] + 0.0042],
                    [c[0], c[1], c[2] + 0.0042],
                    0.0011,
                    dark,
                );
                (from, y) = (to, y - 0.01);
            }
        }
    }
    for sx in [-1.0, 1.0] {
        // An arm fell off the worst of them.
        if firm > 0 || sx < 0.0 {
            b.soft(
                [sx * half, seat + 0.017, 0.0],
                0.0,
                [0.006, 0.004, 0.038],
                0.001,
                make.top,
                make.top,
            );
            b.beam(
                [sx * half, seat, deep],
                [sx * half, seat + 0.017, deep],
                0.005,
                make.leg,
            );
        }
    }
    if firm == 0 {
        // A pole against the back is all that holds it.
        b.beam(
            [0.055, DAIS, -0.004],
            post(half, high - 0.018),
            0.005,
            make.leg,
        );
    }
}

/// The four laws on the wall, two at each side of the chair: its sign over three marks, filled
/// as far as the law goes. They are the levy, the tariff, the works and the watch.
pub(super) fn laws(b: &mut Builder, make: &Make, laws: [u8; 4]) {
    let (page, ink, gold, iron) = (
        b.color(if make.look == 0 {
            "wood_light"
        } else {
            "parchment"
        }),
        b.color("warm_charcoal"),
        b.color("brass"),
        b.color("rock_mid"),
    );
    let dim = b.color("plaster_shadow");
    for (n, (level, x)) in laws
        .into_iter()
        .zip([-0.142, -0.092, 0.092, 0.142])
        .enumerate()
    {
        b.soft(
            [x, 0.06, 0.0],
            0.0,
            [0.041, 0.062, 0.004],
            0.001,
            make.leg,
            make.leg,
        );
        front(b, [x - 0.0175, x + 0.0175], [0.0635, 0.1185], 0.0024, page);
        let y = 0.1;
        match n {
            0 => {
                // Coins, one on another.
                for (dx, dy) in [(-0.005, -0.003), (0.005, -0.003), (0.0, 0.005)] {
                    let at = [x + dx, y + dy];
                    cylinder(
                        b,
                        [at[0], at[1], 0.0026],
                        [at[0], at[1], 0.0045],
                        0.0052,
                        16,
                        gold,
                        Some(gold),
                    );
                }
            }
            1 => {
                // A merchant's scale.
                b.beam([x, y - 0.009, 0.0036], [x, y + 0.008, 0.0036], 0.0018, iron);
                b.beam(
                    [x - 0.0105, y + 0.006, 0.0036],
                    [x + 0.0105, y + 0.006, 0.0036],
                    0.0016,
                    iron,
                );
                for side in [-1.0, 1.0] {
                    let at = x + side * 0.0095;
                    b.beam(
                        [at, y + 0.006, 0.0036],
                        [at, y - 0.002, 0.0036],
                        0.0007,
                        ink,
                    );
                    b.block(
                        [at, y - 0.004, 0.0036],
                        0.0,
                        [0.0085, 0.002, 0.003],
                        gold,
                        Some(gold),
                    );
                }
            }
            2 => {
                // A hammer.
                b.beam(
                    [x - 0.007, y - 0.008, 0.0036],
                    [x + 0.004, y + 0.005, 0.0036],
                    0.0026,
                    make.leg,
                );
                b.beam(
                    [x - 0.0025, y + 0.0095, 0.004],
                    [x + 0.0095, y - 0.0005, 0.004],
                    0.0052,
                    iron,
                );
            }
            _ => {
                // A shield.
                let blue = b.color("cloth_indigo");
                let half = |grow: f32, z: f32| {
                    let w = 0.0085 + grow;
                    [
                        [x - w, y + 0.008 + grow, z],
                        [x - w, y - 0.001, z],
                        [x, y - 0.0105 - grow, z],
                        [x + w, y - 0.001, z],
                        [x + w, y + 0.008 + grow, z],
                    ]
                };
                b.face(&half(0.0014, 0.003), gold, [x, y, -1.0]);
                b.face(&half(0.0, 0.0036), blue, [x, y, -1.0]);
            }
        }
        for mark in 0..3 {
            let at = x + (mark as f32 - 1.0) * 0.0105;
            let on = mark <= level;
            let tall = 0.005 + 0.0035 * f32::from(mark);
            front(
                b,
                [at - 0.0037, at + 0.0037],
                [0.0675, 0.0675 + tall],
                0.003,
                if on { make.cloth } else { dim },
            );
        }
    }
}

/// So many sacks of grain in a pile, up to `PILE`: the higher the fewer.
pub(super) fn sacks(b: &mut Builder, count: u8) {
    let tones = [
        ["cloth_undyed_dark", "cloth_undyed", "cloth_undyed_light"],
        ["thatch_dark", "thatch_mid", "pale_gold"],
    ]
    .map(|tones| tones.map(|name| b.color(name)));
    let cord = b.color("wood_mid");
    let mut left = usize::from(count.min(PILE));
    let mut y = 0.0;
    for (wide, deep) in LAYERS {
        for k in 0..wide * deep {
            if left == 0 {
                return;
            }
            left -= 1;
            // The back of each layer is filled first, and nothing lies quite straight.
            let (row, column) = (k / wide, k % wide);
            let luck = crate::relief::scatter(k * 7 + left * 3) % 100;
            let x = (column as f32 - (wide as f32 - 1.0) / 2.0) * 0.0305;
            let z = ((row as f32) - (deep as f32 - 1.0) / 2.0) * 0.0235;
            let turn = (luck as f32 / 100.0 - 0.5) * 0.5;
            let tone = tones[usize::from(luck.is_multiple_of(4))];
            ball(
                b,
                [x, y + 0.0105, z],
                [0.0155, 0.0112, 0.0118],
                turn * 0.3,
                tone,
            );
            let neck = [x + 0.012 * turn.cos(), y + 0.0165, z + 0.006 * turn];
            tube(
                b,
                &[
                    (neck, 0.0042),
                    ([neck[0] + 0.0035, neck[1] + 0.004, neck[2]], 0.0026),
                ],
                8,
                tone[1],
            );
            b.beam(
                [neck[0], neck[1] + 0.001, neck[2] - 0.0036],
                [neck[0], neck[1] + 0.001, neck[2] + 0.0036],
                0.0015,
                cord,
            );
        }
        y += 0.0175;
    }
}
