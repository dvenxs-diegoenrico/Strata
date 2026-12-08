//! Character recipe + colour helpers shared by the sprite, portrait and tall renderers (port of `render_characters.py`).

use crate::canvas::{name, Name};
use serde::Deserialize;

#[derive(Deserialize, Clone, Debug)]
pub struct Character {
    pub id: String,
    #[serde(default)]
    pub name: String,
    pub culture: String,
    pub era: String,
    pub skin: String,
    pub head_shape: String,
    pub eyes: String,
    #[serde(default)]
    pub brows: String,
    pub nose: String,
    pub hair: String,
    pub hair_color: String,
    pub facial_hair: String,
    pub cut: String,
    pub cloth_base: String,
    #[serde(default)]
    pub cloth_accent: Option<String>,
    pub headwear: String,
    pub accessory: String,
}

impl Character {
    /// `cloth_accent` as Python sees it (empty / missing is falsy).
    pub fn acc(&self) -> &str {
        self.cloth_accent.as_deref().unwrap_or("")
    }
}

#[derive(Deserialize, Clone, Debug)]
pub struct Profession {
    pub headwear: String,
    pub tool: String,
    pub apron: bool,
}

#[derive(Deserialize)]
pub struct Cast {
    pub age_stages: Vec<String>,
    pub age_showcase: Vec<String>,
    pub expressions: Vec<String>,
    pub characters: Vec<Character>,
    pub actions: Vec<String>,
}

pub fn cloth(hue: &str, tone: &str) -> Name {
    if tone.is_empty() {
        name(&format!("cloth_{hue}"))
    } else {
        name(&format!("cloth_{hue}_{tone}"))
    }
}

pub fn skin(k: &str, tone: &str) -> Name {
    if tone.is_empty() {
        name(&format!("skin_{k}"))
    } else {
        name(&format!("skin_{k}_{tone}"))
    }
}

/// base -> (shade, light)
pub fn hair_shade_light(base: &str) -> (Name, Name) {
    match base {
        "hair_black" => ("ink", "hair_brown"),
        "hair_brown" => ("hair_black", "hair_auburn"),
        "hair_auburn" => ("hair_brown", "roof_light"),
        "hair_blond" => ("thatch_mid", "sand_light"),
        "hair_gray" => ("rock_light", "parchment"),
        _ => ("dust", "bone"), // hair_white
    }
}

pub fn hair_for_age(base: &str, age: &str, side: bool) -> Name {
    if age == "elder" {
        return if base != "hair_gray" {
            "hair_gray"
        } else {
            "hair_white"
        };
    }
    if age == "middle_aged" && side {
        return "hair_gray";
    }
    name(base)
}

pub fn mouth_ink(ch: &Character) -> Name {
    if "def".contains(ch.skin.as_str()) {
        "ink"
    } else {
        "roof_dark"
    }
}
