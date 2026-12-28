//! Whose coin an answer moves, how much and when it is felt.
use super::*;

#[test]
fn hiding_caught_pays_levy_and_fine() {
    for hides in [false, true] {
        let mut case = case(hides, 1_000);
        case.until_asked(1_000);
        let due = case.levy().due;
        let town = case.levy().town;
        let coins = case.campaign().total_coins();
        let before = case.campaign().clone();
        case.answer(HIDE);
        let after = case.campaign();
        assert_eq!(case.coins(), COINS - 4 * due);
        assert_eq!(after.treasury(town), before.treasury(town) + 4 * due);
        assert_eq!(after.total_coins(), coins);
        let (was, now) = (before.justice_totals(), after.justice_totals());
        assert_eq!(now.evasions, was.evasions + 1);
        assert_eq!(now.evaders_caught, was.evaders_caught + 1);
        assert_eq!((now.fines, now.evaded), (was.fines + 3 * due, was.evaded));
        let told = case.told();
        let fine = format!("pagó {due} monedas y {} de multa", 3 * due);
        assert!(told.last().unwrap().contains(&fine), "{told:?}");
        let how = "escondió parte de sus ahorros al gravamen y se descubrió";
        assert!(told.last().unwrap().contains(how), "{told:?}");
        let last = after.events().next_back().unwrap();
        assert!(after.moments.harmless(last.id), "nobody is blamed for it");
        // Found out again under the same word, it is told too.
        for _ in 0..11 {
            case.month(1_000);
        }
        let caught = case.told().len();
        assert!(caught > 1, "{:?}", case.told());
    }
}

#[test]
fn paying_late_reaches_the_treasury() {
    let mut case = case(true, 0);
    case.until_asked(0);
    let Levy { due, town, .. } = *case.levy();
    let coins = case.campaign().total_coins();
    let before = case.campaign().clone();
    let events = before.events().count();
    case.answer(PAY);
    let after = case.campaign();
    assert_eq!(case.coins(), COINS - due);
    assert_eq!(after.treasury(town), before.treasury(town) + due);
    let levied = after.state_totals().wealth_levy - before.state_totals().wealth_levy;
    assert_eq!(levied, due);
    assert_eq!(after.total_coins(), coins);
    assert_eq!(after.justice_totals(), before.justice_totals());
    assert_eq!(after.events().count(), events, "nothing to tell");
}

/// What a town resents this month and the next, when its one home that owes a levy is asked and
/// pays late, and what it owed.
fn resented(treasury_rules: bool, street: bool) -> ([u64; 2], u64) {
    let mut case = case(true, 0);
    case.until_asked(0);
    let town = case.levy().town;
    let campaign = case.edit();
    campaign.treasury_rules = treasury_rules;
    if let About::Levy(levy) = &mut campaign.moments.waiting[0].about {
        levy.street = street;
    }
    let due = case.levy().due;
    case.answer(PAY);
    let months = [0; 2].map(|_| {
        case.with(|campaign, world| {
            // Nobody owes anything in these months.
            for home in &mut campaign.homes {
                campaign.markets[0].firm += std::mem::take(&mut home.coins);
            }
            campaign.day += MONTH;
            campaign.monthly_state(world);
            campaign.levied[town]
        })
    });
    (months, due)
}

#[test]
fn a_late_levy_is_resented_once_and_only_as_the_town_would_have() {
    for (rules, street, counts) in [
        (true, true, true),
        (true, false, false),
        (false, true, true),
        (false, false, true),
    ] {
        let (months, due) = resented(rules, street);
        assert!(due > 0);
        let first = if counts { due } else { 0 };
        assert_eq!(months, [first, 0], "{rules} {street}");
    }
}

#[test]
fn an_answer_takes_only_the_coin_that_is_left() {
    for left in [0, 1, 150] {
        for option in [PAY, HIDE] {
            let mut case = case(false, 1_000);
            case.until_asked(1_000);
            assert!(case.levy().due > 150);
            let home = case.home;
            let campaign = case.edit();
            campaign.markets[0].firm += campaign.homes[home].coins - left;
            campaign.homes[home].coins = left;
            let coins = campaign.total_coins();
            // It owes what it owed; only what an answer costs is up to what is left.
            let due = case.levy().due;
            let card = case.world.moment(case.couple[0]).unwrap();
            assert!(card.situation.contains(&format!("debe {due} monedas")));
            assert_eq!(card.options[PAY].cost, format!("−{}", card::coins(left)));
            let told = case.told().len();
            case.answer(option);
            assert_eq!(case.told().len() - told, option, "found out, and told so");
            if (left, option) == (0, HIDE) {
                let last = *case.told().last().unwrap();
                assert!(last.contains("no quedaban monedas"), "{last}");
            }
            assert_eq!(case.coins(), 0, "{option}");
            assert_eq!(case.campaign().total_coins(), coins);
        }
    }
}

#[test]
fn the_levy_is_filed_by_those_left_at_home() {
    for (usual, watch) in [(PAY, 0), (HIDE, 0), (HIDE, 1_000)] {
        for alone in [false, true] {
            let mut case = case(usual == HIDE, watch);
            case.until_asked(watch);
            let Levy { due, town, .. } = *case.levy();
            let first = case.couple[0];
            let home = case.home;
            if alone {
                // The others of the home live elsewhere already.
                case.with(|campaign, _| {
                    let rest = campaign.new_home(town);
                    let members = std::mem::replace(&mut campaign.homes[home].members, vec![first]);
                    for id in members.into_iter().filter(|&id| id != first) {
                        campaign.homes[rest].members.push(id);
                        campaign.lives[id].household = rest;
                    }
                });
            }
            let coins = case.campaign().total_coins();
            case.with(|campaign, world| campaign.die(world, first, DeathCause::Accident, None));
            assert!(case.world.moment(first).is_none());
            let left = case.coins();
            assert_eq!(left == 0, alone, "an empty home keeps no coin");
            let events = case.campaign().events().count();
            let held = case.campaign().treasury(town);
            case.with(|campaign, world| campaign.settle_moments(world));
            let taken = match (alone, usual, watch) {
                (true, ..) | (_, HIDE, 0) => 0,
                (_, PAY, _) => due,
                _ => 4 * due,
            };
            assert_eq!(case.coins(), left - taken, "{usual} {watch} {alone}");
            assert_eq!(case.campaign().treasury(town), held + taken);
            assert_eq!(case.campaign().total_coins(), coins);
            assert_eq!(case.campaign().events().count(), events);
            assert!(!case.waits() && case.campaign().moments.levy_word.is_none());
        }
    }
}

#[test]
fn whoever_moves_out_leaves_the_levy_to_the_home() {
    let mut case = case(false, 0);
    case.until_asked(0);
    let due = case.levy().due;
    let [first, partner] = case.couple;
    let home = case.home;
    case.with(|campaign, _| {
        let new = campaign.new_home(campaign.homes[home].town);
        campaign.homes[home].members.retain(|&id| id != first);
        campaign.homes[new].members.push(first);
        campaign.lives[first].household = new;
    });
    assert!(case.campaign().homes[home].members.contains(&partner));
    assert!(case.world.moment(first).is_none());
    assert!(case.world.answer(first, Some(HIDE)).is_err());
    case.with(|campaign, world| campaign.settle_moments(world));
    assert_eq!(case.coins(), COINS - due);
}

#[test]
fn a_home_that_moves_pays_the_town_it_owed() {
    let mut case = case(false, 0);
    case.until_asked(0);
    let Levy { due, town, .. } = *case.levy();
    let (home, other) = (case.home, (town + 1) % 5);
    let held = [town, other].map(|town| case.campaign().treasury(town));
    case.edit().homes[home].town = other;
    case.answer(PAY);
    let now = [town, other].map(|town| case.campaign().treasury(town));
    assert_eq!(now, [held[0] + due, held[1]]);
}

/// The evening it is asked, a home cannot spend or be counted rich for what it is about to pay.
#[test]
fn what_waits_to_be_paid_is_not_the_homes_any_more() {
    // How many other homes could found a hamlet: enough of them with this one, or without it.
    let mut hamlets = Vec::new();
    for others in 0..8 {
        let mut asked = case(false, 0);
        asked.until_asked(0);
        let home = asked.home;
        let due = 1_000_000;
        let campaign = asked.edit();
        let town = campaign.homes[home].town;
        let mut left = others;
        for id in campaign.active_homes.clone() {
            if id != home && campaign.homes[id].town == town {
                let spare = left > 0 && !campaign.homes[id].members.is_empty();
                left -= usize::from(spare);
                campaign.homes[id].coins = if spare { due } else { 0 };
            } else if id == home {
                campaign.homes[id].coins = due;
            }
        }
        match &mut campaign.moments.waiting[0].about {
            About::Levy(levy) => levy.due = due,
            other => panic!("{other:?}"),
        }
        // Nobody but this home waits for a house.
        campaign.housed = campaign.active_homes.iter().copied().collect();
        campaign.housed.remove(&home);
        campaign.crowded_months[town] = 1_000;
        asked.world.towns[town].capacity = 1;
        let mut paid = Case {
            world: asked.world.clone(),
            ..asked
        };
        paid.answer(PAY);
        let [a, b] = [&asked, &paid].map(|case| {
            let (campaign, world) = (case.campaign(), &case.world);
            let groups = campaign.grouping(world, town);
            (groups, format!("{:?}", campaign.measure(world, town)))
        });
        assert_eq!(a, b);
        let founded = [&mut asked, &mut paid].map(|case| {
            assert!(!case.with(|campaign, _| campaign.pay_for_house(town, false)));
            case.with(|campaign, world| campaign.monthly_hamlets(world));
            case.campaign().hamlets.len()
        });
        assert_eq!(founded[0], founded[1], "{others}");
        assert_eq!(asked.coins(), due, "it pays for nothing");
        hamlets.push(founded[0]);
    }
    assert!(hamlets.first() < hamlets.last(), "{hamlets:?}");
}
