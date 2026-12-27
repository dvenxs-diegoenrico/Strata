//! The data of the moments (`data/people/moments.json`).
use super::super::rules::VALUES;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Rules {
    #[serde(default)]
    note: String,
    /// Of the residents who resist a temptation, those who warn the owner.
    pub warn_permille: u32,
    pub warn_opinion: WarnOpinion,
    pub medium_risk_from: u64,
    pub high_risk_from: u64,
    pub temptation: Temptation,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct WarnOpinion {
    /// The owner's of whoever warned them, and the other way round.
    pub owner: i8,
    pub own: i8,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Temptation {
    pub situation: String,
    pub desperate: String,
    pub options: [Choice; 3],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Choice {
    pub label: String,
    value: String,
    #[serde(default)]
    pub cost: String,
    pub gut: Gut,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Gut {
    #[serde(rename = "trait")]
    pub index: usize,
    pub text: String,
}

impl Choice {
    pub(super) fn value(&self) -> usize {
        VALUES
            .iter()
            .position(|name| *name == self.value)
            .expect("a choice serves one of the ten values")
    }
}

pub(super) fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules =
            serde_json::from_str(include_str!("../../../../../data/people/moments.json"))
                .expect("Strata moment data");
        assert!(rules.note.len() < 1_000 && rules.warn_permille <= 1_000);
        assert!(rules.medium_risk_from <= rules.high_risk_from);
        for choice in &rules.temptation.options {
            assert!(choice.gut.index < 7);
            choice.value();
        }
        rules
    })
}
