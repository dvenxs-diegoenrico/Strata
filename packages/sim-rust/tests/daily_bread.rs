//! Daily bread (`data/world/daily_bread.json`, option `daily_bread`) in whole islands. Each of its
//! three parts is tested in `campaign/daily_bread` and `campaign/holdings/tests.rs`.
use strata_sim::campaign::{CampaignOptions, Difficulty};
use strata_sim::demo_world::World;
use strata_sim::replay;

const YEAR: u32 = 336;

fn island(seed: u32, daily_bread: bool, years: u32) -> World {
    let options = CampaignOptions {
        daily_bread,
        // Its islands were chosen before towns could found others and strike coin (PROGRESS).
        charters: false,
        districts: false,
        mint: false,
        era_rules: false,
        ..CampaignOptions::GAME
    };
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
    let coins = world.campaign().unwrap().total_coins();
    for day in 0..years * YEAR {
        world.advance_day();
        if day % 7 == 0 {
            assert_eq!(world.campaign().unwrap().total_coins(), coins, "day {day}");
        }
    }
    world
}

#[test]
fn it_is_in_the_game_and_in_all() {
    const { assert!(CampaignOptions::GAME.daily_bread && CampaignOptions::ALL.daily_bread) };
    assert!(island(3, true, 0).campaign().unwrap().daily_bread_enabled());
    assert!(!island(3, false, 0)
        .campaign()
        .unwrap()
        .daily_bread_enabled());
}

/// Fewer die for want of coin, over islands where few did, some did and hundreds did, and no coin
/// is made on the way (`island` counts it every week).
#[test]
fn fewer_starve_because_they_cannot_pay_their_bread() {
    let lived = [4, 7, 10, 17].map(|seed| {
        std::thread::spawn(move || {
            [true, false].map(|on| {
                let world = island(seed, on, 60);
                world.campaign().unwrap().hunger_deaths().unaffordable
            })
        })
    });
    let dead = lived.map(|island| island.join().unwrap());
    let [with, without] = [0, 1].map(|n| dead.iter().map(|island| island[n]).sum::<u32>());
    assert!(with * 2 < without, "with and without: {dead:?}");
}

#[test]
fn a_save_plays_back_the_same_with_it_and_without_it() {
    for on in [true, false] {
        let world = island(7, on, 12);
        let (back, fidelity) = replay::restore_checked(&replay::encode(&world)).unwrap();
        assert_eq!(fidelity, replay::Fidelity::Verified);
        assert_eq!(back.campaign().unwrap().daily_bread_enabled(), on);
        assert_eq!(replay::state_digest(&back), replay::state_digest(&world));
    }
}
