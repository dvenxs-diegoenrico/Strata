//! Promotions (`data/world/promotions.json`, option `promotions`): whole islands, saves and seats.
use strata_sim::campaign::{CampaignOptions, Difficulty, EventKind, MomentKind};
use strata_sim::demo_world::World;
use strata_sim::replay;

const DAYS: u32 = 336;

fn game(seed: u32, promotions: bool, choices: bool) -> World {
    let options = CampaignOptions {
        promotions,
        choices,
        // Promotions alone: the later kinds of moment are not theirs.
        surprises: false,
        childhood: false,
        childhood_surprises: false,
        deals: false,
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
        // The later kinds belong to `surprises`, which this game does not have.
        for &kind in MomentKind::ALL[..3]
            .iter()
            .chain(&[MomentKind::Visit, MomentKind::Custom])
        {
            seat.delegate(id, kind, true).unwrap();
        }
        live(&mut seat, 8 * DAYS);
        live(&mut none, 8 * DAYS);
        assert_eq!(replay::state_digest(&seat), replay::state_digest(&none));
    }
}

/// Ten years with choices, promotions and surprises, following whoever ranks highest among the
/// young of the first town.
fn ten_years(seed: u32, mut each_day: impl FnMut(&mut World, usize)) -> World {
    let options = CampaignOptions {
        choices: true,
        promotions: true,
        surprises: true,
        ..CampaignOptions::GAME
    };
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
    live(&mut world, 60);
    let mut id = usize::MAX;
    for _ in 60..10 * DAYS {
        if id == usize::MAX || !world.alive(id) {
            let campaign = world.campaign().unwrap();
            let rank = |id: usize| campaign.job(id).map_or(0, |job| job.rank);
            id = world
                .residents(0)
                .filter(|&id| (16..45).contains(&world.person(id).age(world.month())))
                .max_by_key(|&id| (rank(id), std::cmp::Reverse(id)))
                .unwrap();
            world.follow(id).unwrap();
        }
        each_day(&mut world, id);
        world.advance_day();
    }
    world
}

#[test]
fn promotions_and_surprises_live_together() {
    // Accusations are rare: the search starts at an island whose followed life meets both (with
    // credit in the game, none between 15 and 60 does).
    for seed in 79..=125 {
        let mut coins = None;
        let mut answered = [0; MomentKind::ALL.len()];
        let mut answers = 0;
        let world = ten_years(seed, |world, id| {
            let total = world.campaign().unwrap().total_coins();
            assert_eq!(*coins.get_or_insert(total), total);
            if let Some(kind) = world.moment_kind(id) {
                // The options in turn, or character when one is blocked.
                let card = world.moment(id).unwrap();
                let option = answers % card.options.len();
                let open = card.options[option].blocked.is_none();
                world.answer(id, open.then_some(option)).unwrap();
                answers += 1;
                answered[kind as usize] += 1;
            }
        });
        let (loaded, fidelity) = replay::restore_checked(&replay::encode(&world)).unwrap();
        assert_eq!(fidelity, replay::Fidelity::Verified);
        assert_eq!(replay::state_digest(&loaded), replay::state_digest(&world));
        let (a, b) = (world.campaign().unwrap(), loaded.campaign().unwrap());
        assert_eq!(Some(a.total_coins()), coins);
        assert_eq!(a.total_coins(), b.total_coins());
        assert_eq!(a.choice_totals(), b.choice_totals());
        // Nothing is delegated, so each promotion counted was also asked.
        let totals = a.choice_totals();
        assert_eq!(
            totals.asked[MomentKind::Promotion as usize],
            totals.promotions
        );
        let met = |kind: MomentKind| answered[kind as usize] > 0;
        if met(MomentKind::Promotion) && met(MomentKind::Accusation) {
            return;
        }
    }
    panic!("no life was asked about both layers");
}

#[test]
fn promotions_left_to_character_are_counted_too() {
    for seed in 1..=8 {
        let world = ten_years(seed, |world, id| {
            let campaign = world.campaign().unwrap();
            if !campaign.delegated(MomentKind::Promotion) {
                world.delegate(id, MomentKind::Promotion, true).unwrap();
            }
        });
        let totals = world.campaign().unwrap().choice_totals();
        assert_eq!(totals.promotions, 0, "nobody was asked");
        if totals.asked[MomentKind::Promotion as usize] > 0 {
            return;
        }
    }
    panic!("nobody ever gave or was offered a seat");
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
