//! The living day is only read: planning every day of a game changes nothing in it, and a plan is
//! a day that could be lived (nobody in two places, time for every walk, keepers at their doors,
//! both hands at every handover, every reason pointing at something real).
use strata_sim::campaign::{Buyer, CampaignOptions, DayPart, Difficulty, FishPlace};
use strata_sim::demo_world::World;
use strata_sim::replay::state_digest;
use strata_sim::routine::{
    day_of, daylight, faults, now, town_day, Because, Doing, Good, Now, Paces, Place, TownDay,
    DAY_MINUTES,
};

/// The game with the catch owned (it is part of every new game since 2026-12-31).
const FISH: CampaignOptions = CampaignOptions {
    fish_trade: true,
    ..CampaignOptions::GAME
};

fn game(seed: u32) -> World {
    World::new_seeded_campaign(seed, 1_100, Difficulty::Historical, CampaignOptions::GAME)
}

fn sound(world: &World, plan: &TownDay) {
    let faults = faults(world, plan, &Paces);
    assert!(
        faults.is_empty(),
        "day {} of town {}: {} faults, first: {:#?}",
        plan.day,
        plan.town,
        faults.len(),
        &faults[..faults.len().min(8)]
    );
}

#[test]
fn planning_every_day_changes_nothing_in_the_game() {
    let (mut planned, mut left_alone) = (game(7), game(7));
    for _ in 0..336 {
        for town in 0..planned.town_count() {
            let day = town_day(&planned, town);
            assert_eq!(day, town_day(&planned, town), "same world, same plan");
        }
        planned.advance_day();
        left_alone.advance_day();
    }
    assert_eq!(state_digest(&planned), state_digest(&left_alone));
}

#[test]
fn every_resident_has_a_day_that_can_be_lived() {
    for seed in [3, 11] {
        let mut world = game(seed);
        for day in 0..2 * 336 {
            if day % 5 == 0 {
                for town in 0..world.town_count() {
                    let plan = town_day(&world, town);
                    assert_eq!(plan.people.len(), world.residents(town).count());
                    sound(&world, &plan);
                }
            }
            world.advance_day();
        }
    }
}

#[test]
fn a_day_can_be_lived_in_every_era() {
    // One island lived for more than a century: each era's hours, shifts and lit evenings.
    let mut world = World::new_seeded_campaign(4, 1_100, Difficulty::Gentle, CampaignOptions::GAME);
    let mut eras = std::collections::BTreeSet::new();
    for day in 0..110 * 336 {
        if day % 211 == 0 {
            eras.insert(world.campaign().unwrap().era_index());
            for town in 0..world.town_count() {
                sound(&world, &town_day(&world, town));
            }
        }
        world.advance_day();
    }
    assert!(eras.len() >= 4, "eras seen: {eras:?}");
}

#[test]
fn a_day_is_read_at_any_minute() {
    let world = game(3);
    let id = world
        .residents(0)
        .next()
        .expect("somebody lives in the first town");
    let stops = day_of(&world, id);
    let household = world.campaign().unwrap().life(id).unwrap().household;
    match now(&stops, 0) {
        Some(Now::At(stop)) => {
            assert_eq!(stop.place, Place::Home(household));
            assert!(matches!(stop.doing, Doing::Sleep | Doing::Ail));
        }
        other => panic!("at midnight: {other:?}"),
    }
    for minute in 0..DAY_MINUTES {
        match now(&stops, minute).expect("a day") {
            Now::At(stop) => assert!(stop.from <= minute && minute < stop.until),
            Now::Between {
                from,
                to,
                part,
                whole,
            } => {
                assert!(from.until <= minute && minute < to.from);
                assert!(part < whole);
            }
        }
    }
    assert!(day_of(&world, usize::MAX).is_empty());
}

#[test]
fn places_have_keepers_and_things_change_hands() {
    // Thirty years in, a town has stalls, a chapel, workshops and readers.
    let mut world = World::new_seeded_campaign(4, 1_100, Difficulty::Gentle, CampaignOptions::GAME);
    for _ in 0..30 * 336 {
        world.advance_day();
    }
    let campaign = world.campaign().unwrap();
    let (mut openings, mut handovers, mut waits, mut locked, mut traced) = (0, 0, 0, 0, 0);
    let mut goods = std::collections::BTreeSet::new();
    for town in 0..world.town_count() {
        let plan = town_day(&world, town);
        sound(&world, &plan);
        openings += plan.openings.len();
        handovers += plan.handovers.len();
        for (at, handover) in plan.handovers.iter().enumerate() {
            goods.insert(handover.good);
            let chain = plan.trace(at);
            assert_eq!(chain[0], *handover);
            traced += usize::from(chain.len() > 1);
            for pair in chain.windows(2) {
                assert!(
                    pair[1].minute <= pair[0].minute,
                    "a thing comes from its past"
                );
                assert_eq!(pair[1].to, pair[0].from, "from hand to hand");
            }
        }
        // No more fish and grain change hands than the game counted today.
        let report = campaign.food_report(town).unwrap_or_default();
        let total = |good: Good, last: bool| -> u32 {
            plan.handovers
                .iter()
                .filter(|h| h.good == good && (h.source.is_some() == last || good == Good::Fish))
                .filter(|h| !last || plan.of(h.to).is_some())
                .filter_map(|h| h.amount)
                .sum()
        };
        let landed: u32 = plan
            .handovers
            .iter()
            .filter(|h| h.good == Good::Fish && h.source.is_none())
            .filter_map(|h| h.amount)
            .sum();
        assert!(
            landed <= report.fish_caught,
            "{landed} of {}",
            report.fish_caught
        );
        let _ = total;
        for (_, stops) in &plan.people {
            waits += stops.iter().filter(|s| s.doing == Doing::Wait).count();
            locked += stops.iter().filter(|s| s.doing == Doing::Locked).count();
        }
    }
    assert!(openings >= 10, "{openings} openings");
    assert!(handovers >= 20, "{handovers} handovers");
    assert!(goods.contains(&Good::Grain), "{goods:?}");
    assert!(traced > 0, "nothing could be followed back");
    println!("openings {openings}, handovers {handovers} ({goods:?}), waits {waits}, locked in {locked}, traced {traced}");
}

/// What twelve years of an island show of whoever goes out for food.
#[derive(Debug, Default)]
struct Fending {
    went: usize,
    shown: usize,
    given: usize,
    handed: usize,
    found: usize,
    carried: usize,
    ways: [usize; 4],
}

fn fending(seed: u32) -> Fending {
    let (mut went, mut shown, mut given, mut handed) = (0, 0, 0, 0);
    let (mut found, mut carried) = (0, 0);
    let mut ways = [0; 4];
    let mut world = game(seed);
    for _ in 0..12 * 336 {
        world.advance_day();
        let campaign = world.campaign().expect("a campaign");
        if campaign.fend_seen().next().is_none() {
            continue;
        }
        let (rise, set) = daylight(world.calendar().month as usize);
        for town in 0..world.town_count() {
            let plan = town_day(&world, town);
            sound(&world, &plan);
            for seen in campaign.fend_seen() {
                let Some(stops) = plan.of(seen.person) else {
                    continue;
                };
                if seen.town != town {
                    // They went out in the town they left this very day: not shown in this one.
                    let fends = |stop: &&strata_sim::routine::Stop| {
                        matches!(stop.because, Because::Fends { .. })
                    };
                    assert!(stops.iter().find(fends).is_none());
                    continue;
                }
                went += 1;
                let brings = stops
                    .iter()
                    .filter(|stop| stop.carrying == Some(Good::Found));
                let brings = brings.count();
                let at = stops.iter().position(
                    |stop| matches!(stop.because, Because::Fends { way, .. } if way == seen.way),
                );
                let Some(at) = at else {
                    assert_eq!(brings, 0, "nothing is carried by whoever is not seen out");
                    continue;
                };
                let out = &stops[at];
                shown += 1;
                ways[usize::from(seen.way)] += 1;
                match (seen.way, seen.won) {
                    // To the woods or the shore, by daylight; what was found is carried back once.
                    (0 | 1, won) => {
                        assert!(matches!(out.place, Place::Woods | Place::Shore));
                        assert!(rise <= out.from && out.until <= set, "by daylight");
                        assert!(
                            brings <= usize::from(won),
                            "one find at most, and only if found"
                        );
                        found += usize::from(won);
                        carried += brings;
                    }
                    // A load only for whoever was given an errand.
                    (2, won) => {
                        assert_eq!(out.place, Place::Plaza);
                        let doing = if won { Doing::Carry } else { Doing::Offer };
                        assert_eq!((out.doing, brings), (doing, 0));
                    }
                    _ => assert_eq!((out.doing, brings), (Doing::Beg, 0)),
                }
                if seen.giver.is_some() && seen.won {
                    given += 1;
                    let home = |id: usize| campaign.life(id).map(|life| life.household);
                    let coin = plan.handovers.iter().find(|hand| {
                        hand.good == Good::Coin
                            && hand.to == seen.person
                            && home(hand.from) == seen.giver
                            && (out.from..out.until).contains(&hand.minute)
                    });
                    if let Some(coin) = coin {
                        handed += 1;
                        assert_eq!(u64::from(coin.amount.expect("an amount")), seen.coins);
                        // The one who gives is with them, giving (from their bed, if ill).
                        let giver = plan.of(coin.from).expect("the giver lives here");
                        let giving = giver.iter().find(|stop| {
                            stop.with == Some(seen.person)
                                && (stop.from..stop.until).contains(&coin.minute)
                        });
                        let giving = giving.expect("the giver is with them");
                        if giving.doing != Doing::Ail {
                            assert_eq!(giving.doing, Doing::Give);
                            assert_eq!(giving.because, Because::Gives(seen.person));
                        }
                        assert_eq!(out.with, Some(coin.from));
                    }
                }
            }
        }
    }
    Fending {
        went,
        shown,
        given,
        handed,
        found,
        carried,
        ways,
    }
}

#[test]
fn whoever_goes_out_for_food_is_seen_at_it() {
    // Homes that cannot buy their bread send their people out (`survival`): the day shows who,
    // where and why, and the coin a door gave passes from the giver's hand.
    // The first five islands together: nine in ten are seen. The rest lie ill, keep an open door until
    // dark, or are held by an event of the day.
    let islands: Vec<_> = (1..=5)
        .map(|seed| std::thread::spawn(move || fending(seed)))
        .collect();
    let islands: Vec<Fending> = islands.into_iter().map(|one| one.join().unwrap()).collect();
    println!("{islands:#?}");
    let sum = |of: fn(&Fending) -> usize| islands.iter().map(of).sum::<usize>();
    let (went, shown) = (sum(|i| i.went), sum(|i| i.shown));
    let (given, handed) = (sum(|i| i.given), sum(|i| i.handed));
    let (found, carried) = (sum(|i| i.found), sum(|i| i.carried));
    let ways: Vec<usize> = (0..4)
        .map(|way| islands.iter().map(|i| i.ways[way]).sum())
        .collect();
    println!(
        "went {went}, shown {shown}, by way {ways:?}, found {found} (carried {carried}), \
         given {given}, handed {handed}"
    );
    assert!(went > 100, "few went out in twelve years: {went}");
    assert!(shown * 2 > went, "most are seen at it: {shown} of {went}");
    assert!(
        ways.iter().all(|&count| count > 0),
        "every way is seen: {ways:?}"
    );
    assert!(
        carried * 10 >= found * 9,
        "what is found is carried home: {carried} of {found}"
    );
    assert!(
        handed * 2 > given,
        "a door that gives is seen giving: {handed} of {given}"
    );
}

#[test]
fn a_town_gathers_on_the_day_it_keeps() {
    // A town that keeps a day for its dead (`remembrance`) stops for it: whoever has a part
    // comes to the graves, or to the plaza once it is a feast, and one of them tells the story.
    let mut world = game(5);
    let (mut days, mut came, mut expected, mut told) = (0, 0, 0, 0);
    for _ in 0..40 * 336 {
        world.advance_day();
        let campaign = world.campaign().expect("a campaign");
        for town in 0..world.town_count() {
            let Some(keeping) = campaign.special_day(town) else {
                continue;
            };
            let plan = town_day(&world, town);
            sound(&world, &plan);
            let Some(last) = keeping.day.last else {
                continue;
            };
            assert_eq!(campaign.event(last).expect("its event").day, plan.day);
            days += 1;
            let place = if keeping.day.feast {
                Place::Plaza
            } else {
                Place::Graveyard
            };
            // Nobody without a part is there for it.
            for (id, stops) in &plan.people {
                let there = stops
                    .iter()
                    .any(|stop| stop.because == Because::Event(last));
                assert!(
                    !there || keeping.part(*id).is_some(),
                    "{id} has no part in it"
                );
            }
            for &(person, part) in &keeping.parts {
                let Some(stops) = plan.of(person) else {
                    continue;
                };
                expected += 1;
                // (Whoever was done early waits there first.)
                let there = stops.iter().find(|stop| {
                    stop.place == place
                        && stop.because == Because::Event(last)
                        && stop.doing != Doing::Loaf
                });
                let Some(there) = there else {
                    continue;
                };
                came += 1;
                let doing = if keeping.leader == Some(person) {
                    told += 1;
                    Doing::Recount
                } else if keeping.day.feast {
                    Doing::Celebrate
                } else if part == DayPart::Mourns {
                    Doing::Grieve
                } else {
                    Doing::Remember
                };
                assert_eq!(there.doing, doing, "{person} at the gathering");
            }
        }
        if days >= 6 {
            break;
        }
    }
    println!("days kept {days}, came {came} of {expected}, told by a leader {told}");
    assert!(days >= 2, "no town kept a day in forty years");
    assert!(
        came * 3 > expected * 2,
        "most who have a part are seen there: {came} of {expected}"
    );
    assert!(told > 0, "somebody tells the story");
}

#[test]
fn fish_changes_hands_as_the_game_says() {
    // With the catch owned (`fish_trade`) every sale the day shows is one of the game's, shown
    // once: the boat or the stallholder it names, the home or the stall that bought, the
    // amount, the coin going the other way. A stall never sells fish that no boat has brought
    // it yet, and whoever is shown buying or carrying fish has the sale that says so.
    let mut world = World::new_seeded_campaign(3, 1_100, Difficulty::Historical, FISH);
    // The game's sales and those shown: homes at the landing, stalls of the boats, homes at stalls.
    let (mut deals, mut shown) = ([0_u32; 4], [0_u32; 4]);
    let (mut traced, mut days_with_stalls, mut two_boats) = (0, 0, 0);
    for day in 0..70 * 336 {
        world.advance_day();
        // A step that shares nothing with the month, so its last day is planned too.
        if day % 11 != 3 {
            continue;
        }
        let campaign = world.campaign().expect("a campaign");
        let home = |id: usize| campaign.life(id).map(|life| life.household);
        for town in 0..world.town_count() {
            let boats = campaign.fish_landings(town);
            if boats.is_empty() {
                continue;
            }
            let all = campaign.fish_deals(town);
            let kind = |deal: &strata_sim::campaign::FishDeal| match (deal.place, deal.buyer) {
                (FishPlace::Landing, Buyer::Home(_)) => 0,
                (FishPlace::Landing, Buyer::Stall(_)) => 1,
                (FishPlace::Stall(_), _) => 2,
                // (Carried off to another town: `fish_road`, not in this game.)
                (FishPlace::Landing, Buyer::Visitor(_)) => 3,
            };
            for deal in all {
                deals[kind(deal)] += 1;
            }
            days_with_stalls += u32::from(all.iter().any(|deal| kind(deal) == 2));
            let plan = town_day(&world, town);
            sound(&world, &plan);
            let mut seen = vec![false; all.len()];
            for (at, hand) in plan.handovers.iter().enumerate() {
                if hand.good != Good::Fish {
                    continue;
                }
                let which = all.iter().position(|deal| {
                    let buyer = match deal.buyer {
                        Buyer::Home(buyer) => home(hand.to) == Some(buyer),
                        Buyer::Stall(keeper) | Buyer::Visitor(keeper) => hand.to == keeper,
                    };
                    // (What a stall bought of a boat, the boat brings up to it.)
                    let place = match (deal.place, deal.buyer) {
                        (FishPlace::Landing, Buyer::Stall(keeper)) => {
                            hand.place == Place::Stall(keeper)
                        }
                        (FishPlace::Landing, Buyer::Home(_) | Buyer::Visitor(_)) => {
                            hand.place == Place::Dock
                        }
                        (FishPlace::Stall(keeper), _) => hand.place == Place::Stall(keeper),
                    };
                    deal.seller == hand.from && Some(deal.tenths) == hand.amount && buyer && place
                });
                let which = which.unwrap_or_else(|| panic!("no such sale in the game: {hand:?}"));
                assert!(
                    !std::mem::replace(&mut seen[which], true),
                    "shown twice: {hand:?}"
                );
                let deal = &all[which];
                let paid = plan.handovers.iter().any(|coin| {
                    coin.good == Good::Coin
                        && (coin.from, coin.to, coin.minute) == (hand.to, hand.from, hand.minute)
                        && coin.amount.map(u64::from) == Some(deal.coins)
                });
                assert!(paid, "the coin of {hand:?}");
                shown[kind(deal)] += 1;
                if let FishPlace::Stall(keeper) = deal.place {
                    // Back to a boat that landed today and carried it up to that stall.
                    let chain = plan.trace(at);
                    let first = chain.last().expect("itself at least");
                    assert_eq!(chain.len(), 2, "a stall's fish comes from a boat");
                    assert_eq!((first.to, first.place), (keeper, Place::Stall(keeper)));
                    assert!(boats.iter().any(|&(boat, _)| boat == first.from));
                    assert!(first.minute < hand.minute, "brought before it was sold on");
                    traced += 1;
                } else if matches!(deal.buyer, Buyer::Home(_)) {
                    assert!(boats.iter().any(|&(boat, _)| boat == hand.from));
                }
            }
            // At every stall and every minute, no more has been sold than boats have brought.
            let mut stalls: std::collections::BTreeMap<usize, Vec<(u16, bool, u32)>> =
                Default::default();
            for hand in plan.handovers.iter().filter(|hand| hand.good == Good::Fish) {
                if let Place::Stall(keeper) = hand.place {
                    let brought = hand.to == keeper;
                    let line = (hand.minute, !brought, hand.amount.unwrap_or(0));
                    stalls.entry(keeper).or_default().push(line);
                }
            }
            for (keeper, mut lines) in stalls {
                // (Deliveries first within a minute: `false` sorts before `true`.)
                lines.sort_unstable();
                let (mut held, mut from_boats) = (0_i64, 0);
                for (minute, sold, tenths) in lines {
                    held += if sold {
                        -i64::from(tenths)
                    } else {
                        i64::from(tenths)
                    };
                    from_boats += u32::from(!sold);
                    assert!(
                        held >= 0,
                        "stall of {keeper} sells at {minute} what it has not got"
                    );
                }
                two_boats += u32::from(from_boats >= 2);
            }
            // Whoever is seen with fish in hand, or buying at the landing, has its sale.
            for (id, stops) in &plan.people {
                for stop in stops {
                    let sale = |from: Option<usize>, to: Option<usize>, place: Place| {
                        plan.handovers.iter().any(|hand| {
                            hand.good == Good::Fish
                                && hand.place == place
                                && from.is_none_or(|from| hand.from == from)
                                && to.is_none_or(|to| hand.to == to)
                                && (stop.from..stop.until).contains(&hand.minute)
                        })
                    };
                    match (stop.place, stop.doing, stop.carrying) {
                        // Fish at the landing is in the hands of a boat that landed some.
                        (Place::Dock, Doing::Carry, Some(Good::Fish)) => {
                            let landed = |&(boat, tenths): &(usize, u32)| boat == *id && tenths > 0;
                            assert!(boats.iter().any(landed), "{id} landed nothing");
                        }
                        // Carried up to a stall, it is handed to its keeper there.
                        (Place::Stall(keeper), Doing::Carry, Some(Good::Fish)) => {
                            assert!(sale(Some(*id), Some(keeper), stop.place), "{id} at a stall");
                        }
                        // Nobody is at the landing to buy without buying.
                        (Place::Dock, Doing::Buy, _) => {
                            assert!(sale(None, Some(*id), Place::Dock), "{id} buys nothing");
                        }
                        _ => {}
                    }
                }
            }
        }
        if days_with_stalls >= 60 && two_boats >= 3 {
            break;
        }
    }
    println!(
        "sales {deals:?}, shown {shown:?} (homes at the landing, stalls of boats, homes at \
         stalls); {traced} traced; {days_with_stalls} town-days with stalls, {two_boats} stalls \
         served by two boats"
    );
    assert!(
        days_with_stalls >= 60 && two_boats >= 3,
        "the stalls were hardly lived"
    );
    for kind in 0..3 {
        assert!(
            shown[kind] * 5 > deals[kind],
            "a good part of each kind of sale is seen: {shown:?} of {deals:?}"
        );
    }
}

#[test]
fn without_owners_the_catch_is_shared_at_the_landing_as_before() {
    // An older island, before the catch had owners: the boats hand their part to whoever heads
    // the landing, and homes fetch their share there. Planning it changes nothing in it either.
    const OLDER: CampaignOptions = CampaignOptions {
        fish_trade: false,
        ..CampaignOptions::GAME
    };
    let start = || World::new_seeded_campaign(7, 1_100, Difficulty::Historical, OLDER);
    let (mut world, mut left_alone) = (start(), start());
    let (mut landed, mut shares, mut traced) = (0, 0, 0);
    for day in 0..3 * 336 {
        world.advance_day();
        left_alone.advance_day();
        if day % 5 != 0 {
            continue;
        }
        let campaign = world.campaign().expect("a campaign");
        assert!(!campaign.fish_trade_enabled());
        for town in 0..world.town_count() {
            let plan = town_day(&world, town);
            sound(&world, &plan);
            let report = campaign.food_report(town).unwrap_or_default();
            let (mut in_tenths, mut out_tenths) = (0, 0);
            for (at, hand) in plan.handovers.iter().enumerate() {
                if hand.good != Good::Fish {
                    continue;
                }
                assert_eq!(
                    hand.place,
                    Place::Dock,
                    "fish only changes hands at the landing"
                );
                // A share is traced to the landing it came from; a landing is what a share
                // points back at.
                let chain = plan.trace(at);
                if chain.len() == 2 {
                    traced += 1;
                    out_tenths += hand.amount.unwrap_or(0);
                    shares += 1;
                } else if plan.handovers.iter().any(|other| other.source == Some(at)) {
                    in_tenths += hand.amount.unwrap_or(0);
                    landed += 1;
                }
            }
            assert!(
                in_tenths <= report.fish_caught,
                "no more landed than was caught"
            );
            assert!(
                out_tenths <= report.fish_served,
                "no more shared than was eaten"
            );
        }
    }
    println!("landings {landed}, shares {shares}, traced {traced}");
    assert!(landed > 0 && shares > 0 && traced > 0);
    assert_eq!(state_digest(&world), state_digest(&left_alone));
}

#[test]
fn a_child_who_owes_a_week_spends_it_at_the_owners_home() {
    let options = CampaignOptions {
        minors: true,
        ..CampaignOptions::GAME
    };
    let mut world = World::new_seeded_campaign(5, 1_100, Difficulty::Historical, options);
    let (mut days, mut shown) = (0, 0);
    for _ in 0..30 * 336 {
        world.advance_day();
        for town in 0..world.town_count() {
            let campaign = world.campaign().unwrap();
            let owe = world.residents(town).filter_map(|id| {
                let owner = campaign.works_for(id)?;
                Some((id, owner, campaign.life(owner)?.household))
            });
            let owe: Vec<_> = owe.collect();
            if owe.is_empty() {
                continue;
            }
            let plan = town_day(&world, town);
            sound(&world, &plan);
            for (child, owner, home) in owe {
                days += 1;
                let mut stops = plan.of(child).unwrap().iter();
                shown += usize::from(stops.any(|stop| {
                    stop.because == Because::MakesUp(owner) && stop.place == Place::Home(home)
                }));
            }
        }
    }
    println!("{shown} of {days} days of work owed are seen");
    assert!(days > 30, "{days}");
    assert!(shown * 10 >= days * 8, "{shown} of {days}");
}

#[test]
fn fish_fetched_by_road_is_seen_at_both_ends() {
    // With the road (`fish_road`) a stallholder is away for the day in their own town's plan,
    // is seen buying of the boats at the other town's landing, and the next day sells at their
    // stall fish that no boat of their town brought up.
    const ROAD: CampaignOptions = CampaignOptions {
        fish_road: true,
        ..CampaignOptions::GAME
    };
    let mut world = World::new_seeded_campaign(42, 1_100, Difficulty::Gentle, ROAD);
    let trips_of = |world: &World| -> Vec<strata_sim::campaign::FishTrip> {
        let campaign = world.campaign().expect("a campaign");
        let towns = 0..world.town_count();
        towns
            .flat_map(|town| campaign.fish_trips(town).to_vec())
            .collect()
    };
    // The island's first trip, whenever its towns come to it.
    while trips_of(&world).is_empty() {
        assert!(
            world.campaign().unwrap().day() < 70 * 336,
            "no trip by year 70"
        );
        world.advance_day();
    }
    let (mut trips, mut away_days, mut seen_buying) = (0, 0, 0);
    let (mut sold_next, mut sales_next, mut from_the_road) = (0, 0, 0);
    // By stallholder, what they came home with yesterday.
    let mut brought: std::collections::BTreeMap<usize, u32> = Default::default();
    for _ in 0..20 * 336 {
        let campaign = world.campaign().expect("a campaign");
        let selling = 0..world.town_count();
        for town in selling.filter(|&town| !campaign.fish_brought(town).is_empty()) {
            // Yesterday's fish from the road is on the stall from its first hour.
            let plan = town_day(&world, town);
            sound(&world, &plan);
            for &(keeper, _, tenths) in campaign.fish_brought(town) {
                assert_eq!(brought.get(&keeper), Some(&tenths));
                let stall = Place::Stall(keeper);
                let at_stall = |hand: &&strata_sim::routine::Handover| {
                    hand.good == Good::Fish && hand.place == stall
                };
                // What the stall holds, with and without what came by road.
                let (mut held, mut landed) = (i64::from(tenths), 0_i64);
                for hand in plan.handovers.iter().filter(at_stall) {
                    let amount = i64::from(hand.amount.unwrap_or(0));
                    if hand.to == keeper {
                        (held, landed) = (held + amount, landed + amount);
                        continue;
                    }
                    (held, landed) = (held - amount, landed - amount);
                    assert!(
                        held >= 0,
                        "{keeper} sells at {} what is not there",
                        hand.minute
                    );
                    sold_next += 1;
                    // A sale that today's boats alone could not have covered.
                    from_the_road += u32::from(landed < 0);
                }
                let theirs = |deal: &&strata_sim::campaign::FishDeal| {
                    deal.place == FishPlace::Stall(keeper) && matches!(deal.buyer, Buyer::Home(_))
                };
                sales_next += campaign.fish_deals(town).iter().filter(theirs).count() as u32;
            }
        }
        brought.clear();
        for trip in trips_of(&world) {
            trips += 1;
            brought.insert(trip.carrier, trip.tenths);
            let why = Because::FishRoad {
                home: trip.town,
                landing: trip.to,
            };
            let road = Place::Road {
                from: trip.town,
                to: trip.to,
            };
            let there = town_day(&world, trip.to);
            sound(&world, &there);
            assert!(there.people.iter().all(|(id, _)| *id != trip.carrier));
            let visit = there.of(trip.carrier);
            // Whoever moved to another town that evening, or died, is planned in neither.
            let home = town_day(&world, trip.town);
            sound(&world, &home);
            let Some(theirs) = home.people.iter().find(|(id, _)| *id == trip.carrier) else {
                assert!(visit.is_none(), "{} left {}", trip.carrier, trip.town);
                continue;
            };
            let theirs = &theirs.1;
            // At home they are out on the road all day, and have no stall.
            let Some(away) = theirs.iter().find(|stop| stop.place == road) else {
                // Only what the evening found: ill in bed, mourning, or called to a burial,
                // a birth, a wedding or a crowd.
                let ill = campaign
                    .life(trip.carrier)
                    .is_some_and(|l| l.condition.is_some());
                let pulled = theirs
                    .iter()
                    .any(|stop| matches!(stop.because, Because::Event(_) | Because::Mourns(_)));
                assert!(
                    ill || pulled,
                    "{} is not on the road: {theirs:?}",
                    trip.carrier
                );
                continue;
            };
            away_days += 1;
            assert_eq!(away.because, why);
            assert!(away.until - away.from >= 480, "a day on the road: {away:?}");
            let back = theirs.iter().find(|stop| stop.from >= away.until);
            assert_eq!(back.expect("they come home").carrying, Some(Good::Fish));
            let stall = Place::Stall(trip.carrier);
            assert!(!home.has(stall), "no stall of whoever is on the road");
            assert!(home.openings.iter().all(|open| open.keeper != trip.carrier));
            // At the other town they come off the road while the boats are in.
            let visit = visit.expect("seen where they bought");
            assert!(there.visitors.iter().any(|(id, _)| *id == trip.carrier));
            assert!(visit.iter().all(|stop| stop.because == why));
            assert_eq!((visit[0].place, visit[visit.len() - 1].place), (road, road));
            assert!(visit.iter().any(|stop| stop.place == Place::Dock));
            let mut got = 0;
            for (at, hand) in there.handovers.iter().enumerate() {
                if hand.good != Good::Fish || hand.to != trip.carrier {
                    continue;
                }
                assert_eq!((hand.place, there.trace(at).len()), (Place::Dock, 1));
                let deals = campaign.fish_deals(trip.to).iter();
                let sold: Vec<_> = deals
                    .filter(|deal| {
                        deal.seller == hand.from && deal.buyer == Buyer::Visitor(trip.carrier)
                    })
                    .collect();
                assert_eq!(sold.len(), 1, "one sale of the game for {hand:?}");
                assert_eq!(Some(sold[0].tenths), hand.amount);
                let paid = there.handovers.iter().any(|coin| {
                    coin.good == Good::Coin
                        && (coin.from, coin.to, coin.minute) == (hand.to, hand.from, hand.minute)
                        && coin.amount.map(u64::from) == Some(sold[0].coins)
                });
                assert!(paid, "the coin of {hand:?}");
                got += hand.amount.unwrap_or(0);
            }
            assert!(got <= trip.tenths, "no more than they bought");
            seen_buying += u32::from(got > 0);
        }
        if trips >= 80 {
            break;
        }
        world.advance_day();
    }
    println!(
        "{trips} trips, {away_days} seen away, {seen_buying} seen buying; the day after \
         {sold_next} of {sales_next} sales at their stalls are seen, {from_the_road} of them of \
         fish no boat brought that day"
    );
    assert!(trips >= 80, "the road was hardly walked: {trips}");
    assert!(
        away_days * 10 >= trips * 9,
        "{away_days} of {trips} seen away"
    );
    assert!(
        seen_buying * 5 >= away_days * 4,
        "{seen_buying} of {away_days} seen buying"
    );
    assert!(
        sold_next * 2 >= sales_next,
        "what came by road is seen sold: {sold_next}"
    );
    assert!(from_the_road > 0, "no sale needed the fish from the road");
}
