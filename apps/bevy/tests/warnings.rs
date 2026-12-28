//! The warnings over the island, in the app without a window: they show what the government panel
//! knows, give way to a sheet, and take the player to the town they speak of.
use std::time::Duration;

use bevy::input::InputPlugin;
use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use bevy::ui::{ComputedNode, UiGlobalTransform};
use bevy::window::PrimaryWindow;
use strata_bevy::panels::Panels;
use strata_bevy::sim::{Sim, SimClock};
use strata_bevy::warnings::{Warning, WarningsRoot};
use strata_bevy::StrataPlugin;
use strata_panels::alerts::alerts;
use strata_panels::Kind;

/// The app on its island, stopped on the first day somebody is warned of something.
fn app_in_danger() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), InputPlugin))
        .init_asset::<Mesh>()
        .init_asset::<Image>()
        .init_asset::<strata_bevy::look::ToonMaterial>()
        .init_asset::<Font>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            250,
        )))
        .add_plugins(StrataPlugin {
            seed: 42,
            ..default()
        });
    app.update();
    app.world_mut().resource_mut::<SimClock>().set_speed(0);
    let mut sim = app.world_mut().resource_mut::<Sim>();
    while alerts(sim.world()).is_empty() {
        sim.skip_days(1);
    }
    app.update();
    app.update();
    app
}

fn on_screen(app: &mut App) -> Vec<String> {
    let world = app.world_mut();
    let rows: Vec<Entity> = world
        .query_filtered::<&Children, With<Warning>>()
        .iter(world)
        .flat_map(|children| children.iter())
        .collect();
    rows.into_iter()
        .filter_map(|row| world.get::<Text>(row).map(|text| text.0.clone()))
        .collect()
}

#[test]
fn a_danger_is_on_the_screen_until_a_sheet_covers_the_island() {
    let mut app = app_in_danger();
    let known: Vec<String> = alerts(app.world().resource::<Sim>().world())
        .into_iter()
        .map(|alert| alert.text)
        .collect();
    assert_eq!(on_screen(&mut app), known);
    app.world_mut()
        .resource_mut::<Panels>()
        .toggle(Kind::Census, 0);
    app.update();
    app.update();
    assert!(on_screen(&mut app).is_empty());
    let world = app.world_mut();
    let mut roots = world.query_filtered::<(), With<WarningsRoot>>();
    assert_eq!(roots.iter(world).count(), 0);
    world.resource_mut::<Panels>().view = None;
    app.update();
    app.update();
    assert_eq!(on_screen(&mut app), known);
}

#[test]
fn pressing_a_warning_opens_the_government_of_its_town() {
    let mut app = app_in_danger();
    // Without a window nothing is laid out: put the first warning under the pointer by hand.
    let world = app.world_mut();
    let mut rows = world.query::<(Entity, &Warning)>();
    let (row, town) = rows.iter(world).map(|(row, w)| (row, w.0)).next().unwrap();
    let at = Vec2::new(300.0, 40.0);
    world.entity_mut(row).insert((
        ComputedNode {
            size: Vec2::new(200.0, 30.0),
            ..default()
        },
        UiGlobalTransform::from_translation(at),
    ));
    let mut window = Window::default();
    window.set_cursor_position(Some(at));
    world.spawn((window, PrimaryWindow));
    world
        .resource_mut::<ButtonInput<MouseButton>>()
        .press(MouseButton::Left);
    // The press lives until the next frame begins, so the system runs on its own.
    use bevy::ecs::system::RunSystemOnce;
    world
        .run_system_once(strata_bevy::warnings::press_warning)
        .unwrap();
    let view = world.resource::<Panels>().view.clone().unwrap();
    assert_eq!((view.kind, view.tab), (Kind::Government, town));
    assert!(!world
        .resource::<ButtonInput<MouseButton>>()
        .just_pressed(MouseButton::Left));
}
