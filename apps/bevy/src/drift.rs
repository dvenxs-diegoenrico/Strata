//! What the air carries over the land the eye is on: petals in spring, motes of pollen in
//! summer, leaves at harvest and snow in winter. A few dozen things that share one small shape
//! for each season and each drawing; each one's place is a pure function of the time, so nothing
//! is kept or simulated. From far away, where a leaf would be less than an art pixel, there are none.
use bevy::light::NotShadowCaster;
use bevy::prelude::*;

use crate::camera::Orbit;
use crate::kit::motion::PER_SECOND;
use crate::library::{Cast, Copy, Library};
use crate::palette::Palette;
use crate::relief::ReliefMesh;
use crate::scenery::Builder;
use crate::seasons::Season;
use crate::seats::Stage;
use crate::sim::Sim;
use crate::{ground, wind, Matte, Paints, Shown};

/// How many there are in the air at once.
const COUNT: usize = 90;
/// The side of the square of land they fall on, and how high they start.
const SPAN: f32 = 7.0;
const HIGH: f32 = 1.9;
/// From farther than this there are none.
const FAR: f32 = 15.0;
/// How many different drawings of each a loop has: a thing this small needs few.
const DRAWINGS: u32 = 4;

/// Marks what the air carries.
#[derive(Component, Clone)]
#[require(NotShadowCaster)]
pub struct Drifting;

/// How each season's falls: how fast, how far the wind takes it and how much it swings.
fn manner(season: Season) -> (f32, f32, f32) {
    match season {
        Season::Spring => (0.16, 0.30, 0.10),
        // Pollen hardly falls.
        Season::Summer => (0.03, 0.10, 0.16),
        Season::Harvest => (0.24, 0.38, 0.14),
        Season::Winter => (0.30, 0.16, 0.05),
    }
}

/// A number from 0 to 1 that is always the same for the `n`th thing.
fn chance(n: usize, salt: u32) -> f32 {
    let mut h = (n as u32 + 1).wrapping_mul(0x9E37_79B1) ^ salt.wrapping_mul(0x85EB_CA77);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    ((h ^ (h >> 15)) & 0xFFFF) as f32 / 65_535.0
}

/// Where the `n`th is at a moment: its place on the land and its height over it. The square of
/// land repeats, so moving the eye brings others into it without any jumping.
fn place(season: Season, n: usize, seconds: f32, eye: Vec2) -> Vec3 {
    let (fall, blown, swing) = manner(season);
    let fall = fall * (0.75 + 0.5 * chance(n, 3));
    let up = HIGH * (1.0 - (seconds * fall / HIGH + chance(n, 4)).fract());
    let sway = (seconds * (1.1 + chance(n, 5)) + chance(n, 6) * 6.0).sin() * swing;
    let x = chance(n, 1) * SPAN + seconds * blown * wind::TO[0] + sway;
    let z = chance(n, 2) * SPAN + seconds * blown * wind::TO[1] + sway * 0.6;
    let near = |v: f32, eye: f32| eye + (v - eye + SPAN / 2.0).rem_euclid(SPAN) - SPAN / 2.0;
    Vec3::new(near(x, eye.x), up, near(z, eye.y))
}

/// The shape of a season's, turned as it is at one of its drawings.
fn shape(season: Season, turn: u32, palette: &Palette) -> ReliefMesh {
    let mut b = Builder::new(palette);
    let (color, wide, long) = match season {
        Season::Spring => ("cloth_madder_light", 0.017, 0.021),
        Season::Summer => ("cloth_ochre_light", 0.011, 0.011),
        Season::Harvest => ("cloth_ochre_dark", 0.020, 0.030),
        Season::Winter => ("water_foam", 0.015, 0.015),
    };
    let color = b.color(color);
    let (sin, cos) = (turn as f32 * std::f32::consts::TAU / DRAWINGS as f32 + 0.5).sin_cos();
    // A lozenge that tumbles: seen flat, on edge, flat from the other side and on edge again.
    let at = |x: f32, z: f32| [x, x * sin * 0.8 + z * 0.3, z * (0.35 + 0.65 * cos.abs())];
    let points = [at(-wide, 0.0), at(0.0, long), at(wide, 0.0), at(0.0, -long)];
    crate::kit::buildings::card(&mut b, &points, crate::surface::airy(color));
    // Too thin to have a side in the shade: it takes the light as the ground under it does.
    debug_assert!(b.missing.borrow().is_empty(), "{:?}", b.missing);
    b.mesh.normals.fill([0.0, 1.0, 0.0]);
    b.mesh
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn show_drift(
    mut commands: Commands,
    sim: Res<Sim>,
    shown: Res<Shown>,
    paints: Res<Paints>,
    matte: Res<Matte>,
    time: Res<Time>,
    mut library: ResMut<Library>,
    mut meshes: ResMut<Assets<Mesh>>,
    cameras: Query<&Orbit>,
    stage: Option<Res<Stage>>,
    mut cast: Local<(Option<u32>, Cast)>,
) {
    let (Some(campaign), Some(orbit)) = (sim.world().campaign(), cameras.iter().next()) else {
        return;
    };
    let tick = (time.elapsed_secs() * PER_SECOND) as u32;
    if cast.0 == Some(tick) {
        return;
    }
    cast.0 = Some(tick);
    // Nothing falls inside a room.
    let indoors =
        stage.is_some_and(|stage| stage.is_open() && stage.set().is_some_and(|set| set.indoors));
    if indoors || orbit.distance > FAR {
        cast.1.clear(&mut commands);
        return;
    }
    let season = shown.climate.season;
    let (terrain, palette) = (campaign.terrain(), &paints.0);
    let seconds = tick as f32 / PER_SECOND;
    let copies: Vec<Copy> = (0..COUNT)
        .map(|n| {
            let mut at = place(season, n, seconds, orbit.focus.xz());
            at.y += ground::surface(terrain, at.x, at.z).max(0.0);
            // Half as many drawings a second: a thing this light turns slowly.
            let turn = (tick / 2 + n as u32) % DRAWINGS;
            let name = format!("drift/{season:?}/{turn}");
            let shape = library
                .shape(&mut meshes, &name, || shape(season, turn, palette))
                .unwrap_or_default();
            Copy::at(shape, at.to_array(), chance(n, 7) * 6.0, 1.0)
        })
        .collect();
    cast.1.show(&mut commands, &Drifting, &matte.0, copies);
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Season; 4] = [
        Season::Spring,
        Season::Summer,
        Season::Harvest,
        Season::Winter,
    ];

    #[test]
    fn what_the_air_carries_stays_over_the_land_the_eye_is_on_and_comes_down() {
        let eye = Vec2::new(12.0, -3.0);
        for season in ALL {
            for n in 0..COUNT {
                for k in 0..40 {
                    let at = place(season, n, k as f32 * 0.7, eye);
                    assert!((at.xz() - eye).abs().max_element() <= SPAN / 2.0 + 1e-3);
                    assert!((0.0..=HIGH).contains(&at.y));
                }
            }
            let falls = |n| {
                let (now, then) = (place(season, n, 1.0, eye), place(season, n, 1.1, eye));
                then.y < now.y
            };
            assert!((0..COUNT).filter(|&n| falls(n)).count() > COUNT * 9 / 10);
        }
    }

    #[test]
    fn moving_the_eye_does_not_move_what_is_in_the_air() {
        for n in 0..COUNT {
            let here = place(Season::Harvest, n, 5.0, Vec2::ZERO);
            let there = place(Season::Harvest, n, 5.0, Vec2::new(0.2, 0.0));
            let moved = (there - here).length();
            // The same leaf, or the one that stands in for it on the other side of the square.
            assert!(moved < 1e-4 || (moved - SPAN).abs() < 1e-3, "{n}: {moved}");
        }
    }

    #[test]
    fn each_season_has_its_own_small_shape_in_the_colors_of_the_palette() {
        let palette = Palette::load().unwrap();
        for season in ALL {
            for turn in 0..DRAWINGS {
                let mesh = shape(season, turn, &palette);
                assert!((1..=12).contains(&(mesh.positions.len() / 3)));
            }
        }
    }
}
