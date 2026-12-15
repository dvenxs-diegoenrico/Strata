use strata_sim::calendar::{DAYS_PER_MONTH, DAYS_PER_WEEK, HOURS_PER_DAY};
use strata_sim::campaign::{Activity, Difficulty, EventKind};
use strata_sim::demo_world::{Decree, World, END_MONTH, TOWN_COUNT};
use strata_sim::replay;

#[test]
fn daily_replay_preserves_households_decision_causes_and_command_order() {
    let mut world = World::new_campaign(42, 1_100, Difficulty::Historical);
    let coins = world.campaign().unwrap().total_coins();
    world.advance_day();
    world.decide(7, Activity::Rest).unwrap();
    world.decree(0, Decree::Bless).unwrap();
    world.decide(8, Activity::Rest).unwrap();
    for _ in 0..10 {
        world.advance_day();
    }
    assert_eq!(world.tick(), 11 * HOURS_PER_DAY);
    let campaign = world.campaign().unwrap();
    assert_eq!(campaign.total_coins(), coins);
    let resolved = campaign
        .events()
        .filter(|event| event.kind == EventKind::Decision)
        .collect::<Vec<_>>();
    assert_eq!(resolved.len(), 2);
    for event in resolved {
        let cause = campaign.event(event.cause.unwrap()).unwrap();
        assert_eq!(cause.kind, EventKind::Order);
        assert_eq!(cause.actors, event.actors);
        assert!((1..=DAYS_PER_WEEK).contains(&(event.day - cause.day)));
    }
    let restored = replay::restore(&replay::encode(&world)).unwrap();
    assert_eq!(restored.tick(), world.tick());
    assert_eq!(
        restored.campaign().unwrap().difficulty(),
        Difficulty::Historical
    );
    assert_eq!(
        restored.campaign().unwrap().events().collect::<Vec<_>>(),
        campaign.events().collect::<Vec<_>>()
    );
    assert_eq!(restored.towns(), world.towns());
}

#[test]
fn century_campaign_conserves_grain_currency_and_lineages() {
    let mut world = World::new_campaign(42, 1_100, Difficulty::Gentle);
    let coins = world.campaign().unwrap().total_coins();
    while !world.finished() {
        world.advance();
        let campaign = world.campaign().unwrap();
        assert_eq!(campaign.total_coins(), coins);
        assert_eq!(
            world.population() as u32,
            world
                .towns()
                .iter()
                .map(|town| town.population)
                .sum::<u32>()
        );
        for town in world.towns() {
            if let Some(report) = town.last_market {
                let trade = report.trade;
                assert_eq!(
                    town.grain,
                    trade.opening_stock + trade.produced - trade.sold
                );
            }
        }
        if world.month().is_multiple_of(120) {
            println!(
                "month {} population {} births {} deaths {} tier {} generation {}",
                world.month(),
                world.population(),
                world.births(),
                world.deaths(),
                campaign.medicine_tier(),
                world.generation()
            );
        }
    }
    assert_eq!(world.month(), END_MONTH);
    assert!(world.population() >= 500);
    assert!(world.births() > 1_100);
    let campaign = world.campaign().unwrap();
    let houses = campaign.houses(&world);
    assert_eq!(
        houses
            .iter()
            .map(|house| house.recorded as usize)
            .sum::<usize>(),
        world.people().len()
    );
    assert_eq!(
        1_100 + world.births() - world.deaths(),
        world.population() as u32
    );
}

#[test]
fn assistance_is_replayed_and_transfers_balance_across_months() {
    let mut world = World::new_campaign(42, 1_100, Difficulty::Gentle);
    let before: [u32; TOWN_COUNT] = std::array::from_fn(|town| world.towns()[town].grain);
    let coins = world.campaign().unwrap().total_coins();
    let offer = world.grain_offer(0, 1);
    assert!(offer > 0);
    assert_eq!(world.send_grain(0, 1), Ok(offer));
    assert!(world.send_grain(0, 2).is_err());
    assert_eq!(world.towns()[0].grain, before[0] - offer);
    assert_eq!(world.towns()[1].grain, before[1] + offer);
    world.open_rations(1).unwrap();
    assert_eq!(world.providence(), 2);
    assert!(world.open_rations(1).is_err());
    world.advance();
    let campaign = world.campaign().unwrap();
    assert_eq!(campaign.ration_days(1), 0);
    let event = campaign
        .events()
        .find(|event| event.kind == EventKind::RationsDelivered)
        .unwrap();
    assert_eq!(event.day, DAYS_PER_WEEK);
    assert_eq!(
        campaign.event(event.cause.unwrap()).unwrap().kind,
        EventKind::Rations
    );
    assert_eq!(
        world.towns()[0].last_market.as_ref().unwrap().trade.sent,
        offer
    );
    assert_eq!(
        world.towns()[1]
            .last_market
            .as_ref()
            .unwrap()
            .trade
            .received,
        offer
    );
    for (i, town) in world.towns().iter().enumerate() {
        let trade = town.last_market.as_ref().unwrap().trade;
        assert_eq!(trade.opening_stock, before[i]);
        assert_eq!(
            town.grain,
            trade.opening_stock + trade.produced + trade.received
                - trade.sent
                - trade.sold
                - trade.distributed
        );
    }
    assert_eq!(world.campaign().unwrap().day(), DAYS_PER_MONTH);
    assert_eq!(world.campaign().unwrap().total_coins(), coins);
    let restored = replay::restore(&replay::encode(&world)).unwrap();
    assert_eq!(restored.towns(), world.towns());
    assert_eq!(restored.providence(), world.providence());
    assert_eq!(
        restored.campaign().unwrap().events().collect::<Vec<_>>(),
        campaign.events().collect::<Vec<_>>()
    );
}

/// Regression for the TypeScript command-log bug: a decree must not block the
/// orders that follow it, neither inside its year nor once it has lapsed.
#[test]
fn decrees_never_block_later_orders_and_the_replay_matches() {
    let mut world = World::new_campaign(42, 1_100, Difficulty::Gentle);
    world.advance_day();
    world.decree(0, Decree::Bless).unwrap();
    world.decide(7, Activity::Rest).unwrap();
    world.decree(1, Decree::Bless).unwrap();
    for _ in 0..10 {
        world.advance_day();
    }
    world.decide(8, Activity::Rest).unwrap();
    // A full year later the decrees have lapsed and orders still go through.
    for _ in 0..(12 * 28) {
        world.advance_day();
    }
    world.decree(0, Decree::Bless).unwrap();
    world.decide(9, Activity::Rest).unwrap();
    for _ in 0..10 {
        world.advance_day();
    }
    let campaign = world.campaign().unwrap();
    let decisions = campaign
        .events()
        .filter(|event| event.kind == EventKind::Decision)
        .count();
    assert_eq!(decisions, 3);
    let restored = replay::restore(&replay::encode(&world)).unwrap();
    assert_eq!(restored.tick(), world.tick());
    assert_eq!(restored.towns(), world.towns());
    assert_eq!(
        restored.campaign().unwrap().events().collect::<Vec<_>>(),
        campaign.events().collect::<Vec<_>>()
    );
}
