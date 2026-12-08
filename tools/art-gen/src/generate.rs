//! Every procedurally generated asset of the recipes under `data/art/recipes`, keyed like `assets/raw_generated`.

use crate::canvas::Canvas;
use crate::character::Cast;
use crate::chargen::{portrait_canvases, sprite_canvases, tall_canvases, Professions};
use crate::icons::{render_icon, IconSpec};
use crate::kitgen::{kit_canvases, KitRecipe};
use crate::palette::Palette;
use crate::tilegen::{tile_canvases, TileRecipe};
use crate::{effects, foliage, ui};
use serde::Deserialize;
use std::collections::HashSet;
use std::path::Path;

pub struct Generated {
    /// Sub-directory of `assets/raw_generated` (`sprites`, `portraits`, `sprites_tall`, `effects`, `icons`, `ui`, `vegetation`).
    pub dir: &'static str,
    pub id: String,
    pub canvas: Canvas,
}

#[derive(Deserialize)]
struct Fx {
    effects: Vec<FxRec>,
}
#[derive(Deserialize)]
struct FxRec {
    id: String,
    kind: String,
    frames: i32,
}
#[derive(Deserialize)]
struct Fol {
    clumps: Vec<Clump>,
}
#[derive(Deserialize)]
struct Clump {
    id: String,
    variant: String,
}

fn read<T: serde::de::DeserializeOwned>(repo: &Path, rel: &str) -> Result<T, String> {
    let bytes = std::fs::read(repo.join(rel)).map_err(|e| format!("{rel}: {e}"))?;
    serde_json::from_slice(&bytes).map_err(|e| format!("{rel}: {e}"))
}

/// Generate everything. Like the original pipeline, the first asset with a given id wins and the world kit comes last.
pub fn generate_all(repo: &Path) -> Result<Vec<Generated>, String> {
    let mut out: Vec<Generated> = vec![];
    let mut push = |dir: &'static str, items: Vec<(String, Canvas)>| {
        for (id, canvas) in items {
            if !out.iter().any(|g| g.dir == dir && g.id == id) {
                out.push(Generated { dir, id, canvas });
            }
        }
    };
    let tiles: TileRecipe = read(repo, "data/art/recipes/starter_tiles.json")?;
    let cast: Cast = read(repo, "data/art/recipes/starter_cast.json")?;
    let profs: Professions = read(repo, "data/art/recipes/professions.json")?;
    let tile_items = tile_canvases(&tiles)?;
    let tile_ids: HashSet<String> = tile_items.iter().map(|(id, _)| id.clone()).collect();
    push("sprites", tile_items);
    push("sprites", sprite_canvases(&cast, &profs)?);
    push("portraits", portrait_canvases(&cast)?);
    let icons: IconSpec = read(repo, "data/art/recipes/icons.json")?;
    let mut icon_items = vec![];
    for rec in &icons.icons {
        icon_items.push((icons.id(rec), render_icon(rec, &icons)?));
    }
    push("icons", icon_items);
    push(
        "ui",
        ui::ui_canvases(&read(repo, "data/art/recipes/ui_frames.json")?)?,
    );
    let fol: Fol = read(repo, "data/art/recipes/foliage.json")?;
    let mut clumps = vec![];
    for c in &fol.clumps {
        clumps.push((c.id.clone(), foliage::render_leaf_clump(&c.variant)?));
    }
    push("vegetation", clumps);
    push("sprites_tall", tall_canvases(&cast)?);
    let fx: Fx = read(repo, "data/art/recipes/effects.json")?;
    let mut strips = vec![];
    for e in &fx.effects {
        strips.push((e.id.clone(), effects::render_strip(&e.kind, e.frames)?));
    }
    push("effects", strips);
    if repo.join("data/art/recipes/world_kit.json").exists() {
        let kit = kit_canvases(
            &read::<KitRecipe>(repo, "data/art/recipes/world_kit.json")?,
            &tile_ids,
        )?;
        push("sprites", kit.sprites);
        push("sprites_tall", kit.tall);
        push("portraits", kit.portraits);
    }
    Ok(out)
}

/// Resolve to RGBA through the palette (errors if any pixel is off-palette).
pub fn to_image(pal: &Palette, g: &Generated) -> Result<image::RgbaImage, String> {
    pal.to_image(&g.canvas)
        .map_err(|e| format!("{}: {e}", g.id))
}
