//! The vertical-slice scenes (port of `scenes.build_scenes`): the island map, the village view at four times of day
//! and three weather views, composed from the validated tiles. Lighting swaps each colour for its palette partner.

use crate::character::Character;
use crate::island::{build_island, Island, H, TS, W};
use crate::layout::{variant_id, VILLAGE_FOLK, VILLAGE_LAYOUT};
use crate::palette::{hex_str, Palette};
use crate::pyjson::J;
use crate::rng::{seeded_rng, PyRandom};
use image::{imageops, Rgba, RgbaImage};
use std::collections::{BTreeMap, BTreeSet, HashMap};

const CROP: (u32, u32, u32, u32) = (8, 14, 35, 28);

pub struct Scene {
    pub id: String,
    pub image: RgbaImage,
    pub meta: J,
}

/// Pillow's `alpha_composite` for the palette-locked case: sprite pixels are fully opaque or fully transparent.
fn over(dst: &mut RgbaImage, src: &RgbaImage, x: u32, y: u32) -> Result<(), String> {
    for (sx, sy, p) in src.enumerate_pixels() {
        match p[3] {
            0 => {}
            255 => dst.put_pixel(x + sx, y + sy, *p),
            a => return Err(format!("semi-transparent pixel (alpha {a}) in a sprite")),
        }
    }
    Ok(())
}

fn add_weather(
    img: &RgbaImage,
    overlay: &RgbaImage,
    rng: &mut PyRandom,
) -> Result<RgbaImage, String> {
    let mut out = img.clone();
    for ty in 0..img.height() / TS {
        for tx in 0..img.width() / TS {
            let mut t = overlay.clone();
            if rng.random() < 0.5 {
                t = imageops::flip_horizontal(&t);
            }
            if rng.random() < 0.5 {
                t = imageops::flip_vertical(&t);
            }
            over(&mut out, &t, tx * TS, ty * TS)?;
        }
    }
    Ok(out)
}

/// Time-of-day grade: each base colour maps to its explicit lighting-ramp partner from the palette file.
fn grade(img: &RgbaImage, state: &str, pal: &Palette) -> Result<RgbaImage, String> {
    if state == "noon" {
        return Ok(img.clone());
    }
    let ramp: HashMap<&str, [u8; 3]> = pal
        .lighting_order
        .iter()
        .find(|(s, _)| s == state)
        .ok_or_else(|| format!("no lighting ramp for {state}"))?
        .1
        .iter()
        .map(|(n, c)| (n.as_str(), *c))
        .collect();
    let mut hex_to: HashMap<[u8; 3], [u8; 3]> = HashMap::new();
    for (name, c) in &pal.order {
        if let Some(t) = ramp.get(name.as_str()) {
            hex_to.entry(*c).or_insert(*t);
        }
    }
    let mut out = img.clone();
    for p in out.pixels_mut() {
        if p[3] != 0 {
            let t = hex_to
                .get(&[p[0], p[1], p[2]])
                .copied()
                .unwrap_or([p[0], p[1], p[2]]);
            *p = Rgba([t[0], t[1], t[2], 255]);
        }
    }
    Ok(out)
}

fn sorted_unique(v: impl Iterator<Item = String>) -> J {
    J::strs(&v.collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>())
}

pub fn build_scenes(
    images: &BTreeMap<String, RgbaImage>,
    pal: &Palette,
    chars: &[Character],
    isl: &Island,
) -> Result<Vec<Scene>, String> {
    let img = |id: &str| {
        images
            .get(id)
            .ok_or_else(|| format!("scene needs missing asset {id}"))
    };
    let mut full = isl.ground.clone();
    let meadow = img(crate::island::base("grass").ok_or("no grass tile")?)?;
    let mut order: Vec<_> = VILLAGE_LAYOUT.to_vec();
    order.sort_by_key(|b| b.1);
    let mut placed = vec![];
    for (x, y, variant, state) in order {
        imageops::replace(
            &mut full,
            meadow,
            (x as u32 * TS) as i64,
            (y as u32 * TS) as i64,
        );
        let sid = format!("{}_{state}", variant_id(variant));
        over(&mut full, img(&sid)?, x as u32 * TS, y as u32 * TS)?;
        placed.push(sid);
    }
    let mut folk_list: Vec<_> = VILLAGE_FOLK.to_vec();
    folk_list.sort_by_key(|f| f.1);
    let mut folk = vec![];
    for (x, y, cid, act) in folk_list {
        let c = chars
            .iter()
            .find(|c| c.id == cid)
            .ok_or_else(|| format!("unknown villager {cid}"))?;
        let sid = format!("character_{}_{}_{cid}-adult_{act}", c.culture, c.era);
        over(&mut full, img(&sid)?, x as u32 * TS, y as u32 * TS)?;
        folk.push(sid);
    }
    let crop = imageops::crop_imm(
        &full,
        CROP.0 * TS,
        CROP.1 * TS,
        (CROP.2 - CROP.0) * TS,
        (CROP.3 - CROP.1) * TS,
    )
    .to_image();
    let crop_tiles = J::ints(&[(CROP.2 - CROP.0) as i64, (CROP.3 - CROP.1) as i64]);
    let suffix = |s: &String| {
        s.rsplit_once('_')
            .map(|p| p.1.to_string())
            .unwrap_or_default()
    };
    let mut out = vec![Scene {
        id: "scene_volcanic_village_island-map_noon".into(),
        image: full,
        meta: J::Obj(vec![
            ("tiles".into(), J::ints(&[W as i64, H as i64])),
            ("kind".into(), J::s("island-map")),
            ("buildings".into(), J::Int(placed.len() as i64)),
            ("villagers".into(), J::Int(folk.len() as i64)),
            (
                "features".into(),
                J::strs(&[
                    "volcano", "river", "coast", "mountain", "forest", "fertile", "village",
                ]),
            ),
        ]),
    }];
    for st in ["dawn", "noon", "sunset", "night"] {
        out.push(Scene {
            id: format!("scene_volcanic_village_village-view_{st}"),
            image: grade(&crop, st, pal)?,
            meta: J::Obj(vec![
                ("tiles".into(), crop_tiles.clone()),
                ("kind".into(), J::s("village-view")),
                ("lighting".into(), J::s(st)),
                ("buildings".into(), J::Int(placed.len() as i64)),
                ("building_ids".into(), sorted_unique(placed.iter().cloned())),
                ("villagers".into(), J::Int(folk.len() as i64)),
                (
                    "villager_actions".into(),
                    sorted_unique(folk.iter().map(suffix)),
                ),
                (
                    "states_shown".into(),
                    sorted_unique(placed.iter().map(suffix)),
                ),
            ]),
        });
    }
    for (wid, kind, st) in [
        ("village-rain", "rain-light", "noon"),
        ("village-ashfall", "ashfall", "sunset"),
        ("village-fog", "fog-low", "dawn"),
    ] {
        let ov = img(&format!("effect_volcanic_origins_{kind}_overlay"))?;
        let mut rng = seeded_rng(&[&format!("w-{wid}")]);
        let base = if kind != "fog-low" {
            grade(&add_weather(&crop, ov, &mut rng)?, st, pal)?
        } else {
            add_weather(&grade(&crop, st, pal)?, ov, &mut rng)?
        };
        out.push(Scene {
            id: format!("scene_volcanic_village_{wid}_{st}"),
            image: base,
            meta: J::Obj(vec![
                ("tiles".into(), crop_tiles.clone()),
                ("kind".into(), J::s("weather-view")),
                ("weather".into(), J::s(kind)),
                ("lighting".into(), J::s(st)),
                ("buildings".into(), J::Int(placed.len() as i64)),
                ("villagers".into(), J::Int(folk.len() as i64)),
            ]),
        });
    }
    Ok(out)
}

/// Every pixel of a scene must be opaque and on the palette.
pub fn check_scene(s: &Scene, pal: &Palette) -> Result<Vec<String>, String> {
    let ok = pal.all_hexes();
    let mut used = BTreeSet::new();
    for p in s.image.pixels() {
        if p[3] == 0 || !ok.contains(&[p[0], p[1], p[2]]) {
            return Err(format!("scene {}: off-palette or transparent pixels", s.id));
        }
        used.insert(hex_str([p[0], p[1], p[2]]));
    }
    Ok(used.into_iter().collect())
}

/// Keep the island builder reachable from here for callers that only need scenes.
pub fn island_for(images: &BTreeMap<String, RgbaImage>) -> Result<Island, String> {
    build_island(images, "strata-island-a")
}
