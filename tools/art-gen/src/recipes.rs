//! Asset naming rules and the recipe files the generator reads (`data/art/recipes`).

use crate::character::Cast;
use crate::chargen::Professions;
use crate::icons::IconSpec;
use crate::kitgen::KitRecipe;
use crate::pyjson::Ordered;
use crate::tilegen::TileRecipe;
use crate::ui::UiSpec;
use serde::Deserialize;
use std::path::Path;

const CATEGORIES: [&str; 14] = [
    "terrain",
    "water",
    "vegetation",
    "prop",
    "building",
    "character",
    "portrait",
    "profession",
    "effect",
    "scene",
    "icon",
    "ui",
    "narrative",
    "fauna",
];
const ERAS: [&str; 8] = [
    "origins",
    "village",
    "town",
    "institutions",
    "industry",
    "networks",
    "contemporary",
    "future",
];
const STATES: [&str; 40] = [
    "base",
    "intact",
    "construction",
    "damaged",
    "idle",
    "working",
    "walking-a",
    "walking-b",
    "walking-c",
    "walking-d",
    "loop",
    "flow-1",
    "flow-2",
    "flow-3",
    "flap-a",
    "flap-b",
    "puff-a",
    "puff-b",
    "puff-c",
    "sleeping",
    "socializing",
    "eating",
    "carrying",
    "celebrating",
    "arguing",
    "grieving",
    "illness",
    "overlay",
    "dawn",
    "noon",
    "sunset",
    "night",
    "neutral",
    "content",
    "curious",
    "confident",
    "worried",
    "tired",
    "angry",
    "grieving",
];

fn segment(s: &str) -> bool {
    !s.is_empty()
        && s.split('-').all(|p| {
            !p.is_empty()
                && p.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
}

/// `[category]_[culture-or-biome]_[era]_[variant]_[state]`, validated like `pipeline.parse_name`.
pub fn parse_name(id: &str) -> Result<[String; 5], String> {
    let p: Vec<&str> = id.split('_').collect();
    if p.len() != 5 || !p.iter().all(|s| segment(s)) {
        return Err(format!(
            "bad asset id (need category_culture-or-biome_era_variant_state): {id:?}"
        ));
    }
    if !CATEGORIES.contains(&p[0]) {
        return Err(format!("{id}: unknown category {:?}", p[0]));
    }
    if !ERAS.contains(&p[2]) {
        return Err(format!("{id}: unknown era {:?}", p[2]));
    }
    if !STATES.contains(&p[4]) {
        return Err(format!("{id}: unknown state {:?}", p[4]));
    }
    Ok([p[0], p[1], p[2], p[3], p[4]].map(String::from))
}

#[derive(Deserialize)]
struct EraFile {
    eras: Vec<Ordered<serde_json::Value>>,
}
#[derive(Deserialize)]
pub struct FxFile {
    pub frame_px: i32,
    pub effects: Vec<FxRec>,
}
#[derive(Deserialize)]
pub struct FxRec {
    pub id: String,
    pub kind: String,
    pub frames: i32,
    pub fps: i64,
    #[serde(rename = "use")]
    pub usage: String,
}
#[derive(Deserialize)]
pub struct FolFile {
    pub clumps: Vec<Clump>,
    pub ramp: Vec<String>,
    pub glint: String,
}
#[derive(Deserialize)]
pub struct Clump {
    pub id: String,
    pub variant: String,
}
#[derive(Deserialize)]
pub struct TallFile {
    pub states: Vec<String>,
}

fn read<T: serde::de::DeserializeOwned>(repo: &Path, rel: &str) -> Result<T, String> {
    let bytes = std::fs::read(repo.join(rel)).map_err(|e| format!("{rel}: {e}"))?;
    serde_json::from_slice(&bytes).map_err(|e| format!("{rel}: {e}"))
}
fn read_opt<T: serde::de::DeserializeOwned>(repo: &Path, rel: &str) -> Result<Option<T>, String> {
    if repo.join(rel).exists() {
        read(repo, rel).map(Some)
    } else {
        Ok(None)
    }
}

pub struct Recipes {
    pub cast: Cast,
    pub profs: Professions,
    pub tiles: TileRecipe,
    pub icons: IconSpec,
    pub ui: UiSpec,
    pub fx: Option<FxFile>,
    pub fol: Option<FolFile>,
    pub tall: Option<TallFile>,
    pub kit: Option<KitRecipe>,
    /// Civic order and unrest kit, appended after the world kit.
    pub civic: Option<KitRecipe>,
    /// Seats of power (rulers, legitimacy, levy law), appended after the civic kit.
    pub seat: Option<KitRecipe>,
    /// Interest groups, statutes and the paths of law, appended after the seat kit.
    pub council: Option<KitRecipe>,
    /// Rebellion and civil war, appended after the council kit.
    pub war: Option<KitRecipe>,
    /// Diplomacy between towns, appended after the war kit.
    pub diplomacy: Option<KitRecipe>,
    /// Migration, funerals and floods, appended after the diplomacy kit.
    pub life: Option<KitRecipe>,
    /// Grain spoilage, appended after the life kit.
    pub spoilage: Option<KitRecipe>,
    /// Epidemics and the volcano, appended after the spoilage kit.
    pub disaster: Option<KitRecipe>,
    /// Fires, appended after the disaster kit.
    pub fire: Option<KitRecipe>,
    pub eras: Option<Vec<Ordered<serde_json::Value>>>,
}

impl Recipes {
    /// `kit = false` leaves the world kit out (what the committed sheets contain).
    pub fn load(repo: &Path, kit: bool) -> Result<Self, String> {
        let r = "data/art/recipes";
        Ok(Recipes {
            cast: read(repo, &format!("{r}/starter_cast.json"))?,
            profs: read(repo, &format!("{r}/professions.json"))?,
            tiles: read(repo, &format!("{r}/starter_tiles.json"))?,
            icons: read(repo, &format!("{r}/icons.json"))?,
            ui: read(repo, &format!("{r}/ui_frames.json"))?,
            fx: read_opt(repo, &format!("{r}/effects.json"))?,
            fol: read_opt(repo, &format!("{r}/foliage.json"))?,
            tall: read_opt(repo, &format!("{r}/tall.json"))?,
            eras: read_opt::<EraFile>(repo, &format!("{r}/era_signifiers.json"))?.map(|f| f.eras),
            fire: if kit {
                read_opt(repo, &format!("{r}/fire_kit.json"))?
            } else {
                None
            },
            disaster: if kit {
                read_opt(repo, &format!("{r}/disaster_kit.json"))?
            } else {
                None
            },
            spoilage: if kit {
                read_opt(repo, &format!("{r}/spoilage_kit.json"))?
            } else {
                None
            },
            life: if kit {
                read_opt(repo, &format!("{r}/life_kit.json"))?
            } else {
                None
            },
            diplomacy: if kit {
                read_opt(repo, &format!("{r}/diplomacy_kit.json"))?
            } else {
                None
            },
            war: if kit {
                read_opt(repo, &format!("{r}/war_kit.json"))?
            } else {
                None
            },
            council: if kit {
                read_opt(repo, &format!("{r}/council_kit.json"))?
            } else {
                None
            },
            seat: if kit {
                read_opt(repo, &format!("{r}/seat_kit.json"))?
            } else {
                None
            },
            civic: if kit {
                read_opt(repo, &format!("{r}/civic_kit.json"))?
            } else {
                None
            },
            kit: if kit {
                read_opt(repo, &format!("{r}/world_kit.json"))?
            } else {
                None
            },
        })
    }
}
