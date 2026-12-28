//! The data of the five surprises (`data/people/childhood_surprises.json`), checked when it is
//! first read.
use super::super::rules::{check, Choice};
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Rules {
    note: String,
    pub from_age: u32,
    pub to_age: u32,
    pub min_hurt_days: u32,
    pub max_hurt_days: u32,
    pub sick_parent: SickParent,
    pub blamed: Blamed,
    pub dare: Dare,
    pub bully: Bully,
    pub goodbye: Goodbye,
}

/// How likely an answer is for someone in the middle of a trait; it grows with it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Chance {
    pub permille: u32,
    pub r#trait: usize,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct SickParent {
    pub arise_permille: u32,
    pub rest_days: u32,
    pub chances: [Chance; 1],
    pub care_days: u32,
    pub care_opinion: i8,
    pub care_energy: i32,
    pub care_company: i32,
    pub neglect_opinion: i8,
    pub situation: String,
    pub options: [Choice; 2],
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Blamed {
    pub arise_permille: u32,
    pub rest_days: u32,
    pub chances: [Chance; 2],
    /// What the sibling thinks of them, and the parent of the sibling, once they tell.
    pub tell_sibling: i8,
    pub tell_parent: i8,
    pub quiet_parent: i8,
    pub take_sibling: i8,
    pub take_parent: i8,
    pub situation: String,
    pub options: [Choice; 3],
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Dare {
    pub arise_permille: u32,
    pub rest_days: u32,
    pub chances: [Chance; 1],
    pub hurt_permille: u32,
    pub accept_opinion: i8,
    pub laugh_opinion: i8,
    pub situation: String,
    pub options: [Choice; 2],
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Bully {
    pub arise_permille: u32,
    /// How badly someone must think of a child to bully them.
    pub from_opinion: i8,
    pub rest_days: u32,
    pub chances: [Chance; 2],
    /// Of a thousand who face someone of their age, those who come off worse, and how many more
    /// for each year the other is older.
    pub lose_permille: i32,
    pub lose_per_year: i32,
    pub face_opinion: i8,
    pub lose_opinion: i8,
    pub tell_opinion: i8,
    pub tell_friends: i8,
    pub tell_company: i32,
    pub away_company: i32,
    pub situation: String,
    pub nobody: String,
    pub options: [Choice; 3],
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Goodbye {
    pub arise_permille: u32,
    pub rest_days: u32,
    pub chances: [Chance; 2],
    pub bye_opinion: i8,
    pub bye_company: i32,
    pub write_opinion: i8,
    pub write_energy: i32,
    pub away_opinion: i8,
    pub situation: String,
    pub no_letters: String,
    pub options: [Choice; 3],
}

pub(super) fn young() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let text = include_str!("../../../../../../data/people/childhood_surprises.json");
        let rules: Rules = serde_json::from_str(text).expect("Strata childhood surprise data");
        assert!(rules.note.len() < 2_000 && rules.from_age <= rules.to_age && rules.to_age < 16);
        assert!((1..=rules.max_hurt_days).contains(&rules.min_hurt_days));
        assert!(rules.dare.hurt_permille <= 1_000);
        for kind in KINDS {
            let (arise, rest, chances, options) = rules.of(kind);
            assert!(arise <= 1_000 && rest > 0);
            assert_eq!(chances.len() + 1, options.len());
            assert!(chances.iter().all(|chance| chance.r#trait < 7));
            check(options);
        }
        rules
    })
}

impl Rules {
    pub(super) fn of(&self, kind: MomentKind) -> (u32, u32, &[Chance], &[Choice]) {
        macro_rules! parts {
            ($card:expr) => {
                (
                    $card.arise_permille,
                    $card.rest_days,
                    &$card.chances,
                    &$card.options,
                )
            };
        }
        match kind {
            MomentKind::SickParent => parts!(self.sick_parent),
            MomentKind::Blamed => parts!(self.blamed),
            MomentKind::Dare => parts!(self.dare),
            MomentKind::Bully => parts!(self.bully),
            _ => parts!(self.goodbye),
        }
    }
}
