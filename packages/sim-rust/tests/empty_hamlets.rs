//! Hamlet houses left empty (`CampaignOptions::empty_hamlets`): when a town shrinks its hamlets
//! lose their share of the houses too, and come back when people do.
use strata_sim::campaign::{CampaignOptions, Difficulty, DwellingState, Fall};
use strata_sim::demo_world::World;
use strata_sim::replay;

const WEEK: u32 = 7;
const YEAR: u32 = 336;
/// Without owners for the houses: with them each household leaves its own
/// (`campaign/holdings/homes.rs`), whatever this option says.
const WITH: CampaignOptions = CampaignOptions {
    holdings: false,
    // Nor named people at the head of the works: these are the islands of before them.
    posts: false,
    ..CampaignOptions::GAME
};
const WITHOUT: CampaignOptions = CampaignOptions {
    empty_hamlets: false,
    ..WITH
};

fn new(seed: u32, options: CampaignOptions) -> World {
    World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options)
}

#[test]
fn a_shrinking_town_leaves_houses_in_its_hamlets_too() {
    let (mut empty, mut back, mut regrown) = (0, 0, 0);
    for seed in [7, 11] {
        let mut world = new(seed, WITH);
        let coins = world.campaign().unwrap().total_coins();
        let mut before: Vec<Vec<usize>> = Vec::new();
        for week in 0..100 * YEAR / WEEK {
            for _ in 0..WEEK {
                world.advance_day();
            }
            let campaign = world.campaign().unwrap();
            let day = campaign.day();
            let mut now = Vec::new();
            for town in 0..campaign.town_count() {
                let own: Vec<_> = campaign
                    .hamlets()
                    .iter()
                    .filter(|hamlet| hamlet.town == town)
                    .collect();
                let mut counts = Vec::new();
                for (place, hamlet) in (1u8..).zip(own) {
                    let there: Vec<_> = campaign
                        .dwellings(town)
                        .iter()
                        .filter(|house| house.place == place)
                        .collect();
                    assert!(there.len() <= hamlet.households as usize, "week {week}");
                    let left = there
                        .iter()
                        .filter(|house| matches!(house.fallen, Some(Fall::Abandoned(_))))
                        .count();
                    assert!(left < there.len(), "somebody stays in {}", hamlet.name);
                    empty += left;
                    back += there
                        .iter()
                        .filter(|house| house.rebuilt > 0 && house.started + WEEK > day)
                        .count();
                    counts.push(there.len());
                }
                now.push(counts);
            }
            for (was, is) in before.iter().zip(&now) {
                regrown += was.iter().zip(is).filter(|(was, is)| is > was).count();
            }
            before = now;
        }
        assert_eq!(world.campaign().unwrap().total_coins(), coins);
    }
    assert!(empty > 0, "no hamlet house was ever left");
    assert!(back + regrown > 0, "and nobody ever came back to one");
}

#[test]
fn without_the_option_a_hamlets_houses_are_never_left() {
    const { assert!(CampaignOptions::GAME.empty_hamlets && CampaignOptions::ALL.empty_hamlets) };
    let mut world = new(11, WITHOUT);
    for _ in 0..100 * YEAR / WEEK {
        for _ in 0..WEEK {
            world.advance_day();
        }
        let campaign = world.campaign().unwrap();
        for town in 0..campaign.town_count() {
            for house in campaign.dwellings(town).iter().filter(|h| h.place > 0) {
                assert_ne!(house.state(campaign.day()), DwellingState::Empty);
            }
        }
    }
}

#[test]
fn it_needs_hamlets_and_replays_from_extra_bit_26() {
    let alone = CampaignOptions {
        hamlets: false,
        ..WITH
    };
    assert!(!new(3, alone).campaign().unwrap().empty_hamlets_enabled());
    let left = |world: &World| {
        let campaign = world.campaign().unwrap();
        (0..campaign.town_count())
            .flat_map(|town| campaign.dwellings(town))
            .any(|h| h.place > 0 && matches!(h.fallen, Some(Fall::Abandoned(_))))
    };
    // An island and a day with hamlet houses standing empty, so the replay has some to rebuild.
    // Looked for rather than pinned: every new rule writes other histories.
    let (seed, day) = (1..=12)
        .find_map(|seed| {
            let mut world = new(seed, WITH);
            (1..=100 * YEAR).find_map(|day| {
                world.advance_day();
                (day.is_multiple_of(WEEK) && left(&world)).then_some((seed, day))
            })
        })
        .expect("some island leaves a hamlet house empty within the century");
    for options in [WITH, WITHOUT] {
        let mut world = new(seed, options);
        for _ in 0..day {
            world.advance_day();
        }
        assert_eq!(left(&world), options.empty_hamlets);
        let bytes = replay::encode(&world);
        let extra = u32::from_le_bytes(bytes[28..32].try_into().unwrap());
        assert_eq!(extra >> 26 & 1 == 1, options.empty_hamlets);
        let (restored, fidelity) = replay::restore_checked(&bytes).unwrap();
        assert_eq!(fidelity, replay::Fidelity::Verified);
        let (a, b) = (world.campaign().unwrap(), restored.campaign().unwrap());
        assert_eq!(b.empty_hamlets_enabled(), options.empty_hamlets);
        for town in 0..a.town_count() {
            assert_eq!(a.dwellings(town), b.dwellings(town));
        }
    }
}
