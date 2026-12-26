//! Climate cycles (`data/world/climate.json`, DESIGN §3.3). The island's rain follows an irregular
//! cycle of a few years, like the swings real coasts know: rains, ordinary years, a drying year,
//! then a dry year (sometimes two) in which every town is far likelier to suffer a drought. Dry
//! years therefore come together and at intervals, so famines cluster, granaries are tested by
//! what they were built for, and the wet year after a drought brings the floods.
//!
//! The phase of a year is a pure function of the world seed and the year: the cycle lengths come
//! from their own stream (`campaign.climate`), rebuilt from the seed each time, so nothing is
//! stored, a forecast is just next year's phase, and no other stream's rolls move. Towns still
//! roll their own rain around the island's phase from the weather stream, as many rolls as before.
//!
//! Switched on per game (`CampaignOptions::climate`, layout-2 extra flag 27), from the second
//! year on (the first year's rain is drawn before a game's options are known).
use super::*;
use crate::rng::RngStreams;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Rules {
    #[serde(default)]
    note: String,
    min_years: u32,
    max_years: u32,
    long_drought_permille: u32,
    wet: PhaseRules,
    normal: PhaseRules,
    drying: PhaseRules,
    dry: PhaseRules,
}

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PhaseRules {
    anomaly: i32,
    drought_permille: u32,
    flood_percent: u64,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules =
            serde_json::from_str(include_str!("../../../../data/world/climate.json"))
                .expect("Strata climate data");
        assert!(
            (3..=rules.max_years).contains(&rules.min_years) && rules.max_years <= 20,
            "climate cycle length out of range"
        );
        for phase in [rules.wet, rules.normal, rules.drying, rules.dry] {
            assert!(
                (-40..=40).contains(&phase.anomaly)
                    && phase.drought_permille <= 1_000
                    && phase.flood_percent <= 400,
                "climate phase out of range"
            );
        }
        let _ = &rules.note;
        rules
    })
}

/// Where a year stands in the island's cycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClimatePhase {
    /// The rains return after a drought.
    Wet,
    Normal,
    /// The year before a drought.
    Drying,
    Dry,
}

/// A year's climate: its phase and what the phase does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClimateYear {
    pub phase: ClimatePhase,
    /// Percent points added to every town's rain.
    pub anomaly: i32,
    /// Each town's chance of a drought this year.
    pub drought_permille: u32,
    /// Percent of the usual flood chance.
    pub flood_percent: u64,
}

/// The climate of a year of a world. Pure: the same seed and year always give the same answer.
pub fn climate_year(seed: u32, year: u32) -> ClimateYear {
    let rule = rules();
    let mut streams = RngStreams::new(seed.into()).expect("campaign seed");
    let rng = streams.stream("campaign.climate").expect("climate stream");
    let mut start = 0;
    let phase = loop {
        let length = rule.min_years + roll(rng, u64::from(rule.max_years - rule.min_years + 1));
        let dry_years = 1 + u32::from(roll(rng, 1_000) < rule.long_drought_permille);
        if year < start + length {
            let at = year - start;
            break if at >= length - dry_years {
                ClimatePhase::Dry
            } else if at + 1 == length - dry_years && length >= 4 {
                ClimatePhase::Drying
            } else if at == 0 && start > 0 {
                ClimatePhase::Wet
            } else {
                ClimatePhase::Normal
            };
        }
        start += length;
    };
    let values = match phase {
        ClimatePhase::Wet => rule.wet,
        ClimatePhase::Normal => rule.normal,
        ClimatePhase::Drying => rule.drying,
        ClimatePhase::Dry => rule.dry,
    };
    ClimateYear {
        phase,
        anomaly: values.anomaly,
        drought_permille: values.drought_permille,
        flood_percent: values.flood_percent,
    }
}

impl Campaign {
    pub fn climate_enabled(&self) -> bool {
        self.climate_on
    }

    /// This year's climate, in games with the cycle (from the second year on).
    pub fn climate(&self) -> Option<ClimateYear> {
        let year = self.day / DAYS_PER_YEAR;
        (self.climate_on && year > 0).then(|| climate_year(self.world_seed, year))
    }

    /// Next year's, for forecasts.
    pub fn climate_forecast(&self) -> Option<ClimateYear> {
        self.climate_on
            .then(|| climate_year(self.world_seed, self.day / DAYS_PER_YEAR + 1))
    }

    /// Flood chance in a wet or a dry year.
    pub(super) fn climate_flood_chance(&self, permille: u64) -> u64 {
        self.climate()
            .map_or(permille, |year| permille * year.flood_percent / 100)
    }

    /// New year: the island learns when the cycle turns dry or the rains return.
    pub(super) fn climate_turns(&mut self, world: &mut World) {
        let year = self.day / DAYS_PER_YEAR;
        if !self.climate_on || year < 2 {
            return;
        }
        let (now, before) = (
            climate_year(self.world_seed, year),
            climate_year(self.world_seed, year - 1),
        );
        if now.phase == before.phase {
            return;
        }
        let text = match now.phase {
            ClimatePhase::Dry => "Empieza un año seco en toda la isla: las lluvias faltan.",
            ClimatePhase::Wet => {
                "Vuelven las lluvias a la isla tras la sequía, y con ellas las riadas."
            }
            _ => return,
        };
        let event = self.event_add(
            EventKind::Weather,
            None,
            &[],
            self.climate_event,
            text.to_string(),
        );
        self.climate_event = Some(event);
        world.log(text.to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cycle_ends_dry_and_the_rains_return_after_it() {
        for seed in 1..=20 {
            let years: Vec<ClimatePhase> = (0..200).map(|y| climate_year(seed, y).phase).collect();
            assert_eq!(
                years,
                (0..200)
                    .map(|y| climate_year(seed, y).phase)
                    .collect::<Vec<_>>()
            );
            let dry = years.iter().filter(|&&p| p == ClimatePhase::Dry).count();
            // One or two dry years every three to seven.
            assert!(
                (25..=100).contains(&dry),
                "seed {seed}: {dry} dry years in 200"
            );
            for pair in years.windows(2) {
                if pair[0] == ClimatePhase::Dry && pair[1] != ClimatePhase::Dry {
                    assert_eq!(pair[1], ClimatePhase::Wet);
                }
                if pair[1] == ClimatePhase::Wet {
                    assert_eq!(pair[0], ClimatePhase::Dry);
                }
            }
            // Never three dry years running.
            assert!(years
                .windows(3)
                .all(|w| w.iter().any(|&p| p != ClimatePhase::Dry)));
        }
    }
}
