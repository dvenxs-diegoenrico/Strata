//! Childhood (`data/people/childhood.json`, option `childhood`): being born, dying small and going
//! on, and the friends made by playing.
use strata_sim::campaign::{CampaignOptions, Difficulty, EventKind, MomentKind};
use strata_sim::demo_world::World;
use strata_sim::replay;

const DAYS: u32 = 336;

fn game(seed: u32, childhood: bool) -> World {
    let options = CampaignOptions {
        childhood,
        choices: true,
        // Its lives and islands were found before these joined the game.
        surprises: false,
        promotions: false,
        childhood_surprises: false,
        charters: false,
        districts: false,
        mint: false,
        era_rules: false,
        ..CampaignOptions::GAME
    };
    World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options)
}

fn followed(world: &World) -> Option<usize> {
    world.campaign().unwrap().followed()
}

/// Lives on, leaving every question to character.
fn live(world: &mut World, days: u32) {
    for _ in 0..days {
        if let Some(id) = followed(world) {
            if world.year_due(id) {
                world.begin_year(id).unwrap();
            }
            while world.moment(id).is_some() {
                world.answer(id, None).unwrap();
            }
        }
        world.advance_day();
    }
}

fn same_after_loading(world: &World) {
    let loaded = replay::restore(&replay::encode(world)).unwrap();
    assert!(loaded.campaign().unwrap().childhood_enabled());
    assert_eq!(followed(&loaded), followed(world));
    assert_eq!(loaded.expecting(), world.expecting());
    assert_eq!(replay::state_digest(&loaded), replay::state_digest(world));
}

/// An island with a home that expects a child, and its mother.
fn with_cradle(seed: u32) -> (World, usize) {
    let mut world = game(seed, true);
    while world.cradles(0).is_empty() {
        live(&mut world, 28);
    }
    let mother = world.cradles(0)[0].mother;
    (world, mother)
}

#[test]
fn the_seat_waits_for_a_birth_and_passes_to_the_newborn() {
    let (mut world, mother) = with_cradle(3);
    let cradle = world.cradles(0)[0];
    assert!(cradle.due > world.campaign().unwrap().day());
    world.expect(mother).unwrap();
    assert_eq!(followed(&world), None);
    assert_eq!(world.expecting().unwrap().mother, Some(mother));
    same_after_loading(&world);
    let mut mother = mother;
    while followed(&world).is_none() {
        // A mother can die before the birth: the player looks for another home.
        if world.expecting().is_none() {
            assert!(!world.alive(mother), "the birth came");
            while world.cradles(0).is_empty() {
                live(&mut world, 1);
            }
            mother = world.cradles(0)[0].mother;
            world.expect(mother).unwrap();
        }
        live(&mut world, 1);
    }
    let baby = followed(&world).unwrap();
    assert_eq!(world.person(baby).parents.unwrap()[0], mother);
    assert_eq!(world.person(baby).age(world.month()), 0);
    assert_eq!(world.expecting(), None);
    live(&mut world, 100);
    same_after_loading(&world);
}

#[test]
fn on_the_first_day_the_seat_can_wait_for_the_next_birth_of_a_town() {
    let mut world = game(3, true);
    assert!((0..5).all(|town| world.cradles(town).is_empty()));
    world.expect_next(2).unwrap();
    let waiting = world.expecting().unwrap();
    assert_eq!(
        (waiting.mother, waiting.town, waiting.after),
        (None, 2, None)
    );
    assert_eq!(followed(&world), None);
    same_after_loading(&world);
    let born = world.people().count();
    for _ in 0..5 * DAYS {
        if followed(&world).is_some() {
            break;
        }
        live(&mut world, 1);
    }
    let baby = followed(&world).unwrap();
    let first = (born..=baby).find(|&id| world.person(id).town == 2);
    assert_eq!(first, Some(baby), "the first one born there");
    same_after_loading(&world);
}

#[test]
fn nobody_waits_for_a_birth_where_there_is_no_town() {
    let mut world = game(3, true);
    assert!(world.expect_next(5).is_err());
    assert!(world.expect_next(usize::MAX).is_err());
    assert!(game(3, false).expect_next(0).is_err());
    assert_eq!(world.expecting(), None);
}

#[test]
fn only_a_home_that_expects_a_child_can_be_chosen() {
    let mut world = game(3, true);
    let barren = world
        .residents(0)
        .find(|&id| !world.person(id).female)
        .unwrap();
    assert!(world.expect(barren).is_err());
    assert!(world.expect(usize::MAX).is_err());
    let mut plain = game(3, false);
    live(&mut plain, 28 * 12);
    assert!(plain.cradles(0).is_empty());
    assert!(!plain.campaign().unwrap().childhood_enabled());
}

#[test]
fn choosing_a_grown_life_ends_the_wait() {
    let (mut world, mother) = with_cradle(3);
    world.expect(mother).unwrap();
    world.follow(mother).unwrap();
    assert_eq!((world.expecting(), followed(&world)), (None, Some(mother)));
}

/// Follows newborns until one dies small, in the island of `seed`.
fn small_death(seed: u32) -> Option<(World, usize)> {
    let (mut world, mother) = with_cradle(seed);
    world.expect(mother).unwrap();
    for _ in 0..40 * DAYS {
        live(&mut world, 1);
        let campaign = world.campaign().unwrap();
        match campaign.followed() {
            Some(id) if !world.alive(id) => return Some((world, id)),
            Some(id) if world.person(id).age(world.month()) < 5 => {}
            _ if world.expecting().is_some() => {}
            _ => {
                let town = (0..5).find(|&town| !world.cradles(town).is_empty());
                if let Some(town) = town {
                    let mother = world.cradles(town)[0].mother;
                    world.expect(mother).unwrap();
                }
            }
        }
    }
    None
}

#[test]
fn after_a_small_death_the_player_goes_on() {
    let mut ways = [0; 2];
    // Few die small, so four islands live at a time.
    let deaths = [0, 1, 2, 3].map(|first| {
        std::thread::spawn(move || {
            let seeds = (1..=12).filter(move |seed| seed % 4 == first);
            seeds.filter_map(small_death).collect::<Vec<_>>()
        })
    });
    for (mut world, dead) in deaths.into_iter().flat_map(|lived| lived.join().unwrap()) {
        let parents = world.person(dead).parents.unwrap();
        world.carry_on().unwrap();
        same_after_loading(&world);
        ways[usize::from(followed(&world).is_none())] += 1;
        // The family has two years, then whoever is left, then the town's next birth.
        let mut days = 0;
        while followed(&world).is_none() {
            assert!(world.expecting().is_some() && days < 5 * DAYS);
            live(&mut world, 1);
            days += 1;
        }
        let next = followed(&world).unwrap();
        assert!(world.alive(next) && next != dead);
        if world.person(next).parents == Some(parents) {
            assert!(world.campaign().unwrap().events().any(|event| {
                event.kind == EventKind::Succession && event.actors == [next, dead]
            }));
        }
        same_after_loading(&world);
    }
    assert!(ways.iter().sum::<u32>() >= 3 && ways[1] > 0, "{ways:?}");
}

#[test]
fn nobody_goes_on_from_the_living_or_from_a_grown_life() {
    let (mut world, mother) = with_cradle(3);
    assert!(world.carry_on().is_err());
    world.follow(mother).unwrap();
    assert!(world.carry_on().is_err());
    while world.alive(mother) {
        live(&mut world, 28);
    }
    assert!(world.carry_on().is_err());
}

#[test]
fn children_make_friends_by_playing_and_the_rules_stay_the_same_without_it() {
    let friends = |world: &World| {
        let campaign = world.campaign().unwrap();
        let child = |id: usize| (3..=15).contains(&world.person(id).age(world.month()));
        let of = |id: usize| {
            let mut known = campaign.life(id).unwrap().opinions.iter();
            known.any(|&(peer, opinion)| opinion >= 20 && world.alive(peer) && child(peer))
        };
        (0..5)
            .flat_map(|town| world.residents(town).collect::<Vec<_>>())
            .filter(|&id| (6..=12).contains(&world.person(id).age(world.month())) && of(id))
            .count()
    };
    // The first sixteen islands, with the limits of one for each: an island has from none to eleven without
    // playing (4.6 on average with an inner life, which makes some dear to each other, and 2.8 without
    // it) and more than sixty with it.
    let (mut playing, mut idle) = (0, 0);
    let islands = 1..=16;
    let count = islands.clone().count();
    let lives = islands.map(|seed| {
        std::thread::spawn(move || {
            [true, false].map(|childhood| {
                let mut world = game(seed, childhood);
                live(&mut world, 8 * DAYS);
                world
            })
        })
    });
    let lives: Vec<_> = lives.collect();
    for island in lives {
        let [with, without] = island.join().unwrap();
        (playing, idle) = (playing + friends(&with), idle + friends(&without));
        let coins = |world: &World| world.campaign().unwrap().total_coins();
        assert_eq!(coins(&with), coins(&without));
        same_after_loading(&with);
    }
    assert!(playing > 20 * count, "{playing}");
    assert!(idle < 5 * count, "{idle}");
}

#[test]
fn nobody_announces_the_same_friendship_twice() {
    let mut world = game(3, true);
    live(&mut world, 10 * DAYS);
    let mut told = std::collections::BTreeSet::new();
    for event in world.campaign().unwrap().events() {
        let small = |&id: &usize| world.person(id).born as u32 + 13 * 12 > event.day / 28;
        if event.kind == EventKind::Bond && event.actors.iter().all(small) {
            let mut pair = event.actors.clone();
            pair.sort_unstable();
            let rivals = event.text.contains("rivales");
            assert!(told.insert((pair, rivals)), "{}", event.text);
        }
    }
    assert!(!told.is_empty());
}

/// An island and a child of this age, whose parents live and one of them has a trade.
fn with_child(seed: u32, age: u32) -> (World, usize) {
    let mut world = game(seed, true);
    loop {
        live(&mut world, 28);
        let of_age = |id: &usize| world.person(*id).age(world.month()) == age;
        let child = (0..5)
            .flat_map(|town| world.residents(town).collect::<Vec<_>>())
            .find(|id| of_age(id) && world.trade_at_home(*id).is_some());
        if let Some(id) = child {
            return (world, id);
        }
    }
}

const LEARN: &str = "Aprender";
const ALONG: &str = "Acompañar al trabajo";

fn index_of(world: &World, id: usize, label: &str) -> Option<usize> {
    let page = world.year_page(id)?;
    let found = page.options.iter().find(|option| option.label == label);
    found.map(|option| option.index)
}

/// Lives with these leanings picked every birthday until `id` is `age`; `false` if they died.
fn grow(world: &mut World, id: usize, age: u32, labels: &[&str]) -> bool {
    while world.alive(id) && world.person(id).age(world.month()) < age {
        if world.year_due(id) {
            for label in labels {
                if let Some(index) = index_of(world, id, label) {
                    let _ = world.lean(id, index, true);
                }
            }
        }
        live(world, 1);
    }
    world.alive(id)
}

#[test]
fn a_child_who_goes_along_to_work_learns_that_trade() {
    // The first island where both live to see it.
    let (world, id, track) = (1..=8)
        .find_map(|seed| {
            let (mut world, id) = with_child(seed, 7);
            world.follow(id).unwrap();
            assert_eq!(index_of(&world, id, ALONG), None, "too small");
            let (parent, track) = world.trade_at_home(id).unwrap();
            assert!(world.person(id).parents.unwrap().contains(&parent));
            let grown = grow(&mut world, id, 11, &[ALONG]);
            (grown && world.alive(parent)).then_some((world, id, track))
        })
        .expect("a parent and a child who live four years");
    let practice = world.campaign().unwrap().practice(id).to_vec();
    let weeks: u16 = practice.iter().map(|&(_, weeks)| weeks).sum();
    assert!(weeks > 15, "{practice:?}");
    assert!(practice.iter().any(|&(of, _)| usize::from(of) == track));
    same_after_loading(&world);
}

#[test]
fn following_a_parent_to_work_needs_the_layer() {
    let mut world = game(3, false);
    live(&mut world, 28);
    let child = (0..5)
        .flat_map(|town| world.residents(town).collect::<Vec<_>>())
        .find(|&id| (8..15).contains(&world.person(id).age(world.month())))
        .unwrap();
    world.follow(child).unwrap();
    assert!(index_of(&world, child, LEARN).is_some());
    assert_eq!(index_of(&world, child, ALONG), None);
    live(&mut world, DAYS);
    assert!(world.campaign().unwrap().practice(child).is_empty());
}

#[test]
fn residents_children_go_along_too() {
    let mut world = game(3, true);
    live(&mut world, 14 * DAYS);
    let campaign = world.campaign().unwrap();
    let went = (0..5)
        .flat_map(|town| world.residents(town).collect::<Vec<_>>())
        .filter(|&id| !campaign.practice(id).is_empty());
    assert!(went.count() > 10);
}

/// A followed child about to choose a trade, after going along to work since eight, on the first
/// island from `seed` where they live to do it.
fn at_sixteen(seed: u32) -> (World, usize) {
    let (mut world, id) = with_child(seed, 8);
    world.follow(id).unwrap();
    while world.moment_kind(id) != Some(MomentKind::FirstTrade) {
        if !world.alive(id) {
            return at_sixteen(seed + 1);
        }
        assert!(world.person(id).age(world.month()) < 17, "they were asked");
        if world.year_due(id) {
            let along = index_of(&world, id, ALONG);
            if let Some(index) = along {
                let _ = world.lean(id, index, true);
            }
            world.begin_year(id).unwrap();
        }
        while world.moment(id).is_some() && world.moment_kind(id) != Some(MomentKind::FirstTrade) {
            world.answer(id, None).unwrap();
        }
        if world.moment(id).is_none() {
            world.advance_day();
        }
    }
    (world, id)
}

#[test]
fn a_first_trade_is_chosen_at_sixteen() {
    let (world, id) = at_sixteen(3);
    let card = world.moment(id).unwrap();
    assert_eq!(card.options.len(), 3);
    assert!(card
        .options
        .iter()
        .all(|o| o.blocked.is_some() || !o.cost.is_empty()));
    assert_eq!(world.person(id).age(world.month()), 16);
    let job = |world: &World| world.campaign().unwrap().job(id).unwrap();
    let practice = world.campaign().unwrap().practice(id).to_vec();
    let usual = job(&world);
    let mut tracks = std::collections::BTreeSet::new();
    for option in 0..3 {
        if card.options[option].blocked.is_some() {
            continue;
        }
        let mut world = replay::restore(&replay::encode(&world)).unwrap();
        world.answer(id, Some(option)).unwrap();
        let job = job(&world);
        assert_eq!((job.rank, option == 0), (1, job.track == usual.track));
        assert!(tracks.insert(job.track), "each is a different trade");
        // What was learned beside a parent counts in that trade and in no other.
        let weeks = practice.iter().find(|&&(track, _)| track == job.track);
        match weeks {
            Some(&(_, weeks)) => assert!(job.skill >= weeks.min(60), "{job:?} {weeks}"),
            None => assert!(job.skill < 64),
        }
        assert!(world.campaign().unwrap().practice(id).is_empty());
        same_after_loading(&world);
        live(&mut world, 60);
        same_after_loading(&world);
    }
    assert!(tracks.len() >= 2);
}

#[test]
fn changing_trade_elsewhere_closes_the_card() {
    let (mut world, id) = at_sixteen(3);
    let had = usize::from(world.campaign().unwrap().job(id).unwrap().track);
    let another = usize::from(had == 0);
    world.choose_track(id, another).unwrap();
    assert_eq!(
        world.moment_kind(id),
        None,
        "the card would call it «usual»"
    );
    live(&mut world, 1);
    assert!(world.campaign().unwrap().practice(id).is_empty());
    same_after_loading(&world);
}

#[test]
fn a_first_trade_cannot_be_left_to_character_for_ever() {
    let (mut world, id) = at_sixteen(3);
    assert!(world.delegate(id, MomentKind::FirstTrade, true).is_err());
}

#[test]
fn a_childhood_left_to_character_is_the_one_a_resident_has() {
    // An island where nothing else is asked of this life meanwhile: a temptation or a match waits
    // a day for the seat's answer, and a resident gives theirs at once.
    // Which island that is changes with the rules, so it is looked for.
    let (seat, mut without, id) = (1..=30)
        .find_map(|seed| {
            let (mut seat, id) = with_child(seed, 12);
            let without = replay::restore(&replay::encode(&seat)).unwrap();
            seat.follow(id).unwrap();
            live(&mut seat, 6 * DAYS);
            let totals = seat.campaign().unwrap().choice_totals();
            let quiet = totals.trades > 0 && totals.asked.iter().all(|&n| n == 0);
            quiet.then_some((seat, without, id))
        })
        .expect("an island where nothing else is asked");
    live(&mut without, 6 * DAYS);
    let told = |world: &World| {
        let events = world.campaign().unwrap().events();
        events.map(|event| event.text.clone()).collect::<Vec<_>>()
    };
    for (one, other) in told(&seat).iter().zip(told(&without)) {
        assert_eq!(*one, other);
    }
    assert_eq!(told(&seat).len(), told(&without).len());
    let campaigns = [&seat, &without].map(|world| world.campaign().unwrap());
    assert_eq!(campaigns[0].job(id), campaigns[1].job(id));
}

#[test]
fn the_page_says_that_learning_helps_to_read() {
    let gives = |world: &World, id: usize| {
        let page = world.year_page(id).unwrap();
        let learn = page.options.iter().find(|option| option.label == LEARN);
        learn.unwrap().gives.clone()
    };
    let (mut world, id) = with_child(3, 7);
    world.follow(id).unwrap();
    let reader = |world: &World| {
        let parents = world.person(id).parents.unwrap();
        parents
            .iter()
            .any(|&parent| world.campaign().unwrap().reads(parent))
    };
    // Before anybody writes there is nobody to learn from, and the page promises nothing.
    assert!(!reader(&world) && !gives(&world, id).contains("leer"));
    let mut taught = false;
    for age in [7, 14] {
        for seed in 1..=4 {
            let mut world = game(seed, true);
            // The first with a parent who reads: once a school teaches all it can, learning adds nothing.
            let child = (0..45).find_map(|_| {
                live(&mut world, DAYS);
                let ids = (0..5).flat_map(|t| world.residents(t));
                ids.into_iter().find(|&id| {
                    let campaign = world.campaign().unwrap();
                    let person = world.person(id);
                    person.age(world.month()) == age
                        && !campaign.reads(id)
                        && person
                            .parents
                            .is_some_and(|p| p.iter().any(|&p| campaign.reads(p)))
                })
            });
            let Some(id) = child else { continue };
            world.follow(id).unwrap();
            assert_eq!(gives(&world, id).contains("leer"), age == 7);
            taught = true;
        }
    }
    assert!(taught);
}
