// Estas pruebas revisan la cabecera del formato v1 (la palabra de versión), así que escriben v1.
use strata_sim::campaign::{CampaignOptions, Difficulty};
use strata_sim::demo_world::World;
use strata_sim::replay;

fn run(traits: bool, years: u32) -> World {
    let options = CampaignOptions {
        traits,
        ..CampaignOptions::ALL
    };
    let mut world = World::new_campaign_with_options(5, 1_100, Difficulty::Gentle, options);
    for _ in 0..years * 336 {
        world.advance_day();
    }
    world
}

fn version_word(world: &World) -> u32 {
    u32::from_le_bytes(replay::encode_v1(world)[8..12].try_into().unwrap())
}

#[test]
fn the_layer_is_flagged_in_the_version_word_and_round_trips() {
    let world = run(true, 15);
    assert_eq!((version_word(&world) >> 16) & 1, 1, "the traits bit");
    let restored = replay::restore(&replay::encode_v1(&world)).unwrap();
    let campaign = restored.campaign().unwrap();
    assert!(campaign.traits_enabled());
    for town in 0..5 {
        assert_eq!(
            campaign.town_trait(town).unwrap().id,
            world.campaign().unwrap().town_trait(town).unwrap().id
        );
    }
    assert_eq!(restored.tick(), world.tick());
}

#[test]
fn without_the_layer_saves_keep_their_older_version() {
    let world = run(false, 3);
    assert_eq!((version_word(&world) >> 16) & 1, 0, "no traits bit");
    assert!(!replay::restore(&replay::encode_v1(&world))
        .unwrap()
        .campaign()
        .unwrap()
        .traits_enabled());
}

#[test]
fn the_layer_is_deterministic() {
    assert_eq!(
        replay::encode_v1(&run(true, 10)),
        replay::encode_v1(&run(true, 10))
    );
}

#[test]
fn only_with_the_layer_do_towns_build_dikes_by_themselves() {
    let on = run(true, 60);
    let off = run(false, 60);
    let with = on.campaign().unwrap().flood_totals();
    assert!(with.floods >= 2, "the test needs floods to learn from");
    assert!(with.dikes_built > 0, "no town ever built dikes");
    assert_eq!(off.campaign().unwrap().flood_totals().dikes_built, 0);
}
