//! Necessity (`data/world/necessity.json`). A third of all hunger deaths of two centuries fall in
//! the founders' first 25 years, beside full granaries. Each person chose the week's work by
//! their own stomach alone. Members of a household eat in turn, so an adult could be fed while
//! the children went hungry, and in seven of ten hungry households where nobody worked there was
//! an able adult resting, visiting or studying.
//!
//! With this layer the hunger that moves the choice is the household's: the worst among its
//! members. Work weighs more and rest less, through the weights the verbs already have.
//!
//! No dice and no coin moved. Switched on per game (`CampaignOptions::necessity`, bit 0 of the
//! save's second flag word), so earlier saves replay as they did.
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Rules {
    #[serde(default)]
    note: String,
    /// How much of the hungriest member's hunger the others feel, per thousand.
    kin_permille: u32,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules =
            serde_json::from_str(include_str!("../../../../data/world/necessity.json"))
                .expect("Strata necessity data");
        assert!(rules.kin_permille <= 1_000, "necessity data out of range");
        let _ = &rules.note;
        rules
    })
}

impl Campaign {
    pub fn necessity_enabled(&self) -> bool {
        self.necessity_on
    }

    pub(super) fn necessity_turn_on(&mut self) {
        self.necessity_on = true;
    }

    /// The hunger (0-100) that moves a person's choice of the week's activity: their own
    /// without the layer; with it, their household's.
    pub(super) fn felt_hunger(&self, person: usize) -> u8 {
        let life = &self.lives[person];
        if !self.necessity_on {
            return life.hunger;
        }
        let worst = self.homes[life.household]
            .members
            .iter()
            .map(|&id| u32::from(self.lives[id].hunger))
            .max()
            .unwrap_or(0);
        life.hunger
            .max((worst * rules().kin_permille / 1_000) as u8)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn island(necessity: bool) -> (World, Campaign) {
        let options = CampaignOptions {
            necessity,
            ..CampaignOptions::GAME
        };
        let mut world = World::new_campaign_with_options(42, 1_100, Difficulty::Gentle, options);
        let campaign = world.campaign.take().expect("daily campaign");
        (world, campaign)
    }

    #[test]
    fn a_fed_adult_feels_the_hunger_of_the_household_only_with_the_layer() {
        for on in [false, true] {
            let (_world, mut campaign) = island(on);
            let home = campaign.active_homes[0];
            let members = campaign.homes[home].members.clone();
            assert!(members.len() > 1);
            campaign.homes[home].coins = 1_000_000;
            campaign.lives[members[1]].hunger = 60;
            let felt = campaign.felt_hunger(members[0]);
            assert_eq!(felt, if on { 60 } else { 0 });
            assert_eq!(campaign.felt_hunger(members[1]), 60);
            // Someone else's household is not theirs to feel.
            let other = campaign.homes[campaign.active_homes[1]].members[0];
            assert_eq!(campaign.felt_hunger(other), 0);
        }
    }
}
