use crate::market::Trade;
use crate::{
    calendar::DAYS_PER_MONTH,
    market::{next_price, step_to_cover, PriceRules},
};

use super::{Difficulty, TOWN_COUNT};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Household {
    pub town: usize,
    pub coins: u64,
    pub members: Vec<usize>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FoodReport {
    pub demand: u32,
    pub distributed: u32,
    pub missing_grain: u32,
    pub unaffordable: u32,
    pub harvest: u32,
    pub fish_caught: u32,
    pub fish_served: u32,
    pub drought_loss: u32,
    pub irrigation_gain: u32,
    pub severe_hunger: u32,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TownDeaths {
    pub total: u32,
    pub hunger: u32,
    pub last_day: Option<u32>,
}

impl FoodReport {
    pub fn covered(self) -> u32 {
        self.demand - self.missing_grain - self.unaffordable
    }

    pub fn shortage_percent(self) -> u32 {
        100 * (self.demand - self.covered()) / self.demand.max(1)
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Totals {
    /// Grain the fields gave before the granary turned any away, and the field labour that grew it
    /// (a full worker's day counts 1,000).
    pub grown: u64,
    pub field_labour: u64,
    pub opening: u32,
    pub produced: u32,
    pub demand: u32,
    pub sold: u32,
    pub received: u32,
    pub sent: u32,
    pub distributed: u32,
    pub fish_served: u32,
    pub wages: u64,
    pub paid: u64,
    pub price: u32,
    pub scarcity_floor_days: u32,
    pub price_held: bool,
}

impl Totals {
    pub fn trade(self, price: u32) -> Trade {
        Trade {
            opening_stock: self.opening,
            produced: self.produced,
            demand: self.demand,
            sold: self.sold,
            received: self.received,
            sent: self.sent,
            distributed: self.distributed,
            price: self.price,
            next_price: price,
            scarcity_floor_days: self.scarcity_floor_days,
            wages: self.wages,
            paid: self.paid,
            price_held_by_recovery: self.price_held,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct TownEconomy {
    pub firm: u64,
    pub grain: u32,
    pub price: u32,
    pub previous_stock: u32,
    pub month: Totals,
    pub daily: FoodReport,
}

impl TownEconomy {
    pub fn new(population: u32) -> Self {
        let mut market = Self {
            firm: u64::from(population) * 300,
            grain: population * 85,
            price: 20,
            previous_stock: population * 85,
            month: Totals::default(),
            daily: FoodReport::default(),
        };
        market.start_month();
        market
    }

    pub fn start_month(&mut self) {
        self.month = Totals {
            opening: self.grain,
            price: self.price,
            ..Default::default()
        };
    }

    /// Weekly grain quote. With `reference_days` (`economy.rs`, price signal) the price follows
    /// the days of grain left; without it the store must last until the next summer, as if
    /// nothing were gathered the rest of the year, and the price climbs while it would not.
    pub fn quote(
        &mut self,
        pop: u32,
        month: u32,
        difficulty: Difficulty,
        band: (u32, u32),
        reference_days: Option<u32>,
    ) {
        let season = month % 12;
        let wait = match season {
            0..=5 => 6 - season,
            6..=8 => 0,
            _ => 18 - season,
        } * DAYS_PER_MONTH;
        let rules = PriceRules {
            min: band.0,
            max: if difficulty == Difficulty::Gentle {
                band.1
            } else {
                400_000
            },
            step_percent: 8,
            low_stock_days: wait + 30,
            high_stock_days: wait + 90,
        };
        let ration_demand = (pop * 8).saturating_sub(self.daily.fish_served);
        if let Some(days) = reference_days {
            self.month.scarcity_floor_days = days;
            self.month.price_held = false;
            self.price = step_to_cover(self.price, self.grain.into(), ration_demand, days, rules);
            self.previous_stock = self.grain;
            return;
        }
        self.month.scarcity_floor_days = rules.low_stock_days;
        self.month.price_held = ration_demand > 0
            && u64::from(self.grain) < u64::from(ration_demand) * u64::from(rules.low_stock_days)
            && self.grain > self.previous_stock;
        self.price = next_price(
            self.price,
            self.grain.into(),
            ration_demand,
            self.previous_stock.into(),
            rules,
        );
        self.previous_stock = self.grain;
    }
}

pub(super) fn pay_wages(
    id: usize,
    town: usize,
    wages: u64,
    homes: &mut [Household],
    markets: &mut [TownEconomy; TOWN_COUNT],
) {
    homes[id].coins += wages;
    markets[town].firm -= wages;
    markets[town].month.wages += wages;
}

pub(super) fn transfer(homes: &mut [Household], from: usize, to: usize, coins: u64) {
    if from != to {
        homes[from].coins -= coins;
        homes[to].coins += coins;
    }
}
