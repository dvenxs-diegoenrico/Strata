use strata_sim::{
    calendar::DAYS_PER_WEEK,
    campaign::{Difficulty, EventKind, IRRIGATION_COST},
    demo_world::{Decree, World, TOWN_COUNT},
    replay,
};

mod common;
#[test]
fn a_forecast_arrives_before_the_actual_drought_and_is_its_cause() {
    let mut world = World::new_campaign(42, 1_100, Difficulty::Gentle);
    let (town, forecast, warning_id) = loop {
        world.advance_day();
        let campaign = world.campaign().unwrap();
        assert!(campaign.day() < 12 * 336, "fixture must contain a forecast");
        if let Some(warning) = campaign
            .events()
            .rev()
            .take_while(|e| e.day == campaign.day())
            .find(|e| e.kind == EventKind::WeatherWarning)
        {
            let town = warning.town.unwrap();
            break (town, campaign.drought_watch(town).unwrap(), warning.id);
        }
    };
    assert_eq!(forecast.starts_on - world.campaign().unwrap().day(), 168);
    while world.campaign().unwrap().day() < forecast.starts_on {
        world.advance_day();
    }
    assert_eq!(world.towns()[town].weather, forecast.yield_percent);
    assert!(world.towns()[town].drought());
    let event = world
        .campaign()
        .unwrap()
        .events()
        .find(|e| {
            e.kind == EventKind::Weather && e.town == Some(town) && e.day == forecast.starts_on
        })
        .unwrap();
    assert_eq!(event.cause, Some(warning_id));
}

#[test]
fn a_well_saves_some_harvest_spends_real_water_and_replays_after_rations() {
    let seed = common::dry_seed(&[0]);
    let scenario = || {
        let mut world =
            World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, Default::default());
        world.decree(0, Decree::Drought).unwrap();
        world
    };
    let mut baseline = scenario();
    let mut irrigated = scenario();
    assert!(irrigated.irrigate(TOWN_COUNT).is_err());
    assert!(irrigated.irrigate(1).is_err());
    irrigated.irrigate(0).unwrap();
    assert!(irrigated.irrigate(0).is_err());
    assert_eq!(
        irrigated.campaign().unwrap().well(0).unwrap().water,
        100 - IRRIGATION_COST
    );
    irrigated.open_rations(1).unwrap();
    for _ in 0..=DAYS_PER_WEEK {
        baseline.advance_day();
        irrigated.advance_day();
        let a = baseline.campaign().unwrap().food_report(0).unwrap();
        let b = irrigated.campaign().unwrap().food_report(0).unwrap();
        assert_eq!(b.harvest, a.harvest + b.irrigation_gain);
        assert_eq!(
            b.irrigation_gain > 0,
            irrigated.campaign().unwrap().day() <= DAYS_PER_WEEK
        );
    }
    assert_eq!(irrigated.campaign().unwrap().well(0).unwrap().remaining, 0);
    let restored = replay::restore(&replay::encode(&irrigated)).unwrap();
    assert_eq!(restored.towns(), irrigated.towns());
    assert_eq!(
        restored.campaign().unwrap().well(0),
        irrigated.campaign().unwrap().well(0)
    );
    assert_eq!(
        restored.campaign().unwrap().events().collect::<Vec<_>>(),
        irrigated.campaign().unwrap().events().collect::<Vec<_>>()
    );
    while irrigated.campaign().unwrap().day() < 200 {
        irrigated.advance_day();
    }
    assert_eq!(irrigated.campaign().unwrap().well(0).unwrap().water, 0);
    assert!(irrigated.irrigate(0).is_err());
    while irrigated.campaign().unwrap().day() < 343 {
        irrigated.advance_day();
    }
    assert!(!irrigated.towns()[0].drought());
    assert!(irrigated.campaign().unwrap().well(0).unwrap().water > 0);
}
