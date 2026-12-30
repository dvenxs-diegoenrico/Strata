//! The numbers and names of `data/world/remembrance.json`.
use super::Calamity;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Rules {
    pub spell: Spells,
    pub most: usize,
    pub holds: Holds,
    pub told: Told,
    pub day: Day,
    pub feast: Feast,
    pub ends: Ends,
    pub kinds: Vec<Kind>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Spells {
    pub quiet_days: u32,
    pub least_dead: u32,
    pub dead_permille: u32,
    pub least_homes: u32,
    pub homes_permille: u32,
    pub homes_per_death: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Holds {
    pub from_age: u32,
    pub loss: u8,
    pub lived: u8,
    pub most_held: usize,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Told {
    pub percent: u32,
    pub fade: u8,
    pub least: u8,
    pub until_age: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Day {
    pub firm: u8,
    pub company: u8,
    pub bond: i8,
    pub bond_to: i8,
    pub mates: usize,
    pub told_every: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Feast {
    pub lived_below: u32,
    pub company: u8,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Ends {
    pub held_below: u32,
}

#[derive(Deserialize)]
pub(super) struct Kind {
    pub name: String,
    pub short: String,
    /// «lo» or «la», as in «quedan 3 que la vivieron».
    pub pronoun: String,
}

pub(super) fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let text = include_str!("../../../../../data/world/remembrance.json");
        let rules: Rules = serde_json::from_str(text).expect("Strata remembrance data");
        assert_eq!(rules.kinds.len(), Calamity::COUNT);
        // Room for every day of a town and one more: see `hold`.
        assert!(rules.most > 0 && rules.holds.most_held > rules.most && rules.told.percent <= 100);
        assert!(rules.told.least > 0 && rules.day.firm >= rules.told.least);
        assert!(rules.day.told_every > 0);
        rules
    })
}
