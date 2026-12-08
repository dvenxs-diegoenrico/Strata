//! Expands the cast + profession recipes into canvases exactly like `pipeline.expand_specs`.

use crate::canvas::Canvas;
use crate::character::{Cast, Character, Profession};
use crate::portrait::render_portrait;
use crate::sprite::render_sprite;
use crate::tall::render_tall;
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize)]
pub struct Professions {
    pub professions: BTreeMap<String, ProfRec>,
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

pub const TALL_POSES: [&str; 3] = ["idle", "walking-a", "walking-b"];

fn find<'a>(cast: &'a Cast, id: &str) -> Result<&'a Character, String> {
    cast.characters
        .iter()
        .find(|c| c.id == id)
        .ok_or_else(|| format!("unknown character {id}"))
}

/// 24px sprites: base cast, age showcase, actions, professions.
pub fn sprite_canvases(cast: &Cast, profs: &Professions) -> Result<Vec<(String, Canvas)>, String> {
    let mut out = vec![];
    for c in &cast.characters {
        out.push((
            format!("character_{}_{}_{}-adult_idle", c.culture, c.era, c.id),
            render_sprite(c, "adult", None, "idle")?,
        ));
    }
    for cid in &cast.age_showcase {
        let c = find(cast, cid)?;
        for age in &cast.age_stages {
            out.push((
                format!(
                    "character_{}_{}_{}-{}_idle",
                    c.culture,
                    c.era,
                    cid,
                    tok(age)
                ),
                render_sprite(c, age, None, "idle")?,
            ));
        }
    }
    for c in &cast.characters {
        for st in &cast.actions {
            out.push((
                format!("character_{}_{}_{}-adult_{}", c.culture, c.era, c.id, st),
                render_sprite(c, "adult", None, st)?,
            ));
        }
    }
    for (p, v) in &profs.professions {
        let c = find(cast, &v.showcase)?;
        let prof = Profession {
            headwear: v.headwear.clone(),
            tool: v.tool.clone(),
            apron: v.apron,
        };
        for st in ["idle", "working"] {
            out.push((
                format!("profession_{}_{}_{}-{}_{}", c.culture, c.era, p, c.id, st),
                render_sprite(c, "adult", Some(&prof), st)?,
            ));
        }
    }
    Ok(out)
}

pub fn portrait_canvases(cast: &Cast) -> Result<Vec<(String, Canvas)>, String> {
    let mut out = vec![];
    for c in &cast.characters {
        for ex in &cast.expressions {
            out.push((
                format!("portrait_{}_{}_{}-adult_{}", c.culture, c.era, c.id, ex),
                render_portrait(c, "adult", ex)?,
            ));
        }
    }
    for cid in &cast.age_showcase {
        let c = find(cast, cid)?;
        for age in &cast.age_stages {
            out.push((
                format!(
                    "portrait_{}_{}_{}-{}_neutral",
                    c.culture,
                    c.era,
                    cid,
                    tok(age)
                ),
                render_portrait(c, age, "neutral")?,
            ));
        }
    }
    Ok(out)
}

pub fn tall_canvases(cast: &Cast) -> Result<Vec<(String, Canvas)>, String> {
    let mut out = vec![];
    for pose in TALL_POSES {
        for c in &cast.characters {
            out.push((
                format!("character_{}_{}_{}-tall_{}", c.culture, c.era, c.id, pose),
                render_tall(c, pose)?,
            ));
        }
    }
    Ok(out)
}
