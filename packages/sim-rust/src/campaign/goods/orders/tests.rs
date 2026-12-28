//! What whoever rules can order of the workshops, and what it costs them.
use super::super::homes::tests::change;
use super::super::workshops::tests::{self as shops, days, grain, month, shop};
use super::*;

const TOWN: usize = 0;

/// Somebody to give the orders.
fn ruled(mut world: World) -> World {
    let ruler = world.living[0];
    let campaign = change(&mut world);
    campaign.seats[TOWN] = Some(Seat {
        ruler,
        legitimacy: 500,
        since_day: campaign.day,
        levy_permille: 1_000,
        laws: Default::default(),
    });
    world
}

fn ready() -> World {
    ruled(shops::ready().0)
}

fn open() -> World {
    ruled(shops::open().0)
}

/// The month's unrest, and nothing else.
fn feel(world: &mut World) -> u32 {
    let mut campaign = world.campaign.take().unwrap();
    let before = campaign.unrest_parts(TOWN).beer;
    campaign.monthly_unrest(world);
    let felt = campaign.unrest_parts(TOWN).beer - before;
    world.campaign = Some(campaign);
    felt as u32
}

fn legitimacy(world: &World) -> u32 {
    world.campaign().unwrap().seat(TOWN).unwrap().legitimacy
}

fn orders(world: &World) -> usize {
    world.campaign().unwrap().inputs.len()
}

/// A town with its oven open and a brewery at work.
fn with_brewery() -> World {
    let mut world = open();
    let campaign = change(&mut world);
    campaign.goods.places[TOWN].step = GoodsStep::Workshops;
    grain(&mut world, 200);
    world
        .order_workshop(TOWN, WorkshopKind::Brewery, true)
        .unwrap();
    days(&mut world, 28 * 5);
    grain(&mut world, 200);
    assert!(shop(&world, WorkshopKind::Brewery).is_some());
    world
}

#[test]
fn an_order_skips_demand_and_plenty() {
    let mut world = ready();
    grain(&mut world, 90);
    change(&mut world).goods.neighbours.asked[TOWN] = 0;
    month(&mut world);
    assert!(!world
        .campaign()
        .unwrap()
        .has_shop(TOWN, WorkshopKind::Bakery));
    let campaign = world.campaign().unwrap();
    let cost = campaign
        .can_open(&world, TOWN, WorkshopKind::Bakery)
        .unwrap();
    let (coins, treasury) = (campaign.total_coins(), campaign.treasury[TOWN]);
    world
        .order_workshop(TOWN, WorkshopKind::Bakery, true)
        .unwrap();
    let campaign = world.campaign().unwrap();
    assert_eq!(campaign.total_coins(), coins);
    assert_eq!(campaign.treasury[TOWN], treasury - cost);
    let order = campaign.events().last().unwrap();
    assert_eq!(order.kind, EventKind::Goods);
    let order = order.id;
    days(&mut world, 28 * 5);
    assert!(shop(&world, WorkshopKind::Bakery).is_some());
    let opened = world.campaign().unwrap().events().last().unwrap();
    assert_eq!(opened.cause, Some(order), "it opens because it was ordered");
}

#[test]
fn an_order_cannot_skip_what_the_town_does_not_know() {
    let ready = ready();
    for (what, why) in [
        ("step", Missing::Knowledge),
        ("coin", Missing::Coin),
        ("builder", Missing::Builder),
        ("oven", Missing::Oven),
    ] {
        let mut world = ready.clone();
        let campaign = change(&mut world);
        let mut kind = WorkshopKind::Bakery;
        match what {
            "step" => campaign.goods.places[TOWN].step = GoodsStep::GoodHand,
            "coin" => {
                campaign.treasury[TOWN] = 0;
                campaign.homes.iter_mut().for_each(|home| home.coins = 0);
            }
            "builder" => campaign.goods.homes.building.fill(0),
            _ => kind = WorkshopKind::Mill,
        }
        let coins = campaign.total_coins();
        assert_eq!(
            world.order_workshop(TOWN, kind, true),
            Err(refusal(why)),
            "{what}"
        );
        assert_eq!(world.campaign().unwrap().total_coins(), coins);
        assert_eq!(orders(&world), 0, "{what}");
    }
}

#[test]
fn opening_twice_pays_once() {
    let mut world = ready();
    let order = |world: &mut World| world.order_workshop(TOWN, WorkshopKind::Bakery, true);
    order(&mut world).unwrap();
    let treasury = world.campaign().unwrap().treasury[TOWN];
    assert!(order(&mut world).is_err());
    month(&mut world);
    let campaign = world.campaign().unwrap();
    assert_eq!(campaign.treasury[TOWN], treasury);
    assert_eq!(campaign.goods.shops.sites.len(), 1);
    assert_eq!(orders(&world), 1);
    days(&mut world, 28 * 5);
    assert!(order(&mut world).is_err());
}

#[test]
fn an_order_to_close_stands_for_a_year() {
    let mut world = open();
    let coins = world.campaign().unwrap().total_coins();
    world
        .order_workshop(TOWN, WorkshopKind::Bakery, false)
        .unwrap();
    assert!(shop(&world, WorkshopKind::Bakery).is_none());
    assert_eq!(world.campaign().unwrap().total_coins(), coins);
    for _ in 0..12 {
        month(&mut world);
        assert!(!world
            .campaign()
            .unwrap()
            .has_shop(TOWN, WorkshopKind::Bakery));
        days(&mut world, DAYS_PER_MONTH);
        grain(&mut world, 200);
    }
    month(&mut world);
    assert!(world
        .campaign()
        .unwrap()
        .has_shop(TOWN, WorkshopKind::Bakery));
}

#[test]
fn calling_off_a_building_gives_its_coin_back() {
    let mut world = ready();
    let before = world.campaign().unwrap().treasury[TOWN];
    let kind = WorkshopKind::Bakery;
    world.order_workshop(TOWN, kind, true).unwrap();
    world.order_workshop(TOWN, kind, false).unwrap();
    month(&mut world);
    let campaign = world.campaign().unwrap();
    assert_eq!(campaign.treasury[TOWN], before);
    assert!(!campaign.has_shop(TOWN, kind));
    // And nobody starts it again the month after: it waits a year, like one that closed.
    let refused = world.order_workshop(TOWN, kind, true);
    assert_eq!(refused, Err(refusal(Missing::Time)));
}

#[test]
fn a_ban_in_plenty_is_resented_and_in_dearth_is_not() {
    let world = with_brewery();
    for (days, unrest, lost) in [(60, 20, 10), (59, 0, 0)] {
        let mut world = world.clone();
        grain(&mut world, days);
        let before = legitimacy(&world);
        world.ban_brewing(TOWN, true).unwrap();
        assert_eq!(before - legitimacy(&world), lost, "{days} days");
        assert_eq!(feel(&mut world), unrest, "{days} days");
        assert_eq!(feel(&mut world), 0, "only the first month");
    }
}

#[test]
fn a_ban_stops_the_brewing_at_once_and_sends_the_brewers_home() {
    let mut world = with_brewery();
    let mut campaign = world.campaign.take().unwrap();
    campaign.day = campaign.day.next_multiple_of(DAYS_PER_WEEK);
    campaign.weekly_beer(&mut world);
    let brewer = campaign.workshops(TOWN).last().unwrap().workers[0];
    let coins = campaign.total_coins();
    world.campaign = Some(campaign);
    world.ban_brewing(TOWN, true).unwrap();
    let campaign = world.campaign().unwrap();
    assert!(campaign.brewing_banned(TOWN));
    let made = campaign.beer_totals();
    assert!(made.returned > 0 && made.grain == made.returned + 14 * made.brewed);
    assert_eq!(campaign.workplace(brewer), None);
    assert_eq!(campaign.total_coins(), coins);
    let mut campaign = world.campaign.take().unwrap();
    for _ in 0..3 {
        campaign.day += DAYS_PER_MONTH;
        campaign.weekly_beer(&mut world);
        campaign.monthly_shops(&mut world);
        campaign.monthly_orders(&world);
    }
    assert_eq!(campaign.beer_totals().grain, made.grain);
    world.campaign = Some(campaign);
    assert!(
        shop(&world, WorkshopKind::Brewery).is_some(),
        "it waits for the ban to end"
    );
    world.ban_brewing(TOWN, false).unwrap();
    month(&mut world);
    assert!(!shop(&world, WorkshopKind::Brewery)
        .unwrap()
        .workers
        .is_empty());
}

#[test]
fn resident_rulers_ban_in_famine_and_lift_in_plenty() {
    let mut world = with_brewery();
    let rule = |world: &mut World, days: u32| {
        grain(world, days);
        let mut campaign = world.campaign.take().unwrap();
        campaign.rule_brewing(world);
        world.campaign = Some(campaign);
        world.campaign().unwrap().brewing_banned(TOWN)
    };
    assert!(!rule(&mut world, 45));
    let before = legitimacy(&world);
    change(&mut world).player_until[TOWN] = 0;
    assert!(rule(&mut world, 44));
    assert_eq!(legitimacy(&world), before);
    assert!(rule(&mut world, 120));
    assert!(!rule(&mut world, 121));
    world.ban_brewing(TOWN, true).unwrap();
    assert!(
        rule(&mut world, 200),
        "an order of the player stands a year"
    );
}

#[test]
fn bad_orders_are_refused_and_not_recorded() {
    let mut world = ready();
    let kind = WorkshopKind::Bakery;
    assert!(world.order_workshop(99, kind, true).is_err());
    assert!(world.order_workshop(TOWN, kind, false).is_err(), "none");
    assert!(world.ban_brewing(99, true).is_err());
    assert!(world.ban_brewing(TOWN, false).is_err(), "no ban");
    change(&mut world).goods.places[TOWN].step = GoodsStep::Home;
    assert!(world.ban_brewing(TOWN, true).is_err(), "nobody brews yet");
    change(&mut world).goods.places[TOWN].step = GoodsStep::Workshops;
    change(&mut world).seats[TOWN] = None;
    assert!(world.order_workshop(TOWN, kind, true).is_err(), "no ruler");
    assert_eq!(orders(&world), 0);
    let mut plain = World::new_seeded_campaign(1, 1_100, Difficulty::Gentle, CampaignOptions::GAME);
    assert!(plain.order_workshop(TOWN, kind, true).is_err());
    assert!(plain.ban_brewing(TOWN, true).is_err());
}

#[test]
fn an_order_is_refused_where_there_is_no_grain_to_stay_open() {
    let mut world = ready();
    let kind = WorkshopKind::Bakery;
    grain(&mut world, 59);
    let treasury = world.campaign().unwrap().treasury[TOWN];
    assert_eq!(
        world.order_workshop(TOWN, kind, true),
        Err(refusal(Missing::Grain))
    );
    assert_eq!(world.campaign().unwrap().treasury[TOWN], treasury);
    grain(&mut world, 60);
    assert!(world.order_workshop(TOWN, kind, true).is_ok());
}

#[test]
fn a_ban_calls_off_a_brewery_being_built() {
    let mut world = open();
    let kind = WorkshopKind::Brewery;
    let campaign = world.campaign().unwrap();
    let (coins, treasury) = (campaign.total_coins(), campaign.treasury[TOWN]);
    world.order_workshop(TOWN, kind, true).unwrap();
    world.ban_brewing(TOWN, true).unwrap();
    let campaign = world.campaign().unwrap();
    assert!(!campaign.has_shop(TOWN, kind));
    assert_eq!(campaign.total_coins(), coins);
    assert_eq!(campaign.treasury[TOWN], treasury);
}
