//! Districts (`data/world/districts.json`). A town and the towns chartered out of it are one
//! district (`Campaign::district`). Charters split a town in two and every rule that counted
//! towns then counted double: twelve towns are 66 pairs that can go to war where five were 10,
//! each town rolled its own fire, epidemic and flood whatever its size, and a new town's first
//! ruler began from the trait's default laws and had its council vote them all again.
//!
//! With this layer:
//! - towns of one district never declare war on each other, and only the mother town declares
//!   wars at all;
//! - the yearly chance of a fire, an epidemic or a flood in a town of a district of several is
//!   the base chance times its people over a reference size, so the risk per head is the same
//!   as in a founding town;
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
    hazard_reference_people: u64,
    shared_blight: bool,
    inherit_laws: bool,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules =
            serde_json::from_str(include_str!("../../../../data/world/districts.json"))
                .expect("Strata districts data");
        assert!(
            rules.hazard_reference_people > 0,
            "districts data out of range"
        );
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

    /// What each town's yearly hazard chances are multiplied by, in permille: its people over the
    /// reference size, at most 1 000, for towns of a district of several; 1 000 with the layer off
    /// or for a town alone in its district. A share of the district's people was tried first and
    /// left chartered towns with half a founding town's risk per head or less.
    pub(super) fn hazard_shares(&self, world: &World) -> [u64; MAX_TOWNS] {
        let mut shares = [1_000; MAX_TOWNS];
        if !self.districts_on || !rules().hazards_by_share {
            return shares;
        }
        let reference = rules().hazard_reference_people;
        let mut towns = [0_u32; MAX_TOWNS];
        for town in 0..self.town_count {
            towns[self.district(town)] += 1;
        }
        for (town, share) in shares.iter_mut().enumerate().take(self.town_count) {
            // A town alone in its district is what it always was.
            if towns[self.district(town)] > 1 {
                let people = u64::from(world.towns[town].population);
                *share = (people * 1_000 / reference).min(1_000);
            }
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
    fn hazard_shares_follow_the_towns_people() {
        let world = world(true);
        let campaign = world.campaign().unwrap();
        assert!(campaign.town_count > TOWN_COUNT);
        let shares = campaign.hazard_shares(&world);
        for town in 0..campaign.town_count {
            let people = u64::from(world.towns[town].population);
            let expected = if campaign.district_towns(town).len() > 1 {
                (people * 1_000 / 500).min(1_000)
            } else {
                1_000
            };
            assert_eq!(shares[town], expected, "town {town} of {people}");
        }
        let daughter = TOWN_COUNT;
        assert!(shares[daughter] > 0 && shares[daughter] <= 1_000);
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
