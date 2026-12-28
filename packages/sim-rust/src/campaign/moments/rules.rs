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
    #[serde(rename = "match")]
    pub matches: Match,
    pub seat: SeatCard,
    pub offer: OfferCard,
    pub first_trade: TradeCard,
}

/// Choosing a first trade: each option says its trade, who would teach it and how many live by it.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct TradeCard {
    pub situation: String,
    pub trade: String,
    pub teacher: String,
    pub nobody: String,
    /// Added when they went along to work as a child.
    pub practised: String,
    /// Why the trade of the home, or another one, cannot be chosen.
    pub same_home: String,
    pub no_room: String,
    pub no_home: String,
    pub no_other: String,
    pub options: [Choice; 3],
}

/// Giving a seat: `rival` is added when someone else could have it, `nobody` says why not.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SeatCard {
    pub situation: String,
    pub rival: String,
    pub nobody: String,
    pub options: [Choice; 3],
}

/// Being offered a seat: `next` or `vacant` says what comes of turning it down.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct OfferCard {
    pub situation: String,
    pub workmates: String,
    pub next: String,
    pub vacant: String,
    pub options: [Choice; 2],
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
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Match {
    /// Of the couples matched, those where one puts it off, and where one says no.
    pub wait_permille: u32,
    pub refuse_permille: u32,
    pub wait_days: u32,
    /// What the one refused thinks of it.
    pub refuse_opinion: i8,
    pub situation: String,
    pub no_trade: String,
    pub regard: Regard,
    pub options: [Choice; 3],
}

/// What someone thinks of the followed life, by their opinion.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Regard {
    pub friend: String,
    pub liked: String,
    pub stranger: String,
    pub wary: String,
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
        let matches = &rules.matches;
        assert!(matches.wait_permille + matches.refuse_permille <= 1_000);
        let cards = (rules.temptation.options.iter())
            .chain(&matches.options)
            .chain(&rules.seat.options)
            .chain(&rules.offer.options)
            .chain(&rules.first_trade.options);
        for choice in cards {
            assert!(choice.gut.index < 7);
            choice.value();
        }
        rules
    })
}
