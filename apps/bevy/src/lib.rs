//! Strata in Bevy: the 3D view of the Biblia de arte v2, built in parts (docs/BEVY_PORT.md).
//!
//! The simulation stays in `strata-sim`, untouched and pure. This crate only reads it and feeds it
//! time; nothing here writes world state except the clock and the player's orders on the panels.
use std::sync::Arc;

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

pub mod afar;
pub mod asked;
pub mod atlas;
pub mod blows;
pub mod camera;
pub mod carried;
pub mod catalog;
pub mod chunks;
pub mod coarse;
pub mod cover;
pub mod crisis;
pub mod daypage;
pub mod deeds;
pub mod dressing;
pub mod drift;
pub mod ending;
pub mod entries;
pub mod game;
pub mod ground;
pub mod habits;
pub mod havoc;
pub mod hd2d;
pub mod hud;
pub mod icons;
pub mod journeys;
pub mod kit;
pub mod lab;
pub mod library;
pub mod life;
pub mod look;
pub mod march;
pub mod market;
pub mod mirror;
pub mod names;
pub mod openings;
pub mod pack;
pub mod palette;
pub mod panels;
pub mod people;
pub mod plan;
pub mod preview;
pub mod relief;
pub mod renewal;
pub mod roads;
pub mod scenery;
pub mod seasons;
pub mod seats;
pub mod sim;
pub mod sky;
pub mod sound;
pub mod start;
pub mod stops;
pub mod streets;
pub mod sun;
pub mod surface;
pub mod telling;
pub mod theme;
pub mod timekeeper;
pub mod today;
pub mod touch;
pub mod until;
pub mod wardrobe;
pub mod warnings;
pub mod wild;
pub mod wind;
pub mod windows;
pub mod woods;
pub mod yard;

use atlas::Atlas;
use camera::Orbit;
use look::ToonMaterial;
use palette::Palette;
use scenery::Houses;
use seasons::Climate;
use sim::{Sim, SimClock};
use strata_sim::terrain::Terrain;

/// Seed of the first world, as in the macroquad game.
pub const SEED: u32 = 42;

/// Everything the game adds on top of Bevy's own plugins.
pub struct StrataPlugin {
    pub seed: u32,
    /// Open on the start menu, as the game does. Tests and captures start on the island.
    pub title: bool,
    /// New games have an inner life for everyone (`--mente`).
    pub mind: bool,
}

impl Default for StrataPlugin {
    fn default() -> Self {
        Self {
            seed: SEED,
            title: false,
            mind: false,
        }
    }
}

impl Plugin for StrataPlugin {
    fn build(&self, app: &mut App) {
        let palette = Palette::load().expect("the palette in data/art is valid");
        let atlas = Atlas::load().expect("the packed pixel art in assets/packed is valid");
        let folk = people::Folk::new(people::Drawings::load(&atlas, &palette));
        let mut game = game::Game::new(self.seed, self.title);
        let sim = Sim::with(self.seed, sim::Extras { mind: self.mind });
        let campaign = sim.world().campaign();
        game.title.births = campaign.is_some_and(|campaign| campaign.childhood_enabled());
        app.add_plugins((sun::SunPlugin, warnings::WarningsPlugin))
            .insert_resource(ClearColor(color(palette.ink)))
            .insert_resource(GroundArt {
                atlas: Arc::new(atlas),
                image: Handle::default(),
            })
            .init_resource::<library::Library>()
            .init_resource::<panels::Pointed>()
            .init_resource::<roads::Paths>()
            .insert_resource(sim)
            .init_resource::<deeds::MapBy>()
            .insert_resource(SimClock::default())
            .insert_resource(folk)
            .insert_resource(panels::Panels::default())
            .insert_resource(game)
            .insert_resource(Paints(palette))
            .insert_resource(preview::Preview::default())
            .init_resource::<cover::Cover>()
            .add_systems(Startup, (spawn_world, hud::spawn_status, icons::load_icons))
            .add_systems(
                Update,
                (
                    // The hour of the day shown: it goes by behind the menu and a load too.
                    sim::keep_hour,
                    // Input and the day: keys, clicks, the clock and what the day brings.
                    (
                        hud::speed_keys
                            .run_if(game::title_closed)
                            .run_if(panels::not_typing),
                        // Before the rest: a press on it is not one on the island behind.
                        hud::press_time,
                        panels::panel_keys,
                        game::title_keys,
                        // Before the rest: a press on a warning is not one on the island behind.
                        warnings::press_warning,
                        panels::panel_clicks,
                        plan::pick_tile,
                        // Somebody under the pointer comes before the house behind them.
                        (
                            daypage::open_day.run_if(game::free_view),
                            deeds::open_deed.run_if(game::free_view),
                            daypage::follow_day,
                            daypage::ride,
                        )
                            .chain(),
                        deeds::map_key
                            .run_if(game::title_closed)
                            .run_if(panels::not_typing),
                        plan::hold_founding,
                        game::title_clicks,
                        preview::preview_world,
                        sim::forget_the_last_world,
                        // Before the clock: it stops a finished game, and play has to be seen here.
                        ending::show_ending.run_if(game::running),
                        sim::advance_sim.run_if(game::running),
                        panels::farewell.run_if(game::title_closed),
                        panels::birth.run_if(game::title_closed),
                        panels::ask.run_if(game::title_closed),
                        panels::offer_card.run_if(game::title_closed),
                    )
                        .chain()
                        .run_if(game::not_loading),
                    game::step_load,
                    // The picture: the island, the camera, the people and the panels.
                    (
                        rebuild_world,
                        refresh_world,
                        deeds::color_land,
                        chunks::repaint,
                        library::tidy_after_the_turn,
                        streets::show_towns,
                        camera::control_orbit.run_if(game::free_view),
                        keep_focus_on_ground,
                        (woods::show_woods, drift::show_drift).chain(),
                        people::show_people,
                        (hud::update_status, hud::update_legend),
                        hud::draw_time,
                        (panels::draw_panels, panels::slide_in).chain(),
                        plan::mark_tiles,
                        game::draw_title,
                        preview::draw_preview,
                        game::draw_tour,
                        game::draw_loading,
                        panels::panel_hover,
                        panels::scroll_panel,
                    )
                        .chain(),
                )
                    .chain(),
            )
            // Once the sheet is laid out and before what is hidden is told apart: a sheet drawn again
            // every day would blink a frame late.
            .add_systems(
                PostUpdate,
                entries::show_below
                    .after(bevy::ui::UiSystems::Layout)
                    .before(bevy::camera::visibility::VisibilitySystems::VisibilityPropagate),
            );
    }
}

#[derive(Resource)]
pub struct Paints(pub Palette);

/// The packed pixel art and its image once it is in the asset store.
#[derive(Resource)]
pub struct GroundArt {
    pub atlas: Arc<Atlas>,
    pub image: Handle<Image>,
}

/// The water of the island and the sea round it, in squares (`chunks`), apart from the relief so
/// that it can reflect.
#[derive(Component)]
pub struct SeaTiles;

/// The land of the island, in squares (`chunks`).
#[derive(Component)]
pub struct Relief;

/// A house or a hall of a town, or the footings of one town's houses (`streets`).
#[derive(Component, Clone)]
pub struct Towns;

/// A plant of the island (`woods`).
#[derive(Component, Clone)]
pub struct Woods;

/// The one material of everything on the island that is painted by its vertices.
#[derive(Resource)]
pub struct Matte(pub Handle<ToonMaterial>);

/// What the island shows right now, read from the simulation. When the world moves on and this
/// changes, the meshes that depend on it are rebuilt.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct Shown {
    pub climate: Climate,
    pub houses: Houses,
}

impl Shown {
    pub fn of(world: &strata_sim::demo_world::World) -> Self {
        Self {
            climate: Climate::of(world),
            houses: Houses::of(world),
        }
    }
}

pub fn color(swatch: palette::Swatch) -> Color {
    let [r, g, b] = swatch.0;
    Color::srgb_u8(r, g, b)
}

pub fn linear(swatch: palette::Swatch) -> Vec4 {
    Vec4::from_array(swatch.linear())
}

pub fn relief_mesh(data: relief::ReliefMesh) -> Mesh {
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, data.positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, data.normals)
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_COLOR,
        // What each color is made of goes with it (`surface::Finish`).
        data.colors
            .into_iter()
            .map(surface::finished)
            .collect::<Vec<_>>(),
    )
    .with_inserted_indices(Indices::U32(data.indices));
    // Ground detail only where the builder wrote it (the relief, not houses or trees).
    if !data.uvs.is_empty() {
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, data.uvs);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, data.ground);
    }
    mesh
}

/// Reads the climate and the towns from the simulation and has the relief repainted (`chunks`)
/// with the season and the droughts; what stands on it follows from `Shown` (`woods`, `streets`). The season also
/// reaches every material, for the color of the light and the snow.
pub fn refresh_world(
    sim: Res<Sim>,
    mut shown: ResMut<Shown>,
    mut materials: ResMut<Assets<ToonMaterial>>,
    mut island: ResMut<chunks::Island>,
) {
    let world = sim.world();
    if world.campaign().is_none() {
        return;
    }
    let now = Shown {
        climate: Climate::of(world),
        houses: Houses::of(world),
    };
    if now == *shown {
        return;
    }
    if now.climate != shown.climate {
        island.ask(now.climate);
    }
    if now.climate.season != shown.climate.season {
        for (_, material) in materials.iter_mut() {
            material.set_season(now.climate.season);
        }
    }
    *shown = now;
}

/// Marks everything built for one world, so a new game or a loaded one can take it all away.
#[derive(Component)]
pub struct WorldPart;

/// The world the island was built for, by the simulation's generation count.
#[derive(Resource, Clone, Copy, PartialEq, Eq)]
pub struct Built(pub u32);

pub(crate) fn spawn_world(
    mut commands: Commands,
    sim: Res<Sim>,
    paints: Res<Paints>,
    mut art: ResMut<GroundArt>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<ToonMaterial>>,
) {
    let atlas = Arc::get_mut(&mut art.atlas).expect("nobody shares the atlas before it is shown");
    art.image = images.add(atlas.take_image());
    spawn_camera(
        &mut commands,
        sim.world()
            .campaign()
            .expect("the Bevy view always starts a campaign")
            .terrain(),
    );
    build_world(
        &mut commands,
        &sim,
        &paints.0,
        &art,
        &mut meshes,
        &mut materials,
    );
}

/// After a new game or a load, take the old island away, build the new one and bring the camera
/// back to its middle.
#[allow(clippy::too_many_arguments)]
pub fn rebuild_world(
    mut commands: Commands,
    sim: Res<Sim>,
    built: Res<Built>,
    paints: Res<Paints>,
    art: Res<GroundArt>,
    mut folk: ResMut<people::Folk>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ToonMaterial>>,
    parts: Query<Entity, With<WorldPart>>,
    mut cameras: Query<(&mut Orbit, &mut Transform)>,
) {
    if built.0 == sim.generation() {
        return;
    }
    for part in &parts {
        commands.entity(part).despawn();
    }
    if let Some(campaign) = sim.world().campaign() {
        for (mut orbit, mut transform) in &mut cameras {
            *orbit = opening(campaign.terrain());
            *transform = orbit.transform();
        }
    }
    folk.forget();
    build_world(
        &mut commands,
        &sim,
        &paints.0,
        &art,
        &mut meshes,
        &mut materials,
    );
}

fn build_world(
    commands: &mut Commands,
    sim: &Sim,
    palette: &Palette,
    art: &GroundArt,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<ToonMaterial>,
) {
    let world = sim.world();
    let campaign = world
        .campaign()
        .expect("the Bevy view always starts a campaign");
    let terrain = campaign.terrain();
    let shown = Shown {
        climate: Climate::of(world),
        houses: Houses::of(world),
    };
    // Vertex colors carry the palette; the toon material adds the light bands and the ink.
    let cool = palette.get("muted_blue").unwrap_or(palette.ink);
    let snow = palette.get("water_foam").unwrap_or(palette.ink);
    let toon = |base: Vec4| {
        let mut material = ToonMaterial::new(base, palette.ink, cool).with_snow(snow);
        material.set_season(shown.climate.season);
        material
    };
    let detailed = || toon(Vec4::ONE).with_atlas(art.image.clone(), art.atlas.cell, 1.0);
    let ground = materials.add(detailed());
    let water = materials.add(detailed().without_snow());
    let matte = materials.add(toon(Vec4::ONE));
    chunks::spawn(
        commands,
        meshes,
        terrain,
        palette,
        &art.atlas,
        &shown.climate,
        ground,
        water,
    );
    commands.insert_resource(Matte(matte));
    // Snow lies on roofs and boughs, never on whoever walks about.
    let folk = materials.add(toon(Vec4::ONE).without_snow());
    people::spawn_crowd(commands, meshes, MeshMaterial3d(folk), palette);
    commands.insert_resource(shown);
    commands.insert_resource(Built(sim.generation()));
    // Open sea beyond the map, just under the sea tiles.
    let size = map_size(terrain);
    commands.spawn((
        WorldPart,
        mirror::Sea,
        Mesh3d(meshes.add(Plane3d::default().mesh().size(size.x * 8.0, size.y * 8.0))),
        MeshMaterial3d(materials.add(toon(linear(palette.deep_water)).without_snow())),
        Transform::from_xyz(0.0, -0.01, 0.0),
    ));
    sun::raise(commands);
}

/// The island's size on the ground, for the camera's bounds.
fn map_size(terrain: &Terrain) -> Vec2 {
    Vec2::new(
        terrain.width as f32 * relief::SPACING,
        terrain.height as f32 * relief::ROW,
    )
}

/// Where the towns of an island stand.
fn sites(terrain: &Terrain) -> Vec<Vec3> {
    let towns = terrain.towns.iter();
    towns
        .map(|town| scenery::tile_point(terrain, town.tile).into())
        .collect()
}

/// The view a game opens on: its towns, wherever on the map they are.
fn opening(terrain: &Terrain) -> Orbit {
    Orbit::over(map_size(terrain) / 2.0, &sites(terrain))
}

/// The one camera. It outlives every island: a camera spawned while the first shaders still
/// compile can stay blank for good, so a new game only moves it over its towns.
fn spawn_camera(commands: &mut Commands, terrain: &Terrain) {
    let orbit = opening(terrain);
    commands.spawn((
        Camera3d::default(),
        Projection::from(PerspectiveProjection {
            fov: camera::FIELD_OF_VIEW,
            far: 1_000.0,
            ..default()
        }),
        orbit.transform(),
        orbit,
    ));
}

/// Keeps the camera's focus on the ground as it pans over hills, so close views never sink into
/// the relief. Eases toward the new height instead of jumping a whole terrace.
pub fn keep_focus_on_ground(
    time: Res<Time>,
    sim: Res<Sim>,
    mut cameras: Query<(&mut Orbit, &mut Transform)>,
) {
    let Some(campaign) = sim.world().campaign() else {
        return;
    };
    let terrain = campaign.terrain();
    for (mut orbit, mut transform) in &mut cameras {
        let ground = ground::level(terrain, orbit.focus.x, orbit.focus.z);
        let gap = ground - orbit.focus.y;
        if gap.abs() < 1e-4 {
            continue;
        }
        let ease = (time.delta_secs() * 6.0).min(1.0);
        orbit.focus.y += if gap.abs() < 0.01 { gap } else { gap * ease };
        *transform = orbit.transform();
    }
}
