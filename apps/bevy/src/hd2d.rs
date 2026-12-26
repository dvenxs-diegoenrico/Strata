//! The HD-2D post pass (tilt-shift, bloom, vignette, the grade of the hour) over the pixel view.
//!
//! The 3D scene is drawn into a small image (`look`), and that image is shown big by a UI node.
//! That node now carries `Hd2dMaterial`, whose shader reads the small image and adds the pass, so
//! the pass works on art pixels: its blur is blocky and the palette-locked toon look under it is
//! untouched. F2 switches the pass off to compare (`--hd no` does the same for captures).
use bevy::asset::{embedded_asset, RenderAssetUsages};
use bevy::image::{
    CompressedImageFormats, ImageAddressMode, ImageFilterMode, ImageSampler,
    ImageSamplerDescriptor, ImageType,
};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;

use crate::look::{PixelView, ToonMaterial};
use crate::sim::{Sim, SimClock, SPEEDS};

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

const WATER_NORMAL: &[u8] = include_bytes!("../../../assets/hd/textures/water_normal.png");
const CLOUD_SHADE: &[u8] = include_bytes!("../../../assets/hd/textures/cloud_shadow_albedo.png");
/// The HD textures are 512 px; the ground is drawn at about 24 art pixels per world unit, so the
/// textures are shrunk to this size when they load (a box filter) to keep one texel near one art
/// pixel and avoid the shimmer a minified texture would give.
const TEXTURE_SIZE: u32 = 128;

/// Shrinks a square RGBA8 image by a whole factor, averaging each block of texels.
pub fn shrink(rgba: &[u8], size: u32, target: u32) -> Vec<u8> {
    let factor = (size / target.max(1)).max(1);
    let out = (size / factor) as usize;
    let mut data = Vec::with_capacity(out * out * 4);
    for y in 0..out {
        for x in 0..out {
            let mut sum = [0u32; 4];
            for dy in 0..factor as usize {
                for dx in 0..factor as usize {
                    let at =
                        ((y * factor as usize + dy) * size as usize + x * factor as usize + dx) * 4;
                    for (channel, total) in sum.iter_mut().enumerate() {
                        *total += u32::from(rgba[at + channel]);
                    }
                }
            }
            let n = factor * factor;
            data.extend(sum.iter().map(|total| ((total + n / 2) / n) as u8));
        }
    }
    data
}

/// A seamless HD texture as data (not color), shrunk, repeating and smooth.
pub fn load_texture(bytes: &[u8]) -> Result<Image, &'static str> {
    let image = Image::from_buffer(
        bytes,
        ImageType::Extension("png"),
        CompressedImageFormats::NONE,
        false,
        ImageSampler::Default,
        RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD,
    )
    .map_err(|_| "an HD texture does not decode")?;
    let size = image.width();
    let data = image.data.as_deref().ok_or("an HD texture has no pixels")?;
    if image.height() != size || data.len() != (size * size * 4) as usize {
        return Err("an HD texture is not a square RGBA image");
    }
    let small = shrink(data, size, TEXTURE_SIZE);
    let side = (small.len() / 4).isqrt() as u32;
    let mut out = Image::new(
        bevy::render::render_resource::Extent3d {
            width: side,
            height: side,
            depth_or_array_layers: 1,
        },
        bevy::render::render_resource::TextureDimension::D2,
        small,
        bevy::render::render_resource::TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD,
    );
    out.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        ..default()
    });
    Ok(out)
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
}

impl Default for HdLook {
    fn default() -> Self {
        Self { enabled: true }
    }
}

pub struct Hd2dPlugin;

impl Plugin for Hd2dPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "shaders/hd2d_post.wesl");
        app.add_plugins(UiMaterialPlugin::<Hd2dMaterial>::default())
            .init_resource::<HdLook>()
            .add_systems(Startup, load_hd_art)
            .add_systems(
                Update,
                (toggle_with_f2, update_pass, update_effects).chain(),
            );
    }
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

/// How much of the grade of the hour shows. A game day lasts one second at the slowest running
/// speed, so a grade that followed it would strobe: it only shows while the clock is paused, and
/// then only partly, so a night is dim but readable.
pub fn hour_grade_strength(speed: usize) -> f32 {
    if SPEEDS[speed.min(SPEEDS.len() - 1)] > 0.0 {
        0.0
    } else {
        0.45
    }
}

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
    } else {
        (Vec4::ZERO, Vec3::ZERO)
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
    }
}

/// Keeps the uniforms in step with the window's art-pixel grid, the switch and the hour.
fn update_pass(
    view: Option<Res<PixelView>>,
    look: Res<HdLook>,
    sim: Res<Sim>,
    clock: Res<SimClock>,
    mut materials: ResMut<Assets<Hd2dMaterial>>,
    mut last: Local<Option<Hd2d>>,
) {
    let Some(view) = view else {
        return;
    };
    let hour = sim.calendar().hour as f32;
    let tint = Vec3::ONE.lerp(tint_for_hour(hour), hour_grade_strength(clock.speed));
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

#[cfg(test)]
mod tests {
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
    fn the_hour_only_shows_while_the_clock_is_paused() {
        assert!(hour_grade_strength(0) > 0.0);
        for speed in 1..SPEEDS.len() {
            assert_eq!(hour_grade_strength(speed), 0.0);
        }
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
