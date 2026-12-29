use super::*;
use crate::demo_world::World;

const ON: CampaignOptions = CampaignOptions {
    holdings: true,
    ..CampaignOptions::GAME
};

fn start(seed: u32) -> World {
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, ON);
    for _ in 0..28 {
        world.advance_day();
    }
    world
}

fn with<T>(world: &mut World, act: impl FnOnce(&mut Campaign, &World) -> T) -> T {
    let mut campaign = world.campaign.take().unwrap();
    let result = act(&mut campaign, world);
    world.campaign = Some(campaign);
    result
}

fn look_at_property(campaign: &mut Campaign, world: &World, home: usize) {
    let register = campaign.register();
    campaign.look_at_property(world, home, &register);
}

fn buy_something(campaign: &mut Campaign, world: &World, home: usize) {
    let register = campaign.register();
    campaign.buy_something(world, home, &register);
}

/// Two homes of the first town: one that owns a field nobody of theirs works, and another.
fn pair(campaign: &mut Campaign, world: &World) -> (usize, usize, usize) {
    let homes: Vec<usize> = (campaign.active_homes.iter().copied())
        .filter(|&home| campaign.homes[home].town == 0)
        .filter(|&home| campaign.grown_head(world, home).is_some())
        .take(2)
        .collect();
    let head = campaign.heads(world, homes[0])[0];
    let mut empty = campaign.holdings.all.iter().enumerate().filter(|(_, h)| {
        h.kind == HoldingKind::Field && h.town == 0 && h.parts[0].owner == Owner::Common
    });
    let field = empty
        .find(|&(id, _)| campaign.workers_of(id).is_empty())
        .unwrap()
        .0;
    campaign.holdings.all[field].parts = shared(&[head]);
    (homes[0], homes[1], field)
}

#[test]
fn a_hungry_family_sells_and_eats() {
    let mut world = start(1);
    with(&mut world, |campaign, world| {
        let (poor, rich, field) = pair(campaign, world);
        campaign.holdings.income[poor] = [0; 2];
        campaign.homes[poor].coins = 0;
        look_at_property(campaign, world, poor);
        // What they do not use goes first, and one thing at a time.
        let offered: Vec<usize> = campaign.holdings.offers.keys().copied().collect();
        assert_eq!(offered.len(), 1);
        assert_ne!(campaign.roof(poor), Roof::Own(offered[0]));
        // A month on sale: nobody wanted it for themselves.
        campaign.day += 28;
        campaign.holdings.offers = Offers::from([(field, campaign.day - 28)]);
        let ask = campaign.price(field) * 850 / 1_000;
        assert!(campaign.on_sale(0).contains(&(field, ask)));
        campaign.homes[rich].coins = 1_000_000;
        // The only thing on sale, so it is what they buy.
        for holding in &mut campaign.holdings.all {
            if matches!(holding.parts[0].owner, Owner::Town(_)) {
                holding.gone = true;
            }
        }
        let coins = campaign.total_coins();
        look_at_property(campaign, world, rich);
        assert!(campaign.own_permille(rich, &campaign.holdings.all[field]) > 0);
        assert!(campaign.homes[poor].coins >= ask * 9 / 10);
        assert_eq!(campaign.total_coins(), coins);
        assert!(campaign.holdings.offers.is_empty());
    });
}

#[test]
fn an_offer_nobody_takes_comes_down_to_a_floor_and_is_withdrawn() {
    let mut world = start(1);
    with(&mut world, |campaign, world| {
        let (poor, _, field) = pair(campaign, world);
        let day = campaign.day;
        campaign.holdings.offers.insert(field, day);
        let price = campaign.price(field);
        for (months, permille) in [(0, 1_000), (1, 850), (3, 550), (4, 400), (30, 400)] {
            campaign.day = day + months * 28;
            assert!(campaign
                .on_sale(0)
                .contains(&(field, price * permille / 1_000)));
        }
        campaign.day = day;
        campaign.homes[poor].coins = campaign.bread_cost(poor) * 60;
        look_at_property(campaign, world, poor);
        assert!(
            !campaign.holdings.offers.contains_key(&field),
            "no longer in need"
        );
    });
}

#[test]
fn a_household_that_gives_orders_is_left_to_them_for_a_year() {
    let mut world = start(1);
    with(&mut world, |campaign, world| {
        let (poor, _, _) = pair(campaign, world);
        campaign.homes[poor].coins = 0;
        campaign.holdings.income[poor] = [0; 2];
        campaign.holdings.minded.insert(poor, campaign.day);
        for month in 1..12 {
            campaign.day = 28 * (1 + month);
            campaign.homes[poor].coins = 0;
            campaign.monthly_choices(world);
            let mut offers = campaign.holdings.offers.keys();
            let theirs = |&id: &usize| campaign.own_permille(poor, &campaign.holdings.all[id]) > 0;
            assert!(!offers.any(theirs), "month {month}");
        }
        for month in 13..17 {
            campaign.day = 28 * (1 + month);
            campaign.homes[poor].coins = 0;
            campaign.holdings.income[poor] = [0; 2];
            campaign.monthly_choices(world);
        }
        assert!(!campaign.holdings.minded.contains_key(&poor));
    });
}

#[test]
fn greedy_owners_ask_more_and_fair_ones_do_not() {
    let mut world = start(1);
    with(&mut world, |campaign, world| {
        let (home, _, field) = pair(campaign, world);
        let head = campaign.heads(world, home)[0];
        // Good ground, so that a tenant still does better than a labourer.
        let mut tiles: Vec<usize> = (0..campaign.terrain.tiles.len()).collect();
        tiles.sort_by_key(|&tile| campaign.terrain.tiles[tile].yields().food);
        campaign.holdings.all[field].tile = *tiles.last().unwrap();
        campaign.holdings.all[field].condition = 1_000;
        let worker = campaign.homes[home].members[0];
        campaign.holdings.toil[worker] = fields::Toil::On { field, since: 0 };
        let rent = |campaign: &mut Campaign, wealth, fairness| {
            campaign.holdings.all[field].rent_permille = 250;
            campaign.lives[head].values[0] = wealth;
            campaign.lives[head].values[6] = fairness;
            campaign.yearly_rents();
            campaign.holdings.all[field].rent_permille
        };
        assert_eq!(rent(campaign, 80, 30), 270);
        assert_eq!(rent(campaign, 80, 80), 250);
        assert_eq!(rent(campaign, 40, 30), 250);
        // Not past what still beats day labour, however greedy.
        campaign.lives[head].values[0] = 90;
        campaign.lives[head].values[6] = 10;
        for _ in 0..40 {
            campaign.yearly_rents();
        }
        let labour = rules().fields.labourer_weight;
        assert!(campaign.left_to_a_stranger(field) > labour);
        campaign.holdings.toil[worker] = fields::Toil::Labourer;
        campaign.yearly_rents();
        assert_eq!(
            campaign.holdings.all[field].rent_permille, 250,
            "back to the custom"
        );
    });
}

#[test]
fn a_family_that_rents_buys_a_home_long_before_it_is_rich() {
    let mut world = start(1);
    with(&mut world, |campaign, world| {
        let (home, other, _) = pair(campaign, world);
        let head = campaign.heads(world, home)[0];
        let landlord = campaign.heads(world, other)[0];
        for holding in &mut campaign.holdings.all {
            if holding
                .parts
                .iter()
                .any(|part| part.owner == Owner::Person(head))
            {
                holding.parts = shared(&[landlord]);
            }
        }
        campaign.holdings.offers.clear();
        let house = campaign.roof(home).house().unwrap();
        campaign.holdings.set_roof(home, Roof::Rented(house));
        campaign.homes[home].coins =
            campaign.price(house) + campaign.bread_cost(home) * (rules().choices.use_days + 5);
        campaign.holdings.offers.insert(house, campaign.day);
        look_at_property(campaign, world, home);
        assert!(campaign.own_permille(home, &campaign.holdings.all[house]) > 0);
    });
}

#[test]
fn whoever_would_let_it_waits_for_whoever_would_use_it() {
    let mut world = start(1);
    with(&mut world, |campaign, world| {
        let (seller, rich, field) = pair(campaign, world);
        for holding in &mut campaign.holdings.all {
            if matches!(holding.parts[0].owner, Owner::Town(_)) {
                holding.gone = true;
            }
        }
        for &id in &campaign.homes[rich].members.clone() {
            campaign.holdings.toil[id] = fields::Toil::Elsewhere;
        }
        campaign.homes[rich].coins = 1_000_000;
        campaign.holdings.offers = Offers::from([(field, campaign.day)]);
        buy_something(campaign, world, rich);
        assert!(campaign.own_permille(seller, &campaign.holdings.all[field]) > 0);
        campaign.holdings.offers = Offers::from([(field, campaign.day - 28)]);
        buy_something(campaign, world, rich);
        assert!(campaign.own_permille(rich, &campaign.holdings.all[field]) > 0);
        // Each thing they let already makes the next one harder to want.
        let few = campaign.kept_back(world, rich, &campaign.register());
        let head = campaign.heads(world, rich)[0];
        let more = campaign
            .holdings
            .all
            .iter_mut()
            .filter(|h| h.town == 0)
            .take(10);
        more.for_each(|holding| holding.parts = shared(&[head]));
        assert!(campaign.kept_back(world, rich, &campaign.register()) > few);
    });
}

/// A house of the first town on sale for a month by its owner, the only thing on sale there, and a
/// household with neither house nor land that lodges elsewhere.
fn house_on_sale(campaign: &mut Campaign, world: &World) -> (usize, usize) {
    let (seller, buyer, _) = pair(campaign, world);
    let head = campaign.heads(world, seller)[0];
    for id in 0..campaign.holdings.all.len() {
        let theirs = campaign.own_permille(buyer, &campaign.holdings.all[id]) > 0;
        if theirs || matches!(campaign.holdings.all[id].parts[0].owner, Owner::Town(_)) {
            campaign.holdings.all[id].gone = true;
        }
    }
    let house = campaign.roof(seller).house().unwrap();
    campaign.holdings.all[house].parts = shared(&[head]);
    campaign.holdings.set_roof(buyer, Roof::Lodging(seller));
    campaign.holdings.offers = Offers::from([(house, campaign.day - 28)]);
    (house, buyer)
}

#[test]
fn nobody_buys_an_empty_house_to_let_it() {
    let mut world = start(1);
    with(&mut world, |campaign, world| {
        let (house, buyer) = house_on_sale(campaign, world);
        let mine = campaign.heads(world, buyer)[0];
        // They have a house of their own already.
        let another = (0..campaign.holdings.all.len())
            .find(|&id| id != house && campaign.holdings.all[id].kind == HoldingKind::House)
            .unwrap();
        campaign.holdings.all[another].parts = shared(&[mine]);
        campaign.holdings.all[another].gone = false;
        campaign.holdings.set_roof(buyer, Roof::Own(another));
        campaign.homes[buyer].coins = 1_000_000;
        let inside = campaign.households_in(house);
        for &home in &inside {
            campaign.holdings.set_roof(home, Roof::Rough);
        }
        buy_something(campaign, world, buyer);
        assert_eq!(
            campaign.own_permille(buyer, &campaign.holdings.all[house]),
            0
        );
        campaign.holdings.set_roof(inside[0], Roof::Rented(house));
        buy_something(campaign, world, buyer);
        assert!(campaign.own_permille(buyer, &campaign.holdings.all[house]) > 0);
    });
}

#[test]
fn a_family_without_a_house_does_not_take_one_that_others_live_in_for_its_own() {
    let mut world = start(1);
    with(&mut world, |campaign, world| {
        let (house, buyer) = house_on_sale(campaign, world);
        let bread = campaign.bread_cost(buyer);
        campaign.holdings.income[buyer] = [bread * 60; 2];
        let days = rules().choices.use_days + 5;
        campaign.homes[buyer].coins = campaign.price(house) + bread * days;
        buy_something(campaign, world, buyer);
        assert_eq!(
            campaign.own_permille(buyer, &campaign.holdings.all[house]),
            0
        );
        for home in campaign.households_in(house) {
            campaign.holdings.set_roof(home, Roof::Rough);
        }
        // Having looked for one makes houses a little dearer.
        campaign.homes[buyer].coins = campaign.price(house) + bread * days;
        buy_something(campaign, world, buyer);
        assert!(campaign.own_permille(buyer, &campaign.holdings.all[house]) > 0);
    });
}

#[test]
fn whoever_does_not_earn_their_bread_keeps_the_coin() {
    let mut world = start(1);
    with(&mut world, |campaign, world| {
        let (house, buyer) = house_on_sale(campaign, world);
        for home in campaign.households_in(house) {
            campaign.holdings.set_roof(home, Roof::Rough);
        }
        let bread = campaign.bread_cost(buyer);
        let days = rules().choices.use_days + 5;
        campaign.homes[buyer].coins = campaign.price(house) + bread * days;
        campaign.holdings.income[buyer] = [bread * 20; 2];
        buy_something(campaign, world, buyer);
        assert_eq!(
            campaign.own_permille(buyer, &campaign.holdings.all[house]),
            0
        );
        campaign.holdings.income[buyer] = [bread * 30; 2];
        buy_something(campaign, world, buyer);
        assert!(campaign.own_permille(buyer, &campaign.holdings.all[house]) > 0);
    });
}
