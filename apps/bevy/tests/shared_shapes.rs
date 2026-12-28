//! What stands on the island is thousands of copies of a few drawings. These tests follow the
//! copies through a running game: that they are the ones the simulation says, that no season nor
//! any island leaves its own behind, and that nothing is sent to the card for things to move.
use std::collections::BTreeMap;
use std::time::Duration;

use bevy::ecs::message::MessageCursor;
use bevy::input::InputPlugin;
use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use strata_bevy::camera::Orbit;
use strata_bevy::library::Library;
use strata_bevy::life::{Ambient, Hearths, LifePlugin};
use strata_bevy::roads::Roads;
use strata_bevy::seasons::Climate;
use strata_bevy::sim::{Sim, SimClock};
use strata_bevy::{ground, scenery, StrataPlugin, Towns, Woods};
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
            100,
        )))
        .add_plugins((StrataPlugin { seed, ..default() }, LifePlugin));
    app.world_mut().resource_mut::<SimClock>().set_speed(0);
    app.update();
    app
}

/// The copies of one kind: which shape each entity shows and where.
fn copies<T: Component>(app: &mut App) -> BTreeMap<Entity, (AssetId<Mesh>, Transform)> {
    let world = app.world_mut();
    let mut found = world.query_filtered::<(Entity, &Mesh3d, &Transform), With<T>>();
    let all: BTreeMap<_, _> = found
        .iter(world)
        .map(|(entity, mesh, place)| (entity, (mesh.0.id(), *place)))
        .collect();
    let meshes = world.resource::<Assets<Mesh>>();
    assert!(all.values().all(|(mesh, _)| meshes.contains(*mesh)));
    all
}

fn planted(app: &App) -> Vec<scenery::Planted> {
    let world = app.world().resource::<Sim>().world();
    let terrain = world.campaign().unwrap().terrain();
    let shape = ground::Shape::of(terrain);
    let climate = Climate::of(world);
    scenery::planted(terrain, &shape, &climate, &Roads::of(terrain, &climate))
}

/// Every plant there is stands where it was planted, at its size.
fn check_woods(app: &mut App) {
    let mut wanted: Vec<_> = planted(app)
        .iter()
        .map(|plant| (plant.at.map(f32::to_bits), plant.scale.to_bits()))
        .collect();
    let mut shown: Vec<_> = copies::<Woods>(app)
        .values()
        .map(|(_, place)| {
            let at = place.translation.to_array().map(f32::to_bits);
            (at, place.scale.x.to_bits())
        })
        .collect();
    wanted.sort();
    shown.sort();
    assert!(wanted.len() > 100);
    assert!(wanted == shown, "{} for {}", shown.len(), wanted.len());
}

#[test]
fn the_plants_follow_the_seasons_and_the_island_and_leave_nothing_behind() {
    let mut app = app(42);
    check_woods(&mut app);
    let spring = copies::<Woods>(&mut app);
    // Two years, season by season: the drawings of the ones gone by are let go.
    let mut kept = Vec::new();
    for _ in 0..8 {
        app.world_mut().resource_mut::<Sim>().skip_days(84);
        for _ in 0..8 {
            app.update();
        }
        check_woods(&mut app);
        kept.push(app.world().resource::<Library>().len());
    }
    let (first, last) = (kept[..4].iter().max(), kept[4..].iter().max());
    assert!(
        last.unwrap() < &(first.unwrap() * 3 / 2),
        "the drawings pile up: {kept:?}"
    );
    assert_ne!(spring, copies::<Woods>(&mut app));
    // Another island: its own plants, houses and fires, and none of the old ones'.
    let other = World::new_seeded_campaign(2, 1_100, Difficulty::Gentle, CampaignOptions::GAME);
    app.world_mut().resource_mut::<Sim>().replace(other);
    for _ in 0..8 {
        app.update();
    }
    check_woods(&mut app);
    let homes = copies::<Towns>(&mut app).len();
    let mut fresh = self::app(2);
    fresh.update();
    assert_eq!(homes, copies::<Towns>(&mut fresh).len());
    assert_eq!(
        copies::<Hearths>(&mut app).len(),
        copies::<Hearths>(&mut fresh).len()
    );
    assert_eq!(
        copies::<Ambient>(&mut app).len(),
        copies::<Ambient>(&mut fresh).len()
    );
}

#[test]
fn what_moves_changes_drawings_and_only_where_the_camera_looks() {
    let mut app = app(42);
    // Close over an oak, on a still day of the calendar.
    let oak = *planted(&app)
        .iter()
        .find(|plant| plant.model == "nature_oak")
        .expect("the island has an oak");
    let world = app.world_mut();
    for mut orbit in world.query::<&mut Orbit>().iter_mut(world) {
        orbit.focus = Vec3::from_array(oak.at);
        orbit.distance = 4.0;
    }
    // Long enough for the gusts to have asked for every drawing there is.
    for _ in 0..600 {
        app.update();
    }
    let mut seen = MessageCursor::<AssetEvent<Mesh>>::default();
    seen.clear(app.world().resource::<Messages<AssetEvent<Mesh>>>());
    let before = copies::<Woods>(&mut app);
    let mut moved = std::collections::BTreeSet::new();
    for _ in 0..12 {
        app.update();
        for (entity, now) in copies::<Woods>(&mut app) {
            let then = &before[&entity];
            assert_eq!(then.1, now.1, "a plant never leaves its place");
            if then.0 != now.0 {
                let away = now.1.translation.distance(Vec3::from_array(oak.at));
                assert!(away < 12.0, "a plant {away} off moves with nobody looking");
                moved.insert(entity);
            }
        }
        let crowd = app
            .world_mut()
            .query_filtered::<&Mesh3d, With<strata_bevy::people::Crowd>>()
            .single(app.world())
            .unwrap()
            .0
            .id();
        let sent: Vec<_> = seen
            .read(app.world().resource::<Messages<AssetEvent<Mesh>>>())
            .filter(|event| {
                matches!(event, AssetEvent::Added { id } | AssetEvent::Modified { id } if *id != crowd)
            })
            .collect();
        assert!(sent.is_empty(), "{sent:?}");
    }
    assert!(!moved.is_empty() && moved.len() < before.len() / 4);
}
