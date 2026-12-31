//! Fish with an owner (`data/world/fish_trade.json`, option `fish_trade`) in whole islands: coin only
//! changes hands, the books of the fish add up every day, a save plays back, off it leaves no
//! trace and without the land ladders it does nothing. What a boat, a stall and a meal do is
//! tested in `campaign/fish_trade`.
use strata_sim::campaign::{Buyer, CampaignOptions, Difficulty, EventKind, FishPlace, FishStep};
use strata_sim::demo_world::World;
use strata_sim::replay;

const DAYS: u32 = 336;
const MONTH: u32 = 28;
const ON: CampaignOptions = CampaignOptions {
    fish_trade: true,
    ..CampaignOptions::GAME
};
/// The game as it was before the rule was switched on in it (2026-12-31).
const OFF: CampaignOptions = CampaignOptions {
    fish_trade: false,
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
fn it_is_on_in_the_game_and_in_all_and_can_be_left_out() {
    const { assert!(CampaignOptions::GAME.fish_trade && CampaignOptions::ALL.fish_trade) };
    assert!(ON.has("fish_trade") && CampaignOptions::GAME.has("fish_trade"));
    assert!(!OFF.has("fish_trade"));
    let world = game(3, 0, CampaignOptions::GAME);
    assert!(world.campaign().unwrap().fish_trade_enabled());
    assert!(!game(3, 0, OFF).campaign().unwrap().fish_trade_enabled());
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
    // Homes move to another town, and people to another home, at the end of a month's last day,
    // after the fish was sold: where they live is only asked on the other days.
    let settled = !campaign.day().is_multiple_of(MONTH);
    let mut sales = [0; 3];
    for (town, kept) in kept.iter_mut().enumerate() {
        let book = campaign.fish_day(town);
        let report = campaign.food_report(town).unwrap();
        let eaten = book.own + book.bought + book.given;
        assert_eq!(
            book.caught + *kept + book.arrived,
            eaten + book.kept + book.spoiled + book.sent,
            "day {}, town {town}: {book:?}",
            campaign.day()
        );
        assert!(campaign.fish_road_enabled() || (book.arrived, book.sent) == (0, 0));
        assert_eq!(book.caught, report.fish_caught);
        assert_eq!(eaten, report.fish_served);
        *kept = book.kept;
        // What the boats landed is the whole catch, or there were none and it was shared.
        let landed: u32 = campaign.fish_landings(town).iter().map(|boat| boat.1).sum();
        assert!(landed == book.caught || landed == 0);
        for &(boat, _) in campaign.fish_landings(town) {
            assert!(!settled || world.person(boat).town == town);
        }
        let price = campaign.fish_price(town);
        let wholesale = (price * 70 / 100).max(1);
        let (mut coins, mut bought, mut sent) = (0, 0, 0);
        for deal in campaign.fish_deals(town) {
            let home = |id: usize| campaign.life(id).unwrap().household;
            let town_of = |home: usize| campaign.household(home).unwrap().town;
            assert!(!settled || town_of(deal.seller_home) == town);
            assert!(!settled || home(deal.seller) == deal.seller_home);
            assert!(deal.tenths > 0 && deal.coins > 0);
            coins += deal.coins;
            match (deal.buyer, deal.place) {
                (Buyer::Home(buyer), place) => {
                    assert_ne!(buyer, deal.seller_home);
                    assert!(!settled || town_of(buyer) == town);
                    assert_eq!(deal.coins, (u64::from(deal.tenths) * price).div_ceil(10));
                    bought += deal.tenths;
                    let stall = place != FishPlace::Landing;
                    assert!(!stall || place == FishPlace::Stall(deal.seller));
                    sales[usize::from(stall)] += 1;
                }
                (Buyer::Stall(keeper), place) => {
                    assert!(!settled || home(keeper) != deal.seller_home);
                    assert_eq!(place, FishPlace::Landing);
                    assert_eq!(deal.tenths % 10, 0);
                    assert_eq!(deal.coins, u64::from(deal.tenths / 10) * wholesale);
                    assert!(campaign.fish_step(town) >= FishStep::Stalls);
                    sales[2] += 1;
                }
                // A stallholder of another town of the island, who pays what anybody pays here
                // and carries whole lots away (`fish_road`).
                (Buyer::Visitor(carrier), place) => {
                    assert!(campaign.fish_road_enabled());
                    assert_eq!(place, FishPlace::Landing);
                    let from = world.person(carrier).town;
                    assert!(!settled || from != town);
                    assert_eq!(campaign.island(from), campaign.island(town));
                    assert_eq!(deal.tenths % 10, 0);
                    assert_eq!(deal.coins, u64::from(deal.tenths / 10) * price);
                    sent += deal.tenths;
                }
            }
        }
        assert_eq!((coins, bought, sent), (book.coins, book.bought, book.sent));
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
    // Some of what was given is the shared catch of a day without boats, and some yesterday's.
    assert!(totals.own > 0 && totals.shared > 0 && totals.spoiled > 0);
    assert!(totals.given > totals.shared);
}

/// An island lived until its towns keep stalls: the traders buy at the landing and sell on the
/// plaza, and the books still add up.
#[test]
fn a_town_that_learns_to_weigh_sells_its_fish_at_the_stalls() {
    let mut world = game(2, 0, ON);
    let coins = world.campaign().unwrap().total_coins();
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
    // With the stalls buying and selling too, no coin was made or lost.
    assert_eq!(campaign.total_coins(), coins);
    let totals = campaign.fish_totals();
    assert!(totals.at_stalls > 0 && totals.at_stalls <= totals.wholesale);
    assert!(totals.to_stalls > 0);
    // Each change of step was told once, of its town and of nobody. A town's first is an
    // opening, and then they take turns. The cause of an opening is news of that town's
    // knowledge; a town that went back to the shore has such a cause when it lost the technique
    // and none when it lost its last trader of the rank. The rule takes the town's latest news:
    // which technique that news tells of is not asserted here.
    let told: Vec<_> = campaign
        .events()
        .filter(|event| event.kind == EventKind::Fish)
        .collect();
    assert_eq!(told.len() as u32, totals.opened + totals.closed);
    let mut steps = vec![0_u32; world.town_count()];
    let mut since = vec![None; world.town_count()];
    let mut opened = 0;
    for event in &told {
        assert!(event.actors.is_empty());
        let town = event.town.expect("a step is a town's");
        let opening = steps[town].is_multiple_of(2);
        steps[town] += 1;
        opened += u32::from(opening);
        let cause = event.cause.map(|cause| campaign.event(cause).unwrap());
        assert!(cause.is_some() || !opening, "an opening has its cause");
        if let Some(cause) = cause {
            assert_eq!((cause.kind, cause.town), (EventKind::Discovery, event.town));
            assert!(cause.id < event.id);
            // The very news of the weights: learning them opens the stalls, and what shuts
            // them is the loss that undoes that learning, whatever else was told that day.
            assert!(cause.text.contains("pesas y medidas"), "{}", cause.text);
            if opening {
                assert!(cause.text.contains("domina"), "{}", cause.text);
                since[town] = Some(cause.id);
            } else {
                assert!(cause.text.contains("pierde"), "{}", cause.text);
                assert_eq!(cause.cause, since[town]);
            }
        }
    }
    assert_eq!(opened, totals.opened);
    assert!(opened > 0);
    let towns = 0..world.town_count();
    let at_stalls = towns.filter(|&town| campaign.fish_step(town) == FishStep::Stalls);
    assert_eq!(at_stalls.count() as u32, totals.opened - totals.closed);
}

/// With the rule off nothing of it is kept or told, and with it on the island is another one.
/// That an off game is byte for byte the game is held by the frozen saves
/// (`tests/save_fixtures.rs`).
#[test]
fn off_it_leaves_no_trace_and_on_it_changes_the_island() {
    let plain = game(9, 2 * DAYS, OFF);
    let with = game(9, 2 * DAYS, ON);
    let campaign = plain.campaign().unwrap();
    assert_eq!(campaign.fish_totals(), Default::default());
    assert!(campaign.events().all(|event| event.kind != EventKind::Fish));
    assert_ne!(replay::state_digest(&plain), replay::state_digest(&with));
}

/// The boats are of the fisher ladder, one of the land ladders: an island without them has
/// nobody to own the catch, so the rule is not on there and the island lives as one that never
/// asked for it, even after its towns learn what the stalls need.
#[test]
fn without_the_land_ladders_the_rule_does_nothing() {
    // No land ladders, so no office ladders, which need them, nor the lore both give.
    const BARE: CampaignOptions = CampaignOptions {
        fish_trade: false,
        land: false,
        offices: false,
        lore: false,
        ..CampaignOptions::GAME
    };
    const ASKED: CampaignOptions = CampaignOptions {
        fish_trade: true,
        ..BARE
    };
    const YEARS: u32 = 40;
    let lived =
        [BARE, ASKED].map(|options| std::thread::spawn(move || game(9, YEARS * DAYS, options)));
    let [bare, asked] = lived.map(|island| island.join().unwrap());
    let campaign = asked.campaign().unwrap();
    assert!(!campaign.fish_trade_enabled());
    let weighs = |town: usize| campaign.techniques(town).contains(&"trade.weights");
    assert!(
        (0..asked.town_count()).any(weighs),
        "no town came to weigh: the stalls were never possible"
    );
    assert_eq!(campaign.fish_totals(), Default::default());
    assert!(campaign.events().all(|event| event.kind != EventKind::Fish));
    for town in 0..asked.town_count() {
        assert_eq!(campaign.fish_step(town), FishStep::Shore);
        assert_eq!(campaign.fish_day(town), Default::default());
        assert!(campaign.fish_deals(town).is_empty() && campaign.fish_landings(town).is_empty());
    }
    assert_eq!(replay::state_digest(&asked), replay::state_digest(&bare));
    // Its save does not say the rule is on, so it loads as the game it is.
    assert_eq!(replay::encode(&asked), replay::encode(&bare));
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
    for (options, on) in [(ON, true), (OFF, false)] {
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
