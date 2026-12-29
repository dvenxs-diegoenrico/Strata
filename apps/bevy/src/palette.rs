//! The official palette (`data/art/palettes/strata_core_v1.json`) and how the relief paints each biome.
//!
//! Every color the view draws comes from the palette file, so the 3D world and the packed pixel art
//! share one set of hex values (Biblia de arte v2, §6).
use std::collections::BTreeMap;

use serde::Deserialize;

const PALETTE: &str = include_str!("../../../data/art/palettes/strata_core_v1.json");
const TERRAIN: &str = include_str!("../../../data/world/terrain.json");

#[derive(Deserialize)]
struct PaletteFile {
    colors: BTreeMap<String, String>,
    ramps: BTreeMap<String, Vec<String>>,
}

#[derive(Deserialize)]
struct TerrainFile {
    biomes: Vec<Biome>,
}

#[derive(Deserialize)]
struct Biome {
    id: String,
}

/// An sRGB color from the palette, 0-255 per channel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Swatch(pub [u8; 3]);

impl Swatch {
    fn parse(hex: &str) -> Result<Self, &'static str> {
        let digits = hex.strip_prefix('#').ok_or("palette colors start with #")?;
        if digits.len() < 6 {
            return Err("palette colors have six hex digits");
        }
        let channel = |at: usize| {
            u8::from_str_radix(&digits[at..at + 2], 16).map_err(|_| "palette color is not hex")
        };
        Ok(Self([channel(0)?, channel(2)?, channel(4)?]))
    }

    /// Linear RGBA, the space vertex colors are stored in.
    pub fn linear(self) -> [f32; 4] {
        let linear = |c: u8| {
            let c = f32::from(c) / 255.0;
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        [linear(self.0[0]), linear(self.0[1]), linear(self.0[2]), 1.0]
    }
}

/// How one kind of ground looks from above and from the side.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ground {
    /// Top colors from low to high ground: the relief reads by its color steps as well as its light.
    pub ramp: Vec<Swatch>,
    pub side: Swatch,
}

impl Ground {
    /// Top color for a height between 0 (lowest) and 1 (highest).
    pub fn top(&self, height: f32) -> Swatch {
        let last = self.ramp.len().saturating_sub(1);
        let step = (height.clamp(0.0, 1.0) * self.ramp.len() as f32) as usize;
        self.ramp[step.min(last)]
    }
}

#[derive(Clone, PartialEq)]
pub struct Palette {
    colors: BTreeMap<String, Swatch>,
    /// Indexed like `Tile::biome - 1` (the order of `data/world/terrain.json`).
    biomes: Vec<Ground>,
    /// Same index; wet ground keeps its own color at the shore instead of turning to beach.
    wetlands: Vec<bool>,
    pub beach: Ground,
    pub town: Ground,
    pub deep_water: Swatch,
    pub shallow_water: Swatch,
    pub ink: Swatch,
}

/// Biomes whose ground keeps its own color at the shore instead of turning to beach.
const WETLANDS: [&str; 2] = ["marsh", "jungle"];

/// Which palette ramp paints the top of each biome id, and which color its cliffs.
/// Presentation only: the biomes themselves are data. A ramp name may also be a single color.
const BIOME_GROUND: [(&str, &str, &str); 9] = [
    ("mountain", "rock", "rock_dark"),
    ("glacier", "bone", "rock_light"),
    ("tundra", "rock_light", "rock_mid"),
    ("desert", "sand", "sand_dark"),
    ("steppe", "grass_light", "soil_mid"),
    ("jungle", "leaf_dark", "soil_dark"),
    ("marsh", "grass_dark", "soil_dark"),
    ("forest", "forest", "soil_dark"),
    ("plains", "grass", "soil_mid"),
];

impl Palette {
    pub fn load() -> Result<Self, &'static str> {
        let file: PaletteFile =
            serde_json::from_str(PALETTE).map_err(|_| "strata_core_v1.json is not valid")?;
        let colors = file
            .colors
            .iter()
            .map(|(name, hex)| Ok((name.clone(), Swatch::parse(hex)?)))
            .collect::<Result<BTreeMap<_, _>, &'static str>>()?;
        let named = |name: &str| {
            colors
                .get(name)
                .copied()
                .ok_or("palette is missing a color")
        };
        let ramp = |name: &str| -> Result<Vec<Swatch>, &'static str> {
            match file.ramps.get(name) {
                Some(names) => names.iter().map(|name| named(name)).collect(),
                None => Ok(vec![named(name)?]),
            }
        };
        let ground = |top: &str, side: &str| -> Result<Ground, &'static str> {
            Ok(Ground {
                ramp: ramp(top)?,
                side: named(side)?,
            })
        };
        let terrain: TerrainFile =
            serde_json::from_str(TERRAIN).map_err(|_| "terrain.json is not valid")?;
        let biomes = terrain
            .biomes
            .iter()
            .map(|biome| {
                let (_, top, side) = BIOME_GROUND
                    .iter()
                    .find(|(id, _, _)| *id == biome.id)
                    .ok_or("a biome in terrain.json has no ground colors")?;
                ground(top, side)
            })
            .collect::<Result<Vec<_>, _>>()?;
        let wetlands = terrain
            .biomes
            .iter()
            .map(|biome| WETLANDS.contains(&biome.id.as_str()))
            .collect();
        Ok(Self {
            wetlands,
            beach: ground("sand_mid", "sand_dark")?,
            town: ground("road_light", "road_dark")?,
            deep_water: named("water_deep")?,
            shallow_water: named("water_shallow")?,
            ink: named("ink")?,
            biomes,
            colors,
        })
    }

    /// Every color name of the palette.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.colors.keys().map(String::as_str)
    }

    pub fn get(&self, name: &str) -> Option<Swatch> {
        self.colors.get(name).copied()
    }

    /// Ground for `Tile::biome` (1-based; 0 is water and has no ground).
    pub fn biome(&self, biome: u8) -> Option<&Ground> {
        usize::from(biome)
            .checked_sub(1)
            .and_then(|index| self.biomes.get(index))
    }

    pub fn wetland(&self, biome: u8) -> bool {
        usize::from(biome)
            .checked_sub(1)
            .and_then(|index| self.wetlands.get(index).copied())
            .unwrap_or(false)
    }

    pub fn contains(&self, swatch: Swatch) -> bool {
        self.colors.values().any(|&color| color == swatch)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_biome_has_ground_from_the_palette() {
        let palette = Palette::load().expect("palette loads");
        let file: TerrainFile = serde_json::from_str(TERRAIN).unwrap();
        for index in 0..file.biomes.len() {
            let ground = palette.biome(index as u8 + 1).expect("biome painted");
            assert!(!ground.ramp.is_empty());
            assert!(ground.ramp.iter().all(|&c| palette.contains(c)));
            assert!(palette.contains(ground.side));
        }
        assert!(palette.biome(0).is_none());
    }

    #[test]
    fn ramps_climb_from_low_to_high_ground() {
        let palette = Palette::load().unwrap();
        let plains = palette.biome(9).unwrap();
        assert_eq!(plains.ramp.len(), 4);
        assert_eq!(plains.top(0.0), palette.get("grass_dark").unwrap());
        assert_eq!(plains.top(0.99), palette.get("grass_hi").unwrap());
        assert_eq!(plains.top(7.0), palette.get("grass_hi").unwrap());
    }

    #[test]
    fn hex_parses_and_linearizes() {
        let ink = Swatch::parse("#171916").unwrap();
        assert_eq!(ink, Swatch([0x17, 0x19, 0x16]));
        assert!(Swatch::parse("171916").is_err());
        let [r, g, b, a] = Swatch([255, 0, 128]).linear();
        assert_eq!((r, g, a), (1.0, 0.0, 1.0));
        assert!((b - 0.2158).abs() < 1e-3);
    }
}
