//! What each answer does, and when the question is withdrawn.
use super::*;

#[test]
fn going_equals_today() {
    let base = case();
    let (home, destination) = (base.home, base.destination);
    let mut today = base.clone();
    today.edit().moments.waiting.clear();
    today.with(|campaign, world| {
        campaign.migrate(world, home, destination, 1);
        campaign.end_posts(world);
        campaign.refresh_markets(world);
    });
    let mut asked = base.clone();
    let dice = format!("{:?}", asked.world.rng);
    asked.answer(GO).unwrap();
    assert_eq!(whole(&asked), whole(&today));
    assert_eq!(format!("{:?}", asked.world.rng), dice, "no dice");
    let campaign = asked.campaign();
    assert_eq!(asked.town(home), destination);
    assert_eq!(campaign.moved.get(&home), Some(&1));
    assert_eq!(campaign.migration_totals.households, 1);
    let last = asked.last();
    assert_eq!(last.kind, RELOCATED);
    assert!(last.text.contains("la crisis lleva 3 meses"));
    assert_eq!(campaign.total_coins(), base.campaign().total_coins());
}

#[test]
fn staying_moves_nobody_and_is_told_with_the_same_cause() {
    let base = case();
    let mut gone = base.clone();
    gone.answer(GO).unwrap();
    let mut case = base.clone();
    let before = state(&case.world, case.head);
    let dice = format!("{:?}", case.world.rng);
    case.answer(STAY).unwrap();
    assert_eq!(state(&case.world, case.head), before);
    assert_eq!(case.world.towns, base.world.towns);
    assert_eq!(format!("{:?}", case.world.rng), dice, "no dice");
    let last = case.last();
    assert_eq!(
        (last.kind, last.town),
        (EventKind::Choice, Some(case.origin))
    );
    assert_eq!(
        (last.cause, &last.actors),
        (gone.last().cause, &gone.last().actors)
    );
    assert!(last.cause.is_some());
    // Nobody's later fall is blamed on it.
    for &id in &last.actors {
        assert!(!case.campaign().may_blame(id, last.id));
    }
}

#[test]
fn a_destination_that_fills_up_withdraws_it() {
    let base = case();
    let size = base.members(base.home).len();
    for (places, stands) in [(size, true), (size - 1, false)] {
        for silent in [false, true] {
            let mut case = base.clone();
            case.places(places);
            assert_eq!(case.world.moment(case.head).is_some(), stands);
            let before = whole(&case);
            if silent {
                case.with(|campaign, world| campaign.settle_moments(world));
            } else {
                let refused = (!stands).then_some("La ocasión ya pasó.");
                assert_eq!(case.answer(GO).err(), refused);
            }
            let went = case.town(case.home) == case.destination;
            assert_eq!(went, stands);
            if !stands {
                assert_eq!(whole(&case), before);
                case.with(|campaign, world| campaign.settle_moments(world));
                assert!(case.campaign().moments.stays.is_empty());
                // Next month it can be chosen again.
                case.places(size);
                case.month(2);
                assert_eq!(case.asked_times(), 2);
            }
        }
    }
}

#[test]
fn a_home_that_is_no_longer_what_it_was_is_not_moved() {
    type Change = fn(&mut Case);
    let changes: [(&str, Change); 3] = [
        ("everyone dies", |case| {
            for id in case.members(case.home) {
                case.with(|campaign, world| {
                    campaign.die(world, id, DeathCause::Accident, None);
                });
            }
        }),
        ("it has moved already", |case| {
            case.world
                .relocate_household(case.head, case.destination)
                .unwrap();
        }),
        ("the destination has a drought", |case| {
            case.world.towns[case.destination].order = Some((Decree::Drought, 9));
        }),
    ];
    let base = case();
    for usual in [GO, STAY] {
        for (name, change) in changes {
            let mut case = base.clone();
            case.edit().moments.waiting[0].usual = usual;
            change(&mut case);
            assert!(case.world.moment(case.head).is_none(), "{name}");
            let before = whole(&case);
            assert!(case.answer(GO).is_err(), "{name}");
            case.with(|campaign, world| campaign.settle_moments(world));
            assert_eq!(whole(&case), before, "{name}");
            assert!(case.campaign().moments.waiting.is_empty());
        }
    }
}

#[test]
fn those_left_do_what_character_would_when_the_one_asked_is_gone() {
    type Change = fn(&mut Case);
    let changes: [(&str, Change); 3] = [
        ("dies", |case| {
            let head = case.head;
            case.with(|campaign, world| campaign.die(world, head, DeathCause::Accident, None));
        }),
        ("moves out", |case| {
            let (head, origin) = (case.head, case.origin);
            let campaign = case.edit();
            let new = campaign.new_home(origin);
            campaign.move_home(head, new);
        }),
        ("marries out", |case| {
            let (head, origin) = (case.head, case.origin);
            for id in case.members(case.home) {
                case.world.people[id].partner = None;
            }
            let campaign = case.campaign();
            let other = campaign
                .active_homes
                .iter()
                .find(|&&home| home != case.home && campaign.homes[home].town == origin);
            let other = campaign.homes[*other.unwrap()].members[0];
            case.with(|campaign, world| campaign.marry(world, head, other, None));
        }),
    ];
    let base = case();
    for usual in [GO, STAY] {
        for (name, change) in changes {
            let mut case = base.clone();
            case.edit().moments.waiting[0].usual = usual;
            change(&mut case);
            assert!(case.world.moment(case.head).is_none(), "{name}");
            assert!(case.answer(GO).is_err(), "{name}");
            assert!(!case.members(case.home).is_empty());
            assert_eq!(case.town(case.home), case.origin, "{name}");
            case.dawn();
            let went = case.town(case.home) == case.destination;
            assert_eq!(went, usual == GO, "{name}");
            let stays = case.campaign().moments.stays.contains_key(&case.home);
            assert_eq!(stays, usual == STAY, "{name}");
        }
    }
}

#[test]
fn a_crisis_that_ends_does_not_withdraw_it() {
    let mut case = case();
    let origin = case.origin;
    case.world.towns[origin].order = None;
    case.edit().crisis[origin] = 0;
    assert!(case.world.moment(case.head).is_some());
    case.answer(GO).unwrap();
    assert_eq!(case.town(case.home), case.destination);
}

/// The player moves a home that was about to go, asked or awaited: it is counted once, even in a
/// town where hardly anybody else lives.
#[test]
fn a_home_moved_by_hand_is_no_longer_counted_as_bound() {
    for (name, mut case) in [("asked", case()), ("awaited", dawn::waiting_wedding().case)] {
        let (origin, destination) = (case.origin, case.destination);
        let size = case.members(case.home).len() as u32;
        case.world.towns[origin].population = size + 1;
        let head = case.head;
        case.world.relocate_household(head, destination).unwrap();
        let count = |town| case.campaign().headcount(&case.world, town, None);
        assert_eq!(count(origin), 1, "{name}");
        let there = case.world.towns[destination].population;
        assert_eq!(count(destination), there, "{name}");
    }
}
