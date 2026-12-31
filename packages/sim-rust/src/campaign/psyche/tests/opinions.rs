//! What people think of each other, and why.
use std::collections::BTreeSet;

use super::memory::on_the_day_of;
use super::*;

/// The guards punish a thief, and the robbed learn who it was.
fn caught(world: &mut World, thief: usize, victim: usize) -> usize {
    let crime = tell(world, EventKind::Crime, 0, &[thief, victim]);
    let campaign = campaign(world);
    let sentence = campaign.event_add(
        EventKind::Justice,
        Some(0),
        &[thief, victim],
        Some(crime),
        String::new(),
    );
    campaign.psyche_tone(sentence, -1);
    sentence
}

fn thinks(world: &World, person: usize, of: usize) -> Option<i8> {
    world.campaign().unwrap().opinion(person, of)
}

fn reason(world: &World, person: usize, of: usize) -> Option<usize> {
    world.campaign().unwrap().opinion_reason(person, of)
}

/// Two thieves are two grudges, each with its own reason; the same one again is the same grudge.
#[test]
fn each_thief_is_remembered_apart() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 3);
    let [first, second, victim] = people[..] else {
        unreachable!()
    };
    make(&mut world, victim, Disposition::Pride, 255);
    // Nerves enough for the third to be worth remembering.
    campaign(&mut world).lives[victim].traits[4] = 100;
    let sentences = [first, second, first].map(|thief| caught(&mut world, thief, victim));
    day_ends(&mut world);
    let grudges: Vec<(usize, Blame, u8)> = mind(&world, victim)
        .memories
        .iter()
        .filter(|memory| memory.kind == EventKind::Justice)
        .map(|memory| (memory.event, memory.blame, memory.weight))
        .collect();
    // 60, 48, and half of 36.
    let expected = [
        (sentences[0], Blame::Person(first), 78),
        (sentences[1], Blame::Person(second), 48),
    ];
    assert_eq!(grudges, expected);
    assert_eq!(reason(&world, victim, first), Some(sentences[0]));
    assert_eq!(reason(&world, victim, second), Some(sentences[1]));
}

#[test]
fn an_opinion_carries_its_reason() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 2);
    let (thief, victim) = (people[0], people[1]);
    make(&mut world, victim, Disposition::Pride, 255);
    let sentence = caught(&mut world, thief, victim);
    day_ends(&mut world);
    assert_eq!(thinks(&world, victim, thief), Some(-5));
    assert_eq!(reason(&world, victim, thief), Some(sentence));
    assert_eq!(reason(&world, thief, victim), None);
    assert_eq!(reason(&world, victim, victim), None);
    assert_eq!(reason(&world, usize::MAX, thief), None);
    // A lesser one of the kind moves the opinion and is not the reason; a greater one is.
    caught(&mut world, thief, victim);
    day_ends(&mut world);
    assert_eq!(thinks(&world, victim, thief), Some(-9));
    assert_eq!(reason(&world, victim, thief), Some(sentence));
    campaign(&mut world).lives[victim].traits[4] = 100;
    let quarrel = tell(&mut world, EventKind::Bond, 0, &[victim, thief]);
    campaign(&mut world).psyche_tone(quarrel, -1);
    day_ends(&mut world);
    assert_eq!(thinks(&world, victim, thief), Some(-16));
    assert_eq!(reason(&world, victim, thief), Some(quarrel));
}

#[test]
fn thanks_raise_an_opinion() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 2);
    let bond = tell(&mut world, EventKind::Bond, 0, &people);
    campaign(&mut world).psyche_tone(bond, 1);
    day_ends(&mut world);
    for (person, peer) in [(people[0], people[1]), (people[1], people[0])] {
        assert_eq!(thinks(&world, person, peer), Some(5));
        assert_eq!(reason(&world, person, peer), Some(bond));
    }
}

/// There is room for eight opinions, and a reason goes with its own.
#[test]
fn a_forgotten_opinion_takes_its_reason_along() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 11);
    let (thief, victim, second) = (people[0], people[1], people[2]);
    make(&mut world, victim, Disposition::Pride, 255);
    on_the_day_of(&mut world, victim);
    caught(&mut world, thief, victim);
    day_ends(&mut world);
    let others = people[3..10].iter().map(|&peer| (peer, 90));
    campaign(&mut world).lives[victim].opinions.extend(others);
    caught(&mut world, second, victim);
    day_ends(&mut world);
    assert_eq!(thinks(&world, victim, thief), None);
    assert_eq!(reason(&world, victim, thief), None);
    assert!(reason(&world, victim, second).is_some());
    // Pushed out by another rule and met again within the week: the old reason does not come back.
    let campaign = campaign(&mut world);
    for (peer, _) in campaign.lives[victim].opinions.clone() {
        if peer != second {
            campaign.move_opinion(victim, peer, 90);
        }
    }
    let stranger = people[10];
    campaign.move_opinion(victim, stranger, 6);
    assert_eq!(campaign.opinion(victim, second), None);
    campaign.move_opinion(victim, second, 7);
    assert_eq!(campaign.opinion(victim, second), Some(7));
    assert_eq!(campaign.opinion_reason(victim, second), None);
}

#[test]
fn a_grudge_does_not_fade_while_remembered() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 3);
    let [thief, victim, other] = people[..] else {
        unreachable!()
    };
    make(&mut world, victim, Disposition::Pride, 255);
    on_the_day_of(&mut world, victim);
    caught(&mut world, thief, victim);
    day_ends(&mut world);
    campaign(&mut world).lives[victim]
        .opinions
        .push((other, 30));
    // Alone in town, so no visit changes what they think.
    world.living = vec![victim];
    for peer in [thief, other] {
        world.people[peer].town = 1;
    }
    let mut week = |weeks: u32| {
        for _ in 0..weeks {
            campaign(&mut world).day += DAYS_PER_WEEK;
            with(&mut world, |campaign, world| campaign.make_decisions(world));
            day_ends(&mut world);
        }
        [thief, other].map(|peer| thinks(&world, victim, peer).unwrap())
    };
    // Between neighbours who keep their ties, warmth fades at half the pace.
    assert_eq!(week(20), [-5, 20]);
    assert_eq!(week(300), [-5, 0], "forgotten this very week");
    assert_eq!(week(1), [-4, 0]);
    assert_eq!(week(4), [0, 0]);
}

/// The robbed suspect their own housemate, wrongly, and the town talks of it. What is behind the
/// talk names the thief nobody saw: they do not learn it.
#[test]
fn a_false_suspicion_does_not_give_the_thief_away() {
    for hidden in [EventKind::Crime, EventKind::Choice] {
        let mut world = island(1_100);
        let people = neighbours(&world, 0, 2);
        let (thief, victim) = (people[0], people[1]);
        let suspect = housemate(&world, victim);
        make(&mut world, victim, Disposition::Pride, 255);
        let mut say = |kind, actors: &[usize], cause| {
            campaign(&mut world).event_add(kind, Some(0), actors, cause, String::new())
        };
        let deed = say(hidden, &[thief, victim], None);
        let tale = say(EventKind::Rumor, &[victim, suspect], Some(deed));
        let talk = say(EventKind::Rumor, &[suspect], Some(tale));
        for event in [tale, talk] {
            let judgements = world.campaign().unwrap().appraise(&world, event);
            assert!(judgements
                .iter()
                .any(|judgement| judgement.person == victim));
            assert!(judgements
                .iter()
                .all(|judgement| judgement.blame != Blame::Person(thief)));
        }
        day_ends(&mut world);
        assert_eq!(thinks(&world, victim, thief), None, "{hidden:?}");
    }
}

/// Every quarter, whoever holds somebody for a friend or a rival is written down with them, once and
/// in order. Nothing is written down by hand here: what a rule forgot to say would be missing.
fn who_minds_agrees(campaign: &Campaign, when: &str) -> usize {
    let tuning = &rules().appraisal;
    let mut found = 0;
    for (person, life) in campaign.lives.iter().enumerate() {
        for &(peer, opinion) in &life.opinions {
            if opinion >= tuning.friend || opinion <= tuning.rival {
                let known = campaign.psyche.who_minds(peer).contains(&person);
                assert!(known, "{when}: {person} thinks {opinion} of {peer}");
                found += 1;
            }
        }
        let minded_by = campaign.psyche.who_minds(person);
        let rises = minded_by.windows(2).all(|two| two[0] < two[1]);
        assert!(rises, "{when}: {person} is minded by {minded_by:?}");
    }
    found
}

/// Whoever has a reason for an opinion they do not have.
fn with_a_stray_reason(campaign: &Campaign) -> BTreeSet<usize> {
    let minds = campaign.psyche.minds.iter().enumerate();
    let is_stray = |&(person, mind): &(usize, &Mind)| {
        let mut reasons = mind.reasons.iter();
        reasons.any(|reason| campaign.opinion(person, reason.peer).is_none())
    };
    minds.filter(is_stray).map(|(person, _)| person).collect()
}

/// Every evening for years: whoever is written down as a friend or a rival of those in the news is
/// what asking everyone finds, and those said to have a reason without its opinion are those who do.
#[test]
fn what_is_written_down_of_opinions_is_what_people_think() {
    for seed in [2, 9] {
        let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Historical, ON);
        let (mut found, mut strong) = (0, 0);
        for day in 0..12 * DAYS_PER_YEAR {
            world.advance_day();
            let campaign = world.campaign().unwrap();
            let when = format!("seed {seed}, day {day}");
            if day.is_multiple_of(DAYS_PER_YEAR / 4) {
                strong += who_minds_agrees(campaign, &when);
            }
            let stray = with_a_stray_reason(campaign);
            assert_eq!(campaign.psyche.stray, stray, "{when}");
            let news = campaign.events.len().saturating_sub(60)..campaign.events.len();
            let asked = campaign.neighbourhood_asked(&world, news.clone());
            let mut known = campaign.neighbourhood(&world, news).acquaintances;
            known.retain(|link| world.alive(link.person));
            assert_eq!(known, asked.acquaintances, "{when}");
            found += known.len();
        }
        assert!(found > 1_000 && strong > 1_000, "{found} {strong}");
    }
}

/// A reason for an opinion they do not have goes with the next change to those they do.
#[test]
fn a_reason_without_its_opinion_does_not_stay() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 3);
    let [person, stranger, friend] = people[..] else {
        unreachable!()
    };
    let event = tell(&mut world, EventKind::Bond, 0, &[person, stranger]);
    let campaign = campaign(&mut world);
    campaign.lives[person].opinions = vec![(friend, 10)];
    campaign.psyche_opined(person, stranger, event, 5);
    assert_eq!(campaign.psyche.minds[person].reasons.len(), 1);
    // The years above may never bring one, so what is noted of it is compared here too.
    assert_eq!(with_a_stray_reason(campaign), [person].into());
    assert_eq!(campaign.psyche.stray, [person].into());
    campaign.move_opinion(person, friend, 5);
    assert!(campaign.psyche.minds[person].reasons.is_empty());
    assert!(campaign.psyche.stray.is_empty());
}
