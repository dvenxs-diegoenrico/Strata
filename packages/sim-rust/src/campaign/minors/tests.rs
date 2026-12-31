//! Why a child takes something, and what a theft moves. Each reason is put in place by hand.
use super::rules::CHANCE_OF;
use super::*;

mod file;
mod gossip;
mod hall;
mod judge;
mod readers;
mod reasons;
mod record;
mod sentence;
mod tales;
mod unjust;
mod week;
mod weighing;
mod work;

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
    case_on(CampaignOptions::NONE)
}

fn case_on(options: CampaignOptions) -> Case {
    let mut world = island(options);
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

    /// Makes somebody this old today.
    fn aged(&mut self, person: usize, years: u32) {
        let month = self.campaign().day / DAYS_PER_MONTH;
        self.world.people[person].born = month as i32 - 12 * years as i32;
    }

    /// The guards see this child try to take so many coins from the first friend's home, while
    /// their own has `coins`. Gives back the sentence and its event, checking that no coin is
    /// lost and that only a fine moves any.
    fn caught(&mut self, take: u64, coins: u64) -> (Sentence, Event) {
        let mut campaign = self.world.campaign.take().unwrap();
        let (child, town) = (self.child, self.world.people[self.child].town);
        let home = campaign.lives[child].household;
        let victim = campaign.lives[self.friends[0]].household;
        campaign.homes[victim].coins = 50_000;
        campaign.homes[home].coins = coins;
        let (total, chest) = (campaign.total_coins(), campaign.treasury[town]);
        let table = campaign.sentence_for(&self.world, child, town, take);
        // From 16 on it is an adult's theft, and has no file.
        let age = self.world.people[child].age(campaign.day / DAYS_PER_MONTH);
        let young = age < justice::adult_age();
        let attempt = justice::Attempt {
            thief: child,
            victim,
            noticed: true,
            cause: None,
            cap: take,
            who: self.world.people[child].name(child),
            why: String::new(),
            reason: young.then_some(Reason::Wanting),
        };
        let offence = campaign.commit(&self.world, attempt).unwrap();
        // What each age is given, unless there was somebody to judge.
        let judged = campaign.case_file(offence.crime).map(|file| {
            let judged = file.judged.as_ref().unwrap();
            assert!(judged.judge.is_some() || judged.sentence == table);
            judged.sentence
        });
        let sentence = judged.unwrap_or(table);
        let fine = sentence.fine();
        assert_eq!(campaign.homes[home].coins, coins - fine);
        assert_eq!(campaign.homes[victim].coins, 50_000);
        assert_eq!(campaign.treasury[town], chest + fine);
        assert_eq!(campaign.total_coins(), total);
        let crime = campaign.events[offence.crime].clone();
        assert!(campaign.was_foiled(&crime));
        let event = campaign.events[offence.crime + 1].clone();
        assert_eq!(event.actors, [child, self.owner(&campaign)]);
        self.world.campaign = Some(campaign);
        (sentence, event)
    }

    /// A day's bread for the child's home.
    fn bread(&self) -> u64 {
        let campaign = self.world.campaign().unwrap();
        let home = &campaign.homes[campaign.lives[self.child].household];
        let price = u64::from(campaign.markets[home.town].price);
        assert!(price > 0);
        price * home.members.len() as u64
    }

    fn owner(&self, campaign: &Campaign) -> usize {
        campaign.homes[campaign.lives[self.friends[0]].household].members[0]
    }

    fn record(&self) -> Option<Record> {
        let campaign = self.world.campaign().unwrap();
        campaign.record_of(self.child).cloned()
    }

    /// What the end of a day does with the records, and nothing else of it.
    fn evening(&mut self) {
        let mut campaign = self.world.campaign.take().unwrap();
        campaign.close_records(&self.world);
        self.world.campaign = Some(campaign);
    }

    /// Everybody of a home, or only one of them, in another town.
    fn moved(&mut self, people: &[usize]) {
        for &id in people {
            let town = &mut self.world.people[id].town;
            *town = (*town + 1) % 5;
        }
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

/// A child of 13 who owes two weeks to somebody whose weekly day is another.
fn owing(options: CampaignOptions) -> (Case, usize, usize) {
    let mut case = case_on(options);
    case.aged(case.child, 13);
    let owner = case.owner(case.world.campaign().unwrap());
    let child = case.child;
    let (_, event) = case.caught(20, 0);
    let campaign = case.campaign();
    campaign.lives[child].offset = 3;
    campaign.lives[owner].offset = 5;
    assert_eq!(campaign.record_of(child).unwrap().owed, Some((owner, 2)));
    (case, owner, event.id)
}

fn justice_of(case: &Case, child: usize) -> Vec<Event> {
    let events = case.world.campaign().unwrap().events();
    events
        .filter(|event| event.kind == EventKind::Justice && event.actors[0] == child)
        .cloned()
        .collect()
}
