//! Children and the law (`data/world/minors.json`, option `minors`) in whole islands: a save keeps
//! the layer, and without the gossip it needs it stays off. Why a child takes something and what
//! comes of it are tested in `campaign/minors`.
use strata_sim::campaign::{CampaignOptions, Difficulty};
use strata_sim::demo_world::World;
use strata_sim::replay::{self, Fidelity};

const DAYS: u32 = 336;
const ON: CampaignOptions = CampaignOptions {
    minors: true,
    ..CampaignOptions::GAME
};

fn game(seed: u32, days: u32, options: CampaignOptions) -> World {
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
    for _ in 0..days {
        world.advance_day();
    }
    world
}

#[test]
fn it_starts_off_out_of_the_game_and_out_of_all() {
    const { assert!(!CampaignOptions::GAME.minors && !CampaignOptions::ALL.minors) };
    let campaign = |options| game(3, 0, options).campaign().unwrap().minors_enabled();
    assert!(!campaign(CampaignOptions::GAME));
    assert!(campaign(ON));
}

#[test]
fn the_layer_is_kept_in_a_save() {
    // Somebody has to owe weeks of work, so the save has to bring that back too: it is rare, and no one
    // island is sure to have it.
    let owes = |world: &World| {
        let campaign = world.campaign().unwrap();
        let mut held = world.people().filter_map(|(id, _)| campaign.record_of(id));
        held.any(|record| record.owed.is_some())
    };
    let owing = |seed| {
        let mut world = game(seed, DAYS, ON);
        while !owes(&world) && world.campaign().unwrap().day() < 10 * DAYS {
            world.advance_day();
        }
        owes(&world).then_some(world)
    };
    let world = (1..=12).find_map(owing).expect("weeks of work owed");
    assert!(world.campaign().unwrap().minor_totals().thefts > 0);
    let bytes = replay::encode(&world);
    let (back, fidelity) = replay::restore_checked(&bytes).unwrap();
    assert_eq!(fidelity, Fidelity::Verified);
    assert_eq!(replay::state_digest(&back), replay::state_digest(&world));
    assert!(back.campaign().unwrap().minors_enabled());
    assert_eq!(replay::encode(&back), bytes);
}

#[test]
fn without_what_it_needs_it_stays_off() {
    let without = CampaignOptions {
        rumors: false,
        ..ON
    };
    let world = game(3, 1, without);
    assert!(!world.campaign().unwrap().minors_enabled());
    // Nor does its save ask for it.
    let same = CampaignOptions {
        minors: false,
        ..without
    };
    assert_eq!(replay::encode(&world), replay::encode(&game(3, 1, same)));
}
