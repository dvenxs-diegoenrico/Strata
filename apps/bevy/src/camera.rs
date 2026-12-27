//! One camera for every scale (Biblia de arte v2, §3): the view never cuts to a 2D map.
//!
//! Zoom is continuous. As the camera comes closer it also comes lower, from a high diorama view
//! of the whole island down to street level, and the scale ladder names where it is.
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;

/// Close enough to see a person at about 30 art pixels tall (part 4, docs/BEVY_PORT.md).
pub const MIN_DISTANCE: f32 = 1.2;
pub const MAX_DISTANCE: f32 = 180.0;
/// Looking down steeply from far away, close to the horizon up close (radians below level).
pub const FAR_PITCH: f32 = 0.96;
pub const NEAR_PITCH: f32 = 0.30;
/// The lowest the camera goes round its focus when it looks up, and the highest it looks.
pub const GROUND_PITCH: f32 = 0.07;
pub const MAX_LIFT: f32 = 1.75;
/// A narrow lens flattens perspective, like a model photographed from afar.
pub const FIELD_OF_VIEW: f32 = 0.5;

/// The v1 scale ladder, all in 3D now. "Mente" lives in the interface, not the camera.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Scale {
    Persona,
    Edificio,
    Calle,
    Pueblo,
    Region,
    Planeta,
}

impl Scale {
    /// Each scale starts at this camera distance and lasts until the next one.
    const FROM: [(f32, Scale); 6] = [
        (120.0, Scale::Planeta),
        (55.0, Scale::Region),
        (22.0, Scale::Pueblo),
        (9.0, Scale::Calle),
        (4.5, Scale::Edificio),
        (0.0, Scale::Persona),
    ];

    pub fn at(distance: f32) -> Self {
        Self::FROM
            .iter()
            .find(|(from, _)| distance >= *from)
            .map_or(Scale::Persona, |(_, scale)| *scale)
    }

    pub fn name(self) -> &'static str {
        match self {
            Scale::Planeta => "Planeta",
            Scale::Region => "Región",
            Scale::Pueblo => "Pueblo",
            Scale::Calle => "Calle",
            Scale::Edificio => "Edificio",
            Scale::Persona => "Persona",
        }
    }
}

/// How far below the horizon the camera looks at a given distance.
pub fn pitch_at(distance: f32) -> f32 {
    let distance = distance.clamp(MIN_DISTANCE, MAX_DISTANCE);
    let t = (distance / MIN_DISTANCE).ln() / (MAX_DISTANCE / MIN_DISTANCE).ln();
    NEAR_PITCH + (FAR_PITCH - NEAR_PITCH) * t.sqrt()
}

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Orbit {
    pub focus: Vec3,
    /// Turn around the focus, radians.
    pub yaw: f32,
    pub distance: f32,
    /// How far the gaze is lifted towards the sky, radians. First the camera comes down to the
    /// ground, then it looks up over its focus.
    pub lift: f32,
    /// Half the size of the map, so the focus never leaves the island.
    pub bounds: Vec2,
}

impl Orbit {
    pub fn new(bounds: Vec2) -> Self {
        Self {
            focus: Vec3::ZERO,
            yaw: -0.63,
            distance: 105.0,
            lift: 0.0,
            bounds,
        }
    }

    pub fn scale(&self) -> Scale {
        Scale::at(self.distance)
    }

    pub fn transform(&self) -> Transform {
        let steep = pitch_at(self.distance);
        let pitch = (steep - self.lift).max(GROUND_PITCH);
        let above = (self.lift - (steep - pitch)).max(0.0);
        let offset = Vec3::new(
            self.yaw.sin() * pitch.cos(),
            pitch.sin(),
            self.yaw.cos() * pitch.cos(),
        ) * self.distance;
        let mut eye =
            Transform::from_translation(self.focus + offset).looking_at(self.focus, Vec3::Y);
        if above > 0.0 {
            eye.rotate_local_x(above);
        }
        eye
    }

    /// Lifts the gaze towards the sky (positive) or back down to the island.
    pub fn look_up(&mut self, by: f32) {
        self.lift = (self.lift + by).clamp(0.0, MAX_LIFT);
    }

    /// Zoom by a number of wheel steps (positive comes closer).
    pub fn zoom(&mut self, steps: f32) {
        self.distance = (self.distance * 0.88_f32.powf(steps)).clamp(MIN_DISTANCE, MAX_DISTANCE);
    }

    /// Move the focus on the ground, in the camera's own frame (x right, y forward).
    pub fn pan(&mut self, along: Vec2) {
        let right = Vec2::new(self.yaw.cos(), -self.yaw.sin());
        let forward = Vec2::new(-self.yaw.sin(), -self.yaw.cos());
        let step = (right * along.x + forward * along.y) * self.distance * 0.6;
        let x = (self.focus.x + step.x).clamp(-self.bounds.x, self.bounds.x);
        let z = (self.focus.z + step.y).clamp(-self.bounds.y, self.bounds.y);
        self.focus = Vec3::new(x, self.focus.y, z);
    }
}

pub fn control_orbit(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    scroll: Res<AccumulatedMouseScroll>,
    mut cameras: Query<(&mut Orbit, &mut Transform)>,
) {
    let dt = time.delta_secs().min(0.1);
    let steps = match scroll.unit {
        MouseScrollUnit::Line => scroll.delta.y,
        MouseScrollUnit::Pixel => scroll.delta.y / 40.0,
    };
    let mut along = Vec2::ZERO;
    for (key, direction) in [
        (KeyCode::KeyW, Vec2::Y),
        (KeyCode::ArrowUp, Vec2::Y),
        (KeyCode::KeyS, Vec2::NEG_Y),
        (KeyCode::ArrowDown, Vec2::NEG_Y),
        (KeyCode::KeyD, Vec2::X),
        (KeyCode::ArrowRight, Vec2::X),
        (KeyCode::KeyA, Vec2::NEG_X),
        (KeyCode::ArrowLeft, Vec2::NEG_X),
    ] {
        if keys.pressed(key) {
            along += direction;
        }
    }
    for (mut orbit, mut transform) in &mut cameras {
        if buttons.pressed(MouseButton::Left) {
            orbit.yaw -= motion.delta.x * 0.006;
        }
        if buttons.pressed(MouseButton::Right) {
            orbit.look_up(motion.delta.y * 0.004);
        }
        if keys.pressed(KeyCode::PageUp) {
            orbit.look_up(dt * 0.8);
        }
        if keys.pressed(KeyCode::PageDown) {
            orbit.look_up(-dt * 0.8);
        }
        if keys.pressed(KeyCode::KeyQ) {
            orbit.yaw += dt * 1.2;
        }
        if keys.pressed(KeyCode::KeyE) {
            orbit.yaw -= dt * 1.2;
        }
        if steps != 0.0 {
            orbit.zoom(steps);
        }
        if along != Vec2::ZERO {
            orbit.pan(along.normalize() * dt);
        }
        let next = orbit.transform();
        if *transform != next {
            *transform = next;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ladder_covers_every_distance_in_order() {
        let mut last = Scale::Persona;
        let mut seen = vec![last];
        let mut d = MIN_DISTANCE;
        while d <= MAX_DISTANCE {
            let scale = Scale::at(d);
            assert!(scale >= last, "zooming out never goes down the ladder");
            if scale != last {
                seen.push(scale);
            }
            last = scale;
            d *= 1.01;
        }
        assert_eq!(seen.len(), 6, "every scale is reachable: {seen:?}");
    }

    #[test]
    fn the_camera_comes_lower_as_it_comes_closer() {
        let mut d = MIN_DISTANCE;
        let mut last = pitch_at(d);
        assert!((last - NEAR_PITCH).abs() < 1e-5);
        while d < MAX_DISTANCE {
            d *= 1.05;
            let pitch = pitch_at(d);
            assert!(pitch >= last);
            last = pitch;
        }
        assert!((pitch_at(MAX_DISTANCE) - FAR_PITCH).abs() < 1e-5);
    }

    #[test]
    fn zoom_and_pan_stay_in_bounds_and_look_at_the_focus() {
        let mut orbit = Orbit::new(Vec2::new(24.0, 20.0));
        for _ in 0..200 {
            orbit.zoom(1.0);
            orbit.pan(Vec2::new(1.0, 1.0));
        }
        assert_eq!(orbit.distance, MIN_DISTANCE);
        assert!(orbit.focus.x.abs() <= 24.0 && orbit.focus.z.abs() <= 20.0);
        orbit.zoom(-1_000.0);
        assert_eq!(orbit.distance, MAX_DISTANCE);
        let transform = orbit.transform();
        let to_focus = (orbit.focus - transform.translation).normalize();
        assert!(transform.forward().dot(to_focus) > 0.9999);
        assert!((transform.translation.distance(orbit.focus) - orbit.distance).abs() < 1e-3);
    }

    #[test]
    fn the_gaze_lifts_from_the_island_to_the_sky_and_back() {
        let mut orbit = Orbit::new(Vec2::splat(24.0));
        orbit.distance = 6.0;
        let down = orbit.transform();
        let mut last = down.forward().y;
        for _ in 0..200 {
            orbit.look_up(0.02);
            let eye = orbit.transform();
            assert!(eye.forward().y >= last - 1e-5, "it only rises");
            assert!(eye.translation.y > orbit.focus.y, "never under the ground");
            assert!((eye.translation.distance(orbit.focus) - 6.0).abs() < 1e-3);
            last = eye.forward().y;
        }
        assert_eq!(orbit.lift, MAX_LIFT);
        assert!(last > 0.8, "nearly overhead: {last}");
        orbit.look_up(-10.0);
        assert_eq!(orbit.transform(), down);
    }
}
