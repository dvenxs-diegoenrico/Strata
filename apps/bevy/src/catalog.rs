//! The catalog view: one group of the model kit laid out on a plate and framed by the camera, for
//! renders of the models with the game's own look (`--captura x.png --catalogo <grupo>`). The
//! plate stands far out at sea, away from the island, and the camera is held on it.
use bevy::prelude::*;

use crate::camera::{self, Orbit};
use crate::hud::{self, UiFont};
use crate::kit::{self, Group};
use crate::look::{PixelGrid, PixelView, ToonMaterial, PIXEL};
use crate::{relief_mesh, Paints};

/// Which group the catalog shows.
#[derive(Resource, Clone, Copy, Debug)]
pub struct Catalog {
    pub group: Group,
    /// Width and depth of the plate, once it is built.
    pub size: Vec2,
}

/// Where the plate stands: on the open sea beyond the map.
pub const PLACE: Vec3 = Vec3::new(260.0, 0.0, 0.0);

pub struct CatalogPlugin(pub Group);

impl Plugin for CatalogPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Catalog {
            group: self.0,
            size: Vec2::ONE,
        })
        .add_systems(
            Startup,
            spawn_sheet
                .after(crate::spawn_world)
                .after(hud::spawn_status),
        )
        .add_systems(Update, hold_camera.after(camera::control_orbit))
        .add_systems(PostUpdate, place_labels);
    }
}

/// How far the camera stands to see a plate of `size` (width, depth) whole.
pub fn distance_for(size: Vec2) -> f32 {
    // Visible width and height at the focus per unit of distance, for the game's lens at 3:2.
    let (wide, tall) = (0.75, 0.51);
    let across = size.x / wide;
    // Depth is foreshortened by the downward look; the models stand up to half a unit tall.
    let deep = (size.y * 0.62 + kit::SHOWN + 0.2) / tall;
    (across.max(deep) / 0.76).clamp(camera::MIN_DISTANCE, camera::MAX_DISTANCE)
}

/// A model's name under it: `at` is the point of the world the label hangs from.
#[derive(Component)]
struct Label {
    at: Vec3,
}

const LABEL_WIDTH: f32 = 170.0;

/// The plate is turned half a turn so the models face the side the light comes from, where the
/// camera stands; a point of the sheet (x, y, z) is this point of the world.
fn on_plate(x: f32, y: f32, z: f32) -> Vec3 {
    PLACE + Vec3::new(-x, y, -z)
}

fn spawn_sheet(
    mut commands: Commands,
    mut catalog: ResMut<Catalog>,
    paints: Res<Paints>,
    font: Option<Res<UiFont>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ToonMaterial>>,
) {
    let palette = &paints.0;
    let sheet = kit::sheet(catalog.group, palette);
    catalog.size = Vec2::from_array(sheet.size);
    if let Some(font) = font {
        for (model, cell) in sheet.order.iter().zip(&sheet.cells) {
            commands.spawn((
                Label {
                    at: on_plate(cell[0], kit::PLATE, cell[1] + 0.24),
                },
                Text::new(model.nombre),
                TextFont {
                    font: font.0.clone().into(),
                    font_size: FontSize::Px(17.0),
                    ..default()
                },
                TextColor(Color::srgb(0.07, 0.06, 0.09)),
                TextLayout::justify(Justify::Center),
                Node {
                    position_type: PositionType::Absolute,
                    width: px(LABEL_WIDTH),
                    ..default()
                },
            ));
        }
    }
    let cool = palette.get("muted_blue").unwrap_or(palette.ink);
    let material = ToonMaterial::new(Vec4::ONE, palette.ink, cool).without_snow();
    commands.spawn((
        Mesh3d(meshes.add(relief_mesh(sheet.mesh))),
        MeshMaterial3d(materials.add(material)),
        Transform::from_translation(PLACE)
            .with_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
    ));
}

/// Where a point of the world falls on the window, in screen pixels from the top left, for a
/// camera that draws into the small art-pixel image shown `PIXEL` times bigger.
pub fn on_screen(camera: &Transform, fov: f32, grid: PixelGrid, point: Vec3) -> Option<Vec2> {
    let view = camera.compute_affine().inverse().transform_point3(point);
    if view.z >= -1e-3 {
        return None;
    }
    let half_height = (fov / 2.0).tan() * -view.z;
    let half_width = half_height * grid.size.x as f32 / grid.size.y as f32;
    let ndc = Vec2::new(view.x / half_width, view.y / half_height);
    let image = Vec2::new(grid.size.x as f32, grid.size.y as f32) * PIXEL as f32;
    Some(
        Vec2::new((ndc.x + 1.0) / 2.0, (1.0 - ndc.y) / 2.0) * image + PixelGrid::offset(Vec2::ZERO),
    )
}

fn place_labels(
    view: Option<Res<PixelView>>,
    cameras: Query<(&Transform, &Projection), With<Orbit>>,
    mut labels: Query<(&Label, &mut Node)>,
) {
    let (Some(view), Ok((camera, Projection::Perspective(lens)))) = (view, cameras.single()) else {
        return;
    };
    for (label, mut node) in &mut labels {
        if let Some(at) = on_screen(camera, lens.fov, view.grid, label.at) {
            node.left = px(at.x - LABEL_WIDTH / 2.0);
            node.top = px(at.y);
        }
    }
}

fn hold_camera(catalog: Res<Catalog>, mut cameras: Query<&mut Orbit>) {
    for mut orbit in &mut cameras {
        orbit.focus = PLACE + Vec3::new(0.0, kit::SHOWN * 0.45, 0.0);
        orbit.distance = distance_for(catalog.size);
        orbit.yaw = std::f32::consts::PI + 0.2;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bigger_plate_is_seen_from_farther() {
        let small = distance_for(Vec2::new(1.6, 0.8));
        let big = distance_for(Vec2::new(4.0, 2.4));
        assert!(big > small && small >= camera::MIN_DISTANCE);
        // A very wide plate is limited by its width, a deep one by its depth.
        assert!(distance_for(Vec2::new(8.0, 0.8)) > distance_for(Vec2::new(4.0, 0.8)));
        assert!(distance_for(Vec2::new(1.0, 6.0)) > distance_for(Vec2::new(1.0, 3.0)));
    }

    #[test]
    fn the_focus_lands_in_the_middle_of_the_window_and_right_is_right() {
        let grid = PixelGrid::for_window(UVec2::new(1280, 864));
        let mut orbit = Orbit::new(Vec2::new(48.0, 36.0));
        orbit.focus = PLACE;
        orbit.distance = 6.0;
        let camera = orbit.transform();
        let fov = camera::FIELD_OF_VIEW;
        let centre = on_screen(&camera, fov, grid, PLACE).unwrap();
        assert!(
            (centre - Vec2::new(640.0, 432.0)).length() < 3.0,
            "{centre}"
        );
        let right = on_screen(&camera, fov, grid, PLACE + *camera.right()).unwrap();
        let up = on_screen(&camera, fov, grid, PLACE + *camera.up()).unwrap();
        assert!(right.x > centre.x + 50.0 && (right.y - centre.y).abs() < 1.0);
        assert!(up.y < centre.y - 50.0);
        // Behind the camera there is no place on the screen.
        let behind = camera.translation - *camera.forward() * 2.0;
        assert!(on_screen(&camera, fov, grid, behind).is_none());
    }
}
