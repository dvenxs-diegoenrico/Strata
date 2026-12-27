//! The year plan (`data/people/years.json`, option `choices`): the page a followed life gets each
//! birthday, and how what the player picks fills its weeks.
use strata_sim::campaign::{CampaignOptions, Difficulty};
use strata_sim::demo_world::World;
use strata_sim::replay;

const DAYS: u32 = 336;
const ON: CampaignOptions = CampaignOptions {
    choices: true,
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
fn the_layer_is_off_in_the_game() {
    const { assert!(!CampaignOptions::GAME.choices && !CampaignOptions::ALL.choices) };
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
