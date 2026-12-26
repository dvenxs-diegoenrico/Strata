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
    /// Chance per town and year, in thousandths, that a blight begins.
    pub blight_permille: u32,
    /// How long a blight lasts, in days (never more than two years).
    pub blight_days: u32,
    /// Share of the harvest a blight destroys while it lasts.
    pub blight_cut_percent: u32,
}

pub(super) fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules =
            serde_json::from_str(include_str!("../../../../data/world/economy.json"))
                .expect("Strata economy data");
        assert!((100..=2_000).contains(&rules.harvest_permille));
        assert!(rules.blight_permille <= 1_000 && rules.blight_cut_percent <= 95);
        assert!((1..=2 * DAYS_PER_YEAR).contains(&rules.blight_days));
        assert!((30..=365).contains(&rules.granary_days));
        assert!(rules.floor_permille <= 200 && rules.gentle_cap_percent >= 200);
        rules
    })
}

/// What one town did in one closed month.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EconomyMonth {
    pub month: u32,
    pub produced: [u64; MAX_TOWNS],
    pub demand: [u64; MAX_TOWNS],
    pub price: [u32; MAX_TOWNS],
    pub stock: [u64; MAX_TOWNS],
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
        // Coin still in the mint's vault buys nothing; without minting the vault is empty.
        let per_resident = self.circulating_coins() / u64::from(residents.max(1));
        let floor = (per_resident * rule.floor_permille / 1_000).clamp(20, 100_000) as u32;
        (floor, floor * rule.gentle_cap_percent / 100)
    }

    /// Day a blight begins in `town` during `year`, if one does. A pure function of the seed, the
    /// town and the year, so nothing about it is saved and a replay finds the same blights.
    fn blight_start(seed: u32, town: usize, year: u32) -> Option<u32> {
        let rule = rules();
        let [roll, offset] = crate::hash::Hasher::default()
            .u32(seed)
            .str("economy.blight")
            .u32(town as u32)
            .u32(year)
            .digest_parts();
        (roll % 1_000 < rule.blight_permille).then(|| year * DAYS_PER_YEAR + offset % DAYS_PER_YEAR)
    }

    /// Percent of the harvest a blight destroys in `town` today, 0 with the layer off.
    pub(super) fn blight_cut(&self, seed: u32, town: usize) -> u32 {
        if !self.economy_on {
            return 0;
        }
        let rule = rules();
        let year = self.day / DAYS_PER_YEAR;
        let active = (year.saturating_sub(2)..=year).any(|y| {
            Self::blight_start(seed, town, y)
                .is_some_and(|start| self.day >= start && self.day < start + rule.blight_days)
        });
        if active {
            rule.blight_cut_percent
        } else {
            0
        }
    }

    /// Writes the chronicle line the day a blight starts.
    pub(super) fn daily_blight(&mut self, world: &mut World) {
        if !self.economy_on {
            return;
        }
        let year = self.day / DAYS_PER_YEAR;
        for town in 0..self.town_count {
            if Self::blight_start(world.seed(), town, year) == Some(self.day) {
                self.event_add(
                    EventKind::Blight,
                    Some(town),
                    &[],
                    None,
                    format!(
                        "Mala cosecha prolongada en {}: la plaga arruina parte de los campos.",
                        TOWN_NAMES[town]
                    ),
                );
            }
        }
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
        let town = |f: &dyn Fn(&TownEconomy) -> u64| -> [u64; MAX_TOWNS] {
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
