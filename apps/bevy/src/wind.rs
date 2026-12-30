//! The one wind of the island. Whatever the air moves asks here which way and how hard: the woods
//! lean with it, smoke, flags and leaves go where it goes, and weathercocks look it in the face.
//! The shaders (`toon.wesl`, `sky.wesl`) carry the same direction for the grass, the clouds, the
//! fog and the ripples of the water; a test holds them to it.
use std::f32::consts::PI;

use crate::scenery::Point;

/// Where it blows to, on the map: mostly east and a little south, as a unit vector (x, z).
pub const TO: [f32; 2] = [0.924, 0.382];
/// How fast a gust crosses the land, in tiles a second.
pub const SPEED: f32 = 0.85;
/// The hardest it blows, one way or the other.
pub const GUST: f32 = 1.3;
/// How fast the swell of the gusts turns, in radians a second.
const SWELL: f32 = 1.6;

/// The turn, as `kit::place` turns a model, that sets its +x with the wind.
pub fn yaw() -> f32 {
    TO[1].atan2(TO[0])
}

/// The same for what points into the wind: a weathercock.
pub fn against() -> f32 {
    yaw() + PI
}

/// The turn that sets a model's front (+z) against it: the blades of a turbine.
pub fn facing() -> f32 {
    TO[0].atan2(-TO[1])
}

/// The same on the map, a little off the wind. It blows straight across the camera a game opens
/// with, which would see every turbine edge on: a pole with no blades.
pub fn shown_facing() -> f32 {
    facing() - 35.0_f32.to_radians()
}

/// The turn that sends a plume of smoke with the wind. The kit's smoke leans off +x to the side
/// (`disasters::plume`); each chimney's a little to its own side, or a town's would be a comb.
pub fn plume(n: usize) -> f32 {
    yaw() + (0.006_f32).atan2(0.012) + 0.22 * (n as f32 * 2.4).sin()
}

/// How far along its way a place is: a gust reaches the ones with less of it first.
pub fn along(at: Point) -> f32 {
    at[0] * TO[0] + at[2] * TO[1]
}

/// How hard it blows at a moment on a place `along` its way: a swell that crosses the land with a
/// quicker flutter on top. It blows one way: between gusts things come back, and a little over.
pub fn force(seconds: f32, along: f32) -> f32 {
    let gust = (seconds - along / SPEED) * SWELL;
    0.4 + 0.65 * gust.sin() + 0.25 * (gust * 2.56 + 1.0).sin()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_stays_within_its_bounds_and_leans_one_way() {
        let mut sum = 0.0;
        for k in 0..2_000 {
            let force = force(k as f32 * 0.13, k as f32 * 0.7);
            assert!(force.abs() <= GUST + 1e-5);
            sum += force;
        }
        assert!(sum / 2_000.0 > 0.3);
    }

    #[test]
    fn a_gust_crosses_the_land_the_way_the_wind_goes() {
        for k in 0..50 {
            let (seconds, along) = (k as f32 * 0.37, k as f32 * 0.21);
            let later = force(seconds + 1.0, along + SPEED);
            assert!((force(seconds, along) - later).abs() < 1e-3);
        }
        assert!((TO[0].hypot(TO[1]) - 1.0).abs() < 1e-3);
        assert!(along([1.0, 0.0, 0.0]) > 0.0);
        // As `kit::place` turns a model: +x goes with the wind, +z of a turbine into it.
        let (s, c) = yaw().sin_cos();
        assert!((c - TO[0]).abs() + (s - TO[1]).abs() < 2e-3);
        let (s, c) = facing().sin_cos();
        assert!((-s + TO[0]).abs() + (c + TO[1]).abs() < 2e-3);
    }

    #[test]
    fn a_turbine_on_the_map_shows_its_blades_and_still_looks_into_the_wind() {
        let (s, c) = shown_facing().sin_cos();
        let front = [-s, c];
        assert!(front[0] * TO[0] + front[1] * TO[1] < -0.75);
        let eye = crate::camera::Orbit::new(bevy::math::Vec2::ONE).yaw;
        assert!(front[0] * eye.sin() + front[1] * eye.cos() > 0.7);
    }

    /// The shaders cannot read this file: they say the same numbers.
    #[test]
    fn the_shaders_blow_the_same_way() {
        let toon = include_str!("shaders/toon.wesl");
        let sky = include_str!("shaders/sky.wesl");
        let to = "const WIND: vec2<f32> = vec2(0.924, 0.382);";
        assert_eq!(TO, [0.924, 0.382]);
        assert!(toon.contains(to));
        assert!(toon.contains(&format!("const WIND_SPEED: f32 = {SPEED};")));
        assert!(toon.contains(&format!("const WIND_SWELL: f32 = {SWELL};")));
        // They move in held drawings, as many a second as every model.
        let beats = crate::kit::motion::PER_SECOND as u32;
        assert!(toon.contains(&format!("const PER_SECOND: f32 = {beats}.0;")));
        let clocks = toon.matches("globals.time").count();
        assert_eq!(clocks, 1, "one clock for all that moves in the shader");
        // Nothing drifts by the clock alone, only down the wind.
        for line in toon.lines().chain(sky.lines()) {
            let drifts = line.contains("vec2(t *") || line.contains("+ globals.time");
            assert!(!drifts, "{line}");
        }
    }
}
