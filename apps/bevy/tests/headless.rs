//! The Bevy app without a window: it builds the world, advances the simulation exactly as the
//! simulation does on its own, and never changes world state from the view.
use std::time::Duration;

use bevy::input::InputPlugin;
use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use bevy::window::PrimaryWindow;
use strata_bevy::camera::Orbit;
use strata_bevy::chunks::{Island, Piece};
use strata_bevy::game::Game;
use strata_bevy::hud::TimeButton;
use strata_bevy::panels::{Panels, Scrolls};
use strata_bevy::preview::Preview;
use strata_bevy::sim::{Sim, SimClock};
use strata_bevy::{Relief, StrataPlugin};
use strata_panels::menu::Order;
use strata_panels::tutorial::Stage;
use strata_panels::{Action, Command, Kind, View};
use strata_sim::campaign::{CampaignOptions, Difficulty};
use strata_sim::demo_world::World;

fn app(seed: u32) -> App {
    app_with(StrataPlugin { seed, ..default() })
}

fn app_with(plugin: StrataPlugin) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), InputPlugin))
        .init_asset::<Mesh>()
        .init_asset::<Image>()
        .init_asset::<strata_bevy::look::ToonMaterial>()
        .init_asset::<Font>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            250,
        )))
        .add_plugins(plugin);
    app
}

/// The app as the window opens it: on the start menu.
fn app_on_menu(seed: u32) -> App {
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
            seed,
            title: true,
            ..default()
        });
    app
}

fn count_of<T: Component>(app: &mut App) -> usize {
    let world = app.world_mut();
    world.query_filtered::<(), With<T>>().iter(world).count()
}

/// How many islands the relief on the screen makes: it is drawn in squares, each once for every
/// detail, so an old island left under a new one would show the same square twice.
fn islands(app: &mut App) -> usize {
    let world = app.world_mut();
    let mut pieces = std::collections::BTreeMap::new();
    let mut found = world.query_filtered::<&Piece, With<Relief>>();
    for piece in found.iter(world) {
        *pieces.entry((piece.square, piece.detail)).or_insert(0) += 1;
    }
    pieces.into_values().max().unwrap_or(0)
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
    assert_eq!(islands(&mut app), 1);
    let world = app.world_mut();
    let near = world
        .query_filtered::<(&Piece, &Mesh3d), With<Relief>>()
        .iter(world)
        .filter(|(piece, _)| piece.detail == 0)
        .map(|(_, mesh)| mesh.0.clone())
        .collect::<Vec<_>>();
    assert!(near.len() > 1, "the island is drawn in squares");
    let meshes = world.resource::<Assets<Mesh>>();
    let vertices: usize = near
        .iter()
        .map(|mesh| meshes.get(mesh).expect("relief mesh is loaded"))
        .map(|mesh| mesh.count_vertices())
        .sum();
    assert!(vertices > 10_000);
    assert_eq!(world.query::<&Orbit>().iter(world).count(), 1);
}

#[test]
fn a_new_season_is_painted_behind_the_scenes_and_takes_the_place_of_the_last() {
    let mut app = app(42);
    app.world_mut().resource_mut::<SimClock>().set_speed(0);
    app.update();
    let land = |app: &mut App| {
        let world = app.world_mut();
        let mut pieces = world.query_filtered::<(&Piece, &Mesh3d), With<Relief>>();
        let meshes = world.resource::<Assets<Mesh>>();
        pieces
            .iter(world)
            .map(|(piece, mesh)| {
                let colors = meshes.get(&mesh.0).unwrap();
                let colors = colors.attribute(Mesh::ATTRIBUTE_COLOR).unwrap();
                ((piece.square, piece.detail), colors.get_bytes().to_vec())
            })
            .collect::<std::collections::BTreeMap<_, _>>()
    };
    let spring = land(&mut app);
    app.world_mut().resource_mut::<Sim>().skip_days(84);
    app.update();
    assert!(!app.world().resource::<Island>().is_done());
    assert!(
        land(&mut app) == spring,
        "the last season waits on the screen"
    );
    for _ in 0..20_000 {
        app.update();
        if app.world().resource::<Island>().is_done() {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(app.world().resource::<Island>().is_done());
    let summer = land(&mut app);
    assert!(summer.keys().eq(spring.keys()), "a square for each square");
    assert!(summer != spring, "painted anew");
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

fn tap(app: &mut App, key: KeyCode) {
    use bevy::input::keyboard::{Key, KeyboardInput};
    use bevy::input::ButtonState;
    for state in [ButtonState::Pressed, ButtonState::Released] {
        app.world_mut().write_message(KeyboardInput {
            key_code: key,
            logical_key: Key::Unidentified(bevy::input::keyboard::NativeKey::Unidentified),
            state,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
        app.update();
    }
}

fn panel_words(app: &mut App) -> Vec<String> {
    let world = app.world_mut();
    let roots: Vec<Entity> = world
        .query_filtered::<Entity, With<strata_bevy::panels::PanelRoot>>()
        .iter(world)
        .collect();
    let mut out = Vec::new();
    let mut stack = roots;
    while let Some(entity) = stack.pop() {
        if let Some(text) = world.get::<Text>(entity) {
            out.push(text.0.clone());
        }
        if let Some(children) = world.get::<Children>(entity) {
            stack.extend(children.iter());
        }
    }
    out
}

#[test]
fn a_key_opens_a_panel_and_escape_closes_it_while_the_camera_waits() {
    let mut app = app(42);
    app.update();
    assert!(panel_words(&mut app).is_empty());
    tap(&mut app, KeyCode::KeyC);
    let words = panel_words(&mut app);
    assert!(
        words.iter().any(|w| w == "Crónica de la isla"),
        "the chronicle is open: {words:?}"
    );
    let before = app
        .world_mut()
        .query::<&Orbit>()
        .single(app.world())
        .unwrap()
        .focus;
    tap(&mut app, KeyCode::KeyW);
    let after = app
        .world_mut()
        .query::<&Orbit>()
        .single(app.world())
        .unwrap()
        .focus;
    assert_eq!(before, after, "the camera stays still under a panel");
    tap(&mut app, KeyCode::KeyO);
    assert!(panel_words(&mut app).iter().any(|w| w == "Gobierno"));
    tap(&mut app, KeyCode::Escape);
    assert!(panel_words(&mut app).is_empty());
}

fn only_camera(app: &mut App) -> Entity {
    app.world_mut()
        .query_filtered::<Entity, With<Camera3d>>()
        .single(app.world())
        .expect("one camera")
}

#[test]
fn the_menu_holds_the_world_until_a_new_game_builds_a_fresh_island() {
    let mut app = app_on_menu(42);
    app.update();
    let tick = app.world().resource::<Sim>().world().tick();
    for _ in 0..40 {
        app.update();
    }
    assert_eq!(
        app.world().resource::<Sim>().world().tick(),
        tick,
        "nothing lives under the menu"
    );
    assert!(app.world().resource::<Game>().title.open);
    let camera = only_camera(&mut app);

    carry_out(
        &mut app,
        Order::Start {
            seed: 7,
            difficulty: Difficulty::Historical,
        },
    );
    app.update();
    let sim = app.world().resource::<Sim>();
    assert_eq!(sim.generation(), 1);
    let campaign = sim.world().campaign().unwrap();
    assert!(
        campaign.can_found_puerto(),
        "a new game first places Puerto"
    );
    let site = strata_panels::settlement::sites(campaign, strata_sim::campaign::WorkKind::Farm)[0];
    let tick = sim.world().tick();
    assert!(app.world().resource::<Game>().founding);
    assert_eq!(
        app.world()
            .resource::<Panels>()
            .view
            .as_ref()
            .map(|v| v.kind),
        Some(Kind::Works),
        "the planner waits for Puerto"
    );
    for _ in 0..30 {
        app.update();
    }
    assert_eq!(
        app.world().resource::<Sim>().world().tick(),
        tick,
        "no day passes before Puerto stands"
    );
    app.world_mut()
        .resource_scope(|world, mut game: Mut<Game>| {
            world.resource_scope(|world, mut sim: Mut<Sim>| {
                let mut panels = world.resource_mut::<Panels>();
                panels.press(Action::Run(Command::Found(site)), &mut sim, &mut game);
            })
        });
    app.update();
    let sim = app.world().resource::<Sim>();
    assert!(!sim.world().campaign().unwrap().can_found_puerto());
    let followed = sim.world().campaign().unwrap().followed();
    assert!(followed.is_some(), "a new game follows a life");
    assert_eq!(
        sim.generation(),
        2,
        "Puerto moved: the island was built again"
    );
    app.world_mut().resource_mut::<Panels>().view = None;
    app.update();
    let game = app.world().resource::<Game>();
    assert!(!game.founding);
    assert!(!game.title.open);
    assert_eq!(
        game.tour,
        Some(Stage::Welcome),
        "the guide greets a new game"
    );
    assert_eq!(
        count_of::<Camera3d>(&mut app),
        1,
        "the old island went away"
    );
    assert_eq!(islands(&mut app), 1);
    assert_eq!(
        only_camera(&mut app),
        camera,
        "the camera outlives the island: one spawned while shaders compile can stay blank"
    );
    let fresh = World::new_seeded_campaign(7, 1_100, Difficulty::Historical, CampaignOptions::GAME);
    assert_eq!(
        app.world().resource::<Sim>().world().population(),
        fresh.population(),
        "the island is the one the seed makes"
    );
}

#[test]
fn the_menu_shows_the_island_of_the_seed_typed_before_a_game_starts() {
    let mut app = app_on_menu(42);
    app.update();
    let summary = app.world().resource::<Preview>().summary.clone();
    assert!(
        summary.contains("isla"),
        "the card names the island: {summary}"
    );
    let generation = app.world().resource::<Sim>().generation();
    app.world_mut().resource_mut::<Game>().title.seed_text = "7".into();
    app.update();
    assert_eq!(
        app.world().resource::<Sim>().world().seed(),
        42,
        "the island waits for the seed to settle"
    );
    for _ in 0..4 {
        app.update();
    }
    let sim = app.world().resource::<Sim>();
    assert_eq!(
        sim.world().seed(),
        7,
        "the island behind the menu is the new seed's"
    );
    assert!(sim.generation() > generation);
    assert_eq!(sim.world().tick(), 0, "nothing lives under the menu");
    let game = app.world().resource::<Game>();
    assert!(game.title.open && !game.title.started);
    assert_ne!(app.world().resource::<Preview>().summary, summary);
    assert_eq!(islands(&mut app), 1);

    // Once a game is under way, the seed field only describes the next island.
    carry_out(
        &mut app,
        Order::Start {
            seed: 7,
            difficulty: Difficulty::Gentle,
        },
    );
    let mut game = app.world_mut().resource_mut::<Game>();
    game.founding = false;
    game.title.open = true;
    game.title.seed_text = "9".into();
    for _ in 0..6 {
        app.update();
    }
    assert_eq!(
        app.world().resource::<Sim>().world().seed(),
        7,
        "the game in play stays behind the menu"
    );
}

#[test]
fn a_saved_game_loads_back_the_same_world() {
    let mut app = app(42);
    app.update();
    let path = std::env::temp_dir().join(format!("strata-bevy-test-{}.bin", std::process::id()));
    app.world_mut().resource_mut::<Game>().slot = Some(path.clone());
    app.world_mut().resource_mut::<Sim>().skip_days(3);
    let saved = snapshot(app.world().resource::<Sim>().world());
    carry_out(&mut app, Order::Save);
    assert!(path.exists(), "the save is on disk");

    app.world_mut().resource_mut::<Sim>().skip_days(5);
    assert_ne!(snapshot(app.world().resource::<Sim>().world()), saved);
    carry_out(&mut app, Order::Load);
    app.update();
    let _ = std::fs::remove_file(&path);
    assert_eq!(snapshot(app.world().resource::<Sim>().world()), saved);
    assert_eq!(app.world().resource::<Sim>().generation(), 1);
    assert_eq!(count_of::<Camera3d>(&mut app), 1);
    let notice = app.world().resource::<Game>().notice.clone();
    assert_eq!(
        notice.map(|(text, _)| text).as_deref(),
        Some("Partida cargada.")
    );
}

#[test]
fn the_life_panel_follows_a_person_and_takes_their_turn() {
    let mut app = app(42);
    app.update();
    let person = strata_bevy::sim::first_adult(app.world().resource::<Sim>().world())
        .expect("the island has adults");
    tap(&mut app, KeyCode::KeyV);
    assert!(panel_words(&mut app)
        .iter()
        .any(|w| w.contains("Todavía no sigues")));
    press(&mut app, Action::Run(Command::Follow(person)));
    // Every new game asks whoever is followed for their year before the panel shows the rest.
    assert!(app.world().resource::<Sim>().world().year_due(person));
    press(&mut app, Action::Run(Command::Year(person, 0)));
    // Beginning the year closes the page and lets the days run.
    tap(&mut app, KeyCode::KeyV);
    let name = {
        let world = app.world().resource::<Sim>().world();
        world.person(person).name(person)
    };
    assert!(
        panel_words(&mut app).contains(&name),
        "the life panel shows the person followed"
    );
    let day = app
        .world()
        .resource::<Sim>()
        .world()
        .campaign()
        .unwrap()
        .day();
    press(&mut app, Action::Run(Command::Turn(person)));
    let after = app
        .world()
        .resource::<Sim>()
        .world()
        .campaign()
        .unwrap()
        .day();
    assert!(after >= day, "the turn never goes back in time");
    assert_eq!(
        app.world()
            .resource::<Panels>()
            .view
            .as_ref()
            .map(|view| view.kind),
        Some(Kind::Life)
    );
}

fn press(app: &mut App, action: Action) {
    app.world_mut()
        .resource_scope(|world, mut game: Mut<Game>| {
            world.resource_scope(|world, mut sim: Mut<Sim>| {
                world
                    .resource_mut::<Panels>()
                    .press(action, &mut sim, &mut game);
            })
        });
    app.update();
}

/// Audit M2: a save made before Puerto is founded used to load into an island that never asked for
/// Puerto again. Saving now waits for the founding, and F9 asks before it drops the unsaved game.
#[test]
fn saving_waits_for_the_founding_and_loading_asks_first() {
    let mut app = app_on_menu(42);
    app.update();
    let path = std::env::temp_dir().join(format!("strata-bevy-found-{}.bin", std::process::id()));
    let _ = std::fs::remove_file(&path);
    app.world_mut().resource_mut::<Game>().slot = Some(path.clone());
    carry_out(
        &mut app,
        Order::Start {
            seed: 7,
            difficulty: Difficulty::Gentle,
        },
    );
    assert!(app.world().resource::<Game>().founding);
    carry_out(&mut app, Order::Save);
    assert!(!path.exists(), "no save while Puerto has no site");
    let notice = app.world().resource::<Game>().notice.clone();
    assert_eq!(
        notice.map(|(text, _)| text).as_deref(),
        Some("Elige dónde fundar Puerto antes de guardar.")
    );

    let ask = |app: &mut App, now: f64| {
        app.world_mut()
            .resource_scope(|world, mut game: Mut<Game>| {
                world.resource_scope(|world, mut sim: Mut<Sim>| {
                    let mut panels = world.resource_mut::<Panels>();
                    game.ask_load(&mut sim, &mut panels, now);
                })
            });
        app.update();
    };
    let mut game = app_on_menu(42);
    game.update();
    game.world_mut().resource_mut::<Game>().slot = Some(path.clone());
    game.world_mut().resource_mut::<Game>().founding = false;
    game.world_mut().resource_mut::<Sim>().skip_days(2);
    carry_out(&mut game, Order::Save);
    assert!(path.exists());
    game.world_mut().resource_mut::<Sim>().skip_days(4);
    let moved = game.world().resource::<Sim>().world().tick();
    ask(&mut game, 10.0);
    assert_eq!(
        game.world().resource::<Sim>().world().tick(),
        moved,
        "one press only asks"
    );
    ask(&mut game, 20.0);
    assert_eq!(
        game.world().resource::<Sim>().world().tick(),
        moved,
        "too late: asks again"
    );
    ask(&mut game, 21.0);
    let _ = std::fs::remove_file(&path);
    assert!(
        game.world().resource::<Sim>().world().tick() < moved,
        "the second press loads"
    );
}

#[test]
fn a_long_load_shows_its_year_and_can_be_called_off() {
    let mut app = app(42);
    app.update();
    let path = std::env::temp_dir().join(format!("strata-bevy-load-{}.bin", std::process::id()));
    app.world_mut().resource_mut::<Game>().slot = Some(path.clone());
    app.world_mut().resource_mut::<Sim>().skip_days(8 * 336);
    let saved = snapshot(app.world().resource::<Sim>().world());
    carry_out(&mut app, Order::Save);
    app.world_mut().resource_mut::<Sim>().skip_days(5);
    let kept = snapshot(app.world().resource::<Sim>().world());

    carry_out(&mut app, Order::Load);
    app.update();
    let progress = app.world().resource::<Game>().loading();
    let progress = progress.expect("eight years do not fit in one frame");
    assert_eq!(progress.of, 9);
    assert_eq!(count_of::<strata_bevy::game::LoadingRoot>(&mut app), 1);
    assert_eq!(
        snapshot(app.world().resource::<Sim>().world()),
        kept,
        "the game in play waits, and its days do not run"
    );
    // No panel opens under the sheet, and Escape goes back to the game in play.
    tap(&mut app, KeyCode::KeyP);
    assert!(!app.world().resource::<Panels>().is_open());
    tap(&mut app, KeyCode::Escape);
    app.update();
    assert!(app.world().resource::<Game>().loading().is_none());
    assert!(
        !app.world().resource::<Game>().title.open,
        "only the load is dropped"
    );
    assert_eq!(count_of::<strata_bevy::game::LoadingRoot>(&mut app), 0);
    assert_eq!(app.world().resource::<Sim>().generation(), 0);

    carry_out(&mut app, Order::Load);
    let mut frames = 0;
    app.update();
    while app.world().resource::<Game>().loading().is_some() {
        frames += 1;
        assert!(frames < 5_000);
        app.update();
    }
    let _ = std::fs::remove_file(&path);
    assert_eq!(snapshot(app.world().resource::<Sim>().world()), saved);
}

#[test]
fn a_new_game_lasts_200_years_and_an_older_save_keeps_its_100() {
    let mut app = app(42);
    app.update();
    let end = |app: &App| app.world().resource::<Sim>().world().end_month();
    assert_eq!(end(&app), 2_400);
    carry_out(
        &mut app,
        Order::Start {
            seed: 7,
            difficulty: Difficulty::Historical,
        },
    );
    assert_eq!(end(&app), 2_400);
    // A game saved before games had a length.
    let old = World::new_seeded_campaign(7, 1_100, Difficulty::Gentle, CampaignOptions::GAME);
    let path = std::env::temp_dir().join(format!("strata-bevy-old-{}.bin", std::process::id()));
    let bytes = strata_panels::save::encode(&old, &Default::default(), None);
    std::fs::write(&path, bytes).unwrap();
    app.world_mut().resource_mut::<Game>().slot = Some(path.clone());
    carry_out(&mut app, Order::Load);
    let _ = std::fs::remove_file(&path);
    assert_eq!(end(&app), 1_200);
}

/// A game with town charters gets a sixth town. The view must keep running, give that town a
/// hall and houses, and put its people on the island. (Charters are not in the game yet: this
/// loads a world that has them.)
#[test]
fn the_view_keeps_running_when_a_hamlet_becomes_a_town() {
    use strata_bevy::people::{plans, Places};
    use strata_bevy::scenery::Houses;
    use strata_bevy::seasons::Climate;
    use strata_sim::demo_world::TOWN_COUNT;

    let options = CampaignOptions {
        charters: true,
        mint: false,
        ..CampaignOptions::GAME
    };
    let mut world = World::new_seeded_campaign(42, 1_100, Difficulty::Gentle, options);
    while world.town_count() == TOWN_COUNT {
        assert!(!world.finished(), "seed 42 charters a town before the end");
        world.advance_day();
    }
    for _ in 0..90 {
        world.advance_day();
    }
    let town = TOWN_COUNT;
    assert!(world.towns()[town].population > 0);

    let climate = Climate::of(&world);
    assert!(climate.settled[town]);
    let houses = Houses::of(&world);
    assert!(houses.standing[town] > 0, "the new town shows houses");
    let terrain = world.campaign().unwrap().terrain();
    let places = Places::of(terrain, &climate, &houses);
    assert!(places.hall[town].is_some(), "the new town has a plaza");
    let everyone = plans(&world, &places, 40);
    assert!(
        everyone.iter().any(|plan| plan.town == town),
        "people of the new town walk the island"
    );

    let mut app = app(42);
    app.update();
    app.world_mut().resource_mut::<Sim>().replace(world);
    app.world_mut().resource_mut::<Game>().founding = false;
    for _ in 0..40 {
        app.update();
    }
    assert!(app.world().resource::<Sim>().world().town_count() > TOWN_COUNT);
    assert_eq!(count_of::<Camera3d>(&mut app), 1);
}

/// In a real game a town gains its market, workshop and chapel in the first season. The view
/// must be seen to raise them: staked out when they appear, part built weeks later, finished
/// after a season, and from then on unchanged until the years show.
#[test]
fn a_town_is_seen_to_raise_its_working_buildings() {
    use strata_bevy::relief::ReliefMesh;
    use strata_bevy::scenery::Houses;
    use strata_bevy::seasons::Climate;
    use strata_bevy::yard::{self, YardMesh, Yards};

    let mut app = app(42);
    // The game adds the drawing of the yards beside the island's; the bare test app does not.
    app.add_plugins(yard::YardPlugin);
    app.update();
    app.world_mut().resource_mut::<Game>().founding = false;
    // How many triangles the yards have as drawn, every building of them together, and as they would have with every
    // building of the moment finished and new. Not corners: a drawn shape keeps the ones that are alike only once.
    let drawn = |app: &mut App| -> usize {
        let world = app.world_mut();
        let shapes: Vec<_> = world
            .query_filtered::<&Mesh3d, With<YardMesh>>()
            .iter(world)
            .map(|mesh| mesh.0.clone())
            .collect();
        let meshes = world.resource::<Assets<Mesh>>();
        shapes
            .iter()
            .filter_map(|shape| meshes.get(shape)?.indices())
            .map(|corners| corners.len() / 3)
            .sum()
    };
    let palette = strata_bevy::palette::Palette::load().unwrap();
    let finished = |app: &App| -> usize {
        let world = app.world().resource::<Sim>().world();
        let terrain = world.campaign().unwrap().terrain();
        let (climate, houses) = (Climate::of(world), Houses::of(world));
        let whole: ReliefMesh = yard::mesh(
            terrain,
            &palette,
            &climate,
            &houses,
            &Yards::of(world),
            None,
        );
        whole.indices.len() / 3
    };
    let buildings = |app: &App| -> usize {
        let yards = Yards::of(app.world().resource::<Sim>().world());
        yards.towns.iter().map(|yard| yard.models().len()).sum()
    };
    // The view looks at the island before anything is gained: what was there stands whole.
    for _ in 0..3 {
        app.update();
    }
    let first = buildings(&app);
    assert_eq!(
        drawn(&mut app),
        finished(&app),
        "what was there at the start stands finished"
    );
    let mut day = 0;
    while buildings(&app) == first {
        app.world_mut().resource_mut::<Sim>().skip_days(1);
        app.update();
        day += 1;
        assert!(day < 336, "seed 42 gains a market in its first year");
    }
    // The day they are gained they are not there whole: plots are staked out.
    assert_ne!(
        drawn(&mut app),
        finished(&app),
        "a gained building is not raised in a day"
    );
    // Through the season the works change fortnight by fortnight, and are never the whole.
    let mut seen = vec![drawn(&mut app)];
    for _ in 0..5 {
        app.world_mut().resource_mut::<Sim>().skip_days(14);
        app.update();
        seen.push(drawn(&mut app));
        assert_ne!(
            *seen.last().unwrap(),
            finished(&app),
            "still going up at {seen:?}"
        );
    }
    let stages: std::collections::BTreeSet<usize> = seen.iter().copied().collect();
    assert!(stages.len() >= 4, "the works are seen to go on: {seen:?}");
    // They are raised in the end: once the towns stop gaining buildings for a season the
    // yards are drawn whole again. (Towns gain others meanwhile, each a season in the raising.)
    let mut weeks = 0;
    while drawn(&mut app) != finished(&app) {
        app.world_mut().resource_mut::<Sim>().skip_days(14);
        app.update();
        weeks += 2;
        assert!(weeks < 96, "the works never end");
    }
}

/// A game of before new games asked the followed life anything (2026-12-29), as an old save holds it.
fn old_game(seed: u32) -> World {
    let options = CampaignOptions {
        choices: false,
        surprises: false,
        promotions: false,
        childhood: false,
        childhood_surprises: false,
        ..CampaignOptions::GAME
    };
    World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options)
}

/// A game with shared decisions, following an adult who fits, at full speed.
fn choosing(seed: u32, fits: impl Fn(&World, usize) -> bool) -> (App, usize) {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), InputPlugin))
        .init_asset::<Mesh>()
        .init_asset::<Image>()
        .init_asset::<strata_bevy::look::ToonMaterial>()
        .init_asset::<Font>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            250,
        )))
        .add_plugins(StrataPlugin { seed, ..default() });
    app.update();
    let mut sim = app.world_mut().resource_mut::<Sim>();
    let id = sim
        .world()
        .residents(0)
        .find(|&id| fits(sim.world(), id))
        .expect("someone fits");
    sim.world_mut().follow(id).unwrap();
    (app, id)
}

fn age(world: &World, id: usize) -> u32 {
    world.person(id).age(world.month())
}

fn speed(app: &App) -> usize {
    app.world().resource::<SimClock>().speed
}

/// What the open panel shows of the followed life: the page of the year, a moment, or neither.
fn asked(app: &App) -> Option<(bool, bool)> {
    let view = app.world().resource::<Panels>().view.as_ref()?;
    (view.kind == Kind::Life).then_some((view.draft.year, view.draft.card))
}

/// Presses play and lets frames go by until the days stop. Returns the days that went by.
fn run_until_stopped(app: &mut App, frames: u32) -> u32 {
    let day = |app: &App| {
        app.world()
            .resource::<Sim>()
            .world()
            .campaign()
            .unwrap()
            .day()
    };
    let start = day(app);
    app.world_mut().resource_mut::<SimClock>().set_speed(4);
    for _ in 0..frames {
        app.update();
        if speed(app) == 0 {
            break;
        }
    }
    assert_eq!(speed(app), 0, "the days never stopped");
    day(app) - start
}

#[test]
fn the_days_stop_at_every_birthday_at_full_speed() {
    let (mut app, id) = choosing(42, |world, id| (20..30).contains(&age(world, id)));
    let kinds = strata_sim::campaign::MomentKind::ALL;
    for kind in kinds {
        let mut sim = app.world_mut().resource_mut::<Sim>();
        sim.world_mut().delegate(id, kind, true).unwrap();
    }
    assert_eq!(
        run_until_stopped(&mut app, 2),
        0,
        "the first page comes at once"
    );
    let mut pages = Vec::new();
    while pages.len() < 4 {
        if asked(&app) == Some((false, true)) {
            // One of the old cards, which stop the days on their own.
            assert!(!app.world().resource::<Sim>().world().waiting());
            press(&mut app, Action::Close);
        } else {
            assert_eq!(asked(&app), Some((true, false)));
            let world = app.world().resource::<Sim>().world();
            let months = world.month() as i32 - world.person(id).born;
            pages.push((months, world.tick() % (28 * 24)));
            press(&mut app, Action::Run(Command::Year(id, 0)));
            let world = app.world().resource::<Sim>().world();
            if world.card(id).is_some() && asked(&app).is_some() {
                // Ill on the very birthday: the old card, which waited its turn, comes after the page.
                assert_eq!((asked(&app), speed(&app)), (Some((false, true)), 0));
                continue;
            }
            assert!(
                !app.world().resource::<Panels>().is_open(),
                "the page closes"
            );
            assert_eq!(speed(&app), 4, "and the days go on as they went");
        }
        run_until_stopped(&mut app, 60);
    }
    for pair in pages[1..].windows(2) {
        assert_eq!(pair[1].0 - pair[0].0, 12, "one page a year: {pages:?}");
    }
    for (months, into) in &pages[1..] {
        assert_eq!((months % 12, *into), (0, 0), "on the birthday: {pages:?}");
    }
}

#[test]
fn play_does_not_skip_a_waiting_moment() {
    let single = |world: &World, id: usize| {
        (18..24).contains(&age(world, id)) && world.person(id).partner.is_none()
    };
    let (mut app, mut id) = choosing(42, single);
    let mut stopped = false;
    for _ in 0..60 {
        run_until_stopped(&mut app, 60);
        match asked(&app) {
            // One of the old cards, which can be put off: not what this test is about.
            Some((false, true)) if !app.world().resource::<Sim>().world().waiting() => {
                press(&mut app, Action::Close);
            }
            Some((false, true)) => {
                let world = app.world().resource::<Sim>().world();
                if world.moment(id).is_some() {
                    stopped = true;
                    break;
                }
                // Another kind of card, which can be put off for a week.
                press(&mut app, Action::Close);
            }
            Some((true, false)) => press(&mut app, Action::Run(Command::Year(id, 0))),
            // That life ended before anyone asked it anything: take up another.
            Some((false, false)) if !app.world().resource::<Sim>().world().alive(id) => {
                let world = app.world().resource::<Sim>().world();
                let next = world.residents(0).find(|&id| single(world, id));
                id = next.expect("someone fits");
                press(&mut app, Action::Run(Command::Follow(id)));
            }
            other => panic!("{other:?}"),
        }
    }
    assert!(stopped, "nobody asked anything");
    let title = |app: &App| {
        let view = app.world().resource::<Panels>().view.clone().unwrap();
        view.sheet(app.world().resource::<Sim>().world()).title
    };
    assert!(title(&app).starts_with("Decisión · "));
    // Closed, the days stay stopped; play only opens it again.
    press(&mut app, Action::Close);
    for _ in 0..5 {
        app.update();
    }
    assert_eq!(speed(&app), 0);
    assert!(!app.world().resource::<Panels>().is_open());
    assert_eq!(run_until_stopped(&mut app, 3), 0);
    assert_eq!(asked(&app), Some((false, true)));
    press(&mut app, Action::Run(Command::Answer(id, None)));
    let world = app.world().resource::<Sim>().world();
    assert!(world.moment(id).is_none());
}

/// Leaves the page of the year closed and unanswered, and starts another game.
fn leave_a_page_and_start_again(before: impl Fn(&mut SimClock)) -> App {
    let (mut app, _) = choosing(42, |world, id| (30..40).contains(&age(world, id)));
    run_until_stopped(&mut app, 3);
    press(&mut app, Action::Close);
    before(&mut app.world_mut().resource_mut::<SimClock>());
    carry_out(
        &mut app,
        Order::Start {
            seed: 7,
            difficulty: Difficulty::Gentle,
        },
    );
    app.update();
    app
}

#[test]
fn a_page_left_closed_does_not_pause_the_next_game() {
    let app = leave_a_page_and_start_again(|_| {});
    let clock = app.world().resource::<SimClock>();
    assert_eq!((clock.speed, clock.held, clock.call), (4, false, None));
}

#[test]
fn a_pause_of_the_players_own_outlives_a_new_game() {
    let mut app = app(42);
    app.update();
    app.world_mut().resource_mut::<SimClock>().set_speed(0);
    app.world_mut()
        .resource_mut::<Sim>()
        .start(7, Difficulty::Gentle);
    app.update();
    assert_eq!(speed(&app), 0);
}

/// What the button under the status line says.
fn time_button(app: &mut App) -> Option<String> {
    let world = app.world_mut();
    let mut buttons = world.query_filtered::<&Children, With<TimeButton>>();
    let child = buttons.iter(world).next().map(|children| children[0])?;
    world.get::<Text>(child).map(|text| text.0.clone())
}

#[test]
fn the_days_can_go_on_without_a_keyboard() {
    let (mut app, _) = choosing(42, |world, id| (30..40).contains(&age(world, id)));
    app.update();
    let shown = |app: &mut App| time_button(app);
    run_until_stopped(&mut app, 3);
    app.update();
    assert_eq!(shown(&mut app), None, "the page covers the island");
    press(&mut app, Action::Close);
    app.update();
    assert_eq!(shown(&mut app).as_deref(), Some("Seguir"));
    tap_time(&mut app);
    app.update();
    assert_eq!(asked(&app), Some((true, false)), "the page is back");
}

/// Presses the button where it is laid out.
fn tap_time(app: &mut App) {
    let world = app.world_mut();
    let button = world
        .query_filtered::<Entity, With<TimeButton>>()
        .single(world)
        .unwrap();
    // No screen in the tests, so the layout is given by hand.
    let node = ComputedNode {
        size: Vec2::new(100.0, 40.0),
        ..default()
    };
    let at = Vec2::new(66.0, 66.0);
    world
        .entity_mut(button)
        .insert((node, UiGlobalTransform::from_translation(at)));
    let window = world
        .query_filtered::<Entity, With<PrimaryWindow>>()
        .iter(world)
        .next();
    let window = window.unwrap_or_else(|| world.spawn((Window::default(), PrimaryWindow)).id());
    let mut window = world.get_mut::<Window>(window).unwrap();
    window.set_physical_cursor_position(Some(at.as_dvec2()));
    world.write_message(bevy::input::mouse::MouseButtonInput {
        button: MouseButton::Left,
        state: bevy::input::ButtonState::Pressed,
        window: Entity::PLACEHOLDER,
    });
}

#[test]
fn play_does_not_drop_what_is_marked_on_the_page() {
    let (mut app, _) = choosing(42, |world, id| (30..40).contains(&age(world, id)));
    run_until_stopped(&mut app, 3);
    press(&mut app, Action::Lean(2));
    let marked = app.world().resource::<Panels>().view.clone();
    run_until_stopped(&mut app, 3);
    assert_eq!(app.world().resource::<Panels>().view, marked);
}

/// The app on its menu with the followed life deciding, after founding Puerto in a new game that
/// begins as the menu's button says after `presses`.
fn begun(presses: usize) -> App {
    let mut app = app_with(StrataPlugin {
        seed: 3,
        title: true,
        ..default()
    });
    app.update();
    for _ in 0..presses {
        let mut game = app.world_mut().resource_mut::<Game>();
        game.title.press(strata_panels::menu::Choice::Beginning, 0);
    }
    carry_out(
        &mut app,
        Order::Start {
            seed: 3,
            difficulty: Difficulty::Gentle,
        },
    );
    app.update();
    let campaign = app.world().resource::<Sim>().world().campaign().unwrap();
    let site = strata_panels::settlement::sites(campaign, strata_sim::campaign::WorkKind::Farm)[0];
    press(&mut app, Action::Run(Command::Found(site)));
    app
}

fn life_in_play(app: &App) -> Option<usize> {
    let campaign = app.world().resource::<Sim>().world().campaign();
    campaign.unwrap().followed()
}

#[test]
fn a_new_game_begins_with_an_adult_or_with_someone_young() {
    let app = begun(0);
    let id = life_in_play(&app).unwrap();
    assert!(age(app.world().resource::<Sim>().world(), id) >= 18);
    let app = begun(1);
    let id = life_in_play(&app).unwrap();
    assert!((11..15).contains(&age(app.world().resource::<Sim>().world(), id)));
}

#[test]
fn a_new_game_can_begin_at_birth_and_the_days_stop_when_it_comes() {
    let mut app = begun(2);
    assert_eq!(life_in_play(&app), None);
    assert!(app.world().resource::<Game>().tour.is_none());
    assert!(panel_words(&mut app).iter().any(|text| text == "Nacer"));
    press(&mut app, Action::Run(Command::ExpectNext(1)));
    app.update();
    let line = |app: &App| {
        let clock = app.world().resource::<SimClock>();
        let scale = strata_bevy::camera::Scale::Region;
        strata_bevy::hud::status(app.world().resource::<Sim>(), clock, scale)
    };
    assert!(
        line(&app).contains("Esperando a nacer en "),
        "{}",
        line(&app)
    );
    run_until_stopped(&mut app, 600);
    let id = life_in_play(&app).expect("somebody was born");
    let sim = app.world().resource::<Sim>().world();
    assert_eq!((age(sim, id), sim.person(id).town), (0, 1));
    assert!(!line(&app).contains("Esperando"));
    let words = panel_words(&mut app);
    assert!(words.iter().any(|text| text.starts_with("Ha nacido")));
    assert!(words.iter().any(|text| text.starts_with("A su lado")));
}

#[test]
fn a_death_shows_the_farewell_first() {
    let (mut app, id) = choosing(42, |world, id| age(world, id) >= 60);
    let mut years = 0;
    loop {
        run_until_stopped(&mut app, 60);
        if app
            .world()
            .resource::<Sim>()
            .world()
            .person(id)
            .died
            .is_some()
        {
            break;
        }
        years += 1;
        assert!(years < 60, "never died");
        let order = match asked(&app) {
            Some((true, false)) => Command::Year(id, 0),
            Some((false, true)) => Command::Answer(id, None),
            other => panic!("{other:?}"),
        };
        press(&mut app, Action::Run(order));
    }
    assert_eq!(asked(&app), Some((false, false)));
    assert!(panel_words(&mut app)
        .iter()
        .any(|text| text.starts_with("Despedida")));
    // Whoever carries the line on gets a page of their own.
    let heir = app.world().resource::<Sim>().world().lineage_candidates(id)[0].id;
    press(&mut app, Action::Run(Command::Follow(heir)));
    // It opens before another day goes by, or on a birthday so near that the year left has no room
    // for a plan.
    let due = app.world().resource::<Sim>().world().year_due(heir);
    let days = run_until_stopped(&mut app, 3);
    assert_eq!(days == 0, due);
    assert!(days < 28, "{days}");
    assert_eq!(asked(&app), Some((true, false)));
}

#[test]
fn without_the_layer_the_clock_is_as_before() {
    // An island where the followed life is asked old cards and outlives these three years: a death
    // would stop the days too, with its farewell.
    let mut app = app(2);
    app.world_mut().resource_mut::<Sim>().replace(old_game(2));
    app.update();
    let id = strata_bevy::sim::first_adult(app.world().resource::<Sim>().world()).unwrap();
    let mut sim = app.world_mut().resource_mut::<Sim>();
    assert!(!sim.world().campaign().unwrap().choices_enabled());
    sim.world_mut().follow(id).unwrap();
    let day = |app: &App| {
        app.world()
            .resource::<Sim>()
            .world()
            .campaign()
            .unwrap()
            .day()
    };
    app.world_mut().resource_mut::<SimClock>().set_speed(4);
    app.update();
    let mut cards = 0;
    for _ in 0..90 {
        let before = day(&app);
        app.update();
        assert_eq!(day(&app) - before, strata_bevy::sim::MAX_DAYS_PER_FRAME);
        if speed(&app) == 0 {
            // Only an old card stops the days.
            let sim = app.world().resource::<Sim>();
            assert!(sim.world().alive(id), "another island: they died");
            assert_eq!(asked(&app), Some((false, true)));
            cards += 1;
            press(&mut app, Action::Close);
            app.world_mut().resource_mut::<SimClock>().set_speed(4);
        }
    }
    assert!(cards > 0, "another island: nothing was asked");
}

/// Whether a game has every rule that asks the followed life something, or none.
fn asks(sim: &Sim) -> bool {
    let campaign = sim.world().campaign().unwrap();
    let on = [
        campaign.choices_enabled(),
        campaign.surprises_enabled(),
        campaign.promotions_enabled(),
        campaign.childhood_enabled(),
        campaign.childhood_surprises_enabled(),
    ];
    assert!(on.iter().all(|&rule| rule == on[0]), "{on:?}");
    on[0]
}

#[test]
fn every_new_game_asks_and_a_loaded_one_keeps_its_own_rules() {
    let mut sim = Sim::new(42);
    assert!(asks(&sim));
    let mut old = old_game(3);
    for _ in 0..2 {
        old.advance_day();
    }
    let saved = strata_sim::replay::encode(&old);
    sim.replace(strata_sim::replay::restore(&saved).unwrap());
    assert!(!asks(&sim), "a loaded game has what it was saved with");
    sim.start(8, Difficulty::Gentle);
    assert!(asks(&sim), "a new one asks again");
    // One in play comes back with what waits for an answer.
    let id = strata_bevy::sim::first_adult(sim.world()).unwrap();
    sim.world_mut().follow(id).unwrap();
    assert!(sim.world().waiting(), "the first page");
    let saved = strata_sim::replay::encode(sim.world());
    let back = strata_sim::replay::restore(&saved).unwrap();
    assert!(back.waiting());
    assert_eq!(strata_sim::replay::encode(&back), saved);
}

#[test]
fn the_menu_offers_how_a_life_begins() {
    let app = app_on_menu(42);
    assert!(app.world().resource::<Game>().title.births);
}

/// A game saved before people headed the posts goes on without them; the next new one has them.
#[test]
fn a_game_of_before_the_posts_keeps_its_own_rules() {
    let on = |sim: &Sim| sim.world().campaign().unwrap().posts_enabled();
    let mut sim = Sim::new(42);
    assert!(on(&sim));
    let before = CampaignOptions {
        posts: false,
        ..CampaignOptions::GAME
    };
    let plain = World::new_seeded_campaign(3, 1_100, Difficulty::Gentle, before);
    let saved = strata_sim::replay::encode(&plain);
    sim.replace(strata_sim::replay::restore(&saved).unwrap());
    assert!(!on(&sim), "a loaded game keeps its own");
    sim.start(8, Difficulty::Gentle);
    assert!(on(&sim), "a new one has them again");
}

#[test]
fn mente_joins_the_other_flags_and_a_loaded_game_keeps_its_own() {
    let on = |sim: &Sim| {
        let campaign = sim.world().campaign().unwrap();
        (campaign.psyche_enabled(), campaign.choices_enabled())
    };
    assert_eq!(on(&Sim::new(3)), (false, true));
    // As the game itself is started, with its flag.
    let mut app = app_with(StrataPlugin {
        mind: true,
        ..default()
    });
    let mut sim = app.world_mut().resource_mut::<Sim>();
    assert_eq!(on(&sim), (true, true));
    let saved = strata_sim::replay::encode(&old_game(3));
    sim.replace(strata_sim::replay::restore(&saved).unwrap());
    assert_eq!(on(&sim), (false, false), "a loaded game keeps its own");
    sim.start(8, Difficulty::Gentle);
    assert_eq!(on(&sim), (true, true), "a new one has both again");
}

/// Another tab is read from its top, and one drawn again stays where it was being read.
#[test]
fn each_tab_of_a_life_keeps_its_own_place() {
    let mut app = app_with(StrataPlugin {
        mind: true,
        ..default()
    });
    app.update();
    let mut sim = app.world_mut().resource_mut::<Sim>();
    let id = strata_bevy::sim::first_adult(sim.world()).unwrap();
    sim.world_mut().follow(id).unwrap();
    app.world_mut().resource_mut::<SimClock>().set_speed(0);
    app.world_mut().resource_mut::<Panels>().view = Some(View::new(Kind::Life, 0));
    app.update();
    fn place(app: &mut App) -> Mut<'_, ScrollPosition> {
        let world = app.world_mut();
        let mut bodies = world.query_filtered::<&mut ScrollPosition, With<Scrolls>>();
        bodies.single_mut(world).unwrap()
    }
    place(&mut app).0.y = 90.0;
    press(&mut app, Action::Tab(strata_panels::mind::TAB));
    app.update();
    assert_eq!(place(&mut app).0, Vec2::ZERO);
    place(&mut app).0.y = 60.0;
    app.world_mut().resource_mut::<Sim>().skip_days(1);
    app.update();
    assert_eq!(
        place(&mut app).0,
        Vec2::Y * 60.0,
        "a new day leaves it there"
    );
}

/// An event of a life is read from its top, and the way back leads to where the page was left, also
/// from the cause of the event.
#[test]
fn an_event_starts_at_its_top_and_the_way_back_keeps_the_place() {
    let mut app = app_with(StrataPlugin {
        mind: true,
        ..default()
    });
    app.update();
    let mut sim = app.world_mut().resource_mut::<Sim>();
    let id = strata_bevy::sim::first_adult(sim.world()).unwrap();
    sim.world_mut().follow(id).unwrap();
    app.world_mut().resource_mut::<SimClock>().set_speed(0);
    let mut view = View::new(Kind::Life, 0);
    view.tab = strata_panels::mind::TAB;
    app.world_mut().resource_mut::<Panels>().view = Some(view);
    app.update();
    fn place(app: &mut App) -> Mut<'_, ScrollPosition> {
        let world = app.world_mut();
        let mut bodies = world.query_filtered::<&mut ScrollPosition, With<Scrolls>>();
        bodies.single_mut(world).unwrap()
    }
    let at = |app: &mut App, action, read_to: f32| {
        press(app, action);
        app.update();
        let found = place(app).0.y;
        place(app).0.y = read_to;
        found
    };
    place(&mut app).0.y = 90.0;
    let founding = Action::Open(0);
    assert_eq!(at(&mut app, founding, 25.0), 0.0);
    assert_eq!(at(&mut app, Action::Open(1), 15.0), 0.0);
    assert_eq!(at(&mut app, Action::Back, 70.0), 90.0);
    assert_eq!(at(&mut app, founding, 25.0), 0.0);
    // Leaving for the life forgets it: the page is then opened anew.
    assert_eq!(at(&mut app, Action::Tab(0), 30.0), 0.0);
    assert_eq!(
        at(&mut app, Action::Tab(strata_panels::mind::TAB), 0.0),
        0.0
    );
}

/// Presses a button of the lab where it is drawn: the lab hears the press, not the pixel.
fn press_lab(app: &mut App, press: strata_panels::lab::Press) {
    app.world_mut()
        .resource_scope(|world, mut bench: Mut<strata_bevy::lab::Bench>| {
            let order = bench.lab.as_mut().unwrap().press(press, 7);
            if let Some(order) = order {
                world.resource_scope(|world, mut game: Mut<Game>| {
                    world.resource_scope(|world, mut sim: Mut<Sim>| {
                        let mut panels = world.resource_mut::<Panels>();
                        bench.carry_out(order, &mut game, &mut sim, &mut panels, 0.0);
                    })
                });
            }
        });
    app.update();
}

#[test]
fn the_lab_gives_verdicts_and_its_islands_can_be_lived_on_and_saved() {
    use strata_bevy::lab::{table, Bench, LabPlugin};
    use strata_panels::lab::{Level, Press, Question, Speed, View};

    let mut app = app_on_menu(42);
    app.add_plugins(LabPlugin);
    app.update();
    let before = app.world().resource::<Sim>().generation();
    carry_out(&mut app, Order::Lab);
    assert!(app.world().resource::<Bench>().lab.is_some());
    // The first question, with the time as fast as the machine gives.
    press_lab(&mut app, Press::Ask(Question::all()[0]));
    press_lab(&mut app, Press::Years(25));
    press_lab(&mut app, Press::Start);
    app.update();
    assert_eq!(count_of::<table::Model>(&mut app), 2);
    // A town up close, the same on both islands, with someone on it.
    press_lab(&mut app, Press::Look(View::Town(1)));
    let start = std::time::Instant::now();
    while count_of::<table::Piece>(&mut app) <= 20 {
        app.update();
        assert!(start.elapsed() < Duration::from_secs(60), "nobody is home");
    }
    assert_eq!(count_of::<table::Model>(&mut app), 2);
    press_lab(&mut app, Press::Speed(Speed::Skip));
    // How long it all takes depends on what else the machine does (a Mac of GitHub needs five minutes, a free
    // computer one), so what fails is an experiment that stops: no day lived and no repeat finished.
    let mut reached = None;
    let mut last = std::time::Instant::now();
    loop {
        let islands = app.world().resource::<Bench>().islands.as_ref().unwrap();
        if islands.finished() {
            break;
        }
        let now = Some((islands.day(), islands.progress().0));
        if now != reached {
            (reached, last) = (now, std::time::Instant::now());
        }
        assert!(
            last.elapsed() < Duration::from_secs(120),
            "the islands stopped at {reached:?}"
        );
        app.update();
    }
    let bench = app.world().resource::<Bench>();
    let (lab, islands) = (bench.lab.as_ref().unwrap(), bench.islands.as_ref().unwrap());
    let verdicts = lab.verdicts(0, &islands.lived());
    assert_eq!(verdicts.len(), 3);
    assert!(verdicts.iter().all(|v| v.level != Level::Waiting));
    assert_eq!(islands.history(0).len(), 25);
    // The menu's island waited all this time.
    assert_eq!(app.world().resource::<Sim>().generation(), before);

    press_lab(&mut app, Press::Land(1));
    app.update();
    let game = app.world().resource::<Game>();
    assert!(!game.lab && !game.title.open && game.title.started);
    let world = app.world().resource::<Sim>().world();
    assert_eq!(world.calendar().year, 25);
    assert!(world.campaign().unwrap().followed().is_some());
    // It saves with its own rule, and loads as the same world.
    let bytes = strata_panels::save::encode(world, &Default::default(), None);
    let loaded = strata_panels::save::decode(&bytes).unwrap().world;
    assert_eq!(snapshot(&loaded), snapshot(world));
    // The table waits for the player to come back.
    assert!(app.world().resource::<Bench>().islands.is_some());
}

#[test]
fn the_map_by_owner_adds_no_meshes() {
    let mut app = app_with(StrataPlugin {
        seed: 42,
        ..default()
    });
    app.world_mut().resource_mut::<SimClock>().set_speed(0);
    app.update();
    let land = |app: &mut App| {
        let world = app.world_mut();
        let mut pieces = world.query_filtered::<(&Piece, &Mesh3d), With<Relief>>();
        let meshes = world.resource::<Assets<Mesh>>();
        let mut all: Vec<_> = pieces
            .iter(world)
            .map(|(piece, mesh)| {
                let colors = meshes.get(&mesh.0).unwrap();
                let colors = colors.attribute(Mesh::ATTRIBUTE_COLOR).unwrap();
                ((piece.square, piece.detail), colors.get_bytes().to_vec())
            })
            .collect();
        all.sort_by_key(|(piece, _)| *piece);
        all
    };
    let settle = |app: &mut App| {
        for _ in 0..20_000 {
            app.update();
            if app.world().resource::<Island>().is_done() {
                return;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        panic!("the land is never painted");
    };
    settle(&mut app);
    let (plain, count) = (land(&mut app), app.world().resource::<Assets<Mesh>>().len());
    let entities = count_of::<Relief>(&mut app);
    tap(&mut app, KeyCode::KeyN);
    settle(&mut app);
    let owned = land(&mut app);
    assert!(owned != plain, "the land shows its owners");
    let world = app.world_mut();
    let mut legend = world.query_filtered::<&Text, With<strata_bevy::hud::Legend>>();
    assert!(legend.single(world).unwrap().0.contains("oro, tuyo"));
    assert_eq!(app.world().resource::<Assets<Mesh>>().len(), count);
    assert_eq!(count_of::<Relief>(&mut app), entities);
    // An island without the rules (a save of before) has no owners to tell apart.
    let property = std::mem::replace(
        app.world_mut().resource_mut::<Sim>().world_mut(),
        World::new_seeded_campaign(
            3,
            1_100,
            Difficulty::Gentle,
            CampaignOptions {
                holdings: false,
                ..CampaignOptions::GAME
            },
        ),
    );
    app.update();
    let world = app.world_mut();
    assert_eq!(legend.single(world).unwrap().0, "");
    *world.resource_mut::<Sim>().world_mut() = property;
    tap(&mut app, KeyCode::KeyN);
    settle(&mut app);
    assert!(land(&mut app) == plain, "and goes back to what it was");
}

/// The day the island is on.
fn day_of(app: &App) -> u32 {
    let world = app.world().resource::<Sim>().world();
    world.campaign().unwrap().day()
}

fn clock(app: &App) -> SimClock {
    *app.world().resource::<SimClock>()
}

/// What a button under the status line says.
fn words_on<T: Component>(app: &mut App) -> Option<String> {
    let world = app.world_mut();
    let mut buttons = world.query_filtered::<&Children, With<T>>();
    let child = buttons.iter(world).next().map(|children| children[0])?;
    world.get::<Text>(child).map(|text| text.0.clone())
}

/// Presses a button under the status line where it is laid out, and lets a frame go by.
fn tap_on<T: Component>(app: &mut App) {
    let world = app.world_mut();
    let button = world
        .query_filtered::<Entity, With<T>>()
        .single(world)
        .unwrap();
    // No screen in the tests, so the layout is given by hand.
    let node = ComputedNode {
        size: Vec2::new(100.0, 40.0),
        ..default()
    };
    let at = Vec2::new(190.0, 66.0);
    world
        .entity_mut(button)
        .insert((node, UiGlobalTransform::from_translation(at)));
    let window = world
        .query_filtered::<Entity, With<PrimaryWindow>>()
        .iter(world)
        .next();
    let window = window.unwrap_or_else(|| world.spawn((Window::default(), PrimaryWindow)).id());
    let mut window = world.get_mut::<Window>(window).unwrap();
    window.set_physical_cursor_position(Some(at.as_dvec2()));
    world.write_message(bevy::input::mouse::MouseButtonInput {
        button: MouseButton::Left,
        state: bevy::input::ButtonState::Pressed,
        window: Entity::PLACEHOLDER,
    });
    app.update();
    app.world_mut()
        .write_message(bevy::input::mouse::MouseButtonInput {
            button: MouseButton::Left,
            state: bevy::input::ButtonState::Released,
            window: Entity::PLACEHOLDER,
        });
    app.update();
}

#[test]
fn the_slow_day_is_a_key_or_a_button_away_and_the_four_speeds_keep_their_keys() {
    use strata_bevy::hud::DayButton;
    use strata_bevy::sim::LIVING;
    let mut app = app(42);
    app.update();
    let keys = [
        (KeyCode::Digit2, 2),
        (KeyCode::Digit3, 3),
        (KeyCode::Digit4, 4),
        (KeyCode::Digit1, 1),
        (KeyCode::Digit0, LIVING),
    ];
    for (key, index) in keys {
        tap(&mut app, key);
        assert_eq!(speed(&app), index);
    }
    let line = |app: &App| {
        let scale = strata_bevy::camera::Scale::Region;
        strata_bevy::hud::status(app.world().resource::<Sim>(), &clock(app), scale)
    };
    let hour = clock(&app).minute() / 60;
    assert!(
        line(&app).contains(&format!(" · Vivir el día · {hour:02}:")),
        "{}",
        line(&app)
    );
    // Without a keyboard: the button beside the pause goes out of the slow day and back into it.
    assert_eq!(
        words_on::<DayButton>(&mut app).as_deref(),
        Some("Tiempo normal")
    );
    assert_eq!(time_button(&mut app).as_deref(), Some("Pausar"));
    let (today, before) = (day_of(&app), clock(&app).hour);
    tap_on::<DayButton>(&mut app);
    assert_eq!(speed(&app), 1);
    assert!(line(&app).contains(" · Velocidad 1 · "), "{}", line(&app));
    assert_eq!(
        words_on::<DayButton>(&mut app).as_deref(),
        Some("Vivir el día")
    );
    tap_on::<DayButton>(&mut app);
    assert_eq!((speed(&app), day_of(&app) <= today + 1), (LIVING, true));
    let gone = clock(&app).hour - before;
    assert!(
        gone > 0.0 && gone < 0.2,
        "the hour went on, with no jump: {gone}"
    );
    // A pause in the middle of it comes back to it.
    tap(&mut app, KeyCode::Space);
    assert_eq!((speed(&app), clock(&app).living()), (0, true));
    assert_eq!(
        words_on::<DayButton>(&mut app).as_deref(),
        Some("Tiempo normal")
    );
    let stopped = clock(&app).hour;
    for _ in 0..40 {
        app.update();
    }
    assert_eq!(clock(&app).hour, stopped, "a pause stops the hour");
    tap(&mut app, KeyCode::Space);
    assert_eq!(speed(&app), LIVING);
    assert!(clock(&app).hour > stopped);
}

#[test]
fn a_new_game_opens_at_dawn_whatever_the_hour_of_the_last() {
    use strata_bevy::sim::{DAWN, LIVING};
    let mut app = app(42);
    app.update();
    for _ in 0..90 {
        app.update();
    }
    let later = clock(&app).hour;
    assert!((later - DAWN - 3.0).abs() < 0.1, "{later}");
    app.world_mut().resource_mut::<SimClock>().set_speed(LIVING);
    app.world_mut()
        .resource_mut::<Sim>()
        .start(7, Difficulty::Gentle);
    app.update();
    let now = clock(&app);
    assert_eq!((now.hour, now.minute(), now.speed), (DAWN, 360, LIVING));
    // A loaded one too: the hour is not in a save.
    for _ in 0..30 {
        app.update();
    }
    assert!(clock(&app).hour > DAWN + 0.9);
    app.world_mut().resource_mut::<Sim>().replace(old_game(1));
    app.update();
    assert_eq!(clock(&app).hour, DAWN);
}

#[test]
fn behind_the_menu_the_hour_goes_by_and_the_slow_day_waits_at_midnight() {
    use strata_bevy::sim::LIVING;
    let mut app = app_on_menu(42);
    app.update();
    let before = clock(&app).hour;
    for _ in 0..30 {
        app.update();
    }
    assert!((clock(&app).hour - before - 1.0).abs() < 0.01);
    let mut time = app.world_mut().resource_mut::<SimClock>();
    time.set_speed(LIVING);
    time.hour = 23.5;
    for _ in 0..40 {
        app.update();
    }
    let now = clock(&app);
    assert_eq!((now.hour, now.minute(), now.speed), (24.0, 1439, LIVING));
    assert_eq!(day_of(&app), 0, "nobody lives a day behind the menu");
    // A faster speed never waits for the calendar.
    app.world_mut().resource_mut::<SimClock>().set_speed(1);
    app.update();
    assert!(clock(&app).hour < 0.04);
    assert_eq!(day_of(&app), 0);
}

/// Goes on with the slow day after a stop that is not for the followed life to decide: one of the
/// old cards, which are put off.
fn live_on(app: &mut App) {
    assert!(!app.world().resource::<Sim>().world().waiting());
    if app.world().resource::<Panels>().is_open() {
        press(app, Action::Close);
    }
    let mut time = app.world_mut().resource_mut::<SimClock>();
    time.set_speed(strata_bevy::sim::LIVING);
}

#[test]
fn at_the_living_speed_a_page_comes_in_the_morning_and_no_day_goes_by_before_its_answer() {
    use strata_bevy::sim::{CARD_HOUR, LIVING};
    let (mut app, id) = choosing(42, |world, id| (20..30).contains(&age(world, id)));
    for kind in strata_sim::campaign::MomentKind::ALL {
        let mut sim = app.world_mut().resource_mut::<Sim>();
        sim.world_mut().delegate(id, kind, true).unwrap();
    }
    let waiting = |app: &App| app.world().resource::<Sim>().world().waiting();
    // Lets the hours go by until the days stop, and says how many frames that took.
    let until_stopped = |app: &mut App, most: u32| {
        let today = day_of(app);
        for frame in 0..most {
            assert!(!app.world().resource::<Panels>().is_open(), "not yet");
            app.update();
            assert_eq!(day_of(app), today, "no day goes by while it waits");
            if speed(app) == 0 {
                return frame;
            }
        }
        panic!("the days never stopped");
    };
    // The first page is due as soon as the life is followed, at dawn: it waits for the morning.
    assert!(waiting(&app) && clock(&app).hour < CARD_HOUR);
    app.world_mut().resource_mut::<SimClock>().set_speed(LIVING);
    let frames = until_stopped(&mut app, 60);
    assert!((25..=31).contains(&frames), "an hour of the day: {frames}");
    let now = clock(&app);
    assert!(
        (CARD_HOUR..CARD_HOUR + 0.04).contains(&now.hour),
        "{}",
        now.hour
    );
    assert!((420..=422).contains(&now.minute()) && now.held && now.living());
    assert_eq!(asked(&app), Some((true, false)));
    press(&mut app, Action::Run(Command::Year(id, 0)));
    if speed(&app) == 0 {
        live_on(&mut app);
    }
    assert_eq!(speed(&app), LIVING, "the day goes on from that hour");
    assert!(clock(&app).hour < CARD_HOUR + 0.2);

    // On to the eve of the next birthday, a little before midnight.
    let world = app.world().resource::<Sim>().world();
    let months = world.month() as i32 - world.person(id).born;
    let birthday = (world.month() + 12 - months.rem_euclid(12) as u32) * 28;
    let eve = birthday - 1 - day_of(&app);
    app.world_mut().resource_mut::<Sim>().skip_days(eve);
    app.update();
    assert!(!waiting(&app) && app.world().resource::<Sim>().world().alive(id));
    live_on(&mut app);
    app.world_mut().resource_mut::<SimClock>().hour = 23.5;
    for _ in 0..20 {
        app.update();
        if day_of(&app) == birthday {
            break;
        }
        if speed(&app) == 0 {
            live_on(&mut app);
        }
    }
    // Midnight brings the page, and nothing is shown or stopped for it yet.
    assert_eq!(day_of(&app), birthday);
    let now = clock(&app);
    assert!(waiting(&app) && now.hour < 0.04, "{}", now.hour);
    assert_eq!((now.speed, now.held, now.call), (LIVING, false, None));
    let frames = until_stopped(&mut app, 300);
    assert!((205..=212).contains(&frames), "seven hours: {frames}");
    let now = clock(&app);
    assert!(
        (CARD_HOUR..CARD_HOUR + 0.04).contains(&now.hour),
        "{}",
        now.hour
    );
    assert_eq!(asked(&app), Some((true, false)), "the page of the year");

    // Closed and left, it holds the day even at the stroke of midnight; play only brings it back.
    press(&mut app, Action::Close);
    let mut time = app.world_mut().resource_mut::<SimClock>();
    time.hour = 23.99;
    time.set_speed(LIVING);
    for _ in 0..8 {
        app.update();
    }
    assert_eq!((speed(&app), day_of(&app)), (0, birthday));
    assert_eq!(asked(&app), Some((true, false)));
    assert!(clock(&app).hour <= 24.0);
    press(&mut app, Action::Run(Command::Year(id, 0)));
    if speed(&app) == 0 {
        live_on(&mut app);
    }
    for _ in 0..3 {
        app.update();
    }
    assert_eq!(
        day_of(&app),
        birthday + 1,
        "answered, the day it held is lived"
    );
    assert!(clock(&app).hour < 0.15);
}
