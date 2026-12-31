//! Fish by road (`data/world/fish_road.json`, option `fish_road`) in a whole island: coin only
//! changes hands, the fish that leaves a landing is the fish that reaches the other town's stalls
//! the next day, whoever travels keeps no stall and whoever sells does not travel, a save plays
//! back, and without the rule nothing of it happens. What one morning does (the price that makes
//! the walk worth it, a war, an only stallholder, what is left unsold) is tested in
//! `campaign/fish_trade/road_tests.rs`.
use std::collections::BTreeMap;
use strata_sim::campaign::{
    Buyer, CampaignOptions, Difficulty, EventKind, FishPlace, FishStep, FishTrip,
};
use strata_sim::demo_world::World;
use strata_sim::replay;

const DAYS: u32 = 336;
const MONTH: u32 = 28;
/// Room for every town an island can come to have.
const TOWNS: usize = 12;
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

/// Today's trips of every town.
fn trips(world: &World) -> Vec<FishTrip> {
    let campaign = world.campaign().unwrap();
    (0..world.town_count())
        .flat_map(|town| campaign.fish_trips(town).to_vec())
        .collect()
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
    let mut kept = [0_u32; TOWNS];
    // By town, what its stallholders came back with last night: (stallholder, from, tenths).
    let mut last_night: Vec<Vec<(usize, usize, u32)>> = vec![Vec::new(); TOWNS];
    let (mut count, mut carried, mut paid, mut given_away) = (0_u32, 0_u64, 0_u64, 0_u64);
    for _ in 0..60 * DAYS {
        // Wars are made and ended after the morning: who was at war when the day began.
        let at_war: Vec<(usize, usize)> = {
            let campaign = world.campaign().unwrap();
            let towns = 0..world.town_count();
            let pairs = towns
                .clone()
                .flat_map(|a| towns.clone().map(move |b| (a, b)));
            pairs.filter(|&(a, b)| campaign.at_war(a, b)).collect()
        };
        world.advance_day();
        let campaign = world.campaign().unwrap();
        // Homes move to another town at the end of a month's last day, after the fish was sold:
        // where somebody lives is only asked on the other days.
        let settled = !campaign.day().is_multiple_of(MONTH);
        assert_eq!(campaign.total_coins(), coins, "day {}", campaign.day());
        let today = trips(&world);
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
            // Visitors never take more than half of what the boats landed.
            assert!(book.sent * 2 <= book.caught, "{book:?}");
            // What arrived this morning is what came back last night, all of it.
            let came: u32 = last_night[town].iter().map(|load| load.2).sum();
            assert_eq!(book.arrived, came, "day {}, town {town}", campaign.day());
            // Whoever sells it today is one of those who brought it, with that much, and is at
            // home: no trip today. The rest was given away with yesterday's.
            let mut shown = 0;
            for brought in campaign.fish_brought(town) {
                assert!(last_night[town].contains(brought), "{brought:?}");
                assert!(today.iter().all(|trip| trip.carrier != brought.0));
                assert!(campaign.fish_step(town) >= FishStep::Stalls);
                shown += brought.2;
            }
            given_away += u64::from(came - shown);
            // What this landing sold to visitors, by visitor.
            let mut sent: BTreeMap<usize, (u32, u64)> = BTreeMap::new();
            for deal in campaign.fish_deals(town) {
                match deal.buyer {
                    Buyer::Visitor(carrier) => {
                        assert_eq!(deal.place, FishPlace::Landing);
                        let line = sent.entry(carrier).or_default();
                        *line = (line.0 + deal.tenths, line.1 + deal.coins);
                    }
                    // Nobody on the road stocks a stall the same day.
                    Buyer::Stall(keeper) => {
                        assert!(today.iter().all(|trip| trip.carrier != keeper));
                    }
                    Buyer::Home(_) => {}
                }
                // Nor sells at one.
                if let FishPlace::Stall(keeper) = deal.place {
                    assert!(today.iter().all(|trip| trip.carrier != keeper));
                }
            }
            assert_eq!(sent.values().map(|line| line.0).sum::<u32>(), book.sent);
            for (carrier, (tenths, coins)) in sent {
                let trip = today.iter().find(|trip| trip.carrier == carrier);
                let trip = trip.expect("whoever buys to carry away is on a trip");
                assert_eq!((trip.to, trip.tenths, trip.coins), (town, tenths, coins));
            }
            last_night[town].clear();
        }
        for trip in &today {
            let (town, to) = (trip.town, trip.to);
            assert!(!settled || world.person(trip.carrier).town == town);
            assert_ne!(to, town);
            assert_eq!(campaign.island(to), campaign.island(town));
            assert!(!at_war.contains(&(town, to)) && !at_war.contains(&(to, town)));
            assert_eq!(campaign.fish_step(town), FishStep::Road);
            // Dear enough at home for the walk.
            assert!(campaign.fish_price(town) * 100 >= campaign.fish_price(to) * 130);
            // Never for less than five rations, nor more than twenty, in whole ones.
            assert!((50..=200).contains(&trip.tenths) && trip.tenths % 10 == 0);
            // What the trip says is what that landing's sales to them add up to.
            let theirs =
                |deal: &&strata_sim::campaign::FishDeal| deal.buyer == Buyer::Visitor(trip.carrier);
            let bought = campaign.fish_deals(to).iter().filter(theirs);
            let (tenths, coins) = bought.fold((0, 0), |sum, deal| {
                (sum.0 + deal.tenths, sum.1 + deal.coins)
            });
            assert_eq!((tenths, coins), (trip.tenths, trip.coins));
            count += 1;
            carried += u64::from(trip.tenths);
            paid += trip.coins;
            last_night[town].push((trip.carrier, to, trip.tenths));
        }
    }
    let campaign = world.campaign().unwrap();
    let totals = campaign.fish_road_totals();
    println!("{count} trips; {totals:?}; given away {given_away}");
    assert_eq!(
        (totals.trips, totals.empty, totals.carried, totals.coins),
        (count, 0, carried, paid)
    );
    assert_eq!(totals.given, given_away);
    assert!(count > 300, "the road was hardly walked: {count}");
    // Nine parts in ten of what is carried is sold or eaten at the stallholder's home.
    assert!((totals.spoiled + totals.given) * 10 <= totals.carried);
    // Each town says when it took up the road and when it left it, and why: what it learned
    // or lost, or its stalls closing.
    let towns = 0..world.town_count();
    let on_road = towns.filter(|&town| campaign.fish_step(town) == FishStep::Road);
    assert_eq!(on_road.count() as u32, totals.opened - totals.closed);
    assert!(totals.opened > 1);
    let (mut opened, mut closed) = (0, 0);
    for event in campaign.events() {
        if event.kind != EventKind::Fish || !event.text.contains("por el camino") {
            continue;
        }
        let cause = event.cause.and_then(|id| campaign.event(id));
        let cause = cause.expect("the road opens and closes on something told");
        assert!(cause.id < event.id && cause.town == event.town);
        if event.text.contains("traen ya") {
            opened += 1;
            assert_eq!(cause.kind, EventKind::Discovery);
        } else {
            closed += 1;
            assert!(matches!(cause.kind, EventKind::Discovery | EventKind::Fish));
        }
    }
    assert_eq!((opened, closed), (totals.opened, totals.closed));
}

/// Saved the evening a stallholder came back with fish, a game goes on as the one never saved:
/// the fish on its way is sold the next day in both.
#[test]
fn a_game_saved_with_fish_on_the_road_goes_on_the_same() {
    let mut world = game(42, 44 * DAYS, ROAD);
    while trips(&world).is_empty() {
        assert!(
            world.campaign().unwrap().day() < 70 * DAYS,
            "no trip by year 70"
        );
        world.advance_day();
    }
    let on_its_way: u32 = trips(&world).iter().map(|trip| trip.tenths).sum();
    let bytes = replay::encode(&world);
    let (mut loaded, fidelity) = replay::restore_checked(&bytes).expect("a save with the road");
    assert_eq!(fidelity, replay::Fidelity::Verified);
    assert!(loaded.campaign().unwrap().fish_road_enabled());
    assert_eq!(replay::state_digest(&loaded), replay::state_digest(&world));
    assert_eq!(replay::encode(&loaded), bytes);
    assert_eq!(trips(&loaded), trips(&world));
    // The next morning it arrives in both.
    world.advance_day();
    loaded.advance_day();
    let [a, b] = [&world, &loaded].map(|world| world.campaign().unwrap());
    let mut arrived = 0;
    for town in 0..world.town_count() {
        assert_eq!(a.fish_day(town), b.fish_day(town));
        assert_eq!(a.fish_brought(town), b.fish_brought(town));
        assert_eq!(a.fish_deals(town), b.fish_deals(town));
        arrived += a.fish_day(town).arrived;
    }
    assert_eq!(arrived, on_its_way);
    for _ in 0..DAYS {
        world.advance_day();
        loaded.advance_day();
    }
    assert_eq!(replay::state_digest(&loaded), replay::state_digest(&world));
    let [a, b] = [&world, &loaded].map(|world| world.campaign().unwrap());
    assert_eq!(a.fish_road_totals(), b.fish_road_totals());
    // The road is part of what a save is checked against: the same island without it differs.
    let without = CampaignOptions {
        fish_road: false,
        ..ROAD
    };
    let days = world.campaign().unwrap().day();
    let without = game(42, days, without);
    assert_ne!(replay::state_digest(&without), replay::state_digest(&world));
}
