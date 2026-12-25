//! Names on the map: each town's name floats over its hall and each hamlet's over its tile, as
//! the simulation named it when it was founded. A label follows its place as the camera moves and is put away when the
//! camera is too far for a hamlet to be more than a dot.
use bevy::prelude::*;

use crate::camera::Orbit;
use crate::catalog::{self, Catalog};
use crate::hud::UiFont;
use crate::look::PixelView;
use crate::scenery;
use crate::sim::Sim;

/// Past this distance of the camera the names are put away.
pub const FAR: f32 = 45.0;
/// How high over its tile a name hangs: above the roofs.
pub const ABOVE: f32 = 0.42;
const WIDTH: f32 = 220.0;

/// One name to show: the words and the point of the world it hangs over.
#[derive(Clone, Debug, PartialEq)]
pub struct Named {
    pub name: String,
    pub at: Vec3,
    /// A town, written larger than its hamlets.
    pub town: bool,
}

/// The hamlets of the island, each with its name over its tile, in order of founding.
pub fn hamlets(sim: &Sim) -> Vec<Named> {
    let Some(campaign) = sim.world().campaign() else {
        return Vec::new();
    };
    let terrain = campaign.terrain();
    campaign
        .hamlets()
        .iter()
        .filter(|hamlet| hamlet.tile < terrain.tiles.len())
        .map(|hamlet| {
            let [x, y, z] = scenery::tile_point(terrain, hamlet.tile);
            Named {
                name: hamlet.name.to_string(),
                at: Vec3::new(x, y + ABOVE, z),
                town: false,
            }
        })
        .collect()
}

/// How high over its hall a town's name hangs: above the tower.
pub const ABOVE_HALL: f32 = 0.6;

/// The towns that have people, each with its name over its hall.
pub fn towns(sim: &Sim) -> Vec<Named> {
    let world = sim.world();
    let Some(campaign) = world.campaign() else {
        return Vec::new();
    };
    let terrain = campaign.terrain();
    world
        .towns()
        .iter()
        .enumerate()
        .filter(|(town, state)| state.population > 0 && *town < terrain.towns.len())
        .map(|(town, _)| {
            let [x, y, z] = scenery::tile_point(terrain, terrain.towns[town].tile);
            Named {
                name: strata_sim::demo_world::TOWN_NAMES[town].to_string(),
                at: Vec3::new(x, y + ABOVE_HALL, z),
                town: true,
            }
        })
        .collect()
}

/// Whether names are shown with the camera this far away.
pub fn legible(distance: f32) -> bool {
    distance <= FAR
}

/// A name on the map: the point of the world it hangs over.
#[derive(Component)]
pub struct MapName {
    at: Vec3,
}

pub struct NamesPlugin;

impl Plugin for NamesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, write)
            .add_systems(PostUpdate, place);
    }
}

/// Keeps one label for each hamlet: a founding adds one, a new game starts them over.
fn write(
    mut commands: Commands,
    sim: Res<Sim>,
    font: Option<Res<UiFont>>,
    labels: Query<Entity, With<MapName>>,
    mut shown: Local<Vec<Named>>,
) {
    let Some(font) = font else {
        return;
    };
    let mut wanted = towns(&sim);
    wanted.extend(hamlets(&sim));
    if *shown == wanted && labels.iter().count() == wanted.len() {
        return;
    }
    for label in &labels {
        commands.entity(label).despawn();
    }
    for named in &wanted {
        commands
            .spawn((
                MapName { at: named.at },
                Visibility::Hidden,
                Node {
                    position_type: PositionType::Absolute,
                    width: px(WIDTH),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
            ))
            .with_children(|label| {
                label.spawn((
                    Text::new(named.name.clone()),
                    TextFont {
                        font: font.0.clone().into(),
                        font_size: FontSize::Px(if named.town { 18.0 } else { 15.0 }),
                        ..default()
                    },
                    TextColor(Color::srgb(0.96, 0.93, 0.86)),
                    BackgroundColor(Color::srgba(0.07, 0.06, 0.09, 0.72)),
                    Node {
                        padding: UiRect::axes(px(7), px(2)),
                        ..default()
                    },
                ));
            });
    }
    *shown = wanted;
}

/// Hangs each name over its place on the screen, or puts it away: when its place is behind
/// the camera, when the camera is far, and while the catalog is shown instead of the island.
fn place(
    view: Option<Res<PixelView>>,
    catalog: Option<Res<Catalog>>,
    cameras: Query<(&Transform, &Projection, &Orbit)>,
    mut labels: Query<(&MapName, &mut Node, &mut Visibility)>,
) {
    let (Some(view), Ok((camera, Projection::Perspective(lens), orbit))) = (view, cameras.single())
    else {
        return;
    };
    let open = catalog.is_none() && legible(orbit.distance);
    for (label, mut node, mut visibility) in &mut labels {
        let spot = catalog::on_screen(camera, lens.fov, view.grid, label.at).filter(|_| open);
        match spot {
            Some(at) => {
                node.left = px(at.x - WIDTH / 2.0);
                node.top = px(at.y - 22.0);
                *visibility = Visibility::Inherited;
            }
            None => *visibility = Visibility::Hidden,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_island_has_no_hamlets_to_name_and_names_are_put_away_from_afar() {
        let sim = Sim::new(42);
        assert!(hamlets(&sim).is_empty());
        // Every town with people is named, over its own hall, larger than a hamlet would be.
        let named = towns(&sim);
        let world = sim.world();
        let settled = world
            .towns()
            .iter()
            .filter(|town| town.population > 0)
            .count();
        assert_eq!(named.len(), settled);
        assert!(settled > 0 && named.iter().all(|name| name.town && !name.name.is_empty()));
        assert_eq!(named[0].name, strata_sim::demo_world::TOWN_NAMES[0]);
        let terrain = world.campaign().unwrap().terrain();
        let hall = scenery::tile_point(terrain, terrain.towns[0].tile);
        assert!((named[0].at.y - hall[1] - ABOVE_HALL).abs() < 1e-5);
        assert_eq!((named[0].at.x, named[0].at.z), (hall[0], hall[2]));
        assert!(legible(crate::camera::MIN_DISTANCE) && legible(FAR));
        assert!(!legible(FAR + 0.1) && !legible(crate::camera::MAX_DISTANCE));
        const { assert!(ABOVE > 0.3) };
    }
}
