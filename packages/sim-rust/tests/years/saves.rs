//! The layer and its orders in a save, a share code and a replay.
use super::*;
use strata_sim::campaign::Activity;
use strata_sim::hash::Hasher;
use strata_sim::lab;

#[test]
fn the_layer_is_on_in_the_game() {
    const { assert!(CampaignOptions::GAME.choices && CampaignOptions::ALL.choices) };
}

#[test]
fn a_save_remembers_the_layer() {
    for options in [ON, CampaignOptions::GAME] {
        let world = game(3, 1, options);
        let back = replay::restore(&replay::encode(&world)).unwrap();
        assert_eq!(back.campaign().unwrap().choices_enabled(), options.choices);
        assert_eq!(replay::state_digest(&back), replay::state_digest(&world));
    }
}

#[test]
fn the_lab_can_switch_the_layer_on_alone() {
    let options = lab::parse_rules("choices").unwrap();
    assert_eq!(options.names(), ["choices"]);
    let code = lab::share_code(3, &options);
    assert_eq!(lab::parse_share_code(&code).unwrap(), (3, options));
}

#[test]
fn plans_replay_to_the_same_world() {
    let (mut world, id) = healthy_adult();
    for day in 0..5 * DAYS {
        if !world.alive(id) {
            break;
        }
        if world.year_due(id) {
            plan(&mut world, id, day as usize);
        } else if day % 100 == 50 {
            let chosen = world.year_page(id).unwrap().options;
            for option in chosen.iter().filter(|option| option.chosen) {
                world.lean(id, option.index, false).unwrap();
            }
            plan(&mut world, id, day as usize);
        }
        world.advance_day();
    }
    let back = replay::restore(&replay::encode(&world)).unwrap();
    assert_eq!(replay::state_digest(&back), replay::state_digest(&world));
    assert_eq!(back.year_page(id), world.year_page(id));
}

/// The save with its last order replaced, sealed again.
fn forged(bytes: &[u8], tag: u8, target: u32) -> Vec<u8> {
    let mut data = bytes[..bytes.len() - 8].to_vec();
    let at = data.len() - 5;
    data[at] = tag;
    data[at + 1..].copy_from_slice(&target.to_le_bytes());
    for part in Hasher::default().bytes(&data).digest_parts() {
        data.extend_from_slice(&part.to_le_bytes());
    }
    data
}

#[test]
fn a_forged_year_is_refused() {
    let (mut world, person) = healthy_adult();
    let study = leaning(&world, person, "Estudiar").index;
    world.lean(person, study, true).unwrap();
    let bytes = replay::encode(&world);
    let id = person as u32;
    let good = id << 7 | (study as u32) << 1 | 1;
    assert!(replay::restore(&forged(&bytes, 209, good)).is_ok());
    assert!(replay::restore(&forged(&bytes, 211, id)).is_ok());
    for target in [id << 7 | 63 << 1 | 1, (id + 1) << 7 | 5, u32::MAX] {
        assert!(replay::restore(&forged(&bytes, 209, target)).is_err());
    }
    for target in [id + 1, u32::MAX] {
        assert!(replay::restore(&forged(&bytes, 211, target)).is_err());
    }
    // A game without the layer has no years to plan.
    let without = CampaignOptions {
        choices: false,
        ..CampaignOptions::GAME
    };
    let mut off = game(5, 0, without);
    let person = off.villager(0, None).unwrap();
    off.follow(person).unwrap();
    off.decide(person, Activity::Rest).unwrap();
    let bytes = replay::encode(&off);
    let id = person as u32;
    let good = id << 7 | (study as u32) << 1 | 1;
    assert!(replay::restore(&bytes).is_ok());
    assert!(replay::restore(&forged(&bytes, 209, good)).is_err());
    assert!(replay::restore(&forged(&bytes, 211, id)).is_err());
}
