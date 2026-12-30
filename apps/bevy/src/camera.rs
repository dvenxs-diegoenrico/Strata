//! One camera for every scale (Biblia de arte v2, §3): the view never cuts to a 2D map.
//!
//! Zoom is continuous. As the camera comes closer it also comes lower, from a high diorama view
//! of the whole island down to street level, and the scale ladder names where it is.
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;
use bevy::ui::{ComputedNode, UiGlobalTransform};
use bevy::window::PrimaryWindow;

use crate::game::TourRoot;
use crate::panels::Paper;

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

/// The nearest a game opens to its island.
const OPENING: f32 = 90.0;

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

    /// The view a game opens on: high over the island, with every one of these places in it. A
    /// seed can put its people anywhere on the map, and its middle can be open sea.
    pub fn over(bounds: Vec2, places: &[Vec3]) -> Self {
        let mut orbit = Self::new(bounds);
        if places.is_empty() {
            return orbit;
        }
        // The middle of them as the camera sees them: across the screen and away from it.
        let (across, away) = (
            Vec2::from_angle(-orbit.yaw),
            Vec2::from_angle(-orbit.yaw).perp(),
        );
        let middle = |axis: Vec2| {
            let along = places.iter().map(|place| place.xz().dot(axis));
            let (low, high) = along.fold((f32::MAX, f32::MIN), |(low, high), at| {
                (low.min(at), high.max(at))
            });
            (low + high) / 2.0
        };
        let focus = across * middle(across) + away * middle(away);
        orbit.focus = Vec3::new(focus.x, 0.0, focus.y);
        orbit.distance = OPENING;
        loop {
            // What is near looks bigger than what is far, so the middle of the ground is not the
            // middle of the picture until the view has moved a little.
            for _ in 0..4 {
                let seen = places.iter().map(|&place| orbit.seen(place).y);
                let (low, high) = seen.fold((f32::MAX, f32::MIN), |(low, high), at| {
                    (low.min(at), high.max(at))
                });
                let step = away * -(low + high) / 2.0 * orbit.distance;
                orbit.focus += Vec3::new(step.x, 0.0, step.y);
            }
            if orbit.distance >= MAX_DISTANCE || places.iter().all(|&place| orbit.holds(place)) {
                return orbit;
            }
            orbit.distance = (orbit.distance * 1.05).min(MAX_DISTANCE);
        }
    }

    /// Where a place shows, across and up from the middle of the picture, for each unit away.
    fn seen(&self, place: Vec3) -> Vec2 {
        let at = self
            .transform()
            .to_matrix()
            .inverse()
            .transform_point3(place);
        at.xy() / (-at.z).max(1e-3)
    }

    /// Whether a place is well inside a view a little wider than it is tall.
    fn holds(&self, place: Vec3) -> bool {
        let (at, tall) = (self.seen(place).abs(), (FIELD_OF_VIEW / 2.0).tan() * 0.85);
        at.y < tall && at.x < tall * 1.4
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

/// The interface over the island that a drag must not start on: a docked panel, the guide's card.
type Covers<'w, 's> = Query<
    'w,
    's,
    (&'static ComputedNode, &'static UiGlobalTransform),
    Or<(With<Paper>, With<TourRoot>)>,
>;

#[allow(clippy::too_many_arguments)]
pub fn control_orbit(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    scroll: Res<AccumulatedMouseScroll>,
    windows: Query<&Window, With<PrimaryWindow>>,
    covers: Covers,
    mut grabbed: Local<bool>,
    mut cameras: Query<(&mut Orbit, &mut Transform)>,
) {
    // A drag moves the camera only when it starts on the island, so pressing a button on a panel
    // or on the guide's card doesn't swing the view.
    let drags = [MouseButton::Left, MouseButton::Right];
    if buttons.any_just_pressed(drags) {
        let cursor = windows
            .iter()
            .next()
            .and_then(Window::physical_cursor_position);
        *grabbed = cursor.is_some_and(|cursor| {
            !covers
                .iter()
                .any(|(node, transform)| node.contains_point(*transform, cursor))
        });
    }
    if !buttons.any_pressed(drags) {
        *grabbed = false;
    }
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
        if *grabbed && buttons.pressed(MouseButton::Left) {
            orbit.yaw -= motion.delta.x * 0.006;
        }
        if *grabbed && buttons.pressed(MouseButton::Right) {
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

    /// How far a left drag turns the camera when it starts at `from`, with a panel over the
    /// window's first 200 pixels.
    fn drag_from(from: Vec2) -> f32 {
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<AccumulatedMouseMotion>()
            .init_resource::<AccumulatedMouseScroll>()
            .add_systems(Update, control_orbit);
        let mut window = Window::default();
        window.set_cursor_position(Some(from));
        app.world_mut().spawn((window, PrimaryWindow));
        app.world_mut().spawn((
            Paper,
            ComputedNode {
                size: Vec2::splat(200.0),
                ..default()
            },
            UiGlobalTransform::from_translation(Vec2::splat(100.0)),
        ));
        let orbit = Orbit::new(Vec2::splat(50.0));
        let before = orbit.yaw;
        let camera = app.world_mut().spawn((orbit, Transform::default())).id();
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        app.world_mut()
            .resource_mut::<AccumulatedMouseMotion>()
            .delta = Vec2::new(50.0, 0.0);
        app.update();
        app.world().get::<Orbit>(camera).unwrap().yaw - before
    }

    #[test]
    fn a_drag_that_starts_on_a_panel_leaves_the_camera_still() {
        assert_eq!(drag_from(Vec2::new(50.0, 50.0)), 0.0);
        assert!(drag_from(Vec2::new(400.0, 300.0)).abs() > 0.1);
    }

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

    /// On island 7 the middle of the map is open sea, and the towns were half out of the view.
    #[test]
    fn a_game_opens_with_every_town_in_view_on_any_island() {
        for seed in 0..100 {
            let terrain = strata_sim::terrain::Terrain::watersheds(seed);
            let orbit = crate::opening(&terrain);
            let (width, height) = (orbit.bounds.x, orbit.bounds.y);
            assert!(orbit.focus.x.abs() <= width && orbit.focus.z.abs() <= height);
            // Inside the window the game opens with, 1280 by 864.
            let tall = (FIELD_OF_VIEW / 2.0).tan();
            for place in crate::sites(&terrain) {
                let at = orbit.seen(place).abs();
                let inside = at.y < tall && at.x < tall * 1280.0 / 864.0;
                assert!(inside, "seed {seed}: {place} at {at} from {orbit:?}");
            }
        }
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
