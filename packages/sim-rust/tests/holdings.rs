//! Holdings (`campaign/holdings.rs`): every field and house has an owner from the first day.
use strata_sim::campaign::{CampaignOptions, Difficulty, EventKind, Holding, HoldingKind, Owner};
use strata_sim::demo_world::World;
use strata_sim::replay;

const ON: CampaignOptions = CampaignOptions {
    holdings: true,
    ..CampaignOptions::GAME
};

const OFF: CampaignOptions = CampaignOptions {
    holdings: false,
    ..CampaignOptions::GAME
};

fn start(seed: u32, options: CampaignOptions) -> World {
    World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options)
}

fn live(mut world: World, days: u32) -> World {
    for _ in 0..days {
        world.advance_day();
    }
    world
}

fn owned(world: &World, town: usize, kind: HoldingKind) -> Vec<&Holding> {
    let all = world.campaign().unwrap().holdings().iter();
    all.filter(|h| h.town == town && h.kind == kind)
        .filter(|h| matches!(h.parts[0].owner, Owner::Person(_)))
        .collect()
}

/// The food of the ground under every founding family's plot in a town.
fn ground(world: &World, town: usize) -> Vec<u32> {
    let tiles = &world.campaign().unwrap().terrain().tiles;
    let plots = owned(world, town, HoldingKind::Field);
    plots.iter().map(|h| tiles[h.tile].yields().food).collect()
}

fn homes(world: &World, town: usize) -> Vec<usize> {
    let campaign = world.campaign().unwrap();
    let mut homes: Vec<usize> = world
        .residents(town)
        .map(|id| campaign.life(id).unwrap().household)
        .collect();
    homes.sort_unstable();
    homes.dedup();
    homes
}

#[test]
fn it_is_on_in_the_game_and_leaves_no_trace_without_it() {
    const { assert!(CampaignOptions::GAME.holdings && CampaignOptions::ALL.holdings) };
    let world = live(start(42, OFF), 30);
    let campaign = world.campaign().unwrap();
    assert!(!campaign.holdings_enabled() && campaign.holdings().is_empty());
    assert!(!campaign.events().any(|e| e.kind == EventKind::Holding));
}

#[test]
fn every_founding_family_has_a_house_and_the_plot_it_stands_on() {
    let world = start(1, ON);
    let campaign = world.campaign().unwrap();
    for town in 0..world.town_count() {
        let homes = homes(&world, town);
        for kind in [HoldingKind::Field, HoldingKind::House] {
            let mut owners: Vec<usize> = owned(&world, town, kind)
                .iter()
                .map(|h| match h.parts[0].owner {
                    Owner::Person(id) => campaign.life(id).unwrap().household,
                    _ => unreachable!(),
                })
                .collect();
            owners.sort_unstable();
            assert_eq!(owners, homes, "{kind:?} in town {town}");
        }
    }
    for h in campaign.holdings() {
        let told = h.history.first().map(|&id| campaign.event(id).unwrap());
        match h.parts[0].owner {
            Owner::Person(id) => {
                let told = told.expect("a founding family's holding has a first line");
                assert_eq!(told.kind, EventKind::Holding);
                assert!(
                    told.text.contains(&world.person(id).name(id)),
                    "{}",
                    told.text
                );
                assert!(campaign.holdings_of(id).len() <= 2);
            }
            Owner::Common => assert!(h.kind == HoldingKind::Field && told.is_none()),
            Owner::Town(_) => panic!("no town owns anything on the first day"),
        }
    }
}

#[test]
fn the_start_is_as_unequal_as_the_ground() {
    let mean = |food: Vec<u32>| food.iter().sum::<u32>() / food.len() as u32;
    let world = start(1, ON);
    assert!(mean(ground(&world, 3)) > 60);
    assert!(mean(ground(&world, 4)) < 5);
    // One town of island 6 has families on good ground and on bad.
    let mixed = ground(&start(6, ON), 4);
    assert!(mixed.iter().any(|&food| food > 20) && mixed.iter().any(|&food| food < 20));
}

#[test]
fn parts_always_add_up() {
    let world = live(start(3, ON), 400);
    for h in world.campaign().unwrap().holdings() {
        assert!((1..=4).contains(&h.parts.len()));
        assert_eq!(
            h.parts.iter().map(|p| u32::from(p.permille)).sum::<u32>(),
            1_000
        );
    }
}

#[test]
fn the_founding_dice_touch_no_other_stream() {
    let (on, off) = (start(9, ON), start(9, OFF));
    let (a, b) = (on.campaign().unwrap(), off.campaign().unwrap());
    assert_eq!(a.total_coins(), b.total_coins());
    for (id, person) in off.people() {
        assert_eq!(on.person(id).name(id), person.name(id));
        let (mine, theirs) = (a.life(id).unwrap(), b.life(id).unwrap());
        assert_eq!((mine.traits, mine.values), (theirs.traits, theirs.values));
        assert_eq!(mine.household, theirs.household);
    }
}

#[test]
fn a_save_with_holdings_replays_to_the_same_world() {
    let world = live(start(7, ON), 40);
    let bytes = replay::encode(&world);
    let back = replay::restore(&bytes).unwrap();
    assert!(back.campaign().unwrap().holdings_enabled());
    assert_eq!(
        back.campaign().unwrap().holdings(),
        world.campaign().unwrap().holdings()
    );
    assert_eq!(replay::state_digest(&back), replay::state_digest(&world));
    assert_eq!(replay::encode(&back), bytes);
}

#[test]
fn it_brings_what_it_needs() {
    let only = CampaignOptions {
        holdings: true,
        ..CampaignOptions::NONE
    };
    let world = start(42, only);
    let campaign = world.campaign().unwrap();
    assert!(campaign.holdings_enabled() && campaign.hands_enabled());
    assert!(campaign.building_enabled() && campaign.ecology_enabled());
    assert!(replay::restore(&replay::encode(&world)).is_ok());
}
