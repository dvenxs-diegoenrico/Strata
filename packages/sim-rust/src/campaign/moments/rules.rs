//! The data of the moments (`data/people/moments.json`, and `surprises.json` for the kinds of
//! option `surprises`).
use super::super::rules::VALUES;
use super::super::Risk;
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

impl Rules {
    /// The band a chance of being found out, in permille, is shown as.
    pub(super) fn risk(&self, chance: u64) -> Risk {
        if chance < self.medium_risk_from {
            Risk::Low
        } else if chance < self.high_risk_from {
            Risk::Medium
        } else {
            Risk::High
        }
    }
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
    friend: String,
    liked: String,
    stranger: String,
    wary: String,
}

impl Regard {
    pub(super) fn of(&self, opinion: i8) -> &str {
        match opinion {
            50.. => &self.friend,
            1.. => &self.liked,
            0 => &self.stranger,
            _ => &self.wary,
        }
    }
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

pub(super) fn check(options: &[Choice]) {
    for choice in options {
        assert!(choice.gut.index < 7);
        choice.value();
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Surprises {
    note: String,
    pub accusation: Accusation,
    pub levy: Levy,
    pub plea: Plea,
    pub leaving: Leaving,
    pub rising: Rising,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Rising {
    /// Of the adults of a town that rises, those who cross to the side their group is not on,
    /// those who declare for the one it is on and those who keep out, in the order of the dice.
    pub cross_permille: u32,
    pub declare_permille: u32,
    pub out_permille: u32,
    /// What each person who took a side adds to its power, and the most all of them can.
    pub strength: i64,
    pub strength_cap: i64,
    /// What the winners think of whoever stood with them and against them.
    pub with_opinion: i8,
    pub against_opinion: i8,
    pub situation: String,
    /// The situation when whoever leads the rising is also who rules.
    pub ruler_leads: String,
    /// Where each group of the council stands.
    pub groups: [String; 3],
    pub options: [Choice; 3],
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Leaving {
    /// Of the homes about to leave, those that stay, and for how long they do not think of it.
    pub stay_permille: u32,
    pub stay_months: u32,
    pub situation: String,
    /// How a town is: what is wrong, in the order of `Campaign::troubles`. In the one they would
    /// go to less hunger counts (`little_food`). `eased` and `fine` when nothing is wrong in the
    /// town they would leave and in the other.
    pub town: String,
    pub troubles: [String; 5],
    pub little_food: String,
    pub eased: String,
    pub fine: String,
    pub friends: String,
    pub one_friend: String,
    pub no_friends: String,
    pub options: [Choice; 2],
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Plea {
    /// How long a home that was asked is left in peace.
    pub season_days: u32,
    /// What is asked for, in days of the asker's bread, and how many times that the home asked
    /// must hold.
    pub bread_days: u64,
    pub purse_times: u64,
    /// Residents who give it if as kind as can be, and those who lend it whatever they are like.
    pub give_permille: u32,
    pub lend_permille: u32,
    /// What the asker thinks of being helped and of being refused, and what the family and the
    /// town think of whoever gives.
    pub give_opinion: i8,
    pub refuse_opinion: i8,
    pub give_standing: [i8; 2],
    pub situation: String,
    /// Who is at the asker's home and how long without bread; `one_day` is one of those days.
    pub family: String,
    pub alone: String,
    pub days: String,
    pub one_day: String,
    pub no_coin: String,
    pub owes: String,
    pub options: [Choice; 3],
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Levy {
    /// How long an answer stands, from the day it was asked.
    pub answer_days: u32,
    pub situation: String,
    pub options: [Choice; 2],
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Accusation {
    /// Whether the accuser believes a denial: with no opinion of the accused, for each point of
    /// it, taken off when it is a lie, and the least and most it can be.
    pub believe_permille: i32,
    pub believe_per_opinion: i32,
    pub believe_less_if_true: i32,
    pub believe_min: i32,
    pub believe_max: i32,
    /// Residents who deny it if as outgoing as can be, and who pay what they took if as
    /// scrupulous.
    pub deny_permille: u32,
    pub pay_back_permille: u32,
    /// What the accuser thinks of a denial they do not believe.
    pub disbelieved_opinion: i8,
    /// What the town thinks of whoever paid.
    pub pay_back_standing: i8,
    pub situation: String,
    pub guilty: String,
    pub innocent: String,
    pub no_coin: String,
    pub options: [Choice; 3],
}

pub(super) fn surprises() -> &'static Surprises {
    static RULES: OnceLock<Surprises> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Surprises =
            serde_json::from_str(include_str!("../../../../../data/people/surprises.json"))
                .expect("Strata surprise data");
        assert!(rules.note.len() < 1_000);
        let accusation = &rules.accusation;
        assert!(accusation.deny_permille + accusation.pay_back_permille <= 1_000);
        assert!(0 <= accusation.believe_min && accusation.believe_min <= accusation.believe_max);
        assert!(accusation.believe_max <= 1_000);
        check(&accusation.options);
        assert!(rules.levy.answer_days > 0);
        check(&rules.levy.options);
        let plea = &rules.plea;
        assert!(plea.season_days > 0 && plea.bread_days > 0 && plea.purse_times > 0);
        assert!(plea.give_permille + plea.lend_permille <= 1_000);
        check(&plea.options);
        let leaving = &rules.leaving;
        assert!(leaving.stay_permille <= 1_000 && leaving.stay_months > 0);
        check(&leaving.options);
        let rising = &rules.rising;
        assert!(rising.cross_permille + rising.declare_permille + rising.out_permille <= 1_000);
        assert!(rising.strength >= 0 && rising.strength_cap >= 0);
        check(&rising.options);
        rules
    })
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
        check(&rules.temptation.options);
        check(&matches.options);
        check(&rules.seat.options);
        check(&rules.offer.options);
        check(&rules.first_trade.options);
        rules
    })
}
