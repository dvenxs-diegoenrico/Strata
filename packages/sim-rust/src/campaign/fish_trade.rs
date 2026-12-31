//! Fish with an owner (`data/world/fish_trade.json`). The day's catch of a town was one number:
//! everybody ate from it in turn, for nothing, and what was left that evening was gone. Nobody
//! caught it and nobody sold it.
//!
//! With this layer the catch is the same number (same formula, same stock) and it belongs to who
//! landed it. The boats of a town are its residents of the fisher ladder who work that week and are
//! well. A boat's home eats its own fish first and sells the rest at the landing, cheaper than
//! bread, to whoever comes with the coin. What does not sell keeps one night and is given away at
//! the landing the next morning, to homes that cannot pay their bread; then it is lost.
//!
//! The second step opens with what a town knows: its traders keep stalls, buy the boats' fish
//! below its price before anybody eats and sell it on the plaza. A step can be lost.
//!
//! No dice and no coin made: coins only go from one home to another ([`ledger::transfer`]).
//! Switched on per game (`CampaignOptions::fish_trade`, bit 23 of the save's second flag word), so
//! earlier saves replay as they did. The road and the ship are a later part of
//! `docs/superpowers/specs/2026-12-29-living-day-design.md`.
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

pub use road::{FishRoadTotals, FishTrip};

mod day;
mod road;
#[cfg(test)]
mod road_tests;
#[cfg(test)]
mod tests;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Rules {
    #[serde(default)]
    note: String,
    fisher_track: String,
    trader_track: String,
    /// What every boat weighs in the share of the catch before its skill.
    skill_base: u64,
    /// Tenths of a ration in the lot a price is for and a stall buys by.
    lot: u32,
    /// Percent of the town's bread price that a ration of fish costs.
    price_percent: u64,
    /// Percent of that price a stall pays the boats.
    wholesale_percent: u64,
    stall_techniques: Vec<String>,
    stall_rank: u8,
    max_stalls: usize,
    cap_percent: u64,
    /// Lots a stall may buy over what it sold the day before.
    cap_floor: u64,
    opens: String,
    closes: String,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules =
            serde_json::from_str(include_str!("../../../../data/world/fish_trade.json"))
                .expect("Strata fish trade data");
        let known = discoveries::technique_ids();
        assert!(
            careers::track_by_id(&rules.fisher_track).is_some()
                && careers::track_by_id(&rules.trader_track).is_some()
                && rules.fisher_track != rules.trader_track,
            "fish trade ladders"
        );
        assert!(
            rules
                .stall_techniques
                .iter()
                .all(|id| known.contains(&id.as_str())),
            "fish trade techniques"
        );
        assert!(
            rules.lot > 0
                && rules.skill_base > 0
                && (1..=100).contains(&rules.price_percent)
                && (1..=100).contains(&rules.wholesale_percent)
                && (1..=RANKS as u8).contains(&rules.stall_rank)
                && rules.max_stalls > 0
                && rules.cap_percent > 0
                && rules.opens.contains("{town}")
                && rules.closes.contains("{town}"),
            "fish trade data out of range"
        );
        let _ = &rules.note;
        rules
    })
}

/// How a town sells its fish: each step keeps what the one before it does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum FishStep {
    /// Each boat sells its own at the landing.
    #[default]
    Shore,
    /// The traders' stalls buy at the landing and sell on the plaza.
    Stalls,
    /// Its stallholders also fetch fish by road from a town where it is cheaper (`fish_road`).
    Road,
}

/// A town's fish in one day, in tenths of a ration. Every day
/// `caught + yesterday's kept + arrived == own + bought + given + kept + spoiled + sent`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FishDay {
    /// The day's catch.
    pub caught: u32,
    /// Eaten by the homes of the boats that landed it, and by the stallholders' from their stalls.
    pub own: u32,
    /// Eaten by homes that paid for it, at the landing or at a stall.
    pub bought: u32,
    /// Eaten for nothing: yesterday's fish given away, or the shared catch of a town with no boats.
    pub given: u32,
    /// Of `given`, the shared catch of a town with no boats today.
    pub shared: u32,
    /// Unsold tonight: given away at the landing tomorrow.
    pub kept: u32,
    /// Lost: what nobody took of what was given away, and of what came by road.
    pub spoiled: u32,
    /// Brought last night by road from another town, to be sold today (`fish_road`).
    pub arrived: u32,
    /// Bought at this landing today by stallholders of other towns, who carry it away.
    pub sent: u32,
    /// Coins that changed hands for fish, at the landing and at the stalls.
    pub coins: u64,
}

/// The island's fish since the game began, in tenths of a ration, and the coins it moved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FishTotals {
    pub caught: u64,
    pub own: u64,
    pub bought: u64,
    pub given: u64,
    pub spoiled: u64,
    /// Of `given`, the shared catch of towns with no boats that day.
    pub shared: u64,
    /// Of `bought`, what homes bought at a stall.
    pub at_stalls: u64,
    /// What the stalls bought from the boats.
    pub wholesale: u64,
    /// Coins paid to the homes of the boats, by homes and by stalls.
    pub to_boats: u64,
    /// Coins paid to the homes of the stallholders.
    pub to_stalls: u64,
    /// Times a town took up the stalls, and times one went back to the shore.
    pub opened: u32,
    pub closed: u32,
}

/// Who took the fish of a sale.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Buyer {
    /// A household, to eat it.
    Home(usize),
    /// The stall of this keeper, to sell it on.
    Stall(usize),
    /// This stallholder of another town, who carries it home to sell tomorrow (`fish_road`).
    Visitor(usize),
}

/// Where a sale was made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FishPlace {
    Landing,
    /// The stall of this keeper.
    Stall(usize),
}

/// Everything one seller sold one buyer in one place in a day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FishDeal {
    /// A person: the boat (the first of its home, when a home has several) or the stallholder.
    pub seller: usize,
    /// The home that was paid, as it stood that morning: homes can move before the day is over.
    pub seller_home: usize,
    pub buyer: Buyer,
    pub tenths: u32,
    pub coins: u64,
    pub place: FishPlace,
}

/// What a boat's home has on its table today.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Table {
    home: usize,
    /// The first boat of the home: who sells for it.
    seller: usize,
    /// For its own members.
    own: u32,
    /// For sale at the landing.
    offer: u32,
}

/// A trader's stall today.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Stall {
    keeper: usize,
    home: usize,
    stock: u32,
    sold: u32,
    /// Of `stock`, what came by road last night: sold first, and lost if it is not sold today.
    old: u32,
}

#[derive(Debug, Clone, Default)]
pub(super) struct FishTrade {
    pub(super) on: bool,
    step: [FishStep; MAX_TOWNS],
    /// Yesterday's unsold fish, given away today.
    free: [u32; MAX_TOWNS],
    /// What each stall sold yesterday, by keeper, in tenths.
    sold: BTreeMap<usize, u32>,
    /// The news by which each town held the stall techniques, the last morning it held them all:
    /// what its stalls opened on, and what a loss undoes.
    grounds: [Vec<usize>; MAX_TOWNS],
    /// Today's price of a ration of fish.
    price: [u64; MAX_TOWNS],
    book: [FishDay; MAX_TOWNS],
    totals: FishTotals,
    /// Today's tables, by home, and stalls, by keeper.
    tables: [Vec<Table>; MAX_TOWNS],
    stalls: [Vec<Stall>; MAX_TOWNS],
    /// The smallest meal the landing could not serve today: nothing as large is looked for again.
    short: [u32; MAX_TOWNS],
    /// The home that is eating now and what it has bought so far today of each seller and
    /// place, in tenths and coins: fish is paid by the tenth, rounded up over the day's lot.
    tab_of: Option<usize>,
    tab: Vec<(usize, FishPlace, u32, u64)>,
    /// For the onlooker, never read by a rule: today's sales and what each boat landed.
    deals: [Vec<FishDeal>; MAX_TOWNS],
    landings: [Vec<(usize, u32)>; MAX_TOWNS],
    /// The road between towns (`fish_road`).
    pub(super) road: road::Road,
}

/// What `tenths` cost at `price` a lot, rounded up: nothing is ever sold for nothing.
fn cost(tenths: u32, price: u64) -> u64 {
    (u64::from(tenths) * price).div_ceil(u64::from(rules().lot))
}

impl Campaign {
    pub fn fish_trade_enabled(&self) -> bool {
        self.fish.on
    }

    /// How `town` sells its fish. Always the shore with the layer off.
    pub fn fish_step(&self, town: usize) -> FishStep {
        self.fish.step.get(town).copied().unwrap_or_default()
    }

    /// The price of a ration of fish in `town`: the one today's sales were made at.
    pub fn fish_price(&self, town: usize) -> u64 {
        match self.fish.price.get(town) {
            Some(&price) if price > 0 => price,
            _ => self.fish_price_now(town),
        }
    }

    fn fish_price_now(&self, town: usize) -> u64 {
        let bread = self.markets.get(town).map_or(0, |market| market.price);
        (u64::from(bread) * rules().price_percent / 100).max(1)
    }

    /// What a stall pays a boat for a lot.
    fn wholesale_price(price: u64) -> u64 {
        (price * rules().wholesale_percent / 100).max(1)
    }

    /// The book of `town`'s fish today.
    pub fn fish_day(&self, town: usize) -> FishDay {
        self.fish.book.get(town).copied().unwrap_or_default()
    }

    pub fn fish_totals(&self) -> FishTotals {
        self.fish.totals
    }

    /// All the layer holds from one day to the next, as numbers, for the digest of a save: each
    /// town's step and the fish kept for tomorrow, what each stall sold, and the totals.
    /// Nothing without the layer.
    pub(crate) fn fish_told(&self) -> Vec<u32> {
        if !self.fish.on {
            return Vec::new();
        }
        let fish = &self.fish;
        let mut out = Vec::new();
        for town in 0..self.town_count {
            out.extend([fish.step[town] as u32, fish.free[town]]);
        }
        for (&keeper, &sold) in &fish.sold {
            out.extend([keeper as u32, sold]);
        }
        let FishTotals {
            caught,
            own,
            bought,
            given,
            spoiled,
            shared,
            at_stalls,
            wholesale,
            to_boats,
            to_stalls,
            opened,
            closed,
        } = fish.totals;
        for total in [
            caught, own, bought, given, spoiled, shared, at_stalls, wholesale, to_boats, to_stalls,
        ] {
            out.extend([total as u32, (total >> 32) as u32]);
        }
        out.extend([opened, closed]);
        self.road_told(&mut out);
        out
    }

    /// Today's sales of fish in `town`, one per seller, buyer and place. No rule reads them.
    pub fn fish_deals(&self, town: usize) -> &[FishDeal] {
        self.fish.deals.get(town).map_or(&[], Vec::as_slice)
    }

    /// What each boat of `town` landed today: (person, tenths of a ration). No rule reads them.
    pub fn fish_landings(&self, town: usize) -> &[(usize, u32)] {
        self.fish.landings.get(town).map_or(&[], Vec::as_slice)
    }
}
