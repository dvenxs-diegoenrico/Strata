//! The catalog view: one group of the model kit laid out on a plate and framed by the camera, for
//! renders of the models with the game's own look (`--captura x.png --catalogo <grupo>`). The
//! plate stands far out at sea, away from the island, and the camera is held on it.
use bevy::prelude::*;

use crate::camera::{self, Orbit};
use crate::hud::{self, UiFont};
use crate::kit::{self, Group};
use crate::look::{PixelGrid, PixelView, ToonMaterial, PIXEL};
use crate::{relief_mesh, Paints};

/// What the catalog shows: one group, each model enlarged to the same size, or the line-up of
/// one of each kind at their true relative sizes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    Group(Group),
    /// One close-up page of a group (`--pagina N`, from 1).
    Page(Group, usize),
    Scale,
}

impl View {
    /// From the command line: a group's name, or `escala`.
    pub fn from_key(key: &str) -> Option<Self> {
        if key == "escala" {
            Some(View::Scale)
        } else {
            Group::from_key(key).map(View::Group)
        }
    }
}

/// Which drawing of the models' loops the catalog shows: `None` at rest. A capture sets it frame
/// by frame to save a loop; left alone it stays at rest.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Step(pub Option<u32>);

/// The plate's mesh, to redraw it when the step changes.
#[derive(Resource)]
struct Plate(Handle<Mesh>);

#[derive(Resource, Clone, Copy, Debug)]
pub struct Catalog {
    pub view: View,
    /// Width and depth of the plate, and the height of its tallest model, once it is built.
    pub size: Vec2,
    pub tall: f32,
}

/// Where the plate stands: on the open sea beyond the map.
pub const PLACE: Vec3 = Vec3::new(260.0, 0.0, 0.0);

pub struct CatalogPlugin(pub View);

impl Plugin for CatalogPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Catalog {
            view: self.0,
            size: Vec2::ONE,
            tall: kit::SHOWN,
        })
        .add_systems(
            Startup,
            spawn_sheet
                .after(crate::spawn_world)
                .after(hud::spawn_status),
        )
        .init_resource::<Step>()
        .add_systems(Update, (hold_camera.after(camera::control_orbit), redraw))
        .add_systems(PostUpdate, place_labels);
    }
}

/// How far the camera stands to see a plate of `size` (width, depth) whole, with models up to
/// `tall` standing on it.
pub fn distance_for(size: Vec2, tall: f32) -> f32 {
    // Visible width and height at the focus per unit of distance, for the game's lens at 3:2.
    let (wide, tall_view) = (0.75, 0.51);
    // The plate is seen a little from the side, so its depth also takes up width.
    let across = (size.x + size.y * 0.2) / wide;
    // Depth is foreshortened by the downward look; the models stand up from the plate.
    let deep = (size.y * 0.62 + tall + 0.2) / tall_view;
    (across.max(deep) / 0.88).clamp(camera::MIN_DISTANCE, camera::MAX_DISTANCE)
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
    let sheet = match catalog.view {
        View::Group(group) => kit::sheet(group, palette),
        View::Page(group, n) => {
            kit::page_at(group, n, palette, None).unwrap_or_else(|| kit::sheet(group, palette))
        }
        View::Scale => kit::lineup(palette),
    };
    catalog.size = Vec2::from_array(sheet.size);
    catalog.tall = sheet.tall;
    let front = match catalog.view {
        View::Group(_) => 0.24,
        View::Page(..) => 0.24 * kit::CLOSE / kit::SHOWN,
        View::Scale => 0.42,
    };
    if let Some(font) = font {
        for ((model, cell), metres) in sheet.order.iter().zip(&sheet.cells).zip(&sheet.metres) {
            commands.spawn((
                Label {
                    at: on_plate(cell[0], kit::PLATE, cell[1] + front),
                },
                Text::new(format!("{}\n{}", model.nombre, metres_label(*metres))),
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
    let plate = meshes.add(relief_mesh(sheet.mesh));
    commands.insert_resource(Plate(plate.clone()));
    commands.spawn((
        Mesh3d(plate),
        MeshMaterial3d(materials.add(material)),
        Transform::from_translation(PLACE)
            .with_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
    ));
}

/// Draws the plate again at the step asked for. The line-up shows sizes and stays at rest.
fn redraw(
    step: Res<Step>,
    catalog: Res<Catalog>,
    plate: Option<Res<Plate>>,
    paints: Res<Paints>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let Some(plate) = plate else {
        return;
    };
    if !step.is_changed() {
        return;
    }
    let sheet = match catalog.view {
        View::Group(group) => kit::sheet_at(group, &paints.0, step.0),
        View::Page(group, n) => match kit::page_at(group, n, &paints.0, step.0) {
            Some(sheet) => sheet,
            None => return,
        },
        View::Scale => return,
    };
    if let Some(mut mesh) = meshes.get_mut(&plate.0) {
        *mesh = relief_mesh(sheet.mesh);
    }
}

/// A height as the catalog writes it, with a decimal comma: `1,7 m`.
pub fn metres_label(metres: f32) -> String {
    format!("{metres:.1} m").replace('.', ",")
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
        orbit.focus = PLACE + Vec3::new(0.0, catalog.tall * 0.45, 0.0);
        orbit.distance = distance_for(catalog.size, catalog.tall);
        orbit.yaw = std::f32::consts::PI + 0.2;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bigger_plate_is_seen_from_farther() {
        let small = distance_for(Vec2::new(1.6, 0.8), 0.5);
        let big = distance_for(Vec2::new(4.0, 2.4), 0.5);
        assert!(big > small && small >= camera::MIN_DISTANCE);
        // A very wide plate is limited by its width, a deep one by its depth, a tall model by
        // its height.
        assert!(distance_for(Vec2::new(8.0, 0.8), 0.5) > distance_for(Vec2::new(4.0, 0.8), 0.5));
        assert!(distance_for(Vec2::new(1.0, 6.0), 0.5) > distance_for(Vec2::new(1.0, 3.0), 0.5));
        assert!(distance_for(Vec2::new(1.0, 1.0), 3.0) > distance_for(Vec2::new(1.0, 1.0), 0.5));
    }

    #[test]
    fn views_come_from_the_command_line_and_heights_use_a_comma() {
        assert_eq!(View::from_key("escala"), Some(View::Scale));
        assert_eq!(
            View::from_key("desastres"),
            Some(View::Group(Group::Disasters))
        );
        assert_eq!(View::from_key("nada"), None);
        assert_eq!(metres_label(1.74), "1,7 m");
        assert_eq!(metres_label(12.0), "12,0 m");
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
