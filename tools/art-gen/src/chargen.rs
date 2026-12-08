//! Profession recipes and the age-stage id token.

use crate::pyjson::Ordered;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct Professions {
    pub professions: Ordered<ProfRec>,
}
#[derive(Deserialize)]
pub struct ProfRec {
    pub headwear: String,
    pub tool: String,
    pub apron: bool,
    pub showcase: String,
}

/// Age stage as an ID token ('middle_aged' -> 'middle-aged').
pub fn tok(age: &str) -> String {
    age.replace('_', "-")
}
