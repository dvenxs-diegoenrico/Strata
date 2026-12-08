//! Read-only economic series (M1, commit 1): one row per closed month with each town's harvest,
//! ration demand, price and store, and the cause of every hunger death (no grain in the town, or
//! grain the household could not pay for). Nothing here changes a rule or enters a replay.
use super::*;

/// What one town did in one closed month.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EconomyMonth {
    pub month: u32,
    pub produced: [u64; TOWN_COUNT],
    pub demand: [u64; TOWN_COUNT],
    pub price: [u32; TOWN_COUNT],
    pub stock: [u64; TOWN_COUNT],
}

impl EconomyMonth {
    /// Days the store would last at this month's consumption.
    pub fn reserve_days(&self, town: usize) -> u64 {
        self.stock[town] * u64::from(DAYS_PER_MONTH) / self.demand[town].max(1)
    }
}

/// Hunger deaths by what the person lacked during the fatal spell.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HungerDeaths {
    pub no_grain: u32,
    pub unaffordable: u32,
}

impl Campaign {
    /// One row per closed month, oldest first.
    pub fn economy_series(&self) -> &[EconomyMonth] {
        &self.economy
    }

    pub fn hunger_deaths(&self) -> HungerDeaths {
        self.hunger_split
    }

    /// Called as a month closes, before the markets reset their monthly totals.
    pub(super) fn record_economy(&mut self) {
        let town = |f: &dyn Fn(&TownEconomy) -> u64| -> [u64; TOWN_COUNT] {
            std::array::from_fn(|i| f(&self.markets[i]))
        };
        let row = EconomyMonth {
            month: self.day / DAYS_PER_MONTH,
            produced: town(&|m| u64::from(m.month.produced)),
            demand: town(&|m| u64::from(m.month.demand)),
            price: std::array::from_fn(|i| self.markets[i].price),
            stock: town(&|m| u64::from(m.grain)),
        };
        self.economy.push(row);
    }
}
