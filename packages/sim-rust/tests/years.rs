//! Shared decisions and the adult year: the `choices` layer (`campaign/years.rs`).
use strata_sim::campaign::{CampaignOptions, Difficulty};
use strata_sim::demo_world::World;
use strata_sim::{lab, replay};

const DAYS: u32 = 336;

fn game(seed: u32, years: u32, options: CampaignOptions) -> World {
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
    for _ in 0..years * DAYS {
        world.advance_day();
    }
    world
}

#[test]
fn the_layer_is_off_in_the_game() {
    const { assert!(!CampaignOptions::GAME.choices && !CampaignOptions::ALL.choices) };
}

#[test]
fn a_save_remembers_the_layer() {
    let on = CampaignOptions {
        choices: true,
        ..CampaignOptions::GAME
    };
    for options in [on, CampaignOptions::GAME] {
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
