//! The year plan (`data/people/years.json`, option `choices`): the page a followed life gets each
//! birthday, and how what the player picks fills its weeks.
use strata_sim::campaign::{CampaignOptions, Difficulty};
use strata_sim::demo_world::World;
use strata_sim::replay;

const DAYS: u32 = 336;
const ON: CampaignOptions = CampaignOptions {
    choices: true,
    ..CampaignOptions::GAME
};

fn game(seed: u32, years: u32, options: CampaignOptions) -> World {
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
    for _ in 0..years * DAYS {
        world.advance_day();
    }
    world
}

#[test]
fn the_layer_is_off_in_the_game() {
    const { assert!(!CampaignOptions::GAME.choices && !CampaignOptions::ALL.choices) };
}

#[test]
fn a_save_remembers_the_layer() {
    for options in [ON, CampaignOptions::GAME] {
        let world = game(3, 1, options);
        let back = replay::restore(&replay::encode(&world)).unwrap();
        assert_eq!(back.campaign().unwrap().choices_enabled(), options.choices);
        assert_eq!(replay::state_digest(&back), replay::state_digest(&world));
    }
}

/// The first living person who fits, on the day of their birthday and with the page open. Moves the
/// world on a month at a time until there is one.
fn birthday(world: &mut World, fits: impl Fn(&World, usize) -> bool) -> usize {
    for _ in 0..60 {
        let month = world.month();
        let found = world
            .people()
            .find(|&(id, person)| {
                person.died.is_none() && (month as i32 - person.born) % 12 == 0 && fits(world, id)
            })
            .map(|(id, _)| id);
        if let Some(id) = found {
            world.follow(id).unwrap();
            return id;
        }
        for _ in 0..28 {
            world.advance_day();
        }
    }
    panic!("nobody fits in five years");
}

fn small_children(world: &World, id: usize) -> usize {
    let people = |id: usize| world.person(id);
    world
        .campaign()
        .unwrap()
        .life(id)
        .unwrap()
        .children
        .iter()
        .filter(|&&child| people(child).died.is_none() && people(child).age(world.month()) < 5)
        .count()
}

fn age(world: &World, id: usize) -> u32 {
    world.person(id).age(world.month())
}

fn coins(world: &World, id: usize) -> u64 {
    let campaign = world.campaign().unwrap();
    campaign
        .household(campaign.life(id).unwrap().household)
        .unwrap()
        .coins
}

fn labels(world: &World, id: usize) -> Vec<&'static str> {
    let page = world.year_page(id).unwrap();
    page.options.iter().map(|option| option.label).collect()
}

#[test]
fn free_days_shrink_with_small_children() {
    for (children, days) in [(0, 18 * 7), (2, 12 * 7)] {
        let mut world = game(3, 0, ON);
        let id = birthday(&mut world, |world, id| {
            (30..50).contains(&age(world, id)) && small_children(world, id) == children
        });
        let page = world.year_page(id).unwrap();
        assert_eq!(
            (page.free_days, page.left_days),
            (days, days),
            "{children} children"
        );
        assert_eq!((page.age, page.begun), (age(&world, id), false));
    }
}

#[test]
fn a_page_offers_only_what_that_age_can_do() {
    for (years, there, absent) in [(30, "Estudiar", "Jugar"), (8, "Jugar", "Estudiar")] {
        let mut world = game(3, 0, ON);
        let id = birthday(&mut world, |world, id| age(world, id) == years);
        let labels = labels(&world, id);
        assert!(labels.contains(&there), "{years}: {labels:?}");
        assert!(!labels.contains(&absent), "{years}: {labels:?}");
    }
}

#[test]
fn nobody_else_gets_a_page() {
    let mut world = game(3, 0, ON);
    let id = birthday(&mut world, |world, id| age(world, id) == 30);
    let other = world.villager(0, Some(id)).unwrap();
    assert!(world.year_page(id).is_some());
    assert!(world.year_page(other).is_none());
    assert!(world.year_page(usize::MAX).is_none());

    let mut plain = game(3, 0, CampaignOptions::GAME);
    plain.follow(id).unwrap();
    assert!(plain.year_page(id).is_none(), "the layer is off");
}

#[test]
fn the_page_never_offers_more_than_the_home_can_pay() {
    let mut world = game(3, 0, ON);
    for poor in [false, true] {
        let id = birthday(&mut world, |world, id| {
            age(world, id) >= 18 && (coins(world, id) <= 100) == poor
        });
        let page = world.year_page(id).unwrap();
        for label in ["Echar una mano", "Darse un gusto"] {
            let option = page.options.iter().find(|option| option.label == label);
            let reason = poor.then_some("En casa no alcanza el dinero.");
            let rich = coins(&world, id) > 150;
            if poor || rich {
                assert_eq!(option.unwrap().blocked, reason, "{label}");
            }
        }
    }
}

#[test]
fn every_leaning_names_a_real_activity() {
    let mut world = game(3, 0, ON);
    let mut seen = std::collections::BTreeMap::new();
    for years in [8, 15, 35] {
        let id = birthday(&mut world, |world, id| age(world, id) == years);
        for option in world.year_page(id).unwrap().options {
            assert_eq!(option.days % 7, 0);
            assert!(option.days > 0 && !option.gives.is_empty());
            seen.insert(option.index, option.label);
        }
    }
    // One leaning for each of the thirteen things a resident can do with a week.
    assert_eq!(
        seen.keys().copied().collect::<Vec<_>>(),
        (0..13).collect::<Vec<_>>()
    );
}
