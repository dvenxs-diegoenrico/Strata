//! Palette loading (`data/art/palettes/strata_core_v1.json`) and canvas -> RGBA conversion.

use crate::canvas::Canvas;
use crate::pyjson::Ordered;
use image::{Rgba, RgbaImage};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Deserialize)]
struct Raw {
    id: String,
    colors: Ordered<String>,
    #[serde(default)]
    lighting: Option<Ordered<Ordered<String>>>,
}

/// Colour names with their RGB, in file order.
pub type Ramp = Vec<(String, [u8; 3])>;

pub struct Palette {
    pub id: String,
    /// File order (the LUT textures depend on it).
    pub order: Vec<(String, [u8; 3])>,
    pub lighting_order: Vec<(String, Ramp)>,
    pub colors: BTreeMap<String, [u8; 3]>,
    pub lighting: BTreeMap<String, BTreeMap<String, [u8; 3]>>,
}

fn hex(s: &str) -> Result<[u8; 3], String> {
    let b = s
        .strip_prefix('#')
        .filter(|b| b.len() == 6)
        .ok_or_else(|| format!("bad colour {s}"))?;
    let p = |i: usize| u8::from_str_radix(&b[i..i + 2], 16).map_err(|e| format!("{s}: {e}"));
    Ok([p(0)?, p(2)?, p(4)?])
}

impl Palette {
    pub fn load(repo: &Path) -> Result<Self, String> {
        let text = std::fs::read(repo.join("data/art/palettes/strata_core_v1.json"))
            .map_err(|e| e.to_string())?;
        let raw: Raw = serde_json::from_slice(&text).map_err(|e| e.to_string())?;
        let mut colors = BTreeMap::new();
        let mut order = vec![];
        for (k, v) in &raw.colors.0 {
            colors.insert(k.clone(), hex(v)?);
            order.push((k.clone(), hex(v)?));
        }
        let mut lighting = BTreeMap::new();
        let mut lighting_order = vec![];
        for (st, m) in raw.lighting.iter().flat_map(|l| l.0.iter()) {
            let mut mm = BTreeMap::new();
            let mut ord = vec![];
            for (k, v) in &m.0 {
                mm.insert(k.clone(), hex(v)?);
                ord.push((k.clone(), hex(v)?));
            }
            lighting.insert(st.clone(), mm);
            lighting_order.push((st.clone(), ord));
        }
        Ok(Palette {
            id: raw.id,
            order,
            lighting_order,
            colors,
            lighting,
        })
    }

    /// Every legal pixel colour: the base colours and all lighting ramps.
    pub fn all_hexes(&self) -> std::collections::HashSet<[u8; 3]> {
        let ramps = self
            .lighting_order
            .iter()
            .flat_map(|(_, r)| r.iter().map(|(_, c)| *c));
        self.order.iter().map(|(_, c)| *c).chain(ramps).collect()
    }

    /// `#RRGGBB` (uppercase) of a palette colour.
    pub fn hex_of(&self, name: &str) -> Result<String, String> {
        let [r, g, b] = self
            .colors
            .get(name)
            .ok_or_else(|| format!("colour {name} is not in the palette"))?;
        Ok(hex_str([*r, *g, *b]))
    }

    /// Resolve every pixel; an unknown colour name is an error (art cannot leave the palette).
    pub fn to_image(&self, c: &Canvas) -> Result<RgbaImage, String> {
        let mut im = RgbaImage::new(c.w as u32, c.h as u32);
        for y in 0..c.h {
            for x in 0..c.w {
                let px = match c.get(x, y) {
                    None => Rgba([0, 0, 0, 0]),
                    Some(n) => {
                        let [r, g, b] = self
                            .colors
                            .get(n)
                            .ok_or_else(|| format!("colour {n} is not in the palette"))?;
                        Rgba([*r, *g, *b, 255])
                    }
                };
                im.put_pixel(x as u32, y as u32, px);
            }
        }
        Ok(im)
    }
}

pub fn hex_str(c: [u8; 3]) -> String {
    format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2])
}
