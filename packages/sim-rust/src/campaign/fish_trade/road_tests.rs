//! One morning of the road (`road.rs`): who goes, where, for how much, and what becomes of the
//! fish the next day. Whole islands over the years are in `tests/fish_road.rs`.
use super::tests::{game, grown, hire, with};
use super::*;

/// Where fish is dear and the stallholders live, and the town of the island they walk to.
const HOME: usize = 0;
const LANDING: usize = 1;

/// `traders` stallholders at home (the first the better), with coin to spare and the accounts;
/// one boat at the landing; bread at these prices in the two towns. Returns the stallholders,
/// the boat and what the boat's home eats of its own in a day.
fn towns(
    campaign: &mut Campaign,
    world: &World,
    traders: usize,
    bread: [u32; 2],
) -> (Vec<usize>, usize, u32) {
    campaign.fish.road.on = true;
    let keepers = grown(campaign, world, HOME, traders);
    hire(campaign, world, &keepers, "trade", rules().stall_rank, 0);
    campaign.jobs.get_mut(&keepers[0]).unwrap().skill = 9;
    let boat = grown(campaign, world, LANDING, 1)[0];
    hire(campaign, world, &[boat], "fisher", 1, 0);
    let ids = discoveries::technique_ids();
    for id in rules().stall_techniques.iter().chain(road::techniques()) {
        let index = ids.iter().position(|known| known == id).unwrap();
        campaign.discovery.as_mut().unwrap().held[index][HOME] = Some(0);
    }
    campaign.fish.step[HOME] = FishStep::Stalls;
    campaign.markets[HOME].price = bread[0];
    campaign.markets[LANDING].price = bread[1];
    for &keeper in &keepers {
        campaign.homes[campaign.lives[keeper].household].coins = 100_000;
    }
    let members = &campaign.homes[campaign.lives[boat].household].members;
    let eaten = members.iter().map(|&id| campaign.rations[id]).sum();
    (keepers, boat, eaten)
}

/// A morning in which the landing's boat brings `caught` tenths.
fn morning(campaign: &mut Campaign, world: &mut World, caught: u32) {
    let mut catch = [0; MAX_TOWNS];
    catch[LANDING] = caught;
    campaign.fish_morning(world, &mut catch);
}

#[test]
fn where_fish_is_dear_the_least_stallholder_walks_to_the_cheap_landing() {
    let mut world = game(3);
    with(&mut world, |campaign, world| {
        // Bread at 20 and 10: fish at 16 and 8.
        let (keepers, boat, eaten) = towns(campaign, world, 2, [20, 10]);
        let [far, near] = [HOME, LANDING].map(|town| campaign.fish_price_now(town));
        assert_eq!((far, near), (16, 8));
        let homes = [keepers[1], boat].map(|id| campaign.lives[id].household);
        let before = homes.map(|home| campaign.homes[home].coins);
        let all = campaign.total_coins();
        morning(campaign, world, eaten + 1_000);
        // A load of twenty rations, at the landing's price, of the hundred the boat offered.
        let trip = FishTrip {
            carrier: keepers[1],
            home: homes[0],
            town: HOME,
            to: LANDING,
            tenths: 200,
            coins: 160,
        };
        assert_eq!(campaign.fish_trips(HOME), [trip]);
        assert!(campaign.fish_trips(LANDING).is_empty());
        let after = homes.map(|home| campaign.homes[home].coins);
        assert_eq!(after, [before[0] - 160, before[1] + 160]);
        assert_eq!(campaign.total_coins(), all);
        let book = campaign.fish_day(LANDING);
        assert_eq!((book.sent, book.coins), (200, 160));
        assert_eq!(campaign.fish.tables[LANDING][0].offer, 800);
        let deal = FishDeal {
            seller: boat,
            seller_home: homes[1],
            buyer: Buyer::Visitor(keepers[1]),
            tenths: 200,
            coins: 160,
            place: FishPlace::Landing,
        };
        assert_eq!(campaign.fish_deals(LANDING), [deal]);
        // The town says it has taken up the road; whoever went keeps no stall today.
        assert_eq!(campaign.fish_step(HOME), FishStep::Road);
        assert_eq!(campaign.fish_road_totals().opened, 1);
        let last = campaign.events.last().unwrap();
        assert_eq!((last.kind, last.town), (EventKind::Fish, Some(HOME)));
        assert!(last.text.contains(TOWN_NAMES[LANDING]) && last.cause == Some(0));
        let stalls = &campaign.fish.stalls[HOME];
        assert!(stalls.iter().all(|stall| stall.keeper != keepers[1]));
    });
}

#[test]
fn nobody_walks_when_it_is_not_dear_enough_at_home() {
    let mut world = game(3);
    with(&mut world, |campaign, world| {
        // Bread at 16 and 13: fish at 12 and 10, a fifth dearer and no more.
        let (_, _, eaten) = towns(campaign, world, 2, [16, 13]);
        let [far, near] = [HOME, LANDING].map(|town| campaign.fish_price_now(town));
        assert_eq!((far, near), (12, 10));
        morning(campaign, world, eaten + 1_000);
        assert!(campaign.fish_trips(HOME).is_empty());
        assert_eq!(campaign.fish_step(HOME), FishStep::Stalls);
        assert_eq!(campaign.fish_day(LANDING).sent, 0);
        // At 13 against 10 it is.
        campaign.markets[HOME].price = 17;
        assert_eq!(campaign.fish_price_now(HOME), 13);
        morning(campaign, world, eaten + 1_000);
        assert_eq!(campaign.fish_trips(HOME).len(), 1);
    });
}

#[test]
fn an_only_stallholder_stays_at_the_stall() {
    let mut world = game(3);
    with(&mut world, |campaign, world| {
        let (_, _, eaten) = towns(campaign, world, 1, [20, 10]);
        morning(campaign, world, eaten + 1_000);
        assert!(campaign.fish_trips(HOME).is_empty());
        assert_eq!(campaign.fish_road_totals(), FishRoadTotals::default());
    });
}

#[test]
fn nobody_fetches_fish_from_a_town_at_war_with_theirs() {
    let mut world = game(3);
    with(&mut world, |campaign, world| {
        let (_, _, eaten) = towns(campaign, world, 2, [20, 10]);
        campaign.wars.push(War {
            attacker: LANDING,
            defender: HOME,
            since_day: 0,
            rounds: 0,
            momentum: 0,
            exhaustion: 0,
            event: 0,
        });
        morning(campaign, world, eaten + 1_000);
        assert!(campaign.fish_trips(HOME).is_empty());
        campaign.wars.clear();
        morning(campaign, world, eaten + 1_000);
        assert_eq!(campaign.fish_trips(HOME).len(), 1);
    });
}

#[test]
fn visitors_take_half_of_the_whole_rations_offered_and_never_walk_for_under_five() {
    let mut world = game(3);
    with(&mut world, |campaign, world| {
        let (_, _, eaten) = towns(campaign, world, 2, [20, 10]);
        // Nine whole rations and a half on the table: four for visitors, and nobody goes.
        morning(campaign, world, eaten + 95);
        assert!(campaign.fish_trips(HOME).is_empty());
        // Thirty: fifteen go, and fifteen stay for the landing's own people.
        morning(campaign, world, eaten + 300);
        let trips = campaign.fish_trips(HOME);
        assert_eq!((trips.len(), trips[0].tenths), (1, 150));
        assert_eq!(campaign.fish.tables[LANDING][0].offer, 150);
        assert_eq!(campaign.fish_road_totals().empty, 0);
    });
}

#[test]
fn nobody_walks_without_the_coin_for_five_rations_over_their_bread() {
    let mut world = game(3);
    with(&mut world, |campaign, world| {
        let (keepers, _, eaten) = towns(campaign, world, 2, [20, 10]);
        let home = campaign.lives[keepers[1]].household;
        let bread = campaign.bread_cost(home);
        campaign.homes[home].coins = bread + 5 * 8 - 1;
        morning(campaign, world, eaten + 1_000);
        assert!(campaign.fish_trips(HOME).is_empty());
        // With seven rations' worth over the bread, seven it is.
        campaign.homes[home].coins = bread + 7 * 8 + 3;
        morning(campaign, world, eaten + 1_000);
        assert_eq!(campaign.fish_trips(HOME)[0].tenths, 70);
        assert_eq!(campaign.homes[home].coins, bread + 3);
    });
}

/// The day after: the fish is on the stall of whoever brought it, sold before anything else
/// there, and what is left that evening is lost.
#[test]
fn what_came_by_road_is_sold_the_next_day_and_lost_if_it_is_not() {
    let mut world = game(3);
    with(&mut world, |campaign, world| {
        let (keepers, _, eaten) = towns(campaign, world, 2, [20, 10]);
        morning(campaign, world, eaten + 1_000);
        campaign.fish_evening(&[0; MAX_TOWNS]);
        assert_eq!(
            campaign.fish_day(HOME).kept,
            0,
            "it is not the town's to give away"
        );
        // No boat lands anywhere the next day: the stall is set up all the same.
        morning(campaign, world, 0);
        assert_eq!(campaign.fish_day(HOME).arrived, 200);
        assert_eq!(campaign.fish_brought(HOME), [(keepers[1], LANDING, 200)]);
        assert!(campaign.fish_trips(HOME).is_empty());
        // (The other stallholder has a stall too, with nothing on it: no boat landed.)
        let stall = |campaign: &Campaign| {
            let mut stalls = campaign.fish.stalls[HOME].iter();
            *stalls.find(|stall| stall.keeper == keepers[1]).unwrap()
        };
        assert_eq!((stall(campaign).stock, stall(campaign).old), (200, 200));
        // A home of the town buys a ration there, at its own town's price.
        let buyer = campaign.lives[keepers[0]].household;
        let seller = campaign.lives[keepers[1]].household;
        let had = [buyer, seller].map(|home| campaign.homes[home].coins);
        assert!(campaign
            .fish
            .serve(&mut campaign.homes, buyer, 10, (20, 20)));
        let has = [buyer, seller].map(|home| campaign.homes[home].coins);
        assert_eq!(has, [had[0] - 16, had[1] + 16]);
        let stall = stall(campaign);
        assert_eq!((stall.stock, stall.old, stall.sold), (190, 190, 10));
        campaign.fish_evening(&[0; MAX_TOWNS]);
        let book = campaign.fish_day(HOME);
        assert_eq!((book.bought, book.kept, book.spoiled), (10, 0, 190));
        assert_eq!(book.arrived, book.bought + book.spoiled);
        let totals = campaign.fish_road_totals();
        assert_eq!(
            (totals.carried, totals.spoiled, totals.given),
            (200, 190, 0)
        );
    });
}

#[test]
fn fish_from_the_road_is_given_away_when_whoever_brought_it_keeps_no_stall() {
    let mut world = game(3);
    with(&mut world, |campaign, world| {
        let (keepers, _, eaten) = towns(campaign, world, 2, [20, 10]);
        morning(campaign, world, eaten + 1_000);
        campaign.fish_evening(&[0; MAX_TOWNS]);
        // A week of rest begins.
        campaign.lives[keepers[1]].activity = Activity::Rest;
        morning(campaign, world, 0);
        assert_eq!(campaign.fish_day(HOME).arrived, 200);
        assert!(campaign.fish_brought(HOME).is_empty());
        assert!(campaign.fish.stalls[HOME].is_empty());
        assert_eq!(campaign.fish.free[HOME], 200);
        assert_eq!(campaign.fish_road_totals().given, 200);
        // Nobody took it: lost that evening, and the books of the day close.
        campaign.fish_evening(&[0; MAX_TOWNS]);
        let book = campaign.fish_day(HOME);
        assert_eq!((book.arrived, book.spoiled, book.kept), (200, 200, 0));
    });
}

#[test]
fn a_town_back_at_the_shore_has_left_the_road_and_says_so() {
    let mut world = game(3);
    with(&mut world, |campaign, world| {
        let (_, _, eaten) = towns(campaign, world, 2, [20, 10]);
        morning(campaign, world, eaten + 1_000);
        assert_eq!(campaign.fish_step(HOME), FishStep::Road);
        // It loses what the stalls need.
        let ids = discoveries::technique_ids();
        for id in &rules().stall_techniques {
            let index = ids.iter().position(|known| known == id).unwrap();
            campaign.discovery.as_mut().unwrap().held[index][HOME] = None;
        }
        let told = campaign.events.len();
        morning(campaign, world, eaten + 1_000);
        assert_eq!(campaign.fish_step(HOME), FishStep::Shore);
        assert!(campaign.fish_trips(HOME).is_empty());
        let totals = campaign.fish_road_totals();
        assert_eq!((totals.opened, totals.closed), (1, 1));
        // Two things are told: the stalls closing, and the road with them.
        let news: Vec<&Event> = campaign.events[told..].iter().collect();
        assert_eq!(news.len(), 2);
        assert!(news.iter().all(|event| event.kind == EventKind::Fish));
        assert!(news[1].text.contains("por el camino"));
        assert_eq!(news[1].cause, Some(news[0].id));
    });
}
