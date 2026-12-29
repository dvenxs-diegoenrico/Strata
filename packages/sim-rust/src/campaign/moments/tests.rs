//! Moments put in place by hand, so each answer can be compared with the act it stands for.
use super::{matches::*, theft::*, *};

/// A followed adult and a neighbour's home with coin to spare.
pub(super) fn scenario() -> (World, usize, usize) {
    let options = CampaignOptions {
        choices: true,
        surprises: true,
        // Moments of a grown life that these tests do not put there would wait beside the ones they do.
        promotions: false,
        childhood: false,
        childhood_surprises: false,
        // The islands these tests were written on: couples without a house of their own, first
        // to leave where fields and houses have owners, would take the place of the home watched.
        holdings: false,
        posts: false,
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
pub(super) fn state(world: &World, thief: usize) -> (Vec<u64>, [u64; MAX_TOWNS], [i8; 2]) {
    let campaign = world.campaign.as_ref().unwrap();
    (
        campaign.homes.iter().map(|home| home.coins).collect(),
        campaign.treasury,
        campaign.standing(thief),
    )
}

pub(super) fn opinion(world: &World, of: usize, about: usize) -> i8 {
    world.campaign.as_ref().unwrap().opinion_of(of, about)
}

/// A rising that has just begun.
pub(super) fn rising(organizer: usize, event: usize) -> Rebellion {
    Rebellion {
        organizer,
        since_day: 0,
        rounds: 0,
        momentum: 0,
        event,
    }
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
fn printing_a_game_does_not_say_whether_the_watch_will_see() {
    let printed = [true, false].map(|noticed| {
        let (mut world, thief, victim) = scenario();
        hold(&mut world, thief, victim, noticed, LEAVE);
        format!("{:?}", world.campaign.unwrap().moments)
    });
    assert!(printed[0].contains("Theft"));
    assert_eq!(printed[0], printed[1]);
}

#[test]
fn nobody_gossips_for_a_victim_who_died_since() {
    for dies in [false, true] {
        let (mut world, thief, victim) = scenario();
        let owner = world.campaign.as_ref().unwrap().homes[victim].members[0];
        hold(&mut world, thief, victim, true, LEAVE);
        world.answer(thief, Some(STEAL)).unwrap();
        let mut campaign = world.campaign.take().unwrap();
        if dies {
            campaign.die(&mut world, owner, DeathCause::Accident, None);
        }
        let heard = campaign.weekly_crime(&mut world);
        let told = heard.iter().any(|offence| offence.victim == owner);
        assert_eq!(told, !dies);
        assert!(campaign.moments.offences.is_empty());
    }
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

/// A followed single adult and a match for them, both alive in one town.
fn couple() -> (World, usize, usize) {
    let (mut world, ..) = scenario();
    let single = |world: &World, female: bool| {
        world.living.iter().copied().find(|&id| {
            let person = &world.people[id];
            person.town == 0
                && person.female == female
                && person.partner.is_none()
                && (18..40).contains(&person.age(world.month))
        })
    };
    let (groom, bride) = (
        single(&world, false).unwrap(),
        single(&world, true).unwrap(),
    );
    world.follow(groom).unwrap();
    (world, groom, bride)
}

fn propose(world: &mut World, person: usize, other: usize, usual: usize) {
    let campaign = world.campaign.as_mut().unwrap();
    campaign.moments.waiting.push(Moment {
        person,
        usual,
        about: About::Match { other },
    });
}

#[test]
fn marrying_through_an_answer_equals_marrying_alone() {
    let (mut alone, groom, bride) = couple();
    let mut campaign = alone.campaign.take().unwrap();
    campaign.marry(&mut alone, groom, bride, None);
    alone.campaign = Some(campaign);
    for answer in [Some(MARRY), None] {
        let (mut asked, ..) = couple();
        propose(&mut asked, groom, bride, MARRY);
        asked.answer(groom, answer).unwrap();
        assert_eq!(state(&asked, groom), state(&alone, groom));
        let pair = |world: &World| [groom, bride].map(|id| world.people[id].partner);
        assert_eq!(pair(&asked), pair(&alone));
        let homes = |world: &World| {
            let campaign = world.campaign.as_ref().unwrap();
            [groom, bride].map(|id| campaign.lives[id].household)
        };
        assert_eq!(homes(&asked), homes(&alone));
    }
}

#[test]
fn a_death_withdraws_the_moment() {
    let (mut world, groom, bride) = couple();
    propose(&mut world, groom, bride, MARRY);
    assert!(world.moment(groom).is_some());
    let kill = |world: &mut World, id: usize| {
        let mut campaign = world.campaign.take().unwrap();
        campaign.die(world, id, DeathCause::Accident, None);
        world.campaign = Some(campaign);
    };
    kill(&mut world, bride);
    assert!(world.moment(groom).is_none());
    assert_eq!(
        world.answer(groom, Some(MARRY)),
        Err("Esa boda ya no puede ser.")
    );
    world.advance_day();
    let campaign = world.campaign.as_ref().unwrap();
    let last = campaign
        .events()
        .rfind(|e| e.kind == EventKind::Choice)
        .unwrap();
    assert!(last.text.contains("ya no puede ser"), "{}", last.text);
    assert!(campaign.moments.waiting.is_empty());

    let other = world.living.iter().copied().find(|&id| {
        let person = &world.people[id];
        person.town == 0 && person.female && person.partner.is_none() && person.age(0) >= 18
    });
    propose(&mut world, groom, other.unwrap(), MARRY);
    kill(&mut world, groom);
    assert!(world.moment(groom).is_none() && !world.waiting());
    for _ in 0..60 {
        world.advance_day();
    }
    assert!(world.people[other.unwrap()].partner != Some(groom));
}

#[test]
fn a_refusal_is_held_against_you() {
    let (mut world, groom, bride) = couple();
    let before = opinion(&world, bride, groom);
    propose(&mut world, groom, bride, MARRY);
    world.answer(groom, Some(REFUSE)).unwrap();
    assert_eq!(opinion(&world, bride, groom), before - 20);
    let campaign = world.campaign.as_ref().unwrap();
    assert!(!campaign.moments.may_match(bride, groom));
    assert!(campaign.moments.free_to_match(groom, campaign.day));

    let (mut world, groom, bride) = couple();
    propose(&mut world, groom, bride, MARRY);
    world.answer(groom, Some(WAIT)).unwrap();
    let campaign = world.campaign.as_ref().unwrap();
    for id in [groom, bride] {
        assert!(!campaign.moments.free_to_match(id, campaign.day + 167));
        assert!(campaign.moments.free_to_match(id, campaign.day + 168));
    }
}

/// The cause of the last choice told.
fn cause(world: &World) -> Option<usize> {
    let campaign = world.campaign.as_ref().unwrap();
    let mut events = campaign.events.iter().rev();
    let last = events.find(|event| event.kind == EventKind::Choice);
    last.unwrap().cause
}

#[test]
fn a_choice_is_blamed_on_hunger_only_while_it_lasts() {
    for hungry in [true, false] {
        for option in [STEAL, LEAVE, WARN] {
            let (mut world, thief, victim) = scenario();
            let life = &mut world.campaign.as_mut().unwrap().lives[thief];
            // The event of an old hunger stays noted when the person eats again.
            life.hunger_cause = Some(0);
            life.hunger = if hungry { 30 } else { 0 };
            hold(&mut world, thief, victim, false, LEAVE);
            world.answer(thief, Some(option)).unwrap();
            assert_eq!(cause(&world), hungry.then_some(0), "{option}");
        }
    }
}

#[test]
fn hunger_is_no_reason_to_refuse_a_match() {
    let (mut world, person, _) = scenario();
    let single = |world: &World, id: usize| world.people[id].partner.is_none();
    let person = [person]
        .into_iter()
        .chain(world.living.iter().copied())
        .find(|&id| single(&world, id) && world.people[id].age(world.month) >= 18)
        .unwrap();
    let other = *world
        .living
        .iter()
        .find(|&&id| {
            id != person
                && single(&world, id)
                && world.people[id].town == world.people[person].town
                && world.people[id].age(world.month) >= 18
        })
        .unwrap();
    world.follow(person).unwrap();
    let campaign = world.campaign.as_mut().unwrap();
    campaign.lives[person].hunger = 30;
    campaign.lives[person].hunger_cause = Some(0);
    campaign.moments.waiting.push(Moment {
        person,
        usual: MARRY,
        about: About::Match { other },
    });
    world.answer(person, Some(REFUSE)).unwrap();
    assert_eq!(cause(&world), None);
}

/// Residents marry before the month's guardians are found; the followed life, after.
#[test]
fn a_child_is_not_left_alone_by_a_late_wedding() {
    for surprises in [true, false] {
        let (mut world, person, _) = scenario();
        let town = world.people[person].town;
        let others = world.residents(town).filter(|&id| id != person);
        let [other, child] = others.take(2).collect::<Vec<_>>()[..] else {
            panic!("an empty town");
        };
        world.people[person].partner = None;
        world.people[other].partner = None;
        world.people[child].born = world.month as i32 - 5 * 12;
        world.people[child].parents = Some([person, person]);
        let campaign = world.campaign.as_mut().unwrap();
        campaign.surprises_on = surprises;
        let home = campaign.new_home(town);
        campaign.move_home(person, home);
        campaign.move_home(child, home);
        campaign.moments.waiting.push(Moment {
            person,
            usual: MARRY,
            about: About::Match { other },
        });
        world.answer(person, None).unwrap();
        let lives = &world.campaign.as_ref().unwrap().lives;
        let together = lives[child].household == lives[person].household;
        assert_eq!(together, surprises);
    }
}

#[test]
fn only_the_head_of_a_home_and_their_partner_speak_for_it() {
    let (mut world, first, _) = scenario();
    let mut campaign = world.campaign.take().unwrap();
    let home = campaign.lives[first].household;
    let mine = campaign.homes[home].members.clone();
    let other = *world.living.iter().find(|id| !mine.contains(id)).unwrap();
    // The one followed is put at the head of the home, then second in it.
    campaign.homes[home].members = vec![first, other];
    campaign.lives[other].household = home;
    assert_eq!(campaign.seat_in(&world, home), Some(first));
    campaign.homes[home].members = vec![other, first];
    world.people[other].partner = None;
    assert_eq!(campaign.seat_in(&world, home), None);
    world.people[other].partner = Some(first);
    assert_eq!(campaign.seat_in(&world, home), Some(first));
    let month = world.month;
    world.month = 0;
    world.people[first].born = -15 * 12;
    assert_eq!(campaign.seat_in(&world, home), None);
    world.month = month;
}
