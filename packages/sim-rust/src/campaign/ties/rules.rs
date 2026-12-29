//! The data of the ties (`data/people/ties.json`).
use super::{Act, Activity};
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(in super::super) struct Rules {
    #[serde(default)]
    note: String,
    /// What someone must think of a person for that person to turn to the next.
    pub enough: i8,
    pub familiar_percent: u32,
    /// Weeks it takes a good opinion to lose a point.
    pub warm_fade_weeks: u32,
    pub friend_opinion: i8,
    pub rival_opinion: i8,
    /// Weeks the followed life may owe at once.
    pub most_owed: u32,
    pub again_days: u32,
    /// People the followed life can be told to see often.
    pub most_seen: usize,
    pub grief_days: u32,
    pub comfort_days: u32,
    /// Times someone is courted before a proposal.
    pub courtings: u32,
    /// Phrases for what someone thinks of the reader: the least opinion each one starts at.
    pub regards: Vec<Regard>,
    /// The phrase for one of the family who thinks nothing in particular.
    pub of_yours: String,
    /// The most people a page lists.
    pub most_listed: usize,
    pub acts: [ActRule; Act::ALL.len()],
    pub blocked: Blocked,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(in super::super) struct Regard {
    pub from: i8,
    pub text: String,
}

/// What an act takes and moves, in the order of [`Act::ALL`].
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(in super::super) struct ActRule {
    id: String,
    pub label: String,
    activity: String,
    /// Added to what the activity does for the needs.
    pub needs: [i32; 5],
    /// Of whoever it is done to, and of whoever does it.
    pub theirs: i8,
    pub own: i8,
    pub min_age: u32,
    /// The least the other must think of them already.
    pub trust: i8,
    pub told: String,
}

/// Why an act cannot be done.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(in super::super) struct Blocked {
    pub stranger: String,
    pub gone: String,
    pub dead: String,
    pub rival: String,
    pub answer: String,
    pub soon: String,
    pub no_days: String,
    pub owed: String,
    pub year: String,
    pub young: String,
    pub trust: String,
    pub trouble: String,
    pub comforted: String,
    pub coin: String,
    pub bread: String,
    pub debt: String,
    pub home: String,
    pub married: String,
    #[serde(rename = "match")]
    pub matching: String,
    pub courting: String,
    pub refused: String,
    pub waiting: String,
    pub tale: String,
    pub crowd: String,
}

impl ActRule {
    fn named(&self) -> Option<Activity> {
        Activity::ALL.into_iter().find(|a| a.key() == self.activity)
    }

    pub fn activity(&self) -> Activity {
        self.named().expect("an act names an activity")
    }
}

pub(in super::super) fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules =
            serde_json::from_str(include_str!("../../../../../data/people/ties.json"))
                .expect("Strata ties data");
        assert!(rules.familiar_percent <= 100 && rules.warm_fade_weeks > 0);
        assert!(rules.rival_opinion < 0 && rules.friend_opinion <= rules.enough);
        assert!(rules
            .regards
            .windows(2)
            .all(|two| two[0].from > two[1].from));
        assert!(rules.regards.last().is_some_and(|last| last.from == -100));
        for (act, rule) in Act::ALL.into_iter().zip(&rules.acts) {
            assert!(rule.id == act.key(), "the acts are out of order");
            assert!(rule.named().is_some(), "{}: unknown activity", rule.id);
        }
        let _ = &rules.note;
        rules
    })
}
