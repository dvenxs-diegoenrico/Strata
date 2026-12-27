//! The brass scales of the lab, one for each verdict of the question on screen: a stone for the
//! island with the usual rules, a gold weight for the one with the change. They sway while the
//! islands live; once the verdict is in, they tip as far as it is sure, and stay level when luck
//! alone could have done it.
use strata_panels::lab::Level;

use crate::kit::buildings::{cylinder, Drum};
use crate::kit::shapes::ball;
use crate::scenery::Builder;

/// Positions of the beam to each side of level.
pub const STEPS: i32 = 10;
/// How far down the beam goes at the last one, in radians.
const FULL: f32 = 0.42;
/// How much of the way each kind of verdict may go.
const LIVING: f32 = 0.55;
const CLEAR: (f32, f32) = (0.55, 1.0);
const HINT: f32 = 0.3;

/// Which way the scale leans, from -1 (the usual island weighs more) to 1 (the changed one does).
pub fn lean(level: Level, changed: u64, usual: u64) -> f32 {
    let (a, b) = (changed as f32, usual as f32);
    // Twice as much on one side is as far as it goes.
    let apart = ((a - b) / a.min(b).max(1.0)).clamp(-1.0, 1.0);
    let side = if changed == usual {
        0.0
    } else {
        apart.signum()
    };
    match level {
        Level::Waiting => apart * LIVING,
        Level::Clear => side * (CLEAR.0 + (CLEAR.1 - CLEAR.0) * apart.abs()),
        Level::Hint => side * HINT,
        Level::Same | Level::Luck => 0.0,
    }
}

/// The scale with its beam at `step` of `STEPS`: 2.9 wide, its foot at the origin.
pub fn balance(b: &mut Builder, step: i32) {
    let [brass, gold, ink, wood, stone, dish] = [
        "brass",
        "pale_gold",
        "soft_black",
        "wood_dark",
        "rock_light",
        "bone",
    ]
    .map(|name| b.color(name));
    b.block([0.0, 0.0, 0.0], 0.0, [1.5, 0.16, 0.7], wood, Some(wood));
    Drum::new([0.0, 0.16, 0.0], [0.42, 0.16], 0.16, 14).draw(b, brass, Some(gold));
    Drum::new([0.0, 0.3, 0.0], [0.1, 0.07], 1.85, 10).draw(b, brass, Some(brass));
    ball(b, [0.0, 2.3, 0.0], [0.13; 3], 0.0, [gold, brass, brass]);
    let turn = step.clamp(-STEPS, STEPS) as f32 / STEPS as f32 * FULL;
    let (s, c) = turn.sin_cos();
    let pivot = [0.0, 2.1, 0.0];
    // The hand that tells how far from level it is, against its plate.
    b.block([0.0, 1.3, 0.09], 0.0, [0.5, 0.05, 0.03], dish, Some(dish));
    b.beam(
        [0.0, 2.1, 0.14],
        [-0.72 * s, 2.1 - 0.72 * c, 0.14],
        0.055,
        ink,
    );
    // The usual island hangs on the left, the changed one on the right: it goes down when more.
    for (side, changed) in [(-1.0, false), (1.0, true)] {
        let end = [1.15 * side * c, 2.1 - 1.15 * side * s, 0.0];
        cylinder(b, pivot, end, 0.055, 8, brass, Some(gold));
        let pan = [end[0], end[1] - 1.05, 0.0];
        for (x, z) in [(-0.36, 0.0), (0.36, 0.0), (0.0, 0.3)] {
            b.beam(end, [pan[0] + x, pan[1] + 0.08, z], 0.028, ink);
        }
        Drum::new(pan, [0.26, 0.44], 0.09, 16).draw(b, brass, Some(dish));
        if changed {
            let foot = [pan[0], pan[1] + 0.09, 0.0];
            Drum::new(foot, [0.21, 0.18], 0.3, 12).draw(b, gold, Some(gold));
            let knob = [foot[0], foot[1] + 0.36, 0.0];
            ball(b, knob, [0.08; 3], 0.0, [gold, gold, brass]);
        } else {
            let middle = [pan[0], pan[1] + 0.24, 0.0];
            ball(b, middle, [0.25, 0.19, 0.22], 0.4, [stone, stone, stone]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_scale_tips_only_as_far_as_its_verdict_is_sure() {
        // More on the island with the change weighs its side down, less lifts it.
        assert!(lean(Level::Clear, 200, 100) > 0.9);
        assert!(lean(Level::Clear, 100, 104) <= -CLEAR.0);
        assert!(lean(Level::Hint, 900, 100) < lean(Level::Clear, 101, 100));
        for level in [Level::Luck, Level::Same] {
            assert_eq!(lean(level, 900, 100), 0.0, "luck does not tip a scale");
        }
        for level in [Level::Waiting, Level::Clear, Level::Hint] {
            assert_eq!(lean(level, 7, 7), 0.0);
            for (a, b) in [(0, 0), (0, 50), (50, 0), (u64::MAX, 1)] {
                assert!(lean(level, a, b).abs() <= 1.0);
            }
        }
    }
}
