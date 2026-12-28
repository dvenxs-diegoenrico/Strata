//! What needs a town's knowledge to be set or taken by hand.
use super::*;

fn game() -> World {
    let options = CampaignOptions {
        goods: true,
        ..CampaignOptions::GAME
    };
    World::new_seeded_campaign(1, 1_100, Difficulty::Gentle, options)
}

/// Gives or takes a technique, without the event a discovery would tell.
fn know(world: &mut World, town: usize, id: &str, on: bool) {
    let index = discoveries::technique_ids().iter().position(|&t| t == id);
    let campaign = world.campaign.as_mut().unwrap();
    let held = &mut campaign.discovery.as_mut().unwrap().held;
    held[index.unwrap()][town] = on.then_some(0);
}

fn months(world: &mut World, count: u32) {
    for _ in 0..count {
        let mut campaign = world.campaign.take().unwrap();
        campaign.monthly_goods(world);
        world.campaign = Some(campaign);
    }
}

fn step(world: &World) -> GoodsStep {
    world.campaign().unwrap().goods_step(0)
}

#[test]
fn a_step_takes_a_year_of_knowing_and_is_lost_at_once() {
    let mut world = game();
    months(&mut world, 1);
    for id in ["agriculture.rotation", "trade.weights", "craft.iron_tools"] {
        know(&mut world, 0, id, true);
    }
    months(&mut world, 11);
    assert_eq!(step(&world), GoodsStep::Home);
    months(&mut world, 1);
    assert_eq!(step(&world), GoodsStep::GoodHand);
    months(&mut world, 11);
    assert_eq!(step(&world), GoodsStep::GoodHand, "one step at a time");
    months(&mut world, 1);
    assert_eq!(step(&world), GoodsStep::Workshops);
    know(&mut world, 0, "craft.iron_tools", false);
    months(&mut world, 1);
    assert_eq!(step(&world), GoodsStep::GoodHand);
    // Without the first link nothing after it stands, whatever else the town knows.
    know(&mut world, 0, "craft.iron_tools", true);
    know(&mut world, 0, "agriculture.rotation", false);
    months(&mut world, 1);
    assert_eq!(step(&world), GoodsStep::Home);
}

#[test]
fn a_gap_starts_the_year_again() {
    let mut world = game();
    months(&mut world, 1);
    know(&mut world, 0, "agriculture.rotation", true);
    months(&mut world, 11);
    know(&mut world, 0, "agriculture.rotation", false);
    months(&mut world, 1);
    know(&mut world, 0, "agriculture.rotation", true);
    months(&mut world, 11);
    assert_eq!(step(&world), GoodsStep::Home);
    months(&mut world, 1);
    assert_eq!(step(&world), GoodsStep::GoodHand);
}

#[test]
fn a_town_founded_late_starts_with_what_it_knows() {
    let mut world = game();
    for id in ["agriculture.rotation", "trade.weights", "craft.iron_tools"] {
        know(&mut world, 0, id, true);
    }
    // The first month a town is looked at is its founding.
    let told = world.campaign().unwrap().events.len();
    months(&mut world, 1);
    assert_eq!(step(&world), GoodsStep::Workshops);
    assert_eq!(world.campaign().unwrap().events.len(), told, "no news");
}

#[test]
fn unknown_techniques_in_the_data_are_refused() {
    let text = include_str!("../../../../../data/world/goods_rules.json");
    assert!(parse(text).is_ok());
    let wrong = text.replace("agriculture.rotation", "agriculture.rotatoin");
    assert!(parse(&wrong).err().unwrap().contains("rotatoin"));
}

#[test]
fn grain_is_counted_in_days_of_the_whole_town() {
    let mut world = game();
    let people = world.towns()[0].population;
    let campaign = world.campaign.as_mut().unwrap();
    campaign.markets[0].grain = people * intervention::GRAIN_PER_DAY * 90;
    assert_eq!(world.campaign().unwrap().grain_days(&world, 0), 90);
    world.towns[0].population = 0;
    assert_eq!(world.campaign().unwrap().grain_days(&world, 0), 0);
}

#[test]
fn an_abandoned_town_keeps_no_step() {
    let mut world = game();
    months(&mut world, 1);
    know(&mut world, 0, "agriculture.rotation", true);
    months(&mut world, 12);
    assert_eq!(step(&world), GoodsStep::GoodHand);
    let people = std::mem::take(&mut world.towns[0].population);
    months(&mut world, 1);
    assert_eq!(step(&world), GoodsStep::Home);
    // Whoever settles there again does what the town knows then.
    know(&mut world, 0, "agriculture.rotation", false);
    world.towns[0].population = people;
    months(&mut world, 1);
    assert_eq!(step(&world), GoodsStep::Home);
}
