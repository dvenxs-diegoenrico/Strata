//! Drive (`campaign/drive.rs`): need and ambition say what people do with a week, comfort only lifts
//! the mood. Who picks what is tested beside the rule; here, what a whole game keeps.
use strata_sim::campaign::{CampaignOptions, Difficulty};
use strata_sim::demo_world::World;
use strata_sim::replay;

const DAYS: u32 = 336;
const ON: CampaignOptions = CampaignOptions::GAME;
/// The game as it was before the layer.
const OFF: CampaignOptions = CampaignOptions {
    drive: false,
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
fn drive_is_part_of_new_games_and_can_be_left_out() {
    // On in the game and in the Lab's `all` since 2026-12-28 (the user's decision; PROGRESS.md).
    const { assert!(CampaignOptions::GAME.drive && CampaignOptions::ALL.drive) };
    assert!(game(42, 0, ON).campaign().unwrap().drive_enabled());
    assert!(!game(42, 0, OFF).campaign().unwrap().drive_enabled());
}

#[test]
fn no_coin_is_made_or_lost() {
    let mut world = game(7, 0, ON);
    let total = world.campaign().unwrap().total_coins();
    assert_eq!(total, game(7, 0, OFF).campaign().unwrap().total_coins());
    for day in 0..30 * DAYS {
        world.advance_day();
        assert_eq!(world.campaign().unwrap().total_coins(), total, "day {day}");
    }
}

#[test]
fn a_game_with_drive_replays_exactly_and_keeps_its_flag() {
    let word = |bytes: &[u8]| u32::from_le_bytes(bytes[56..60].try_into().unwrap());
    for (options, on) in [(ON, true), (OFF, false)] {
        let world = game(5, 30, options);
        let bytes = replay::encode(&world);
        assert_eq!(word(&bytes) >> 9 & 1 == 1, on);
        let (restored, fidelity) = replay::restore_checked(&bytes).unwrap();
        assert_eq!(fidelity, replay::Fidelity::Verified);
        assert_eq!(restored.campaign().unwrap().drive_enabled(), on);
        let (a, b) = (world.campaign().unwrap(), restored.campaign().unwrap());
        assert!(a.events().eq(b.events()));
    }
}
