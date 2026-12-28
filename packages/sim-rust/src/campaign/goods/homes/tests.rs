//! Ovens and hand mills: who can make one, what it costs and what becomes of it.
use super::*;

pub(in super::super) fn game(seed: u32) -> World {
    let options = CampaignOptions {
        goods: true,
        ..CampaignOptions::GAME
    };
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
    live(&mut world, 1);
    world
}

pub(in super::super) fn live(world: &mut World, days: u32) {
    for _ in 0..days {
        world.advance_day();
    }
}

pub(in super::super) fn change(world: &mut World) -> &mut Campaign {
    world.campaign.as_mut().unwrap()
}

/// The month's look at homes, on its own.
fn month(world: &mut World) {
    let mut campaign = world.campaign.take().unwrap();
    campaign.monthly_homes(world);
    world.campaign = Some(campaign);
}

/// A home of town 0 with two or more adults, whose turn to decide is in the first month.
pub(in super::super) fn family(world: &World, turn: usize) -> usize {
    let campaign = world.campaign().unwrap();
    let turns = rules().making.turn_months as usize;
    let deciding =
        |home: usize| (home + (campaign.day / DAYS_PER_MONTH) as usize).is_multiple_of(turns);
    campaign
        .active_homes
        .iter()
        .copied()
        .filter(|&home| campaign.homes[home].town == 0 && deciding(home))
        .filter(|&home| campaign.homes[home].members.len() > 1)
        .filter(|&home| campaign.own_worker(world, home).is_some())
        .nth(turn)
        .unwrap()
}

/// Nobody on the island knows how to build, and everybody has eaten well for a season.
pub(in super::super) fn unskilled(seed: u32) -> World {
    let mut world = game(seed);
    let campaign = change(&mut world);
    campaign
        .goods
        .homes
        .fit(campaign.lives.len(), campaign.homes.len());
    campaign.jobs.clear();
    for life in &mut campaign.lives {
        life.genes[1] = 0;
    }
    campaign.day += rules().making.calm_days;
    campaign.goods.homes.day_wage = [10; MAX_TOWNS];
    // Nobody can pay for anything, or is past their first bread, until a test says so.
    for home in &mut campaign.homes {
        home.coins = 5;
    }
    world
}

fn teach(world: &mut World, person: usize, building: u16) {
    change(world).goods.homes.building[person] = building;
}

/// A home that can pay and has baked in another's oven.
pub(in super::super) fn rich(world: &mut World, home: usize) {
    for id in change(world).homes[home].members.clone() {
        change(world).goods.homes.baking[id] = rules().baking.wants_from;
    }
    change(world).homes[home].coins = 1_000_000;
}

fn work_of(world: &World, home: usize) -> Option<&Work> {
    let works = &world.campaign().unwrap().goods.homes.works;
    works.iter().find(|work| work.home == home)
}

pub(in super::super) fn give_oven(world: &mut World, home: usize) {
    let since = change(world).day;
    let oven = Owned {
        thing: Thing::Oven,
        since,
        wear: 0,
    };
    change(world).goods.homes.owned.insert(home, vec![oven]);
}

fn oven(world: &World, home: usize) -> Option<Owned> {
    let owned = world.campaign().unwrap().owned(home);
    owned.iter().copied().find(|one| one.thing == Thing::Oven)
}

#[test]
fn nobody_starts_with_an_oven() {
    let world = game(1);
    let campaign = world.campaign().unwrap();
    assert!((0..campaign.homes.len()).all(|home| campaign.owned(home).is_empty()));
}

#[test]
fn an_oven_needs_someone_who_knows() {
    let mut world = unskilled(1);
    let home = family(&world, 0);
    rich(&mut world, home);
    assert!(world
        .campaign()
        .unwrap()
        .quotes(&world, home, Thing::Oven)
        .is_empty());
    month(&mut world);
    assert!(world.campaign().unwrap().goods.homes.works.is_empty());
}

#[test]
fn a_skilled_home_builds_with_its_own_days() {
    let mut world = unskilled(1);
    let home = family(&world, 0);
    let builder = world.campaign().unwrap().own_worker(&world, home).unwrap();
    teach(&mut world, builder, 500);
    rich(&mut world, home);
    let quotes = world.campaign().unwrap().quotes(&world, home, Thing::Oven);
    let own = quotes.iter().find(|q| q.way == Way::OwnHands).unwrap();
    assert_eq!((own.coins, own.days, own.builder), (0, 12, builder));
    month(&mut world);
    let coins = world.campaign().unwrap().homes[home].coins;
    let mut away = 0;
    let mut campaign = world.campaign.take().unwrap();
    for _ in 0..7 * DAYS_PER_WEEK {
        campaign.day += 1;
        campaign.daily_making(&mut world);
        let gone = campaign.goods.homes.away.iter();
        away += gone
            .filter(|&&id| campaign.lives[id].household == home)
            .count();
    }
    world.campaign = Some(campaign);
    assert_eq!(away, 12, "twelve days nobody pays");
    assert_eq!(world.campaign().unwrap().homes[home].coins, coins);
    assert!(oven(&world, home).is_some());
    assert_eq!(
        world.campaign().unwrap().skill_in(builder, Skill::Building),
        560
    );
}

#[test]
fn a_day_spent_building_earns_no_wage() {
    let mut world = game(1);
    let mut twin = world.clone();
    let campaign = change(&mut world);
    let busy = campaign.lives.iter().position(|life| life.activity.works());
    campaign.goods.homes.away.insert(busy.unwrap());
    let paid = |world: &mut World| {
        let mut campaign = world.campaign.take().unwrap();
        let home = campaign.lives[busy.unwrap()].household;
        let town = campaign.homes[home].town;
        let grown = campaign.markets[town].month.produced;
        // Nobody buys, so what changes is the wage.
        for market in &mut campaign.markets {
            market.price = 0;
        }
        let before = campaign.homes[home].coins;
        campaign.feed(world);
        let earned = campaign.homes[home].coins - before;
        let grown = campaign.markets[town].month.produced - grown;
        world.campaign = Some(campaign);
        (earned, grown)
    };
    let (away, there) = (paid(&mut world), paid(&mut twin));
    assert!(away.0 < there.0 && away.1 < there.1, "{away:?} {there:?}");
}

#[test]
fn a_home_pays_the_builder_and_the_gatherer_by_name() {
    let mut world = unskilled(1);
    let home = family(&world, 0);
    let builder = {
        let campaign = world.campaign().unwrap();
        campaign.own_worker(&world, family(&world, 1)).unwrap()
    };
    teach(&mut world, builder, 500);
    rich(&mut world, home);
    // Whoever works at home earns so much that a day of theirs is dearer than a day hired.
    let members = world.campaign().unwrap().homes[home].members.clone();
    for id in members {
        let master = Job {
            track: 0,
            rank: 6,
            skill: 0,
            since: 0,
        };
        change(&mut world).jobs.insert(id, master);
    }
    month(&mut world);
    let campaign = world.campaign().unwrap();
    let work = work_of(&world, home).unwrap();
    assert_eq!((work.home, work.quote.way), (home, Way::Bought));
    assert_eq!(work.quote.coins, 12 * 12, "12 days at 1.2 times 10");
    let gatherer = campaign.lives[work.gatherer].household;
    let building = campaign.lives[builder].household;
    assert!(gatherer != home && gatherer != building);
    let coins = |world: &World, id: usize| world.campaign().unwrap().homes[id].coins;
    let before = [home, gatherer, building].map(|id| coins(&world, id));
    let total = campaign.total_coins();
    let mut campaign = world.campaign.take().unwrap();
    for _ in 0..7 * DAYS_PER_WEEK {
        campaign.day += 1;
        campaign.daily_making(&mut world);
    }
    world.campaign = Some(campaign);
    let after = [home, gatherer, building].map(|id| coins(&world, id));
    assert_eq!(before[0] - after[0], 144);
    assert_eq!([after[1] - before[1], after[2] - before[2]], [72, 72]);
    assert_eq!(world.campaign().unwrap().total_coins(), total);
    assert!(oven(&world, home).is_some());
}

#[test]
fn without_wood_on_the_hills_nobody_builds_an_oven() {
    let mut world = unskilled(1);
    let home = family(&world, 0);
    let builder = world.campaign().unwrap().own_worker(&world, home).unwrap();
    teach(&mut world, builder, 500);
    rich(&mut world, home);
    change(&mut world).forest_state[0] = StockState::Spent;
    // What always grows back in the steepest corners is out of reach.
    let floor = world.campaign().unwrap().forest_floor(0);
    assert!(floor > 0);
    change(&mut world).forest[0] = floor + 19;
    let mut wooded = world.clone();
    change(&mut wooded).forest[0] = floor + 20;
    month(&mut world);
    month(&mut wooded);
    assert!(world.campaign().unwrap().goods.homes.works.is_empty());
    assert_eq!(wooded.campaign().unwrap().goods.homes.works.len(), 1);
    assert_eq!(wooded.campaign().unwrap().forest(0).0, floor);
}

#[test]
fn who_never_baked_does_not_pay_for_an_oven() {
    let mut world = unskilled(1);
    let (home, next) = (family(&world, 0), family(&world, 1));
    let builder = world.campaign().unwrap().own_worker(&world, next).unwrap();
    teach(&mut world, builder, 500);
    change(&mut world).homes[home].coins = 1_000_000;
    let mut baker = world.clone();
    rich(&mut baker, home);
    month(&mut world);
    month(&mut baker);
    assert!(work_of(&world, home).is_none());
    assert!(work_of(&baker, home).is_some());
}

#[test]
fn only_a_towns_first_oven_is_news() {
    let mut world = unskilled(1);
    for turn in 0..2 {
        let home = family(&world, turn);
        let builder = world.campaign().unwrap().own_worker(&world, home).unwrap();
        teach(&mut world, builder, 500);
        rich(&mut world, home);
    }
    month(&mut world);
    let mut campaign = world.campaign.take().unwrap();
    for _ in 0..7 * DAYS_PER_WEEK {
        campaign.day += 1;
        campaign.daily_making(&mut world);
    }
    let made: u32 = campaign.home_totals().made.iter().sum();
    let told = |kind| campaign.events().filter(|e| e.kind == kind).count();
    assert_eq!((made, told(EventKind::Goods)), (2, 1));
    // The second is that home's own affair, whoever is followed: it stays in their histories.
    assert_eq!(told(EventKind::Homemade), 1);
}

#[test]
fn a_hungry_or_a_poor_home_does_not_start() {
    for hungry in [false, true] {
        let mut world = unskilled(1);
        let home = family(&world, 0);
        let builder = world.campaign().unwrap().own_worker(&world, home).unwrap();
        teach(&mut world, builder, 500);
        if hungry {
            rich(&mut world, home);
            change(&mut world).lives[builder].hunger = 40;
        } else {
            change(&mut world).homes[home].coins = 5;
        }
        month(&mut world);
        assert!(world.campaign().unwrap().goods.homes.works.is_empty());
    }
}

#[test]
fn kin_bake_in_the_same_oven_and_strangers_do_not() {
    let mut world = unskilled(1);
    let (host, kin, stranger) = (family(&world, 0), family(&world, 1), family(&world, 2));
    give_oven(&mut world, host);
    let child = world.campaign().unwrap().homes[kin].members[0];
    let parent = world.campaign().unwrap().homes[host].members[0];
    world.people[child].parents = Some([parent, parent]);
    change(&mut world).lives[parent].children.push(child);
    month(&mut world);
    let campaign = world.campaign().unwrap();
    assert_eq!(campaign.bakes_in(host), Some(host));
    assert_eq!(campaign.bakes_in(kin), Some(host));
    assert_eq!(campaign.bakes_in(stranger), None);
    change(&mut world).goods.homes.owned.clear();
    assert_eq!(world.campaign().unwrap().bakes_in(kin), None);
}

#[test]
fn the_first_loaves_are_poor() {
    let mut world = unskilled(1);
    let home = family(&world, 0);
    give_oven(&mut world, home);
    month(&mut world);
    let poor = world.campaign().unwrap().home_table(home);
    let baker = world.campaign().unwrap().baker(&world, home).unwrap();
    assert_eq!(
        world.campaign().unwrap().skill_in(baker, Skill::Baking),
        rules().baking.month
    );
    change(&mut world).goods.homes.baking[baker] = 500;
    month(&mut world);
    let good = world.campaign().unwrap().home_table(home);
    assert_eq!((poor, good), ((3, 0), (6, 0)));
    let none = world.campaign().unwrap().home_table(family(&world, 1));
    assert_eq!(none, (0, 0), "boiled grain is what it was");
}

#[test]
fn a_poor_home_boils_its_grain_and_eats_the_same() {
    let mut world = unskilled(1);
    let mut twin = world.clone();
    let poor = family(&world, 0);
    // The twin's neighbours have ovens; nobody in either is making one.
    for turn in 1..4 {
        let home = family(&twin, turn);
        give_oven(&mut twin, home);
    }
    let eaten = |world: &mut World| {
        month(world);
        live(world, 21);
        let campaign = world.campaign().unwrap();
        let members = campaign.homes[poor].members.iter();
        let fed = members.map(|&id| (campaign.rations[id], campaign.lives[id].hunger));
        (campaign.home_table(poor), fed.collect::<Vec<_>>())
    };
    let (alone, beside) = (eaten(&mut world), eaten(&mut twin));
    assert_eq!(alone.0, (0, 0));
    assert_eq!(alone, beside);
}

#[test]
fn an_oven_wears_out_unless_mended() {
    let mut world = unskilled(1);
    let home = family(&world, 0);
    give_oven(&mut world, home);
    let mut handy = world.clone();
    rich(&mut handy, home);
    let builder = handy.campaign().unwrap().own_worker(&handy, home).unwrap();
    // Enough for an oven and not for a mill, which they would begin first.
    teach(&mut handy, builder, 400);
    for _ in 0..99 {
        month(&mut world);
    }
    assert_eq!(oven(&world, home).unwrap().wear, 990);
    month(&mut world);
    assert!(oven(&world, home).is_none(), "eight years and it is gone");
    for _ in 0..60 {
        month(&mut handy);
    }
    let mut campaign = handy.campaign.take().unwrap();
    assert!(campaign
        .goods
        .homes
        .works
        .iter()
        .any(|work| work.home == home && work.mend));
    for _ in 0..3 * DAYS_PER_WEEK {
        campaign.day += 1;
        campaign.daily_making(&mut handy);
    }
    handy.campaign = Some(campaign);
    assert_eq!(oven(&handy, home).unwrap().wear, 0);
}

#[test]
fn an_oven_goes_to_the_heir_or_to_who_comes_to_the_house() {
    let mut world = unskilled(1);
    let (home, heir) = (family(&world, 0), family(&world, 1));
    give_oven(&mut world, home);
    let mut empty = world.clone();
    change(&mut world).home_ended(home, Some(heir));
    assert!(oven(&world, heir).is_some() && oven(&world, home).is_none());
    let campaign = change(&mut empty);
    campaign.home_ended(home, None);
    let couple = campaign.new_home(0);
    let person = campaign.lives.len() - 1;
    campaign.homes[couple].members.push(person);
    month(&mut empty);
    assert!(oven(&empty, couple).is_some());
}

#[test]
fn an_oven_stays_behind_when_its_home_moves_town() {
    let mut world = unskilled(1);
    let home = family(&world, 0);
    give_oven(&mut world, home);
    change(&mut world).homes[home].town = 1;
    change(&mut world).home_moved(home, 0);
    assert!(oven(&world, home).is_none());
}

#[test]
fn a_fire_takes_the_ovens_of_the_houses_it_burns() {
    let mut world = unskilled(1);
    let campaign = world.campaign().unwrap();
    let homes: Vec<usize> = campaign
        .active_homes
        .iter()
        .copied()
        .filter(|&home| campaign.homes[home].town == 0)
        .take(10)
        .collect();
    for &home in &homes {
        give_oven(&mut world, home);
    }
    change(&mut world).burn_ovens(0, 30);
    let left = homes.iter().filter(|&&home| oven(&world, home).is_some());
    assert_eq!(left.count(), 7);
}

#[test]
fn a_child_learns_to_bake_at_home() {
    let mut world = unskilled(1);
    let home = family(&world, 0);
    give_oven(&mut world, home);
    let baker = world.campaign().unwrap().baker(&world, home).unwrap();
    let child = {
        let members = &world.campaign().unwrap().homes[home].members;
        *members.iter().find(|&&id| id != baker).unwrap()
    };
    world.people[child].born = world.month as i32 - 12 * 12;
    change(&mut world).goods.homes.baking[baker] = 20;
    for _ in 0..3 {
        month(&mut world);
    }
    assert_eq!(world.campaign().unwrap().skill_in(child, Skill::Baking), 24);
}

#[test]
fn a_mending_ends_with_the_oven_it_was_for() {
    let mut world = unskilled(1);
    let home = family(&world, 0);
    give_oven(&mut world, home);
    rich(&mut world, home);
    let builder = world.campaign().unwrap().own_worker(&world, home).unwrap();
    teach(&mut world, builder, 400);
    let owned = change(&mut world).goods.homes.owned.get_mut(&home).unwrap();
    owned[0].wear = 700;
    for _ in 0..12 {
        month(&mut world);
    }
    let campaign = change(&mut world);
    assert!(campaign.goods.homes.works.iter().any(|work| work.mend));
    campaign.goods.homes.owned.remove(&home);
    live(&mut world, 1);
    let homes = &world.campaign().unwrap().goods.homes;
    assert!(homes
        .works
        .iter()
        .all(|work| work.home != home || !work.mend));
    assert_eq!(homes.totals.mended, 0);
    assert!(!homes.owned.contains_key(&home));
}
