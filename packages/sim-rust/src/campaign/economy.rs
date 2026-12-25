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
    price_signal: PriceSignal,
}

/// What the price-signal rules change in the weekly quote.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PriceSignal {
    /// Days of consumption in store at which grain sells at the floor; with half of them it costs
    /// twice as much.
    reference_days: u32,
    /// Price ceiling in `Gentle`, as a percentage of the floor: a guard for near-empty towns, not
    /// a price a normal dearth reaches.
    gentle_cap_percent: u32,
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
        let signal = &rules.price_signal;
        // A full granary must count as plenty, or the price could never fall to the floor.
        assert!((1..rules.granary_days).contains(&signal.reference_days));
        assert!((200..=20_000).contains(&signal.gentle_cap_percent));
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
    /// What the year's weather yields, in percent (a drought is under `DRY_CLIMATE`).
    pub weather: [u32; MAX_TOWNS],
    /// Grain the fields gave, before the granary turned any away.
    pub grown: [u64; MAX_TOWNS],
    /// Field labour in thousandths of a full worker's day.
    pub field_labour: [u64; MAX_TOWNS],
    /// Arable hectares and soil (0 to 1000) of each town; zeros without the `arable` layer.
    pub hectares: [u32; MAX_TOWNS],
    pub soil: [u32; MAX_TOWNS],
}

/// How the grain price answers scarcity over a game, counted in town-years and town-months. Yearly
/// means are compared, so the season of the year plays no part.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize)]
pub struct PriceResponse {
    /// Drought years, and those whose mean price was above the year before.
    pub drought_years: u32,
    pub drought_rises: u32,
    /// Years that gathered a tenth more than was eaten after a year of dear grain, and those whose
    /// mean price was below the year before.
    pub good_years: u32,
    pub good_falls: u32,
    /// Months with under `SCARCE_DAYS` of grain in store and the sum of their prices; the same with
    /// `PLENTY_DAYS` or more.
    pub scarce_months: u32,
    pub scarce_price: u64,
    pub plenty_months: u32,
    pub plenty_price: u64,
}

const SCARCE_DAYS: u64 = 60;
const PLENTY_DAYS: u64 = 180;

impl EconomyMonth {
    /// Days the store would last at this month's consumption.
    pub fn reserve_days(&self, town: usize) -> u64 {
        self.stock[town] * u64::from(DAYS_PER_MONTH) / self.demand[town].max(1)
    }

    /// Full field workers of the month, on average.
    pub fn field_workers(&self, town: usize) -> u64 {
        self.field_labour[town] / 1_000 / u64::from(DAYS_PER_MONTH)
    }

    /// The real wage: grain grown per full field worker and day, in hundredths of a ration (a
    /// grown person eats 80 a day). It counts what the land gives, not the coins the firm pays.
    pub fn real_wage(&self, town: usize) -> u64 {
        real_wage(self.grown[town], self.field_labour[town])
    }
}

/// Hundredths of a ration per worker and day, from tenths grown and thousandths of a worker's day.
pub fn real_wage(grown: u64, field_labour: u64) -> u64 {
    grown * 10_000 / field_labour.max(1)
}

/// Hunger deaths by what the person lacked during the fatal spell.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HungerDeaths {
    pub no_grain: u32,
    pub unaffordable: u32,
}

impl Campaign {
    pub fn price_signal_enabled(&self) -> bool {
        self.price_signal_on
    }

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
        let cap = if self.price_signal_on {
            rule.price_signal.gentle_cap_percent
        } else {
            rule.gentle_cap_percent
        };
        (floor, floor * cap / 100)
    }

    /// Days in store at which grain sells at the floor, with the price signal. `None` keeps the
    /// old quote, which asked for grain to last until the next summer although fields yield all
    /// year. In autumn it asked for more days than a full granary holds, so bread went up every
    /// year whatever the harvest.
    pub(super) fn price_reference_days(&self) -> Option<u32> {
        self.price_signal_on
            .then_some(rules().price_signal.reference_days)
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

    /// Read-only: whether prices rise in droughts and in empty granaries, and fall after plenty.
    pub fn price_response(&self) -> PriceResponse {
        let mut out = PriceResponse::default();
        // Slots no town uses yet keep their opening price: only towns that eat count.
        let lived = |r: &EconomyMonth, town: usize| r.demand[town] > 0;
        let floor = self
            .economy
            .iter()
            .flat_map(|r| {
                (0..self.town_count)
                    .filter(|&t| lived(r, t))
                    .map(|t| r.price[t])
            })
            .min()
            .unwrap_or(0);
        let years: Vec<&[EconomyMonth]> = self.economy.chunks_exact(12).collect();
        for town in 0..self.town_count {
            for row in self.economy.iter().filter(|r| lived(r, town)) {
                let (days, price) = (row.reserve_days(town), u64::from(row.price[town]));
                if days < SCARCE_DAYS {
                    out.scarce_months += 1;
                    out.scarce_price += price;
                } else if days >= PLENTY_DAYS {
                    out.plenty_months += 1;
                    out.plenty_price += price;
                }
            }
            for pair in years.windows(2) {
                let sum = |rows: &[EconomyMonth]| rows.iter().map(|r| r.price[town]).sum::<u32>();
                let (before, now) = (sum(pair[0]), sum(pair[1]));
                let gathered: u64 = pair[1].iter().map(|r| r.produced[town]).sum();
                let eaten: u64 = pair[1].iter().map(|r| r.demand[town]).sum();
                if eaten == 0 || !pair[0].iter().any(|r| lived(r, town)) {
                    continue;
                }
                if pair[1].iter().any(|r| r.weather[town] < DRY_CLIMATE) {
                    out.drought_years += 1;
                    out.drought_rises += u32::from(now > before);
                } else if gathered * 10 >= eaten * 11 && before * 10 > floor * 12 * 11 {
                    out.good_years += 1;
                    out.good_falls += u32::from(now < before);
                }
            }
        }
        out
    }

    pub fn hunger_deaths(&self) -> HungerDeaths {
        self.hunger_split
    }

    /// Called as a month closes, before the markets reset their monthly totals.
    pub(super) fn record_economy(&mut self, world: &World) {
        let town = |f: &dyn Fn(&TownEconomy) -> u64| -> [u64; MAX_TOWNS] {
            std::array::from_fn(|i| f(&self.markets[i]))
        };
        let row = EconomyMonth {
            month: self.day / DAYS_PER_MONTH,
            produced: town(&|m| u64::from(m.month.produced)),
            demand: town(&|m| u64::from(m.month.demand)),
            price: std::array::from_fn(|i| self.markets[i].price),
            stock: town(&|m| u64::from(m.grain)),
            weather: std::array::from_fn(|i| world.towns[i].weather),
            grown: town(&|m| m.month.grown),
            field_labour: town(&|m| m.month.field_labour),
            hectares: self.fields.map(|f| f.hectares),
            soil: self.fields.map(|f| f.soil),
        };
        self.economy.push(row);
    }
}
