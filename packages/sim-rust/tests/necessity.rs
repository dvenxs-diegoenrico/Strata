//! Necessity (`campaign/necessity.rs`): households feel their hunger together.
use strata_sim::campaign::{CampaignOptions, Difficulty};
use strata_sim::demo_world::World;
use strata_sim::replay;

const DAYS: u32 = 336;
const ON: CampaignOptions = CampaignOptions::GAME;
/// The game as it was before the layer.
const OFF: CampaignOptions = CampaignOptions {
    necessity: false,
    // The other flags of the second word, so that a game without them has no such word.
    temper: false,
    provision: false,
    ..CampaignOptions::GAME
};
/// What a save holds of this layer alone: drive, ties, lore, hands, goods, remembrance and the decisions, also in the game, have flags beside
/// its own.
const ALONE: CampaignOptions = CampaignOptions {
    drive: false,
    era_steps: false,
    goods: false,
    hands: false,
    posts: false,
    holdings: false,
    ties: false,
    survival: false,
    refuge: false,
    temper: false,
    provision: false,
    choices: false,
    surprises: false,
    promotions: false,
    childhood: false,
    childhood_surprises: false,
    psyche: false,
    lore: false,
    remembrance: false,
    daily_bread: false,
    customs: false,
    fish_trade: false,
    ..ON
};
const NEITHER: CampaignOptions = CampaignOptions {
    necessity: false,
    ..ALONE
};

fn game(seed: u32, years: u32, options: CampaignOptions) -> World {
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
    for _ in 0..years * DAYS {
        world.advance_day();
    }
    world
}

#[test]
fn necessity_is_part_of_new_games_and_can_be_left_out() {
    // On in the game and in the Lab's `all` since 2026-12-27 (the user's decision; PROGRESS.md).
    const { assert!(CampaignOptions::GAME.necessity && CampaignOptions::ALL.necessity) };
    assert!(game(42, 1, ON).campaign().unwrap().necessity_enabled());
    assert!(!game(42, 1, OFF).campaign().unwrap().necessity_enabled());
}

#[test]
fn no_coin_is_made_or_lost() {
    let mut world = World::new_seeded_campaign(7, 1_100, Difficulty::Gentle, ON);
    let total = world.campaign().unwrap().total_coins();
    let plain = game(7, 0, OFF);
    assert_eq!(total, plain.campaign().unwrap().total_coins());
    for day in 0..40 * DAYS {
        world.advance_day();
        assert_eq!(world.campaign().unwrap().total_coins(), total, "day {day}");
    }
}

#[test]
fn a_game_with_necessity_replays_exactly_and_opens_the_second_flag_word() {
    let word = |bytes: &[u8], at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
    let world = game(5, 40, ALONE);
    let bytes = replay::encode(&world);
    // The first word is full: its last bit says a second one follows the 56-byte header.
    assert_eq!(word(&bytes, 28) >> 31, 1);
    assert_eq!(
        word(&bytes, 56) & 1,
        1,
        "necessity is the second word's first flag"
    );
    let (restored, fidelity) = replay::restore_checked(&bytes).unwrap();
    assert_eq!(fidelity, replay::Fidelity::Verified);
    assert!(restored.campaign().unwrap().necessity_enabled());
    assert_eq!(restored.towns(), world.towns());
    let (a, b) = (world.campaign().unwrap(), restored.campaign().unwrap());
    assert!(a.events().eq(b.events()));
    // Without it the save is as it always was: no bit, no word.
    let plain = game(5, 3, NEITHER);
    let off = replay::encode(&plain);
    assert_eq!(word(&off, 28) >> 31, 0);
    let on = replay::encode(&game(5, 3, ALONE));
    assert_eq!(on.len(), off.len() + 4);
}

#[test]
fn a_long_game_keeps_both_extra_words_in_order() {
    let mut world = World::new_seeded_campaign(5, 1_100, Difficulty::Gentle, ALONE);
    world
        .use_end_month(strata_sim::demo_world::LONG_END_MONTH)
        .unwrap();
    for _ in 0..3 * DAYS {
        world.advance_day();
    }
    let bytes = replay::encode(&world);
    let word = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
    assert_eq!(word(56), strata_sim::demo_world::LONG_END_MONTH);
    assert_eq!(word(60) & 1, 1);
    let (restored, fidelity) = replay::restore_checked(&bytes).unwrap();
    assert_eq!(fidelity, replay::Fidelity::Verified);
    assert!(restored.campaign().unwrap().necessity_enabled());
    assert_eq!(restored.end_month(), world.end_month());
}

#[test]
fn fewer_founders_starve_beside_bread_they_cannot_pay() {
    // The first 25 years, where a third of two centuries' hunger deaths fall. Without hands and goods, which
    // move them too: this looks at necessity alone.
    // Over many islands, not four: some layer or other always tips a few (with the land and office careers it
    // is 82 % over seeds 1-12, and 91 % over the first four). Twenty-four since remembrance: the first twelve then
    // say 88.3 %, 24 say 81 % and 48 say 79 %.
    let (mut with, mut without) = (0, 0);
    for seed in 1..=24 {
        let dead = |options: CampaignOptions| {
            let alone = CampaignOptions {
                goods: false,
                hands: false,
                posts: false,
                holdings: false,
                ..options
            };
            game(seed, 25, alone)
                .campaign()
                .unwrap()
                .hunger_deaths()
                .unaffordable
        };
        with += dead(ON);
        without += dead(OFF);
    }
    assert!(
        with * 100 < without * 88,
        "with necessity {with}, without {without}"
    );
}
