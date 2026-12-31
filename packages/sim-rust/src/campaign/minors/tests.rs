//! Why a child takes something, and what a theft moves. Each reason is put in place by hand.
use super::rules::CHANCE_OF;
use super::*;

mod reasons;
mod week;

fn island(options: CampaignOptions) -> World {
    let options = CampaignOptions {
        state: true,
        justice: true,
        rumors: true,
        minors: true,
        ..options
    };
    World::new_seeded_campaign(5, 1_100, Difficulty::Gentle, options)
}

/// Half the homes rich and half poor, and nobody with any scruple; every child who can steal does.
fn unequal() -> (World, Campaign) {
    let mut world = island(CampaignOptions::NONE);
    let mut campaign = world.campaign.take().unwrap();
    for (i, id) in campaign.active_homes.clone().into_iter().enumerate() {
        campaign.homes[id].coins = if i % 2 == 0 { 50_000 } else { 100 };
    }
    let everybody: Vec<usize> = world.living.clone();
    scruples(&mut campaign, &everybody, 0);
    campaign.minors.chances = [CHANCE_OF; 6];
    (world, campaign)
}

fn scruples(campaign: &mut Campaign, people: &[usize], value: u8) {
    for &id in people {
        let life = &mut campaign.lives[id];
        (life.traits[1], life.traits[3]) = (value, value);
        (life.values[5], life.values[6]) = (value, value);
    }
}

/// The children's thefts of so many weeks, and nothing else.
fn weeks(world: &mut World, campaign: &mut Campaign, weeks: u32) -> Vec<Offence> {
    let mut offences = Vec::new();
    for _ in 0..weeks * DAYS_PER_WEEK {
        campaign.day += 1;
        offences.extend(campaign.weekly_young_thefts(world));
    }
    offences
}

/// A home with a child of 7 to 12, a small one and somebody grown; and two more children of the
/// town near the first one's age. Nobody is hungry, bold, upset or known to anybody.
struct Case {
    world: World,
    child: usize,
    small: usize,
    grown: usize,
    friends: [usize; 2],
}

fn case() -> Case {
    let mut world = island(CampaignOptions::NONE);
    let mut campaign = world.campaign.take().unwrap();
    for life in &mut campaign.lives {
        life.hunger = 0;
        life.traits[0] = 0;
        life.opinions.clear();
    }
    let age = |id: usize| world.people[id].age(0);
    let [child, small, grown] = (campaign.active_homes.iter())
        .find_map(|&home| {
            let one = |from: u32, to: u32| {
                let mut members = campaign.homes[home].members.iter().copied();
                members.find(|&id| (from..=to).contains(&age(id)))
            };
            Some([one(7, 12)?, one(0, 6)?, one(20, 60)?])
        })
        .unwrap();
    let friends: Vec<usize> = (world.living.iter().copied())
        .filter(|&id| {
            world.people[id].town == world.people[child].town
                && campaign.lives[id].household != campaign.lives[child].household
                && age(id) >= 7
                && age(id).abs_diff(age(child)) <= 3
        })
        .take(2)
        .collect();
    world.campaign = Some(campaign);
    Case {
        world,
        child,
        small,
        grown,
        friends: [friends[0], friends[1]],
    }
}

impl Case {
    fn campaign(&mut self) -> &mut Campaign {
        self.world.campaign.as_mut().unwrap()
    }

    fn reason(&self) -> Option<Reason> {
        let campaign = self.world.campaign().unwrap();
        campaign.reason_to_steal(&self.world, self.child)
    }

    fn sentence(&mut self, thief: usize, owner: usize) -> usize {
        let text = "sentencia".to_owned();
        (self.campaign()).event_add(EventKind::Justice, None, &[thief, owner], None, text)
    }

    /// A theft of this child for this reason, and its event.
    fn steal(&mut self, reason: Reason, noticed: bool) -> (Option<Offence>, Event) {
        let mut campaign = self.world.campaign.take().unwrap();
        let home = campaign.lives[self.friends[0]].household;
        campaign.homes[home].coins = 50_000;
        let offence = campaign.young_theft(&self.world, self.child, home, reason, noticed);
        let crime = offence.map(|offence| campaign.events[offence.crime].clone());
        self.world.campaign = Some(campaign);
        (offence, crime.unwrap())
    }
}
