//! Fish with an owner (`data/world/fish_trade.json`, option `fish_trade`) in whole islands: coin only
//! changes hands, the books of the fish add up every day, a save plays back, and without the rule
//! nothing changes. What a boat, a stall and a meal do is tested in `campaign/fish_trade`.
use strata_sim::campaign::{Buyer, CampaignOptions, Difficulty, EventKind, FishPlace, FishStep};
use strata_sim::demo_world::World;
use strata_sim::replay;

const DAYS: u32 = 336;
const MONTH: u32 = 28;
const ON: CampaignOptions = CampaignOptions {
    fish_trade: true,
    ..CampaignOptions::GAME
};

fn game(seed: u32, days: u32, options: CampaignOptions) -> World {
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
    for _ in 0..days {
        world.advance_day();
    }
    world
}

#[test]
fn it_starts_off_out_of_the_game_and_out_of_all() {
    const { assert!(!CampaignOptions::GAME.fish_trade && !CampaignOptions::ALL.fish_trade) };
    assert!(ON.has("fish_trade") && !CampaignOptions::GAME.has("fish_trade"));
    let world = game(3, 0, CampaignOptions::GAME);
    assert!(!world.campaign().unwrap().fish_trade_enabled());
    assert!(game(3, 0, ON).campaign().unwrap().fish_trade_enabled());
}

/// No coin is made or lost: what a home pays for fish another home gets.
#[test]
fn coin_only_changes_hands() {
    let islands = [2, 5, 11].map(|seed| {
        std::thread::spawn(move || {
            let mut world = game(seed, 0, ON);
            let coins = world.campaign().unwrap().total_coins();
            for day in 1..=3 * DAYS {
                world.advance_day();
                if day % MONTH == 0 {
                    let now = world.campaign().unwrap().total_coins();
                    assert_eq!(now, coins, "island {seed}, day {day}");
                }
            }
            let totals = world.campaign().unwrap().fish_totals();
            assert!(totals.to_boats > 0, "island {seed}: nobody paid for fish");
            totals.bought
        })
    });
    for island in islands {
        assert!(island.join().unwrap() > 0);
    }
}

/// What a day's books and sales must hold in every town; `kept` is what each town kept the night
/// before. Returns the sales to homes at the landing and at the stalls, and those to the stalls.
fn check_day(world: &World, kept: &mut [u32]) -> [usize; 3] {
    let campaign = world.campaign().unwrap();
    let mut sales = [0; 3];
    for (town, kept) in kept.iter_mut().enumerate() {
        let book = campaign.fish_day(town);
        let report = campaign.food_report(town).unwrap();
        let eaten = book.own + book.bought + book.given;
        assert_eq!(
            book.caught + *kept,
            eaten + book.kept + book.spoiled,
            "day {}, town {town}: {book:?}",
            campaign.day()
        );
        assert_eq!(book.caught, report.fish_caught);
        assert_eq!(eaten, report.fish_served);
        *kept = book.kept;
        // What the boats landed is the whole catch, or there were none and it was shared.
        let landed: u32 = campaign.fish_landings(town).iter().map(|boat| boat.1).sum();
        assert!(landed == book.caught || landed == 0);
        for &(boat, _) in campaign.fish_landings(town) {
            assert_eq!(world.person(boat).town, town);
        }
        let price = campaign.fish_price(town);
        let wholesale = (price * 70 / 100).max(1);
        let (mut coins, mut bought) = (0, 0);
        for deal in campaign.fish_deals(town) {
            let home = |id: usize| campaign.life(id).unwrap().household;
            assert_eq!(campaign.household(home(deal.seller)).unwrap().town, town);
            assert!(deal.tenths > 0 && deal.coins > 0);
            coins += deal.coins;
            match (deal.buyer, deal.place) {
                (Buyer::Home(buyer), place) => {
                    assert_ne!(buyer, home(deal.seller));
                    assert_eq!(campaign.household(buyer).unwrap().town, town);
                    assert_eq!(deal.coins, (u64::from(deal.tenths) * price).div_ceil(10));
                    bought += deal.tenths;
                    let stall = place != FishPlace::Landing;
                    assert!(!stall || place == FishPlace::Stall(deal.seller));
                    sales[usize::from(stall)] += 1;
                }
                (Buyer::Stall(keeper), place) => {
                    assert_ne!(home(keeper), home(deal.seller));
                    assert_eq!(place, FishPlace::Landing);
                    assert_eq!(deal.tenths % 10, 0);
                    assert_eq!(deal.coins, u64::from(deal.tenths / 10) * wholesale);
                    assert_eq!(campaign.fish_step(town), FishStep::Stalls);
                    sales[2] += 1;
                }
            }
        }
        assert_eq!((coins, bought), (book.coins, book.bought));
    }
    sales
}

/// Every fish landed is eaten at home, bought, given, kept for tomorrow or lost, in every town
/// and every day; and every sale is between two homes of the town, at the day's price.
#[test]
fn the_books_of_the_fish_add_up_every_day_in_every_town() {
    let mut world = game(7, 0, ON);
    let mut kept = vec![0; world.town_count()];
    let (mut sum, mut sales, mut boats) = ([0_u64; 5], 0, 0);
    for _ in 0..2 * DAYS {
        world.advance_day();
        sales += check_day(&world, &mut kept)[0];
        let campaign = world.campaign().unwrap();
        for town in 0..world.town_count() {
            let book = campaign.fish_day(town);
            let parts = [book.caught, book.own, book.bought, book.given, book.spoiled];
            for (total, part) in sum.iter_mut().zip(parts) {
                *total += u64::from(part);
            }
            boats += campaign.fish_landings(town).len();
        }
    }
    let totals = world.campaign().unwrap().fish_totals();
    assert_eq!(
        sum,
        [
            totals.caught,
            totals.own,
            totals.bought,
            totals.given,
            totals.spoiled
        ]
    );
    let waiting: u64 = kept.iter().map(|&kept| u64::from(kept)).sum();
    assert_eq!(
        totals.caught,
        totals.own + totals.bought + totals.given + totals.spoiled + waiting
    );
    assert!(
        sales > 1_000 && boats > 1_000,
        "{sales} sales, {boats} boats"
    );
    assert!(totals.own > 0 && totals.given > totals.shared && totals.spoiled > 0);
}

/// An island lived until its towns keep stalls: the traders buy at the landing and sell on the
/// plaza, and the books still add up.
#[test]
fn a_town_that_learns_to_weigh_sells_its_fish_at_the_stalls() {
    let mut world = game(2, 0, ON);
    let mut kept = vec![0; world.town_count()];
    let mut sales = [0; 3];
    let stalls = |world: &World| world.campaign().unwrap().fish_totals().opened;
    while world.month() < 60 * 12 && (stalls(&world) == 0 || sales[1] < 2_000) {
        world.advance_day();
        let day = check_day(&world, &mut kept);
        if stalls(&world) == 0 {
            assert_eq!(day[1] + day[2], 0, "a stall before any town keeps them");
        }
        for (sum, part) in sales.iter_mut().zip(day) {
            *sum += part;
        }
    }
    assert!(sales[1] >= 2_000 && sales[2] > 0, "{sales:?}");
    let campaign = world.campaign().unwrap();
    let totals = campaign.fish_totals();
    assert!(totals.at_stalls > 0 && totals.at_stalls <= totals.wholesale);
    assert!(totals.to_stalls > 0);
    // Each change of step was told once, of its town and of nobody.
    let told: Vec<_> = campaign
        .events()
        .filter(|event| event.kind == EventKind::Fish)
        .collect();
    assert_eq!(told.len() as u32, totals.opened + totals.closed);
    assert!(told
        .iter()
        .all(|event| event.town.is_some() && event.actors.is_empty() && event.cause.is_none()));
    let towns = 0..world.town_count();
    let at_stalls = towns.filter(|&town| campaign.fish_step(town) == FishStep::Stalls);
    assert_eq!(at_stalls.count() as u32, totals.opened - totals.closed);
}

/// Without boats or before the first sale an island with the rule lives as one without it; and a
/// game with the rule off is the game.
#[test]
fn without_the_rule_nothing_changes() {
    let off = CampaignOptions {
        fish_trade: false,
        ..ON
    };
    assert_eq!(off, CampaignOptions::GAME);
    let (plain, with) = (game(9, 2 * DAYS, off), game(9, 2 * DAYS, ON));
    let campaign = plain.campaign().unwrap();
    assert_eq!(campaign.fish_totals(), Default::default());
    assert!(campaign.events().all(|event| event.kind != EventKind::Fish));
    assert_ne!(replay::state_digest(&plain), replay::state_digest(&with));
}

#[test]
fn two_islands_of_one_seed_are_the_same() {
    let lived = [(); 2].map(|()| std::thread::spawn(|| game(4, 4 * DAYS, ON)));
    let [one, other] = lived.map(|island| island.join().unwrap());
    assert_eq!(replay::state_digest(&one), replay::state_digest(&other));
    let [a, b] = [&one, &other].map(|world| world.campaign().unwrap());
    assert_eq!(a.fish_totals(), b.fish_totals());
    assert!(a.fish_totals().bought > 0);
    for town in 0..one.town_count() {
        assert_eq!(a.fish_deals(town), b.fish_deals(town));
        assert_eq!(a.fish_day(town), b.fish_day(town));
    }
}

#[test]
fn a_save_remembers_the_rule_and_plays_back_the_same() {
    let word = |bytes: &[u8]| u32::from_le_bytes(bytes[56..60].try_into().unwrap());
    for (options, on) in [(ON, true), (CampaignOptions::GAME, false)] {
        let world = game(5, 3 * DAYS, options);
        let bytes = replay::encode(&world);
        assert_eq!(word(&bytes) >> 23 & 1 == 1, on);
        let (back, fidelity) = replay::restore_checked(&bytes).unwrap();
        assert_eq!(fidelity, replay::Fidelity::Verified);
        let [a, b] = [&world, &back].map(|world| world.campaign().unwrap());
        assert_eq!(b.fish_trade_enabled(), on);
        assert_eq!(replay::state_digest(&back), replay::state_digest(&world));
        // What no save holds is lived again: the books, the price and the sales of the last day.
        assert_eq!(a.fish_totals(), b.fish_totals());
        assert_eq!(a.fish_totals().bought > 0, on);
        for town in 0..world.town_count() {
            assert_eq!(a.fish_day(town), b.fish_day(town));
            assert_eq!(a.fish_deals(town), b.fish_deals(town));
            assert_eq!(a.fish_landings(town), b.fish_landings(town));
            assert_eq!(a.fish_step(town), b.fish_step(town));
            assert_eq!(a.fish_price(town), b.fish_price(town));
        }
    }
}

/// A game saved and loaded goes on as the one that was never saved.
#[test]
fn loaded_in_the_middle_it_goes_on_the_same() {
    let mut world = game(6, 2 * DAYS + 3, ON);
    let mut again = replay::restore(&replay::encode(&world)).unwrap();
    for _ in 0..DAYS {
        world.advance_day();
        again.advance_day();
    }
    assert_eq!(replay::state_digest(&world), replay::state_digest(&again));
    let [a, b] = [&world, &again].map(|world| world.campaign().unwrap());
    assert_eq!(a.fish_totals(), b.fish_totals());
}
