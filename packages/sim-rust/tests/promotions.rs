//! Promotions (`data/world/promotions.json`, option `promotions`): whole islands, saves and seats.
use strata_sim::campaign::{CampaignOptions, Difficulty, EventKind, MomentKind};
use strata_sim::demo_world::World;
use strata_sim::replay;

const DAYS: u32 = 336;

fn game(seed: u32, promotions: bool, choices: bool) -> World {
    let options = CampaignOptions {
        promotions,
        choices,
        ..CampaignOptions::GAME
    };
    World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options)
}

fn live(world: &mut World, days: u32) {
    for _ in 0..days {
        world.advance_day();
    }
}

#[test]
fn a_saved_game_replays_to_the_same_world() {
    let mut world = game(3, true, false);
    live(&mut world, 6 * DAYS);
    let loaded = replay::restore(&replay::encode(&world)).unwrap();
    assert!(loaded.campaign().unwrap().promotions_enabled());
    assert_eq!(replay::state_digest(&loaded), replay::state_digest(&world));
}

#[test]
fn coins_are_conserved_and_history_differs_from_a_game_without_it() {
    let (mut with, mut without) = (game(3, true, false), game(3, false, false));
    live(&mut with, 6 * DAYS);
    live(&mut without, 6 * DAYS);
    let coins = |world: &World| world.campaign().unwrap().total_coins();
    assert_eq!(coins(&with), coins(&without));
    assert_ne!(replay::state_digest(&with), replay::state_digest(&without));
}

#[test]
fn it_needs_careers() {
    let options = CampaignOptions {
        promotions: true,
        ..CampaignOptions::NONE
    };
    let world = World::new_seeded_campaign(3, 1_100, Difficulty::Gentle, options);
    assert!(!world.campaign().unwrap().promotions_enabled());
}

/// Lives on, following whoever ranks highest, until the seat is asked about a promotion.
fn until_asked() -> (World, usize) {
    for seed in 1..=6 {
        let mut world = game(seed, true, true);
        live(&mut world, 60);
        let campaign = world.campaign().unwrap();
        let id = world
            .residents(0)
            .filter(|&id| world.person(id).age(0) < 45)
            .max_by_key(|&id| {
                (
                    campaign.job(id).map_or(0, |job| job.rank),
                    std::cmp::Reverse(id),
                )
            })
            .unwrap();
        world.follow(id).unwrap();
        for _ in 0..15 * DAYS {
            if world.moment_kind(id) == Some(MomentKind::Promotion) {
                return (world, id);
            }
            if !world.alive(id) {
                break;
            }
            world.advance_day();
        }
    }
    panic!("never asked");
}

#[test]
fn an_answer_and_a_delegation_replay() {
    let (mut world, id) = until_asked();
    world.answer(id, Some(0)).unwrap();
    world.delegate(id, MomentKind::Promotion, true).unwrap();
    live(&mut world, 40);
    let loaded = replay::restore(&replay::encode(&world)).unwrap();
    assert_eq!(replay::state_digest(&loaded), replay::state_digest(&world));
    assert!(loaded.campaign().unwrap().delegated(MomentKind::Promotion));
    assert!(!loaded.campaign().unwrap().delegated(MomentKind::Match));
}

#[test]
fn with_everything_delegated_a_seat_changes_nothing() {
    for seed in 1..=3 {
        let (mut seat, mut none) = (game(seed, true, true), game(seed, true, true));
        let id = seat
            .residents(0)
            .find(|&id| (30..40).contains(&seat.person(id).age(0)))
            .unwrap();
        seat.follow(id).unwrap();
        for kind in MomentKind::ALL {
            seat.delegate(id, kind, true).unwrap();
        }
        live(&mut seat, 8 * DAYS);
        live(&mut none, 8 * DAYS);
        assert_eq!(replay::state_digest(&seat), replay::state_digest(&none));
    }
}

#[test]
fn every_passed_over_candidate_has_a_rise_that_points_at_it() {
    let mut world = game(4, true, false);
    live(&mut world, 12 * DAYS);
    let events: Vec<_> = world.campaign().unwrap().events().collect();
    let passed: Vec<usize> = events
        .iter()
        .filter(|event| event.kind == EventKind::Career && event.text.contains("tenía más mérito"))
        .map(|event| event.id)
        .collect();
    assert!(!passed.is_empty(), "nobody was ever passed over");
    for id in passed {
        assert!(events
            .iter()
            .any(|event| event.cause == Some(id) && event.text.contains(" ascendió de ")));
    }
}
