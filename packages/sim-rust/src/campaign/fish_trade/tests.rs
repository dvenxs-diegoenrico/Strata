//! What needs a table, a stall or a town's knowledge set by hand.
use super::*;

const TOWN: usize = 0;
const BREAD: u64 = 20;
const PRICE: u64 = 16;

fn home(coins: u64) -> Household {
    Household {
        town: TOWN,
        coins,
        members: Vec::new(),
    }
}

/// A landing where home 0 is a boat's (person 100) with `own` for itself and `offer` for sale.
fn landing(own: u32, offer: u32) -> FishTrade {
    let mut fish = FishTrade {
        on: true,
        ..FishTrade::default()
    };
    fish.price[TOWN] = PRICE;
    fish.short[TOWN] = u32::MAX;
    fish.tables[TOWN].push(Table {
        home: 0,
        seller: 100,
        own,
        offer,
    });
    fish
}

fn stall(keeper: usize, home: usize, stock: u32) -> Stall {
    Stall {
        keeper,
        home,
        stock,
        sold: 0,
        old: 0,
    }
}

#[test]
fn a_boat_eats_its_own_for_nothing_before_anything_else() {
    let mut fish = landing(10, 30);
    fish.free[TOWN] = 50;
    let mut homes = vec![home(0), home(500)];
    assert!(fish.serve(&mut homes, 0, 10, (BREAD, BREAD)));
    assert_eq!(
        fish.tables[TOWN][0],
        Table {
            own: 0,
            ..fish.tables[TOWN][0]
        }
    );
    assert_eq!((fish.tables[TOWN][0].offer, fish.free[TOWN]), (30, 50));
    assert_eq!(fish.book[TOWN].own, 10);
    assert_eq!([homes[0].coins, homes[1].coins], [0, 500]);
    assert!(fish.deals[TOWN].is_empty());
}

#[test]
fn a_sale_moves_its_price_from_the_buyer_to_the_boat_and_nothing_else() {
    let mut fish = landing(0, 30);
    let mut homes = vec![home(7), home(500), home(40)];
    // Three meals of one home: a child's, an adult's and an elder's.
    for need in [3, 10, 8] {
        assert!(fish.serve(&mut homes, 1, need, (BREAD, BREAD)));
    }
    // 21 tenths at 16 a ration of ten: 33.6, and the buyer pays the fraction.
    assert_eq!(
        [homes[0].coins, homes[1].coins, homes[2].coins],
        [7 + 34, 500 - 34, 40]
    );
    assert_eq!(
        fish.deals[TOWN],
        [FishDeal {
            seller: 100,
            seller_home: 0,
            buyer: Buyer::Home(1),
            tenths: 21,
            coins: 34,
            place: FishPlace::Landing,
        }]
    );
    assert_eq!(fish.tables[TOWN][0].offer, 9);
    let book = fish.book[TOWN];
    assert_eq!(
        (book.bought, book.coins, book.own, book.given),
        (21, 34, 0, 0)
    );
    assert_eq!(fish.totals.to_boats, 34);
    // Another home is another deal.
    assert!(fish.serve(&mut homes, 2, 6, (BREAD, BREAD)));
    assert_eq!(fish.deals[TOWN].len(), 2);
    assert_eq!(fish.deals[TOWN][1].coins, cost(6, PRICE));
    assert_eq!(homes.iter().map(|home| home.coins).sum::<u64>(), 547);
}

#[test]
fn a_home_without_the_coins_never_buys() {
    let mut fish = landing(0, 30);
    let mut homes = vec![home(0), home(0), home(15)];
    let before = (fish.clone().tables, homes.clone());
    // A ration costs 16: none for who has nothing, and none for who has 15.
    assert!(!fish.serve(&mut homes, 1, 10, (BREAD, BREAD)));
    assert!(!fish.serve(&mut homes, 2, 10, (BREAD, BREAD)));
    assert_eq!((fish.tables.clone(), homes.clone()), before);
    assert!(fish.deals[TOWN].is_empty() && fish.book[TOWN] == FishDay::default());
    // A child's meal costs less, and that they can pay.
    assert!(fish.serve(&mut homes, 2, 3, (BREAD, BREAD)));
    assert_eq!([homes[0].coins, homes[2].coins], [5, 10]);
}

#[test]
fn yesterdays_fish_is_given_only_to_who_cannot_pay_their_bread() {
    let mut fish = landing(0, 0);
    fish.free[TOWN] = 25;
    let mut homes = vec![home(0), home(BREAD - 1), home(BREAD)];
    assert!(fish.serve(&mut homes, 1, 10, (BREAD, BREAD)));
    // Whoever has the price of bread is not given it, and there is none on sale.
    assert!(!fish.serve(&mut homes, 2, 10, (BREAD, BREAD)));
    assert!(fish.serve(&mut homes, 1, 10, (BREAD, BREAD)));
    // What is left is less than a meal.
    assert!(!fish.serve(&mut homes, 1, 10, (BREAD, BREAD)));
    assert_eq!((fish.free[TOWN], fish.book[TOWN].given), (5, 20));
    assert_eq!(homes[1].coins, BREAD - 1);
    assert!(fish.deals[TOWN].is_empty());
    // With fish on sale too: who cannot pay their bread is given yesterday's before buying
    // anything, though they have the price of the fish; who can pay it buys instead.
    let mut fish = landing(0, 10);
    fish.free[TOWN] = 20;
    let mut homes = vec![home(0), home(BREAD - 1), home(BREAD)];
    assert!(fish.serve(&mut homes, 1, 10, (BREAD, BREAD)));
    assert_eq!(
        (
            homes[1].coins,
            fish.tables[TOWN][0].offer,
            fish.free[TOWN],
            fish.book[TOWN].given
        ),
        (BREAD - 1, 10, 10, 10)
    );
    assert!(fish.deals[TOWN].is_empty());
    assert!(fish.serve(&mut homes, 2, 10, (BREAD, BREAD)));
    assert_eq!(
        (
            homes[2].coins,
            homes[0].coins,
            fish.free[TOWN],
            fish.book[TOWN].bought
        ),
        (BREAD - PRICE, PRICE, 10, 10)
    );
    assert_eq!((fish.tables[TOWN][0].offer, fish.book[TOWN].given), (0, 10));
}

/// In a dearth the pósito sells bread at its just price to who cannot pay the market's: a meal of
/// fish that would cost more than that bread is not sold, whatever the home has.
#[test]
fn fish_is_never_sold_dearer_than_the_bread_the_meal_would_cost() {
    const DEAR_BREAD: u64 = 68;
    const JUST: u64 = 26;
    let mut fish = landing(0, 30);
    fish.price[TOWN] = DEAR_BREAD * rules().price_percent / 100;
    assert_eq!(fish.price[TOWN], 54);
    let mut homes = vec![home(0), home(500), home(500)];
    let before = (fish.clone().tables, homes.clone());
    // An adult's meal would be 54 coins, and a meal of five tenths 27: over the 26 of the bread.
    assert!(!fish.serve(&mut homes, 1, 10, (DEAR_BREAD, JUST)));
    assert!(!fish.serve(&mut homes, 1, 5, (DEAR_BREAD, JUST)));
    assert_eq!((fish.tables.clone(), homes.clone()), before);
    assert!(fish.deals[TOWN].is_empty() && fish.book[TOWN] == FishDay::default());
    assert_eq!(fish.totals, FishTotals::default());
    // Four tenths are 21.6, paid as 22, and a child's three are 17: under it, and sold.
    assert_eq!((cost(4, 54), cost(3, 54)), (22, 17));
    assert!(fish.serve(&mut homes, 1, 4, (DEAR_BREAD, JUST)));
    assert!(fish.serve(&mut homes, 2, 3, (DEAR_BREAD, JUST)));
    assert_eq!(
        [homes[0].coins, homes[1].coins, homes[2].coins],
        [22 + 17, 500 - 22, 500 - 17]
    );
    assert_eq!(
        (fish.tables[TOWN][0].offer, fish.book[TOWN].bought),
        (23, 7)
    );
    // Never for more, and for as much it is sold: at exactly 22 the four tenths go, at 21 not.
    let mut edge = (landing(0, 30), vec![home(0), home(500)]);
    edge.0.price[TOWN] = 54;
    assert!(!edge.0.serve(&mut edge.1, 1, 4, (DEAR_BREAD, 21)));
    assert_eq!(edge.1[1].coins, 500);
    assert!(edge.0.serve(&mut edge.1, 1, 4, (DEAR_BREAD, 22)));
    assert_eq!(edge.1[1].coins, 500 - 22);
    // It is what this meal adds to the day's bill that is weighed: a second child's meal of the
    // same home is 33 for the six tenths less the 17 paid, and the adult's is still too dear.
    assert!(fish.serve(&mut homes, 2, 3, (DEAR_BREAD, JUST)));
    assert_eq!(homes[2].coins, 500 - 33);
    assert!(!fish.serve(&mut homes, 2, 10, (DEAR_BREAD, JUST)));
    assert_eq!(homes[2].coins, 500 - 33);
    // Where bread costs what the market asks, the same adult's meal is sold.
    assert!(fish.serve(&mut homes, 1, 10, (DEAR_BREAD, DEAR_BREAD)));
    assert_eq!(homes[1].coins, 500 - 22 - cost(10, 54));
    // Yesterday's fish is given by the market's price, not by the just one: a home with the 26
    // and not the 68 is given it.
    let mut fish = landing(0, 0);
    fish.free[TOWN] = 10;
    let mut homes = vec![home(0), home(JUST + 4)];
    assert!(fish.serve(&mut homes, 1, 10, (DEAR_BREAD, JUST)));
    assert_eq!((homes[1].coins, fish.book[TOWN].given), (JUST + 4, 10));
}

#[test]
fn nobody_buys_from_their_own_home() {
    // A boat's home whose own table is short does not pay itself for what it offers.
    let mut fish = landing(5, 30);
    let mut homes = vec![home(500), home(500)];
    assert!(!fish.serve(&mut homes, 0, 10, (BREAD, BREAD)));
    assert_eq!(homes[0].coins, 500);
    // And its neighbour still can: the landing is not shut for the day.
    assert!(fish.serve(&mut homes, 1, 10, (BREAD, BREAD)));
    // A stallholder's home eats from its stall for nothing.
    fish.stalls[TOWN].push(stall(200, 1, 20));
    assert!(fish.serve(&mut homes, 1, 10, (BREAD, BREAD)));
    assert_eq!(fish.stalls[TOWN][0], stall(200, 1, 10));
    assert_eq!(fish.book[TOWN].own, 10);
    assert_eq!(homes[1].coins, 500 - PRICE);
}

#[test]
fn homes_buy_at_the_stalls_first_and_then_at_the_landing() {
    let mut fish = landing(0, 30);
    fish.stalls[TOWN] = vec![stall(200, 2, 10), stall(300, 3, 10)];
    let mut homes = vec![home(0), home(500), home(0), home(0)];
    for _ in 0..3 {
        assert!(fish.serve(&mut homes, 1, 10, (BREAD, BREAD)));
    }
    // Each sale names who sold, the home that was paid and where.
    let places: Vec<_> = fish.deals[TOWN]
        .iter()
        .map(|deal| (deal.seller, deal.seller_home, deal.place))
        .collect();
    assert_eq!(
        places,
        [
            (200, 2, FishPlace::Stall(200)),
            (300, 3, FishPlace::Stall(300)),
            (100, 0, FishPlace::Landing)
        ]
    );
    assert_eq!([homes[0].coins, homes[2].coins, homes[3].coins], [PRICE; 3]);
    assert_eq!((fish.stalls[TOWN][0].sold, fish.totals.at_stalls), (10, 20));
    assert_eq!(
        (fish.totals.to_stalls, fish.totals.to_boats),
        (2 * PRICE, PRICE)
    );
}

#[test]
fn a_meal_too_large_for_the_landing_does_not_shut_it_to_a_smaller_one() {
    let mut fish = landing(0, 8);
    let mut homes = vec![home(0), home(500)];
    assert!(!fish.serve(&mut homes, 1, 10, (BREAD, BREAD)));
    assert!(!fish.serve(&mut homes, 1, 9, (BREAD, BREAD)));
    assert!(fish.serve(&mut homes, 1, 6, (BREAD, BREAD)));
    assert!(!fish.serve(&mut homes, 1, 3, (BREAD, BREAD)));
    assert_eq!(fish.tables[TOWN][0].offer, 2);
}

pub(super) fn game(seed: u32) -> World {
    let options = CampaignOptions {
        fish_trade: true,
        ..CampaignOptions::GAME
    };
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
    // A day lived, so everybody has the ration of their age; nothing kept from it.
    world.advance_day();
    world.campaign.as_mut().unwrap().fish.free = [0; MAX_TOWNS];
    world
}

pub(super) fn with<T>(world: &mut World, act: impl FnOnce(&mut Campaign, &mut World) -> T) -> T {
    let mut campaign = world.campaign.take().unwrap();
    let result = act(&mut campaign, world);
    world.campaign = Some(campaign);
    result
}

/// Gives or takes a technique, without the event a discovery would tell.
fn know(campaign: &mut Campaign, town: usize, on: bool) {
    know_since(campaign, town, on.then_some(0));
}

/// Gives a technique as held since the news `since`, or takes it.
fn know_since(campaign: &mut Campaign, town: usize, since: Option<usize>) {
    let ids = discoveries::technique_ids();
    for id in &rules().stall_techniques {
        let index = ids.iter().position(|known| known == id).unwrap();
        campaign.discovery.as_mut().unwrap().held[index][town] = since;
    }
}

/// Grown residents of `town`, each of another home: `count` of them.
pub(super) fn grown(campaign: &Campaign, world: &World, town: usize, count: usize) -> Vec<usize> {
    let mut homes = Vec::new();
    let mut found = Vec::new();
    for &id in &world.living {
        let home = campaign.lives[id].household;
        let fits = world.people[id].town == town
            && (20..50).contains(&world.people[id].age(world.month))
            && campaign.homes[home].town == town
            && !homes.contains(&home);
        if fits && found.len() < count {
            homes.push(home);
            found.push(id);
        }
    }
    assert_eq!(found.len(), count);
    found
}

/// Puts `id` on a ladder at work and in good health; nobody else of the town stays on it.
pub(super) fn hire(
    campaign: &mut Campaign,
    world: &World,
    ids: &[usize],
    ladder: &str,
    rank: u8,
    skill: u16,
) {
    let track = careers::track_by_id(ladder).unwrap() as u8;
    let town = world.people[ids[0]].town;
    let others = |&id: &usize, job: &mut Job| job.track != track || world.people[id].town != town;
    campaign.jobs.retain(others);
    for &id in ids {
        let job = Job {
            track,
            rank,
            skill,
            since: 0,
        };
        campaign.jobs.insert(id, job);
        campaign.lives[id].activity = Activity::Work;
        campaign.lives[id].condition = None;
    }
}

fn morning(campaign: &mut Campaign, world: &mut World, town: usize, caught: u32) -> u32 {
    let mut catch = [0; MAX_TOWNS];
    catch[town] = caught;
    campaign.fish_morning(world, &mut catch);
    catch[town]
}

#[test]
fn the_catch_goes_to_the_boats_by_skill_and_each_home_keeps_what_it_eats() {
    let mut world = game(3);
    with(&mut world, |campaign, world| {
        let ids = grown(campaign, world, TOWN, 3);
        hire(campaign, world, &ids, "fisher", 1, 0);
        campaign.jobs.get_mut(&ids[2]).unwrap().skill = 500;
        // 3 500 parts: two boats of 1 000 and one of 1 500.
        // What does not divide is the first boat's.
        assert_eq!(morning(campaign, world, TOWN, 1_003), 0);
        let landed = campaign.fish_landings(TOWN).to_vec();
        assert_eq!(landed, [(ids[0], 288), (ids[1], 286), (ids[2], 429)]);
        let tables = campaign.fish.tables[TOWN].clone();
        assert!(tables.windows(2).all(|pair| pair[0].home < pair[1].home));
        assert_eq!(tables.iter().map(|t| t.own + t.offer).sum::<u32>(), 1_003);
        for table in &tables {
            let members = &campaign.homes[table.home].members;
            let eaten: u32 = members.iter().map(|&id| campaign.rations[id]).sum();
            assert!(eaten > 0 && table.own == eaten.min(table.own + table.offer));
            assert!(members.contains(&table.seller));
        }
        assert_eq!(campaign.fish_day(TOWN).caught, 1_003);
        // Somebody ill lands nothing, and neither does who is not working this week.
        campaign.lives[ids[0]].condition = Some(Condition::Wound);
        campaign.lives[ids[1]].activity = Activity::Rest;
        morning(campaign, world, TOWN, 1_003);
        assert_eq!(campaign.fish_landings(TOWN), [(ids[2], 1_003)]);
    });
}

#[test]
fn two_boats_of_one_home_share_a_table_and_the_first_sells() {
    let mut world = game(3);
    with(&mut world, |campaign, world| {
        let two = |&home: &usize| {
            campaign.homes[home].town == TOWN && campaign.homes[home].members.len() >= 2
        };
        let home = (0..campaign.homes.len()).find(two).unwrap();
        let mut pair = campaign.homes[home].members[..2].to_vec();
        pair.sort_unstable();
        hire(campaign, world, &pair, "fisher", 1, 0);
        assert_eq!(morning(campaign, world, TOWN, 1_001), 0);
        assert_eq!(
            campaign.fish_landings(TOWN),
            [(pair[0], 501), (pair[1], 500)]
        );
        // One table for both, with all they landed, and the first of them sells for it.
        let tables = &campaign.fish.tables[TOWN];
        assert_eq!(tables.len(), 1);
        assert_eq!((tables[0].home, tables[0].seller), (home, pair[0]));
        assert_eq!(tables[0].own + tables[0].offer, 1_001);
        let members = &campaign.homes[home].members;
        let eaten: u32 = members.iter().map(|&id| campaign.rations[id]).sum();
        assert!(eaten > 0 && eaten < 1_001);
        assert_eq!(tables[0].own, eaten);
    });
}

/// With boats that do not go out today the catch is nobody's: it is shared as in a town without
/// them, and nothing is landed.
#[test]
fn a_town_whose_boats_do_not_work_today_shares_its_catch() {
    let mut world = game(3);
    with(&mut world, |campaign, world| {
        let ids = grown(campaign, world, TOWN, 2);
        hire(campaign, world, &ids, "fisher", 1, 0);
        campaign.lives[ids[0]].activity = Activity::Rest;
        campaign.lives[ids[1]].condition = Some(Condition::Wound);
        assert_eq!(morning(campaign, world, TOWN, 1_003), 1_003);
        assert!(campaign.fish_landings(TOWN).is_empty() && campaign.fish.tables[TOWN].is_empty());
        assert!(campaign.fish_deals(TOWN).is_empty());
        assert_eq!(campaign.fish_day(TOWN).caught, 1_003);
        // The day one of them goes out again, it is theirs.
        campaign.lives[ids[0]].activity = Activity::Work;
        assert_eq!(morning(campaign, world, TOWN, 1_003), 0);
        assert_eq!(campaign.fish_landings(TOWN), [(ids[0], 1_003)]);
    });
}

/// A whole day lived with no boat anywhere: every meal of fish is of the shared catch, given as it
/// always was, and counted as such.
#[test]
fn a_day_without_boats_is_fed_from_the_shared_catch() {
    let mut world = game(3);
    let fisher = careers::track_by_id("fisher").unwrap() as u8;
    let campaign = world.campaign.as_mut().unwrap();
    campaign.jobs.retain(|_, job| job.track != fisher);
    let before = campaign.fish_totals();
    world.advance_day();
    let campaign = world.campaign.as_ref().unwrap();
    let mut given = 0;
    for town in 0..campaign.town_count {
        if !campaign.fish_landings(town).is_empty() {
            continue;
        }
        let book = campaign.fish_day(town);
        let report = campaign.markets[town].daily;
        assert_eq!((book.own, book.bought, book.kept, book.coins), (0, 0, 0, 0));
        assert_eq!(book.given, report.fish_served);
        assert_eq!(book.caught, book.given + book.spoiled);
        assert!(campaign.fish_deals(town).is_empty());
        given += u64::from(book.given);
    }
    assert!(given > 0, "no town without boats ate fish");
    let totals = campaign.fish_totals();
    if (0..campaign.town_count).all(|town| campaign.fish_landings(town).is_empty()) {
        assert_eq!(totals.shared - before.shared, given);
        assert_eq!(totals.given - before.given, given);
    }
    assert!(totals.shared - before.shared >= given);
}

/// A whole day lived in a dearth: with bread at many times the pósito's just price, homes that
/// cannot pay it and the grain held in the pósito, a meal of bread costs a home the just price,
/// so no fish is bought dearer than that; with the pósito empty the same homes buy it at the
/// landing.
#[test]
fn in_a_dearth_no_fish_is_bought_dearer_than_the_bread_of_the_posito() {
    let lived = |held: bool| {
        let mut world = game(3);
        // A boat at work in every town.
        with(&mut world, |campaign, world| {
            for town in 0..campaign.town_count {
                let boat = grown(campaign, world, town, 1);
                hire(campaign, world, &boat, "fisher", 1, 0);
            }
        });
        let campaign = world.campaign.as_mut().unwrap();
        assert!(campaign.posito_on);
        let just = campaign.indexed(u64::from(posito::just_price())).max(1);
        for town in 0..campaign.town_count {
            // Dear enough that even a child's three tenths of fish cost more than the just price.
            campaign.markets[town].price = (just * 8) as u32;
            // All of it, with whatever the day's harvest adds.
            campaign.posito[town] = if held { u32::MAX / 2 } else { 0 };
        }
        // Homes that cannot pay the market's bread (eight times the just price) and could pay
        // an adult's meal of fish (six and a half times).
        for home in &mut campaign.homes {
            home.coins = just * 7;
        }
        world.advance_day();
        let campaign = world.campaign.as_ref().unwrap();
        let towns = 0..campaign.town_count;
        let landed = towns.filter(|&town| !campaign.fish_landings(town).is_empty());
        let bought: Vec<u32> = landed.map(|town| campaign.fish_day(town).bought).collect();
        assert!(!bought.is_empty(), "no town landed fish");
        bought
    };
    assert!(lived(true).iter().all(|&bought| bought == 0));
    assert!(lived(false).iter().sum::<u32>() > 0);
}

#[test]
fn a_town_with_no_boats_shares_its_catch_as_ever() {
    let mut world = game(3);
    with(&mut world, |campaign, world| {
        let fisher = careers::track_by_id("fisher").unwrap() as u8;
        campaign.jobs.retain(|_, job| job.track != fisher);
        assert_eq!(morning(campaign, world, TOWN, 700), 700);
        assert!(campaign.fish.tables[TOWN].is_empty() && campaign.fish_landings(TOWN).is_empty());
        // What is eaten of it is given, and the rest is lost that evening.
        campaign.fish.shared(TOWN, 10);
        let mut left = [0; MAX_TOWNS];
        left[TOWN] = 690;
        campaign.fish_evening(&left);
        let book = campaign.fish_day(TOWN);
        assert_eq!(
            (book.caught, book.given, book.spoiled, book.kept),
            (700, 10, 690, 0)
        );
    });
}

#[test]
fn the_stalls_open_with_the_technique_and_a_working_trader_and_can_be_lost() {
    let mut world = game(3);
    with(&mut world, |campaign, world| {
        let ids = grown(campaign, world, TOWN, 2);
        hire(campaign, world, &ids[..1], "fisher", 1, 0);
        hire(campaign, world, &ids[1..], "trade", rules().stall_rank, 0);
        let told = |campaign: &Campaign| {
            let events = campaign.events.iter();
            events.filter(|event| event.kind == EventKind::Fish).count()
        };
        let step = |campaign: &mut Campaign, world: &mut World| {
            morning(campaign, world, TOWN, 400);
            campaign.fish_step(TOWN)
        };
        // A trader without the technique sells nothing.
        know(campaign, TOWN, false);
        assert_eq!(step(campaign, world), FishStep::Shore);
        // Nor does the technique without a trader of the rank.
        know(campaign, TOWN, true);
        campaign.jobs.get_mut(&ids[1]).unwrap().rank = rules().stall_rank - 1;
        assert_eq!(step(campaign, world), FishStep::Shore);
        // Nor with one who is not at work this week.
        campaign.jobs.get_mut(&ids[1]).unwrap().rank = rules().stall_rank;
        campaign.lives[ids[1]].activity = Activity::Rest;
        assert_eq!(step(campaign, world), FishStep::Shore);
        campaign.lives[ids[1]].activity = Activity::Work;
        // Nor on a morning with no catch, or with no boat out to land it: there is nothing for
        // a stall to buy.
        morning(campaign, world, TOWN, 0);
        assert_eq!(campaign.fish_step(TOWN), FishStep::Shore);
        campaign.lives[ids[0]].activity = Activity::Rest;
        assert_eq!(step(campaign, world), FishStep::Shore);
        campaign.lives[ids[0]].activity = Activity::Work;
        assert_eq!(told(campaign), 0);
        assert_eq!(campaign.fish_totals().opened, 0);
        // The news by which the town came to weigh, then other news of its knowledge and of
        // another town's: "why?" leads to the first, whatever was told after it.
        let news = |campaign: &mut Campaign, town: usize, cause: Option<usize>| {
            campaign.event_add(EventKind::Discovery, Some(town), &[], cause, String::new())
        };
        let learnt = news(campaign, TOWN, None);
        know_since(campaign, TOWN, Some(learnt));
        news(campaign, TOWN, None);
        news(campaign, TOWN + 1, None);
        assert_eq!(step(campaign, world), FishStep::Stalls);
        let event = campaign.events.last().unwrap().clone();
        assert_eq!(
            (event.kind, event.town, event.cause),
            (EventKind::Fish, Some(TOWN), Some(learnt))
        );
        assert!(event.actors.is_empty() && event.text.contains(TOWN_NAMES[TOWN]));
        assert_eq!(
            event.text,
            rules().opens.replace("{town}", TOWN_NAMES[TOWN])
        );
        assert_eq!(campaign.fish.stalls[TOWN].len(), 1);
        // A week of rest sends the fish back to the landing, not the town back a step.
        campaign.lives[ids[1]].activity = Activity::Rest;
        assert_eq!(step(campaign, world), FishStep::Stalls);
        assert!(campaign.fish.stalls[TOWN].is_empty());
        assert_eq!(told(campaign), 1);
        // Losing the technique does, and its cause is the news of that very loss (the one
        // that undoes `learnt`), not whatever the town lost or learnt beside it that day.
        know(campaign, TOWN, false);
        news(campaign, TOWN, None);
        let lost = news(campaign, TOWN, Some(learnt));
        news(campaign, TOWN, None);
        assert_eq!(step(campaign, world), FishStep::Shore);
        assert_eq!(told(campaign), 2);
        let event = campaign.events.last().unwrap().clone();
        assert_eq!((event.kind, event.cause), (EventKind::Fish, Some(lost)));
        assert_eq!(
            event.text,
            rules().closes.replace("{town}", TOWN_NAMES[TOWN])
        );
        // Learnt again, it opens on the new news.
        campaign.lives[ids[1]].activity = Activity::Work;
        let again = news(campaign, TOWN, Some(lost));
        know_since(campaign, TOWN, Some(again));
        news(campaign, TOWN, None);
        assert_eq!(step(campaign, world), FishStep::Stalls);
        assert_eq!(campaign.events.last().unwrap().cause, Some(again));
        // So does losing the last trader of the rank, the town knowing as much as before: no
        // news of its knowledge tells of that.
        campaign.jobs.remove(&ids[1]);
        assert_eq!(step(campaign, world), FishStep::Shore);
        assert_eq!(told(campaign), 4);
        let event = campaign.events.last().unwrap().clone();
        assert_eq!((event.kind, event.cause), (EventKind::Fish, None));
        let totals = campaign.fish_totals();
        assert_eq!((totals.opened, totals.closed), (2, 2));
        // The other towns never moved.
        assert!((1..campaign.town_count).all(|town| campaign.fish_step(town) == FishStep::Shore));
    });
}

#[test]
fn stalls_buy_in_turn_what_their_home_can_pay_and_no_more_than_they_sold() {
    let mut world = game(3);
    with(&mut world, |campaign, world| {
        let ids = grown(campaign, world, TOWN, 4);
        let homes: Vec<usize> = ids.iter().map(|&id| campaign.lives[id].household).collect();
        let mut apart = homes.clone();
        apart.sort_unstable();
        apart.dedup();
        assert_eq!(apart.len(), 4, "four homes");
        hire(campaign, world, &ids[..1], "fisher", 1, 0);
        hire(campaign, world, &ids[1..], "trade", rules().stall_rank, 0);
        // The first stall is the highest rank's, then the most skilled's.
        campaign.jobs.get_mut(&ids[3]).unwrap().rank = rules().stall_rank + 1;
        campaign.jobs.get_mut(&ids[2]).unwrap().skill = 9;
        know(campaign, TOWN, true);
        let price = campaign.fish_price_now(TOWN);
        let wholesale = Campaign::wholesale_price(price);
        assert_eq!(wholesale, price * rules().wholesale_percent / 100);
        assert!(wholesale >= 1 && wholesale < price);
        // A stall buys with what its home has over its bread of today. One home has two lots
        // and a half over it, one is a coin short of a lot; the last sold thirty lots yesterday.
        let bread = [1, 2].map(|at| campaign.bread_cost(homes[at]));
        assert!(bread.iter().all(|&bread| bread > wholesale));
        let coins = [
            1_000,
            bread[0] + wholesale - 1,
            bread[1] + wholesale * 5 / 2,
            1_000_000,
        ];
        for (&home, coins) in homes.iter().zip(coins) {
            campaign.homes[home].coins = coins;
        }
        campaign.fish.sold.insert(ids[3], 300);
        let catch = 20_000;
        morning(campaign, world, TOWN, catch);
        let eaten: u32 = campaign.homes[homes[0]]
            .members
            .iter()
            .map(|&id| campaign.rations[id])
            .sum();
        let stock = |campaign: &Campaign, keeper: usize| {
            let stalls = &campaign.fish.stalls[TOWN];
            stalls
                .iter()
                .find(|stall| stall.keeper == keeper)
                .unwrap()
                .stock
        };
        let cap = 300 * rules().cap_percent as u32 / 100 + rules().cap_floor as u32 * 10;
        assert_eq!(
            [
                stock(campaign, ids[1]),
                stock(campaign, ids[2]),
                stock(campaign, ids[3])
            ],
            [0, 20, cap]
        );
        let bought = (20 + cap) / 10;
        let paid = u64::from(bought) * wholesale;
        assert_eq!(campaign.homes[homes[0]].coins, 1_000 + paid);
        // What is left them is their bread and less than a lot.
        assert_eq!(
            campaign.homes[homes[2]].coins,
            bread[1] + wholesale * 5 / 2 - 2 * wholesale
        );
        assert_eq!(campaign.homes[homes[1]].coins, bread[0] + wholesale - 1);
        assert_eq!(bread, [1, 2].map(|at| campaign.bread_cost(homes[at])));
        assert_eq!(
            campaign.homes[homes[3]].coins,
            1_000_000 - u64::from(cap / 10) * wholesale
        );
        let table = campaign.fish.tables[TOWN][0];
        assert_eq!((table.own, table.offer), (eaten, catch - eaten - 20 - cap));
        let deals = campaign.fish_deals(TOWN);
        assert_eq!(deals.len(), 2);
        for deal in deals {
            assert_eq!((deal.seller, deal.place), (ids[0], FishPlace::Landing));
            assert_eq!(deal.seller_home, homes[0]);
            assert_eq!(deal.coins, u64::from(deal.tenths / 10) * wholesale);
            assert!(deal.tenths % 10 == 0 && matches!(deal.buyer, Buyer::Stall(_)));
        }
        assert_eq!(campaign.fish_day(TOWN).coins, paid);
        // The stalls are in the order of their keepers, which is the order homes buy in.
        let keepers: Vec<usize> = campaign.fish.stalls[TOWN]
            .iter()
            .map(|stall| stall.keeper)
            .collect();
        assert!(keepers.windows(2).all(|pair| pair[0] < pair[1]));
        // In the evening what nobody bought is kept for tomorrow's giving, and what a stall sold
        // today is what it may buy tomorrow.
        campaign.fish.stalls[TOWN]
            .iter_mut()
            .for_each(|stall| stall.sold = 7);
        campaign.fish_evening(&[0; MAX_TOWNS]);
        let book = campaign.fish_day(TOWN);
        assert_eq!((book.kept, book.spoiled), (catch, 0));
        assert_eq!(campaign.fish.free[TOWN], catch);
        assert_eq!(campaign.fish.sold.get(&ids[3]), Some(&7));
        // The next evening, with nothing eaten, all of it is lost.
        morning(campaign, world, TOWN, 0);
        campaign.fish_evening(&[0; MAX_TOWNS]);
        let book = campaign.fish_day(TOWN);
        assert_eq!(
            (book.kept, book.spoiled, campaign.fish.free[TOWN]),
            (0, catch, 0)
        );
        // No stall sold anything that day, so each may buy ten lots, and all can pay: five lots
        // on offer go one at a time and in turn, from the highest rank, then the most skilled.
        // Two, two and one; the first stall taking all it can would be none, none and five.
        assert!(campaign.fish.sold.is_empty());
        for &home in &homes[1..] {
            campaign.homes[home].coins = 1_000_000;
        }
        morning(campaign, world, TOWN, eaten + 50);
        assert_eq!(
            [
                stock(campaign, ids[1]),
                stock(campaign, ids[2]),
                stock(campaign, ids[3])
            ],
            [10, 20, 20]
        );
        assert_eq!(campaign.fish.tables[TOWN][0].offer, 0);
        let lots: Vec<_> = campaign.fish_deals(TOWN).iter().map(sold_to).collect();
        assert_eq!(
            lots,
            [
                (Buyer::Stall(ids[3]), 20),
                (Buyer::Stall(ids[2]), 20),
                (Buyer::Stall(ids[1]), 10)
            ]
        );
    });
}

fn sold_to(deal: &FishDeal) -> (Buyer, u32) {
    (deal.buyer, deal.tenths)
}

#[test]
fn a_town_never_has_more_stalls_than_the_rule_allows() {
    let mut world = game(3);
    with(&mut world, |campaign, world| {
        let most = rules().max_stalls;
        let ids = grown(campaign, world, TOWN, most + 2);
        hire(campaign, world, &ids[..1], "fisher", 1, 0);
        hire(campaign, world, &ids[1..], "trade", rules().stall_rank, 0);
        know(campaign, TOWN, true);
        morning(campaign, world, TOWN, 400);
        assert_eq!(campaign.fish_step(TOWN), FishStep::Stalls);
        let keepers = |campaign: &Campaign| -> Vec<usize> {
            let stalls = campaign.fish.stalls[TOWN].iter();
            stalls.map(|stall| stall.keeper).collect()
        };
        // Seven traders of the rank and the same skill, six stalls: the newest waits.
        let mut traders = ids[1..].to_vec();
        traders.sort_unstable();
        assert_eq!(keepers(campaign), traders[..most]);
        // A higher rank comes first, and then it is the next newest who waits.
        campaign.jobs.get_mut(&traders[most]).unwrap().rank = rules().stall_rank + 1;
        morning(campaign, world, TOWN, 400);
        let mut kept = traders.clone();
        kept.remove(most - 1);
        assert_eq!(keepers(campaign), kept);
        // And more skill before less.
        campaign.jobs.get_mut(&traders[most - 1]).unwrap().skill = 5;
        morning(campaign, world, TOWN, 400);
        let mut kept = traders.clone();
        kept.remove(most - 2);
        assert_eq!(keepers(campaign), kept);
    });
}

#[test]
fn without_the_layer_nothing_is_kept() {
    let off = CampaignOptions {
        fish_trade: false,
        ..CampaignOptions::GAME
    };
    let mut world = World::new_seeded_campaign(3, 1_100, Difficulty::Gentle, off);
    for _ in 0..40 {
        world.advance_day();
    }
    let campaign = world.campaign.as_ref().unwrap();
    assert!(!campaign.fish_trade_enabled());
    assert_eq!(campaign.fish_totals(), FishTotals::default());
    for town in 0..campaign.town_count {
        assert_eq!(campaign.fish_day(town), FishDay::default());
        assert!(campaign.fish_deals(town).is_empty() && campaign.fish_landings(town).is_empty());
        assert_eq!(campaign.fish_step(town), FishStep::Shore);
        assert!(campaign.fish_price(town) >= 1);
    }
}
