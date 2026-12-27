//! Strata in Bevy: the 3D view of the Biblia de arte v2, built in parts (docs/BEVY_PORT.md).
//!
//! The simulation stays in `strata-sim`, untouched and pure. This crate only reads it and feeds it
//! time; nothing here writes world state except the clock and the player's orders on the panels.
use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

pub mod atlas;
pub mod camera;
pub mod catalog;
pub mod crisis;
pub mod dressing;
pub mod game;
pub mod ground;
pub mod hd2d;
pub mod hud;
pub mod icons;
pub mod kit;
pub mod library;
pub mod life;
pub mod look;
pub mod mirror;
pub mod names;
pub mod pack;
pub mod palette;
pub mod panels;
pub mod people;
pub mod plan;
pub mod preview;
pub mod relief;
pub mod renewal;
pub mod scenery;
pub mod seasons;
pub mod sim;
pub mod sky;
pub mod surface;
pub mod wardrobe;
pub mod wild;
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
}

impl Default for StrataPlugin {
    fn default() -> Self {
        Self {
            seed: SEED,
            title: false,
        }
    }
}

impl Plugin for StrataPlugin {
    fn build(&self, app: &mut App) {
        let palette = Palette::load().expect("the palette in data/art is valid");
        let atlas = Atlas::load().expect("the packed pixel art in assets/packed is valid");
        let folk = people::Folk::new(people::Drawings::load(&atlas, &palette));
        app.insert_resource(ClearColor(color(palette.ink)))
            .insert_resource(GroundArt {
                atlas,
                image: Handle::default(),
            })
            .init_resource::<library::Library>()
            .insert_resource(Sim::new(self.seed))
            .insert_resource(SimClock::default())
            .insert_resource(folk)
            .insert_resource(panels::Panels::default())
            .insert_resource(game::Game::new(self.seed, self.title))
            .insert_resource(Paints(palette))
            .insert_resource(preview::Preview::default())
            .add_systems(Startup, (spawn_world, hud::spawn_status, icons::load_icons))
            .add_systems(
                Update,
                (
                    // Input and the day: keys, clicks, the clock and what the day brings.
                    (
                        hud::speed_keys
                            .run_if(game::title_closed)
                            .run_if(panels::not_typing),
                        panels::panel_keys,
                        game::title_keys,
                        panels::panel_clicks,
                        plan::pick_tile,
                        plan::hold_founding,
                        game::title_clicks,
                        preview::preview_world,
                        sim::advance_sim.run_if(game::running),
                        panels::farewell.run_if(game::title_closed),
                        panels::offer_card.run_if(game::title_closed),
                    )
                        .chain()
                        .run_if(game::not_loading),
                    game::step_load,
                    // The picture: the island, the camera, the people and the panels.
                    (
                        rebuild_world,
                        refresh_world,
                        camera::control_orbit.run_if(game::free_view),
                        keep_focus_on_ground,
                        people::show_people,
                        hud::update_status,
                        panels::draw_panels,
                        plan::mark_tiles,
                        game::draw_title,
                        preview::draw_preview,
                        game::draw_tour,
                        game::draw_loading,
                        panels::panel_hover,
                    )
                        .chain(),
                )
                    .chain(),
            );
    }
}

#[derive(Resource)]
pub struct Paints(pub Palette);

/// The packed pixel art and its image once it is in the asset store.
#[derive(Resource)]
pub struct GroundArt {
    pub atlas: Atlas,
    pub image: Handle<Image>,
}

/// The sea round the island: the level water of the relief, apart from it so that it can reflect.
#[derive(Component)]
pub struct SeaTiles;

/// Marks the island relief so tests and later parts can find it.
#[derive(Component)]
pub struct Relief;

/// The houses and halls of every town.
#[derive(Component)]
pub struct Towns;

/// The trees of the island.
#[derive(Component)]
pub struct Woods;

/// What the island shows right now, read from the simulation. When the world moves on and this
/// changes, the meshes that depend on it are rebuilt.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct Shown {
    pub climate: Climate,
    pub houses: Houses,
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

/// Reads the climate and the towns from the simulation and rebuilds what changed: the relief and
/// the trees with the season and the droughts, the towns with their people and ruins. The season
/// also reaches every material, for the color of the light and the snow.
#[allow(clippy::too_many_arguments)]
pub fn refresh_world(
    sim: Res<Sim>,
    paints: Res<Paints>,
    art: Res<GroundArt>,
    mut shown: ResMut<Shown>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ToonMaterial>>,
    relief: Query<&Mesh3d, With<Relief>>,
    towns: Query<&Mesh3d, With<Towns>>,
    woods: Query<&Mesh3d, With<Woods>>,
    seas: Query<&Mesh3d, With<SeaTiles>>,
    mut lay: Local<Option<relief::Lay>>,
) {
    let world = sim.world();
    let Some(campaign) = world.campaign() else {
        return;
    };
    let terrain = campaign.terrain();
    // A new island has a new lie of the land; the same island is only repainted.
    if lay.as_ref().is_some_and(|lay| !lay.fits(terrain)) {
        *lay = None;
    }
    let now = Shown {
        climate: Climate::of(world),
        houses: Houses::of(world),
    };
    if now == *shown {
        return;
    }
    let palette = &paints.0;
    let mut replace = |target: &Mesh3d, data: relief::ReliefMesh| {
        if let Some(mut mesh) = meshes.get_mut(&target.0) {
            *mesh = relief_mesh(data);
        }
    };
    if now.climate != shown.climate {
        let (land, sea) = relief::part_sea(relief::build_on(
            lay.get_or_insert_with(|| relief::Lay::of(terrain)),
            terrain,
            palette,
            &art.atlas,
            &now.climate,
        ));
        for mesh in &relief {
            replace(mesh, land.clone());
        }
        for mesh in &seas {
            replace(mesh, sea.clone());
        }
        for mesh in &woods {
            replace(mesh, scenery::trees(terrain, palette, &now.climate));
        }
        if now.climate.season != shown.climate.season {
            for (_, material) in materials.iter_mut() {
                material.set_season(now.climate.season);
            }
        }
    }
    if now.houses != shown.houses || now.climate.settled != shown.climate.settled {
        for mesh in &towns {
            replace(
                mesh,
                scenery::towns(terrain, palette, &now.climate, &now.houses),
            );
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
    art.image = images.add(art.atlas.take_image());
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
            *orbit = Orbit::new(map_size(campaign.terrain()) / 2.0);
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
    let (land, sea) = relief::part_sea(relief::build(terrain, palette, &art.atlas, &shown.climate));
    commands.spawn((
        WorldPart,
        Relief,
        Mesh3d(meshes.add(relief_mesh(land))),
        MeshMaterial3d(ground),
        Transform::default(),
    ));
    commands.spawn((
        WorldPart,
        SeaTiles,
        mirror::Sea,
        Mesh3d(meshes.add(relief_mesh(sea))),
        MeshMaterial3d(water),
        Transform::default(),
    ));
    commands.spawn((
        WorldPart,
        Towns,
        Mesh3d(meshes.add(relief_mesh(scenery::towns(
            terrain,
            palette,
            &shown.climate,
            &shown.houses,
        )))),
        MeshMaterial3d(matte.clone()),
        Transform::default(),
    ));
    commands.spawn((
        WorldPart,
        Woods,
        Mesh3d(meshes.add(relief_mesh(scenery::trees(
            terrain,
            palette,
            &shown.climate,
        )))),
        MeshMaterial3d(matte.clone()),
        Transform::default(),
    ));
    people::spawn_crowd(commands, meshes, MeshMaterial3d(matte), palette);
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
    // One dominant light for the whole world, from the top left (palette notes, Biblia v2 §6).
    commands.spawn((
        WorldPart,
        DirectionalLight {
            illuminance: 9_000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        bevy::light::CascadeShadowConfigBuilder {
            maximum_distance: 320.0,
            first_cascade_far_bound: 24.0,
            ..default()
        }
        .build(),
        Transform::from_xyz(-30.0, 40.0, -18.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

/// The island's size on the ground, for the camera's bounds.
fn map_size(terrain: &Terrain) -> Vec2 {
    Vec2::new(
        terrain.width as f32 * relief::SPACING,
        terrain.height as f32 * relief::ROW,
    )
}

/// The one camera. It outlives every island: a camera spawned while the first shaders still
/// compile can stay blank for good, so a new game only moves it back to the middle.
fn spawn_camera(commands: &mut Commands, terrain: &Terrain) {
    let orbit = Orbit::new(map_size(terrain) / 2.0);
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
