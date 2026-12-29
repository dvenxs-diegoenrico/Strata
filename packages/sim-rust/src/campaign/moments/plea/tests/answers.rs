//! What each answer does, and when none can be given.
use super::*;

#[test]
fn every_answer_keeps_the_coin() {
    let base = case();
    let total = base.campaign().total_coins();
    let amount = base.amount();
    let [poor, rich] = base.coins();
    let [theirs, own] = base.regard();
    for (option, moved, thinks, standing) in [
        (GIVE, amount, 20, [2, 2]),
        (LEND, amount, 0, [0, 0]),
        (REFUSE, 0, -8, [0, 0]),
    ] {
        let mut case = base.clone();
        let before = case.campaign().standing(case.asked);
        let dice = format!("{:?}", case.world.rng);
        case.answer(option).unwrap();
        assert_eq!(case.coins(), [poor + moved, rich - moved], "{option}");
        assert_eq!(case.campaign().total_coins(), total);
        assert_eq!(case.regard(), [theirs + thinks, own], "{option}");
        let now = case.campaign().standing(case.asked);
        assert_eq!(
            now,
            [before[0] + standing[0], before[1] + standing[1]],
            "{option}"
        );
        let owes = case.campaign().obligation(case.asker).is_some();
        assert_eq!(owes, option == LEND);
        assert_eq!(
            format!("{:?}", case.world.rng),
            dice,
            "an answer throws nothing"
        );
        assert_eq!(case.last().actors[..], [case.asked, case.asker]);
        assert!(case.campaign().moments.waiting.is_empty());
    }
}

#[test]
fn the_amount_is_a_week_of_the_askers_bread() {
    let case = case();
    let campaign = case.campaign();
    let day = campaign.day_cost(case.homes[0], &case.world);
    assert_eq!(case.amount(), 7 * day);
}

/// Whoever cannot spare the week is asked for the whole days they can, and for no less than two.
#[test]
fn whoever_has_less_is_asked_for_less() {
    let eve = eve();
    let day = eve.campaign().day_cost(eve.homes[0], &eve.world);
    for (coins, days, told) in [
        (14 * day, Some(7), "el pan de una semana."),
        (14 * day - 1, Some(6), "el pan de 6 días."),
        (4 * day, Some(2), "el pan de 2 días."),
        (4 * day - 1, None, ""),
    ] {
        let mut case = eve.clone();
        let rich = case.homes[1];
        case.edit().homes[rich].coins = coins;
        case.month(MONTH);
        assert_eq!(case.asked_times(), u32::from(days.is_some()));
        let Some(days) = days else { continue };
        assert_eq!(case.amount(), days * day);
        let card = case.world.moment(case.asked).unwrap();
        assert!(card.situation.contains(told), "{}", card.situation);
        assert!(!card.situation.contains('{'), "{}", card.situation);
        case.answer(GIVE).unwrap();
        assert_eq!(case.coins()[1], coins - days * day);
    }
    // At first it was a week or nothing.
    let mut case = eve;
    let rich = case.homes[1];
    case.edit().homes[rich].coins = 14 * day - 1;
    case.edit().surprise_level = 0;
    case.month(MONTH);
    assert_eq!(case.asked_times(), 0);
}

#[test]
fn coin_spent_since_blocks_giving() {
    let base = case();
    let amount = base.amount();
    let rich = base.homes[1];
    let regard = base.regard();
    for (coins, blocked) in [
        (amount, None),
        (amount - 1, Some("En casa no hay tantas monedas.")),
    ] {
        let mut case = base.clone();
        case.edit().homes[rich].coins = coins;
        let card = case.world.moment(case.asked).unwrap();
        assert_eq!(card.options[GIVE].blocked, blocked);
        assert_eq!(card.options[LEND].blocked, blocked);
        assert_eq!(card.options[REFUSE].blocked, None);
        let Some(reason) = blocked else { continue };
        for option in [GIVE, LEND] {
            let before = state(&case.world, case.asked);
            let events = case.campaign().events.len();
            assert_eq!(case.answer(option), Err(reason));
            assert_eq!(state(&case.world, case.asked), before);
            assert_eq!(case.campaign().events.len(), events);
            assert_eq!(case.regard(), regard);
            // Character would have done it, and refuses instead.
            let mut alone = case.clone();
            alone.edit().moments.waiting[0].usual = option;
            alone.world.answer(alone.asked, None).unwrap();
            assert_eq!(state(&alone.world, case.asked), before);
            assert_eq!(alone.regard()[0], regard[0] - 8);
        }
        case.answer(REFUSE).unwrap();
    }
}

/// Whoever left, came to live here or died: no coin moves and nobody holds it against anybody.
#[test]
fn the_asker_dies_and_no_coin_moves() {
    type Change = fn(&mut Campaign, &mut World, &Case);
    let changes: [(&str, Change); 5] = [
        ("the asker dies", |campaign, world, case| {
            campaign.die(world, case.asker, DeathCause::Accident, None);
        }),
        ("the asker leaves town", |_, world, case| {
            world.people[case.asker].town = (world.people[case.asker].town + 1) % 5;
        }),
        ("the asker moves in", |campaign, _, case| {
            campaign.move_home(case.asker, case.homes[1]);
        }),
        ("the one asked dies", |campaign, world, case| {
            campaign.die(world, case.asked, DeathCause::Accident, None);
        }),
        ("the one asked moves out", |campaign, _, case| {
            let new = campaign.new_home(campaign.homes[case.homes[1]].town);
            campaign.move_home(case.asked, new);
        }),
    ];
    let base = case();
    for (name, change) in changes {
        for silent in [false, true] {
            let mut case = base.clone();
            case.edit().moments.waiting[0].usual = GIVE;
            case.with(|campaign, world| change(campaign, world, &base));
            let before = state(&case.world, case.asked);
            let events = case.campaign().events.len();
            let regard = case.regard();
            assert!(case.world.moment(case.asked).is_none(), "{name}");
            if silent {
                case.with(|campaign, world| campaign.settle_moments(world));
                assert!(case.campaign().moments.waiting.is_empty());
            } else {
                assert!(case.answer(GIVE).is_err(), "{name}");
            }
            assert_eq!(state(&case.world, case.asked), before, "{name}");
            assert_eq!(case.campaign().events.len(), events, "{name}");
            assert_eq!(case.regard(), regard, "{name}");
            // The home was asked all the same.
            let until = case.campaign().moments.asked_until.get(&base.homes[1]);
            assert_eq!(until, Some(&(MONTH + 84)));
        }
    }
}

#[test]
fn what_is_told_hangs_from_the_hunger() {
    let base = case();
    let (asker, town) = (base.asker, base.world.people[base.asker].town);
    // The event of an old hunger stays noted when the person eats again.
    let old = 0;
    let cause = |hunger: u8, days: u32, short: bool| {
        let mut case = base.clone();
        let text = String::new();
        let campaign = case.edit();
        let mut event = |kind| campaign.event_add(kind, Some(town), &[], None, text.clone());
        let shortage = event(EventKind::Shortage);
        let own = event(EventKind::Hunger);
        campaign.events[own].day = campaign.day - days;
        campaign.shortage_causes[town] = short.then_some(shortage);
        let climate = campaign.weather_causes[town].unwrap();
        for id in campaign.homes[base.homes[0]].members.clone() {
            campaign.lives[id].hunger = 10;
            campaign.lives[id].hunger_cause = Some(old);
        }
        campaign.events[old].day = 0;
        let life = &mut campaign.lives[asker];
        (life.hunger, life.hunger_cause) = (hunger, Some(own));
        case.answer(GIVE).unwrap();
        let cause = case.last().cause;
        [own, shortage, climate].map(|event| cause == Some(event))
    };
    // Hungry enough now, or not long after it was told.
    assert_eq!(cause(40, 28, true), [true, false, false]);
    assert_eq!(cause(20, 5, true), [true, false, false]);
    // An old one explains nothing: the town's shortage does, or the year's harvest.
    assert_eq!(cause(20, 28, true), [false, true, false]);
    assert_eq!(cause(20, 28, false), [false, false, true]);
}

#[test]
fn no_later_fall_is_explained_by_an_answer() {
    for option in [GIVE, LEND, REFUSE] {
        let mut case = case();
        case.answer(option).unwrap();
        let event = case.campaign().events.len() - 1;
        assert!(case.campaign().moments.harmless(event), "{option}");
    }
}
