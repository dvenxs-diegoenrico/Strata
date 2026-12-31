//! Customs (`campaign/customs.rs`) in whole games: they are saved and played back, no coin is lost, and
//! without them nothing changes.
use strata_sim::campaign::{CampaignOptions, Difficulty, EventKind, MomentKind};
use strata_sim::demo_world::World;
use strata_sim::replay;

const DAYS: u32 = 336;
const ON: CampaignOptions = CampaignOptions {
    customs: true,
    ..CampaignOptions::GAME
};
const OFF: CampaignOptions = CampaignOptions {
    customs: false,
    ..ON
};

fn game(seed: u32, days: u32, options: CampaignOptions) -> World {
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
    for _ in 0..days {
        world.advance_day();
    }
    world
}

#[test]
fn a_save_remembers_the_layer() {
    let word = |bytes: &[u8]| u32::from_le_bytes(bytes[56..60].try_into().unwrap());
    for (options, on) in [(ON, true), (OFF, false)] {
        let world = game(5, DAYS, options);
        let bytes = replay::encode(&world);
        assert_eq!(word(&bytes) >> 21 & 1 == 1, on);
        let (restored, fidelity) = replay::restore_checked(&bytes).unwrap();
        assert_eq!(fidelity, replay::Fidelity::Verified);
        assert_eq!(restored.campaign().unwrap().customs_enabled(), on);
    }
}

/// Until the first one begins, a town that could have customs lives as one that could not.
#[test]
fn nothing_changes_before_somebody_begins_one() {
    let mut with = game(1, 0, ON);
    let mut without = game(1, 0, OFF);
    let begun = |world: &World| {
        let totals = world.campaign().unwrap().custom_totals();
        totals.begun.iter().sum::<u32>()
    };
    for day in 1..=40 * DAYS {
        with.advance_day();
        if begun(&with) > 0 {
            break;
        }
        without.advance_day();
        if day % 28 == 0 {
            let count = |world: &World| world.campaign().unwrap().events().count();
            assert_eq!(count(&with), count(&without), "day {day}");
        }
    }
    assert!(begun(&with) > 0, "forty years and nobody began one");
    let told = |world: &World| {
        let mut events = world.campaign().unwrap().events();
        events.any(|event| event.kind == EventKind::Custom)
    };
    assert!(told(&with) && !told(&without));
}

/// Coins are the same every day, and a game saved on the eve of a table goes on the same.
#[test]
fn tables_keep_the_coins_and_a_save_of_the_eve() {
    let mut world = game(1, 0, ON);
    let coins = world.campaign().unwrap().total_coins();
    let eve = |world: &World| {
        let campaign = world.campaign().unwrap();
        (0..world.town_count()).any(|town| {
            let next = campaign.next_table(world, town);
            next.is_some_and(|(table, to)| to == 1 && !table.eats.is_empty())
        })
    };
    while !eve(&world) {
        world.advance_day();
        assert!(world.month() < 60 * 12, "sixty years and nobody ate at one");
    }
    let mut again = replay::restore(&replay::encode(&world)).unwrap();
    for _ in 0..DAYS {
        world.advance_day();
        again.advance_day();
        assert_eq!(world.campaign().unwrap().total_coins(), coins);
    }
    assert!(world.campaign().unwrap().custom_totals().fed > 0);
    assert_eq!(replay::state_digest(&world), replay::state_digest(&again));
}

/// With everything left to character, following somebody changes nothing.
#[test]
fn a_seat_left_to_character_lives_the_same_history() {
    let mut seat = game(1, 0, ON);
    let mut without = game(1, 0, ON);
    let id = seat.people().find(|(_, person)| person.age(0) == 20);
    let id = id.unwrap().0;
    seat.follow(id).unwrap();
    for kind in seat.campaign().unwrap().moment_kinds() {
        seat.delegate(id, kind, true).unwrap();
    }
    for _ in 0..30 * DAYS {
        if !seat.alive(id) {
            break;
        }
        if seat.year_due(id) {
            seat.begin_year(id).unwrap();
        }
        seat.advance_day();
        without.advance_day();
    }
    let customs = |world: &World| {
        let campaign = world.campaign().unwrap();
        (campaign.custom_totals(), campaign.total_coins())
    };
    assert_eq!(customs(&seat), customs(&without));
}

/// Leaving customs to character is an order a save keeps; without them there is nothing to leave.
#[test]
fn leaving_them_to_character_is_saved() {
    let mut world = game(5, 1, ON);
    let id = world.people().next().unwrap().0;
    world.follow(id).unwrap();
    world.delegate(id, MomentKind::Custom, true).unwrap();
    let restored = replay::restore(&replay::encode(&world)).unwrap();
    let campaign = restored.campaign().unwrap();
    assert!(campaign.delegated(MomentKind::Custom) && !campaign.delegated(MomentKind::Rent));
    let mut without = game(5, 1, OFF);
    without.follow(id).unwrap();
    assert!(without.delegate(id, MomentKind::Custom, true).is_err());
}
