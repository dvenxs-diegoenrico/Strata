//! The neighbour who bakes for others: who it is, who pays them and what for.
use super::super::homes::tests::{change, family, give_oven, live, rich, unskilled};
use super::*;

/// An island where only the home it returns has a good baker, and the town knows enough.
pub(in super::super) fn bakery_street() -> (World, usize, usize) {
    let mut world = unskilled(1);
    let home = family(&world, 0);
    give_oven(&mut world, home);
    let campaign = world.campaign().unwrap();
    let month = campaign.day / DAYS_PER_MONTH;
    let baker = campaign.homes[home]
        .members
        .iter()
        .copied()
        .find(|&id| (25..60).contains(&world.people[id].age(month)))
        .unwrap();
    let campaign = change(&mut world);
    campaign.goods.homes.baking[baker] = 700;
    campaign.goods.places[0].step = GoodsStep::GoodHand;
    (world, home, baker)
}

fn month(world: &mut World) {
    let mut campaign = world.campaign.take().unwrap();
    campaign.monthly_orders(world);
    world.campaign = Some(campaign);
}

fn order(world: &World, home: usize) -> Order {
    world.campaign().unwrap().order(home)
}

fn hate(world: &mut World, home: usize, person: usize) {
    let member = change(world).homes[home].members[0];
    let opinions = &mut change(world).lives[member].opinions;
    opinions.retain(|&(id, _)| id != person);
    opinions.push((person, -20));
}

#[test]
fn the_best_craftsperson_bakes_for_the_neighbours() {
    let (mut world, home, baker) = bakery_street();
    let other = family(&world, 1);
    give_oven(&mut world, other);
    let worse = world.campaign().unwrap().own_worker(&world, other).unwrap();
    world.people[worse].born = world.people[baker].born;
    change(&mut world).goods.homes.baking[worse] = 600;
    world.towns[0].population = 199;
    month(&mut world);
    assert_eq!(world.campaign().unwrap().good_hands(0), [baker]);
    world.towns[0].population = 200;
    month(&mut world);
    let mut both = [baker, worse];
    both.sort_unstable();
    assert_eq!(world.campaign().unwrap().good_hands(0), both);
    // Whoever has no oven, or does not know enough, is nobody's baker.
    let mut none = world.clone();
    change(&mut none).goods.neighbours = Neighbours::default();
    change(&mut none).goods.homes.owned.remove(&home);
    change(&mut none).goods.homes.baking[worse] = 499;
    month(&mut none);
    assert!(none.campaign().unwrap().good_hands(0).is_empty());
    let news = world.campaign().unwrap().events();
    assert_eq!(news.filter(|e| e.kind == EventKind::Goods).count(), 2);
}

#[test]
fn a_town_at_home_has_no_good_hand() {
    let (mut world, ..) = bakery_street();
    change(&mut world).goods.places[0].step = GoodsStep::Home;
    month(&mut world);
    assert!(world.campaign().unwrap().good_hands(0).is_empty());
}

#[test]
fn baking_is_paid_from_home_to_home() {
    let (mut world, home, _) = bakery_street();
    let client = family(&world, 1);
    rich(&mut world, client);
    let campaign = world.campaign().unwrap();
    let people = campaign.homes[client].members.len() as u64;
    assert_eq!(campaign.making_price(0, Order::Bread), 4, "a third of 10");
    let paid = 4 * people;
    let (total, purse, till) = (
        campaign.total_coins(),
        campaign.homes[client].coins,
        campaign.homes[home].coins,
    );
    month(&mut world);
    let campaign = world.campaign().unwrap();
    assert_eq!(campaign.order(client), Order::Bread);
    assert_eq!(campaign.homes[client].coins, purse - paid);
    assert_eq!(campaign.homes[home].coins, till + paid);
    assert_eq!(campaign.total_coins(), total);
    assert_eq!(campaign.home_table(client), (6, 2));
    let totals = campaign.goods_totals();
    assert_eq!((totals.people[0][1], totals.coins[0][1]), (people, paid));
}

#[test]
fn a_baker_has_room_for_fifteen() {
    let (mut world, ..) = bakery_street();
    let campaign = change(&mut world);
    for home in &mut campaign.homes {
        home.coins = 1_000_000;
    }
    month(&mut world);
    let campaign = world.campaign().unwrap();
    let served: usize = (0..campaign.homes.len())
        .filter(|&home| campaign.order(home) == Order::Bread)
        .map(|home| campaign.homes[home].members.len())
        .sum();
    assert!((12..=15).contains(&served), "{served}");
    assert!(
        campaign.goods.neighbours.asked[0] > 100,
        "the rest had to wait"
    );
}

#[test]
fn the_poor_do_not_order_and_eat_the_same() {
    let (mut world, ..) = bakery_street();
    let poor = family(&world, 1);
    let mut twin = world.clone();
    change(&mut twin).goods.places[0].step = GoodsStep::Home;
    let eaten = |world: &mut World| {
        month(world);
        live(world, 21);
        let campaign = world.campaign().unwrap();
        let members = campaign.homes[poor].members.iter();
        let fed = members.map(|&id| (campaign.rations[id], campaign.lives[id].hunger));
        fed.collect::<Vec<_>>()
    };
    assert_eq!(eaten(&mut world), eaten(&mut twin));
    assert_eq!(order(&world, poor), Order::None);
}

/// A levy that waits for an answer is no longer that home's coin, as a resident has paid it.
#[test]
fn a_levy_that_waits_does_not_pay_for_bread() {
    let (mut world, ..) = bakery_street();
    let client = family(&world, 1);
    let campaign = change(&mut world);
    (campaign.choices_on, campaign.surprises_on) = (true, true);
    let head = campaign.homes[client].members[0];
    world.follow(head).unwrap();
    let due = (0..60).find_map(|_| {
        change(&mut world).homes[client].coins = 100_000;
        let mut campaign = world.campaign.take().unwrap();
        campaign.day += DAYS_PER_MONTH;
        campaign.monthly_state(&mut world);
        let due = campaign.homes[client].coins - campaign.purse(client);
        world.campaign = Some(campaign);
        (due > 0).then_some(due)
    });
    let due = due.expect("a chance to hide it");
    let campaign = world.campaign().unwrap();
    let people = campaign.homes[client].members.len() as u64;
    let bread = u64::from(campaign.markets[0].price) * people;
    let least = campaign.hand_price(0) * people + bread * rules().good_hand.keep_bread_days;
    for (coins, ordered) in [(least + due - 1, Order::None), (least + due, Order::Bread)] {
        let mut world = world.clone();
        for home in &mut change(&mut world).homes {
            home.coins = 0;
        }
        change(&mut world).homes[client].coins = coins;
        month(&mut world);
        assert_eq!(order(&world, client), ordered);
    }
}

/// Homes that leave at the end of the day do so after the month's orders.
#[test]
fn an_order_ends_when_the_home_emigrates() {
    let (mut world, ..) = bakery_street();
    let client = family(&world, 1);
    rich(&mut world, client);
    give_oven(&mut world, client);
    month(&mut world);
    assert_eq!(order(&world, client), Order::Bread);
    let mut campaign = world.campaign.take().unwrap();
    campaign.migrate(&mut world, client, 1, 1);
    assert_eq!(campaign.order(client), Order::None);
    assert_eq!(campaign.home_table(client), (0, 0));
    assert!(campaign.owned(client).is_empty());
}

#[test]
fn an_order_ends_with_the_home() {
    let (mut world, ..) = bakery_street();
    let client = family(&world, 1);
    rich(&mut world, client);
    month(&mut world);
    let mut moved = world.clone();
    change(&mut moved).homes[client].town = 1;
    change(&mut moved).home_moved(client, 0);
    assert_eq!(order(&moved, client), Order::None);
    assert_eq!(moved.campaign().unwrap().home_table(client), (0, 0));
    change(&mut world).homes[client].members.clear();
    assert_eq!(order(&world, client), Order::None);
}

#[test]
fn enemies_do_not_buy_and_friends_go_first() {
    let (mut world, _, baker) = bakery_street();
    let enemy = family(&world, 1);
    rich(&mut world, enemy);
    hate(&mut world, enemy, baker);
    month(&mut world);
    assert_eq!(order(&world, enemy), Order::None);
    // The last home of the round gets its bread before the rest when it is the baker's friend.
    let (mut world, _, baker) = bakery_street();
    for home in &mut change(&mut world).homes {
        home.coins = 1_000_000;
    }
    month(&mut world);
    let campaign = world.campaign().unwrap();
    let last = campaign
        .active_homes
        .iter()
        .copied()
        .rfind(|&home| {
            campaign.homes[home].town == 0
                && campaign.order(home) == Order::None
                && campaign.homes[home].members.len() < 15
                && !campaign.homes[home].members.contains(&baker)
        })
        .unwrap();
    let friend = campaign.homes[last].members[0];
    change(&mut world).lives[friend].opinions.push((baker, 50));
    month(&mut world);
    assert_eq!(order(&world, last), Order::Bread);
}

#[test]
fn an_ordered_year_has_two_more_free_weeks() {
    let (mut world, ..) = bakery_street();
    let client = family(&world, 1);
    rich(&mut world, client);
    let person = world
        .campaign()
        .unwrap()
        .own_worker(&world, client)
        .unwrap();
    let weeks = |world: &World| world.campaign().unwrap().free_weeks(world, person);
    let before = weeks(&world);
    month(&mut world);
    assert_eq!(weeks(&world), before + 2);
}

#[test]
fn a_good_hand_is_replaced_when_they_die() {
    let (mut world, _, baker) = bakery_street();
    let other = family(&world, 1);
    give_oven(&mut world, other);
    let next = world.campaign().unwrap().own_worker(&world, other).unwrap();
    world.people[next].born = world.people[baker].born;
    change(&mut world).goods.homes.baking[next] = 600;
    world.towns[0].population = 199;
    month(&mut world);
    let mut campaign = world.campaign.take().unwrap();
    campaign.die(&mut world, baker, DeathCause::Accident, None);
    world.campaign = Some(campaign);
    world.towns[0].population = 199;
    month(&mut world);
    let campaign = world.campaign().unwrap();
    assert_eq!(campaign.good_hands(0), [next]);
    let news: Vec<_> = campaign
        .events()
        .filter(|e| e.kind == EventKind::Goods && e.actors.contains(&baker))
        .collect();
    assert_eq!(news.len(), 2, "one when they begin and one when they stop");
    let cause = campaign.events().nth(news[1].cause.unwrap()).unwrap();
    assert_eq!(cause.kind, EventKind::Death);
}

#[test]
fn a_baker_who_grows_old_does_not_stop_for_an_old_move() {
    let (mut world, _, baker) = bakery_street();
    world.towns[0].population = 199;
    month(&mut world);
    let campaign = change(&mut world);
    assert_eq!(campaign.good_hands(0), [baker]);
    let moved = campaign.event_add(
        EventKind::Relocation,
        Some(0),
        &[baker],
        None,
        "Se mudó.".to_owned(),
    );
    campaign.day += 5 * DAYS_PER_YEAR;
    world.people[baker].born -= 65 * 12;
    month(&mut world);
    let campaign = world.campaign().unwrap();
    assert!(!campaign.good_hands(0).contains(&baker));
    let told = campaign.events().rfind(|e| e.actors.contains(&baker));
    let told = told.unwrap();
    assert_eq!((told.kind, told.cause), (EventKind::Goods, None), "{moved}");
}

#[test]
fn a_town_that_forgets_is_why_its_baker_stops() {
    let (mut world, _, baker) = bakery_street();
    world.towns[0].population = 199;
    month(&mut world);
    let campaign = change(&mut world);
    let fall = campaign.event_add(
        EventKind::Goods,
        Some(0),
        &[],
        None,
        "Se olvida.".to_owned(),
    );
    campaign.goods.places[0].step = GoodsStep::Home;
    campaign.goods.places[0].event = Some(fall);
    month(&mut world);
    let campaign = world.campaign().unwrap();
    let told = campaign.events().rfind(|e| e.actors.contains(&baker));
    assert_eq!(told.unwrap().cause, Some(fall));
}
