//! Every procedurally generated asset of the recipes under `data/art/recipes`, keyed like `assets/raw_generated`.

use crate::canvas::Canvas;
use crate::palette::Palette;
use crate::recipes::Recipes;
use crate::specs::expand_specs;
use std::path::Path;

pub struct Generated {
    /// Sub-directory of `assets/raw_generated` (`sprites`, `portraits`, `sprites_tall`, `effects`, `icons`, `ui`, `vegetation`).
    pub dir: &'static str,
    pub id: String,
    pub canvas: Canvas,
}

/// Generate everything, world kit included. The first asset with a given id wins.
pub fn generate_all(repo: &Path) -> Result<Vec<Generated>, String> {
    let rc = Recipes::load(repo, true)?;
    Ok(expand_specs(&rc)?
        .into_iter()
        .map(|s| Generated {
            dir: s.dir(),
            id: s.id,
            canvas: s.canvas,
        })
        .collect())
}

/// Resolve to RGBA through the palette (errors if any pixel is off-palette).
pub fn to_image(pal: &Palette, g: &Generated) -> Result<image::RgbaImage, String> {
    pal.to_image(&g.canvas)
        .map_err(|e| format!("{}: {e}", g.id))
}
