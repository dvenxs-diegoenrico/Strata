//! Local fame (`campaign/fame.rs`) in whole games: it is saved and played back, no coin is made, and
//! without it nothing changes.
use strata_sim::campaign::{CampaignOptions, Difficulty, EventKind, FameKind};
use strata_sim::demo_world::World;
use strata_sim::replay;

const DAYS: u32 = 336;
const ON: CampaignOptions = CampaignOptions {
    fame: true,
    ..CampaignOptions::GAME
};
const OFF: CampaignOptions = CampaignOptions { fame: false, ..ON };

fn game(seed: u32, days: u32, options: CampaignOptions) -> World {
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
    for _ in 0..days {
        world.advance_day();
    }
    world
}

#[test]
fn a_save_remembers_the_layer() {
    let word = |bytes: &[u8]| u32::from_le_bytes(bytes[56..60].try_into().unwrap());
    for (options, on) in [(ON, true), (OFF, false)] {
        // On the eve of a year, when it is told.
        let mut world = game(5, 2 * DAYS - 1, options);
        let bytes = replay::encode(&world);
        assert_eq!(word(&bytes) >> 26 & 1 == 1, on);
        let (mut restored, fidelity) = replay::restore_checked(&bytes).unwrap();
        assert_eq!(fidelity, replay::Fidelity::Verified);
        assert_eq!(restored.campaign().unwrap().fame_enabled(), on);
        for world in [&mut world, &mut restored] {
            world.advance_day();
        }
        let digests = [&world, &restored].map(replay::state_digest);
        assert_eq!(digests[0], digests[1]);
    }
}

/// A generation: somebody is told of, children hear it, the number moves and stays within its limits,
/// nobody's coin is touched and what is said names only what happened.
#[test]
fn a_generation_tells_of_its_people() {
    let mut world = game(1, 0, ON);
    let coins = world.campaign().unwrap().total_coins();
    let mut moved = false;
    for _ in 0..45 {
        for _ in 0..DAYS {
            world.advance_day();
        }
        let campaign = world.campaign().unwrap();
        assert_eq!(campaign.total_coins(), coins);
        for town in 0..campaign.town_count() {
            for kind in FameKind::ALL {
                let of_kind = campaign.fames(town).filter(|fame| fame.kind == kind);
                assert!(of_kind.count() <= 1);
            }
            for fame in campaign.fames(town) {
                let said = campaign.fame_said(&world, fame);
                let fact = fame.fact.number;
                // Rounded to the nearest: half of an odd number is one more.
                assert!(said.hold == 0 || said.least * 2 + 1 >= fact);
                assert!(said.most <= fact * 3 && said.lived <= said.hold);
                moved |= said.least != said.most;
            }
        }
    }
    let campaign = world.campaign().unwrap();
    let totals = campaign.fame_totals();
    assert!(totals.told > 0 && moved, "{totals:?}");
    let told = campaign
        .events()
        .filter(|event| event.kind == EventKind::Fame);
    for event in told {
        assert!(!event.text.contains(['{', '}']), "{}", event.text);
        assert_eq!(event.actors.len(), 1);
    }
}

/// Until a town tells of somebody it lives as one that never would.
#[test]
fn nothing_changes_before_a_town_tells_of_somebody() {
    let mut with = game(2, 0, ON);
    let mut without = game(2, 0, OFF);
    let told = |world: &World| {
        let totals = world.campaign().unwrap().fame_totals();
        totals.begun.iter().sum::<u32>() > 0
    };
    let mut days = 0;
    while !told(&with) && days < 40 * DAYS {
        if days % 28 == 0 {
            let [a, b] = [&with, &without].map(|world| world.campaign().unwrap());
            assert!(a.events().eq(b.events()), "day {days}");
            for (id, _) in with.people() {
                let [mine, theirs] = [a, b].map(|campaign| campaign.life(id).unwrap());
                assert_eq!(mine.opinions, theirs.opinions, "day {days}");
            }
            let homes = |campaign: &strata_sim::campaign::Campaign| {
                let homes = (0..).map_while(|home| campaign.household(home).map(|home| home.coins));
                homes.collect::<Vec<_>>()
            };
            assert_eq!(homes(a), homes(b), "day {days}");
        }
        with.advance_day();
        without.advance_day();
        days += 1;
    }
    assert!(told(&with) && !told(&without));
}
