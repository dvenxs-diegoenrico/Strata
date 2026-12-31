//! Thrift (`data/world/thrift.json`). A town short of grain buys it from others and may owe for it
//! (`provision`). One with little coin did so while it still had weeks of bread: the payments left
//! the business that pays wages, and nothing brought the coin back, so people starved later beside
//! a full granary. Such a town waits until it is hungry.
//!
//! No dice and no coin moved. Switched on per game (`CampaignOptions::thrift`, needs provision;
//! bit 27 of the save's second flag word), so earlier saves replay as they did.
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

#[cfg(test)]
mod tests;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Rules {
    #[serde(default)]
    note: String,
    /// Days of bread a head, at the market's price, that a town's homes and business must hold
    /// for it to buy before it is hungry.
    coin_days: u32,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules = serde_json::from_str(include_str!("../../../../data/world/thrift.json"))
            .expect("Strata thrift data");
        assert!(rules.coin_days > 0, "thrift data out of range");
        let _ = &rules.note;
        rules
    })
}

impl Campaign {
    pub fn thrift_enabled(&self) -> bool {
        self.thrift_on
    }

    /// Whether the town's homes and business hold too little coin to buy before it is hungry.
    pub(super) fn purse_short(&self, world: &World, town: usize) -> bool {
        if !self.thrift_on {
            return false;
        }
        let homes = self.active_homes.iter().map(|&home| &self.homes[home]);
        let held: u64 = homes
            .filter(|home| home.town == town)
            .map(|home| home.coins)
            .sum::<u64>()
            + self.markets[town].firm;
        let day = u64::from(world.towns[town].population) * u64::from(self.markets[town].price);
        held < day * u64::from(rules().coin_days)
    }
}
