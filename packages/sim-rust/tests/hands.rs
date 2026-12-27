//! Hands (`campaign/hands.rs`): a town's workers shared among fields, sea, woods, works and watch.
use strata_sim::campaign::{CampaignOptions, Difficulty};
use strata_sim::demo_world::{World, LONG_END_MONTH};
use strata_sim::hash::Hasher;
use strata_sim::replay;

/// Offset of the first extra flag word in a layout-2 save, and of the first word after the header.
const EXTRA: usize = 28;
const HEADER: usize = 8 + 12 * 4;
const MORE_FLAGS: u32 = 1 << 31;
const HANDS: CampaignOptions = CampaignOptions {
    hands: true,
    ..CampaignOptions::GAME
};
const BOTH: CampaignOptions = CampaignOptions {
    posts: true,
    ..CampaignOptions::GAME
};

fn start(seed: u32, options: CampaignOptions) -> World {
    World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options)
}

fn live(world: &mut World, days: u32) {
    for _ in 0..days {
        world.advance_day();
    }
}

fn word(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
}

/// The save with a word changed or cut, and its checksum made good again.
fn resealed(bytes: &[u8], change: impl FnOnce(&mut Vec<u8>)) -> Vec<u8> {
    let mut data = bytes[..bytes.len() - 8].to_vec();
    change(&mut data);
    for part in Hasher::default().bytes(&data).digest_parts() {
        data.extend_from_slice(&part.to_le_bytes());
    }
    data
}

#[test]
fn both_layers_are_off_in_the_game() {
    const { assert!(!CampaignOptions::GAME.hands && !CampaignOptions::GAME.posts) };
    const { assert!(!CampaignOptions::ALL.hands && !CampaignOptions::ALL.posts) };
}

#[test]
fn a_save_remembers_both_layers() {
    for (options, hands, posts) in [
        (CampaignOptions::GAME, false, false),
        (HANDS, true, false),
        (BOTH, true, true),
    ] {
        for long in [false, true] {
            let mut world = start(42, options);
            if long {
                world.use_end_month(LONG_END_MONTH).unwrap();
            }
            live(&mut world, 40);
            let loaded = replay::restore(&replay::encode(&world)).unwrap();
            let campaign = loaded.campaign().unwrap();
            assert_eq!(campaign.hands_enabled(), hands);
            assert_eq!(campaign.posts_enabled(), posts);
            assert_eq!(loaded.end_month(), world.end_month());
            assert_eq!(replay::state_digest(&loaded), replay::state_digest(&world));
        }
    }
}

#[test]
fn hands_bring_the_layers_they_need() {
    let world = start(
        42,
        CampaignOptions {
            posts: true,
            ..CampaignOptions::NONE
        },
    );
    let campaign = world.campaign().unwrap();
    assert!(campaign.hands_enabled() && campaign.state_enabled() && campaign.justice_enabled());
    assert!(campaign.polity_enabled() && campaign.ecology_enabled());
    assert!(replay::restore(&replay::encode(&world)).is_ok());
}

#[test]
fn a_save_without_them_has_no_second_word() {
    let mut world = start(42, CampaignOptions::GAME);
    live(&mut world, 1);
    let bytes = replay::encode(&world);
    assert_eq!(word(&bytes, EXTRA) & MORE_FLAGS, 0);
    assert_eq!(bytes.len(), HEADER + 8);
    let mut world = start(42, HANDS);
    live(&mut world, 1);
    let bytes = replay::encode(&world);
    assert_ne!(word(&bytes, EXTRA) & MORE_FLAGS, 0);
    assert_eq!(bytes.len(), HEADER + 4 + 8);
    assert_eq!(word(&bytes, HEADER), 2);
}

#[test]
fn a_second_word_that_makes_no_sense_is_refused() {
    let bytes = replay::encode(&start(42, HANDS));
    let with = |value: u32| {
        resealed(&bytes, |data| {
            data[HEADER..HEADER + 4].copy_from_slice(&value.to_le_bytes());
        })
    };
    assert!(replay::restore(&with(2)).is_ok());
    // An unknown layer, nothing at all, and posts without the hands they run.
    for value in [2 | 1 << 20, 0, 4] {
        assert!(replay::restore(&with(value)).is_err(), "{value}");
    }
}

#[test]
fn a_second_word_cut_short_is_refused() {
    let bytes = replay::encode(&start(42, HANDS));
    for left in 0..4 {
        let cut = resealed(&bytes, |data| data.truncate(HEADER + left));
        assert!(replay::restore(&cut).is_err(), "{left}");
    }
}
