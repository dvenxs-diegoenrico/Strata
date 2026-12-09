use strata_sim::{
    campaign::{Difficulty, DroughtProtection},
    demo_world::{Decree, World, TOWN_COUNT},
    replay,
};

#[test]
fn rivers_keep_harvest_and_wells_safe_when_the_rains_fail() {
    let (mut world, town) = (0..160)
        .find_map(|seed| {
            let world =
                World::new_seeded_campaign(seed, 40, Difficulty::Gentle, Default::default());
            let campaign = world.campaign().unwrap();
            let town = (0..TOWN_COUNT).find(|&town| {
                let weather = campaign.weather_status(town).unwrap();
                weather.protection == DroughtProtection::River && weather.next_rainfall_yield < 82
            })?;
            Some((world, town))
        })
        .expect("river town with an impending drop in rainfall");
    let before = world.providence();
    assert!(world.decree(town, Decree::Drought).is_err());
    assert_eq!(world.providence(), before);
    assert!(world.towns()[town].order.is_none());
    assert!(world.campaign().unwrap().drought_watch(town).is_none());
    for _ in 0..7 {
        world.advance_day();
    }
    let campaign = world.campaign().unwrap();
    assert!(campaign.weather_status(town).unwrap().rainfall_yield < 82);
    assert_eq!(world.towns()[town].weather, 100);
    assert!(!world.towns()[town].drought());
    assert_eq!(campaign.well(town).unwrap().water, 100);
    assert_eq!(campaign.food_report(town).unwrap().drought_loss, 0);
    let restored = replay::restore(&replay::encode(&world)).unwrap();
    assert_eq!(restored.towns(), world.towns());
    assert_eq!(
        restored.campaign().unwrap().weather_status(town),
        campaign.weather_status(town)
    );
}

#[test]
fn lakes_buffer_drought_without_turning_into_rivers() {
    let (mut world, lakeside, dry) = (0..100)
        .find_map(|seed| {
            let world =
                World::new_seeded_campaign(seed, 100, Difficulty::Gentle, Default::default());
            let campaign = world.campaign().unwrap();
            let lake = (0..TOWN_COUNT)
                .find(|&town| campaign.drought_protection(town) == DroughtProtection::Lake)?;
            let dry = (0..TOWN_COUNT)
                .find(|&town| campaign.drought_protection(town) == DroughtProtection::None)?;
            Some((world, lake, dry))
        })
        .expect("lake and dry settlements on the same map");
    world.decree(lakeside, Decree::Drought).unwrap();
    world.decree(dry, Decree::Drought).unwrap();
    for _ in 0..7 {
        world.advance_day();
    }
    let campaign = world.campaign().unwrap();
    assert!(world.towns()[lakeside].drought() && world.towns()[dry].drought());
    assert!(campaign.drought_decree_yield(lakeside) > campaign.drought_decree_yield(dry));
    assert!(campaign.well(lakeside).unwrap().water > campaign.well(dry).unwrap().water);
}
