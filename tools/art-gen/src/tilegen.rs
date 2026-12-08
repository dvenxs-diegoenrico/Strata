//! Expands `starter_tiles.json` into canvases exactly like `pipeline.expand_specs` + the build loop's clean-up.

use crate::buildings::render_building;
use crate::canvas::Canvas;
use crate::props::{render_effect, render_element, render_prop};
use crate::rng::seeded_rng;
use crate::tiles::{
    animate_tile, render_bridge, render_terrain, road_tile as render_road, transition,
};
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
pub struct Terrain {
    pub id: String,
    pub kind: String,
    #[serde(default)]
    pub params: Option<Value>,
}
#[derive(Deserialize)]
pub struct Trans {
    pub id: String,
    pub a: String,
    pub b: String,
    pub rim: String,
}
#[derive(Deserialize)]
pub struct Kind {
    pub id: String,
    pub kind: String,
}
#[derive(Deserialize)]
pub struct Id {
    pub id: String,
}
#[derive(Deserialize)]
pub struct Building {
    pub category: String,
    pub biome: String,
    pub era: String,
    pub variant: String,
    pub style: String,
    pub states: Vec<String>,
}
#[derive(Deserialize)]
pub struct Animated {
    pub base: String,
    pub kind: String,
    #[serde(default)]
    pub params: Option<Value>,
}
#[derive(Deserialize)]
pub struct TileRecipe {
    pub terrain: Vec<Terrain>,
    pub transitions: Vec<Trans>,
    pub roads: Vec<Kind>,
    pub bridge: Vec<Id>,
    pub buildings: Vec<Building>,
    pub effects: Vec<Kind>,
    pub animated: Vec<Animated>,
    pub elements: Vec<Kind>,
    pub props: Vec<Kind>,
}

fn orient(p: &Option<Value>) -> Option<&str> {
    p.as_ref()?.get("orient")?.as_str()
}

/// The pipeline's per-asset clean-up: tile-like roles absorb stray pixels; every asset loses checkerboards.
fn finish(mut c: Canvas, merge: bool) -> Canvas {
    if merge {
        c.merge_isolated();
    }
    c.despeckle();
    c
}

pub fn tile_canvases(r: &TileRecipe) -> Result<Vec<(String, Canvas)>, String> {
    let mut out: Vec<(String, Canvas)> = vec![];
    for t in &r.terrain {
        let c = render_terrain(&t.kind, orient(&t.params), &mut seeded_rng(&[&t.id]))?;
        out.push((t.id.clone(), finish(c, true)));
    }
    for t in &r.transitions {
        let c = transition(&t.a, &t.b, &t.rim, &mut seeded_rng(&[&t.id]))?;
        out.push((t.id.clone(), finish(c, true)));
    }
    for t in &r.roads {
        out.push((
            t.id.clone(),
            finish(render_road(&t.kind, &mut seeded_rng(&[&t.id]))?, true),
        ));
    }
    for t in &r.bridge {
        out.push((
            t.id.clone(),
            finish(render_bridge(&mut seeded_rng(&[&t.id]))?, true),
        ));
    }
    for an in &r.animated {
        let t = r
            .terrain
            .iter()
            .find(|t| t.id == an.base)
            .ok_or("animated base missing")?;
        let prefix = an.base.rsplit_once('_').ok_or("bad base id")?.0;
        for k in 1..=3 {
            let mut base = render_terrain(&t.kind, orient(&t.params), &mut seeded_rng(&[&t.id]))?;
            base.merge_isolated();
            base.despeckle();
            let c = animate_tile(
                &an.kind,
                orient(&an.params),
                &base,
                k,
                &mut seeded_rng(&[&t.id]),
            )?;
            out.push((format!("{prefix}_flow-{k}"), finish(c, true)));
        }
    }
    for e in &r.elements {
        out.push((e.id.clone(), finish(render_element(&e.kind)?, false)));
    }
    for e in &r.props {
        out.push((
            e.id.clone(),
            finish(render_prop(&e.kind, &mut seeded_rng(&[&e.id]))?, true),
        ));
    }
    for b in &r.buildings {
        for st in &b.states {
            let id = format!("{}_{}_{}_{}_{}", b.category, b.biome, b.era, b.variant, st);
            out.push((id, finish(render_building(&b.style, st)?, true)));
        }
    }
    for e in &r.effects {
        out.push((
            e.id.clone(),
            finish(render_effect(&e.kind, &mut seeded_rng(&[&e.id]))?, false),
        ));
    }
    Ok(out)
}
