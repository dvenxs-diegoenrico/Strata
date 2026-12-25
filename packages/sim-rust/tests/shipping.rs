use strata_sim::{
    campaign::{sea_travel_days, Difficulty, EventKind},
    demo_world::{Decree, World},
    replay,
};

mod common;
#[test]
fn a_ship_reserves_stock_and_replays_departure_and_arrival() {
    let seed = common::dry_seed(&[0]);
    let scenario =
        || World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, Default::default());
    let mut world = scenario();
    let mut baseline = scenario();
    assert!(world.send_sea_grain(0, 1).is_err());
    assert!(world.send_sea_grain(5, 0).is_err());
    let planned = world.grain_offer(0, 3);
    let cargo = world.send_sea_grain(0, 3).unwrap();
    assert_eq!(cargo.grain, planned);
    assert_eq!(
        cargo.arrival - cargo.departure,
        sea_travel_days(0, 3).unwrap()
    );
    assert_eq!(
        world.towns()[0].grain + cargo.grain,
        baseline.towns()[0].grain
    );
    assert_eq!(world.towns()[3].grain, baseline.towns()[3].grain);
    assert!(world.send_sea_grain(0, 2).is_err());
    // A v7 input after the sailing must keep the v8 command encoding.
    for world in [&mut world, &mut baseline] {
        world.decree(0, Decree::Drought).unwrap();
        let resident = world.villager(0, None).unwrap();
        world.relocate_household(resident, 1).unwrap();
    }
    let restored_at_sea = replay::restore(&replay::encode(&world)).unwrap();
    assert_eq!(restored_at_sea.campaign().unwrap().sea_cargo(), &[cargo]);
    assert_eq!(restored_at_sea.towns(), world.towns());
    for day in 1..cargo.arrival {
        world.advance_day();
        baseline.advance_day();
        assert_eq!(world.campaign().unwrap().day(), day);
        assert_eq!(world.campaign().unwrap().sea_cargo(), &[cargo]);
        assert_eq!(world.towns()[3].grain, baseline.towns()[3].grain);
    }
    world.advance_day();
    baseline.advance_day();
    let campaign = world.campaign().unwrap();
    assert!(campaign.sea_cargo().is_empty());
    assert_eq!(
        world.towns()[3].grain,
        baseline.towns()[3].grain + cargo.grain
    );
    let arrival = campaign
        .events()
        .find(|event| event.kind == EventKind::SeaArrival)
        .unwrap();
    assert_eq!((arrival.town, arrival.day), (Some(3), cargo.arrival));
    assert_eq!(
        campaign.event(arrival.cause.unwrap()).unwrap().kind,
        EventKind::SeaDeparture
    );
    let replayed = replay::restore(&replay::encode(&world)).unwrap();
    assert_eq!(replayed.towns(), world.towns());
    assert!(replayed.campaign().unwrap().events().eq(campaign.events()));
}

#[test]
fn land_routes_never_cross_the_sea() {
    use strata_sim::campaign::island_of;
    let (home, across) = (0, 3);
    let seed = common::dry_seed(&[home]);
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, Default::default());
    assert_ne!(island_of(home), island_of(across));
    let before = world.towns().to_vec();
    assert!(world.grain_offer(home, across) > 0, "stock is available");
    assert!(world.send_grain(home, across).is_err());
    world.decree(home, Decree::Drought).unwrap();
    let resident = world.villager(home, None).unwrap();
    assert!(world.relocate_household(resident, across).is_err());
    assert!(world.relocation_plan(resident, across).is_err());
    // Nothing moved, and nothing was recorded for a replay to repeat.
    assert_eq!(world.towns()[across], before[across]);
    assert_eq!(world.towns()[home].population, before[home].population);
    let restored = replay::restore(&replay::encode(&world)).unwrap();
    assert_eq!(restored.towns(), world.towns());
    // The same pair still works by sea, and same-island pairs by land. Each
    // control gets a fresh world: a shipment spends the origin's spare stock.
    let fresh = || World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, Default::default());
    assert!(fresh().send_sea_grain(home, across).is_ok());
    assert!(fresh().send_grain(home, 1).is_ok());
}
