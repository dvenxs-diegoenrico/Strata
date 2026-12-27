//! Moments put in place by hand, so each answer can be compared with the act it stands for.
use super::*;

/// A followed adult and a neighbour's home with coin to spare.
fn scenario() -> (World, usize, usize) {
    let options = CampaignOptions {
        choices: true,
        ..CampaignOptions::GAME
    };
    let mut world = World::new_seeded_campaign(5, 1_100, Difficulty::Gentle, options);
    world.advance_day();
    let thief = *world
        .living
        .iter()
        .find(|&&id| (20..40).contains(&world.people[id].age(world.month)))
        .unwrap();
    world.follow(thief).unwrap();
    let campaign = world.campaign.as_ref().unwrap();
    let mine = campaign.lives[thief].household;
    let victim = *campaign
        .active_homes
        .iter()
        .find(|&&home| {
            home != mine
                && campaign.homes[home].town == campaign.homes[mine].town
                && campaign.homes[home].coins >= 3_000
        })
        .unwrap();
    (world, thief, victim)
}

fn hold(world: &mut World, thief: usize, victim: usize, noticed: bool, usual: usize) {
    let campaign = world.campaign.as_mut().unwrap();
    campaign.moments.waiting.push(Moment {
        person: thief,
        usual,
        about: About::Theft { victim, noticed },
    });
}

/// What a theft can touch: every home's coin, the treasuries and the thief's name.
fn state(world: &World, thief: usize) -> (Vec<u64>, [u64; MAX_TOWNS], [i8; 2]) {
    let campaign = world.campaign.as_ref().unwrap();
    (
        campaign.homes.iter().map(|home| home.coins).collect(),
        campaign.treasury,
        campaign.standing(thief),
    )
}

fn opinion(world: &World, of: usize, about: usize) -> i8 {
    let opinions = &world.campaign.as_ref().unwrap().lives[of].opinions;
    opinions
        .iter()
        .find(|(id, _)| *id == about)
        .map_or(0, |(_, value)| *value)
}

#[test]
fn the_same_theft_leaves_the_same_state() {
    for noticed in [false, true] {
        let (mut resident, thief, victim) = scenario();
        let before = state(&resident, thief);
        let mut campaign = resident.campaign.take().unwrap();
        campaign
            .steal(&resident, thief, victim, noticed, None)
            .unwrap();
        resident.campaign = Some(campaign);
        assert_ne!(state(&resident, thief), before);

        let (mut asked, ..) = scenario();
        hold(&mut asked, thief, victim, noticed, LEAVE);
        asked.answer(thief, Some(STEAL)).unwrap();
        assert_eq!(state(&asked, thief), state(&resident, thief));

        // The crime hangs from the choice, and gossip hears of it with the next day's.
        let campaign = asked.campaign.as_ref().unwrap();
        let crime = campaign
            .events()
            .rfind(|e| e.kind == EventKind::Crime)
            .unwrap();
        let cause = campaign.event(crime.cause.unwrap()).unwrap();
        assert_eq!((cause.kind, cause.actors[0]), (EventKind::Choice, thief));
        assert_eq!(campaign.moments.offences.len(), 1);
    }
}

#[test]
fn letting_a_day_pass_lets_the_character_decide() {
    for (usual, thefts) in [(STEAL, 1), (LEAVE, 0)] {
        let (mut world, thief, victim) = scenario();
        hold(&mut world, thief, victim, false, usual);
        assert!(world.moment(thief).is_some() && world.waiting());
        world.advance_day();
        assert!(world.moment(thief).is_none());
        let campaign = world.campaign.as_ref().unwrap();
        let stolen = campaign
            .events()
            .filter(|e| e.kind == EventKind::Crime && e.actors[0] == thief)
            .count();
        assert_eq!(stolen, thefts);
    }
}

#[test]
fn warning_the_owner_is_remembered() {
    let (mut world, thief, victim) = scenario();
    let owner = world.campaign.as_ref().unwrap().homes[victim].members[0];
    let before = [opinion(&world, owner, thief), opinion(&world, thief, owner)];
    let coins = state(&world, thief).0;
    hold(&mut world, thief, victim, false, STEAL);
    world.answer(thief, Some(WARN)).unwrap();
    assert_eq!(opinion(&world, owner, thief), before[0] + 15);
    assert_eq!(opinion(&world, thief, owner), before[1] + 5);
    assert_eq!(state(&world, thief).0, coins, "nothing was taken");
}

#[test]
fn the_card_does_not_say_whether_the_watch_will_see() {
    let (mut seen, thief, victim) = scenario();
    let (mut unseen, ..) = scenario();
    hold(&mut seen, thief, victim, true, STEAL);
    hold(&mut unseen, thief, victim, false, LEAVE);
    assert_eq!(seen.moment(thief), unseen.moment(thief));
}

#[test]
fn another_life_does_not_answer_for_the_last() {
    let (mut world, thief, victim) = scenario();
    hold(&mut world, thief, victim, false, STEAL);
    let other = world
        .living
        .iter()
        .copied()
        .find(|&id| id != thief)
        .unwrap();
    world.follow(other).unwrap();
    assert!(world.moment(thief).is_none() && world.moment(other).is_none());
    assert!(world.answer(thief, Some(LEAVE)).is_err());
    world.advance_day();
    let campaign = world.campaign.as_ref().unwrap();
    assert!(campaign.moments.waiting.is_empty());
}
