//! Event census for games with promoted towns: what happens in the towns chartered mid-game
//! against the founding ones, per head. A layer that never reaches a new town shows as a zero,
//! and anything rolled per town instead of per person shows as a multiple.
//!
//! Counting starts the month the first town is chartered. A game with no promoted town has no
//! census, so reports without charters keep the same bytes.
use crate::demo_world::{World, TOWN_COUNT};
use serde::Serialize;
use std::collections::BTreeMap;

/// Index 0: founding towns; index 1: promoted towns.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Census {
    /// The month the first town was chartered.
    pub since_month: u32,
    /// People alive at each month's end, summed.
    pub person_months: [u64; 2],
    /// Events with a town, by kind.
    pub kinds: BTreeMap<String, [u64; 2]>,
}

impl Census {
    /// Events of a kind per 1000 person-years, in hundredths, founding and promoted.
    pub fn rates(&self, kind: &str) -> [u64; 2] {
        let counts = self.kinds.get(kind).copied().unwrap_or_default();
        std::array::from_fn(|i| {
            (counts[i] * 1_200_000)
                .checked_div(self.person_months[i])
                .unwrap_or(0)
        })
    }

    /// The sum over several seeds; `None` when no seed had a promoted town.
    pub fn total<'a>(all: impl Iterator<Item = &'a Census>) -> Option<Census> {
        let mut sum: Option<Census> = None;
        for census in all {
            let sum = sum.get_or_insert_with(Census::default);
            for i in 0..2 {
                sum.person_months[i] += census.person_months[i];
            }
            for (kind, counts) in &census.kinds {
                let entry = sum.kinds.entry(kind.clone()).or_default();
                entry[0] += counts[0];
                entry[1] += counts[1];
            }
        }
        sum
    }
}

/// Built month by month while a seed runs.
#[derive(Default)]
pub(super) struct Counter {
    since_month: Option<u32>,
    person_months: [u64; 2],
}

impl Counter {
    pub(super) fn sample(&mut self, world: &World, month: u32) {
        if self.since_month.is_none() && world.town_count() > TOWN_COUNT {
            self.since_month = Some(month);
        }
        if self.since_month.is_some() {
            for (town, state) in world.towns().iter().enumerate() {
                self.person_months[usize::from(town >= TOWN_COUNT)] += u64::from(state.population);
            }
        }
    }

    pub(super) fn finish(self, world: &World) -> Option<Census> {
        let since_month = self.since_month?;
        let campaign = world.campaign()?;
        let first_day = (since_month - 1) * crate::calendar::DAYS_PER_MONTH;
        let mut kinds: BTreeMap<String, [u64; 2]> = BTreeMap::new();
        for event in campaign.events().filter(|e| e.day >= first_day) {
            if let Some(town) = event.town {
                kinds.entry(format!("{:?}", event.kind)).or_default()
                    [usize::from(town >= TOWN_COUNT)] += 1;
            }
        }
        Some(Census {
            since_month,
            person_months: self.person_months,
            kinds,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rates_are_per_thousand_person_years_and_totals_add_up() {
        let one = Census {
            since_month: 800,
            person_months: [12_000, 6_000],
            kinds: BTreeMap::from([("Fire".to_string(), [5, 5])]),
        };
        // 5 fires in 1000 person-years, and 5 in 500.
        assert_eq!(one.rates("Fire"), [500, 1_000]);
        assert_eq!(one.rates("War"), [0, 0]);
        let total = Census::total([&one, &one].into_iter()).unwrap();
        assert_eq!(total.person_months, [24_000, 12_000]);
        assert_eq!(total.rates("Fire"), [500, 1_000]);
        assert!(Census::total(std::iter::empty()).is_none());
    }
}
