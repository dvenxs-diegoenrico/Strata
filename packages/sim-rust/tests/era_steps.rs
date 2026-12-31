//! Era steps (`CampaignOptions::era_steps`): no era is skipped, and each is lived for some years.
use strata_sim::campaign::{CampaignOptions, Difficulty};
use strata_sim::demo_world::{World, LONG_END_MONTH};
use strata_sim::replay;

const DAYS: u32 = 336;
/// Island 13 shows the fault in the game before decisions joined it.
const ON: CampaignOptions = CampaignOptions {
    choices: false,
    surprises: false,
    promotions: false,
    childhood: false,
    childhood_surprises: false,
    ..CampaignOptions::GAME
};
const OFF: CampaignOptions = CampaignOptions {
    era_steps: false,
    ..ON
};

fn game(seed: u32, years: u32, options: CampaignOptions) -> World {
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
    world.use_end_month(LONG_END_MONTH).unwrap();
    for _ in 0..years * DAYS {
        world.advance_day();
    }
    world
}

/// Island 13 has the medicine of the last era before the machines of the one between, so without the
/// layer it goes from Internet to the horizon in a day. It did before ties, property, named
/// posts, fending, shelter and the inner life joined the game.
#[test]
fn no_era_is_skipped() {
    let (on, off, today) = std::thread::scope(|scope| {
        let run = |options| scope.spawn(move || game(13, 110, options));
        let before = |options| CampaignOptions {
            psyche: false,
            ties: false,
            holdings: false,
            posts: false,
            survival: false,
            refuge: false,
            ..options
        };
        let runs = [run(before(ON)), run(before(OFF)), run(ON)];
        runs.map(|run| run.join().unwrap()).into()
    });
    let history = |world: &World| world.campaign().unwrap().era_history().to_vec();
    let skips = |changes: &[(u32, usize)]| {
        let mut seen = 0;
        changes.iter().any(|&(_, era)| {
            let skipped = era > seen + 1;
            seen = seen.max(era);
            skipped
        })
    };
    let (on, off, today) = (history(&on), history(&off), history(&today));
    assert!(skips(&off), "the island no longer shows the fault: {off:?}");
    assert!(!skips(&on) && !skips(&today), "{on:?} {today:?}");
    // The first day of each new era: at least five years after the one before.
    let (mut seen, mut since) = (0, 0);
    for (day, era) in on {
        if era > seen {
            assert!(day - since >= 5 * DAYS, "era {era} on day {day}");
            (seen, since) = (era, day);
        }
    }
    assert_eq!(seen, 6, "it reaches the last era all the same");
}

#[test]
fn a_save_keeps_the_flag_and_one_without_it_plays_as_before() {
    let word = |bytes: &[u8]| u32::from_le_bytes(bytes[60..64].try_into().unwrap());
    for (options, on) in [(ON, true), (OFF, false)] {
        let world = game(5, 30, options);
        let bytes = replay::encode(&world);
        assert_eq!(word(&bytes) >> 10 & 1 == 1, on);
        let (restored, fidelity) = replay::restore_checked(&bytes).unwrap();
        assert_eq!(fidelity, replay::Fidelity::Verified);
        assert_eq!(restored.campaign().unwrap().era_steps_enabled(), on);
    }
}

#[test]
fn without_discoveries_there_are_no_eras_to_climb() {
    let options = CampaignOptions {
        era_steps: true,
        ..CampaignOptions::NONE
    };
    assert!(!game(1, 0, options).campaign().unwrap().era_steps_enabled());
}
