//! What only the inside of the layer can set up: shares no order would reach at once.
use super::*;

fn game(seed: u32) -> World {
    let options = CampaignOptions {
        hands: true,
        ..CampaignOptions::GAME
    };
    World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options)
}

fn set(world: &mut World, town: usize, shares: [u32; 5]) {
    world.campaign.as_mut().unwrap().hands.shares[town] = Some(shares);
}

#[test]
fn each_hand_adds_less_than_the_last() {
    assert_eq!([curve(0), curve(500), curve(1_000)], [0, 625, 1_000]);
    let mut last = 0;
    let mut step = u64::MAX;
    for r in (50..=2_000).step_by(50) {
        let now = curve(r);
        assert!(now >= last && now - last <= step, "at {r}");
        (step, last) = (now - last, now);
    }
    assert_eq!(last, 1_125);
}

#[test]
fn an_area_nobody_should_work_yields_nothing() {
    let mut world = game(42);
    set(&mut world, 0, [930, 0, 30, 20, 20]);
    let campaign = world.campaign().unwrap();
    assert_eq!(campaign.area_yield(0, Area::Sea), 0);
}

#[test]
fn more_hands_in_the_fields_bring_more_grain_and_tire_them() {
    let (mut plain, mut worked) = (game(1), game(1));
    let town = 0;
    let before = plain.campaign().unwrap().shares(town);
    // The woods keep their hands: cold homes would change what people do.
    set(&mut worked, town, [970, 0, 30, 0, 0]);
    let mut grown = [0u64; 2];
    for _ in 0..7 {
        for (sum, world) in grown.iter_mut().zip([&mut plain, &mut worked]) {
            // Room in the granary, so the store never cuts the harvest short.
            world.campaign.as_mut().unwrap().markets[town].grain = 5_000;
            world.advance_day();
            *sum += u64::from(world.campaign().unwrap().food_report(town).unwrap().harvest);
        }
    }
    let r = 970_000 / u64::from(before[0]);
    let more = grown[1] * 1_000 / grown[0];
    assert!(more.abs_diff(curve(r)) <= 10, "{more} for {}", curve(r));
    // Two years from just above the line where the town notices, then two more from near the floor.
    for tired in [140, 390] {
        worked.campaign.as_mut().unwrap().hands.tired[town] = tired;
        for _ in 0..2 * 12 * DAYS_PER_MONTH {
            worked.advance_day();
        }
        assert!(worked.campaign().unwrap().field_rest(town) < 850);
    }
    let campaign = worked.campaign.as_mut().unwrap();
    assert_eq!(campaign.field_rest(town), 600, "never under the floor");
    let told = |c: &Campaign, word: &str| {
        c.events()
            .filter(|e| e.kind == EventKind::Ecology && e.town == Some(town))
            .filter(|e| e.text.contains(word))
            .count()
    };
    assert_eq!(told(campaign, "cansada"), 1);
    campaign.hands.shares[town] = None;
    for _ in 0..13 * 12 * DAYS_PER_MONTH {
        worked.advance_day();
    }
    let campaign = worked.campaign().unwrap();
    assert_eq!(campaign.field_rest(town), 1_000);
    assert_eq!(told(campaign, "descansada"), 1);
}

#[test]
fn every_area_feels_its_hands() {
    let mut world = game(1);
    let base = world.campaign().unwrap().default_shares(0);
    let sea = base[1];
    assert!(sea > 0, "seed 1's first town fishes");
    // Nobody at sea, in the woods, at the works or on watch.
    set(&mut world, 0, [1_000, 0, 0, 0, 0]);
    let mut plain = game(1);
    let coins = plain.campaign().unwrap().total_coins();
    for world in [&mut world, &mut plain] {
        world.campaign.as_mut().unwrap().treasury[0] += 50_000;
        for _ in 0..2 * DAYS_PER_MONTH {
            world.advance_day();
        }
        let campaign = world.campaign().unwrap();
        assert_eq!(campaign.total_coins(), coins + 50_000);
    }
    let (idle, plain) = (world.campaign().unwrap(), plain.campaign().unwrap());
    assert_eq!(idle.food_report(0).unwrap().fish_caught, 0);
    assert!(plain.food_report(0).unwrap().fish_caught > 0);
    assert!(idle.watch_level(0) < plain.watch_level(0));
    assert_eq!(
        idle.unrest_parts(0).relief,
        plain.unrest_parts(0).relief.min(0)
    );
    assert!(idle.forest(0).0 > plain.forest(0).0, "uncut woods grow");
    assert_eq!(idle.hands_comfort(0), -20);
    assert!(!idle.wood_for_houses(0) && plain.wood_for_houses(0));
}

#[test]
fn a_chartered_town_starts_with_default_shares() {
    let mut world = game(1);
    set(&mut world, 0, [1_000, 0, 0, 0, 0]);
    let campaign = world.campaign().unwrap();
    for town in TOWN_COUNT..MAX_TOWNS {
        assert_eq!(campaign.shares(town), campaign.default_shares(town));
        assert_eq!(campaign.field_rest(town), 1_000);
    }
}

#[test]
fn a_trade_that_does_not_exist_is_refused() {
    let text = include_str!("../../../../../data/world/hands.json");
    assert!(compile(text).is_ok());
    assert!(compile(&text.replacen("\"farmer\"", "\"wizard\"", 1)).is_err());
    assert!(compile(&text.replacen("\"works\": 20", "\"works\": 21", 1)).is_err());
}
