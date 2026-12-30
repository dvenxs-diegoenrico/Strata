//! Shelter and fending for oneself (`campaign/refuge.rs`, `campaign/survival.rs`) on whole islands.
use strata_sim::campaign::{CampaignOptions, Difficulty, EventKind, Fend};
use strata_sim::demo_world::World;
use strata_sim::replay::{self, Fidelity};

const YEAR: u32 = 336;
const OFF: CampaignOptions = CampaignOptions {
    survival: false,
    refuge: false,
    ..CampaignOptions::GAME
};
const ON: CampaignOptions = CampaignOptions::GAME;

fn game(seed: u32, options: CampaignOptions) -> World {
    World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options)
}

fn after(seed: u32, options: CampaignOptions, years: u32) -> World {
    let mut world = game(seed, options);
    for _ in 0..years * YEAR {
        world.advance_day();
    }
    world
}

#[test]
fn both_are_in_the_game() {
    const { assert!(CampaignOptions::GAME.survival && CampaignOptions::GAME.refuge) };
    const { assert!(CampaignOptions::ALL.survival && CampaignOptions::ALL.refuge) };
}

#[test]
fn coins_and_people_add_up_and_the_save_replays_exactly() {
    let mut world = game(5, ON);
    let total = world.campaign().unwrap().total_coins();
    for day in 0..60 * YEAR {
        world.advance_day();
        assert_eq!(world.campaign().unwrap().total_coins(), total, "day {day}");
    }
    let bytes = replay::encode(&world);
    let word = u32::from_le_bytes(bytes[56..60].try_into().unwrap());
    assert_eq!(word >> 15 & 3, 3, "bits 15 and 16 of the second flag word");
    let (restored, fidelity) = replay::restore_checked(&bytes).unwrap();
    assert_eq!(fidelity, Fidelity::Verified);
    let (a, b) = (world.campaign().unwrap(), restored.campaign().unwrap());
    assert_eq!(a.survival_totals(), b.survival_totals());
    assert_eq!(a.refuge_totals(), b.refuge_totals());
    let (seek, taken) = (a.survival_totals(), a.refuge_totals());
    assert!(seek.good_days > 0 && seek.good_days < seek.days, "{seek:?}");
    assert!(seek.by_way.iter().all(|&days| days > 0), "{seek:?}");
    assert!(taken.family > 0 && taken.neighbours > 0, "{taken:?}");
}

#[test]
fn each_works_without_the_other_and_neither_shows_when_off() {
    for (survival, refuge) in [(true, false), (false, true), (false, false)] {
        let options = CampaignOptions {
            survival,
            refuge,
            ..OFF
        };
        let world = after(5, options, 15);
        let campaign = world.campaign().unwrap();
        assert_eq!(campaign.survival_enabled(), survival);
        assert_eq!(campaign.refuge_enabled(), refuge);
        let told = |kind| campaign.events().any(|event| event.kind == kind);
        assert_eq!(told(EventKind::Survival), survival);
        assert_eq!(told(EventKind::Refuge), refuge);
        let bytes = replay::encode(&world);
        let (_, fidelity) = replay::restore_checked(&bytes).unwrap();
        assert_eq!(fidelity, Fidelity::Verified);
    }
}

#[test]
fn what_the_player_decided_is_in_the_save() {
    let mut world = after(5, ON, 1);
    let twelve = world
        .people()
        .find(|(_, person)| person.died.is_none() && person.age(world.month()) == 12);
    let id = twelve.unwrap().0;
    world.follow(id).unwrap();
    for choice in [
        Fend::Way(2),
        Fend::Alone,
        Fend::TakenIn,
        Fend::Way(1),
        Fend::Alone,
    ] {
        world.fend(id, choice).unwrap();
    }
    let (restored, _) = replay::restore_checked(&replay::encode(&world)).unwrap();
    let campaign = restored.campaign().unwrap();
    assert_eq!(campaign.chosen_way(id), Some(1));
    assert_eq!(campaign.would_live_alone(id), Some(true));
}
