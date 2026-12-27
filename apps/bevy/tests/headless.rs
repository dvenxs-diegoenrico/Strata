//! The Bevy app without a window: it builds the world, advances the simulation exactly as the
//! simulation does on its own, and never changes world state from the view.
use std::time::Duration;

use bevy::input::InputPlugin;
use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use strata_bevy::camera::Orbit;
use strata_bevy::game::Game;
use strata_bevy::panels::Panels;
use strata_bevy::parcels::Parcel;
use strata_bevy::preview::Preview;
use strata_bevy::repaint::Backlog;
use strata_bevy::sim::{Sim, SimClock};
use strata_bevy::{Relief, StrataPlugin};
use strata_panels::menu::Order;
use strata_panels::tutorial::Stage;
use strata_panels::{Action, Command, Kind};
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
        .add_plugins(StrataPlugin { seed, ..default() });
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
        .add_plugins(StrataPlugin { seed, title: true });
    app
}

fn count_of<T: Component>(app: &mut App) -> usize {
    let world = app.world_mut();
    world.query_filtered::<(), With<T>>().iter(world).count()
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

/// Runs the app until nothing is left to be drawn behind the scenes.
fn draw_all(app: &mut App) {
    // The days stand still, or there would always be something new to draw.
    app.world_mut().resource_mut::<SimClock>().set_speed(0);
    for _ in 0..20_000 {
        app.update();
        if app.world().resource::<Backlog>().is_done() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(app.world().resource::<Backlog>().is_done());
    app.update();
}

#[test]
fn the_app_spawns_one_island_one_camera_and_a_relief_mesh() {
    let mut app = app(42);
    app.update();
    draw_all(&mut app);
    let world = app.world_mut();
    let reliefs = world
        .query_filtered::<&Children, With<Relief>>()
        .iter(world)
        .map(|parcels| parcels.to_vec())
        .collect::<Vec<_>>();
    assert_eq!(reliefs.len(), 1);
    // Its parcels, as built and from afar: only one of the two is shown.
    let mut parcels = world.query::<(&Parcel, &Mesh3d, &Visibility)>();
    parcels.update_archetypes(world);
    let world = &*world;
    let meshes = world.resource::<Assets<Mesh>>();
    let vertices = |coarse: bool, shown: bool| -> usize {
        reliefs[0]
            .iter()
            .filter_map(|&parcel| parcels.get_manual(world, parcel).ok())
            .filter(|(parcel, _, visibility)| {
                parcel.coarse == coarse && (**visibility != Visibility::Hidden) == shown
            })
            .map(|(_, mesh, _)| meshes.get(&mesh.0).expect("it is loaded").count_vertices())
            .sum()
    };
    let (near, far) = (vertices(false, false), vertices(true, true));
    assert!(near > 10_000 && far > 10_000 && far < near);
    assert_eq!(vertices(false, true) + vertices(true, false), 0);
    assert_eq!(
        app.world_mut().query::<&Orbit>().iter(app.world()).count(),
        1
    );
}

#[test]
fn a_new_season_is_drawn_behind_the_scenes_and_takes_the_place_of_the_last() {
    let mut app = app(42);
    app.update();
    draw_all(&mut app);
    // Of each level of detail of the land: how many parcels, and what they are painted.
    let land = |app: &mut App| {
        let world = app.world_mut();
        let root = world
            .query_filtered::<Entity, With<Relief>>()
            .single(world)
            .unwrap();
        let mut parcels = world.query::<(&Parcel, &Mesh3d, &ChildOf)>();
        let meshes = world.resource::<Assets<Mesh>>();
        [false, true].map(|coarse| {
            let mut paint = (0, 0.0_f64);
            for (_, mesh, _) in parcels
                .iter(world)
                .filter(|(parcel, _, of)| parcel.coarse == coarse && of.parent() == root)
            {
                let colors = meshes
                    .get(&mesh.0)
                    .unwrap()
                    .attribute(Mesh::ATTRIBUTE_COLOR);
                let Some(VertexAttributeValues::Float32x4(colors)) = colors else {
                    panic!("the land is painted");
                };
                paint.0 += 1;
                paint.1 += colors.iter().map(|c| f64::from(c[0])).sum::<f64>();
            }
            paint
        })
    };
    let spring = land(&mut app);
    app.world_mut().resource_mut::<Sim>().skip_days(84);
    app.update();
    assert_eq!(
        land(&mut app)[0].0,
        spring[0].0,
        "the last season waits on screen"
    );
    draw_all(&mut app);
    let summer = land(&mut app);
    for (before, after) in spring.iter().zip(&summer) {
        assert_eq!(before.0, after.0, "a parcel for each parcel");
        assert_ne!(before.1, after.1, "painted anew");
    }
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
    assert_eq!(count_of::<Relief>(&mut app), 1);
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
    assert_eq!(count_of::<Relief>(&mut app), 1);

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
    // How many corners the yards' mesh has as drawn, and as it would be with every building
    // of the moment finished and new.
    let drawn = |app: &mut App| -> usize {
        let world = app.world_mut();
        let handle = world
            .query_filtered::<&Mesh3d, With<YardMesh>>()
            .iter(world)
            .next()
            .map(|mesh| mesh.0.clone());
        handle
            .and_then(|handle| world.resource::<Assets<Mesh>>().get(&handle))
            .and_then(|mesh| mesh.attribute(Mesh::ATTRIBUTE_POSITION))
            .map_or(0, |positions| positions.len())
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
        whole.positions.len()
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
