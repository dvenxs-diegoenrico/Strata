//! The packed pixel art (`assets/packed/sprites.png`, made by `cargo strata arte`) as ground
//! detail for the 3D relief.
//!
//! The relief keeps its palette colors, which carry height and biome; the atlas adds the drawn
//! pattern on top (grass blades, wave dashes, stones). Each ground sprite is used for its light
//! and dark pixels only: the shader multiplies the palette color by how much brighter or darker
//! each texel is than the sprite's own average, so the average stays the palette color
//! (Biblia de arte v2, §6: one palette, pixel art inside the 3D).
//!
//! The game carries only the sprites it reads, packed again by `build.rs`.
use std::collections::BTreeMap;

use bevy::asset::RenderAssetUsages;
use bevy::image::{CompressedImageFormats, Image, ImageSampler, ImageType};
use serde::Deserialize;

const SHEET: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/sprites.png"));
pub(crate) const MANIFEST: &str = include_str!(concat!(env!("OUT_DIR"), "/manifest.json"));
const SHEET_FILE: &str = "sprites.png";

/// Art pixels of ground pattern per world unit (one hex is one unit wide), so one ground sprite
/// covers one hex and a texel is about one art pixel at the reference zoom.
pub const TEXELS_PER_UNIT: f32 = 24.0;

#[derive(Deserialize)]
struct Manifest {
    sheets: BTreeMap<String, SheetInfo>,
    assets: Vec<Entry>,
}

#[derive(Deserialize)]
struct SheetInfo {
    file: String,
    /// Grid sheets only; shelf sheets pack sprites of any size.
    cell: Option<[u32; 2]>,
    size: [u32; 2],
}

#[derive(Deserialize)]
struct Entry {
    id: String,
    sheet: String,
    x: u32,
    y: u32,
    w: u32,
    h: u32,
}

/// One ground sprite: where it sits in the sheet (normalized) and its average brightness.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cell {
    pub origin: [f32; 2],
    /// Mean linear luminance of its opaque texels.
    pub luma: f32,
}

pub struct Atlas {
    cells: BTreeMap<String, Cell>,
    /// Where each sprite of the sheet sits, in texels: x, y, width, height.
    rects: BTreeMap<String, [u32; 4]>,
    /// Size of one sprite cell in normalized sheet coordinates.
    pub cell: [f32; 2],
    image: Image,
}

fn to_linear(c: u8) -> f32 {
    let c = f32::from(c) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn luminance(rgba: &[u8]) -> f32 {
    0.2126 * to_linear(rgba[0]) + 0.7152 * to_linear(rgba[1]) + 0.0722 * to_linear(rgba[2])
}

impl Atlas {
    pub fn load() -> Result<Self, &'static str> {
        Self::read(SHEET, MANIFEST)
    }

    fn read(sheet_png: &[u8], manifest: &str) -> Result<Self, &'static str> {
        let manifest: Manifest =
            serde_json::from_str(manifest).map_err(|_| "manifest.json is not valid")?;
        let sheet = manifest
            .sheets
            .values()
            .find(|sheet| sheet.file == SHEET_FILE)
            .ok_or("manifest.json has no sprites sheet")?;
        let image = Image::from_buffer(
            sheet_png,
            ImageType::Extension("png"),
            CompressedImageFormats::NONE,
            true,
            ImageSampler::nearest(),
            RenderAssetUsages::RENDER_WORLD,
        )
        .map_err(|_| "sprites.png does not decode")?;
        let (width, height) = (image.width(), image.height());
        let cell = sheet.cell.ok_or("the sprites sheet is not a grid")?;
        if [width, height] != sheet.size {
            return Err("sprites.png does not match its manifest");
        }
        let pixels = image.data.as_deref().ok_or("sprites.png has no pixels")?;
        let mut cells = BTreeMap::new();
        let mut rects = BTreeMap::new();
        for entry in manifest.assets.iter().filter(|a| a.sheet == SHEET_FILE) {
            if entry.x + entry.w > width || entry.y + entry.h > height {
                return Err("a sprite lies outside sprites.png");
            }
            let (mut sum, mut count) = (0.0, 0u32);
            for y in entry.y..entry.y + entry.h {
                for x in entry.x..entry.x + entry.w {
                    let at = ((y * width + x) * 4) as usize;
                    let texel = &pixels[at..at + 4];
                    if texel[3] > 0 {
                        sum += luminance(texel);
                        count += 1;
                    }
                }
            }
            let luma = if count == 0 { 0.0 } else { sum / count as f32 };
            rects.insert(entry.id.clone(), [entry.x, entry.y, entry.w, entry.h]);
            cells.insert(
                entry.id.clone(),
                Cell {
                    origin: [
                        entry.x as f32 / width as f32,
                        entry.y as f32 / height as f32,
                    ],
                    luma,
                },
            );
        }
        Ok(Self {
            cells,
            rects,
            cell: [
                cell[0] as f32 / width as f32,
                cell[1] as f32 / height as f32,
            ],
            image,
        })
    }

    pub fn get(&self, id: &str) -> Option<Cell> {
        self.cells.get(id).copied()
    }

    /// Every sprite id in the sheet, in order.
    pub fn ids(&self) -> impl Iterator<Item = &str> {
        self.rects.keys().map(String::as_str)
    }

    /// A sprite's texels, row by row from the top: its width, its height and each RGBA texel
    /// (sRGB, as drawn).
    pub fn texels(&self, id: &str) -> Option<(u32, u32, Vec<[u8; 4]>)> {
        let [x0, y0, w, h] = *self.rects.get(id)?;
        let pixels = self.image.data.as_deref()?;
        let width = self.image.width();
        let mut texels = Vec::with_capacity((w * h) as usize);
        for y in y0..y0 + h {
            for x in x0..x0 + w {
                let at = ((y * width + x) * 4) as usize;
                texels.push([pixels[at], pixels[at + 1], pixels[at + 2], pixels[at + 3]]);
            }
        }
        Some((w, h, texels))
    }

    /// The sheet as a Bevy image, sampled without filtering so texels stay square. It is handed
    /// over, not copied: once the people are drawn (`texels`), only the graphics card reads it.
    pub fn take_image(&mut self) -> Image {
        std::mem::take(&mut self.image)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sheet_decodes_and_every_cell_is_inside_it() {
        let atlas = Atlas::load().expect("atlas loads");
        assert!(atlas.cells.len() > 50);
        assert!((atlas.cell[0] - 24.0 / 384.0).abs() < 1e-6);
        for (id, cell) in &atlas.cells {
            assert!(
                cell.origin[0] + atlas.cell[0] <= 1.0 + 1e-6
                    && cell.origin[1] + atlas.cell[1] <= 1.0 + 1e-6,
                "{id} is outside the sheet"
            );
        }
    }

    /// What `build.rs` packs is what the art pipeline drew, texel by texel, and nobody who is
    /// drawn from it misses a drawing.
    #[test]
    fn the_small_sheet_says_the_same_as_the_whole_one() {
        use crate::people::Drawings;
        let whole = Atlas::read(
            include_bytes!("../../../assets/packed/sprites.png"),
            include_str!("../../../assets/packed/manifest.json"),
        )
        .unwrap();
        let small = Atlas::load().unwrap();
        assert!(small.image.height() * 2 < whole.image.height());
        for id in small.ids() {
            assert_eq!(small.texels(id), whole.texels(id), "{id}");
            assert_eq!(small.get(id).unwrap().luma, whole.get(id).unwrap().luma);
        }
        for sprite in crate::relief::SPRITES {
            assert!(small.get(sprite).is_some(), "{sprite} is not carried");
        }
        let palette = crate::palette::Palette::load().unwrap();
        assert!(Drawings::load(&small, &palette) == Drawings::load(&whole, &palette));
    }

    #[test]
    fn ground_sprites_have_a_brightness_to_compare_against() {
        let atlas = Atlas::load().unwrap();
        let meadow = atlas.get("terrain_woodland_origins_meadow-a_base").unwrap();
        let beach = atlas.get("terrain_coastal_origins_beach-a_base").unwrap();
        let deep = atlas.get("water_coastal_origins_deep-a_base").unwrap();
        assert!(deep.luma > 0.0 && deep.luma < meadow.luma && meadow.luma < beach.luma);
    }
}
