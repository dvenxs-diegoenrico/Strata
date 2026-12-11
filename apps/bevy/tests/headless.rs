//! The Bevy app without a window: it builds the world, advances the simulation exactly as the
//! simulation does on its own, and never changes world state from the view.
use std::time::Duration;

use bevy::input::InputPlugin;
use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use strata_bevy::camera::Orbit;
use strata_bevy::sim::{Sim, SimClock};
use strata_bevy::{Relief, StrataPlugin};
use strata_sim::campaign::{CampaignOptions, Difficulty};
use strata_sim::demo_world::World;

fn app(seed: u32) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), InputPlugin))
        .init_asset::<Mesh>()
        .init_asset::<Image>()
        .init_asset::<strata_bevy::look::ToonMaterial>()
        .init_asset::<Font>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            250,
        )))
        .add_plugins(StrataPlugin { seed });
    app
}

fn snapshot(world: &World) -> (u32, usize, u32, u32, Vec<String>) {
    (
        world.tick(),
        world.population(),
        world.births(),
        world.deaths(),
        world.entries().map(|entry| entry.text.clone()).collect(),
    )
}

#[test]
fn the_app_spawns_one_island_one_camera_and_a_relief_mesh() {
    let mut app = app(42);
    app.update();
    let world = app.world_mut();
    let reliefs = world
        .query_filtered::<&Mesh3d, With<Relief>>()
        .iter(world)
        .map(|mesh| mesh.0.clone())
        .collect::<Vec<_>>();
    assert_eq!(reliefs.len(), 1);
    let meshes = world.resource::<Assets<Mesh>>();
    let mesh = meshes.get(&reliefs[0]).expect("relief mesh is loaded");
    assert!(mesh.count_vertices() > 10_000);
    assert_eq!(world.query::<&Orbit>().iter(world).count(), 1);
}

#[test]
fn the_app_advances_the_same_world_as_the_simulation_alone() {
    let mut app = app(7);
    app.world_mut().resource_mut::<SimClock>().set_speed(4);
    for _ in 0..40 {
        app.update();
    }
    let sim = app.world().resource::<Sim>();
    let days = sim.calendar().day_index;
    assert!(
        days >= 300,
        "fast speed covers most of a year in 40 frames, got {days}"
    );
    let mut alone = World::new_seeded_campaign(7, 1_100, Difficulty::Gentle, CampaignOptions::GAME);
    for _ in 0..days {
        alone.advance_day();
    }
    assert_eq!(snapshot(sim.world()), snapshot(&alone));
    let people: Vec<_> = sim
        .world()
        .people()
        .map(|(id, p)| (id, p.clone()))
        .collect();
    let expected: Vec<_> = alone.people().map(|(id, p)| (id, p.clone())).collect();
    assert_eq!(people, expected);
}

#[test]
fn a_paused_world_does_not_move() {
    let mut app = app(42);
    app.world_mut().resource_mut::<SimClock>().set_speed(0);
    app.update();
    let before = snapshot(app.world().resource::<Sim>().world());
    for _ in 0..20 {
        app.update();
    }
    assert_eq!(snapshot(app.world().resource::<Sim>().world()), before);
}

#[test]
fn people_appear_when_the_camera_comes_close_to_a_town() {
    let mut app = app(42);
    app.update();
    let count = |app: &mut App| {
        let world = app.world_mut();
        let crowd = world
            .query_filtered::<&Mesh3d, With<strata_bevy::people::Crowd>>()
            .single(world)
            .expect("one crowd")
            .0
            .clone();
        world
            .resource::<Assets<Mesh>>()
            .get(&crowd)
            .expect("crowd mesh is loaded")
            .count_vertices()
    };
    // From the whole island people are too small to draw.
    assert!(count(&mut app) <= 3);
    let focus = app
        .world()
        .resource::<Sim>()
        .town_point(1)
        .expect("town 2 exists");
    {
        let world = app.world_mut();
        let mut orbit = world.query::<&mut Orbit>().single_mut(world).unwrap();
        orbit.focus = focus;
        orbit.distance = 1.6;
    }
    app.update();
    app.update();
    assert!(count(&mut app) > 500, "close to a town, people are drawn");
}
