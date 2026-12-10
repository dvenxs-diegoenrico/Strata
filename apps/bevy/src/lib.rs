//! Strata in Bevy: the 3D view of the Biblia de arte v2, built in parts (docs/BEVY_PORT.md).
//!
//! The simulation stays in `strata-sim`, untouched and pure. This crate only reads it and feeds it
//! time; nothing here writes world state except the clock and, later, player commands.
use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

pub mod camera;
pub mod hud;
pub mod look;
pub mod palette;
pub mod relief;
pub mod sim;

use camera::Orbit;
use look::ToonMaterial;
use palette::Palette;
use sim::{Sim, SimClock};

/// Seed of the first world, as in the macroquad game.
pub const SEED: u32 = 42;

/// Everything the game adds on top of Bevy's own plugins.
pub struct StrataPlugin {
    pub seed: u32,
}

impl Default for StrataPlugin {
    fn default() -> Self {
        Self { seed: SEED }
    }
}

impl Plugin for StrataPlugin {
    fn build(&self, app: &mut App) {
        let palette = Palette::load().expect("the palette in data/art is valid");
        app.insert_resource(ClearColor(color(palette.ink)))
            .insert_resource(Sim::new(self.seed))
            .insert_resource(SimClock::default())
            .insert_resource(Paints(palette))
            .add_systems(Startup, (spawn_world, hud::spawn_status))
            .add_systems(
                Update,
                (
                    hud::speed_keys,
                    sim::advance_sim,
                    camera::control_orbit,
                    hud::update_status,
                )
                    .chain(),
            );
    }
}

#[derive(Resource)]
pub struct Paints(pub Palette);

/// Marks the island relief so tests and later parts can find it.
#[derive(Component)]
pub struct Relief;

pub fn color(swatch: palette::Swatch) -> Color {
    let [r, g, b] = swatch.0;
    Color::srgb_u8(r, g, b)
}

pub fn linear(swatch: palette::Swatch) -> Vec4 {
    Vec4::from_array(swatch.linear())
}

pub fn relief_mesh(data: relief::ReliefMesh) -> Mesh {
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, data.positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, data.normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, data.colors)
    .with_inserted_indices(Indices::U32(data.indices))
}

pub(crate) fn spawn_world(
    mut commands: Commands,
    sim: Res<Sim>,
    paints: Res<Paints>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ToonMaterial>>,
) {
    let palette = &paints.0;
    let campaign = sim
        .world()
        .campaign()
        .expect("the Bevy view always starts a campaign");
    let terrain = campaign.terrain();
    // Vertex colors carry the palette; the toon material adds the light bands and the ink.
    let cool = palette.get("muted_blue").unwrap_or(palette.ink);
    let matte = materials.add(ToonMaterial::new(Vec4::ONE, palette.ink, cool));
    commands.spawn((
        Relief,
        Mesh3d(meshes.add(relief_mesh(relief::build(terrain, palette)))),
        MeshMaterial3d(matte),
        Transform::default(),
    ));
    // Open sea beyond the map, just under the sea tiles.
    let size = Vec2::new(
        terrain.width as f32 * relief::SPACING,
        terrain.height as f32 * relief::ROW,
    );
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(size.x * 8.0, size.y * 8.0))),
        MeshMaterial3d(materials.add(ToonMaterial::new(
            linear(palette.deep_water),
            palette.ink,
            cool,
        ))),
        Transform::from_xyz(0.0, -0.01, 0.0),
    ));
    // One dominant light for the whole world, from the top left (palette notes, Biblia v2 §6).
    commands.spawn((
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
    let orbit = Orbit::new(size / 2.0);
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
