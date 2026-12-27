//! Necessity (`campaign/necessity.rs`): households feel their hunger together.
use strata_sim::campaign::{CampaignOptions, Difficulty};
use strata_sim::demo_world::World;
use strata_sim::replay;

const DAYS: u32 = 336;
const ON: CampaignOptions = CampaignOptions {
    necessity: true,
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
fn necessity_is_out_of_the_game_until_it_is_calibrated() {
    const { assert!(!CampaignOptions::GAME.necessity && !CampaignOptions::ALL.necessity) };
    let world = game(42, 1, CampaignOptions::GAME);
    let campaign = world.campaign().unwrap();
    assert!(!campaign.necessity_enabled());
}

#[test]
fn no_coin_is_made_or_lost() {
    let mut world = World::new_seeded_campaign(7, 1_100, Difficulty::Gentle, ON);
    let total = world.campaign().unwrap().total_coins();
    let plain = game(7, 0, CampaignOptions::GAME);
    assert_eq!(total, plain.campaign().unwrap().total_coins());
    for day in 0..40 * DAYS {
        world.advance_day();
        assert_eq!(world.campaign().unwrap().total_coins(), total, "day {day}");
    }
}

#[test]
fn a_game_with_necessity_replays_exactly_and_opens_the_second_flag_word() {
    let word = |bytes: &[u8], at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
    let world = game(5, 40, ON);
    let bytes = replay::encode(&world);
    // The first word is full: its last bit says a second one follows the 56-byte header.
    assert_eq!(word(&bytes, 28) >> 31, 1);
    assert_eq!(
        word(&bytes, 56),
        1,
        "necessity is the second word's first flag"
    );
    let (restored, fidelity) = replay::restore_checked(&bytes).unwrap();
    assert_eq!(fidelity, replay::Fidelity::Verified);
    assert!(restored.campaign().unwrap().necessity_enabled());
    assert_eq!(restored.towns(), world.towns());
    let (a, b) = (world.campaign().unwrap(), restored.campaign().unwrap());
    assert!(a.events().eq(b.events()));
    // Without it the save is as it always was: no bit, no word.
    let plain = game(5, 3, CampaignOptions::GAME);
    let off = replay::encode(&plain);
    assert_eq!(word(&off, 28) >> 31, 0);
    let on = replay::encode(&game(5, 3, ON));
    assert_eq!(on.len(), off.len() + 4);
}

#[test]
fn a_long_game_keeps_both_extra_words_in_order() {
    let mut world = World::new_seeded_campaign(5, 1_100, Difficulty::Gentle, ON);
    world
        .use_end_month(strata_sim::demo_world::LONG_END_MONTH)
        .unwrap();
    for _ in 0..3 * DAYS {
        world.advance_day();
    }
    let bytes = replay::encode(&world);
    let word = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
    assert_eq!(word(56), strata_sim::demo_world::LONG_END_MONTH);
    assert_eq!(word(60), 1);
    let (restored, fidelity) = replay::restore_checked(&bytes).unwrap();
    assert_eq!(fidelity, replay::Fidelity::Verified);
    assert!(restored.campaign().unwrap().necessity_enabled());
    assert_eq!(restored.end_month(), world.end_month());
}

#[test]
fn fewer_founders_starve_beside_bread_they_cannot_pay() {
    // The first 25 years, where a third of two centuries' hunger deaths fall.
    let (mut with, mut without) = (0, 0);
    for seed in 1..=4 {
        let dead = |options| {
            game(seed, 25, options)
                .campaign()
                .unwrap()
                .hunger_deaths()
                .unaffordable
        };
        with += dead(ON);
        without += dead(CampaignOptions::GAME);
    }
    assert!(
        with * 100 < without * 88,
        "with necessity {with}, without {without}"
    );
}
