use strata_sim::campaign::{Difficulty, EventKind};
use strata_sim::demo_world::World;
use strata_sim::replay;

const DAYS: u32 = 336;

fn trading(seed: u32, years: u32) -> World {
    let mut world = World::new_campaign_with_trade(seed, 1_100, Difficulty::Gentle);
    for _ in 0..years * DAYS {
        world.advance_day();
    }
    world
}

fn version_of(world: &World) -> u32 {
    let bytes = replay::encode(world);
    u32::from_le_bytes(bytes[8..12].try_into().unwrap())
}

#[test]
fn merchants_sail_on_their_own_and_every_voyage_is_explained() {
    let world = trading(42, 15);
    let campaign = world.campaign().unwrap();
    let totals = campaign.trade_totals();
    println!("{totals:?}");
    assert!(totals.sailings >= 20, "merchants barely trade: {totals:?}");
    let arrivals: Vec<_> = campaign
        .events()
        .filter(|event| event.kind == EventKind::SeaArrival && !event.actors.is_empty())
        .collect();
    assert!(!arrivals.is_empty(), "no merchant ship ever arrived");
    for arrival in arrivals {
        let merchant = arrival.actors[0];
        let departure = campaign.event(arrival.cause.unwrap()).unwrap();
        assert_eq!(departure.kind, EventKind::SeaDeparture);
        assert_eq!(departure.actors, arrival.actors);
        assert!(departure.day < arrival.day);
        assert!(campaign.merchant_record(merchant).unwrap().voyages > 0);
    }
}

#[test]
fn trade_never_mints_or_burns_money() {
    let fresh = World::new_campaign_with_trade(7, 1_100, Difficulty::Gentle);
    let start = fresh.campaign().unwrap().total_coins();
    let world = trading(7, 15);
    let campaign = world.campaign().unwrap();
    assert!(campaign.trade_totals().sailings > 0);
    assert_eq!(campaign.total_coins(), start);
}

#[test]
fn merchants_can_lose_money_as_well_as_make_it() {
    let world = trading(42, 25);
    let totals = world.campaign().unwrap().trade_totals();
    assert!(totals.gains > 0, "{totals:?}");
    assert!(totals.losses > 0, "{totals:?}");
}

#[test]
fn trade_games_replay_exactly() {
    let world = trading(42, 6);
    assert_eq!(version_of(&world), 11);
    let restored = replay::restore(&replay::encode(&world)).unwrap();
    let (a, b) = (world.campaign().unwrap(), restored.campaign().unwrap());
    assert!(a.trade_enabled() && b.trade_enabled());
    assert_eq!(restored.towns(), world.towns());
    assert_eq!(a.sea_cargo(), b.sea_cargo());
    assert_eq!(a.trade_totals(), b.trade_totals());
    assert_eq!(a.total_coins(), b.total_coins());
    assert!(a.events().eq(b.events()));
}

#[test]
fn same_seed_same_trade() {
    let (a, b) = (trading(9, 8), trading(9, 8));
    assert_eq!(
        a.campaign().unwrap().trade_totals(),
        b.campaign().unwrap().trade_totals()
    );
    assert_eq!(a.towns(), b.towns());
}

#[test]
fn games_without_trade_keep_their_version_and_never_ship_alone() {
    let mut world = World::new_campaign_with_careers(42, 1_100, Difficulty::Gentle);
    for _ in 0..8 * DAYS {
        world.advance_day();
    }
    let campaign = world.campaign().unwrap();
    assert!(campaign.careers_enabled() && !campaign.trade_enabled());
    assert_eq!(version_of(&world), 10);
    assert_eq!(campaign.trade_totals().sailings, 0);
    assert!(campaign
        .events()
        .all(|event| event.kind != EventKind::SeaDeparture));
    let restored = replay::restore(&replay::encode(&world)).unwrap();
    assert!(!restored.campaign().unwrap().trade_enabled());
    assert_eq!(restored.towns(), world.towns());
}
