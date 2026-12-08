//! The `world_kit.json` recipe shape (expanded by `specs`).

use crate::character::Character;
use crate::tilegen::{Building, Kind};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct KitRecipe {
    pub buildings: Vec<Building>,
    pub props: Vec<Kind>,
    pub terrain: Vec<Kind>,
    pub crowd: Vec<Character>,
}
