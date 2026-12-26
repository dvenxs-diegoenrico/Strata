//! Town traits (M2). Each town gets one fixed trait from the seed, read from
//! `data/world/traits.json`: no two towns share one while there are enough traits. A trait
//! changes the harvest, how often the river floods, how the town's council is divided and how
//! fast its ruler regains standing. The layer also lets legitimacy fall for famine, a lost war
//! and a heavy levy, and lets a town that has been flooded again and again build dikes by itself.
//! The assignment is a pure function of the seed, so nothing about it is saved.
use super::*;
use crate::hash::Hasher;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Trait {
    pub id: String,
    pub name: String,
    pub harvest_permille: u64,
    pub flood_percent: u32,
    pub top_homes_percent: usize,
    pub devout_faith: u8,
    pub recover: i64,
    pub start_laws: [u8; council::STATUTE_COUNT],
    pub max_levy: u8,
    /// Housing the town starts with, as a percentage of the common figure.
    pub capacity_percent: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Legitimacy {
    pub hunger_per_death: i64,
    pub war_lost: i64,
    pub levy_above: u64,
    pub levy_divisor: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct DikeAi {
    pub repeated_floods: usize,
    pub window_years: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Learning {
    pub threshold: u32,
    pub flood_points: u32,
    pub famine_death_points: u32,
    pub war_lost_points: u32,
}

#[derive(Deserialize)]
pub(super) struct Rules {
    pub traits: Vec<Trait>,
    pub learning: Learning,
    pub legitimacy: Legitimacy,
    pub dikes: DikeAi,
}

pub(super) fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules = serde_json::from_str(include_str!("../../../../data/world/traits.json"))
            .expect("Strata traits data");
        assert!(rules.traits.len() >= TOWN_COUNT, "a trait for every town");
        for t in &rules.traits {
            assert!((500..=1_500).contains(&t.harvest_permille));
            assert!((10..=300).contains(&t.flood_percent));
            assert!((1..=100).contains(&t.top_homes_percent));
            assert!((50..=200).contains(&t.capacity_percent));
            assert!(t.max_levy <= 2 && t.start_laws.iter().all(|&l| l <= 2));
            assert!(t.start_laws[council::LEVY] <= t.max_levy);
        }
        assert!(rules.legitimacy.levy_divisor > 0 && rules.learning.threshold > 0);
        assert!(rules.dikes.repeated_floods >= 1 && rules.dikes.window_years >= 1);
        rules
    })
}

/// Which trait (an index into the data) each town has: the traits sorted by a hash of the seed,
/// dealt to the towns in order, so every town differs.
pub(super) fn assign(seed: u32) -> [usize; MAX_TOWNS] {
    let mut order: Vec<(u32, usize)> = (0..rules().traits.len())
        .map(|t| {
            let [h, _] = Hasher::default()
                .u32(seed)
                .str("traits.assign")
                .u32(t as u32)
                .digest_parts();
            (h, t)
        })
        .collect();
    order.sort_unstable();
    // Slots past the founding towns take the traits round again; a promoted town may change it.
    std::array::from_fn(|town| order[town % order.len()].1)
}

impl Campaign {
    pub fn traits_enabled(&self) -> bool {
        self.traits_on
    }

    /// The trait of a town, `None` when the layer is off.
    pub fn town_trait(&self, town: usize) -> Option<&'static Trait> {
        self.traits_on
            .then(|| &rules().traits[self.trait_ids[town]])
    }

    /// The laws a town starts with: its trait's, or the common default with the layer off.
    pub(super) fn trait_start_laws(&self, town: usize) -> [u8; council::STATUTE_COUNT] {
        self.town_trait(town)
            .map_or(council::DEFAULT_LAWS, |t| t.start_laws)
    }

    /// The highest levy option the town's trait lets it reach.
    pub(super) fn trait_max_levy(&self, town: usize) -> u8 {
        self.town_trait(town).map_or(2, |t| t.max_levy)
    }

    /// Coins in the homes of a town, a read-only view for comparing towns.
    pub fn town_wealth(&self, town: usize) -> u64 {
        self.active_homes
            .iter()
            .filter(|&&id| self.homes[id].town == town)
            .map(|&id| self.homes[id].coins)
            .sum()
    }

    pub(super) fn trait_harvest(&self, town: usize, potential: u64) -> u64 {
        self.town_trait(town)
            .map_or(potential, |t| potential * t.harvest_permille / 1_000)
    }

    pub(super) fn trait_flood_chance(&self, town: usize, permille: u64) -> u64 {
        self.town_trait(town)
            .map_or(permille, |t| permille * u64::from(t.flood_percent) / 100)
    }

    pub(super) fn trait_top_homes(&self, town: usize, default: usize) -> usize {
        self.town_trait(town)
            .map_or(default, |t| t.top_homes_percent)
    }

    pub(super) fn trait_devout(&self, town: usize, default: u8) -> u8 {
        self.town_trait(town).map_or(default, |t| t.devout_faith)
    }

    /// Monthly change to a ruler's legitimacy from the town's trait, famine, a lost war and the
    /// levy. Zero with the layer off.
    pub(super) fn traits_legitimacy(&mut self, town: usize) -> i64 {
        let Some(t) = self.town_trait(town) else {
            return 0;
        };
        let rule = &rules().legitimacy;
        let starved = self.deaths_by_town[town].hunger;
        let fresh = i64::from(starved.saturating_sub(self.hunger_seen[town]));
        self.hunger_seen[town] = starved;
        let war = i64::from(std::mem::take(&mut self.war_lost[town]));
        let floods = self.flood_hits[town].len() - self.flood_seen[town];
        self.flood_seen[town] = self.flood_hits[town].len();
        let learn = &rules().learning;
        self.lessons[town][council::WORKS] += floods as u32 * learn.flood_points;
        self.lessons[town][council::LEVY] += fresh as u32 * learn.famine_death_points;
        self.lessons[town][council::WATCH] += war as u32 * learn.war_lost_points;
        let levy = self
            .seat(town)
            .map_or(0, |seat| seat.levy_permille.saturating_sub(rule.levy_above));
        t.recover
            - fresh * rule.hunger_per_death
            - war * rule.war_lost
            - (levy / rule.levy_divisor) as i64
    }

    /// The statute a town has learned enough about to tighten, with the reason. Laws only grow
    /// by learning: a town raises works after floods, the levy after famine, the guard after a
    /// lost war, one step at a time and never past what its trait allows.
    pub(super) fn lesson_ready(
        &self,
        town: usize,
        laws: [u8; council::STATUTE_COUNT],
    ) -> Option<(usize, &'static str)> {
        if !self.traits_on {
            return None;
        }
        let threshold = rules().learning.threshold;
        [
            (council::WORKS, "la gente aprendió de las crecidas"),
            (council::LEVY, "la gente aprendió lo que cuesta el hambre"),
            (council::WATCH, "la gente aprendió de las guerras perdidas"),
        ]
        .into_iter()
        .filter(|&(which, _)| {
            let cap = if which == council::LEVY {
                self.trait_max_levy(town)
            } else {
                2
            };
            self.lessons[town][which] >= threshold && laws[which] < cap
        })
        .max_by_key(|&(which, _)| (self.lessons[town][which], std::cmp::Reverse(which)))
    }

    /// A town flooded `repeated_floods` times within the window orders dikes by itself when a
    /// flood is forecast and the town's firm can pay, the way the player could.
    pub(super) fn ai_wants_dikes(&self, town: usize) -> bool {
        if !self.traits_on {
            return false;
        }
        let rule = &rules().dikes;
        let since = self.day.saturating_sub(rule.window_years * DAYS_PER_YEAR);
        self.flood_hits[town]
            .iter()
            .filter(|&&d| d >= since)
            .count()
            >= rule.repeated_floods
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world(seed: u32, on: bool) -> World {
        let options = CampaignOptions {
            traits: on,
            era_rules: false,
            discoveries: false,
            land: false,
            offices: false,
            ..CampaignOptions::ALL
        };
        World::new_campaign_with_options(seed, 300, Difficulty::Gentle, options)
    }

    #[test]
    fn every_town_gets_a_different_trait_decided_by_the_seed() {
        for seed in 1..20 {
            let ids = assign(seed);
            // The founding towns: the slots after them take the traits round again.
            let mut sorted = ids[..TOWN_COUNT].to_vec();
            sorted.sort_unstable();
            assert!(sorted.windows(2).all(|w| w[0] != w[1]), "{ids:?}");
            assert_eq!(ids, assign(seed), "same seed, same traits");
        }
        assert!(
            (2..20).any(|seed| assign(seed) != assign(1)),
            "the seed must matter"
        );
    }

    #[test]
    fn without_the_layer_nothing_changes() {
        let world = world(3, false);
        let campaign = world.campaign().unwrap();
        assert!(campaign.town_trait(0).is_none());
        assert_eq!(campaign.trait_harvest(0, 5_000), 5_000);
        assert_eq!(campaign.trait_flood_chance(0, 80), 80);
        assert!(!campaign.ai_wants_dikes(0));
    }

    #[test]
    fn a_trait_scales_the_harvest_the_floods_and_the_council() {
        let world = world(3, true);
        let campaign = world.campaign().unwrap();
        for town in 0..TOWN_COUNT {
            let t = campaign.town_trait(town).unwrap();
            assert_eq!(campaign.trait_harvest(town, 1_000), t.harvest_permille);
            assert_eq!(
                campaign.trait_flood_chance(town, 100),
                u64::from(t.flood_percent)
            );
            assert_eq!(campaign.trait_top_homes(town, 99), t.top_homes_percent);
            assert_eq!(campaign.trait_devout(town, 1), t.devout_faith);
        }
    }

    #[test]
    fn famine_and_lost_wars_cost_legitimacy_and_calm_gives_it_back() {
        let mut world = world(3, true);
        let campaign = world.campaign.as_mut().unwrap();
        let calm = campaign.traits_legitimacy(0);
        assert_eq!(calm, campaign.town_trait(0).unwrap().recover);
        campaign.deaths_by_town[0].hunger += 5;
        let famine = campaign.traits_legitimacy(0);
        assert!(famine < calm, "{famine} vs {calm}");
        assert_eq!(campaign.traits_legitimacy(0), calm, "a death counts once");
        campaign.war_lost[0] += 1;
        assert!(campaign.traits_legitimacy(0) < calm);
        assert_eq!(campaign.war_lost[0], 0, "a defeat counts once");
    }

    #[test]
    fn dikes_by_the_towns_need_repeated_floods_inside_the_window() {
        let mut world = world(3, true);
        let campaign = world.campaign.as_mut().unwrap();
        let year = DAYS_PER_YEAR;
        campaign.day = 30 * year;
        campaign.flood_hits[0] = vec![29 * year];
        assert!(!campaign.ai_wants_dikes(0), "one flood is bad luck");
        campaign.flood_hits[0] = vec![2 * year, 29 * year];
        assert!(!campaign.ai_wants_dikes(0), "the old flood is forgotten");
        campaign.flood_hits[0] = vec![20 * year, 29 * year];
        assert!(campaign.ai_wants_dikes(0));
    }

    #[test]
    fn laws_grow_only_by_what_the_town_has_lived_through() {
        let mut world = world(3, true);
        let campaign = world.campaign.as_mut().unwrap();
        let laws = [0, 0, 0, 0];
        assert_eq!(campaign.lesson_ready(0, laws), None, "nothing learnt yet");
        campaign.flood_hits[0] = vec![1, 2];
        campaign.traits_legitimacy(0);
        assert_eq!(
            campaign.lesson_ready(0, laws).map(|(which, _)| which),
            Some(council::WORKS),
            "two floods teach the town to spend on works"
        );
        assert_eq!(
            campaign.lesson_ready(0, [0, 0, 2, 0]),
            None,
            "already at the top"
        );
        campaign.war_lost[0] += 2;
        campaign.traits_legitimacy(0);
        assert_eq!(
            campaign.lesson_ready(0, laws).map(|(which, _)| which),
            Some(council::WATCH),
            "the sharper lesson is learnt first"
        );
        let calm = campaign.lesson_ready(1, laws);
        assert_eq!(calm, None, "another town learnt nothing");
    }
}
