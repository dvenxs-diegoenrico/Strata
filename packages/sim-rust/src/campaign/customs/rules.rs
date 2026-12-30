//! The numbers and names of `data/world/customs.json`.
use super::{CustomKind, DAYS_PER_YEAR};
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
pub(super) struct Rules {
    pub begins: Begins,
    pub joins: Joins,
    pub table: Laid,
    pub ends: Ends,
    pub kinds: Vec<Kind>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Begins {
    pub seen_days: u32,
    pub cares_from: i8,
    pub kindness: u8,
    pub spare_days: u64,
    pub rest_days: u32,
    pub most: usize,
    pub asked_days: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Joins {
    pub likes: i8,
    pub keep_days: u64,
    pub share_days: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Laid {
    pub hunger: u8,
    pub portions: u32,
    pub bond: i8,
    pub bond_to: i8,
    pub told_every: u32,
}

#[derive(Deserialize)]
pub(super) struct Ends {
    pub missed: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Kind {
    pub name: String,
    /// The day of the year it is laid on.
    pub of_year: u32,
}

pub(super) fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let text = include_str!("../../../../../data/world/customs.json");
        let rules: Rules = serde_json::from_str(text).expect("Strata customs data");
        assert_eq!(rules.kinds.len(), CustomKind::COUNT);
        assert!(rules.kinds.iter().all(|kind| kind.of_year < DAYS_PER_YEAR));
        // Whoever begins one can pay for it.
        assert!(rules.begins.spare_days > rules.joins.keep_days);
        assert!(rules.table.hunger > 0 && rules.table.portions > 0 && rules.table.told_every > 0);
        assert!(rules.ends.missed > 0);
        rules
    })
}
