//! The data of the page of the year (`data/people/years.json`).
use super::{Activity, LEANINGS, YEAR_TURNS};
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Rules {
    #[serde(default)]
    note: String,
    pub owed_weeks: OwedWeeks,
    pub small_child: SmallChild,
    pub least_free_weeks: u32,
    pub no_wage: String,
    pub rival_opinion: i8,
    pub most_events: usize,
    pub leanings: [Leaning; LEANINGS],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct OwedWeeks {
    infant: u32,
    child: u32,
    youth: u32,
    young: u32,
    prime: u32,
    elder: u32,
    twilight: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct SmallChild {
    pub under_age: u32,
    pub weeks: u32,
    pub most: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Leaning {
    /// What the data calls it; the save keeps the position in the list.
    #[serde(rename = "id")]
    _id: String,
    activity: String,
    pub weeks: u32,
    pub label: String,
    pub gives: String,
    pub costs: String,
}

impl Leaning {
    pub(super) fn activity(&self) -> Activity {
        Activity::ALL
            .into_iter()
            .find(|activity| activity.key() == self.activity)
            .expect("a leaning names an activity")
    }
}

impl OwedWeeks {
    pub(super) fn of(&self, stage: usize) -> u32 {
        [
            self.infant,
            self.child,
            self.youth,
            self.young,
            self.prime,
            self.elder,
            self.twilight,
        ][stage]
    }
}

pub(super) fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules =
            serde_json::from_str(include_str!("../../../../../data/people/years.json"))
                .expect("Strata year data");
        assert!(rules.note.len() < 1_000 && rules.least_free_weeks > 0);
        for leaning in &rules.leanings {
            assert!((1..=YEAR_TURNS).contains(&leaning.weeks));
            leaning.activity();
        }
        rules
    })
}
