//! Expands `starter_tiles.json` into canvases exactly like `pipeline.expand_specs` + the build loop's clean-up.

use crate::canvas::Canvas;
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
    #[serde(default)]
    pub role: String,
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
    #[serde(default)]
    pub fps: i64,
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
    #[serde(default)]
    pub element_animations: Vec<Value>,
}

pub fn orient(p: &Option<Value>) -> Option<&str> {
    p.as_ref()?.get("orient")?.as_str()
}

/// The pipeline's per-asset clean-up: tile-like roles absorb stray pixels; every asset loses checkerboards.
pub fn finish(mut c: Canvas, merge: bool) -> Canvas {
    if merge {
        c.merge_isolated();
    }
    c.despeckle();
    c
}
