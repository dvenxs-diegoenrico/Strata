//! The stage of the player's seat inside the running app: it opens with the life panel, shows the
//! followed person, never changes the world, and leaves the island as it was.
use std::time::Duration;

use bevy::input::InputPlugin;
use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use strata_bevy::camera::Orbit;
use strata_bevy::look::ToonMaterial;
use strata_bevy::panels::Panels;
use strata_bevy::seats::life::Scene;
use strata_bevy::seats::line;
use strata_bevy::seats::rule;
use strata_bevy::seats::{CaptionRoot, SeatsPlugin, Stage, Staged};
use strata_bevy::sim::{first_adult, Sim, SimClock};
use strata_bevy::StrataPlugin;
use strata_panels::{Command, Kind, View};
use strata_sim::campaign::Activity;
use strata_sim::replay::state_digest;

fn app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), InputPlugin))
        .init_asset::<Mesh>()
        .init_asset::<Image>()
        .init_asset::<ToonMaterial>()
        .init_asset::<Font>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            100,
        )))
        .add_plugins((StrataPlugin::default(), SeatsPlugin));
    app.update();
    app.world_mut().resource_mut::<SimClock>().set_speed(0);
    app
}

fn follow(app: &mut App) -> usize {
    let mut sim = app.world_mut().resource_mut::<Sim>();
    let id = first_adult(sim.world()).expect("adults live on the island");
    Command::Follow(id).run(sim.world_mut()).unwrap();
    id
}

fn show(app: &mut App, view: Option<View>) {
    app.world_mut().resource_mut::<Panels>().view = view;
    for _ in 0..80 {
        app.update();
    }
}

fn staged(app: &mut App) -> usize {
    let world = app.world_mut();
    world
        .query_filtered::<(), With<Staged>>()
        .iter(world)
        .count()
}

fn orbit(app: &mut App) -> Orbit {
    let world = app.world_mut();
    *world.query::<&Orbit>().single(world).unwrap()
}

#[test]
fn the_life_panel_opens_the_stage_and_closing_it_brings_the_island_back() {
    let mut app = app();
    // Nobody is followed: there is no life to show, and the panel is read as always. By then
    // the camera has come to rest on the ground.
    show(&mut app, Some(View::new(Kind::Life, 0)));
    let before = orbit(&mut app);
    assert!(!app.world().resource::<Stage>().is_open());
    assert_eq!(staged(&mut app), 0);
    show(&mut app, None);
    let id = follow(&mut app);
    let world = app.world().resource::<Sim>().world().clone();
    show(&mut app, Some(View::new(Kind::Life, 0)));
    let stage = app.world().resource::<Stage>();
    assert!(stage.is_open());
    let set = stage.set().expect("a scene is on");
    let (props, actors) = (set.props.len(), set.actors.len());
    assert!(set.actors.iter().any(|actor| actor.id == id));
    // Everything of the scene is drawn once its shapes are made, but the walls, which cast no
    // shadow and are drawn apart.
    let walls = usize::from(set.indoors);
    assert_eq!(staged(&mut app), props + actors - walls);
    assert_ne!(orbit(&mut app).focus, before.focus);
    assert!(app.world().resource::<Panels>().docked());
    show(&mut app, None);
    assert_eq!(staged(&mut app), 0);
    assert_eq!(orbit(&mut app), before);
    let world_now = app.world_mut();
    let captions = world_now
        .query_filtered::<(), With<CaptionRoot>>()
        .iter(world_now)
        .count();
    assert_eq!(captions, 0);
    let after = app.world().resource::<Sim>().world();
    assert_eq!(state_digest(after), state_digest(&world));
}

#[test]
fn an_activity_about_to_be_chosen_is_seen_first() {
    let mut app = app();
    follow(&mut app);
    let mut view = View::new(Kind::Life, 0);
    show(&mut app, Some(view.clone()));
    view.draft.activity = Some(Activity::Loaf);
    show(&mut app, Some(view));
    let stage = app.world().resource::<Stage>();
    assert!(stage.reel().contains(&Scene::Stroll.into()));
    assert_eq!(stage.scene(), Some(Scene::Stroll.into()));
}

#[test]
fn the_lineage_panel_shows_the_family_and_its_numbers_do_not() {
    let mut app = app();
    app.world_mut().resource_mut::<Sim>().skip_days(336 * 25);
    show(&mut app, None);
    let before = orbit(&mut app);
    let digest = state_digest(app.world().resource::<Sim>().world());
    let mut view = View::new(Kind::Lineage, 0);
    show(&mut app, Some(view.clone()));
    let stage = app.world().resource::<Stage>();
    assert!(stage.is_open());
    // It begins with the hill, at the top or already on the way down.
    assert_eq!(stage.reel()[0], line::Scene::Slope.into());
    assert!(stage.scene().is_some());
    for &act in &stage.reel().to_vec() {
        app.world_mut().resource_mut::<Stage>().choose(act);
        for _ in 0..80 {
            app.update();
        }
        let stage = app.world().resource::<Stage>();
        assert_eq!(stage.scene(), Some(act));
        let set = stage.set().expect("a scene is on");
        let all = set.props.len() + set.actors.len() - usize::from(set.indoors);
        assert_eq!(staged(&mut app), all, "{act:?}");
    }
    // Up and down the hill, and not past its ends.
    app.world_mut()
        .resource_mut::<Stage>()
        .choose(line::Scene::Slope);
    for _ in 0..10 {
        app.update();
    }
    let mut stage = app.world_mut().resource_mut::<Stage>();
    while stage.walk(-1) {}
    assert_eq!(stage.row(), 0);
    assert!(stage.walk(1));
    for _ in 0..80 {
        app.update();
    }
    assert_eq!(app.world().resource::<Stage>().row(), 1);
    view.tab = 1;
    show(&mut app, Some(view));
    assert!(!app.world().resource::<Stage>().is_open());
    assert_eq!(staged(&mut app), 0);
    show(&mut app, None);
    assert_eq!(orbit(&mut app), before);
    let after = state_digest(app.world().resource::<Sim>().world());
    assert_eq!(after, digest);
}

#[test]
fn the_government_panel_shows_whoever_rules_each_town() {
    let mut app = app();
    app.world_mut().resource_mut::<Sim>().skip_days(336 * 12);
    show(&mut app, None);
    let before = orbit(&mut app);
    let digest = state_digest(app.world().resource::<Sim>().world());
    for town in 0..2 {
        let mut view = View::new(Kind::Government, 0);
        view.tab = town;
        show(&mut app, Some(view));
        let stage = app.world().resource::<Stage>();
        assert!(stage.is_open());
        assert!(stage.reel().contains(&rule::Scene::Hall.into()));
        let ruler = {
            let world = app.world().resource::<Sim>().world();
            world.campaign().unwrap().seat(town).unwrap().ruler
        };
        for &act in &stage.reel().to_vec() {
            app.world_mut().resource_mut::<Stage>().choose(act);
            for _ in 0..80 {
                app.update();
            }
            let stage = app.world().resource::<Stage>();
            assert_eq!(stage.scene(), Some(act));
            let set = stage.set().expect("a scene is on");
            if act == rule::Scene::Hall.into() {
                assert!(set.actors.iter().any(|actor| actor.id == ruler));
            }
            let all = set.props.len() + set.actors.len() - usize::from(set.indoors);
            assert_eq!(staged(&mut app), all, "{act:?}");
        }
    }
    show(&mut app, None);
    assert_eq!(staged(&mut app), 0);
    assert_eq!(orbit(&mut app), before);
    let after = state_digest(app.world().resource::<Sim>().world());
    assert_eq!(after, digest);
}
