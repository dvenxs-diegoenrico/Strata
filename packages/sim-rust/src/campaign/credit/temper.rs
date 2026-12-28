//! Greed and prudence over bread on credit (`data/world/temper.json`). Credit saved those who
//! could not pay for bread, and about as many died with the granary empty; and everyone lent and
//! asked alike. With this layer a town whose grain runs low lends no more bread, and the people
//! at the head of each household lend and ask by their character:
//!
//! - who lends: the greedy take interest on bread where debts are written, and where a debt is a
//!   word they lend to kin alone; the fair ask for nothing; nobody lends to whom they loathe;
//! - who asks: the proud and nervous go hungrier before they ask, unless a child is hungry; the
//!   patient ask for fewer days;
//! - who collects: a kind creditor gives more time once; a greedy one leaves the debtor little;
//! - who gives: the generous feed a neighbour who has no wage to pledge;
//! - what stays: a debtor is thankful for bread lent free and resents usury, usury costs a name in
//!   town, and people change: a loan lost hardens, bread in need softens, and both wear off.
//!   A household that failed before pays the greedy more, until it repays.
//!
//! `Campaign::greed`, `shame` and `patience` are the only places that read a character, so the
//! inner life can move them there. No dice. Switched on per game (`CampaignOptions::temper`, needs
//! `credit`; bit 9 of the save's second flag word), so earlier saves replay as they did.
use super::super::intervention::GRAIN_PER_DAY;
use super::super::people::change_opinion;
use super::super::*;
use super::{Lender, Loan};
use serde::Deserialize;
use std::sync::OnceLock;

/// Places in `Life::traits` and `Life::values` (`rules.rs`).
const AGREEABLE: usize = 3;
const NERVOUS: usize = 4;
const PATIENT: usize = 6;
const WEALTH: usize = 0;
const STATUS: usize = 1;
const FAIRNESS: usize = 6;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Rules {
    #[serde(default)]
    note: String,
    guard_days: u32,
    greedy_from: u64,
    usury_per_point: u64,
    usury_max: u64,
    grudge_at: i8,
    pride_from: u64,
    /// Hundredths of a point of hunger.
    shame_per_point: u64,
    shame_max: u64,
    child_age: u32,
    patience_step: i64,
    min_days: i64,
    max_days: i64,
    thanks: i8,
    resentment: i8,
    /// Months more a kind creditor gives, once.
    grace_months: u32,
    /// Days of bread a greedy creditor leaves a debtor when the debt comes due.
    greedy_leaves_days: u64,
    /// What life teaches, in points of greed: a loan lost, bread lent free in need, bread paid
    /// with usury; never more than `lesson_max` either way, and a point fades every month.
    hardened: i32,
    softened: i32,
    taught_usury: i32,
    lesson_max: i32,
    /// Greed below which a household gives bread to who has no wage to pledge, and how many days.
    gives_below: u64,
    gift_days: u64,
    /// Interest the greedy add for each time the household failed before.
    risk_per_failure: u64,
    failures_max: u8,
    /// What usury costs a name in town.
    usury_standing: i8,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules =
            serde_json::from_str(include_str!("../../../../../data/world/temper.json"))
                .expect("Strata temper data");
        assert!(
            rules.greedy_from <= 100
                && rules.usury_max <= 1_000
                && rules.shame_max <= 100
                && rules.patience_step > 0
                && (1..=rules.max_days).contains(&rules.min_days)
                && rules.thanks >= 0
                && rules.resentment >= 0
                && rules.usury_standing >= 0
                && (0..=100).contains(&rules.lesson_max),
            "temper data out of range"
        );
        let _ = &rules.note;
        rules
    })
}

/// How a household lends bread, for whoever looks at it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Manner {
    /// Asks nothing for it.
    Fair,
    /// Takes interest, or lends to kin alone where debts are a word.
    Greedy,
}

impl Campaign {
    pub fn temper_enabled(&self) -> bool {
        self.lending.temper
    }

    pub(in super::super) fn temper_turn_on(&mut self) {
        self.lending.temper = true;
    }

    /// 0 to 100: love of wealth, and what a person lacks of fairness and kindness.
    /// What life has taught them moves it.
    pub(in super::super) fn greed(&self, person: usize) -> u64 {
        let life = &self.lives[person];
        let lacks = |have: u8| 100 - u64::from(have.min(100));
        let born = (u64::from(life.values[WEALTH].min(100))
            + lacks(life.values[FAIRNESS])
            + lacks(life.traits[AGREEABLE]))
            / 3;
        let lesson = self.lending.lessons.get(&person).copied().unwrap_or(0);
        (born as i64 + i64::from(lesson)).clamp(0, 100) as u64
    }

    /// Something happened to `person` that moves their greed.
    fn learn_greed(&mut self, person: usize, points: i32) {
        let most = rules().lesson_max;
        let lesson = self.lending.lessons.entry(person).or_insert(0);
        *lesson = (*lesson + points).clamp(-most, most);
    }

    /// Month's end: what life taught wears off, a point at a time.
    pub(super) fn temper_month(&mut self) {
        self.lending.lessons.retain(|_, lesson| {
            *lesson -= lesson.signum();
            *lesson != 0
        });
    }

    /// 0 to 100: love of standing, and nerves.
    fn shame(&self, person: usize) -> u64 {
        let life = &self.lives[person];
        (u64::from(life.values[STATUS].min(100)) + u64::from(life.traits[NERVOUS].min(100))) / 2
    }

    /// 0 to 100: how much tomorrow counts.
    fn patience(&self, person: usize) -> i64 {
        i64::from(self.lives[person].traits[PATIENT].min(100))
    }

    /// How a household lends bread; `None` without the layer or with nobody at home.
    pub fn lending_manner(&self, home: usize) -> Option<Manner> {
        let head = self.head(home).filter(|_| self.lending.temper)?;
        Some(if self.greed(head) >= rules().greedy_from {
            Manner::Greedy
        } else {
            Manner::Fair
        })
    }

    /// Whether the town's grain on sale is too low to be lent against.
    pub(super) fn granary_guarded(&self, town: usize, on_sale: u32) -> bool {
        let people = self.lending.residents[town];
        self.lending.temper && on_sale < people * GRAIN_PER_DAY * rules().guard_days
    }

    /// The hunger at which a household asks: `usual`, and more for the proud unless a child is
    /// the one who is hungry.
    pub(super) fn asks_at(&self, home: usize, usual: u8) -> u8 {
        let Some(head) = self.head(home).filter(|_| self.lending.temper) else {
            return usual;
        };
        let rule = rules();
        let mut members = self.homes[home].members.iter();
        let child = members.any(|&id| {
            let life = &self.lives[id];
            let days = self.day as i32 - life.born_day;
            life.hunger >= usual && days < (rule.child_age * DAYS_PER_YEAR) as i32
        });
        if child {
            return usual;
        }
        let over = self.shame(head).saturating_sub(rule.pride_from);
        usual + (over * rule.shame_per_point / 100).min(rule.shame_max) as u8
    }

    /// The days of bread a household asks for.
    pub(super) fn asks_days(&self, home: usize, usual: u64) -> u64 {
        let Some(head) = self.head(home).filter(|_| self.lending.temper) else {
            return usual;
        };
        let rule = rules();
        let less = (self.patience(head) - 50) / rule.patience_step;
        (usual as i64 - less).clamp(rule.min_days, rule.max_days) as u64
    }

    /// Whether a household would lend bread to another at all. `word`: where a debt is a word,
    /// not written.
    pub(super) fn would_lend(&self, lender: usize, home: usize, word: bool) -> bool {
        let (Some(rich), Some(poor)) = (self.head(lender), self.head(home)) else {
            return true;
        };
        if !self.lending.temper {
            return true;
        }
        let rule = rules();
        let known = self.lives[rich].opinions.iter().find(|(id, _)| *id == poor);
        if known.is_some_and(|&(_, opinion)| opinion <= rule.grudge_at) {
            return false;
        }
        !word
            || self.lives[rich].house == self.lives[poor].house
            || self.greed(rich) < rule.greedy_from
    }

    /// The yearly interest a household takes on bread, per thousand.
    pub(super) fn usury(&self, lender: usize, home: usize, word: bool) -> u64 {
        let Some(rich) = self.head(lender).filter(|_| self.lending.temper && !word) else {
            return 0;
        };
        let rule = rules();
        let greed = self.greed(rich);
        if greed < rule.greedy_from {
            return 0;
        }
        let failures = self.lending.failures.get(&home).copied().unwrap_or(0);
        ((greed - rule.greedy_from) * rule.usury_per_point
            + u64::from(failures) * rule.risk_per_failure)
            .min(rule.usury_max)
    }

    /// A household failed to repay: the town remembers.
    pub(super) fn note_failure(&mut self, home: usize) {
        if self.lending.temper {
            let failures = self.lending.failures.entry(home).or_insert(0);
            *failures = (*failures + 1).min(rules().failures_max);
        }
    }

    /// A household repaid a loan in full: one of its failures is forgotten.
    pub(super) fn note_repaid(&mut self, home: usize) {
        if let Some(failures) = self.lending.failures.get_mut(&home) {
            *failures -= 1;
            if *failures == 0 {
                self.lending.failures.remove(&home);
            }
        }
    }

    /// The days of bread a creditor leaves a debtor when the debt comes due.
    pub(super) fn leaves_days(&self, lender: Lender, usual: u64) -> u64 {
        match lender {
            Lender::Home(home) if self.lending_manner(home) == Some(Manner::Greedy) => {
                rules().greedy_leaves_days.min(usual)
            }
            _ => usual,
        }
    }

    /// Whether a creditor gives the debtor more time: once, the kind to whom they do not loathe.
    pub(super) fn forbears(&mut self, loan: &mut Loan) -> bool {
        let Lender::Home(lender) = loan.lender else {
            return false;
        };
        if loan.forborne
            || self.lending_manner(lender) != Some(Manner::Fair)
            || !self.would_lend(lender, loan.borrower, false)
        {
            return false;
        }
        loan.forborne = true;
        loan.due = self.day + rules().grace_months * DAYS_PER_MONTH;
        self.lending.totals.forborne += 1;
        true
    }

    /// A lender lost a loan: they lend less gladly from now on.
    pub(super) fn harden(&mut self, creditor: usize) {
        if self.lending.temper {
            self.learn_greed(creditor, rules().hardened);
        }
    }

    /// A hungry household nobody can lend to, for it has no wage to pledge: the most generous
    /// of the rich gives it some days of bread. Returns whether somebody did.
    pub(super) fn give_bread(&mut self, home: usize, day_cost: u64) -> bool {
        if !self.lending.temper {
            return false;
        }
        let (rule, town) = (rules(), self.homes[home].town);
        let gift = day_cost * rule.gift_days;
        let generous = |&&rich: &&usize| {
            rich != home
                && !self.homes[rich].members.is_empty()
                && self.homes[rich].town == town
                && self.homes[rich].coins >= gift + self.bread_cost(rich) * super::rules().keep_days
                && self.would_lend(rich, home, false)
                && self
                    .head(rich)
                    .is_some_and(|id| self.greed(id) < rule.gives_below)
        };
        let Some(&rich) = self.lending.ranking[town].iter().find(generous) else {
            return false;
        };
        transfer(&mut self.homes, rich, home, gift);
        self.lending.totals.gifts += 1;
        self.lending.totals.given += gift;
        self.remember_lender(home, rich, 0);
        true
    }

    /// The debtor remembers how the bread was lent.
    pub(super) fn remember_lender(&mut self, home: usize, lender: usize, interest: u64) {
        if !self.lending.temper {
            return;
        }
        let (Some(poor), Some(rich)) = (self.head(home), self.head(lender)) else {
            return;
        };
        let rule = rules();
        let (change, lesson) = if interest > 0 {
            self.shift_standing(rich, [0, -rule.usury_standing]);
            (-rule.resentment, rule.taught_usury)
        } else {
            (rule.thanks, -rule.softened)
        };
        change_opinion(&mut self.lives[poor].opinions, rich, change);
        self.learn_greed(poor, lesson);
    }
}

#[cfg(test)]
mod tests;
