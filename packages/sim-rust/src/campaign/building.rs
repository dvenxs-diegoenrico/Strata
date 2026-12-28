//! Building costs (`data/world/building.json`). The scene knew when each house was built, but a
//! house cost nothing: a new household was housed for free. Here the household that needs the
//! house pays the town firm, which pays its labourers, so a house moves coins from a young
//! household to the town's workers. A household pays once: for the works of its first house, or
//! half for the repair of an empty one. One that cannot make the down payment waits, and its
//! house is not started that week. The founders' households arrive housed.
//!
//! Switched on per game (`CampaignOptions::building`, layout-2 extra flag 13), so earlier saves
//! replay as they did. No dice are rolled.
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Rules {
    #[serde(default)]
    note: String,
    build_cost: u64,
    repair_cost: u64,
    down_percent: u64,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules =
            serde_json::from_str(include_str!("../../../../data/world/building.json"))
                .expect("Strata building data");
        assert!(
            rules.build_cost > 0 && rules.repair_cost <= rules.build_cost,
            "building data out of range"
        );
        assert!((1..=100).contains(&rules.down_percent));
        let _ = &rules.note;
        rules
    })
}

/// Totals over the game.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BuildingTotals {
    /// Houses and repairs paid for, and the coins households paid the town firms.
    pub paid_works: u32,
    pub coins: u64,
    /// Weeks a house was not started because its household could not make the down payment.
    pub waited: u32,
}

impl Campaign {
    pub fn building_enabled(&self) -> bool {
        self.building_on
    }

    pub fn building_totals(&self) -> BuildingTotals {
        self.building_totals
    }

    /// Whether a household has paid for a house (or arrived with the founders).
    pub fn housed(&self, household: usize) -> bool {
        self.housed.contains(&household)
    }

    /// The founders' households arrive to standing houses.
    pub(super) fn building_found(&mut self) {
        self.housed = self.active_homes.iter().copied().collect();
    }

    /// Asks the next household of `town` waiting for a house to pay for its works. True when the
    /// works may start: it paid, the layer is off, or every household of the town has paid
    /// already (the town is replacing a house it lost).
    pub(super) fn pay_for_house(&mut self, town: usize, repair: bool) -> bool {
        if !self.building_on {
            return true;
        }
        // The household that has waited longest goes first: the lowest number.
        let waiting = self.active_homes.iter().copied().find(|&home| {
            self.homes[home].town == town
                && !self.homes[home].members.is_empty()
                && !self.housed.contains(&home)
        });
        let Some(home) = waiting else { return true };
        self.pay_works(home, town, repair)
    }

    /// What a new house costs today.
    pub(super) fn house_cost(&self) -> u64 {
        self.indexed(rules().build_cost)
    }

    /// A household pays the town firm for works on a house. False when it cannot put the down
    /// payment together.
    pub(super) fn pay_works(&mut self, home: usize, town: usize, repair: bool) -> bool {
        let rule = rules();
        let cost = self.indexed(if repair {
            rule.repair_cost
        } else {
            rule.build_cost
        });
        let down = cost * rule.down_percent / 100;
        let mut coins = self.purse(home);
        // Where debts are signed, a household short of the down payment may borrow the rest of
        // it (credit rules).
        if coins < down && self.borrow_for_house(home, down - coins) {
            coins = self.purse(home);
        }
        if coins < down {
            self.building_totals.waited += 1;
            return false;
        }
        let paid = coins.min(cost);
        self.homes[home].coins -= paid;
        self.markets[town].firm += paid;
        self.housed.insert(home);
        self.building_totals.paid_works += 1;
        self.building_totals.coins += paid;
        true
    }
}
