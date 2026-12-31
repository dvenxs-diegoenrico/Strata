//! Hamlets: a crowded town founds a hamlet on free land of its own territory and gains housing.
use strata_sim::campaign::{CampaignOptions, Difficulty, EventKind, Fall};
use strata_sim::demo_world::{World, TOWN_COUNT};
use strata_sim::hash::Hasher;
use strata_sim::replay;
use strata_sim::terrain::{hex_distance, Freshwater};

const DAYS: u32 = 336;
const ON: CampaignOptions = CampaignOptions {
    hamlets: true,
    price_signal: false,
    // A hamlet that becomes a town leaves the list with its land (`charters.rs`), and struck coin
    // changes what every household holds.
    charters: false,
    districts: false,
    mint: false,
    ..CampaignOptions::GAME
};
const OFF: CampaignOptions = CampaignOptions {
    hamlets: false,
    price_signal: false,
    // A hamlet that becomes a town leaves the list with its land (`charters.rs`), and struck coin
    // changes what every household holds.
    charters: false,
    districts: false,
    mint: false,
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
fn a_crowded_island_founds_hamlets_on_free_land_of_the_founding_town() {
    let world = game(42, 100, ON);
    let campaign = world.campaign().unwrap();
    let hamlets = campaign.hamlets();
    assert!(hamlets.len() >= 3, "{} hamlets in a century", hamlets.len());
    let terrain = campaign.terrain();
    let mut names = Vec::new();
    for (index, hamlet) in hamlets.iter().enumerate() {
        let tile = &terrain.tiles[hamlet.tile];
        assert_eq!(usize::from(tile.town), hamlet.town + 1, "own territory");
        assert!(!tile.is_sea() && tile.biome > 2 && tile.freshwater == Freshwater::None);
        let centre = terrain.towns[hamlet.town].tile;
        let far = hex_distance(centre, hamlet.tile, terrain.width);
        assert!((2..=6).contains(&far), "{far} tiles from the town");
        for other in &hamlets[..index] {
            assert!(hex_distance(other.tile, hamlet.tile, terrain.width) >= 2);
        }
        assert!((4..=8).contains(&hamlet.households) && hamlet.places == 60);
        let event = campaign.event(hamlet.event).unwrap();
        assert_eq!(event.kind, EventKind::Hamlet);
        assert_eq!(event.town, Some(hamlet.town));
        assert_eq!(event.actors.len(), hamlet.households as usize);
        assert!(event.text.contains(hamlet.name));
        names.push(hamlet.name);
    }
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), hamlets.len(), "every hamlet has its own name");
    for town in 0..TOWN_COUNT {
        assert!(hamlets.iter().filter(|h| h.town == town).count() <= 3);
    }
}

#[test]
fn founders_pay_the_town_and_no_coin_is_made_or_lost() {
    // Indexation makes the price follow the coin per resident; the data's own price is checked
    // without it, and with it no household pays more.
    let fixed = CampaignOptions {
        indexation: false,
        ..ON
    };
    let start = game(42, 0, fixed).campaign().unwrap().total_coins();
    let world = game(42, 100, fixed);
    let campaign = world.campaign().unwrap();
    assert_eq!(campaign.total_coins(), start);
    let totals = campaign.hamlet_totals();
    let households: u64 = campaign
        .hamlets()
        .iter()
        .map(|h| u64::from(h.households))
        .sum();
    assert_eq!(totals.founded as usize, campaign.hamlets().len());
    assert_eq!(totals.paid, households * 300);

    let world = game(42, 100, ON);
    let campaign = world.campaign().unwrap();
    assert_eq!(campaign.total_coins(), start);
    let households: u64 = campaign
        .hamlets()
        .iter()
        .map(|h| u64::from(h.households))
        .sum();
    let paid = campaign.hamlet_totals().paid;
    assert!(
        paid > 0 && paid < households * 300,
        "{paid} by {households}"
    );
}

#[test]
fn a_town_with_hamlets_outgrows_the_housing_it_was_founded_with() {
    let mut grew = 0;
    for seed in [3, 42] {
        let (with, without) = (game(seed, 100, ON), game(seed, 100, OFF));
        assert!(without.campaign().unwrap().hamlets().is_empty());
        grew += u32::from(with.population() > without.population());
    }
    assert_eq!(grew, 2, "hamlets lift the ceiling on both seeds");
}

#[test]
fn a_hamlets_founders_build_their_houses_there() {
    // Without the empty-hamlets rule, which takes houses away from a town that shrinks
    // (`tests/empty_hamlets.rs`).
    let kept = CampaignOptions {
        empty_hamlets: false,
        // Whose houses they are decides it where houses have owners (`holdings/homes.rs`).
        holdings: false,
        ..ON
    };
    let world = game(42, 100, kept);
    let campaign = world.campaign().unwrap();
    for town in 0..TOWN_COUNT {
        let own = campaign.hamlets().iter().filter(|h| h.town == town).count();
        let houses = campaign.dwellings(town);
        assert!(houses.iter().all(|h| usize::from(h.place) <= own));
        for place in 1..=own {
            let hamlet = campaign
                .hamlets()
                .iter()
                .filter(|h| h.town == town)
                .nth(place - 1)
                .unwrap();
            let there: Vec<_> = houses
                .iter()
                .filter(|h| usize::from(h.place) == place)
                .collect();
            assert_eq!(there.len(), hamlet.households as usize);
            for house in there {
                assert!(house.started >= hamlet.founded_day);
                assert!(!matches!(house.fallen, Some(Fall::Abandoned(_))));
            }
        }
    }
}

#[test]
fn hamlets_replay_exactly_and_are_flagged_in_extra_bit_12() {
    let world = game(42, 70, ON);
    assert!(!world.campaign().unwrap().hamlets().is_empty());
    let bytes = replay::encode(&world);
    let extra = u32::from_le_bytes(bytes[28..32].try_into().unwrap());
    assert_eq!(extra >> 12 & 1, 1);
    let (restored, fidelity) = replay::restore_checked(&bytes).unwrap();
    assert_eq!(fidelity, replay::Fidelity::Verified);
    let (a, b) = (world.campaign().unwrap(), restored.campaign().unwrap());
    assert!(b.hamlets_enabled());
    assert_eq!(a.hamlets(), b.hamlets());
    assert_eq!(a.hamlet_totals(), b.hamlet_totals());
    assert_eq!(restored.towns(), world.towns());
    assert!(a.events().eq(b.events()));
    for town in 0..TOWN_COUNT {
        assert_eq!(a.dwellings(town), b.dwellings(town));
    }

    let off = game(42, 70, OFF);
    let bytes = replay::encode(&off);
    let extra = u32::from_le_bytes(bytes[28..32].try_into().unwrap());
    assert_eq!(extra >> 12 & 1, 0);
    // The same save with the flag forged on rebuilds another world, and the load says so.
    let mut forged = bytes[..bytes.len() - 8].to_vec();
    forged[28..32].copy_from_slice(&(extra | 1 << 12).to_le_bytes());
    for part in Hasher::default().bytes(&forged).digest_parts() {
        forged.extend_from_slice(&part.to_le_bytes());
    }
    let (_, fidelity) = replay::restore_checked(&forged).unwrap();
    assert_eq!(fidelity, replay::Fidelity::Diverged);
}
