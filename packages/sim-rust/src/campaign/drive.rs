//! Drive (`data/world/drive.json`). Want of comfort used to push people into their weeks, most of
//! all to treat themselves at the market, and that is where the coin of full purses comes back to
//! the rest of the town. So whatever made life better (bread from an oven, a warm house) kept the
//! well-off at home, their coin stayed with them, and the median household ended up poorer.
//!
//! With this layer comfort lifts the mood (which weighs a little, as it did) and nothing else. Need
//! sends people to work: hunger, as before, and how few days of bread their home's coin would buy.
//! A full purse sends them to market. Their values and temper weigh as they did.
//!
//! No dice of its own: it reads the ones the choice already throws. No coin moved. Switched on
//! per game (`CampaignOptions::drive`, bit 9 of the save's second flag word).
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Rules {
    #[serde(default)]
    note: String,
    /// The days of bread a home's coin must buy for it to feel half as much at ease as it can.
    half_days: u32,
    /// The ease (0-255) a full purse comes near to: past it, ambition and temper decide.
    most_ease: u8,
    /// How little (0-255) a home with an empty purse wants a treat at the market. A full purse
    /// wants it as much as someone with no comfort at all.
    poor_restraint: u8,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules = serde_json::from_str(include_str!("../../../../data/world/drive.json"))
            .expect("Strata drive data");
        assert!(
            rules.half_days > 0 && rules.most_ease > 0,
            "drive data out of range"
        );
        let _ = &rules.note;
        rules
    })
}

/// What takes the place of comfort (0-255) in the push towards an activity: how much at ease the
/// home is, or for a treat at the market how little coin it has to spare.
pub(super) fn instead(action: Activity, ease: u8) -> u8 {
    match action {
        Activity::Spend => {
            let (most, held) = (
                u32::from(rules().most_ease),
                u32::from(rules().poor_restraint),
            );
            (held * most.saturating_sub(u32::from(ease)) / most) as u8
        }
        _ => ease,
    }
}

impl Campaign {
    pub fn drive_enabled(&self) -> bool {
        self.drive_on
    }

    /// How much at ease (0-255) a home is about its bread: nothing with an empty purse, half of
    /// `mostEase` when its coin buys `halfDays` days of it, and never quite all of it. `None`
    /// without the layer.
    pub(super) fn ease(&self, home: usize, town: usize) -> Option<u8> {
        if !self.drive_on {
            return None;
        }
        let home = &self.homes[home];
        let day = u64::from(self.markets[town].price.max(1)) * home.members.len().max(1) as u64;
        // What `halfDays` of bread cost, against what the home has: no division by a price first.
        let half = day * u64::from(rules().half_days);
        Some((home.coins * u64::from(rules().most_ease) / (home.coins + half)) as u8)
    }
}

#[cfg(test)]
mod tests {
    use super::people::choose;
    use super::*;

    /// What each of the island's adults picks with this comfort, all else and the dice the same.
    fn weeks(ease: Option<u8>, comfort: u8) -> Vec<Activity> {
        let mut world =
            World::new_seeded_campaign(42, 1_100, Difficulty::Gentle, CampaignOptions::GAME);
        let campaign = world.campaign.take().expect("daily campaign");
        let mut picked = Vec::new();
        for id in 0..world.people.len() {
            let stage = life().stage(world.people[id].age(0));
            if !verbs()[Activity::Work as usize].allows(stage) {
                continue;
            }
            let mut someone = campaign.lives[id].clone();
            someone.needs[3] = comfort;
            let rng = world.rng.stream("campaign.decisions").unwrap();
            picked.push(choose(
                &someone,
                stage,
                1_000,
                &[0; Activity::ALL.len()],
                ease,
                rng,
            ));
        }
        picked
    }

    #[test]
    fn comfort_changes_nobodys_week() {
        assert!(weeks(Some(45), 0).len() > 300);
        assert!(weeks(Some(45), 0) == weeks(Some(45), 255));
        // Without the layer it does: those at home in comfort stay away from the market, where
        // what a full purse spends is what the rest of the town earns.
        let treats = |comfort| {
            let weeks = weeks(None, comfort);
            weeks.iter().filter(|&&w| w == Activity::Spend).count()
        };
        assert!(treats(255) * 2 < treats(0));
    }

    #[test]
    fn an_empty_purse_presses_and_a_full_one_gives_ease() {
        let options = CampaignOptions {
            drive: true,
            ..CampaignOptions::GAME
        };
        let mut world = World::new_seeded_campaign(42, 1_100, Difficulty::Gentle, options);
        let mut campaign = world.campaign.take().expect("daily campaign");
        let home = campaign.active_homes[0];
        let price = u64::from(campaign.markets[0].price);
        let days = |campaign: &mut Campaign, days: u64| {
            campaign.homes[home].coins = days * price * campaign.homes[home].members.len() as u64;
            campaign.ease(home, 0).unwrap()
        };
        assert_eq!(days(&mut campaign, 0), 0);
        let half = u64::from(rules().half_days);
        let most = rules().most_ease;
        assert_eq!(days(&mut campaign, half), most / 2);
        let rich = days(&mut campaign, half * 1_000);
        assert!(rich < most && rich + 2 > most, "{rich} of {most}");
        // Good bread and a warm house are not coin: they do not count.
        campaign.drive_on = false;
        assert_eq!(campaign.ease(home, 0), None);
    }

    #[test]
    fn need_sends_people_to_the_fields_and_a_full_purse_to_market() {
        let most = rules().most_ease;
        let count = |ease, kinds: &[Activity]| {
            let weeks = weeks(Some(ease), 73);
            weeks.iter().filter(|week| kinds.contains(week)).count()
        };
        let toil = |ease| count(ease, &[Activity::Work, Activity::Thrift]);
        let treat = |ease| count(ease, &[Activity::Spend]);
        assert!(toil(0) * 2 > toil(most) * 3, "{} {}", toil(0), toil(most));
        assert!(
            treat(most) * 2 > treat(0) * 3,
            "{} {}",
            treat(0),
            treat(most)
        );
    }
}
