//! Badge icons from the packed `icons.png` sheet, looked up by name (`icon_system_origins_<name>_intact`).

use std::collections::BTreeMap;

use macroquad::prelude::*;
use serde::Deserialize;

const SHEET: &[u8] = include_bytes!("../../../assets/packed/icons.png");
const MANIFEST: &str = include_str!("../../../assets/packed/manifest.json");

#[derive(Deserialize)]
struct Manifest {
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    id: String,
    #[serde(default)]
    x: f32,
    #[serde(default)]
    y: f32,
    #[serde(default)]
    w: f32,
    #[serde(default)]
    h: f32,
}

/// Source rectangle of every packed icon, by short name.
pub fn rects() -> BTreeMap<String, Rect> {
    let manifest: Manifest = serde_json::from_str(MANIFEST).expect("valid Strata art manifest");
    manifest
        .assets
        .into_iter()
        .filter_map(|a| {
            let name =
                a.id.strip_prefix("icon_system_origins_")?
                    .strip_suffix("_intact")?;
            Some((name.to_string(), Rect::new(a.x, a.y, a.w, a.h)))
        })
        .collect()
}

pub struct Icons {
    sheet: Texture2D,
    rects: BTreeMap<String, Rect>,
}

impl Icons {
    pub fn new() -> Self {
        let sheet = Texture2D::from_file_with_format(SHEET, Some(ImageFormat::Png));
        sheet.set_filter(FilterMode::Nearest);
        Self {
            sheet,
            rects: rects(),
        }
    }

    /// Draws icon `name` with its top-left corner at `at`, `scale` screen pixels per art pixel.
    pub fn draw(&self, name: &str, at: Vec2, scale: f32) {
        if let Some(&source) = self.rects.get(name) {
            draw_texture_ex(
                &self.sheet,
                at.x,
                at.y,
                WHITE,
                DrawTextureParams {
                    source: Some(source),
                    dest_size: Some(source.size() * scale),
                    ..Default::default()
                },
            );
        }
    }
}
