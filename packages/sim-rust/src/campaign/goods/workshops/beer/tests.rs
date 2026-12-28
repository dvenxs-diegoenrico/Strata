//! Beer: who buys it, what it takes from the granary and when the town stops making it.
use super::super::super::homes::tests::{change, family};
use super::super::super::neighbours::tests::bakery_street;
use super::*;

const GRAIN: u32 = 14;

/// A town with a brewery at work, 200 days of grain and coin to spend; nothing brewed yet.
fn brewery() -> World {
    let (mut world, ..) = bakery_street();
    let day = world.towns[0].population * intervention::GRAIN_PER_DAY;
    let brewer = world
        .campaign()
        .unwrap()
        .first_baker(&world, 0)
        .expect("the good hand");
    let campaign = change(&mut world);
    campaign.goods.places[0].step = GoodsStep::Workshops;
    campaign.markets[0].grain = day * 200;
    campaign.markets[0].price = 8;
    let mut shop = Workshop::new(WorkshopKind::Brewery, campaign.day, 100_000);
    shop.workers.push(brewer);
    campaign
        .goods
        .shops
        .staff
        .insert(brewer, (WorkshopKind::Brewery, 7));
    campaign.goods.shops.open[0].push(shop);
    campaign.day = campaign.day.next_multiple_of(DAYS_PER_WEEK);
    world
}

fn week(world: &mut World) {
    let mut campaign = world.campaign.take().unwrap();
    campaign.weekly_beer(world);
    campaign.day += DAYS_PER_WEEK;
    world.campaign = Some(campaign);
}

fn barrels(world: &World) -> u32 {
    world.campaign().unwrap().beer(0)
}

fn drinker(world: &World) -> (usize, usize) {
    let campaign = world.campaign().unwrap();
    let home = family(world, 1);
    (campaign.own_worker(world, home).unwrap(), home)
}

fn balanced(world: &World) {
    let campaign = world.campaign().unwrap();
    let made = campaign.beer_totals();
    let vat = campaign.goods.shops.beer[0].vat;
    assert_eq!(
        made.grain,
        made.returned + u64::from(GRAIN) * (made.brewed + u64::from(vat))
    );
    assert_eq!(
        made.brewed,
        made.sold + made.spoiled + u64::from(campaign.beer(0))
    );
}

#[test]
fn spending_buys_beer_first_and_the_rest_as_today() {
    let mut world = brewery();
    week(&mut world);
    week(&mut world);
    let (person, home) = drinker(&world);
    let campaign = change(&mut world);
    let price = campaign.beer_price(0);
    // Two weeks' rations of an adult are 112 units: 14 of them cost what 14 cost at the market.
    assert!(price >= 14, "{price}");
    campaign.homes[home].coins = 10_000;
    let before = (
        campaign.homes[home].coins,
        campaign.goods.shops.open[0][0].till,
    );
    let stock = campaign.beer(0);
    let paid = campaign.buy_beer(0, home, 30, price * 2);
    assert_eq!(paid, price);
    assert_eq!(before.0 - campaign.homes[home].coins, price);
    assert_eq!(campaign.goods.shops.open[0][0].till - before.1, price);
    assert_eq!(campaign.beer(0), stock - 1);
    // Dearer than half of what they had in mind, or not of age: as today.
    assert_eq!(campaign.buy_beer(0, home, 30, price * 2 - 1), 0);
    assert_eq!(campaign.buy_beer(0, home, 12, price * 2), 0);
    assert_eq!(campaign.beer(0), stock - 1);
    let _ = person;
}

/// One day of a twin whose follower spends, with or without beer in the barrels.
fn spend_a_day(world: &World, beer: bool) -> (u64, u64, u64, u8) {
    let mut world = world.clone();
    let (person, home) = drinker(&world);
    let campaign = change(&mut world);
    campaign.homes[home].coins = 10_000;
    campaign.lives[person].needs[2] = 100;
    if !beer {
        campaign.goods.shops.beer[0].barrels.clear();
    }
    let total = campaign.total_coins();
    world.decide(person, Activity::Spend).unwrap();
    let mut campaign = world.campaign.take().unwrap();
    let (till, firm) = (campaign.shop_coins(), campaign.markets[0].firm);
    // Decisions are weekly, each person on their own day.
    for _ in 0..DAYS_PER_WEEK {
        campaign.day += 1;
        campaign.make_decisions(&mut world);
    }
    assert_eq!(campaign.total_coins(), total);
    (
        campaign.shop_coins() - till,
        campaign.markets[0].firm - firm,
        10_000 - campaign.homes[home].coins,
        campaign.lives[person].needs[2],
    )
}

#[test]
fn a_treat_with_beer_is_company_too() {
    let mut world = brewery();
    week(&mut world);
    week(&mut world);
    let (none, with) = (spend_a_day(&world, false), spend_a_day(&world, true));
    assert_eq!(none.0, 0, "without beer the till sees nothing");
    assert!(with.0 > 0);
    assert_eq!(with.0 + with.1, none.0 + none.1, "the same coin is spent");
    assert_eq!(with.2, none.2);
    assert_eq!(with.3, none.3 + 15, "and it is drunk in company");
}

#[test]
fn a_week_of_beer_takes_a_week_to_make() {
    let mut world = brewery();
    let grain = world.campaign().unwrap().markets[0].grain;
    week(&mut world);
    let campaign = world.campaign().unwrap();
    assert_eq!(campaign.beer(0), 0);
    let vat = campaign.goods.shops.beer[0].vat;
    assert!(vat > 0);
    assert_eq!(grain - campaign.markets[0].grain, vat * GRAIN);
    week(&mut world);
    assert_eq!(barrels(&world), vat);
    balanced(&world);
}

#[test]
fn brewing_stops_before_hunger() {
    let mut world = brewery();
    week(&mut world);
    let day = world.towns[0].population * intervention::GRAIN_PER_DAY;
    let campaign = change(&mut world);
    let drought = campaign.event_add(EventKind::Weather, Some(0), &[], None, "Sequía.".into());
    campaign.weather_causes[0] = Some(drought);
    campaign.markets[0].grain = day * 60 - 1;
    let vat = campaign.goods.shops.beer[0].vat;
    let total = campaign.total_coins();
    let events = campaign.events().count();
    week(&mut world);
    let campaign = world.campaign().unwrap();
    assert_eq!(campaign.goods.shops.beer[0].vat, 0);
    assert_eq!(
        campaign.beer(0),
        0,
        "nor does what was in the vat become beer"
    );
    assert_eq!(campaign.markets[0].grain, day * 60 - 1 + vat * GRAIN);
    assert_eq!(campaign.total_coins(), total);
    let told = campaign.events().last().unwrap();
    assert_eq!((told.kind, told.cause), (EventKind::Goods, Some(drought)));
    // Told once a year at most.
    change(&mut world).markets[0].grain = 0;
    week(&mut world);
    week(&mut world);
    assert_eq!(world.campaign().unwrap().events().count(), events + 1);
    balanced(&world);
}

#[test]
fn a_small_brewery_that_pays_its_way_stays_open() {
    let mut world = brewery();
    let mut campaign = world.campaign.take().unwrap();
    for _ in 0..6 {
        let shop = &mut campaign.goods.shops.open[0][0];
        (shop.fresh, shop.served, shop.income, shop.wages) = (false, 20, 1_000, 900);
        campaign.settle_shops(&mut world, 0);
        assert!(campaign.working(0, WorkshopKind::Brewery).is_some());
    }
}

#[test]
fn beer_spoils() {
    let mut world = brewery();
    week(&mut world);
    week(&mut world);
    assert!(barrels(&world) > 0);
    change(&mut world).markets[0].grain = 0;
    for _ in 0..5 {
        week(&mut world);
    }
    assert_eq!(barrels(&world), 0);
    assert!(world.campaign().unwrap().beer_totals().spoiled > 0);
    balanced(&world);
}

#[test]
fn it_brews_what_the_town_drinks() {
    let mut world = brewery();
    week(&mut world);
    week(&mut world);
    let (_, home) = drinker(&world);
    for _ in 0..30 {
        let campaign = change(&mut world);
        campaign.homes[home].coins = 1_000_000;
        for _ in 0..60 {
            campaign.buy_beer(0, home, 30, 1_000);
        }
        week(&mut world);
    }
    let thirsty = world.campaign().unwrap().goods.shops.beer[0].vat;
    assert!((40..=70).contains(&thirsty), "{thirsty}");
    // Nobody drinks: a small batch, not a barrel for sixty.
    for _ in 0..8 {
        week(&mut world);
    }
    let campaign = world.campaign().unwrap();
    assert!(campaign.beer(0) + campaign.goods.shops.beer[0].vat <= 40);
    balanced(&world);
}

#[test]
fn a_closed_brewery_gives_its_grain_back() {
    let mut world = brewery();
    week(&mut world);
    week(&mut world);
    let mut campaign = world.campaign.take().unwrap();
    let total = campaign.total_coins();
    let (grain, vat) = (campaign.markets[0].grain, campaign.goods.shops.beer[0].vat);
    assert!(vat > 0);
    campaign.close_shop(&mut world, 0, WorkshopKind::Brewery, None);
    assert_eq!(campaign.markets[0].grain, grain + vat * GRAIN);
    assert_eq!(campaign.total_coins(), total);
    assert_eq!(campaign.beer(0), 0);
    world.campaign = Some(campaign);
    balanced(&world);
}

#[test]
fn a_brewery_waits_for_the_oven_and_for_plenty() {
    let mut ready = brewery();
    let campaign = change(&mut ready);
    campaign.goods.shops = Shops::default();
    campaign.treasury[0] = 1_000_000;
    campaign.goods.neighbours.asked[0] = 100;
    let builder = campaign.lives.len();
    assert!(builder > 0);
    let home = family(&ready, 2);
    let builder = ready.campaign().unwrap().own_worker(&ready, home).unwrap();
    change(&mut ready).goods.homes.building[builder] = 600;
    let started = |world: &World| {
        let mut world = world.clone();
        let mut campaign = world.campaign.take().unwrap();
        campaign.open_site(&world, 0);
        let sites = &campaign.goods.shops.sites;
        sites.iter().map(|site| site.kind).collect::<Vec<_>>()
    };
    assert_eq!(started(&ready), [WorkshopKind::Bakery]);
    let baker = ready.campaign().unwrap().first_baker(&ready, 0).unwrap();
    let campaign = change(&mut ready);
    for kind in [WorkshopKind::Mill, WorkshopKind::Bakery] {
        let mut shop = Workshop::new(kind, campaign.day, 0);
        shop.workers.push(baker);
        campaign.goods.shops.open[0].push(shop);
    }
    assert!(started(&ready).is_empty(), "nobody has asked for a drink");
    let campaign = change(&mut ready);
    for _ in 0..40 {
        // With no brewery, whoever could have paid for a beer is remembered.
        assert_eq!(campaign.buy_beer(0, home, 30, 1_000), 0);
        assert_eq!(campaign.buy_beer(0, home, 30, 2), 0);
    }
    assert!(
        started(&ready).is_empty(),
        "asked this month, looked at the next"
    );
    change(&mut ready).count_thirst(0);
    assert_eq!(started(&ready), [WorkshopKind::Brewery]);
    let mut fewer = ready.clone();
    for _ in 0..39 {
        change(&mut fewer).buy_beer(0, home, 30, 1_000);
    }
    change(&mut fewer).count_thirst(0);
    assert!(started(&fewer).is_empty());
    let day = ready.towns[0].population * intervention::GRAIN_PER_DAY;
    change(&mut ready).markets[0].grain = day * 179;
    assert!(started(&ready).is_empty());
}
