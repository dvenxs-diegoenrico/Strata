//! Grain quotes follow Strata's sticky price formula. Demo trades are aggregated by town.

use crate::calendar::DAYS_PER_MONTH;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PriceRules {
    pub min: u32,
    pub max: u32,
    pub step_percent: u32,
    pub low_stock_days: u32,
    pub high_stock_days: u32,
}

pub fn next_price(price: u32, stock: u64, demand: u32, previous: u64, rules: PriceRules) -> u32 {
    if demand == 0 {
        return price;
    }
    let step = (u64::from(price) * u64::from(rules.step_percent) / 100).max(1);
    if stock < u64::from(rules.low_stock_days) * u64::from(demand) {
        if stock > previous {
            return price.max(rules.min);
        }
        return (u64::from(price) + step).min(u64::from(rules.max)) as u32;
    }
    if stock >= u64::from(rules.high_stock_days) * u64::from(demand) {
        return u64::from(price)
            .saturating_sub(step)
            .max(u64::from(rules.min)) as u32;
    }
    price.max(rules.min)
}

/// One weekly step of a price that follows what is left in store: it moves by at most
/// `step_percent` towards `min * reference_days / days in store`, so half the reference store
/// doubles the price and a full one brings it to the floor. How dear grain gets depends on how
/// scarce it is, not on how long it has been scarce.
pub fn step_to_cover(
    price: u32,
    stock: u64,
    demand: u32,
    reference_days: u32,
    rules: PriceRules,
) -> u32 {
    if demand == 0 {
        return price;
    }
    let target = (u64::from(rules.min) * u64::from(reference_days) * u64::from(demand)
        / stock.max(1))
    .clamp(u64::from(rules.min), u64::from(rules.max));
    let now = u64::from(price);
    let step = (now * u64::from(rules.step_percent) / 100).max(1);
    let next = if target > now {
        (now + step).min(target)
    } else {
        now.saturating_sub(step).max(target)
    };
    next as u32
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Market {
    balances: [u64; 2],
    previous_supply: u32,
    price: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Trade {
    pub opening_stock: u32,
    pub produced: u32,
    pub demand: u32,
    pub sold: u32,
    pub received: u32,
    pub sent: u32,
    pub distributed: u32,
    pub price: u32,
    pub next_price: u32,
    pub scarcity_floor_days: u32,
    pub wages: u64,
    pub paid: u64,
    pub price_held_by_recovery: bool,
}

impl Market {
    pub fn new(residents: u32) -> Self {
        Self {
            balances: [u64::from(residents) * 2_000, u64::from(residents) * 300],
            previous_supply: residents * 4,
            price: 20,
        }
    }

    pub fn price(&self) -> u32 {
        self.price
    }

    pub fn household_coins(&self) -> u64 {
        self.balances[0]
    }

    pub fn total_coins(&self) -> u64 {
        self.balances.iter().sum()
    }

    pub(crate) fn sync(&mut self, household: u64, firm: u64, price: u32) {
        self.balances = [household, firm];
        self.price = price;
    }

    pub fn settle(
        &mut self,
        stock: u32,
        produced: u32,
        demand: u32,
        workers: u32,
        month: u32,
    ) -> Trade {
        let price = self.price;
        let supply = stock + produced;
        let wages = (u64::from(workers) * 44).min(self.balances[1] / 2);
        self.post(1, wages);
        let affordable = self.balances[0] / u64::from(price);
        let sold = u64::from(supply.min(demand)).min(affordable) as u32;
        let paid = u64::from(sold) * u64::from(price);
        self.post(0, paid);

        // Original harvest window: months 6..8 (zero-indexed). Monthly demo
        // stock is rations per month; multiplying stock by 28 keeps the
        // comparison with daily reserve thresholds exact without fractions.
        let season = (month - 1) % 12;
        let wait = match season {
            0..=5 => 6 - season,
            6..=8 => 0,
            _ => 18 - season,
        } * DAYS_PER_MONTH;
        let rules = PriceRules {
            min: 20,
            max: 400_000,
            step_percent: 8,
            low_stock_days: wait + 30,
            high_stock_days: wait + 90,
        };
        let opening = u64::from(supply) * u64::from(DAYS_PER_MONTH);
        self.price = next_price(
            price,
            opening,
            demand,
            u64::from(self.previous_supply) * u64::from(DAYS_PER_MONTH),
            rules,
        );
        let price_held_by_recovery = demand > 0
            && opening < u64::from(rules.low_stock_days) * u64::from(demand)
            && supply > self.previous_supply;
        self.previous_supply = supply;
        Trade {
            opening_stock: stock,
            produced,
            demand,
            sold,
            received: 0,
            sent: 0,
            distributed: 0,
            price,
            next_price: self.price,
            scarcity_floor_days: rules.low_stock_days,
            wages,
            paid,
            price_held_by_recovery,
        }
    }

    fn post(&mut self, from: usize, amount: u64) {
        self.balances[from] -= amount;
        self.balances[1 - from] += amount;
    }
}
