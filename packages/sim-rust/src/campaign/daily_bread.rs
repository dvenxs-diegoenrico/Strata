//! Daily bread (`data/world/daily_bread.json`). Most who starved for want of coin lived with
//! somebody who could work, beside a full granary. Three things together did it:
//!
//! - A town's business kept back 1 000 coins a day before paying anybody, however small the town,
//!   so a small or resettled one paid no wages at all. It keeps back by the size of the town now.
//! - Adults rested or paid visits while the home starved. When the hunger is serious and there is
//!   no coin for today's bread, whoever is well works that week. Below that, character decides.
//! - Families of other towns bought a town's fields and every rent left it, for decades, until
//!   nobody there could buy bread. The rent of a field is taken from what is past the day's bread.
//!   Owners elsewhere still make a town poor; they no longer starve it.
//!
//! No dice and no coin made. Switched on per game (`CampaignOptions::daily_bread`, bit 24 of the
//! save's second flag word), so earlier saves replay as they did.
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

#[cfg(test)]
mod tests;

/// What every town's business kept back before this layer.
const FOR_ALL: u64 = 1_000;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Rules {
    #[serde(default)]
    note: String,
    /// Founders' coins kept back from the day's wages by the business of a town of `kept_for`
    /// residents or more; a smaller one keeps its share.
    kept_coins: u64,
    kept_for: u32,
    /// Hunger at home (0-100) from which whoever is well works.
    serious_hunger: u8,
    from_age: u32,
    until_age: u32,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules =
            serde_json::from_str(include_str!("../../../../data/world/daily_bread.json"))
                .expect("Strata daily bread data");
        assert!(
            rules.kept_for > 0
                && (1..=100).contains(&rules.serious_hunger)
                && rules.from_age <= rules.until_age,
            "daily bread data out of range"
        );
        let _ = &rules.note;
        rules
    })
}

impl Campaign {
    pub fn daily_bread_enabled(&self) -> bool {
        self.daily_bread_on
    }

    /// Coins the business of a town of so many keeps back before it pays the day's wages.
    pub(super) fn kept_from_wages(&self, population: u32) -> u64 {
        if !self.daily_bread_on {
            return FOR_ALL;
        }
        let rules = rules();
        let share = rules.kept_coins * u64::from(population.min(rules.kept_for));
        self.indexed(share / u64::from(rules.kept_for))
    }

    /// Whether hunger at home puts this person to work this week, whatever they had chosen.
    pub(super) fn must_earn(&self, person: usize, age: u32, chosen: Activity, felt: u8) -> bool {
        let rules = rules();
        let life = &self.lives[person];
        self.daily_bread_on
            && felt >= rules.serious_hunger
            && !chosen.works()
            && (rules.from_age..=rules.until_age).contains(&age)
            && life.condition.is_none()
            && self.homes[life.household].coins < self.bread_cost(life.household)
    }

    /// Coins a home has past its bread of the day, which is all that a field's rent can take.
    pub(super) fn past_the_bread(&self, home: usize) -> u64 {
        if !self.daily_bread_on {
            return u64::MAX;
        }
        self.over_the_bread(home)
    }

    /// The same, whatever the rules of the game: what half a fine can take (`minors/sentence.rs`).
    pub(super) fn over_the_bread(&self, home: usize) -> u64 {
        self.homes[home].coins.saturating_sub(self.bread_cost(home))
    }
}
