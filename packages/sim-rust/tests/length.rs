//! How long a game lasts is part of the game: 100 years, or 200 when it is started so, and its
//! save says which.
use strata_sim::campaign::{CampaignOptions, Difficulty, EventKind};
use strata_sim::demo_world::{World, END_MONTH, LONG_END_MONTH};
use strata_sim::hash::Hasher;
use strata_sim::replay::{self, Fidelity};

const DAYS: u32 = 336;
const EXTRA: usize = 28;
/// Magic and twelve words; a long game adds one.
const HEADER: usize = 56;
const LENGTH_FLAG: u32 = 1 << 20;
/// The second flag word every game carries since necessity is part of it (`replay/format2.rs`):
/// it comes after the last month of a long game, and the level of the inner life after it.
const MORE_WORDS: usize = 8;

fn new(long: bool) -> World {
    with(long, CampaignOptions::GAME)
}

fn with(long: bool, options: CampaignOptions) -> World {
    let mut world = World::new_seeded_campaign(1, 1_100, Difficulty::Gentle, options);
    if long {
        world.use_end_month(LONG_END_MONTH).unwrap();
    }
    world
}

fn play(mut world: World, days: u32) -> World {
    for _ in 0..days {
        world.advance_day();
    }
    world
}

fn word(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
}

/// Seals a save changed by hand, so only its content can refuse it.
fn sealed(mut data: Vec<u8>) -> Vec<u8> {
    for part in Hasher::default().bytes(&data).digest_parts() {
        data.extend_from_slice(&part.to_le_bytes());
    }
    data
}

fn open(bytes: &[u8]) -> Vec<u8> {
    bytes[..bytes.len() - 8].to_vec()
}

#[test]
fn the_length_is_chosen_before_the_first_day() {
    assert_eq!((END_MONTH, LONG_END_MONTH), (1_200, 2_400));
    assert_eq!(new(false).end_month(), END_MONTH);
    let mut world = new(true);
    assert_eq!(world.end_month(), LONG_END_MONTH);
    assert!(world.campaign().unwrap().long_game());
    for month in [0, 1_199, 1_201, 2_401, u32::MAX] {
        assert!(world.use_end_month(month).is_err(), "{month}");
    }
    assert!(play(new(false), 1).use_end_month(LONG_END_MONTH).is_err());
    let mut monthly = World::new(1, 300);
    assert!(monthly.use_end_month(LONG_END_MONTH).is_err());
    assert_eq!(monthly.end_month(), END_MONTH);
}

#[test]
fn a_classic_save_says_nothing_and_a_long_one_says_its_last_month() {
    let classic = replay::encode(&play(new(false), 40));
    assert_eq!(word(&classic, EXTRA) & LENGTH_FLAG, 0);
    assert_eq!(classic.len(), HEADER + MORE_WORDS + 8);
    let long = replay::encode(&play(new(true), 40));
    assert_eq!(word(&long, EXTRA), word(&classic, EXTRA) | LENGTH_FLAG);
    assert_eq!(long.len(), HEADER + 4 + MORE_WORDS + 8);
    assert_eq!(word(&long, HEADER), LONG_END_MONTH);
    let (loaded, fidelity) = replay::restore_checked(&long).unwrap();
    assert_eq!(fidelity, Fidelity::Verified);
    assert_eq!(loaded.end_month(), LONG_END_MONTH);
    assert_eq!(replay::restore(&classic).unwrap().end_month(), END_MONTH);
}

#[test]
fn a_long_save_with_orders_reads_them_after_its_length() {
    let mut world = play(new(true), 10);
    world.follow(3).unwrap();
    let world = play(world, 10);
    let bytes = replay::encode(&world);
    assert_eq!(bytes.len(), HEADER + 4 + MORE_WORDS + 9 + 8);
    let (_, fidelity) = replay::restore_checked(&bytes).unwrap();
    assert_eq!(fidelity, Fidelity::Verified);
}

#[test]
fn a_forged_length_is_refused() {
    let data = open(&replay::encode(&play(new(true), 5)));
    for month in [0, 1, END_MONTH, 2_399, u32::MAX] {
        let mut forged = data.clone();
        forged[HEADER..HEADER + 4].copy_from_slice(&month.to_le_bytes());
        assert!(replay::restore(&sealed(forged)).is_err(), "{month}");
    }
    // The word is missing, or it is there without its flag.
    assert!(replay::restore(&sealed(data[..HEADER].to_vec())).is_err());
    let mut unflagged = data.clone();
    let extra = word(&data, EXTRA) & !LENGTH_FLAG;
    unflagged[EXTRA..EXTRA + 4].copy_from_slice(&extra.to_le_bytes());
    assert!(replay::restore(&sealed(unflagged)).is_err());
}

#[test]
fn a_classic_game_still_stops_at_year_100_and_a_long_one_goes_on() {
    // A long game asks less of the automation era, and from the day it begins the two part. With the lore
    // of the land and office careers this island is there in year 81; without it, not in the first 90.
    let slower = CampaignOptions {
        land: false,
        offices: false,
        lore: false,
        ..CampaignOptions::GAME
    };
    let (classic, long) = std::thread::scope(|scope| {
        let run = |long: bool| {
            scope.spawn(move || {
                let mut world = play(with(long, slower), 90 * DAYS);
                let at_90 = replay::state_digest(&world);
                // Loaded in its last years, it keeps its own end.
                world = replay::restore(&replay::encode(&world)).unwrap();
                (at_90, play(world, 12 * DAYS))
            })
        };
        let (a, b) = (run(false), run(true));
        (a.join().unwrap(), b.join().unwrap())
    });
    assert_eq!(classic.0, long.0, "the first 90 years are the same");
    assert!(classic.1.finished() && classic.1.month() == END_MONTH);
    assert!(!long.1.finished() && long.1.month() == 102 * 12);
}

#[test]
fn a_long_game_lives_through_the_seven_eras() {
    // About one island in four skips the automation era; this one lives through them all.
    let mut world = World::new_seeded_campaign(3, 1_100, Difficulty::Gentle, CampaignOptions::GAME);
    world.use_end_month(LONG_END_MONTH).unwrap();
    let world = play(world, 200 * DAYS);
    assert!(world.finished());
    let campaign = world.campaign().unwrap();
    let eras: Vec<_> = campaign
        .events()
        .filter(|e| e.kind == EventKind::Era)
        .collect();
    let first = |label: &str| {
        eras.iter()
            .find(|e| e.text == format!("Empieza una nueva era en la isla: {label}."))
            .unwrap_or_else(|| panic!("no {label}"))
    };
    let days = [
        "Auge agrario y cívico",
        "Era mercantil e industrial",
        "Red eléctrica y radiodifusión",
        "Internet y redes",
        "Automatización y biotecnología",
        "Horizonte Strata",
    ]
    .map(|label| first(label).day);
    assert!(days.is_sorted_by(|a, b| a < b), "{days:?}");
    // "Why?" walks from the automation era to a technique or to medicine.
    let cause = first("Automatización y biotecnología").cause.unwrap();
    let kind = campaign.event(cause).unwrap().kind;
    assert!(
        matches!(kind, EventKind::Discovery | EventKind::Medicine),
        "{kind:?}"
    );
}

#[test]
fn a_tool_plays_a_long_game_only_when_asked_for_more_than_100_years() {
    for (years, end) in [(1, END_MONTH), (100, END_MONTH), (101, LONG_END_MONTH)] {
        let mut world = new(false);
        world.last_at_least(years).unwrap();
        assert_eq!(world.end_month(), end, "{years}");
    }
}
