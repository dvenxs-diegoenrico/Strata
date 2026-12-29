//! Fingers on a tablet. The game is made for a pointer: a finger moves it and presses where it
//! lands, dragging it turns the camera, two fingers bring the island closer or slide it.
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit};
use bevy::input::touch::{Touch, Touches};
use bevy::input::InputSystems;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::camera::{Orbit, FIELD_OF_VIEW};
use crate::game;

/// How far two fingers slid the island this frame, in pixels.
#[derive(Resource, Default)]
struct Slide(Vec2);

pub struct TouchPlugin;

impl Plugin for TouchPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(Pointing).add_systems(
            Update,
            slide_island
                .run_if(game::free_view)
                .before(crate::keep_focus_on_ground),
        );
    }
}

/// The fingers as a pointer, and nothing of the island.
pub struct Pointing;

impl Plugin for Pointing {
    fn build(&self, app: &mut App) {
        app.init_resource::<Slide>()
            .add_systems(PreUpdate, point_with_fingers.after(InputSystems));
    }
}

/// Wheel steps, in the pixels a trackpad would send, that zoom as much as the fingers opened.
fn pinch(before: f32, now: f32) -> f32 {
    if before < 1.0 || now < 1.0 {
        return 0.0;
    }
    (now / before).ln() / -(0.88_f32.ln()) * 40.0
}

fn point_with_fingers(
    touches: Res<Touches>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    mut buttons: ResMut<ButtonInput<MouseButton>>,
    mut motion: ResMut<AccumulatedMouseMotion>,
    mut scroll: ResMut<AccumulatedMouseScroll>,
    mut slide: ResMut<Slide>,
    mut touching: Local<bool>,
) {
    slide.0 = Vec2::ZERO;
    let mut fingers: Vec<&Touch> = touches.iter().collect();
    fingers.sort_by_key(|touch| touch.id());
    // Without marking the window as changed: Bevy would try to move the real pointer there.
    let mut point = |at: Option<Vec2>| {
        for mut window in &mut windows {
            window.bypass_change_detection().set_cursor_position(at);
        }
    };
    match fingers[..] {
        [] => {
            // A quick tap can end in the frame it began: it still presses once.
            let tap = touches
                .iter_just_released()
                .find(|touch| touches.just_pressed(touch.id()));
            if let Some(tap) = tap.filter(|_| !*touching) {
                point(Some(tap.position()));
                buttons.press(MouseButton::Left);
                *touching = true;
            } else if *touching {
                buttons.release(MouseButton::Left);
                point(None);
                *touching = false;
            }
        }
        [finger] => {
            point(Some(finger.position()));
            if touches.just_pressed(finger.id()) {
                buttons.press(MouseButton::Left);
            }
            motion.delta += finger.delta();
            *touching = true;
        }
        [a, b, ..] => {
            // The second finger ends the drag of the first.
            buttons.release(MouseButton::Left);
            *touching = true;
            let before = a.previous_position().distance(b.previous_position());
            let now = a.position().distance(b.position());
            scroll.unit = MouseScrollUnit::Pixel;
            scroll.delta.y += pinch(before, now);
            slide.0 = (a.delta() + b.delta()) / 2.0;
        }
    }
}

/// The ground goes with the fingers.
fn slide_island(
    slide: Res<Slide>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut cameras: Query<(&mut Orbit, &mut Transform)>,
) {
    let Some(window) = windows.iter().next().filter(|_| slide.0 != Vec2::ZERO) else {
        return;
    };
    // `Orbit::pan` counts in six tenths of the camera's distance.
    let unit = 2.0 * (FIELD_OF_VIEW / 2.0).tan() / window.height().max(1.0) / 0.6;
    for (mut orbit, mut transform) in &mut cameras {
        orbit.pan(Vec2::new(-slide.0.x, slide.0.y) * unit);
        *transform = orbit.transform();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::input::touch::{TouchInput, TouchPhase};
    use bevy::input::InputPlugin;

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins(InputPlugin)
            .init_resource::<Slide>()
            .add_systems(PreUpdate, point_with_fingers.after(InputSystems));
        app.world_mut().spawn((Window::default(), PrimaryWindow));
        app
    }

    fn send(app: &mut App, id: u64, phase: TouchPhase, at: Vec2) {
        app.world_mut().write_message(TouchInput {
            phase,
            position: at,
            window: Entity::PLACEHOLDER,
            force: None,
            id,
        });
    }

    fn cursor(app: &mut App) -> Option<Vec2> {
        let mut windows = app.world_mut().query::<&Window>();
        windows.single(app.world()).unwrap().cursor_position()
    }

    fn left(app: &App) -> (bool, bool) {
        let buttons = app.world().resource::<ButtonInput<MouseButton>>();
        (
            buttons.just_pressed(MouseButton::Left),
            buttons.pressed(MouseButton::Left),
        )
    }

    #[test]
    fn a_finger_presses_where_it_lands_once() {
        let mut app = app();
        let at = Vec2::new(300.0, 200.0);
        send(&mut app, 1, TouchPhase::Started, at);
        app.update();
        assert_eq!(cursor(&mut app), Some(at));
        assert_eq!(left(&app), (true, true));
        send(&mut app, 1, TouchPhase::Moved, at + Vec2::X * 30.0);
        app.update();
        assert_eq!(left(&app), (false, true));
        let motion = app.world().resource::<AccumulatedMouseMotion>().delta;
        assert_eq!(motion, Vec2::X * 30.0);
        send(&mut app, 1, TouchPhase::Ended, at + Vec2::X * 30.0);
        app.update();
        assert_eq!(left(&app), (false, false));
        assert_eq!(cursor(&mut app), None);
    }

    #[test]
    fn a_tap_within_one_frame_still_presses() {
        let mut app = app();
        let at = Vec2::new(50.0, 60.0);
        send(&mut app, 1, TouchPhase::Started, at);
        send(&mut app, 1, TouchPhase::Ended, at);
        app.update();
        assert_eq!(left(&app), (true, true));
        assert_eq!(cursor(&mut app), Some(at));
        app.update();
        assert_eq!(left(&app), (false, false));
    }

    #[test]
    fn opening_two_fingers_zooms_in_and_does_not_turn() {
        let mut app = app();
        send(&mut app, 1, TouchPhase::Started, Vec2::new(300.0, 200.0));
        app.update();
        send(&mut app, 2, TouchPhase::Started, Vec2::new(400.0, 200.0));
        app.update();
        assert_eq!(left(&app), (false, false));
        send(&mut app, 2, TouchPhase::Moved, Vec2::new(500.0, 200.0));
        app.update();
        let scroll = app.world().resource::<AccumulatedMouseScroll>();
        let mut orbit = Orbit::new(Vec2::splat(50.0));
        let before = orbit.distance;
        orbit.zoom(scroll.delta.y / 40.0);
        assert!(
            (before / orbit.distance - 2.0).abs() < 0.01,
            "twice as close"
        );
        assert_eq!(
            app.world().resource::<AccumulatedMouseMotion>().delta,
            Vec2::ZERO
        );
    }
}
