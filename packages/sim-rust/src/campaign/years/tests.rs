//! What only shows from inside: a year of illness, and whose dice a planned week throws.
use super::*;
use crate::{replay, rng::StreamSnapshot};

mod order;
mod told;

fn scenario() -> (World, usize) {
    let options = CampaignOptions {
        choices: true,
        ..CampaignOptions::GAME
    };
    let mut world = World::new_seeded_campaign(3, 1_100, Difficulty::Gentle, options);
    let person = world
        .living
        .iter()
        .copied()
        .find(|&id| world.people[id].born % 12 == 0 && (30..40).contains(&world.people[id].age(0)))
        .expect("an adult born in the first month");
    world.follow(person).unwrap();
    (world, person)
}

const STUDY: usize = 2;
const PEOPLE: usize = 3;

#[test]
fn hunger_and_illness_take_the_week() {
    for ill in [true, false] {
        let (mut world, person) = scenario();
        world.lean(person, STUDY, true).unwrap();
        world.begin_year(person).unwrap();
        while world
            .campaign
            .as_ref()
            .unwrap()
            .year
            .as_ref()
            .unwrap()
            .begun
        {
            let life = &mut world.campaign.as_mut().unwrap().lives[person];
            if ill {
                life.condition = Some(Condition::Fever);
                life.illness_until = u32::MAX;
            } else {
                life.hunger = 20;
            }
            let year = world.campaign.as_ref().unwrap().year.as_ref().unwrap();
            assert_eq!(year.lived, [0; LEANINGS]);
            world.advance_day();
        }
        let page = world.year_page(person).unwrap();
        let said = |text: &str| page.last_year.iter().any(|line| line.contains(text));
        assert!(
            said("No hubo tiempo para «Estudiar»."),
            "{:?}",
            page.last_year
        );
        let why = ["semanas de hambre", "semanas de enfermedad"][usize::from(ill)];
        assert!(said(why), "{:?}", page.last_year);
    }
}

const WORK: usize = 0;
const HELP: usize = 4;
const RIVAL: usize = 9;
const PLAY: usize = 10;

fn island(founders: u32) -> World {
    let options = CampaignOptions {
        choices: true,
        ..CampaignOptions::GAME
    };
    World::new_seeded_campaign(3, founders, Difficulty::Gentle, options)
}

fn adults(world: &World) -> Vec<usize> {
    let fits = |id: &usize| {
        let person = &world.people[*id];
        person.born % 12 == 0 && (30..45).contains(&person.age(world.month))
    };
    world.living.iter().copied().filter(fits).collect()
}

/// A followed adult on their birthday, with their weekly turn on that day of the week. Day 0 is
/// also that of the next birthday.
fn turning_on(offset: u32) -> (World, usize) {
    let mut world = island(1_100);
    let turns = |id: &usize| campaign(&world).lives[*id].offset == offset;
    let person = adults(&world).into_iter().find(turns).expect("an adult");
    world.follow(person).unwrap();
    (world, person)
}

fn campaign(world: &World) -> &Campaign {
    world.campaign.as_ref().unwrap()
}

fn campaign_mut(world: &mut World) -> &mut Campaign {
    world.campaign.as_mut().unwrap()
}

fn lived(world: &World, index: usize) -> u32 {
    campaign(world).year.as_ref().unwrap().lived[index]
}

fn keep_well(world: &mut World, person: usize) {
    let life = &mut campaign_mut(world).lives[person];
    life.hunger = 0;
    life.condition = None;
}

fn set_coins(world: &mut World, person: usize, coins: u64) {
    let campaign = campaign_mut(world);
    let home = campaign.lives[person].household;
    campaign.homes[home].coins = coins;
}

/// Days on which a planned week of `index` was lived, over `days` days in good health. On the
/// birthday the year is already the next one, so that day is never counted.
fn days_lived(world: &mut World, person: usize, index: usize, days: u32) -> Vec<u32> {
    let mut found = Vec::new();
    for day in 1..=days {
        keep_well(world, person);
        let before = lived(world, index);
        world.advance_day();
        if lived(world, index) > before {
            found.push(day);
            let activity = campaign(world).lives[person].activity;
            assert_eq!(activity, rules().leanings[index].activity());
        }
    }
    found
}

#[test]
fn the_turn_of_the_birthday_still_belongs_to_the_old_year() {
    let (mut world, person) = turning_on(0);
    world.lean(person, STUDY, true).unwrap();
    world.begin_year(person).unwrap();
    let days = days_lived(&mut world, person, STUDY, YEAR_TURNS * DAYS_PER_WEEK);
    assert_eq!(days.len(), 9, "{days:?}");
    // The tenth was lived that same day, so the new page misses nothing.
    assert_eq!(campaign(&world).lives[person].activity, Activity::Study);
    assert!(world.year_due(person));
    let told = world.year_page(person).unwrap().last_year;
    assert!(
        !told.iter().any(|line| line.contains("Estudiar")),
        "{told:?}"
    );
}

#[test]
fn a_full_plan_takes_exactly_the_weeks_it_promised() {
    let (mut world, person) = turning_on(3);
    world.lean(person, STUDY, true).unwrap();
    world.lean(person, PEOPLE, true).unwrap();
    world.begin_year(person).unwrap();
    let mut turns = 0;
    for day in 1..YEAR_TURNS * DAYS_PER_WEEK {
        keep_well(&mut world, person);
        world.advance_day();
        turns += u32::from(day % DAYS_PER_WEEK == 3);
        let year = campaign(&world).year.as_ref().unwrap();
        assert_eq!(year.lived.iter().sum::<u32>(), turns * 16 / YEAR_TURNS);
    }
    assert_eq!((lived(&world, STUDY), lived(&world, PEOPLE)), (10, 6));
}

#[test]
fn a_lost_week_is_made_up_one_a_turn() {
    let (mut world, person) = turning_on(3);
    world.lean(person, STUDY, true).unwrap();
    world.begin_year(person).unwrap();
    for _ in 0..24 * DAYS_PER_WEEK {
        let life = &mut campaign_mut(&mut world).lives[person];
        life.condition = Some(Condition::Fever);
        life.illness_until = u32::MAX;
        world.advance_day();
    }
    assert_eq!(lived(&world, STUDY), 0);
    let days = days_lived(&mut world, person, STUDY, 5 * DAYS_PER_WEEK);
    assert_eq!(days.len(), 5, "one a turn: {days:?}");
}

#[test]
fn a_pending_order_goes_before_the_plan() {
    let (mut world, person) = turning_on(3);
    world.lean(person, WORK, true).unwrap();
    world.begin_year(person).unwrap();
    for _ in 0..12 * DAYS_PER_WEEK {
        keep_well(&mut world, person);
        if campaign(&world).activity_due(person).is_none() {
            world.decide(person, Activity::Rest).unwrap();
        }
        world.advance_day();
    }
    assert_eq!(lived(&world, WORK), 0);
}

fn opinion_of(world: &World, of: usize, about: usize) -> i8 {
    let opinions = &campaign(world).lives[of].opinions;
    let found = opinions.iter().find(|(id, _)| *id == about);
    found.map_or(0, |(_, value)| *value)
}

#[test]
fn a_planned_quarrel_finds_the_worst_rival_or_waits() {
    let (mut world, person) = turning_on(3);
    let home = campaign(&world).lives[person].household;
    let town = world.people[person].town;
    let peers: Vec<usize> = (world.living.iter().copied())
        .filter(|&id| world.people[id].town == town && campaign(&world).lives[id].household != home)
        .take(4)
        .collect();
    // The two worst weigh the same: the lowest id is the one met, wherever it is in the list.
    let feud = vec![
        (peers[3], -90),
        (peers[2], -90),
        (peers[0], -60),
        (peers[1], 90),
    ];
    let set = |world: &mut World, opinions: Vec<(usize, i8)>| {
        keep_well(world, person);
        campaign_mut(world).lives[person].opinions = opinions;
    };
    set(&mut world, feud.clone());
    world.lean(person, RIVAL, true).unwrap();
    world.begin_year(person).unwrap();
    // Peace most of the year: nobody to quarrel with, so the week is kept.
    for _ in 0..30 * DAYS_PER_WEEK {
        set(&mut world, Vec::new());
        world.advance_day();
    }
    assert_eq!(lived(&world, RIVAL), 0);
    // It is an argument, which costs what they thought, or a door closed on them, which is told.
    let doors = |world: &World, peer: usize| {
        let told = campaign(world).events();
        told.filter(|event| event.actors == [peer, person] && event.kind == EventKind::Choice)
            .count()
    };
    let mut before = [(0, 0); 4];
    while lived(&world, RIVAL) == 0 {
        set(&mut world, feud.clone());
        before = [0, 1, 2, 3].map(|at| {
            let peer = peers[at];
            (opinion_of(&world, peer, person), doors(&world, peer))
        });
        world.advance_day();
    }
    let met = [0, 1, 2, 3].map(|at| {
        let (thought, told) = before[at];
        opinion_of(&world, peers[at], person) < thought || doors(&world, peers[at]) > told
    });
    assert_eq!(met, [false, false, true, false]);
    let activity = campaign(&world).lives[person].activity;
    assert_eq!(activity, Activity::Quarrel);
}

#[test]
fn a_poor_home_cannot_live_a_generous_week() {
    let (mut world, person) = turning_on(3);
    set_coins(&mut world, person, 5_000);
    world.lean(person, HELP, true).unwrap();
    world.begin_year(person).unwrap();
    for _ in 0..20 * DAYS_PER_WEEK {
        keep_well(&mut world, person);
        set_coins(&mut world, person, 0);
        world.advance_day();
        assert_eq!(lived(&world, HELP), 0);
    }
    set_coins(&mut world, person, 50_000);
    let days = days_lived(&mut world, person, HELP, DAYS_PER_WEEK);
    assert_eq!(days.len(), 1);
}

/// On the first planned week the decision stream stands where it would without a plan, whatever
/// the usual answer and the plan are, and everybody else does what they would have done.
#[test]
fn a_plan_never_moves_the_luck_of_others() {
    let stream = |world: &World, name: &str| -> Option<StreamSnapshot> {
        let states = world.rng.export_states();
        states.into_iter().find(|stream| stream.name == name)
    };
    let (mut extra, mut same, mut dropped) = (0, 0, 0);
    // Years after the founding, when purses let some of them seek company by themselves.
    // Without the other decisions, on since 2026-12-29: with them none of these adults would have
    // spent that week in company anyway, which is one of the three cases tried here.
    let options = CampaignOptions {
        choices: true,
        surprises: false,
        promotions: false,
        childhood: false,
        childhood_surprises: false,
        // With it somebody here shares home and day with the planned life, and spends the coin it
        // did not: that is no luck, but it is not what they would have done.
        remembrance: false,
        customs: false,
        ..CampaignOptions::GAME
    };
    // Island 2: with struck coin nobody on island 1 spends that week in company (2026-12-31).
    let mut settled = World::new_seeded_campaign(2, 1_100, Difficulty::Gentle, options);
    for _ in 0..5 * 12 * DAYS_PER_MONTH {
        settled.advance_day();
    }
    // An activity a home cannot pay for throws no die, so a planned week that takes the place of
    // one of help could cost a penniless neighbour a throw. Here nobody is left penniless.
    for home in &mut campaign_mut(&mut settled).homes {
        home.coins = home.coins.max(1_000);
    }
    for person in adults(&settled) {
        for index in [STUDY, PEOPLE] {
            let (mut plain, mut planned) = (settled.clone(), settled.clone());
            plain.follow(person).unwrap();
            planned.follow(person).unwrap();
            // Someone hungry with small children may not have the days a leaning asks for.
            if let Err(why) = planned.lean(person, index, true) {
                assert_eq!(why, NO_DAYS);
                continue;
            }
            planned.begin_year(person).unwrap();
            while lived(&planned, index) == 0 {
                for world in [&mut plain, &mut planned] {
                    keep_well(world, person);
                    world.advance_day();
                }
            }
            for name in ["campaign.decisions", "campaign.choices"] {
                assert_eq!(stream(&planned, name), stream(&plain, name), "{person}");
            }
            let act = |world: &World, id: usize| campaign(world).lives[id].activity;
            for &id in plain.living.iter().filter(|&&id| id != person) {
                assert_eq!(act(&planned, id), act(&plain, id));
            }
            let usual = act(&plain, person);
            // Opening a stream throws nothing: only its state tells whether it was used.
            for world in [&mut plain, &mut planned] {
                world.rng.stream("campaign.seat").unwrap();
            }
            let moved = stream(&planned, "campaign.seat") != stream(&plain, "campaign.seat");
            assert_eq!(moved, index == PEOPLE && usual != Activity::Socialize);
            extra += u32::from(moved);
            same += u32::from(index == PEOPLE && !moved);
            dropped += u32::from(index == STUDY && verbs()[usual as usize].opinion != 0);
        }
    }
    assert!(
        extra > 0 && same > 0 && dropped > 0,
        "{extra} {same} {dropped}"
    );
}

#[test]
fn the_page_never_promises_more_weeks_than_the_year_has() {
    let (mut world, person) = turning_on(3);
    for _ in 0..45 * DAYS_PER_WEEK {
        world.advance_day();
    }
    let page = world.year_page(person).unwrap();
    assert_eq!(page.left_days, 3 * DAYS_PER_WEEK);
    assert_eq!(world.lean(person, STUDY, true), Err(NO_DAYS));
}

#[test]
fn small_children_never_take_more_than_nine_weeks() {
    let (world, person) = turning_on(3);
    let small: Vec<usize> = (world.living.iter().copied())
        .filter(|&id| world.people[id].age(world.month) < 5)
        .take(5)
        .collect();
    assert_eq!(small.len(), 5);
    let mut world = world;
    for (children, weeks) in [(2, 12), (3, 9), (5, 9)] {
        campaign_mut(&mut world).lives[person].children = small[..children].to_vec();
        let free = campaign(&world).free_weeks(&world, person);
        assert_eq!(free, weeks, "{children} small children");
    }
}

#[test]
fn a_refused_order_leaves_no_trace() {
    let (mut world, person) = turning_on(3);
    let other = adults(&world).into_iter().find(|&id| id != person).unwrap();
    let before = replay::encode(&world);
    for refused in [
        world.lean(person, PLAY, true),
        world.lean(person, 99, true),
        world.lean(person, 99, false),
        world.lean(person, RIVAL, true),
        world.lean(person, STUDY, false),
        world.lean(other, STUDY, true),
        world.lean(usize::MAX, STUDY, true),
        world.begin_year(other),
        world.begin_year(usize::MAX),
    ] {
        assert!(refused.is_err());
    }
    assert_eq!(replay::encode(&world), before);
    // Nor when the game takes no more orders.
    let full = Input::Begin { tick: 0, person };
    campaign_mut(&mut world).inputs.resize(MAX_INPUTS, full);
    let limit = Err("Se alcanzó el límite de órdenes de la partida.");
    assert_eq!(world.lean(person, STUDY, true), limit);
    assert_eq!(world.begin_year(person), limit);
    assert_eq!(campaign(&world).inputs.len(), MAX_INPUTS);
    assert!(world.year_due(person));
    assert!(!world.year_page(person).unwrap().options[STUDY].chosen);
}

#[test]
fn the_dead_and_the_finished_game_plan_nothing() {
    let (mut world, person) = turning_on(3);
    world.lean(person, STUDY, true).unwrap();
    world.begin_year(person).unwrap();
    let mut campaign = world.campaign.take().unwrap();
    campaign.die(&mut world, person, DeathCause::Accident, None);
    world.campaign = Some(campaign);
    for day in 0..2 {
        assert!(world.year_page(person).is_none(), "day {day}");
        assert!(world.lean(person, STUDY, false).is_err());
        assert!(world.begin_year(person).is_err() && !world.year_due(person));
        world.advance_day();
    }

    let (mut world, person) = turning_on(3);
    world.month = world.end_month();
    let over = Err("La partida terminó.");
    assert_eq!(world.lean(person, STUDY, true), over);
    assert_eq!(world.begin_year(person), over);
    assert!(world.year_page(person).is_none() && !world.year_due(person));
}
