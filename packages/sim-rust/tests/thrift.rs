//! Thrift (`data/world/thrift.json`, option `thrift`) in whole islands. The rule itself is tested
//! in `campaign/thrift`.
use strata_sim::campaign::{CampaignOptions, Difficulty};
use strata_sim::demo_world::World;
use strata_sim::replay;

const YEAR: u32 = 336;

fn island(seed: u32, thrift: bool, years: u32) -> World {
    let options = CampaignOptions {
        thrift,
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
fn a_save_plays_back_the_same_with_it_and_without_it() {
    for on in [true, false] {
        let world = island(7, on, 30);
        let (back, fidelity) = replay::restore_checked(&replay::encode(&world)).unwrap();
        assert_eq!(fidelity, replay::Fidelity::Verified);
        assert_eq!(back.campaign().unwrap().thrift_enabled(), on);
        assert_eq!(replay::state_digest(&back), replay::state_digest(&world));
    }
}
