use strata_sim::calendar::{Cadence, Calendar, HOURS_PER_MONTH, HOURS_PER_YEAR};
use strata_sim::demo_world::{Decree, LifeAction, World};
use strata_sim::hash::Hasher;
use strata_sim::market::{next_price, PriceRules};
use strata_sim::replay;

#[test]
fn matches_original_calendar_at_year_and_agent_boundaries() {
    assert_eq!(HOURS_PER_MONTH, 672);
    assert_eq!(HOURS_PER_YEAR, 8064);
    let before = Calendar::at(HOURS_PER_YEAR - 1);
    assert_eq!(
        (
            before.year,
            before.month,
            before.day_of_month,
            before.day_of_week,
            before.hour
        ),
        (0, 11, 27, 6, 23)
    );
    assert!(Cadence::Year.begins_at(HOURS_PER_YEAR));
    assert!(!Cadence::Week.begins_at(HOURS_PER_YEAR + 24));
    assert!(Calendar::is_agent_day(HOURS_PER_YEAR + 24, 1));
    assert!(!Calendar::is_agent_day(HOURS_PER_YEAR + 25, 1));
}

#[test]
fn retains_the_original_sticky_price_behavior() {
    let rules = PriceRules {
        min: 20,
        max: 400_000,
        step_percent: 8,
        low_stock_days: 30,
        high_stock_days: 90,
    };
    assert_eq!(next_price(100, 55, 2, 60, rules), 108);
    assert_eq!(next_price(100, 55, 2, 50, rules), 100);
    assert_eq!(next_price(100, 180, 2, 180, rules), 92);
    assert_eq!(next_price(20, 180, 2, 180, rules), 20);
    assert_eq!(next_price(399_999, 55, 2, 60, rules), 400_000);
}

#[test]
fn decree_lowers_crop_in_the_trace_and_every_payment_conserves_coins() {
    let mut plain = World::new(42, 1_100);
    let mut drought = World::new(42, 1_100);
    let money = drought.towns()[2].market.total_coins();
    drought.decree(2, Decree::Drought).unwrap();
    plain.advance();
    drought.advance();
    let normal = plain.towns()[2].last_market.unwrap();
    let lowered = drought.towns()[2].last_market.unwrap();
    assert_eq!(lowered.order, Some(Decree::Drought));
    assert_eq!(lowered.weather, normal.weather);
    assert!(lowered.trade.produced.abs_diff(normal.trade.produced / 2) <= 1);
    for _ in 0..96 {
        let town = &drought.towns()[2];
        assert_eq!(town.market.total_coins(), money);
        let trade = town.last_market.unwrap().trade;
        assert_eq!(trade.paid, u64::from(trade.sold) * u64::from(trade.price));
        assert!(trade.sold <= trade.demand);
        drought.advance();
    }
}

#[test]
fn saved_decrees_resume_the_same_world_and_corruption_is_rejected() {
    let mut straight = World::new(42, 1_100);
    straight.decree(1, Decree::Drought).unwrap();
    for _ in 0..20 {
        straight.advance();
    }
    straight.decree(1, Decree::Bless).unwrap();
    let mut bytes = replay::encode(&straight);
    let mut loaded = replay::restore(&bytes).unwrap();
    assert_eq!(loaded.orders(), straight.orders());
    assert_eq!(loaded.orders()[1].tick, 20 * HOURS_PER_MONTH);
    for _ in 0..40 {
        assert_eq!(loaded.towns(), straight.towns());
        assert_eq!(
            loaded.entries().collect::<Vec<_>>(),
            straight.entries().collect::<Vec<_>>()
        );
        assert_eq!(
            (loaded.births(), loaded.deaths()),
            (straight.births(), straight.deaths())
        );
        loaded.advance();
        straight.advance();
    }
    bytes[13] ^= 0x01;
    assert!(replay::restore(&bytes).is_err());
}

#[test]
fn a_life_choice_changes_the_next_harvest_and_replays() {
    let mut plain = World::new(42, 1_100);
    let mut played = World::new(42, 1_100);
    let resident = played
        .residents(2)
        .find(|&id| (16..70).contains(&played.person(id).age(1)))
        .unwrap();
    played.choose_life(resident, LifeAction::Help).unwrap();
    assert!(played.choose_life(resident, LifeAction::Rest).is_err());
    let mut reloaded = replay::restore(&replay::encode(&played)).unwrap();
    assert_eq!(reloaded.pending_life(), played.pending_life());
    plain.advance();
    played.advance();
    reloaded.advance();
    assert_eq!(reloaded.towns(), played.towns());
    assert!(played.pending_life().is_none());
    assert!(
        played.towns()[2].last_market.unwrap().trade.produced
            > plain.towns()[2].last_market.unwrap().trade.produced
    );
    assert!(played
        .entries()
        .any(|event| event.text.contains("ayudó en la cosecha")));
}

#[test]
fn still_loads_the_decree_only_format_from_020() {
    let mut legacy = b"STRATAR\0".to_vec();
    for word in [1u32, 42, 1_100, HOURS_PER_MONTH, 0] {
        legacy.extend_from_slice(&word.to_le_bytes());
    }
    legacy.extend_from_slice(&[2, 1]);
    for word in Hasher::default().bytes(&legacy).digest_parts() {
        legacy.extend_from_slice(&word.to_le_bytes());
    }
    let restored = replay::restore(&legacy).unwrap();
    assert_eq!(restored.month(), 1);
    assert_eq!(restored.towns()[2].order, Some((Decree::Drought, 12)));
    assert!(restored.life_orders().is_empty());
}

#[test]
fn new_blessings_change_their_own_outcomes_and_replay() {
    let mut plain = World::new(42, 20_000);
    let mut blessed = World::new(42, 20_000);
    blessed.decree(0, Decree::Shelter).unwrap();
    blessed.decree(1, Decree::Families).unwrap();
    assert_eq!(blessed.providence(), 0);
    let mut loaded = replay::restore(&replay::encode(&blessed)).unwrap();
    plain.advance();
    blessed.advance();
    loaded.advance();
    assert_eq!(loaded.towns(), blessed.towns());
    let deaths = |world: &World| {
        world
            .people()
            .filter(|(_, person)| person.town == 0 && person.died == Some(1))
            .count()
    };
    let births = |world: &World| {
        world
            .people()
            .filter(|(_, person)| person.town == 1 && person.born == 1)
            .count()
    };
    assert!(deaths(&blessed) < deaths(&plain));
    assert!(births(&blessed) > births(&plain));
    for _ in 1..6 {
        blessed.advance();
    }
    assert!(blessed.towns()[0].order.is_none());
    assert_eq!(blessed.towns()[1].order, Some((Decree::Families, 12)));
}
