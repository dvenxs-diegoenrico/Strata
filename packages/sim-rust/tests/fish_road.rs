//! Fish by road (`data/world/fish_road.json`, option `fish_road`) in a whole island: coin only
//! changes hands, the fish that leaves a landing is the fish that reaches the other town's stalls
//! the next day, whoever travels keeps no stall and whoever sells does not travel, a save plays
//! back, and without the rule nothing of it happens.
use std::collections::BTreeMap;
use strata_sim::campaign::{Buyer, CampaignOptions, Difficulty, EventKind, FishPlace, FishStep};
use strata_sim::demo_world::World;
use strata_sim::replay;

const DAYS: u32 = 336;
const ROAD: CampaignOptions = CampaignOptions {
    fish_road: true,
    ..CampaignOptions::GAME
};

fn game(seed: u32, days: u32, options: CampaignOptions) -> World {
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
    for _ in 0..days {
        world.advance_day();
    }
    world
}

#[test]
fn it_is_a_step_of_fish_with_an_owner() {
    assert!(ROAD.has("fish_road"));
    assert!(game(3, 0, ROAD).campaign().unwrap().fish_road_enabled());
    // Without owned fish there is nothing to carry.
    let bare = CampaignOptions {
        fish_trade: false,
        ..ROAD
    };
    let world = game(3, 0, bare);
    assert!(!world.campaign().unwrap().fish_road_enabled());
    // And a game that does not ask for it has none.
    let without = CampaignOptions {
        fish_road: false,
        ..ROAD
    };
    assert!(!game(3, 0, without).campaign().unwrap().fish_road_enabled());
}

/// Sixty years of an island whose towns take up the road: every day the coins are the same, the
/// books of every town add up, and each trip is what the other town's landing sold and what the
/// stallholder's own town gets the next morning.
#[test]
fn what_leaves_a_landing_reaches_the_other_plaza_the_next_day() {
    let mut world = game(42, 0, ROAD);
    let coins = world.campaign().unwrap().total_coins();
    let mut kept = vec![0_u32; world.town_count()];
    // By town, what its stallholders came back with last night: (stallholder, from, tenths).
    let mut last_night: Vec<Vec<(usize, usize, u32)>> = vec![Vec::new(); world.town_count()];
    let (mut trips, mut full, mut sold_on, mut lost) = (0, 0, 0_u64, 0_u64);
    for _ in 0..60 * DAYS {
        world.advance_day();
        let campaign = world.campaign().unwrap();
        assert_eq!(campaign.total_coins(), coins, "day {}", campaign.day());
        for town in 0..world.town_count() {
            let book = campaign.fish_day(town);
            let eaten = book.own + book.bought + book.given;
            assert_eq!(
                book.caught + kept[town] + book.arrived,
                eaten + book.kept + book.spoiled + book.sent,
                "day {}, town {town}: {book:?}",
                campaign.day()
            );
            kept[town] = book.kept;
            // What arrived this morning is what came back last night, all of it.
            let came: u32 = last_night[town].iter().map(|load| load.2).sum();
            assert_eq!(book.arrived, came, "day {}, town {town}", campaign.day());
            // Whoever sells it today is one of those who brought it, with that much, and is at
            // home: no trip today.
            let today = campaign.fish_trips(town);
            for brought in campaign.fish_brought(town) {
                assert!(last_night[town].contains(brought), "{brought:?}");
                assert!(today.iter().all(|trip| trip.carrier != brought.0));
                assert!(campaign.fish_step(town) >= FishStep::Stalls);
            }
            // What this landing sold to visitors, by visitor.
            let mut sent: BTreeMap<usize, (u32, u64)> = BTreeMap::new();
            for deal in campaign.fish_deals(town) {
                if let Buyer::Visitor(carrier) = deal.buyer {
                    assert_eq!(deal.place, FishPlace::Landing);
                    let line = sent.entry(carrier).or_default();
                    *line = (line.0 + deal.tenths, line.1 + deal.coins);
                }
                // Nobody on the road sells at a stall of their town the same day.
                if let FishPlace::Stall(keeper) = deal.place {
                    assert!(today.iter().all(|trip| trip.carrier != keeper));
                }
            }
            assert_eq!(sent.values().map(|line| line.0).sum::<u32>(), book.sent);
            for (carrier, (tenths, paid)) in sent {
                let from = world.person(carrier).town;
                let theirs = |trip: &&strata_sim::campaign::FishTrip| trip.carrier == carrier;
                let trip = campaign.fish_trips(from).iter().find(theirs);
                let trip = trip.expect("whoever buys to carry away is on a trip");
                assert_eq!((trip.to, trip.tenths, trip.coins), (town, tenths, paid));
            }
            last_night[town].clear();
            for trip in today {
                assert_eq!(trip.town, town);
                assert_eq!(world.person(trip.carrier).town, town);
                assert_ne!(trip.to, town);
                assert_eq!(campaign.island(trip.to), campaign.island(town));
                assert_eq!(campaign.fish_step(town), FishStep::Road);
                // Dear enough at home for the walk.
                assert!(campaign.fish_price(town) * 100 >= campaign.fish_price(trip.to) * 130);
                assert!(trip.tenths <= 200 && trip.tenths % 10 == 0);
                trips += 1;
                if trip.tenths > 0 {
                    full += 1;
                    last_night[town].push((trip.carrier, trip.to, trip.tenths));
                }
            }
        }
    }
    let campaign = world.campaign().unwrap();
    let totals = campaign.fish_road_totals();
    for load in last_night.iter().flatten() {
        sold_on += u64::from(load.2);
    }
    lost += totals.spoiled;
    println!(
        "{trips} trips, {full} with fish; {totals:?}; on the road tonight {sold_on}, lost {lost}"
    );
    assert_eq!((totals.trips, totals.trips - totals.empty), (trips, full));
    assert!(full > 100, "the road was hardly walked: {full} of {trips}");
    assert!(
        totals.spoiled * 4 <= totals.carried,
        "most of what is carried is sold"
    );
    // The town says when it took up the road, and why: the news of what it learned.
    let told = |event: &&strata_sim::campaign::Event| {
        event.kind == EventKind::Fish && event.text.contains("por el camino")
    };
    let news: Vec<_> = campaign.events().filter(told).collect();
    assert_eq!(news.len() as u32, totals.opened + totals.closed);
    assert!(totals.opened > 0);
    for event in news {
        let cause = event.cause.and_then(|id| campaign.event(id));
        let cause = cause.expect("the road opens on a discovery");
        assert_eq!((cause.kind, cause.town), (EventKind::Discovery, event.town));
    }
}

#[test]
fn a_game_with_the_road_plays_back_from_its_save() {
    let world = game(42, 34 * DAYS, ROAD);
    let campaign = world.campaign().unwrap();
    assert!(
        campaign.fish_road_totals().trips > 0,
        "the save has trips in it"
    );
    let bytes = replay::encode(&world);
    let loaded = replay::restore(&bytes).expect("a save with the road");
    assert!(loaded.campaign().unwrap().fish_road_enabled());
    assert_eq!(replay::state_digest(&loaded), replay::state_digest(&world));
    assert_eq!(replay::encode(&loaded), bytes);
    // The road is part of what a save is checked against: the same island without it differs.
    let without = game(42, 34 * DAYS, CampaignOptions::GAME);
    assert_ne!(replay::state_digest(&without), replay::state_digest(&world));
}
