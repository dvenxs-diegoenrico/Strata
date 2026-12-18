//! The look of the Biblia de arte v2 (parte 2 de docs/BEVY_PORT.md).
//!
//! - The 3D view renders into a small image that is shown with big square pixels (nearest
//!   filter), like 8-bit art, but every pixel comes from the real 3D scene.
//! - The camera moves on that pixel grid, so walls and coasts do not shimmer while panning; the
//!   leftover fraction of a pixel slides the whole image instead, so movement stays smooth.
//! - `ToonMaterial` lights in three bands (light, half, shadow), lays screentones only in the
//!   shadow band and draws ink where depth jumps (silhouettes) or the surface folds (creases).
use bevy::asset::embedded_asset;
use bevy::camera::RenderTarget;
use bevy::core_pipeline::prepass::{DepthPrepass, NormalPrepass};
use bevy::image::ImageSampler;
use bevy::pbr::{Material, MaterialPlugin};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, Extent3d, ShaderType, TextureFormat, TextureUsages,
};
use bevy::render::view::Msaa;
use bevy::shader::ShaderRef;
use bevy::ui::IsDefaultUiCamera;
use bevy::window::PrimaryWindow;

use crate::camera::{self, Orbit};
use crate::palette::Swatch;

/// Size of one art pixel on screen, in screen pixels.
pub const PIXEL: u32 = 3;
/// Extra art pixels rendered on every side, so the sub-pixel slide never shows an edge.
pub const MARGIN: u32 = 1;

/// Turns the look on: the toon material, the small render target and the pixel-grid camera.
/// The game adds it; headless tests leave it out because they have no GPU.
pub struct LookPlugin;

impl Plugin for LookPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "shaders/toon.wesl");
        embedded_asset!(app, "shaders/mark.wesl");
        app.add_plugins(MaterialPlugin::<ToonMaterial>::default())
            .add_plugins(MaterialPlugin::<MarkMaterial>::default())
            .add_systems(Startup, setup_pixel_view.after(crate::spawn_world))
            .add_systems(
                Update,
                (fit_pixel_view, snap_to_pixels)
                    .chain()
                    .after(camera::control_orbit),
            );
    }
}

/// Uniforms of the toon shader. Colors are linear.
#[derive(Clone, Copy, Debug, ShaderType)]
pub struct ToonLook {
    /// Color that multiplies the vertex colors (white for the relief, the sea color for the sea).
    pub base: Vec4,
    /// Ink of outlines and screentones.
    pub ink: Vec4,
    /// Tint of the half band and of the shadow band.
    pub half: Vec4,
    pub shadow: Vec4,
    /// x: light above this, y: shadow below this, z: screentone period in art pixels,
    /// w: strength of crease lines (0 none, 1 full ink).
    pub bands: Vec4,
    /// Season over everything: rgb multiplies the color, w is how much snow lies (0 to 1).
    pub season: Vec4,
    /// Snow color; w is 1 where this material can hold snow at all (not on the open sea).
    pub snow: Vec4,
    /// Ground detail: xy one atlas cell in sheet coordinates, z texels per world unit,
    /// w how strongly the pattern shows (0 flat palette color, 1 full).
    pub detail: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct ToonMaterial {
    #[uniform(0)]
    pub look: ToonLook,
    /// The packed pixel art, read by meshes whose vertices name a ground sprite (`relief`).
    #[texture(1)]
    #[sampler(2)]
    pub atlas: Option<Handle<Image>>,
}

impl Material for ToonMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://strata_bevy/shaders/toon.wesl".into()
    }
}

/// Flat, see-through paint for the tile marks of the planner. Bevy's own `StandardMaterial`
/// shader keeps a texture in a `let`, which Safari's WebGPU refuses, so the marks use this one.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct MarkMaterial {
    /// Linear color with alpha.
    #[uniform(0)]
    pub color: Vec4,
}

impl MarkMaterial {
    pub fn new(color: Color) -> Self {
        Self {
            color: Vec4::from_array(color.to_linear().to_f32_array()),
        }
    }
}

impl Material for MarkMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://strata_bevy/shaders/mark.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
}

impl ToonMaterial {
    /// `base` multiplies the vertex colors. Shadows lean toward `cool`, the palette's blue, so
    /// they read as shade and not as dirt (Biblia v2: color lives in the light, tone in shadow).
    pub fn new(base: Vec4, ink: Swatch, cool: Swatch) -> Self {
        let ink = ink.linear();
        let cool = Vec4::from_array(cool.linear()).truncate();
        let shadow = Vec3::splat(0.45).lerp(cool / cool.max_element() * 0.55, 0.4);
        Self {
            look: ToonLook {
                base,
                ink: Vec4::new(ink[0], ink[1], ink[2], 1.0),
                half: Vec4::new(0.74, 0.73, 0.78, 1.0),
                shadow: shadow.extend(1.0),
                bands: Vec4::new(0.5, 0.16, 4.0, 0.85),
                season: Vec3::ONE.extend(0.0),
                snow: Vec4::new(0.86, 0.9, 0.93, 1.0),
                detail: Vec4::new(0.0, 0.0, crate::atlas::TEXELS_PER_UNIT, 0.0),
            },
            atlas: None,
        }
    }

    /// Ground detail from the packed pixel art. `cell` is one sprite cell in sheet coordinates.
    pub fn with_atlas(mut self, atlas: Handle<Image>, cell: [f32; 2], strength: f32) -> Self {
        self.atlas = Some(atlas);
        self.look.detail = Vec4::new(cell[0], cell[1], crate::atlas::TEXELS_PER_UNIT, strength);
        self
    }

    /// Snow color from the palette (linear).
    pub fn with_snow(mut self, snow: Swatch) -> Self {
        let [r, g, b, _] = snow.linear();
        self.look.snow = Vec4::new(r, g, b, self.look.snow.w);
        self
    }

    /// This material never holds snow (the open sea).
    pub fn without_snow(mut self) -> Self {
        self.look.snow.w = 0.0;
        self
    }

    pub fn set_season(&mut self, season: crate::seasons::Season) {
        self.look.season = season.tone().extend(season.snow());
    }
}

/// The grid of art pixels: how big the small image is and how big one of its pixels is in the
/// world at the camera's focus.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PixelGrid {
    /// Size of the small image in art pixels, margin included.
    pub size: UVec2,
}

impl PixelGrid {
    /// The small image for a window of `window` screen pixels.
    pub fn for_window(window: UVec2) -> Self {
        let inner = (window + UVec2::splat(PIXEL - 1)) / PIXEL;
        Self {
            size: (inner + UVec2::splat(2 * MARGIN)).max(UVec2::ONE),
        }
    }

    /// World size of one art pixel on the plane at `distance` from a perspective camera.
    pub fn texel(&self, distance: f32, fov: f32) -> f32 {
        2.0 * distance * (fov / 2.0).tan() / self.size.y as f32
    }

    /// Moves the camera onto the pixel grid of its own view plane. Returns the snapped camera and
    /// the fraction of an art pixel that was dropped (x right, y up, each in -0.5..=0.5).
    pub fn snap(&self, camera: Transform, distance: f32, fov: f32) -> (Transform, Vec2) {
        let texel = self.texel(distance, fov);
        let right = camera.right();
        let up = camera.up();
        let along = Vec2::new(camera.translation.dot(*right), camera.translation.dot(*up)) / texel;
        let whole = along.round();
        let fraction = along - whole;
        let mut snapped = camera;
        snapped.translation -= (*right * fraction.x + *up * fraction.y) * texel;
        (snapped, fraction)
    }

    /// Where the big image goes on screen, in screen pixels from the top left, so that the
    /// dropped fraction slides the picture back to where the true camera would see it.
    pub fn offset(fraction: Vec2) -> Vec2 {
        let margin = (MARGIN * PIXEL) as f32;
        Vec2::new(
            -margin - fraction.x * PIXEL as f32,
            -margin + fraction.y * PIXEL as f32,
        )
    }
}

/// The small image the 3D camera renders into, and the UI node that shows it big.
#[derive(Resource)]
pub struct PixelView {
    pub image: Handle<Image>,
    pub grid: PixelGrid,
}

#[derive(Component)]
pub struct PixelScreen;

/// Where a window point (logical pixels, as `Window::cursor_position`) falls in the small image the
/// 3D camera draws into, the viewport `Camera::viewport_to_world` expects. `screen` is the node
/// that shows the image big; without it (headless tests) the camera draws to the window itself.
pub fn view_point(cursor: Vec2, screen: Option<&Node>) -> Vec2 {
    let Some(screen) = screen else {
        return cursor;
    };
    let at = |value: Val| match value {
        Val::Px(px) => px,
        _ => 0.0,
    };
    (cursor - Vec2::new(at(screen.left), at(screen.top))) / PIXEL as f32
}

fn new_target(grid: PixelGrid) -> Image {
    let mut image = Image::new_target_texture(
        grid.size.x,
        grid.size.y,
        TextureFormat::Rgba8UnormSrgb,
        None,
    );
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    image.sampler = ImageSampler::nearest();
    image
}

/// The window in logical pixels, the unit the UI node that shows the image is sized in. Physical
/// pixels would make the picture twice too big on a screen with scale factor 2 (an iPad, a Mac).
fn window_size(window: &Window) -> UVec2 {
    UVec2::new(window.width().ceil() as u32, window.height().ceil() as u32).max(UVec2::ONE)
}

fn setup_pixel_view(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<Entity, With<Orbit>>,
    clear: Res<ClearColor>,
) {
    let window = windows
        .single()
        .map(window_size)
        .unwrap_or(UVec2::new(1280, 864));
    let grid = PixelGrid::for_window(window);
    let image = images.add(new_target(grid));
    for camera in &cameras {
        commands.entity(camera).insert((
            RenderTarget::Image(image.clone().into()),
            Msaa::Off,
            DepthPrepass,
            NormalPrepass,
        ));
    }
    // The window itself only shows the big pixels and, on top, the interface.
    commands.spawn((
        Camera2d,
        Camera {
            order: 1,
            clear_color: ClearColorConfig::Custom(clear.0),
            ..default()
        },
        Msaa::Off,
        IsDefaultUiCamera,
    ));
    commands.spawn((
        PixelScreen,
        ImageNode::new(image.clone()),
        Node {
            position_type: PositionType::Absolute,
            left: px(PixelGrid::offset(Vec2::ZERO).x),
            top: px(PixelGrid::offset(Vec2::ZERO).y),
            width: px((grid.size.x * PIXEL) as f32),
            height: px((grid.size.y * PIXEL) as f32),
            ..default()
        },
        GlobalZIndex(-1),
    ));
    commands.insert_resource(PixelView { image, grid });
}

/// Keeps the small image the right size when the window changes.
fn fit_pixel_view(
    mut view: ResMut<PixelView>,
    mut images: ResMut<Assets<Image>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut screens: Query<&mut Node, With<PixelScreen>>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    let grid = PixelGrid::for_window(window_size(window));
    if grid == view.grid {
        return;
    }
    if let Some(mut image) = images.get_mut(&view.image) {
        image.resize(Extent3d {
            width: grid.size.x,
            height: grid.size.y,
            depth_or_array_layers: 1,
        });
    }
    for mut node in &mut screens {
        node.width = px((grid.size.x * PIXEL) as f32);
        node.height = px((grid.size.y * PIXEL) as f32);
    }
    view.grid = grid;
}

/// Puts the camera on the pixel grid and slides the big image by what was left over.
fn snap_to_pixels(
    view: Res<PixelView>,
    mut cameras: Query<(&Orbit, &mut Transform, &Projection)>,
    mut screens: Query<&mut Node, With<PixelScreen>>,
) {
    for (orbit, mut transform, projection) in &mut cameras {
        let Projection::Perspective(perspective) = projection else {
            continue;
        };
        let (snapped, fraction) =
            view.grid
                .snap(orbit.transform(), orbit.distance, perspective.fov);
        *transform = snapped;
        let offset = PixelGrid::offset(fraction);
        for mut node in &mut screens {
            node.left = px(offset.x);
            node.top = px(offset.y);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid() -> PixelGrid {
        PixelGrid::for_window(UVec2::new(1280, 864))
    }

    #[test]
    fn a_window_point_maps_onto_the_small_image() {
        let offset = PixelGrid::offset(Vec2::ZERO);
        let screen = Node {
            left: px(offset.x),
            top: px(offset.y),
            ..default()
        };
        // The window's top left corner sits MARGIN art pixels into the image.
        let corner = view_point(Vec2::ZERO, Some(&screen));
        assert_eq!(corner, Vec2::splat(MARGIN as f32));
        // One art pixel further in the window is one pixel further in the image.
        let next = view_point(Vec2::new(PIXEL as f32, 2.0 * PIXEL as f32), Some(&screen));
        assert_eq!(next - corner, Vec2::new(1.0, 2.0));
        // Without the pixel view the camera draws to the window itself.
        assert_eq!(
            view_point(Vec2::new(10.0, 20.0), None),
            Vec2::new(10.0, 20.0)
        );
    }

    /// Projects a world point to art pixels of the small image (x right, y up).
    fn to_pixels(camera: Transform, grid: PixelGrid, fov: f32, point: Vec3) -> Vec2 {
        let view = camera.compute_affine().inverse().transform_point3(point);
        let half_height = (fov / 2.0).tan() * -view.z;
        Vec2::new(view.x, view.y) / half_height * grid.size.y as f32 / 2.0
    }

    #[test]
    fn the_small_image_covers_the_window_with_its_margin() {
        let grid = grid();
        assert_eq!(grid.size, UVec2::new(427 + 2, 288 + 2));
        assert!(grid.size.x * PIXEL >= 1280 + 2 * MARGIN * PIXEL);
        assert_eq!(PixelGrid::for_window(UVec2::ZERO).size, UVec2::splat(2));
    }

    #[test]
    fn snapping_drops_less_than_half_a_pixel_and_keeps_the_view_direction() {
        let grid = grid();
        let fov = camera::FIELD_OF_VIEW;
        for step in 0..40 {
            let mut orbit = Orbit::new(Vec2::new(48.0, 36.0));
            orbit.yaw += step as f32 * 0.37;
            orbit.distance = 6.0 + step as f32 * 4.1;
            orbit.focus.x += step as f32 * 0.123;
            let camera = orbit.transform();
            let (snapped, fraction) = grid.snap(camera, orbit.distance, fov);
            assert!(fraction.abs().max_element() <= 0.5 + 1e-4, "{fraction}");
            assert_eq!(snapped.rotation, camera.rotation);
            let moved = (snapped.translation - camera.translation).length();
            assert!(moved <= grid.texel(orbit.distance, fov) * 0.71 + 1e-4);
        }
    }

    #[test]
    fn panning_moves_the_focus_plane_by_whole_pixels() {
        // The stability promise: while the camera pans sideways, every point on the focus plane
        // lands on the same place within its art pixel, so nothing there shimmers.
        let grid = grid();
        let fov = camera::FIELD_OF_VIEW;
        let mut orbit = Orbit::new(Vec2::new(48.0, 36.0));
        orbit.distance = 40.0;
        let (start, _) = grid.snap(orbit.transform(), orbit.distance, fov);
        // A point on the focus plane, which moves with the focus as the camera pans.
        let offset = *start.right() * 1.3 + *start.up() * 0.7;
        let landmark = orbit.focus + offset;
        let first = to_pixels(start, grid, fov, landmark);
        for frame in 1..120 {
            // Sideways panning keeps the depth of the scene; panning forward also changes the
            // perspective, which no grid can hide.
            orbit.focus += *start.right() * 0.0137;
            let (camera, _) = grid.snap(orbit.transform(), orbit.distance, fov);
            // The world stays put; only the camera pans, so the landmark is fixed.
            let shift = to_pixels(camera, grid, fov, landmark) - first;
            let off_grid = (shift - shift.round()).abs().max_element();
            assert!(off_grid < 0.01, "frame {frame}: shift {shift}");
        }
    }

    #[test]
    fn the_slide_puts_the_picture_back_where_the_true_camera_sees_it() {
        let grid = grid();
        let fov = camera::FIELD_OF_VIEW;
        let mut orbit = Orbit::new(Vec2::new(48.0, 36.0));
        orbit.distance = 25.0;
        orbit.focus += Vec3::new(0.21, 0.0, 0.08);
        let camera = orbit.transform();
        let (snapped, fraction) = grid.snap(camera, orbit.distance, fov);
        let truth = to_pixels(camera, grid, fov, orbit.focus);
        let drawn = to_pixels(snapped, grid, fov, orbit.focus);
        // Drawn in the snapped image, then the image slides by the offset (screen y points down).
        let slide = PixelGrid::offset(fraction) - PixelGrid::offset(Vec2::ZERO);
        let on_screen = drawn + Vec2::new(slide.x, -slide.y) / PIXEL as f32;
        assert!(
            (on_screen - truth).length() < 1e-3,
            "{on_screen} vs {truth}"
        );
    }
}
