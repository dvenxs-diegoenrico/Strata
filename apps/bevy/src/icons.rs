//! The packed badge icons (`assets/packed/icons.png`), drawn in the panels at whole art pixels,
//! as in the macroquad game's stories.
use std::collections::BTreeMap;

use bevy::asset::RenderAssetUsages;
use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
use bevy::prelude::*;
use serde::Deserialize;

use crate::atlas::MANIFEST;

const SHEET: &[u8] = include_bytes!("../../../assets/packed/icons.png");
const PREFIX: &str = "icon_system_origins_";
const SUFFIX: &str = "_intact";
/// Screen pixels per art pixel.
pub const SCALE: f32 = 3.0;

#[derive(Deserialize)]
struct Manifest {
    assets: Vec<Entry>,
}

#[derive(Deserialize)]
struct Entry {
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

/// Where each badge sits in the sheet, by short name (`dynasty`, `rise`...).
pub fn rects() -> BTreeMap<String, Rect> {
    rects_of(MANIFEST)
}

fn rects_of(manifest: &str) -> BTreeMap<String, Rect> {
    let Ok(manifest) = serde_json::from_str::<Manifest>(manifest) else {
        return BTreeMap::new();
    };
    manifest
        .assets
        .into_iter()
        .filter_map(|entry| {
            let name = entry.id.strip_prefix(PREFIX)?.strip_suffix(SUFFIX)?;
            Some((
                name.to_string(),
                Rect::new(entry.x, entry.y, entry.x + entry.w, entry.y + entry.h),
            ))
        })
        .collect()
}

#[derive(Resource)]
pub struct Icons {
    pub sheet: Handle<Image>,
    pub rects: BTreeMap<String, Rect>,
}

impl Icons {
    /// The badge as a UI image of its own size times `SCALE`, or nothing if it isn't packed.
    pub fn badge(&self, name: &str) -> Option<impl Bundle> {
        let rect = *self.rects.get(name)?;
        Some((
            ImageNode::new(self.sheet.clone()).with_rect(rect),
            Node {
                width: px(rect.width() * SCALE),
                height: px(rect.height() * SCALE),
                flex_shrink: 0.0,
                ..default()
            },
        ))
    }
}

pub fn load_icons(mut commands: Commands, images: Option<ResMut<Assets<Image>>>) {
    let Some(mut images) = images else {
        return;
    };
    let Ok(image) = Image::from_buffer(
        SHEET,
        ImageType::Extension("png"),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::nearest(),
        RenderAssetUsages::RENDER_WORLD,
    ) else {
        return;
    };
    commands.insert_resource(Icons {
        sheet: images.add(image),
        rects: rects(),
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use strata_panels::stories::icon_for;
    use strata_sim::stories::PATTERNS;

    #[test]
    fn the_small_manifest_keeps_every_badge_in_its_place() {
        let whole = rects_of(include_str!("../../../assets/packed/manifest.json"));
        assert!(!whole.is_empty());
        assert_eq!(rects(), whole);
    }

    #[test]
    fn every_story_pattern_has_its_own_badge_in_the_sheet() {
        let rects = rects();
        let mut seen = std::collections::BTreeSet::new();
        for pattern in PATTERNS {
            let name = icon_for(pattern);
            assert!(rects.contains_key(name), "{pattern}: no icon {name}");
            assert_ne!(name, "renown", "{pattern} falls back to the default");
            assert!(seen.insert(name), "{name} used twice");
        }
        assert!(rects.contains_key("renown"));
    }
}
