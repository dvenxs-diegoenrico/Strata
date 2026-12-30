//! What things are made of. The palette says what color a surface is; this file says how it
//! takes the light: rough plaster, glazed tile, metal, glass, leaves and skin the sun shines
//! through. The toon shader reads two things made here, both generated, none drawn by hand:
//!
//! - a *finish* per palette color (`Finish`), carried in the alpha of each vertex color, and
//! - one tileable *surface map* grown from procedural noise: a normal map in its red and green,
//!   a roughness map in its blue and the height they come from in its alpha.
use std::collections::HashMap;
use std::sync::LazyLock;

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::palette::Palette;

/// How a surface takes the light. The order is the shader's table (`FINISHES` in `toon.wesl`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Finish {
    /// Plaster, earth, paper: rough, no shine.
    Matte,
    Stone,
    Wood,
    /// Brass and gilt: a tight highlight in its own color.
    Metal,
    /// Window glass and solar panels: a clear coat over a dark ground.
    Glass,
    /// Leaves and grass: the sun shines through them.
    Leaf,
    Skin,
    Cloth,
    /// Roof tile, glazed: rough clay under a thin clear coat.
    Tile,
    Water,
    /// Flame and hot lava: they give light of their own at night.
    Fire,
}

impl Finish {
    pub const ALL: [Finish; 11] = [
        Finish::Matte,
        Finish::Stone,
        Finish::Wood,
        Finish::Metal,
        Finish::Glass,
        Finish::Leaf,
        Finish::Skin,
        Finish::Cloth,
        Finish::Tile,
        Finish::Water,
        Finish::Fire,
    ];

    /// What a palette color is made of, by its name.
    pub fn of(name: &str) -> Self {
        let starts = |words: &[&str]| words.iter().any(|word| name.starts_with(word));
        if name == "lava_hot" {
            Finish::Fire
        } else if starts(&["window_glass", "muted_blue"]) {
            Finish::Glass
        } else if starts(&["brass", "pale_gold"]) {
            Finish::Metal
        } else if starts(&["leaf_", "grass_"]) {
            Finish::Leaf
        } else if starts(&["skin_"]) {
            Finish::Skin
        } else if starts(&["cloth_", "hair_", "berry"]) {
            Finish::Cloth
        } else if starts(&["roof_", "terracotta"]) {
            Finish::Tile
        } else if starts(&["wood_", "thatch_"]) {
            Finish::Wood
        } else if starts(&["rock_", "ash_", "lava_"]) {
            Finish::Stone
        } else if starts(&["water_"]) {
            Finish::Water
        } else {
            Finish::Matte
        }
    }

    /// The alpha that carries it to the shader. Every material is opaque, so alpha is free; a
    /// matte surface keeps alpha 1, as every color had before.
    pub fn alpha(self) -> f32 {
        1.0 - f32::from(self as u8) / 16.0
    }
}

/// The alpha of what is too light or too slight for a full pen line: smoke, a butterfly's wing.
/// It takes the light like a matte surface and its outline is only hinted. The model asks for
/// it (`airy`), since it is not a matter of the color.
pub const AIRY: f32 = 1.0 - 11.0 / 16.0;

/// A color for something too light for a full pen line.
pub fn airy([r, g, b, _]: [f32; 4]) -> [f32; 4] {
    [r, g, b, AIRY]
}

/// The color of a leaf that has turned: russet and gold, and still a leaf. By the color alone
/// it would shine like roof tile or brass.
pub fn leafy([r, g, b, _]: [f32; 4]) -> [f32; 4] {
    [r, g, b, Finish::Leaf.alpha()]
}

/// The palette color under an `airy` one; any other is given back as it is.
#[cfg(test)]
pub(crate) fn inked(color: [f32; 4]) -> [f32; 4] {
    let [r, g, b, a] = color;
    [
        r,
        g,
        b,
        if a == AIRY || a == Finish::Leaf.alpha() {
            1.0
        } else {
            a
        },
    ]
}

static FINISHES: LazyLock<HashMap<[u32; 3], f32>> = LazyLock::new(|| {
    let mut out = HashMap::new();
    if let Ok(palette) = Palette::load() {
        for name in palette.names() {
            if let Some(swatch) = palette.get(name) {
                let [r, g, b, _] = swatch.linear();
                out.entry([r, g, b].map(f32::to_bits))
                    .or_insert(Finish::of(name).alpha());
            }
        }
    }
    out
});

/// A vertex color with its finish written in the alpha.
pub fn finished([r, g, b, a]: [f32; 4]) -> [f32; 4] {
    // Said already by who painted it: smoke, or a leaf that has turned.
    if a < 1.0 {
        return [r, g, b, a];
    }
    let alpha = FINISHES.get(&[r, g, b].map(f32::to_bits)).copied();
    [r, g, b, alpha.unwrap_or(a)]
}

/// Side of the surface map, in texels.
pub const MAP: usize = 128;

fn hash(x: usize, y: usize, salt: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1)
        ^ (y as u32).wrapping_mul(0x85EB_CA77)
        ^ salt.wrapping_mul(0xC2B2_AE3D);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    (h & 0xFFFF) as f32 / 65_535.0
}

/// Smooth noise over a square of `cells` cells that wraps at its edges, 0 to 1.
fn wrapped(u: f32, v: f32, cells: usize, salt: u32) -> f32 {
    let (x, y) = (u * cells as f32, v * cells as f32);
    let (ix, iy) = (x.floor() as usize, y.floor() as usize);
    let (tx, ty) = (x - x.floor(), y - y.floor());
    let ease = |t: f32| t * t * (3.0 - 2.0 * t);
    let at = |dx: usize, dy: usize| hash((ix + dx) % cells, (iy + dy) % cells, salt);
    let near = at(0, 0) + (at(1, 0) - at(0, 0)) * ease(tx);
    let far = at(0, 1) + (at(1, 1) - at(0, 1)) * ease(tx);
    near + (far - near) * ease(ty)
}

/// The height of the grain at a point of the map: five octaves, each finer and fainter.
fn height(u: f32, v: f32) -> f32 {
    let (mut sum, mut weight) = (0.0, 0.0);
    for (octave, cells) in [4usize, 8, 16, 32, 64].into_iter().enumerate() {
        let w = 0.6f32.powi(octave as i32);
        sum += w * wrapped(u, v, cells, octave as u32 + 1);
        weight += w;
    }
    sum / weight
}

/// The surface map's texels: normal x and y, roughness, height.
pub fn surface_texels() -> Vec<u8> {
    let heights: Vec<f32> = (0..MAP * MAP)
        .map(|n| {
            let (x, y) = (n % MAP, n / MAP);
            height(x as f32 / MAP as f32, y as f32 / MAP as f32)
        })
        .collect();
    let at = |x: usize, y: usize| heights[(y % MAP) * MAP + x % MAP];
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    let mut out = Vec::with_capacity(MAP * MAP * 4);
    for y in 0..MAP {
        for x in 0..MAP {
            let dx = (at(x + 1, y) - at(x + MAP - 1, y)) * 6.0;
            let dy = (at(x, y + 1) - at(x, y + MAP - 1)) * 6.0;
            let len = (dx * dx + dy * dy + 1.0).sqrt();
            // Hollows hold dust and are rougher; what stands proud is rubbed smooth.
            let rough = 0.5 + (0.5 - at(x, y)) * 1.6;
            out.extend([
                byte(0.5 - 0.5 * dx / len),
                byte(0.5 - 0.5 * dy / len),
                byte(rough),
                byte(at(x, y)),
            ]);
        }
    }
    out
}

/// The surface map as a repeating, smoothly filtered texture of data, not color.
pub fn surface_map() -> Image {
    let mut image = Image::new(
        Extent3d {
            width: MAP as u32,
            height: MAP as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        surface_texels(),
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        ..default()
    });
    image
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_palette_color_has_a_finish_the_shader_can_tell() {
        let palette = Palette::load().unwrap();
        let mut seen = std::collections::BTreeSet::new();
        for name in palette.names() {
            let [r, g, b, a] = palette.get(name).unwrap().linear();
            let [fr, fg, fb, alpha] = finished([r, g, b, a]);
            assert_eq!([fr, fg, fb], [r, g, b], "{name} keeps its color");
            // The shader reads the finish back by rounding: it must be exact.
            let id = ((1.0 - alpha) * 16.0).round() as usize;
            assert!((1.0 - alpha - id as f32 / 16.0).abs() < 1e-6 && id < Finish::ALL.len());
            seen.insert(id);
        }
        assert_eq!(
            seen.len(),
            Finish::ALL.len(),
            "every finish is used: {seen:?}"
        );
        assert!(Finish::ALL
            .iter()
            .enumerate()
            .all(|(n, f)| *f as usize == n));
        assert_eq!(Finish::of("window_glass"), Finish::Glass);
        assert_eq!(Finish::of("skin_b"), Finish::Skin);
        assert_eq!(Finish::of("terracotta"), Finish::Tile);
        // A color from outside the palette is left as it came.
        assert_eq!(finished([0.123, 0.4, 0.5, 1.0])[3], 1.0);
    }

    #[test]
    fn the_surface_map_tiles_and_holds_a_normal_and_a_roughness_map() {
        let map = surface_texels();
        assert_eq!(map.len(), MAP * MAP * 4);
        assert_eq!(map, surface_texels(), "the same every time");
        let channel = |c: usize| map.iter().skip(c).step_by(4).map(|&v| i32::from(v));
        for c in 0..4 {
            let (low, high) = (channel(c).min().unwrap(), channel(c).max().unwrap());
            assert!(high - low > 60, "channel {c} is flat: {low} to {high}");
        }
        // A normal map leans no way on the whole.
        for c in 0..2 {
            let mean = channel(c).sum::<i32>() as f32 / (MAP * MAP) as f32;
            assert!((mean - 127.5).abs() < 2.0, "it leans: {mean}");
        }
        // It wraps: across its edge the height steps no more than it does inside.
        let h = |x: usize, y: usize| i32::from(map[(y * MAP + x) * 4 + 3]);
        let inside = (0..MAP).map(|y| (h(63, y) - h(64, y)).abs()).max().unwrap();
        let edge = (0..MAP)
            .map(|y| (h(MAP - 1, y) - h(0, y)).abs())
            .max()
            .unwrap();
        assert!(edge <= inside * 2 + 8, "a seam: {edge} against {inside}");
    }

    #[test]
    fn what_is_airy_keeps_its_own_finish() {
        let palette = Palette::load().unwrap();
        let bone = palette.get("bone").unwrap().linear();
        assert_eq!(finished(airy(bone)), airy(bone));
        assert_ne!(finished(bone), airy(bone));
        // No finish of the table uses its number.
        assert!(Finish::ALL.iter().all(|finish| finish.alpha() > AIRY));
    }
}
