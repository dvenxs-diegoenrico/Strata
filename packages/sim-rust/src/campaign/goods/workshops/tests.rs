//! The town's mill and oven: what opens them, who works there, who pays and what closes them.
use super::super::homes::tests::{change, live};
use super::super::neighbours::tests::bakery_street;
use super::*;

/// The town of the good hand, grown to workshops: knowledge, a builder, grain, coin and customers.
pub(in super::super) fn ready() -> (World, usize) {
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

pub(in super::super) fn grain(world: &mut World, days: u32) {
    let day = world.towns[0].population * intervention::GRAIN_PER_DAY;
    change(world).markets[0].grain = day * days;
}

pub(in super::super) fn month(world: &mut World) {
    let mut campaign = world.campaign.take().unwrap();
    campaign.monthly_shops(world);
    campaign.monthly_orders(world);
    world.campaign = Some(campaign);
}

/// Days of building and pay, with nothing else of the island moving.
pub(in super::super) fn days(world: &mut World, count: u32) {
    let mut campaign = world.campaign.take().unwrap();
    for _ in 0..count {
        campaign.day += 1;
        campaign.daily_making(world);
        campaign.pay_shops(world);
    }
    world.campaign = Some(campaign);
}

/// A town whose bakery is open and has had its first customers.
pub(in super::super) fn open() -> (World, usize) {
    let (mut world, baker) = ready();
    month(&mut world);
    month(&mut world);
    days(&mut world, 28 * 5);
    grain(&mut world, 200);
    month(&mut world);
    assert!(shop(&world, WorkshopKind::Bakery).is_some());
    (world, baker)
}

pub(in super::super) fn shop(world: &World, kind: WorkshopKind) -> Option<&Workshop> {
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
    let bakery = shop(&world, WorkshopKind::Bakery).unwrap();
    // A hard boss pays a tenth less.
    assert!(wage * 1_000 >= 10 * campaign.shop_pays_permille(bakery));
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
fn a_small_oven_is_lit_some_days_and_its_baker_farms_the_rest() {
    let (mut world, baker) = open();
    let campaign = change(&mut world);
    campaign.goods.neighbours.asked[0] = 60;
    let index = campaign.working(0, WorkshopKind::Bakery).unwrap();
    campaign.goods.shops.open[0][index].served = 0;
    let mut campaign = world.campaign.take().unwrap();
    campaign.staff_shops(&world, 0);
    campaign.price_shops(0);
    // 60 people by hand are three tenths of a baker: three days a week.
    let bakery = &campaign.workshops(0)[0];
    assert_eq!((bakery.workers.as_slice(), bakery.days), (&[baker][..], 3));
    let start = campaign.day;
    let there = (0..7).filter(|day| {
        campaign.day = start + day;
        campaign.at_shop_today(baker)
    });
    assert_eq!(there.count(), 3);
    campaign.day = start;
    assert!(
        campaign.area_of(&world, baker).is_some(),
        "still a hand of the fields"
    );
    // What 60 people pay covers its wages.
    let month = 10 * 3 * 4;
    assert!(campaign.making_price(0, Order::Bread) * 60 >= month);
}

#[test]
fn the_price_is_shared_by_those_who_came() {
    let (mut world, _) = open();
    let campaign = change(&mut world);
    // As many ask as last month, but half of them went to a cousin's oven.
    let index = campaign.working(0, WorkshopKind::Bakery).unwrap();
    let room = campaign.oven_room(0) as u32;
    campaign.goods.shops.open[0][index].served = room;
    campaign.price_shops(0);
    let all = campaign.making_price(0, Order::Bread);
    campaign.goods.shops.open[0][index].served = room / 2;
    campaign.price_shops(0);
    let half = campaign.making_price(0, Order::Bread);
    assert!(half > all, "{half} {all}");
    assert!(half <= campaign.hand_price(0));
}

#[test]
fn an_oven_with_coin_in_its_till_rides_out_lean_months() {
    let (mut world, _) = open();
    let mut campaign = world.campaign.take().unwrap();
    let index = campaign.working(0, WorkshopKind::Bakery).unwrap();
    for month in 0..12 {
        // A little short every month: it lives off what it had, and nobody helps.
        let treasury = campaign.treasury[0];
        let shop = &mut campaign.goods.shops.open[0][index];
        (shop.till, shop.income, shop.wages, shop.served) = (900, 950, 1_000, 60);
        shop.fresh = false;
        campaign.settle_shops(&mut world, 0);
        assert_eq!(campaign.workshops(0)[index].bad_months, 0, "month {month}");
        assert_eq!(campaign.treasury[0], treasury);
    }
    for left in [2, 1] {
        let shop = &mut campaign.goods.shops.open[0][index];
        (shop.till, shop.income, shop.wages) = (0, 500, 1_000);
        campaign.settle_shops(&mut world, 0);
        assert_eq!(campaign.workshops(0)[index].bad_months, 3 - left);
    }
    let shop = &mut campaign.goods.shops.open[0][index];
    (shop.till, shop.income, shop.wages) = (0, 500, 1_000);
    campaign.settle_shops(&mut world, 0);
    assert!(campaign.working(0, WorkshopKind::Bakery).is_none());
}

#[test]
fn a_baker_works_for_those_who_come_not_for_those_who_ask() {
    let (mut world, _) = open();
    let mut campaign = world.campaign.take().unwrap();
    let index = campaign.working(0, WorkshopKind::Bakery).unwrap();
    campaign.goods.neighbours.asked[0] = 150;
    campaign.goods.shops.open[0][index].served = 110;
    campaign.staff_shops(&world, 0);
    // 110 and a tenth more, by hand: 4.2 days a week, not the 5.3 of 150.
    assert_eq!(campaign.workshops(0)[index].days, 5);
    campaign.goods.shops.open[0][index].served = 150;
    campaign.staff_shops(&world, 0);
    assert_eq!(campaign.workshops(0)[index].days, 6);
}

#[test]
fn a_water_mill_needs_fewer_millers() {
    let mill = |people, water| rules().workshops.miller_days(people, water);
    // Days of work a week: 500 people take one miller all week, or a third with water.
    assert_eq!((mill(500, false), mill(500, true)), (7, 3));
    assert_eq!(mill(0, true), 1);
    let oven = |people, mill| rules().workshops.baker_days(people, mill);
    assert_eq!((oven(300, true), oven(300, false)), (7, 11));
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

#[test]
fn a_baker_who_moves_town_is_in_its_fields_the_same_day() {
    let (world, _) = open();
    let baker = shop(&world, WorkshopKind::Bakery).unwrap().workers[0];
    // As a household that migrates or is moved in a drought, and as one that founds a town.
    for founds in [false, true] {
        let mut world = world.clone();
        let mut campaign = world.campaign.take().unwrap();
        let home = campaign.lives[baker].household;
        campaign.rehome(&mut world, home, 1);
        if !founds {
            campaign.homes[home].town = 1;
            campaign.goods.shops = open().0.campaign.unwrap().goods.shops;
            campaign.home_moved(home, 0);
        }
        world.campaign = Some(campaign);
        let campaign = world.campaign().unwrap();
        assert_eq!(campaign.workplace(baker), None);
        let workers = &shop(&world, WorkshopKind::Bakery).unwrap().workers;
        assert!(!workers.contains(&baker));
        for day in 0..DAYS_PER_WEEK {
            let mut campaign = campaign.clone();
            campaign.day += day;
            let elsewhere = campaign.elsewhere_today();
            assert!(!elsewhere.get(baker).copied().unwrap_or(false), "day {day}");
        }
    }
}

#[test]
fn an_oven_whose_bakers_all_die_closes_and_homes_bake_again() {
    let (mut world, _) = open();
    let bakers = shop(&world, WorkshopKind::Bakery).unwrap().workers.clone();
    let mut campaign = world.campaign.take().unwrap();
    for &id in &bakers {
        campaign.die(&mut world, id, DeathCause::Illness, None);
    }
    // Nobody left in the town bakes well enough for others.
    campaign.goods.homes.baking.fill(499);
    let coins = campaign.total_coins();
    world.campaign = Some(campaign);
    month(&mut world);
    let campaign = world.campaign().unwrap();
    assert!(shop(&world, WorkshopKind::Bakery).is_none());
    assert_eq!(campaign.total_coins(), coins, "the till is swept");
    let closed = campaign.events().last().unwrap();
    let cause = campaign.events().nth(closed.cause.unwrap()).unwrap();
    assert_eq!(cause.kind, EventKind::Death);
    assert!(bakers.contains(&cause.actors[0]));
}

#[test]
fn whoever_bakes_best_takes_over_an_oven_left_to_helpers() {
    let (mut world, _) = open();
    let bakers = shop(&world, WorkshopKind::Bakery).unwrap().workers.clone();
    let next = {
        let campaign = world.campaign().unwrap();
        let mut here = world.living.iter().copied();
        here.find(|&id| !bakers.contains(&id) && campaign.hireable(&world, 0, id))
            .unwrap()
    };
    let campaign = change(&mut world);
    campaign.goods.homes.baking.fill(0);
    campaign.goods.homes.baking[next] = 500;
    month(&mut world);
    let shop = shop(&world, WorkshopKind::Bakery).unwrap();
    assert_eq!(shop.workers[0], next);
}

#[test]
fn a_building_site_tells_how_far_it_has_got() {
    let (mut world, _) = ready();
    let site = |world: &World| {
        let campaign = world.campaign().unwrap();
        campaign.raising_shop(0, WorkshopKind::Bakery)
    };
    assert_eq!(site(&world), None);
    month(&mut world);
    month(&mut world);
    let first = site(&world).unwrap();
    assert!(first.left <= first.of && first.left > 0);
    // Whoever knows how and those who help are living people of that town, each once.
    let mut crew = first.helpers.clone();
    crew.push(first.builder);
    assert!(crew.iter().all(|&id| world.living.contains(&id)));
    assert!(crew.iter().all(|&id| world.people[id].town == 0));
    crew.sort_unstable();
    crew.dedup();
    assert_eq!(crew.len(), first.helpers.len() + 1);
    days(&mut world, 3);
    assert!(site(&world).unwrap().left < first.left);
    assert_eq!(campaign_shops(&world), 0);
    days(&mut world, 28 * 5);
    assert_eq!((site(&world), campaign_shops(&world)), (None, 1));
}

fn campaign_shops(world: &World) -> usize {
    world.campaign().unwrap().workshops(0).len()
}

#[test]
fn how_a_home_gets_its_bread_is_told_one_way() {
    let (mut world, _) = ready();
    // Before the town's oven opens, with somebody baking for the street, and once it is open.
    for _ in 0..2 {
        let campaign = world.campaign().unwrap();
        let mut told = std::collections::BTreeMap::new();
        for home in 0..campaign.homes.len() {
            let lived = &campaign.homes[home].members;
            if lived.iter().any(|&id| world.people[id].town == 0) {
                *told.entry(campaign.bread_way(home)).or_insert(0) += 1;
            }
            for guest in campaign.oven_guests(home) {
                assert_eq!(campaign.bakes_in(guest), Some(home));
                assert_ne!(guest, home);
            }
        }
        let ways = campaign.bread_ways(0);
        let count = |way| told.get(&way).copied().unwrap_or(0);
        assert_eq!(count(BreadWay::Boiled), ways.boiled);
        assert_eq!(count(BreadWay::OwnOven), ways.own_oven);
        assert_eq!(count(BreadWay::LentOven), ways.lent_oven);
        assert_eq!(count(BreadWay::Neighbour), ways.neighbour);
        assert_eq!(count(BreadWay::TownOven), ways.town_oven);
        world = open().0;
    }
}
