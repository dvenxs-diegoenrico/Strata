//! Appraisal, on situations built by hand: who an event reaches and what it stirs in them. The rest is
//! in `tests/`: whom they blame (`blame.rs`, `guilt.rs`), whom the news does not reach (`news.rs`), what
//! they keep of it (`memory.rs`, `kept.rs`, `repeats.rs`, `wounds.rs`) and think of others
//! (`opinions.rs`), how it changes them (`bends.rs`), what it does to their weeks (`stress.rs`), what
//! breaks them (`crises.rs`, `breaks.rs`, `vows.rs`, `endings.rs`, `scars.rs`), how they mourn
//! (`mourning.rs`, `years.rs`, `extremes.rs`, `worst.rs`, `company.rs`), what property and debts do
//! (`property.rs`, `debts.rs`), what weighs most of love, betrayal and achievement (`loves.rs`,
//! `tempers.rs`, `betrayal.rs`, `deeds.rs`, `weight.rs`), what a day of remembrance stirs
//! (`anniversary*.rs`), what work under a boss does (`work*.rs`), which events are good or bad news (`tones.rs`),
//! what a page says of all of it (`view.rs`, `page.rs`, `about.rs`, `robbed.rs`, `again.rs`,
//! `lately.rs`), that a day which waits for an answer is judged once (`waits.rs`) and what the digest of a world sees (`digest.rs`).
use super::appraise::Appraised;
use super::*;

mod about;
mod again;
mod anniversary;
mod anniversary_limits;
mod anniversary_page;
mod anniversary_wear;
mod bends;
mod betrayal;
mod blame;
mod breaks;
mod company;
mod crises;
mod debts;
mod deeds;
mod digest;
mod endings;
mod extremes;
mod guilt;
mod kept;
mod lately;
mod loves;
mod memory;
mod mourning;
mod news;
mod opinions;
mod page;
mod property;
mod repeats;
mod robbed;
mod scars;
mod shelter;
mod stress;
mod table;
mod table_case;
mod table_page;
mod table_years;
mod tempers;
mod tones;
mod view;
mod vows;
mod waits;
mod weight;
mod work;
mod work_home;
mod work_page;
mod workshops;
mod worst;
mod wounds;
mod years;

const ON: CampaignOptions = CampaignOptions {
    psyche: true,
    ..CampaignOptions::GAME
};

/// Founders with no past: neutral characters, no opinions, nothing left to appraise.
fn island(founders: u32) -> World {
    let mut world = World::new_seeded_campaign(5, founders, Difficulty::Gentle, ON);
    let campaign = world.campaign.as_mut().unwrap();
    for life in &mut campaign.lives {
        life.traits = [50; 7];
        life.opinions.clear();
    }
    for mind in &mut campaign.psyche.minds {
        mind.born = [128; 12];
        mind.character = [128; 12];
    }
    campaign.psyche.seen = campaign.events.len();
    world
}

fn campaign(world: &mut World) -> &mut Campaign {
    world.campaign.as_mut().unwrap()
}

/// Runs `act` with the campaign apart from its world, as a day does.
fn with<T>(world: &mut World, act: impl FnOnce(&mut Campaign, &mut World) -> T) -> T {
    let mut campaign = world.campaign.take().unwrap();
    let result = act(&mut campaign, world);
    world.campaign = Some(campaign);
    result
}

fn mind(world: &World, person: usize) -> &Mind {
    world.campaign().unwrap().mind(person).unwrap()
}

fn aged(world: &mut World, person: usize, years: i32) {
    world.people[person].born = -years * 12;
}

fn day_ends(world: &mut World) {
    with(world, |campaign, world| {
        // The tests set opinions by hand.
        campaign.psyche.note_all(&campaign.lives);
        campaign.psyche_day(world);
    });
}

fn tell(world: &mut World, kind: EventKind, town: usize, actors: &[usize]) -> usize {
    campaign(world).event_add(kind, Some(town), actors, None, String::new())
}

fn dies(world: &mut World, person: usize, cause: DeathCause, event: Option<usize>) -> usize {
    with(world, |campaign, world| {
        campaign.die(world, person, cause, event);
        campaign.events.len() - 1
    })
}

fn judged(world: &World, event: usize, person: usize) -> Option<Appraised> {
    world
        .campaign()
        .unwrap()
        .appraise(world, event)
        .into_iter()
        .find(|judgement| judgement.person == person)
}

fn feels(world: &World, person: usize, feeling: Feeling) -> u8 {
    world.campaign().unwrap().mind(person).unwrap().feelings[feeling as usize]
}

fn is(world: &World, person: usize, disposition: Disposition) -> u8 {
    world.campaign().unwrap().mind(person).unwrap().character[disposition as usize]
}

fn make(world: &mut World, person: usize, disposition: Disposition, level: u8) {
    campaign(world).psyche.minds[person].character[disposition as usize] = level;
}

/// One person from each of `count` different households of a town.
fn neighbours(world: &World, town: usize, count: usize) -> Vec<usize> {
    let campaign = world.campaign().unwrap();
    let mut homes = std::collections::BTreeSet::new();
    let found: Vec<usize> = world
        .living
        .iter()
        .copied()
        .filter(|&id| world.people[id].town == town && homes.insert(campaign.lives[id].household))
        .take(count)
        .collect();
    assert_eq!(found.len(), count);
    found
}

fn housemate(world: &World, person: usize) -> usize {
    let campaign = world.campaign().unwrap();
    *campaign.homes[campaign.lives[person].household]
        .members
        .iter()
        .find(|&&member| member != person)
        .unwrap()
}

fn seat(world: &mut World, town: usize, ruler: usize) {
    with(world, |campaign, world| {
        campaign.install(world, town, ruler, 500, "", None);
        campaign.psyche.seen = campaign.events.len();
    });
}

#[test]
fn a_death_grieves_the_household_more_than_the_street() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 5);
    let [dead, child, friend, rival, stranger] = people[..] else {
        unreachable!()
    };
    let widow = housemate(&world, dead);
    let far = neighbours(&world, 1, 2);
    let (partner, foreigner) = (far[0], far[1]);
    campaign(&mut world).lives[dead].children.push(child);
    world.people[child].parents = Some([dead, widow]);
    world.people[dead].partner = Some(partner);
    campaign(&mut world).lives[friend].opinions = vec![(dead, 60)];
    campaign(&mut world).lives[rival].opinions = vec![(dead, -60)];
    dies(&mut world, dead, DeathCause::OldAge, None);
    day_ends(&mut world);
    assert_eq!(feels(&world, widow, Feeling::Grief), 160);
    assert_eq!(feels(&world, child, Feeling::Grief), 120);
    assert_eq!(feels(&world, partner, Feeling::Grief), 120, "in any town");
    assert_eq!(feels(&world, friend, Feeling::Grief), 80);
    assert_eq!(feels(&world, rival, Feeling::Joy), 30);
    assert_eq!(feels(&world, rival, Feeling::Grief), 0);
    assert_eq!(feels(&world, stranger, Feeling::Grief), 0);
    assert_eq!(feels(&world, stranger, Feeling::Fear), 3);
    let campaign = world.campaign().unwrap();
    assert_eq!(campaign.mind(foreigner).unwrap().feelings, [0; 10]);
    assert_eq!(campaign.mind(dead).unwrap().feelings, [0; 10]);
}

#[test]
fn an_opinion_scales_the_grief_of_a_home_and_nerves_scale_every_feeling() {
    let mut world = island(1_100);
    let dead = neighbours(&world, 0, 1)[0];
    let home = world.campaign().unwrap().lives[dead].household;
    let members = world.campaign().unwrap().homes[home].members.clone();
    let [cold, anxious, calm] = members[1..] else {
        panic!("a home of four")
    };
    campaign(&mut world).lives[cold].opinions = vec![(dead, -75)];
    campaign(&mut world).lives[anxious].traits[4] = 80;
    campaign(&mut world).lives[calm].traits[4] = 20;
    dies(&mut world, dead, DeathCause::OldAge, None);
    day_ends(&mut world);
    assert_eq!(feels(&world, cold, Feeling::Grief), 40);
    assert_eq!(feels(&world, anxious, Feeling::Grief), 208);
    assert_eq!(feels(&world, calm, Feeling::Grief), 112);
}

#[test]
fn the_third_loss_is_duller_than_the_first() {
    let mut world = island(1_100);
    let person = neighbours(&world, 0, 1)[0];
    let mate = housemate(&world, person);
    for (own, home) in [(60, 40), (48, 32), (36, 24), (24, 16), (24, 16)] {
        campaign(&mut world).psyche.minds[person].feelings = [0; 10];
        campaign(&mut world).psyche.minds[mate].feelings = [0; 10];
        tell(&mut world, EventKind::Illness, 0, &[person]);
        day_ends(&mut world);
        assert_eq!(feels(&world, person, Feeling::Fear), own);
        assert_eq!(feels(&world, mate, Feeling::Fear), home);
    }
    // Used to being ill oneself is not used to a sick home.
    campaign(&mut world).psyche.minds[person].feelings = [0; 10];
    tell(&mut world, EventKind::Illness, 0, &[mate]);
    day_ends(&mut world);
    assert_eq!(feels(&world, person, Feeling::Fear), 40);
}

#[test]
fn a_promotion_and_a_fall_feel_opposite() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 3);
    let [risen, fallen, retired] = people[..] else {
        unreachable!()
    };
    for (person, tone) in [(risen, 1), (fallen, -1)] {
        let event = tell(&mut world, EventKind::Career, 0, &[person]);
        campaign(&mut world).psyche_tone(event, tone);
    }
    let retirement = tell(&mut world, EventKind::Career, 0, &[retired]);
    assert!(world
        .campaign()
        .unwrap()
        .appraise(&world, retirement)
        .is_empty());
    day_ends(&mut world);
    assert_eq!(feels(&world, risen, Feeling::Joy), 110);
    assert_eq!(feels(&world, risen, Feeling::Shame), 0);
    assert_eq!(feels(&world, fallen, Feeling::Joy), 0);
    assert_eq!(feels(&world, fallen, Feeling::Shame), 120);
}

#[test]
fn both_sides_of_a_wedding_and_of_a_bond_are_reached() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 2);
    let (one, other) = (people[0], people[1]);
    let wedding = tell(&mut world, EventKind::Marriage, 0, &[one, other]);
    let quarrel = tell(&mut world, EventKind::Bond, 0, &[one, other]);
    campaign(&mut world).psyche_tone(quarrel, -1);
    for (person, peer) in [(one, other), (other, one)] {
        assert_eq!(judged(&world, wedding, person).unwrap().amount, 110);
        assert_eq!(
            judged(&world, wedding, housemate(&world, person))
                .unwrap()
                .amount,
            40
        );
        let judgement = judged(&world, quarrel, person).unwrap();
        assert_eq!(judgement.feeling, Feeling::Anger);
        assert_eq!(judgement.blame, Blame::Person(peer));
    }
}
