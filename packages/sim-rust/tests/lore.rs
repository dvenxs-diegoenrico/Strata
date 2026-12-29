//! Lore (`campaign/discoveries/lore.rs`): every trade teaches its town, so the land and office careers
//! no longer hold the island back.
use strata_sim::campaign::{CampaignOptions, Difficulty};
use strata_sim::demo_world::World;
use strata_sim::replay;

const DAYS: u32 = 336;
const ON: CampaignOptions = CampaignOptions {
    land: true,
    offices: true,
    lore: true,
    ..CampaignOptions::GAME
};
const OFF: CampaignOptions = CampaignOptions { lore: false, ..ON };

fn game(seed: u32, years: u32, options: CampaignOptions) -> World {
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
    for _ in 0..years * DAYS {
        world.advance_day();
    }
    world
}

#[test]
fn a_save_remembers_the_layer() {
    let word = |bytes: &[u8]| u32::from_le_bytes(bytes[56..60].try_into().unwrap());
    for (options, on) in [(ON, true), (OFF, false)] {
        let world = game(5, 3, options);
        let bytes = replay::encode(&world);
        assert_eq!(word(&bytes) >> 15 & 1 == 1, on);
        let (restored, fidelity) = replay::restore_checked(&bytes).unwrap();
        assert_eq!(fidelity, replay::Fidelity::Verified);
        assert_eq!(restored.campaign().unwrap().lore_enabled(), on);
    }
}

#[test]
fn it_needs_what_towns_know_and_somebody_new_to_teach() {
    let enabled = |options| game(1, 0, options).campaign().unwrap().lore_enabled();
    let lone = CampaignOptions {
        lore: true,
        ..CampaignOptions::NONE
    };
    assert!(!enabled(lone));
    assert!(!enabled(CampaignOptions {
        careers: true,
        discoveries: true,
        ..lone
    }));
    assert!(enabled(CampaignOptions {
        careers: true,
        discoveries: true,
        land: true,
        ..lone
    }));
}

/// The first year an island enters each era, on three islands: with nobody but craftsmen, merchants and
/// priests teaching, the age of farming waits for decades.
#[test]
fn islands_whose_every_trade_teaches_leave_the_first_era_sooner() {
    let first = |seed, options| {
        let world = game(seed, 40, options);
        let eras = world.campaign().unwrap().era_history().to_vec();
        eras.iter()
            .find(|&&(_, era)| era >= 1)
            .map_or(40, |&(day, _)| day / DAYS)
    };
    std::thread::scope(|scope| {
        let runs =
            [1, 2, 3].map(|seed| scope.spawn(move || (seed, first(seed, ON), first(seed, OFF))));
        for run in runs {
            let (seed, on, off) = run.join().unwrap();
            assert!(
                on < off,
                "island {seed}: year {on} with the layer, {off} without"
            );
        }
    });
}
