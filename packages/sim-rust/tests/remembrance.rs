//! Days of remembrance (`campaign/remembrance.rs`) in whole games: they are saved, played back, and without
//! them nothing changes.
use strata_sim::campaign::{CampaignOptions, Difficulty, EventKind};
use strata_sim::demo_world::World;
use strata_sim::replay;

const DAYS: u32 = 336;
const ON: CampaignOptions = CampaignOptions {
    remembrance: true,
    ..CampaignOptions::GAME
};
const OFF: CampaignOptions = CampaignOptions {
    remembrance: false,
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
        assert_eq!(word(&bytes) >> 18 & 1 == 1, on);
        let (restored, fidelity) = replay::restore_checked(&bytes).unwrap();
        assert_eq!(fidelity, replay::Fidelity::Verified);
        assert_eq!(restored.campaign().unwrap().remembrance_enabled(), on);
    }
}

/// Until the first day is kept a town that will remember lives as one that will not.
#[test]
fn nothing_changes_before_there_is_something_to_keep() {
    let mut with = game(1, 0, ON);
    let mut without = game(1, 0, OFF);
    let kept = |world: &World| world.campaign().unwrap().remembrance_totals().kept;
    for _ in 0..40 * DAYS {
        with.advance_day();
        if kept(&with) > 0 {
            break;
        }
        without.advance_day();
        assert_eq!(with.population(), without.population());
    }
    assert!(kept(&with) > 0, "forty years with nothing to remember");
    let told = |world: &World| {
        let mut events = world.campaign().unwrap().events();
        events.any(|event| event.kind == EventKind::Remembrance)
    };
    assert!(told(&with) && !told(&without));
}

/// Saved the day before one is kept, it is kept the same after loading.
#[test]
fn saved_on_the_eve_it_goes_on_the_same() {
    let mut world = game(1, 0, ON);
    let eve = |world: &World| {
        let campaign = world.campaign().unwrap();
        (0..world.town_count()).any(|town| campaign.next_kept(town).is_some_and(|(_, to)| to == 1))
    };
    while !eve(&world) {
        world.advance_day();
        assert!(
            world.month() < 40 * 12,
            "forty years with nothing to remember"
        );
    }
    let mut again = replay::restore(&replay::encode(&world)).unwrap();
    for _ in 0..DAYS {
        world.advance_day();
        again.advance_day();
    }
    assert_eq!(replay::state_digest(&world), replay::state_digest(&again));
    let (one, other) = (world.campaign().unwrap(), again.campaign().unwrap());
    assert!(one.remembrance_totals().kept > 0);
    assert_eq!(one.remembrance_totals(), other.remembrance_totals());
    for id in (0..world.town_count()).flat_map(|town| world.residents(town)) {
        assert_eq!(one.holds_of(id), other.holds_of(id));
    }
}
