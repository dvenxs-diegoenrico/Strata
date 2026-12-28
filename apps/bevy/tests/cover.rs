//! The pictures of the start menu inside the running app: each takes the camera and gives it
//! back, none touches the game, and nothing of them stays once it begins.
use std::time::Duration;

use bevy::input::InputPlugin;
use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use strata_bevy::camera::Orbit;
use strata_bevy::cover::{Cover, CoverPlugin, CoverRoot, Curtain};
use strata_bevy::game::Game;
use strata_bevy::lab::{table, Bench, LabPlugin};
use strata_bevy::look::ToonMaterial;
use strata_bevy::panels::Panels;
use strata_bevy::preview::PreviewRoot;
use strata_bevy::seats::{SeatsPlugin, Stage, Staged};
use strata_bevy::sim::Sim;
use strata_bevy::StrataPlugin;
use strata_panels::menu::Order;
use strata_panels::pictures::Picture;
use strata_sim::campaign::Difficulty;
use strata_sim::replay::state_digest;

fn app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), InputPlugin))
        .init_asset::<Mesh>()
        .init_asset::<Image>()
        .init_asset::<ToonMaterial>()
        .init_asset::<Font>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            50,
        )))
        .add_plugins((
            StrataPlugin {
                title: true,
                ..default()
            },
            LabPlugin,
            SeatsPlugin,
            CoverPlugin,
        ));
    app.update();
    app
}

fn count<T: Component>(app: &mut App) -> usize {
    let world = app.world_mut();
    world.query_filtered::<(), With<T>>().iter(world).count()
}

fn orbit(app: &mut App) -> Orbit {
    let world = app.world_mut();
    *world.query::<&Orbit>().single(world).unwrap()
}

fn on(app: &App) -> Option<Picture> {
    app.world().resource::<Cover>().on()
}

fn show(app: &mut App, picture: Picture) {
    app.world_mut().resource_mut::<Cover>().pose(picture, 0);
    for _ in 0..60 {
        app.update();
    }
    assert_eq!(on(app), Some(picture));
}

fn carry_out(app: &mut App, order: Order) {
    app.world_mut()
        .resource_scope(|world, mut game: Mut<Game>| {
            world.resource_scope(|world, mut sim: Mut<Sim>| {
                let mut panels = world.resource_mut::<Panels>();
                game.carry_out(order, &mut sim, &mut panels, 0.0);
            })
        });
    app.update();
    app.update();
}

#[test]
fn each_picture_takes_the_camera_and_gives_it_back() {
    let mut app = app();
    for _ in 0..80 {
        app.update();
    }
    show(&mut app, Picture::Island);
    let before = orbit(&mut app);
    let world = state_digest(app.world().resource::<Sim>().world());
    assert_eq!(count::<PreviewRoot>(&mut app), 1);
    for picture in [
        Picture::Life,
        Picture::Lab,
        Picture::Line,
        Picture::Rule,
        Picture::Lab,
    ] {
        show(&mut app, picture);
        assert_ne!(orbit(&mut app).focus, before.focus, "{picture:?}");
        assert_eq!(count::<PreviewRoot>(&mut app), 0, "{picture:?}");
        assert_eq!(count::<CoverRoot>(&mut app), 1);
        assert_eq!(count::<Curtain>(&mut app), 0, "the curtain has risen");
        let staged = app.world().resource::<Stage>().is_open();
        assert_eq!(staged, picture != Picture::Lab);
        assert_eq!(count::<Staged>(&mut app) > 0, staged);
        if !staged {
            assert_eq!(
                count::<table::Model>(&mut app),
                2,
                "two islands on the bench"
            );
        }
    }
    show(&mut app, Picture::Island);
    assert_eq!(orbit(&mut app), before);
    assert_eq!(count::<PreviewRoot>(&mut app), 1);
    let now = state_digest(app.world().resource::<Sim>().world());
    assert_eq!(now, world, "the pictures only look");
}

#[test]
fn nothing_of_the_pictures_stays_when_a_game_begins() {
    let mut app = app();
    for picture in [Picture::Rule, Picture::Lab] {
        app.world_mut().resource_mut::<Game>().title.open = true;
        show(&mut app, picture);
        carry_out(
            &mut app,
            Order::Start {
                seed: 7,
                difficulty: Difficulty::Gentle,
            },
        );
        assert_eq!(on(&app), None);
        assert_eq!(count::<CoverRoot>(&mut app), 0);
        assert_eq!(count::<Staged>(&mut app), 0);
        assert_eq!(count::<table::Model>(&mut app), 0);
        assert!(app.world().resource::<Bench>().islands.is_none());
        let stage = orbit(&mut app).focus.distance(strata_bevy::seats::PLACE);
        let bench = orbit(&mut app).focus.distance(table::PLACE);
        assert!(stage > 60.0 && bench > 60.0, "the camera is on the island");
        // The new game asks where Puerto stands; for the next round it already does.
        app.world_mut().resource_mut::<Game>().founding = false;
        app.world_mut().resource_mut::<Panels>().view = None;
    }
}

#[test]
fn the_lab_opens_on_its_questions_and_not_on_the_sample() {
    let mut app = app();
    show(&mut app, Picture::Lab);
    assert!(app.world().resource::<Bench>().islands.is_some());
    carry_out(&mut app, Order::Lab);
    let bench = app.world().resource::<Bench>();
    assert!(bench.islands.is_none());
    assert!(bench.lab.as_ref().unwrap().asked.is_empty());
    assert_eq!(count::<table::Model>(&mut app), 0);
}

#[test]
fn whoever_changes_the_seed_sees_its_island() {
    let mut app = app();
    show(&mut app, Picture::Life);
    app.world_mut().resource_mut::<Game>().title.seed_text = "99".into();
    for _ in 0..60 {
        app.update();
    }
    assert_eq!(on(&app), Some(Picture::Island));
    assert_eq!(app.world().resource::<Sim>().world().seed(), 99);
}
