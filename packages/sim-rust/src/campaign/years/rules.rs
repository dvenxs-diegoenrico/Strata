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
    /// What learning gives a child who does not read yet (childhood layer).
    pub learning_gives: String,
    pub rival_opinion: i8,
    pub most_events: usize,
    pub bad_weeks: BadWeeks,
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

/// What the weeks that yielded were weeks of.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct BadWeeks {
    pub hungry: String,
    pub ill: String,
    pub low: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Leaning {
    /// What the data calls it; the save keeps the position in the list.
    #[serde(rename = "id")]
    _id: String,
    activity: String,
    /// Its weeks are spent at a parent's work (`childhood/upbringing.rs`).
    #[serde(default)]
    pub at_work: bool,
    pub weeks: u32,
    pub label: String,
    pub gives: String,
    pub costs: String,
}

impl Leaning {
    fn named(&self) -> Option<Activity> {
        Activity::ALL
            .into_iter()
            .find(|activity| activity.key() == self.activity)
    }

    pub(super) fn activity(&self) -> Activity {
        self.named().expect("a leaning names an activity")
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

impl Rules {
    /// What in the data would break the page, if anything.
    fn problem(&self) -> Option<&'static str> {
        if self.note.len() >= 1_000 {
            return Some("the note is too long");
        }
        if self.least_free_weeks == 0 || (0..7).any(|stage| self.owed_weeks.of(stage) > YEAR_TURNS)
        {
            return Some("a stage of life owes more than the year");
        }
        let BadWeeks { hungry, ill, low } = &self.bad_weeks;
        if [hungry, ill, low].into_iter().any(String::is_empty) {
            return Some("a bad week does not say of what");
        }
        for (index, leaning) in self.leanings.iter().enumerate() {
            if !(1..=YEAR_TURNS).contains(&leaning.weeks) {
                return Some("a leaning does not fit in the year");
            }
            if leaning.label.is_empty() || leaning.gives.is_empty() {
                return Some("a leaning does not say what it is or gives");
            }
            if leaning.named().is_none() {
                return Some("a leaning names no activity");
            }
            let before = &self.leanings[..index];
            if before
                .iter()
                .any(|other| other.activity == leaning.activity && other.at_work == leaning.at_work)
            {
                return Some("two leanings share an activity");
            }
        }
        None
    }
}

pub(super) fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules =
            serde_json::from_str(include_str!("../../../../../data/people/years.json"))
                .expect("Strata year data");
        assert_eq!(rules.problem(), None, "Strata year data");
        rules
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    #[test]
    fn data_that_would_break_the_page_is_refused() {
        let good: Value =
            serde_json::from_str(include_str!("../../../../../data/people/years.json")).unwrap();
        let problem = |data: Value| serde_json::from_value::<Rules>(data).unwrap().problem();
        assert_eq!(problem(good.clone()), None);
        for (at, value) in [
            ("/leanings/1/activity", json!("work")),
            ("/leanings/1/activity", json!("fly")),
            ("/leanings/0/label", json!("")),
            ("/leanings/0/gives", json!("")),
            ("/leanings/0/weeks", json!(0)),
            ("/leanings/0/weeks", json!(49)),
            ("/owedWeeks/twilight", json!(49)),
            ("/leastFreeWeeks", json!(0)),
            ("/badWeeks/low", json!("")),
        ] {
            let mut data = good.clone();
            *data.pointer_mut(at).unwrap() = value;
            assert!(problem(data).is_some(), "{at}");
        }
    }
}
