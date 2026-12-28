//! The town's mill and oven: what opens them, who works there, who pays and what closes them.
use super::super::homes::tests::{change, live};
use super::super::neighbours::tests::bakery_street;
use super::*;

/// The town of the good hand, grown to workshops: knowledge, a builder, grain, coin and customers.
fn ready() -> (World, usize) {
    let (mut world, _, baker) = bakery_street();
    let campaign = change(&mut world);
    campaign.goods.places[0].step = GoodsStep::Workshops;
    for home in &mut campaign.homes {
        home.coins = 100_000;
    }
    campaign.treasury[0] = 1_000_000;
    let builder = {
        let campaign = world.campaign().unwrap();
        let home = super::super::homes::tests::family(&world, 2);
        campaign.own_worker(&world, home).unwrap()
    };
    change(&mut world).goods.homes.building[builder] = 600;
    grain(&mut world, 200);
    (world, baker)
}

fn grain(world: &mut World, days: u32) {
    let day = world.towns[0].population * intervention::GRAIN_PER_DAY;
    change(world).markets[0].grain = day * days;
}

fn month(world: &mut World) {
    let mut campaign = world.campaign.take().unwrap();
    campaign.monthly_shops(world);
    campaign.monthly_orders(world);
    world.campaign = Some(campaign);
}

/// Days of building and pay, with nothing else of the island moving.
fn days(world: &mut World, count: u32) {
    let mut campaign = world.campaign.take().unwrap();
    for _ in 0..count {
        campaign.day += 1;
        campaign.daily_making(world);
        campaign.pay_shops(world);
    }
    world.campaign = Some(campaign);
}

/// A town whose bakery is open and has had its first customers.
fn open() -> (World, usize) {
    let (mut world, baker) = ready();
    month(&mut world);
    month(&mut world);
    days(&mut world, 28 * 5);
    grain(&mut world, 200);
    month(&mut world);
    assert!(shop(&world, WorkshopKind::Bakery).is_some());
    (world, baker)
}

fn shop(world: &World, kind: WorkshopKind) -> Option<&Workshop> {
    let shops = world.campaign().unwrap().workshops(0);
    shops.iter().find(|shop| shop.kind == kind)
}

#[test]
fn the_first_oven_opens_when_the_town_can_feed_itself() {
    let (ready, baker) = ready();
    for reason in ["bread", "asked", "builder", "step"] {
        let mut world = ready.clone();
        month(&mut world);
        match reason {
            "bread" => grain(&mut world, 119),
            "asked" => change(&mut world).goods.neighbours.asked[0] = 59,
            "builder" => {
                let campaign = change(&mut world);
                campaign.goods.homes.building.fill(0);
                campaign.jobs.clear();
            }
            _ => change(&mut world).goods.places[0].step = GoodsStep::GoodHand,
        }
        let mut campaign = world.campaign.take().unwrap();
        campaign.monthly_shops(&mut world);
        assert!(campaign.goods.shops.sites.is_empty(), "{reason}");
    }
    let mut world = ready;
    let total = world.campaign().unwrap().total_coins();
    month(&mut world);
    month(&mut world);
    let campaign = world.campaign().unwrap();
    assert_eq!(campaign.goods.shops.sites.len(), 1);
    assert_eq!(campaign.total_coins(), total);
    let paid = 1_000_000 - campaign.treasury[0];
    // 100 days of work and a month's wage for whoever works there, at 10 a day.
    assert!(paid >= 1_000 + 280, "{paid}");
    assert!(campaign.workshops(0).is_empty(), "it has to be built first");
    days(&mut world, 28 * 5);
    let campaign = world.campaign().unwrap();
    assert_eq!(campaign.total_coins(), total);
    let open = shop(&world, WorkshopKind::Bakery).unwrap();
    assert_eq!(open.workers[0], baker, "the good hand is its first baker");
    assert!(!campaign.good_hands(0).contains(&baker));
    let mut news = campaign.events().filter(|e| e.kind == EventKind::Goods);
    let opened = news.next_back().unwrap();
    assert_eq!(opened.actors.len(), 2, "its builder and its baker by name");
    assert!(opened.actors.contains(&baker));
}

#[test]
fn a_poor_town_waits_and_nobody_pays() {
    let (mut world, _) = ready();
    month(&mut world);
    let campaign = change(&mut world);
    campaign.treasury[0] = 0;
    for home in &mut campaign.homes {
        home.coins = 500;
    }
    let before = campaign.homes.clone();
    let mut campaign = world.campaign.take().unwrap();
    campaign.monthly_shops(&mut world);
    assert!(campaign.goods.shops.sites.is_empty());
    assert_eq!(campaign.homes, before);
}

#[test]
fn the_baker_leaves_the_fields_and_is_paid_by_the_till() {
    let (mut world, baker) = open();
    let campaign = world.campaign().unwrap();
    assert_eq!(campaign.workplace(baker), Some(WorkshopKind::Bakery));
    assert_eq!(campaign.area_of(&world, baker), None);
    let roster = campaign.area_roster(&world, 0);
    assert!(roster.iter().all(|&(id, _)| id != baker));
    let home = campaign.lives[baker].household;
    let purse = campaign.homes[home].coins;
    let till = shop(&world, WorkshopKind::Bakery).unwrap().till;
    days(&mut world, 1);
    let campaign = world.campaign().unwrap();
    let wage = campaign.homes[home].coins - purse;
    assert!(wage >= 10);
    let bakery = shop(&world, WorkshopKind::Bakery).unwrap();
    let hands = bakery.workers.len() as u64;
    assert_eq!(
        till - bakery.till,
        wage * hands,
        "nobody has a trade to earn more"
    );
    // An empty till owes nothing.
    change(&mut world).goods.shops.open[0][0].till = 0;
    let purse = world.campaign().unwrap().homes[home].coins;
    days(&mut world, 1);
    assert_eq!(world.campaign().unwrap().homes[home].coins, purse);
}

#[test]
fn the_oven_takes_the_good_hands_customers() {
    let (world, baker) = open();
    let campaign = world.campaign().unwrap();
    let bakery = shop(&world, WorkshopKind::Bakery).unwrap();
    assert!(bakery.served > 100, "{}", bakery.served);
    assert!(campaign.good_hands(0).iter().all(|&id| id != baker));
    let price = campaign.making_price(0, Order::Bread);
    assert!(price <= campaign.hand_price(0), "never dearer than at home");
}

#[test]
fn a_water_mill_needs_fewer_millers() {
    let (dry, water) = (
        rules().workshops.millers(0, false),
        rules().workshops.millers(0, true),
    );
    assert_eq!((dry, water), (0, 0));
    assert_eq!(rules().workshops.millers(1_200, false), 3);
    assert_eq!(rules().workshops.millers(1_200, true), 1);
    let by_hand = rules().workshops.bakers(1_200, false);
    assert_eq!((rules().workshops.bakers(1_200, true), by_hand), (6, 9));
}

#[test]
fn a_failing_oven_closes_and_leaves_nothing_behind() {
    let (mut world, baker) = open();
    let total = world.campaign().unwrap().total_coins();
    for home in &mut change(&mut world).homes {
        home.coins = 0;
    }
    let lost = total - world.campaign().unwrap().total_coins();
    for _ in 0..4 {
        grain(&mut world, 200);
        month(&mut world);
    }
    let campaign = world.campaign().unwrap();
    assert!(campaign.workshops(0).is_empty());
    assert_eq!(campaign.workplace(baker), None);
    assert_eq!(campaign.total_coins(), total - lost);
    // And it does not come back the month after.
    for home in &mut change(&mut world).homes {
        home.coins = 100_000;
    }
    month(&mut world);
    month(&mut world);
    let sites = &world.campaign().unwrap().goods.shops.sites;
    assert!(sites.iter().all(|site| site.kind == WorkshopKind::Brewery));
}

#[test]
fn a_hungry_town_sends_its_bakers_to_the_fields() {
    let (mut world, baker) = open();
    grain(&mut world, 59);
    month(&mut world);
    assert!(world.campaign().unwrap().workshops(0).is_empty());
    let campaign = world.campaign().unwrap();
    assert!(campaign.area_of(&world, baker).is_some());
}

#[test]
fn a_town_that_forgets_goes_back_to_its_ovens_at_home() {
    let (mut world, _) = open();
    let till = world.campaign().unwrap().shop_coins();
    let treasury = world.campaign().unwrap().treasury[0];
    change(&mut world).goods.places[0].step = GoodsStep::GoodHand;
    let mut campaign = world.campaign.take().unwrap();
    campaign.monthly_shops(&mut world);
    assert!(campaign.workshops(0).is_empty());
    assert_eq!(
        campaign.treasury[0],
        treasury + till,
        "tills and sites are swept"
    );
}

#[test]
fn a_fire_shuts_the_oven_for_two_months() {
    let (mut world, baker) = open();
    let campaign = change(&mut world);
    let fire = campaign.event_add(EventKind::Fire, Some(0), &[], None, "Arde.".into());
    campaign.shut_shops(0, fire);
    let until = campaign.day + 2 * DAYS_PER_MONTH;
    assert_eq!(campaign.workshops(0)[0].closed_until, until);
    assert_eq!(campaign.workplace(baker), None);
    let news = campaign.events().last().unwrap();
    assert_eq!((news.kind, news.cause), (EventKind::Goods, Some(fire)));
    change(&mut world).day += DAYS_PER_MONTH;
    grain(&mut world, 200);
    month(&mut world);
    assert_eq!(shop(&world, WorkshopKind::Bakery).unwrap().served, 0);
    change(&mut world).day += DAYS_PER_MONTH;
    month(&mut world);
    month(&mut world);
    assert!(shop(&world, WorkshopKind::Bakery).unwrap().served > 0);
}

#[test]
fn a_fire_on_a_building_site_opens_one_workshop_only() {
    let (mut world, _) = ready();
    month(&mut world);
    month(&mut world);
    let campaign = change(&mut world);
    let fire = campaign.event_add(EventKind::Fire, Some(0), &[], None, "Arde.".into());
    campaign.shut_shops(0, fire);
    let treasury = campaign.treasury[0];
    month(&mut world);
    let campaign = world.campaign().unwrap();
    assert_eq!(campaign.goods.shops.sites.len(), 1);
    assert!(campaign.treasury[0] >= treasury, "nothing is paid twice");
    days(&mut world, 28 * 5);
    assert_eq!(world.campaign().unwrap().workshops(0).len(), 1);
}

#[test]
fn ovens_burn_the_towns_woods() {
    let (mut world, _) = open();
    let served = u64::from(shop(&world, WorkshopKind::Bakery).unwrap().served);
    assert_eq!(world.campaign().unwrap().shop_wood(0), served / 4);
    // On bare hills it bakes for half as many.
    change(&mut world).forest_state[0] = StockState::Spent;
    month(&mut world);
    let half = u64::from(shop(&world, WorkshopKind::Bakery).unwrap().served);
    assert!(half <= served / 2 + 5 && half > 0, "{served} {half}");
}

#[test]
fn a_century_keeps_its_coin_and_one_hand_in_twenty() {
    std::thread::scope(|scope| {
        for seed in 1..=4 {
            scope.spawn(move || {
                let mut world = super::super::homes::tests::game(seed);
                let total = world.campaign().unwrap().total_coins();
                let mut opened = 0;
                for _ in 0..1_200 {
                    live(&mut world, DAYS_PER_MONTH);
                    let campaign = world.campaign().unwrap();
                    assert_eq!(campaign.total_coins(), total);
                    for town in 0..world.town_count() {
                        let shops = campaign.workshops(town);
                        opened += shops.len();
                        let staff: usize = shops.iter().map(|shop| shop.workers.len()).sum();
                        let grown = campaign.hand_count(&world, town) as usize + staff;
                        assert!(staff <= (grown / 20).max(1) + 1, "{staff} of {grown}");
                    }
                }
                assert!(opened > 0, "seed {seed}: no workshop in a century");
            });
        }
    });
}
