//! How very old rent debts end (`data/world/landlords.json`, option `landlords`) in whole islands.
//! What each owner does is tested in `campaign/holdings/landlords`.
use strata_sim::campaign::{CampaignOptions, Difficulty, Ending};
use strata_sim::demo_world::World;
use strata_sim::replay;

const DAYS: u32 = 336;

fn island(seed: u32, landlords: bool, years: u32) -> World {
    let options = CampaignOptions {
        landlords,
        ..CampaignOptions::GAME
    };
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
    for _ in 0..years * DAYS {
        world.advance_day();
    }
    world
}

/// The months of rent of the largest debt of an island.
fn largest(world: &World) -> u64 {
    let campaign = world.campaign().unwrap();
    let houses = 0..campaign.holdings().len();
    let owed = houses.flat_map(|house| {
        let rent = campaign.holdings()[house].rent.max(1);
        let owing = campaign.owing(house).into_iter();
        owing.map(move |owing| owing.coins / rent)
    });
    owed.max().unwrap_or(0)
}

#[test]
fn it_is_in_the_game_and_in_all_and_needs_property() {
    const { assert!(CampaignOptions::GAME.landlords && CampaignOptions::ALL.landlords) };
    let options = CampaignOptions {
        landlords: true,
        ..CampaignOptions::NONE
    };
    let world = World::new_seeded_campaign(3, 1_100, Difficulty::Gentle, options);
    assert!(!world.campaign().unwrap().landlords_enabled());
}

/// Every way of ending a debt is met on each island, no debt grows for ever, and no coin is made.
#[test]
fn owners_end_old_debts_in_every_way_and_none_grows_for_ever() {
    let lived = [1, 2, 3, 4].map(|seed| {
        std::thread::spawn(move || {
            let (with, without) = (island(seed, true, 25), island(seed, false, 25));
            let campaign = with.campaign().unwrap();
            let ended = campaign.old_debts_ended();
            for way in [Ending::WritesOff, Ending::Settles, Ending::PutsOut] {
                assert!(ended[way as usize] > 0, "island {seed}: {way:?} {ended:?}");
            }
            // The most patient wait two years of rent; a new owner decides in three months.
            assert!(largest(&with) < 40, "island {seed}: {}", largest(&with));
            let old = without.campaign().unwrap();
            assert_eq!(old.old_debts_ended(), [0; 3]);
            assert_eq!(campaign.total_coins(), old.total_coins());
            largest(&without)
        })
    });
    let before = lived.map(|island| island.join().unwrap());
    assert!(before.iter().any(|&months| months > 60), "{before:?}");
}

#[test]
fn a_save_replays_what_owners_have_lived() {
    let world = island(5, true, 12);
    assert!(world.campaign().unwrap().old_debts_ended() != [0; 3]);
    let (back, fidelity) = replay::restore_checked(&replay::encode(&world)).unwrap();
    assert_eq!(fidelity, replay::Fidelity::Verified);
    let [a, b] = [&world, &back].map(|world| world.campaign().unwrap());
    assert!(b.landlords_enabled());
    assert_eq!(a.old_debts_ended(), b.old_debts_ended());
    for (id, _) in world.people() {
        assert_eq!(a.lived_with_rents(id), b.lived_with_rents(id));
    }
    assert_eq!(replay::state_digest(&back), replay::state_digest(&world));
}
