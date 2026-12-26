//! Grain spoilage (DESIGN §7.1: "goods spoil, grain in years"). Without it a town's store grows
//! for ever (hundreds of days of consumption within a few years), which made floods, migration and
//! shortages almost meaningless. Each month a small share of the store rots, and a much larger
//! share of whatever exceeds `keepDays` of consumption (damp, rats, theft by the careless).
//! No coins are involved; only grain leaves the store. Integer arithmetic, no randomness.
//!
//! Switched on per game and recorded in the save header, so earlier saves replay as they did.
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Rules {
    keep_days: u64,
    base_permille: u64,
    excess_permille: u64,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules =
            serde_json::from_str(include_str!("../../../../data/world/spoilage.json"))
                .expect("Strata spoilage data");
        assert!(rules.base_permille <= 1_000 && rules.excess_permille <= 1_000);
        rules
    })
}

impl Campaign {
    pub fn spoilage_enabled(&self) -> bool {
        self.spoilage_on
    }

    /// Grain rotted so far in a town.
    pub fn grain_spoiled(&self, town: usize) -> u64 {
        self.spoiled[town]
    }

    pub(super) fn monthly_spoilage(&mut self) {
        if !self.spoilage_on {
            return;
        }
        let rule = rules();
        for town in 0..self.town_count {
            let stock = u64::from(self.markets[town].grain);
            let keep = u64::from(self.markets[town].daily.demand.max(1)) * rule.keep_days;
            let kept = stock.min(keep);
            let rotten =
                kept * rule.base_permille / 1_000 + (stock - kept) * rule.excess_permille / 1_000;
            self.markets[town].grain = (stock - rotten) as u32;
            self.spoiled[town] += rotten;
        }
    }
}
