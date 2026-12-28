//! The last day of a game: its closing page opens once by itself, waits for what is being read, comes
//! back when the player presses play, and offers another island.
use std::time::Duration;

use bevy::input::InputPlugin;
use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use strata_bevy::game::Game;
use strata_bevy::panels::Panels;
use strata_bevy::sim::{Sim, SimClock};
use strata_bevy::StrataPlugin;
use strata_panels::{Action, Kind};
use strata_sim::campaign::{CampaignOptions, Difficulty};
use strata_sim::demo_world::World;

/// The app on the eve of the end of a classic game, 100 years long.
fn app_at_the_end() -> App {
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
            seed: 7,
            ..default()
        });
    app.update();
    let options = CampaignOptions::GAME;
    let mut world = World::new_seeded_campaign(7, 1_100, Difficulty::Gentle, options);
    let last = world.campaign().unwrap().end_day() - 3;
    while world.campaign().unwrap().day() < last {
        world.advance_day();
    }
    app.world_mut().resource_mut::<Sim>().replace(world);
    app.world_mut().resource_mut::<SimClock>().set_speed(1);
    app
}

fn showing(app: &App) -> Option<Kind> {
    let panels = app.world().resource::<Panels>();
    panels.view.as_ref().map(|view| view.kind)
}

fn run(app: &mut App, frames: u32) {
    for _ in 0..frames {
        app.update();
    }
}

fn press(app: &mut App, action: Action) {
    app.world_mut().resource_scope(|world, mut sim: Mut<Sim>| {
        world.resource_scope(|world, mut game: Mut<Game>| {
            let mut panels = world.resource_mut::<Panels>();
            panels.press(action, &mut sim, &mut game);
        })
    });
}

#[test]
fn a_game_ends_with_its_closing_page() {
    let mut app = app_at_the_end();
    run(&mut app, 4);
    assert_eq!(showing(&app), None, "the last year is not over yet");
    // Something is being read when the last day passes: the page waits for it.
    app.world_mut()
        .resource_mut::<Panels>()
        .toggle(Kind::Stories, 0);
    run(&mut app, 30);
    assert!(app.world().resource::<Sim>().world().finished());
    assert_eq!(showing(&app), Some(Kind::Stories));
    press(&mut app, Action::Close);
    run(&mut app, 2);
    assert_eq!(showing(&app), Some(Kind::Ending));
    assert_eq!(app.world().resource::<SimClock>().speed, 0);
    // Closed, it leaves the island to be walked, and only play brings it back.
    press(&mut app, Action::Close);
    run(&mut app, 8);
    assert_eq!(showing(&app), None);
    app.world_mut().resource_mut::<SimClock>().toggle_pause();
    run(&mut app, 2);
    assert_eq!(showing(&app), Some(Kind::Ending));
    // The way to another island.
    press(&mut app, Action::Menu);
    run(&mut app, 2);
    assert_eq!(showing(&app), None);
    assert!(app.world().resource::<Game>().title.open);
}
