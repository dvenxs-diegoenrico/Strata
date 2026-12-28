//! The sound without a speaker: what the game asks to be played as the player moves over the island.
use std::time::Duration;

use bevy::input::InputPlugin;
use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use strata_bevy::camera::Orbit;
use strata_bevy::game::Game;
use strata_bevy::sim::{Sim, SimClock};
use strata_bevy::sound::synth::{Bed, Cue};
use strata_bevy::sound::{Sound, SoundPlugin};
use strata_bevy::StrataPlugin;

fn app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), InputPlugin))
        .init_asset::<Mesh>()
        .init_asset::<Image>()
        .init_asset::<strata_bevy::look::ToonMaterial>()
        .init_asset::<Font>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            250,
        )))
        .add_plugins((
            StrataPlugin {
                seed: 42,
                ..default()
            },
            SoundPlugin,
        ));
    app.update();
    app.world_mut().resource_mut::<SimClock>().set_speed(0);
    app
}

fn level(app: &App, bed: Bed) -> f32 {
    let place = Bed::ALL.iter().position(|&other| other == bed).unwrap();
    app.world().resource::<Sound>().levels[place]
}

/// Brings the camera over the first town, `far` away, and lets the sound settle.
fn stand(app: &mut App, far: f32) {
    let hall = app.world().resource::<Sim>().town_point(1).unwrap();
    let world = app.world_mut();
    let mut cameras = world.query::<&mut Orbit>();
    let mut orbit = cameras.single_mut(world).unwrap();
    orbit.focus = hall;
    orbit.distance = far;
    for _ in 0..40 {
        app.update();
    }
}

#[test]
fn coming_down_to_a_town_its_murmur_and_the_birds_rise_over_the_sea() {
    let mut app = app();
    stand(&mut app, 110.0);
    let sea = level(&app, Bed::Sea);
    assert!(sea > 0.2);
    assert!(level(&app, Bed::Crowd) < 0.01);
    stand(&mut app, 12.0);
    assert!(level(&app, Bed::Crowd) > 0.1);
    assert!(level(&app, Bed::Birds) > 0.05);
    // Behind the menu the town goes quiet.
    app.world_mut().resource_mut::<Game>().title.open = true;
    for _ in 0..40 {
        app.update();
    }
    assert!(level(&app, Bed::Crowd) < 0.01);
}

#[test]
fn a_death_tolls_once() {
    let mut app = app();
    let mut sim = app.world_mut().resource_mut::<Sim>();
    let id = sim.world().villager(1, None).unwrap();
    sim.world_mut().follow(id).unwrap();
    app.update();
    let mut tolls = 0;
    for _ in 0..90 * 48 {
        app.world_mut().resource_mut::<Sim>().skip_days(7);
        app.update();
        let cue = app.world_mut().resource_mut::<Sound>().cue.take();
        tolls += u32::from(cue == Some(Cue::Bell));
        let world = app.world().resource::<Sim>().world();
        if world.person(id).died.is_some() {
            break;
        }
    }
    assert_eq!(tolls, 1);
}

#[test]
fn m_turns_it_off_and_on() {
    let mut app = app();
    for on in [false, true] {
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.release_all();
        keys.press(KeyCode::KeyM);
        use bevy::ecs::system::RunSystemOnce;
        app.world_mut()
            .run_system_once(strata_bevy::sound::sound_key)
            .unwrap();
        assert_eq!(app.world().resource::<Sound>().on, on);
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.reset_all();
    }
}
