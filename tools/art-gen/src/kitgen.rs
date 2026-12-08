//! Expands `world_kit.json` like `pipeline.expand_specs`' world-kit block (terrain/building/prop clean-up included).

use crate::canvas::Canvas;
use crate::character::Character;
use crate::portrait::render_portrait;
use crate::rng::seeded_rng;
use crate::sprite::render_sprite;
use crate::tall::render_tall;
use crate::tilegen::{Building, Kind};
use crate::worldkit::{kit_prop, kit_terrain, render_kit_building};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct KitRecipe {
    pub buildings: Vec<Building>,
    pub props: Vec<Kind>,
    pub terrain: Vec<Kind>,
    pub crowd: Vec<Character>,
}

pub struct KitAssets {
    pub sprites: Vec<(String, Canvas)>,
    pub tall: Vec<(String, Canvas)>,
    pub portraits: Vec<(String, Canvas)>,
}

fn finish(mut c: Canvas, merge: bool) -> Canvas {
    if merge {
        c.merge_isolated();
    }
    c.despeckle();
    c
}

/// `existing`: ids already produced by earlier recipes; like `pipeline.add`, a kit entry with a taken id is skipped
/// (the kit's `meadow` collides with the starter tile of the same id).
pub fn kit_canvases(
    r: &KitRecipe,
    existing: &std::collections::HashSet<String>,
) -> Result<KitAssets, String> {
    let (mut sprites, mut tall, mut portraits) = (vec![], vec![], vec![]);
    for b in &r.buildings {
        for st in &b.states {
            let id = format!("{}_{}_{}_{}_{}", b.category, b.biome, b.era, b.variant, st);
            sprites.push((id, finish(render_kit_building(&b.style, st)?, true)));
        }
    }
    for e in &r.props {
        sprites.push((e.id.clone(), finish(kit_prop(&e.kind)?, true)));
    }
    for t in r.terrain.iter().filter(|t| !existing.contains(&t.id)) {
        sprites.push((
            t.id.clone(),
            finish(kit_terrain(&t.kind, &mut seeded_rng(&[&t.id]))?, true),
        ));
    }
    for c in &r.crowd {
        let pre = format!("character_{}_{}_{}", c.culture, c.era, c.id);
        sprites.push((
            format!("{pre}-adult_idle"),
            finish(render_sprite(c, "adult", None, "idle")?, false),
        ));
        for st in ["walking-a", "walking-b"] {
            sprites.push((
                format!("{pre}-adult_{st}"),
                finish(render_sprite(c, "adult", None, st)?, false),
            ));
        }
        tall.push((
            format!("{pre}-tall_idle"),
            finish(render_tall(c, "idle")?, false),
        ));
        portraits.push((
            format!("portrait_{}_{}_{}-adult_neutral", c.culture, c.era, c.id),
            finish(render_portrait(c, "adult", "neutral")?, false),
        ));
    }
    Ok(KitAssets {
        sprites,
        tall,
        portraits,
    })
}
