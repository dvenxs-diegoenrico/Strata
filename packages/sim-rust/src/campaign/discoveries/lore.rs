//! What every trade teaches its town (`data/world/lore.json`). The fields of knowledge grow with
//! those who practise them, and `discoveries.json` names three trades: craft, trade and faith. The
//! land and office careers share the same people among fifteen more, so with them the towns learned
//! too little and no island reached the electric era in a century.
//!
//! With this layer a farmer, a miner or a judge teaches as well. No dice and no coin moved. Switched
//! on per game (`CampaignOptions::lore`, bit 15 of the save's second flag word), so earlier saves
//! replay as they did.
use super::super::{careers, Campaign};
use super::{Rules, MAX_TOWNS};
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawLore {
    #[serde(default)]
    note: String,
    sources: Vec<RawSource>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawSource {
    track: String,
    field: String,
    permille: u32,
}

struct Lesson {
    track: usize,
    field: String,
    permille: u64,
}

fn compile(text: &str) -> Result<Vec<Lesson>, String> {
    let raw: RawLore = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let _ = &raw.note;
    let lesson = |source: RawSource| {
        let track = careers::track_index(&source.track)
            .ok_or(format!("lore: unknown track {}", source.track))?;
        if !super::rules().fields.iter().any(|f| f.id == source.field) {
            return Err(format!("lore: unknown field {}", source.field));
        }
        // The four base ladders teach through `discoveries.json`: named here they would count twice.
        if track < careers::track_count() || source.permille > 1_000 {
            return Err(format!("lore: {} cannot teach that here", source.track));
        }
        Ok(Lesson {
            track,
            field: source.field,
            permille: u64::from(source.permille),
        })
    };
    raw.sources.into_iter().map(lesson).collect()
}

fn lessons() -> &'static [Lesson] {
    static LESSONS: OnceLock<Vec<Lesson>> = OnceLock::new();
    LESSONS.get_or_init(|| {
        compile(include_str!("../../../../../data/world/lore.json")).expect("Strata lore data")
    })
}

impl Campaign {
    pub fn lore_enabled(&self) -> bool {
        self.lore_on
    }

    /// Thousandths of a point that the land and office trades of a town add to a field this year;
    /// none without the layer.
    pub(super) fn lore_points(
        &self,
        rules: &Rules,
        field: usize,
        town: usize,
        skill: &[[u64; MAX_TOWNS]],
    ) -> u64 {
        if !self.lore_on {
            return 0;
        }
        lessons()
            .iter()
            .filter(|lesson| lesson.field == rules.fields[field].id)
            .map(|lesson| skill[lesson.track][town] * lesson.permille)
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_data_teaches_every_field_and_refuses_what_it_does_not_know() {
        for field in &super::super::rules().fields {
            assert!(
                lessons().iter().any(|l| l.field == field.id),
                "nobody new teaches {}",
                field.id
            );
        }
        let source = |track: &str, field: &str| {
            format!(r#"{{"sources":[{{"track":"{track}","field":"{field}","permille":5}}]}}"#)
        };
        assert!(compile(&source("farmer", "agriculture")).is_ok());
        assert!(compile(&source("wizard", "agriculture")).is_err());
        assert!(compile(&source("farmer", "magic")).is_err());
        assert!(compile(&source("craft", "craft")).is_err());
    }
}
