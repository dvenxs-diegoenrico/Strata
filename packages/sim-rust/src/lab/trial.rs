//! One island of an experiment, and how much of what it shows could be luck.
//!
//! A [`Trial`] is the game's own island (`World::new_seeded_campaign`) under a rule set. Its
//! `dice` give the same island and the same founders another run of luck: 0 is the island a player
//! gets with that seed, so it can be played and saved; any other number is only for the lab, to see
//! how far apart two islands with the same rules end up.
use crate::campaign::{CampaignOptions, Difficulty};
use crate::demo_world::{World, LONG_END_MONTH};
use crate::rng::RngStreams;

use super::{Metrics, DAYS_PER_YEAR, FOUNDERS, LAYERS};

/// What a verdict is about: one number read from an island.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Measure {
    Population,
    Hunger,
    WarDead,
    Riots,
    Wealth,
    Inequality,
    Thefts,
    Epidemics,
    Migrants,
}

impl Measure {
    pub const ALL: [Measure; 9] = [
        Measure::Population,
        Measure::Hunger,
        Measure::WarDead,
        Measure::Riots,
        Measure::Wealth,
        Measure::Inequality,
        Measure::Thefts,
        Measure::Epidemics,
        Measure::Migrants,
    ];
}

/// Every measure of an island at one moment, in the order of [`Measure::ALL`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Reading(pub [u64; Measure::ALL.len()]);

impl Reading {
    pub fn of(world: &World) -> Self {
        let m = Metrics::of(world);
        let hunger = m
            .fields()
            .iter()
            .find(|(name, _)| *name == "muertes por hambre")
            .map_or(0, |(_, value)| *value);
        Self(Measure::ALL.map(|measure| match measure {
            Measure::Population => m.population,
            Measure::Hunger => hunger,
            Measure::WarDead => m.war_dead,
            Measure::Riots => m.riots,
            Measure::Wealth => m.median_wealth,
            Measure::Inequality => m.gini_permille,
            Measure::Thefts => m.thefts,
            Measure::Epidemics => m.epidemic_dead,
            Measure::Migrants => m.migrants,
        }))
    }

    pub fn get(&self, measure: Measure) -> u64 {
        Measure::ALL
            .iter()
            .position(|&m| m == measure)
            .map_or(0, |at| self.0[at])
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Trial {
    pub seed: u32,
    pub dice: u32,
    pub years: u32,
    pub difficulty: Difficulty,
    pub options: CampaignOptions,
}

impl Trial {
    /// The island on its first day.
    pub fn begin(&self) -> World {
        let mut world =
            World::new_seeded_campaign(self.seed, FOUNDERS, self.difficulty, self.options);
        world
            .use_end_month(LONG_END_MONTH)
            .expect("a campaign at day 0 takes a known length");
        if self.dice > 0 {
            world.throw_dice(self.dice);
        }
        world
    }

    /// The island at the end of its years.
    pub fn run(&self) -> Reading {
        let mut world = self.begin();
        for _ in 0..self.years * DAYS_PER_YEAR {
            world.advance_day();
        }
        Reading::of(&world)
    }
}

impl World {
    /// The same island and people with another run of luck from now on. Only for the lab: a save
    /// replays the seed's own luck, so a world changed this way must never be saved.
    pub(super) fn throw_dice(&mut self, dice: u32) {
        // The seed takes 32 bits and a stream seed 53.
        let seed = u64::from(self.seed()) | u64::from(dice.min(0xF_FFFF)) << 32;
        self.set_streams(RngStreams::new(seed).expect("52 bits are a valid stream seed"));
    }
}

/// More rules than this would share a bit, and another process would live other rules.
const _: () = assert!(LAYERS.len() <= 128);

/// A rule set as bits, in the order of [`LAYERS`], to hand it to another process.
pub fn rule_bits(options: &CampaignOptions) -> u128 {
    LAYERS
        .iter()
        .enumerate()
        .filter(|(_, layer)| (layer.get)(options))
        .fold(0, |bits, (at, _)| bits | 1 << at)
}

/// Those bits in four numbers of 32, the lowest first: what a web worker can be handed.
pub fn rule_words(options: &CampaignOptions) -> [u32; 4] {
    let bits = rule_bits(options);
    [0, 32, 64, 96].map(|at| (bits >> at) as u32)
}

pub fn rules_from_words(words: [u32; 4]) -> CampaignOptions {
    let bits = words
        .iter()
        .rev()
        .fold(0, |bits, &word| bits << 32 | u128::from(word));
    rules_from_bits(bits)
}

pub fn rules_from_bits(bits: u128) -> CampaignOptions {
    let mut options = CampaignOptions::NONE;
    for (at, layer) in LAYERS.iter().enumerate() {
        (layer.set)(&mut options, bits >> at & 1 == 1);
    }
    options
}

/// How often luck alone would set two groups of islands this far apart, in percent, rounded up.
///
/// If the rule changed nothing, any split of the islands into the two groups would be as likely as
/// the one seen. This counts the splits whose groups end at least as far apart (by how many pairs
/// of islands one group wins, a tie counting half), so it needs no guess about how the numbers are
/// spread. `None` when a group is empty. With one island a side it is always 100.
pub fn luck_percent(changed: &[u64], unchanged: &[u64]) -> Option<u32> {
    let (n, m) = (changed.len(), unchanged.len());
    if n == 0 || m == 0 || n + m > 20 {
        return None;
    }
    let pool: Vec<u64> = changed.iter().chain(unchanged).copied().collect();
    let seen = lean(&pool, (1 << n) - 1, n * m);
    let (mut as_far, mut splits) = (0u64, 0u64);
    for group in 0u32..1 << pool.len() {
        if group.count_ones() as usize == n {
            splits += 1;
            as_far += u64::from(lean(&pool, group, n * m) >= seen);
        }
    }
    Some((as_far * 100).div_ceil(splits) as u32)
}

/// How far the islands in `group` lean from an even contest with the rest, in half wins.
fn lean(pool: &[u64], group: u32, pairs: usize) -> usize {
    let inside = |at: usize| group >> at & 1 == 1;
    let mut halves = 0usize;
    for (i, a) in pool.iter().enumerate().filter(|(i, _)| inside(*i)) {
        for (j, b) in pool.iter().enumerate().filter(|(j, _)| !inside(*j)) {
            debug_assert_ne!(i, j);
            halves += match a.cmp(b) {
                std::cmp::Ordering::Greater => 2,
                std::cmp::Ordering::Equal => 1,
                std::cmp::Ordering::Less => 0,
            };
        }
    }
    halves.abs_diff(pairs)
}

/// The middle value, or the lower of the two middle ones.
pub fn median(values: &[u64]) -> u64 {
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    sorted
        .get(sorted.len().saturating_sub(1) / 2)
        .copied()
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::replay::state_digest;

    fn trial(dice: u32) -> Trial {
        Trial {
            seed: 42,
            dice,
            years: 2,
            difficulty: Difficulty::Gentle,
            options: CampaignOptions::GAME,
        }
    }

    #[test]
    fn dice_zero_is_the_island_a_player_gets() {
        let mut game =
            World::new_seeded_campaign(42, FOUNDERS, Difficulty::Gentle, CampaignOptions::GAME);
        game.use_end_month(LONG_END_MONTH).unwrap();
        let mut lab = trial(0).begin();
        for _ in 0..400 {
            game.advance_day();
            lab.advance_day();
        }
        assert_eq!(state_digest(&game), state_digest(&lab));
    }

    #[test]
    fn other_dice_keep_the_island_and_the_founders_and_change_what_happens() {
        let (mut a, mut b) = (trial(0).begin(), trial(1).begin());
        assert_eq!(
            a.campaign().unwrap().terrain(),
            b.campaign().unwrap().terrain()
        );
        assert!(a
            .people()
            .zip(b.people())
            .all(|((_, x), (_, y))| x.town == y.town && x.born == y.born));
        for _ in 0..DAYS_PER_YEAR {
            a.advance_day();
            b.advance_day();
        }
        assert_ne!(state_digest(&a), state_digest(&b));
        assert_eq!(
            trial(1).run(),
            trial(1).run(),
            "the same dice, the same story"
        );
    }

    /// The first forecast was drawn with the seed's own luck, before the dice were thrown.
    #[test]
    fn other_dice_bring_the_rain_that_was_forecast() {
        let forecast = |world: &World| world.campaign().unwrap().weather_status(0).unwrap();
        let mut world = trial(1).begin();
        for _ in 0..2 {
            let next = forecast(&world);
            while forecast(&world).next_day == next.next_day {
                world.advance_day();
            }
            assert_eq!(forecast(&world).rainfall_yield, next.next_rainfall_yield);
        }
    }

    #[test]
    fn a_copy_of_a_world_lives_the_same_life() {
        let mut world = trial(0).begin();
        for _ in 0..500 {
            world.advance_day();
        }
        let mut copy = world.clone();
        for _ in 0..500 {
            world.advance_day();
            copy.advance_day();
        }
        assert_eq!(state_digest(&world), state_digest(&copy));
    }

    #[test]
    fn rule_bits_round_trip() {
        for options in [
            CampaignOptions::NONE,
            CampaignOptions::ALL,
            CampaignOptions::GAME,
            CampaignOptions::GAME.with("trade", false).unwrap(),
        ] {
            assert_eq!(rules_from_bits(rule_bits(&options)), options);
            assert_eq!(rules_from_words(rule_words(&options)), options);
        }
    }

    #[test]
    fn luck_is_the_share_of_splits_at_least_as_far_apart() {
        // Four against four with no overlap: 2 of the 70 splits, 2.9 %.
        assert_eq!(luck_percent(&[9, 8, 7, 6], &[5, 4, 3, 2]), Some(3));
        assert_eq!(luck_percent(&[5, 4, 3, 2], &[9, 8, 7, 6]), Some(3));
        // One pair is a story and proves nothing.
        assert_eq!(luck_percent(&[900], &[1]), Some(100));
        assert_eq!(luck_percent(&[1, 1, 1], &[1, 1, 1]), Some(100));
        assert_eq!(luck_percent(&[], &[1]), None);
        let mixed = luck_percent(&[5, 4, 6, 3], &[4, 5, 3, 6]).unwrap();
        assert!(mixed > 90, "{mixed}");
    }

    #[test]
    fn the_median_is_a_value_that_happened() {
        assert_eq!(median(&[4, 1, 3]), 3);
        assert_eq!(median(&[4, 1, 3, 2]), 2);
        assert_eq!(median(&[]), 0);
    }
}
