//! Palette loading (`data/art/palettes/strata_core_v1.json`) and canvas -> RGBA conversion.

use crate::canvas::Canvas;
use image::{Rgba, RgbaImage};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Deserialize)]
struct Raw {
    colors: BTreeMap<String, String>,
    #[serde(default)]
    lighting: BTreeMap<String, BTreeMap<String, String>>,
}

pub struct Palette {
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
        for (k, v) in &raw.colors {
            colors.insert(k.clone(), hex(v)?);
        }
        let mut lighting = BTreeMap::new();
        for (st, m) in &raw.lighting {
            let mut mm = BTreeMap::new();
            for (k, v) in m {
                mm.insert(k.clone(), hex(v)?);
            }
            lighting.insert(st.clone(), mm);
        }
        Ok(Palette { colors, lighting })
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
