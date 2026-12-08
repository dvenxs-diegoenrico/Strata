//! The economy layer (M1) and its read-only series. The series is one row per closed month with
//! each town's harvest, ration demand, price and store, plus the cause of every hunger death (no
//! grain in the town, or grain the household could not pay for); it never changes a rule. The
//! layer, switched on per game and recorded in the save header (replay version 25), retunes the
//! rules measured in docs/MEDICION_BASE.md: the grain economy was flat, with stores near a year
//! of consumption, prices on the floor and hunger that came almost only from poverty.
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Rules {
    /// Share of the old harvest that is sown and gathered, in thousandths.
    pub harvest_permille: u64,
    /// Days of the town's current consumption its granaries hold at most.
    pub granary_days: u32,
    /// Price floor as thousandths of the money in the island per resident.
    pub floor_permille: u64,
    /// Price ceiling in `Gentle`, as a percentage of the floor.
    pub gentle_cap_percent: u32,
}

pub(super) fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules =
            serde_json::from_str(include_str!("../../../../data/world/economy.json"))
                .expect("Strata economy data");
        assert!((100..=2_000).contains(&rules.harvest_permille));
        assert!((30..=365).contains(&rules.granary_days));
        assert!(rules.floor_permille <= 200 && rules.gentle_cap_percent >= 200);
        rules
    })
}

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
    pub fn economy_enabled(&self) -> bool {
        self.economy_on
    }

    /// Grain a town's granaries can hold. Before the layer it was a ceiling sized for a full
    /// town (350 days of its people capacity); with it, a number of days of what the town
    /// consumes today, so a shrunken town cannot sit on years of grain.
    pub(super) fn granary_cap(&self, town: &crate::demo_world::Town) -> u32 {
        let full = town.capacity * 2_800;
        if self.economy_on {
            full.min(town.population.max(1) * intervention::GRAIN_PER_DAY * rules().granary_days)
        } else {
            full
        }
    }

    /// The cheapest a ration may sell for, and the dearest in `Gentle`. Before the layer: 20
    /// and 68. With it the floor follows the money in the island per resident. Coins are
    /// conserved, so unlike a wage-indexed floor it cannot chase its own tail.
    pub(super) fn price_band(&self, residents: u32) -> (u32, u32) {
        if !self.economy_on {
            return (20, 68);
        }
        let rule = rules();
        let per_resident = self.total_coins() / u64::from(residents.max(1));
        let floor = (per_resident * rule.floor_permille / 1_000).clamp(20, 100_000) as u32;
        (floor, floor * rule.gentle_cap_percent / 100)
    }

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
