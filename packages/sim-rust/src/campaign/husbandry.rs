//! Husbandry (`data/world/husbandry.json`). The scene kept herds that fed nobody. Here every
//! grown animal gives food each month (milk and cheese, eggs), and an animal the town eats in a
//! famine gives its meat. The food enters the town market as grain, like a harvest, so it is
//! sold, stored and spoiled by the same rules. A herd is small beside a harvest (about
//! 0.2 % of what a town eats), but the meat arrives in the months people are starving.
//!
//! Switched on per game (`CampaignOptions::husbandry`, layout-2 extra flag 14), so earlier saves
//! replay as they did. No dice are rolled; the herds keep their own stream.
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Rules {
    #[serde(default)]
    note: String,
    sheep_monthly: u32,
    hen_monthly: u32,
    sheep_meat: u32,
    hen_meat: u32,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules =
            serde_json::from_str(include_str!("../../../../data/world/husbandry.json"))
                .expect("Strata husbandry data");
        let _ = &rules.note;
        rules
    })
}

/// Totals over the game, in grain.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HusbandryTotals {
    pub dairy_and_eggs: u64,
    pub meat: u64,
}

impl Campaign {
    pub fn husbandry_enabled(&self) -> bool {
        self.husbandry_on
    }

    pub fn husbandry_totals(&self) -> HusbandryTotals {
        self.husbandry_totals
    }

    /// The month's food from a town's herd: `grown` animals alive and `eaten` in a famine.
    pub(super) fn herd_food(&mut self, town: usize, sheep: bool, grown: u32, eaten: u32) {
        if !self.husbandry_on {
            return;
        }
        let rule = rules();
        let (monthly, meat) = if sheep {
            (rule.sheep_monthly, rule.sheep_meat)
        } else {
            (rule.hen_monthly, rule.hen_meat)
        };
        let (dairy, meat) = (grown * monthly, eaten * meat);
        let market = &mut self.markets[town];
        market.grain += dairy + meat;
        market.month.produced += dairy + meat;
        self.lay_table(town, dairy + meat);
        self.husbandry_totals.dairy_and_eggs += u64::from(dairy);
        self.husbandry_totals.meat += u64::from(meat);
    }
}
