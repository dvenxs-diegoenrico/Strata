//! The numbers and words of `data/world/fame.json`.
use super::FameKind;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Rules {
    pub earns: Earns,
    pub tells: Tells,
    pub drift: Drift,
    pub effects: Effects,
    pub kinds: Vec<Kind>,
    pub forgotten: String,
    pub undone: String,
    /// One and many of each `Unit`.
    pub units: [[String; 2]; 5],
    pub famed: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Earns {
    pub top_rank: u8,
    pub floors: [u32; FameKind::COUNT],
    pub years_per_death: u32,
    pub risings: u32,
    pub rising_weighs: u32,
    pub passes: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Tells {
    pub grown_from: u32,
    pub from_age: u32,
    pub until_age: u32,
    pub lived: u8,
    pub percent: u32,
    pub fade: u8,
    pub least: u8,
    pub held_below: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Drift {
    pub status: i64,
    pub opinion: i64,
    pub most_permille: u16,
    pub least_permille: u16,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Effects {
    pub bond: i8,
    pub bond_to: i8,
    pub pull: u32,
}

#[derive(Deserialize)]
pub(super) struct Kind {
    pub name: String,
    pub begins: String,
    pub takes: String,
}

pub(super) fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let text = include_str!("../../../../../data/world/fame.json");
        let rules: Rules = serde_json::from_str(text).expect("Strata fame data");
        assert_eq!(rules.kinds.len(), FameKind::COUNT);
        assert!(rules.earns.floors.iter().all(|&floor| floor > 0));
        assert!(rules.earns.years_per_death > 0 && rules.earns.risings > 0);
        assert!((1..=100).contains(&rules.tells.percent) && rules.tells.least > 0);
        assert!(rules.tells.lived >= rules.tells.least && rules.tells.lived <= 100);
        assert!(rules.tells.until_age < rules.tells.grown_from);
        assert!(
            (1..=1_000).contains(&rules.drift.least_permille) && rules.drift.most_permille >= 1_000
        );
        assert!(rules.effects.bond > 0 && rules.effects.bond_to > 0);
        rules
    })
}
