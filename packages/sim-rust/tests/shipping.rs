use strata_sim::{
    campaign::{sea_travel_days, Difficulty, EventKind},
    demo_world::{Decree, World},
    replay,
};

#[test]
fn a_ship_reserves_stock_and_replays_departure_and_arrival() {
    let scenario = || World::new_campaign(42, 1_100, Difficulty::Gentle);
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
        world.relocate_household(resident, 2).unwrap();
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
