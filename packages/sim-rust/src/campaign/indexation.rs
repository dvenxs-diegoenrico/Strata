//! Indexation (`data/world/indexation.json`). The island's coin is fixed and its people multiply:
//! 2.53 million coins for 1 100 founders, the same coins for 2 700 residents a century later, or
//! for 4 500 with town charters. Wages are a share of what the town firms hold, so they fall with
//! the coin per head. But the amounts the rules wrote in coins did not: bread could not sell under
//! 20, a household paid the wealth levy only above 15 000, a house cost 400. So the median
//! household went from 6 900 coins to 830 while bread kept its price, the levy found nobody to
//! tax, the treasuries emptied, alms per head fell twelvefold, and the towns founded late (the
//! chartered ones) were born into that: hunger with full granaries, and risings.
//!
//! With this layer those amounts follow the coin per living resident. `coin_index` is that coin
//! for every 1 000 the founders had, recomputed each month. Multiplied by it: the bread price band
//! and the pósito's just price; the wealth and estate levy exemptions; the riot's lines for who
//! is poor and what is spared; the council's lines for an empty and an overflowing treasury and
//! the works reserve; the watch's pay; and the prices of a house, a rebuilt building, a hamlet
//! plot, a funeral, a quarantine, a firebreak, dikes and an evacuation. Prices then deflate with the coin per head, as wages already
//! did, and inflate when a mint strikes coin faster than people are born.
//!
//! No dice and no coin moved. Switched on per game (`CampaignOptions::indexation`, layout-2 extra
//! flag 25, needs the state and the economy layer), so earlier saves replay as they did.
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Rules {
    #[serde(default)]
    note: String,
    floor_min: u32,
    index_min_permille: u64,
    index_max_permille: u64,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules =
            serde_json::from_str(include_str!("../../../../data/world/indexation.json"))
                .expect("Strata indexation data");
        assert!(
            rules.floor_min > 0
                && rules.index_min_permille > 0
                && rules.index_min_permille <= 1_000
                && rules.index_max_permille >= 1_000,
            "indexation data out of range"
        );
        let _ = &rules.note;
        rules
    })
}

impl Campaign {
    pub fn indexation_enabled(&self) -> bool {
        self.indexation_on
    }

    /// Coin in circulation per living resident, for every 1 000 the founders had at the start.
    /// 1 000 with the layer off: no rule reads it then.
    pub fn coin_index(&self) -> u64 {
        self.coin_index
    }

    pub(super) fn update_coin_index(&mut self, world: &World) {
        if !self.indexation_on {
            return;
        }
        let rule = rules();
        let people = (world.population() as u64).max(1);
        let start = self.mint_start.max(1);
        let index = self.circulating_coins() * u64::from(world.founders()) * 1_000 / start / people;
        self.coin_index = index.clamp(rule.index_min_permille, rule.index_max_permille);
        // The price band already follows the coin in circulation (`economy.rs`); it only lacks the
        // people.
        self.people_index = (u64::from(world.founders()) * 1_000 / people)
            .clamp(rule.index_min_permille, rule.index_max_permille);
    }

    /// An amount the rules give in founders' coins, in today's.
    pub(super) fn indexed(&self, amount: u64) -> u64 {
        if self.indexation_on {
            amount * self.coin_index / 1_000
        } else {
            amount
        }
    }

    /// The bread price band in today's coin: floor and ceiling move together.
    pub(super) fn indexed_band(&self, (floor, cap): (u32, u32)) -> (u32, u32) {
        if !self.indexation_on {
            return (floor, cap);
        }
        let low = ((u64::from(floor) * self.people_index / 1_000) as u32).max(rules().floor_min);
        // The ceiling keeps its ratio to the floor.
        (
            low,
            (u64::from(cap) * u64::from(low) / u64::from(floor.max(1))) as u32,
        )
    }
}
