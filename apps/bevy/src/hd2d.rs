//! The HD-2D post pass (tilt-shift, bloom, vignette, the grade of the hour) over the pixel view.
//!
//! The 3D scene is drawn into a small image (`look`), and that image is shown big by a UI node.
//! That node now carries `Hd2dMaterial`, whose shader reads the small image and adds the pass, so
//! the pass works on art pixels: its blur is blocky and the palette-locked toon look under it is
//! untouched. F2 switches the pass off to compare (`--hd no` does the same for captures).
use bevy::asset::{embedded_asset, RenderAssetUsages};
use bevy::core_pipeline::tonemapping::{DebandDither, Tonemapping};
use bevy::image::{
    CompressedImageFormats, ImageAddressMode, ImageFilterMode, ImageSampler,
    ImageSamplerDescriptor, ImageType,
};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;

use crate::look::{PixelView, ToonMaterial};

/// Uniforms of the pass; the same layout as `shaders/hd2d_post.wesl`.
#[derive(Clone, Copy, Debug, PartialEq, ShaderType)]
pub struct Hd2d {
    /// x: blur radius in art pixels, y: focus line (0 top .. 1 bottom), z: focus band half-height,
    /// w: bloom amount.
    pub look: Vec4,
    /// rgb: tint of the hour, a: vignette strength.
    pub tone: Vec4,
    /// x: bloom threshold (luma), y and z: size of one art pixel in uv.
    pub extra: Vec4,
}

impl Hd2d {
    /// Everything off: the image passes through unchanged.
    pub fn neutral(grid: UVec2) -> Self {
        Self {
            look: Vec4::new(0.0, 0.55, 0.30, 0.0),
            tone: Vec4::new(1.0, 1.0, 1.0, 0.0),
            extra: Vec4::new(0.78, 1.0 / grid.x as f32, 1.0 / grid.y as f32, 0.0),
        }
    }

    /// The look of the pass: a band in focus a little below the middle, soft blur toward the
    /// top and bottom edges, a faint glow and a light vignette.
    pub fn on(grid: UVec2, tint: Vec3) -> Self {
        Self {
            look: Vec4::new(2.0, 0.55, 0.30, 0.22),
            tone: tint.extend(0.28),
            ..Self::neutral(grid)
        }
    }
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct Hd2dMaterial {
    #[uniform(0)]
    pub hd: Hd2d,
    /// The small image the 3D camera draws into.
    #[texture(1)]
    #[sampler(2)]
    pub scene: Handle<Image>,
}

impl UiMaterial for Hd2dMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://strata_bevy/shaders/hd2d_post.wesl".into()
    }
}

const WATER_NORMAL: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/water_normal.png"));
const CLOUD_SHADE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/cloud_shadow_albedo.png"));
/// The HD textures are 512 px; the ground is drawn at about 24 art pixels per world unit, so the
/// textures are shrunk to this size when the game is built (`build.rs`, a box filter) to keep one
/// texel near one art pixel and avoid the shimmer a minified texture would give.
const TEXTURE_SIZE: u32 = 128;

/// A seamless HD texture as data (not color), repeating and smooth. Only the graphics card keeps it.
pub fn load_texture(bytes: &[u8]) -> Result<Image, &'static str> {
    let image = Image::from_buffer(
        bytes,
        ImageType::Extension("png"),
        CompressedImageFormats::NONE,
        false,
        ImageSampler::Descriptor(ImageSamplerDescriptor {
            address_mode_u: ImageAddressMode::Repeat,
            address_mode_v: ImageAddressMode::Repeat,
            mag_filter: ImageFilterMode::Linear,
            min_filter: ImageFilterMode::Linear,
            ..default()
        }),
        RenderAssetUsages::RENDER_WORLD,
    )
    .map_err(|_| "an HD texture does not decode")?;
    if [image.width(), image.height()] != [TEXTURE_SIZE; 2] {
        return Err("an HD texture is not of the size the ground is drawn at");
    }
    Ok(image)
}

/// The HD textures the toon shader reads (water normal map, cloud shade mask).
#[derive(Resource, Clone, Debug)]
pub struct HdArt {
    pub water: Handle<Image>,
    pub clouds: Handle<Image>,
    /// The noise-grown normal and roughness map (`surface`).
    pub grain: Handle<Image>,
}

/// Whether the pass is on. The game starts with it on.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct HdLook {
    pub enabled: bool,
    /// Whether surfaces show what they are made of even with the pass off: the model catalog
    /// is judged without blur, fog or cloud shade, but with its materials.
    pub finishes: bool,
    /// Whether the sun glints on the water, clouds shade it and mist drifts by. On the table of
    /// the lab a glint is as big as a person and a cloud hides half an island, so it does
    /// without them.
    pub weather: bool,
}

impl Default for HdLook {
    fn default() -> Self {
        Self {
            enabled: true,
            finishes: true,
            weather: true,
        }
    }
}

pub struct Hd2dPlugin;

impl Plugin for Hd2dPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "shaders/hd2d_post.wesl");
        app.add_plugins(UiMaterialPlugin::<Hd2dMaterial>::default())
            .init_resource::<HdLook>()
            .add_observer(keep_palette_colors)
            .add_systems(Startup, load_hd_art)
            .add_systems(
                Update,
                (toggle_with_f2, update_pass, update_effects).chain(),
            );
    }
}

/// The palette's colors reach the screen as they are: no camera maps them to film tones, which
/// Bevy does by default with color tables the game does not carry.
fn keep_palette_colors(camera: On<Add<Camera3d>>, mut commands: Commands) {
    commands
        .entity(camera.entity)
        .insert((Tonemapping::None, DebandDither::Disabled));
}

/// Light of an hour of the day (0 to 23): cool at night, warm at dawn and at dusk, neutral by
/// day. Piecewise linear over the hours, so the grade never jumps.
pub fn tint_for_hour(hour: f32) -> Vec3 {
    const KEYS: [(f32, Vec3); 7] = [
        (0.0, Vec3::new(0.62, 0.70, 0.95)),
        (5.0, Vec3::new(0.66, 0.72, 0.95)),
        (7.0, Vec3::new(1.04, 0.92, 0.86)),
        (10.0, Vec3::ONE),
        (16.0, Vec3::ONE),
        (19.0, Vec3::new(1.08, 0.88, 0.76)),
        (22.0, Vec3::new(0.66, 0.72, 0.95)),
    ];
    let hour = hour.rem_euclid(24.0);
    let mut before = KEYS[KEYS.len() - 1];
    before.0 -= 24.0;
    let mut after = KEYS[0];
    for key in KEYS {
        if key.0 <= hour {
            before = key;
        } else {
            after = key;
            break;
        }
    }
    if after.0 <= before.0 {
        after.0 += 24.0;
    }
    let t = (hour - before.0) / (after.0 - before.0);
    before.1.lerp(after.1, t)
}

/// How much of the grade of the hour shows over the light of the sky, which does the most.
const HOUR_GRADE: f32 = 0.3;

fn load_hd_art(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    match (load_texture(WATER_NORMAL), load_texture(CLOUD_SHADE)) {
        (Ok(water), Ok(clouds)) => commands.insert_resource(HdArt {
            water: images.add(water),
            clouds: images.add(clouds),
            grain: images.add(crate::surface::surface_map()),
        }),
        // The textures are part of the build, so this only fails if the files are damaged; the
        // game then simply runs without the glints and the cloud shade.
        _ => warn!("the HD water and cloud textures could not be loaded"),
    }
}

/// The shader effects when the HD look is on: glints, cloud shade, fog and finishes; then
/// ambient occlusion (strength and reach) and caustics. The sea's mirror is `mirror`'s to set.
const FX: Vec4 = Vec4::new(1.0, 1.0, 0.55, 1.0);
const SURFACE: Vec3 = Vec3::new(0.85, 0.16, 1.0);

/// Switches the shader effects on every toon material and gives
/// the ones that do not have them yet the HD textures, which also covers islands built later.
fn update_effects(
    art: Option<Res<HdArt>>,
    look: Res<HdLook>,
    mut materials: ResMut<Assets<ToonMaterial>>,
) {
    let Some(art) = art else {
        return;
    };
    let (fx, surface) = if look.enabled {
        (FX, SURFACE)
    } else if look.finishes {
        (Vec4::new(0.0, 0.0, 0.0, FX.w), SURFACE)
    } else {
        (Vec4::ZERO, Vec3::ZERO)
    };
    let fx = if look.weather {
        fx
    } else {
        Vec4::new(0.0, 0.0, 0.0, fx.w)
    };
    let stale: Vec<_> = materials
        .iter()
        .filter(|(_, m)| m.look.fx != fx || m.grain.is_none())
        .map(|(id, _)| id)
        .collect();
    for id in stale {
        if let Some(mut material) = materials.get_mut(id) {
            material.look.fx = fx;
            material.look.surface = surface.extend(material.look.surface.w);
            material.water = Some(art.water.clone());
            material.clouds = Some(art.clouds.clone());
            material.grain = Some(art.grain.clone());
        }
    }
}

fn toggle_with_f2(keys: Res<ButtonInput<KeyCode>>, mut look: ResMut<HdLook>) {
    if keys.just_pressed(KeyCode::F2) {
        look.enabled = !look.enabled;
        look.finishes = look.enabled;
    }
}

/// Keeps the uniforms in step with the window's art-pixel grid, the switch and the hour.
fn update_pass(
    view: Option<Res<PixelView>>,
    look: Res<HdLook>,
    sky: Option<Res<crate::sky::SkyClock>>,
    mut materials: ResMut<Assets<Hd2dMaterial>>,
    mut last: Local<Option<Hd2d>>,
) {
    let Some(view) = view else {
        return;
    };
    // The hour of the sky, which is slow; the game's own, a day a second, would flash.
    let hour = sky.map_or(12.0, |sky| (sky.hour * 10.0).floor() / 10.0);
    let tint = Vec3::ONE.lerp(tint_for_hour(hour), HOUR_GRADE);
    let want = if look.enabled {
        Hd2d::on(view.grid.size, tint)
    } else {
        Hd2d::neutral(view.grid.size)
    };
    if *last == Some(want) {
        return;
    }
    *last = Some(want);
    // `iter_mut` marks the materials changed, which also rebinds the image after a window resize.
    for (_, material) in materials.iter_mut() {
        material.hd = want;
    }
}

/// The filter of `build.rs`, to check what it made.
#[cfg(test)]
#[path = "shrink.rs"]
mod shrink;

#[cfg(test)]
mod tests {
    use super::shrink::shrink;
    use super::*;

    #[test]
    fn noon_is_neutral_and_night_is_cool() {
        assert_eq!(tint_for_hour(12.0), Vec3::ONE);
        let night = tint_for_hour(2.0);
        assert!(night.z > night.x, "{night}");
        let dusk = tint_for_hour(19.0);
        assert!(dusk.x > dusk.z, "{dusk}");
    }

    #[test]
    fn the_grade_has_no_jumps_and_wraps_at_midnight() {
        let mut previous = tint_for_hour(0.0);
        for step in 1..=240 {
            let now = tint_for_hour(step as f32 * 0.1);
            assert!((now - previous).abs().max_element() < 0.06, "at {step}");
            previous = now;
        }
        assert!((tint_for_hour(24.0) - tint_for_hour(0.0)).length() < 1e-5);
        assert!((tint_for_hour(23.99) - tint_for_hour(0.0)).length() < 0.05);
    }

    #[test]
    fn shrinking_averages_blocks_and_keeps_flat_colors() {
        let flat: Vec<u8> = (0..8 * 8).flat_map(|_| [10u8, 100, 200, 255]).collect();
        let small = shrink(&flat, 8, 2);
        assert_eq!(small.len(), 2 * 2 * 4);
        assert!(small.chunks(4).all(|px| px == [10, 100, 200, 255]));
        // Left half black, right half white: each 4x4 block of an 8x8 image stays pure.
        let split: Vec<u8> = (0..8 * 8)
            .flat_map(|i| {
                if i % 8 < 4 {
                    [0u8, 0, 0, 255]
                } else {
                    [255u8; 4]
                }
            })
            .collect();
        let small = shrink(&split, 8, 2);
        assert_eq!(&small[0..4], [0, 0, 0, 255]);
        assert_eq!(&small[4..8], [255; 4]);
        // Mixed blocks average.
        let small = shrink(&split, 8, 1);
        assert_eq!(small[0], 128);
    }

    #[test]
    fn the_carried_textures_are_their_sources_made_small() {
        let sources: [(&[u8], &[u8]); 2] = [
            (
                WATER_NORMAL,
                include_bytes!("../../../assets/hd/textures/water_normal.png"),
            ),
            (
                CLOUD_SHADE,
                include_bytes!("../../../assets/hd/textures/cloud_shadow_albedo.png"),
            ),
        ];
        for (carried, source) in sources {
            let source = Image::from_buffer(
                source,
                ImageType::Extension("png"),
                CompressedImageFormats::NONE,
                false,
                ImageSampler::Default,
                RenderAssetUsages::RENDER_WORLD,
            )
            .unwrap();
            let small = shrink(
                source.data.as_deref().unwrap(),
                source.width(),
                TEXTURE_SIZE,
            );
            let carried = load_texture(carried).unwrap();
            assert!(carried.data.as_deref() == Some(small.as_slice()));
        }
    }

    #[test]
    fn the_hd_textures_decode_tile_and_keep_their_meaning() {
        let water = load_texture(WATER_NORMAL).unwrap();
        let clouds = load_texture(CLOUD_SHADE).unwrap();
        for image in [&water, &clouds] {
            assert_eq!(
                (image.width(), image.height()),
                (TEXTURE_SIZE, TEXTURE_SIZE)
            );
        }
        // A tangent-space normal map points out of the surface: blue is above one half.
        let data = water.data.as_deref().unwrap();
        assert!(
            data.chunks(4).all(|px| px[2] > 128),
            "water normals must face up"
        );
        // The cloud mask is 1 in the sun and about 0.45 in shade, so both shades occur.
        let mask = clouds.data.as_deref().unwrap();
        let (sun, shade) = mask.chunks(4).fold((0, 0), |(sun, shade), px| {
            (sun + (px[0] > 184) as u32, shade + (px[0] < 184) as u32)
        });
        assert!(sun > 0 && shade > 0, "sun {sun}, shade {shade}");
    }

    #[test]
    fn no_camera_maps_the_palette_to_film_tones() {
        let mut app = App::new();
        app.add_observer(keep_palette_colors);
        let camera = app.world_mut().spawn(Camera3d::default()).id();
        app.update();
        let seen = app.world().entity(camera);
        assert_eq!(seen.get::<Tonemapping>(), Some(&Tonemapping::None));
        assert_eq!(seen.get::<DebandDither>(), Some(&DebandDither::Disabled));
    }

    #[test]
    fn neutral_passes_the_image_through() {
        let hd = Hd2d::neutral(UVec2::new(429, 290));
        assert_eq!(hd.look.x, 0.0);
        assert_eq!(hd.look.w, 0.0);
        assert_eq!(hd.tone, Vec4::new(1.0, 1.0, 1.0, 0.0));
        assert!((hd.extra.y - 1.0 / 429.0).abs() < 1e-9);
        let on = Hd2d::on(UVec2::new(429, 290), Vec3::ONE);
        assert!(on.look.x > 0.0 && on.look.w > 0.0 && on.tone.w > 0.0);
    }
}
