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
fn a_game_with_necessity_replays_exactly_and_uses_extra_flag_30() {
    let world = game(5, 40, ON);
    let bytes = replay::encode(&world);
    let extra = u32::from_le_bytes(bytes[28..32].try_into().unwrap());
    assert_eq!(extra >> 30 & 1, 1);
    let (restored, fidelity) = replay::restore_checked(&bytes).unwrap();
    assert_eq!(fidelity, replay::Fidelity::Verified);
    let (a, b) = (world.campaign().unwrap(), restored.campaign().unwrap());
    assert_eq!(restored.towns(), world.towns());
    assert!(a.events().eq(b.events()));
    let off = replay::encode(&game(5, 3, CampaignOptions::GAME));
    assert_eq!(
        u32::from_le_bytes(off[28..32].try_into().unwrap()) >> 30 & 1,
        0
    );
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
