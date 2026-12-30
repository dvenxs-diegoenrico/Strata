//! Provision (*abasto*, `data/world/provision.json`): what a town does when its own grain runs
//! low. Measured on eight islands over 200 years, 97 of every 100 who starved in a town without
//! grain did so while another town at peace held bread for three months: granaries were full, the
//! town's coin sat in its households, and neither the treasury nor the town's business had
//! enough to buy. So the answer is political, and it follows who governs:
//!
//! - **Owners** buy late, with the town's business and the treasury; nobody is levied. They sell
//!   what they do not need, dear, and trust only friends.
//! - **The people** look further ahead and make the rich pay a levy for bread; they keep a deep
//!   granary of their own before they sell.
//! - **The devout** pass the plate among the devout rich, sell on trust to almost anyone and feed
//!   a starving town for nothing.
//!
//! What is given goes to the pósito, open to the penniless. What is bought is sold at the market:
//! giving it away left the town's business without the coin it pays wages with, and more people
//! died for want of money. For the same reason nobody but the owners touches the treasury, which
//! pays the daily bread of the penniless.
//!
//! The ruler's own patience and greed move it, and so do the seller's tariff law, pacts and war.
//! Each deal is traffic between the two towns, so it builds the ties that make the next one
//! easier; a refusal to the hungry and a debt nobody pays undo them. What a town cannot pay it
//! may owe (`TownDebt`), and pays from what it takes in.
//!
//! No dice and no coin made. Switched on per game (`CampaignOptions::provision`, needs the state
//! and the polity; bit 11 of the save's second flag word), so earlier saves replay as they did.
use super::intervention::GRAIN_PER_DAY;
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

mod deals;
#[cfg(test)]
mod tests;

/// Grain is priced by the ten units, as merchants pay it (`trade.json`, `unitsPerPrice`).
const UNITS_PER_PRICE: u64 = 10;
/// The place of faith in `Life::values`, and of patience in `Life::traits` (`rules.rs`).
const FAITH: usize = 3;
const PATIENT: usize = 6;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Rules {
    #[serde(default)]
    note: String,
    every_days: u32,
    hungry_days: u32,
    top_percent: usize,
    faith_from: u8,
    patience_days: i64,
    greed_permille: u64,
    debt_months: u32,
    repay_permille: u64,
    gratitude: i32,
    refused: i32,
    unpaid: i32,
    groups: Vec<Group>,
}

/// How the towns ruled by one group provide (`council::GROUPS`, in the same order).
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Group {
    id: String,
    /// Days of grain below which the town buys, up to how many, and how many it keeps before
    /// it sells.
    act_below: u32,
    fill_to: u32,
    keep_days: u32,
    /// What it pays with, per thousand of each.
    treasury_permille: u64,
    firm_permille: u64,
    levy_permille: u64,
    gift_permille: u64,
    sell_permille: u64,
    /// The relation from which it sells on trust, and how many days of the buyer's bread.
    trust_from: i32,
    trust_days: u32,
    /// Days of bread it gives a starving town for nothing.
    charity_days: u32,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules =
            serde_json::from_str(include_str!("../../../../data/world/provision.json"))
                .expect("Strata provision data");
        let ids: Vec<&str> = rules.groups.iter().map(|group| group.id.as_str()).collect();
        assert_eq!(
            ids,
            ["owners", "people", "faithful"],
            "one policy per group"
        );
        assert!(
            rules.every_days > 0
                && rules.debt_months > 0
                && (1..=100).contains(&rules.top_percent)
                && rules.repay_permille <= 1_000
                && rules.groups.iter().all(|group| {
                    group.fill_to >= group.act_below
                        && group.sell_permille > 0
                        && [
                            group.treasury_permille,
                            group.firm_permille,
                            group.levy_permille,
                            group.gift_permille,
                        ]
                        .iter()
                        .all(|&share| share <= 1_000)
                }),
            "provision data out of range"
        );
        let _ = &rules.note;
        rules
    })
}

/// What a town owes another for grain bought on trust.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TownDebt {
    pub debtor: usize,
    pub creditor: usize,
    pub owed: u64,
    /// The day it is given up as lost.
    pub due: u32,
}

/// Totals over the game: grain in units, the rest in coins.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ProvisionTotals {
    pub deals: u32,
    pub bought: u64,
    pub given: u64,
    /// What it was paid with.
    pub from_treasury: u64,
    pub from_firm: u64,
    pub levied: u64,
    pub alms: u64,
    pub on_trust: u64,
    pub repaid: u64,
    pub unpaid: u64,
    /// Times a starving town was refused by one with grain and no war between them.
    pub refusals: u32,
}

/// A town's way of providing, for whoever looks at it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Policy {
    /// Index in `council::GROUPS`.
    pub group: usize,
    /// Days of grain below which it buys, up to how many, and how many it keeps before selling.
    pub act_below: u32,
    pub fill_to: u32,
    pub keep_days: u32,
    /// Whether the rich are levied for bread, and whether it feeds a starving town for nothing.
    pub levies: bool,
    pub charity: bool,
}

#[derive(Clone, Debug, Default)]
pub(super) struct Provision {
    pub on: bool,
    pub debts: Vec<TownDebt>,
    pub totals: ProvisionTotals,
    /// Tests hold each town at one group.
    #[cfg(test)]
    pub pinned: Option<[usize; MAX_TOWNS]>,
}

impl Campaign {
    pub fn provision_enabled(&self) -> bool {
        self.provision.on
    }

    pub(super) fn provision_turn_on(&mut self) {
        self.provision.on = self.state && self.polity;
    }

    pub fn town_debts(&self) -> &[TownDebt] {
        &self.provision.debts
    }

    pub fn provision_totals(&self) -> ProvisionTotals {
        self.provision.totals
    }

    /// The group whose policy a town follows: its ruler's, or the people's with nobody ruling.
    pub(super) fn ruling_group(&self, world: &World, town: usize) -> usize {
        #[cfg(test)]
        if let Some(pinned) = self.provision.pinned {
            return pinned[town];
        }
        let Some(seat) = self.seat(town) else {
            return 1;
        };
        let groups = self.grouping(world, town);
        (0..3)
            .find(|&group| groups[group].binary_search(&seat.ruler).is_ok())
            .unwrap_or(1)
    }

    /// How a town provides; `None` without the layer.
    pub fn grain_policy(&self, world: &World, town: usize) -> Option<Policy> {
        if !self.provision.on || town >= self.town_count {
            return None;
        }
        let group = self.ruling_group(world, town);
        let policy = &rules().groups[group];
        // A patient ruler buys earlier, one who lives for today later.
        let ahead = self.seat(town).map_or(0, |seat| {
            let patience = i64::from(self.lives[seat.ruler].traits[PATIENT].min(100));
            (patience - 50) * rules().patience_days / 50
        });
        let act_below = (i64::from(policy.act_below) + ahead).max(1) as u32;
        Some(Policy {
            group,
            act_below,
            fill_to: policy.fill_to.max(act_below),
            keep_days: policy.keep_days,
            levies: policy.levy_permille > 0,
            charity: policy.charity_days > 0,
        })
    }

    /// Days of grain a town has for its people, counting what sails towards it.
    fn days_of_grain(&self, world: &World, town: usize, coming: u32) -> u32 {
        let daily = (world.towns[town].population * GRAIN_PER_DAY).max(1);
        (self.markets[town].grain + coming) / daily
    }

    /// Coins a household needs to be among the town's rich.
    pub(super) fn rich_home_line(&self, town: usize) -> u64 {
        let mut means: Vec<u64> = self
            .active_homes
            .iter()
            .filter(|&&home| self.homes[home].town == town)
            .map(|&home| self.means(home))
            .collect();
        means.sort_unstable();
        let place = means.len() * (100 - rules().top_percent) / 100;
        means.get(place).copied().unwrap_or(u64::MAX)
    }
}
