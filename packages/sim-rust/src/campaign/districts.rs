//! Districts (`data/world/districts.json`). A town and the towns chartered out of it are one
//! district (`Campaign::district`). Charters split a town in two and every rule that counted
//! towns then counted double: twelve towns are 66 pairs that can go to war where five were 10,
//! each town rolled its own fire, epidemic and flood whatever its size, and a new town's first
//! ruler began from the trait's default laws and had its council vote them all again.
//!
//! With this layer:
//! - towns of one district never declare war on each other, and only the mother town declares
//!   wars at all;
//! - the yearly chance of a fire, an epidemic or a flood in a town is the base chance times its
//!   share of the district's people, so the district as a whole suffers as one town did;
//! - a blight strikes the whole district the same day;
//! - a new town's first ruler keeps the laws its mother town has that day.
//!
//! No dice of its own: it only scales chances other layers roll. Switched on per game
//! (`CampaignOptions::districts`, layout-2 extra flag 23, needs charters), so saves made with
//! charters alone replay as they did.
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Rules {
    #[serde(default)]
    note: String,
    peace_within: bool,
    daughters_declare_war: bool,
    hazards_by_share: bool,
    shared_blight: bool,
    inherit_laws: bool,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules =
            serde_json::from_str(include_str!("../../../../data/world/districts.json"))
                .expect("Strata districts data");
        let _ = &rules.note;
        rules
    })
}

impl Campaign {
    pub fn districts_enabled(&self) -> bool {
        self.districts_on
    }

    /// The towns of `town`'s district, mother town first.
    pub fn district_towns(&self, town: usize) -> Vec<usize> {
        let head = self.district(town);
        (0..self.town_count)
            .filter(|&other| self.district(other) == head)
            .collect()
    }

    /// True when the two towns may never go to war: one district, with the layer on.
    pub(super) fn district_peace(&self, a: usize, b: usize) -> bool {
        self.districts_on && rules().peace_within && self.district(a) == self.district(b)
    }

    /// Only a mother town declares wars with the layer on.
    pub(super) fn may_declare_war(&self, town: usize) -> bool {
        !self.districts_on || rules().daughters_declare_war || self.town_parent[town].is_none()
    }

    /// Each town's share of its district's people, in permille: what its yearly hazard chances
    /// are multiplied by. 1 000 for every town with the layer off or in a district of one.
    pub(super) fn hazard_shares(&self, world: &World) -> [u64; MAX_TOWNS] {
        let mut shares = [1_000; MAX_TOWNS];
        if !self.districts_on || !rules().hazards_by_share {
            return shares;
        }
        let mut people = [0_u64; MAX_TOWNS];
        for town in 0..self.town_count {
            people[self.district(town)] += u64::from(world.towns[town].population);
        }
        for (town, share) in shares.iter_mut().enumerate().take(self.town_count) {
            let mine = u64::from(world.towns[town].population) * 1_000;
            // An empty district keeps the whole chance; nobody is there to suffer it.
            *share = mine
                .checked_div(people[self.district(town)])
                .unwrap_or(1_000);
        }
        shares
    }

    /// The town whose blight `town` suffers: its mother town with the layer on, itself otherwise.
    pub(super) fn blight_town(&self, town: usize) -> usize {
        if self.districts_on && rules().shared_blight {
            self.district(town)
        } else {
            town
        }
    }

    /// The laws a town's first ruler starts with: the mother town's that day, if the layer is on
    /// and the mother town has a ruler.
    pub(super) fn inherited_laws(&self, town: usize) -> Option<[u8; council::STATUTE_COUNT]> {
        if !self.districts_on || !rules().inherit_laws {
            return None;
        }
        let parent = self.town_parent[town]?;
        self.seat(parent).map(|seat| seat.laws)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::demo_world::TOWN_COUNT;

    fn world(districts: bool) -> World {
        let options = CampaignOptions {
            charters: true,
            districts,
            ..CampaignOptions::GAME
        };
        let mut world = World::new_seeded_campaign(42, 1_100, Difficulty::Gentle, options);
        while world.town_count() == TOWN_COUNT && !world.finished() {
            world.advance_day();
        }
        world
    }

    #[test]
    fn hazard_shares_add_up_to_one_town_per_district() {
        let world = world(true);
        let campaign = world.campaign().unwrap();
        assert!(campaign.town_count > TOWN_COUNT);
        let shares = campaign.hazard_shares(&world);
        for head in 0..TOWN_COUNT {
            let towns = campaign.district_towns(head);
            let sum: u64 = towns.iter().map(|&town| shares[town]).sum();
            // Integer division loses less than one permille per town.
            assert!(
                (1_000 - towns.len() as u64..=1_000).contains(&sum),
                "district {head}: {sum}"
            );
        }
        let daughter = TOWN_COUNT;
        assert!(shares[daughter] > 0 && shares[daughter] < 1_000);
        assert!(!campaign.may_declare_war(daughter));
        assert!(campaign.district_peace(daughter, campaign.district(daughter)));
    }

    #[test]
    fn without_the_layer_every_town_keeps_its_whole_chance() {
        let world = world(false);
        let campaign = world.campaign().unwrap();
        assert!(campaign.town_count > TOWN_COUNT);
        assert_eq!(campaign.hazard_shares(&world), [1_000; MAX_TOWNS]);
        assert!(campaign.may_declare_war(TOWN_COUNT));
        assert_eq!(campaign.blight_town(TOWN_COUNT), TOWN_COUNT);
        assert!(campaign.inherited_laws(TOWN_COUNT).is_none());
    }
}
