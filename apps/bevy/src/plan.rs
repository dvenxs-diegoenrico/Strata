//! Picking tiles on the 3D island for the panels that need one: Puerto's founding and works, and
//! the developer's inspector. A click outside the docked panel casts a ray from the camera and
//! walks it down to the terraced ground; the tiles the planner can use, and the one picked, are
//! marked with flat hexagons just above the ground.
use bevy::prelude::*;
use bevy::ui::{ComputedNode, UiGlobalTransform};
use bevy::window::PrimaryWindow;
use strata_panels::{inspector, settlement, Kind, View};
use strata_sim::terrain::Terrain;

use crate::look::{view_point, MarkMaterial, PixelScreen};
use crate::panels::{Panels, Paper};
use crate::relief;
use crate::sim::Sim;

/// The panels docked at the side so the island stays in view, where a click picks a tile.
pub fn picks_tiles(view: &View) -> bool {
    matches!(view.kind, Kind::Works | Kind::Inspector)
}

/// Where a ray from the camera first meets the ground, walked in small steps.
pub fn ground_hit(terrain: &Terrain, ray: Ray3d) -> Option<usize> {
    const STEP: f32 = 0.04;
    const REACH: f32 = 600.0;
    let mut travelled = 0.0;
    while travelled < REACH {
        let point = ray.origin + *ray.direction * travelled;
        if point.y <= relief::ground_at(terrain, point.x, point.z) {
            return relief::tile_at(terrain, point.x, point.z);
        }
        travelled += STEP;
    }
    None
}

/// A click on the island while Puerto's planner or the inspector is open picks the tile there.
pub fn pick_tile(
    buttons: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    papers: Query<(&ComputedNode, &UiGlobalTransform), With<Paper>>,
    screens: Query<&Node, With<PixelScreen>>,
    sim: Res<Sim>,
    mut panels: ResMut<Panels>,
) {
    if !buttons.just_pressed(MouseButton::Left) {
        return;
    }
    let Some(view) = panels.view.as_ref().filter(|view| picks_tiles(view)) else {
        return;
    };
    let Some(window) = windows.iter().next() else {
        return;
    };
    let (Some(cursor), Some(physical)) =
        (window.cursor_position(), window.physical_cursor_position())
    else {
        return;
    };
    if papers
        .iter()
        .any(|(node, transform)| node.contains_point(*transform, physical))
    {
        return;
    }
    let Some(campaign) = sim.world().campaign() else {
        return;
    };
    let Some((camera, transform)) = cameras.iter().next() else {
        return;
    };
    let point = view_point(cursor, screens.iter().next());
    let Ok(ray) = camera.viewport_to_world(transform, point) else {
        return;
    };
    let Some(tile) = ground_hit(campaign.terrain(), ray) else {
        return;
    };
    let mut view = view.clone();
    view.open = Some(tile);
    view.notice = None;
    if view.kind == Kind::Inspector {
        view.tab = inspector::TILE;
    }
    panels.view = Some(view);
}

/// While a new game waits for Puerto, its planner stays open: closing it would leave the days
/// stopped with nothing to do.
pub fn hold_founding(game: Res<crate::game::Game>, mut panels: ResMut<Panels>) {
    if game.founding
        && panels
            .view
            .as_ref()
            .is_none_or(|view| view.kind != Kind::Works)
    {
        panels.view = Some(View::new(Kind::Works, 0));
    }
}

/// A flat hexagon over a tile.
#[derive(Component)]
pub struct TileMark;

/// What the marks were last laid for.
#[derive(Default)]
pub struct Laid(Option<(Kind, usize, Option<usize>, u32, u32)>);

/// The hexagon and the two paints a mark is made of: pale for a usable tile, gold for the pick.
type Shapes = Option<(Handle<Mesh>, Handle<MarkMaterial>, Handle<MarkMaterial>)>;

/// Mark the tiles the planner can use (pale) and the one picked (gold).
#[allow(clippy::too_many_arguments)]
pub fn mark_tiles(
    mut commands: Commands,
    sim: Res<Sim>,
    panels: Res<Panels>,
    marks: Query<Entity, With<TileMark>>,
    meshes: Option<ResMut<Assets<Mesh>>>,
    materials: Option<ResMut<Assets<MarkMaterial>>>,
    mut laid: Local<Laid>,
    mut shapes: Local<Shapes>,
) {
    let want = panels
        .view
        .as_ref()
        .filter(|view| picks_tiles(view))
        .map(|view| {
            (
                view.kind,
                view.tab,
                view.open,
                sim.calendar().day_index,
                sim.generation(),
            )
        });
    if want == laid.0 {
        return;
    }
    laid.0 = want;
    for mark in &marks {
        commands.entity(mark).despawn();
    }
    // Tests run without the renderer's assets: there is nothing to mark there.
    let (Some((kind, tab, open, ..)), Some(campaign), Some(mut meshes), Some(mut materials)) =
        (want, sim.world().campaign(), meshes, materials)
    else {
        return;
    };
    let (hex, site, picked) = shapes
        .get_or_insert_with(|| {
            // Our own flat shader: Bevy's StandardMaterial shader does not compile in Safari.
            let flat = |color: Color| MarkMaterial::new(color);
            (
                meshes.add(RegularPolygon::new(relief::RADIUS * 0.82, 6)),
                materials.add(flat(Color::srgba(0.95, 0.86, 0.55, 0.32))),
                materials.add(flat(Color::srgba(0.94, 0.74, 0.40, 0.85))),
            )
        })
        .clone();
    let terrain = campaign.terrain();
    let sites = if kind == Kind::Works {
        settlement::sites(campaign, settlement::kind_of(tab))
    } else {
        Vec::new()
    };
    let lay = |commands: &mut Commands, tile: usize, material: &Handle<MarkMaterial>, lift: f32| {
        let (x, y) = (tile % terrain.width, tile / terrain.width);
        let [cx, cz] = relief::center(terrain, x, y);
        commands.spawn((
            TileMark,
            Mesh3d(hex.clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_xyz(cx, relief::height(terrain, tile) + lift, cz)
                .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
        ));
    };
    for &tile in &sites {
        lay(&mut commands, tile, &site, 0.03);
    }
    if let Some(tile) = open.filter(|&tile| tile < terrain.tiles.len()) {
        lay(&mut commands, tile, &picked, 0.05);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use strata_sim::terrain::Terrain;

    #[test]
    fn a_ray_straight_down_lands_on_the_tile_under_it() {
        let terrain = Terrain::watersheds(7);
        let land = (0..terrain.tiles.len())
            .find(|&i| !terrain.tiles[i].is_sea() && i % terrain.width > 3)
            .unwrap();
        let [x, z] = relief::center(&terrain, land % terrain.width, land / terrain.width);
        let ray = Ray3d::new(Vec3::new(x, 40.0, z), Dir3::NEG_Y);
        assert_eq!(ground_hit(&terrain, ray), Some(land));
        let slanted = Ray3d::new(
            Vec3::new(x - 2.0, 60.0, z),
            Dir3::new(Vec3::new(2.0, relief::height(&terrain, land) - 60.0, 0.0)).unwrap(),
        );
        assert_eq!(ground_hit(&terrain, slanted), Some(land));
    }
}
