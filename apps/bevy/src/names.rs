//! Names on the map: each hamlet's name floats over its tile, as the simulation named it when
//! it was founded. A label follows its place as the camera moves and is put away when the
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
    let wanted = hamlets(&sim);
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
                        font_size: FontSize::Px(15.0),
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
        assert!(legible(crate::camera::MIN_DISTANCE) && legible(FAR));
        assert!(!legible(FAR + 0.1) && !legible(crate::camera::MAX_DISTANCE));
        const { assert!(ABOVE > 0.3) };
    }
}
