//! Childhood (`data/people/childhood.json`, option `childhood`): being born, dying small and going
//! on, and the friends made by playing.
use strata_sim::campaign::{CampaignOptions, Difficulty, EventKind};
use strata_sim::demo_world::World;
use strata_sim::replay;

const DAYS: u32 = 336;

fn game(seed: u32, childhood: bool) -> World {
    let options = CampaignOptions {
        childhood,
        choices: true,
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
    while followed(&world).is_none() {
        assert!(world.expecting().is_some(), "the birth came");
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
    for seed in 1..=6 {
        let Some((mut world, dead)) = small_death(seed) else {
            continue;
        };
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
    let (mut with, mut without) = (game(3, true), game(3, false));
    live(&mut with, 8 * DAYS);
    live(&mut without, 8 * DAYS);
    assert!(friends(&with) > 20, "{}", friends(&with));
    assert!(friends(&without) < 5, "{}", friends(&without));
    let coins = |world: &World| world.campaign().unwrap().total_coins();
    assert_eq!(coins(&with), coins(&without));
    same_after_loading(&with);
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
