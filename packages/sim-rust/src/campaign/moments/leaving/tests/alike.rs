//! The same answer from the followed life and from a resident, through the real days.
use super::*;

const STREAMS: [&str; 4] = [
    "campaign.surprises",
    "campaign.choices",
    "campaign.demography",
    "campaign.weather",
];

/// The eve with the dice of surprises ahead, so that character takes this option.
fn ahead(eve: &Case, option: usize) -> Case {
    let ahead = |skip: u32| {
        let mut case = eve.clone();
        let rng = case.world.rng.stream("campaign.surprises").unwrap();
        for _ in 0..skip {
            roll(rng, 1_000);
        }
        case
    };
    (0..400)
        .map(ahead)
        .find(|base| {
            let mut tried = base.clone();
            tried.world.advance_day();
            let waiting = &tried.campaign().moments.waiting;
            waiting
                .iter()
                .any(|m| m.kind() == MomentKind::Leaving && m.usual == option)
        })
        .expect("the dice for it")
}

/// Leaves every kind of moment to character but this one.
fn delegate(case: &mut Case, but: Option<MomentKind>) {
    for kind in case.campaign().moment_kinds() {
        if Some(kind) != but {
            case.world.delegate(case.head, kind, true).unwrap();
        }
    }
}

fn dice(case: &Case) -> Vec<String> {
    let streams = STREAMS
        .iter()
        .map(|name| format!("{:?}", case.world.clone().rng.stream(name)));
    streams.collect()
}

/// A resident, the player and a seat that leaves it to character, on the evening of the choice.
fn evening(base: &Case) -> [Case; 3] {
    let [mut resident, mut player, mut left] = [base.clone(), base.clone(), base.clone()];
    resident.edit().followed = None;
    delegate(&mut player, Some(MomentKind::Leaving));
    delegate(&mut left, None);
    for case in [&mut resident, &mut player, &mut left] {
        case.world.advance_day();
    }
    [resident, player, left]
}

#[test]
fn a_resident_and_a_player_leave_the_same_state() {
    let eve = eve();
    for option in [GO, STAY] {
        let [mut resident, mut player, mut left] = evening(&ahead(&eve, option));
        assert_ne!(whole(&player), whole(&resident));
        player.answer(option).unwrap();
        for day in 0..100 {
            for case in [&player, &left] {
                assert_eq!(whole(case), whole(&resident), "{option} day {day}");
                assert_eq!(dice(case), dice(&resident), "{option} day {day}");
            }
            for case in [&mut resident, &mut player, &mut left] {
                case.world.advance_day();
            }
        }
        assert_eq!((player.asked_times(), left.asked_times()), (1, 1));
    }
}

/// Two homes and places for one of them: the second sees them taken while the first is asked.
#[test]
fn the_places_of_whoever_is_asked_are_held() {
    let mut eve = eve();
    let second = eve.second();
    let (first, destination) = (eve.home, eve.destination);
    let sizes = [first, second].map(|home| eve.members(home).len());
    for (more, goes) in [(0, false), (sizes[1], true)] {
        let mut base = eve.clone();
        base.both_go();
        base.places(sizes[0] + more);
        // Two leave in a month.
        base.world.towns[base.origin].population = 400;
        let mut resident = base.clone();
        resident.edit().followed = None;
        let mut player = base.clone();
        for case in [&mut resident, &mut player] {
            case.month(1);
        }
        assert_eq!(player.town(second) == destination, goes);
        // Its own places do not count against it.
        player.answer(GO).unwrap();
        for home in [first, second] {
            assert_eq!(player.town(home), resident.town(home), "{more}");
        }
        assert_eq!(player.world.towns, resident.world.towns);
        assert_eq!(player.campaign().moved, resident.campaign().moved);
    }
}

/// What a day's delay cannot avoid: places held for a home that stays after all are nobody's that
/// month, and a resident's staying frees them at once.
#[test]
fn places_held_for_whoever_stays_are_free_a_day_later() {
    let mut eve = eve();
    let second = eve.second();
    let (first, destination) = (eve.home, eve.destination);
    eve.places(eve.members(first).len().max(eve.members(second).len()));
    eve.world.towns[eve.origin].population = 400;
    eve.month(1);
    assert_eq!(eve.town(second), eve.origin);
    let [free, held] = [eve.home, second].map(|home| {
        let campaign = eve.campaign();
        campaign.room_for(&eve.world, destination, home)
    });
    assert!(held < free);
    eve.answer(STAY).unwrap();
    let campaign = eve.campaign();
    assert_eq!(campaign.room_for(&eve.world, destination, second), free);
}

/// The town left has places, and friends are where they are bound for.
#[test]
fn whoever_is_asked_counts_as_gone_for_the_others() {
    let mut asked = case();
    let (home, origin, destination) = (asked.home, asked.origin, asked.destination);
    let second = asked.second();
    let friend = asked.head;
    for id in asked.members(second) {
        asked.edit().lives[id].opinions.clear();
    }
    let who = asked.members(second)[0];
    asked.edit().lives[who].opinions = vec![(friend, 50)];
    let mut gone = asked.clone();
    gone.answer(GO).unwrap();
    let seen = |case: &Case| {
        [origin, destination].map(|town| {
            let campaign = case.campaign();
            let friends = campaign.friends_in(&case.world, town, second).count();
            (campaign.room_for(&case.world, town, second), friends)
        })
    };
    assert_eq!(seen(&asked), seen(&gone));
    assert_eq!(seen(&asked).map(|(_, friends)| friends), [0, 1]);
    // For the home itself nothing has changed.
    let campaign = asked.campaign();
    let town = &asked.world.towns[destination];
    let own = campaign.room_for(&asked.world, destination, home);
    assert_eq!(own, town.available_capacity());
}

/// A levy that waits is no longer that home's coin, as a resident has paid it.
#[test]
fn the_poorest_goes_first_whatever_waits() {
    let mut eve = eve();
    let second = eve.second();
    let (home, head) = (eve.home, eve.head);
    eve.world.towns[eve.origin].population = 399;
    eve.edit().homes[home].coins = 1_000_300;
    let levy = |due| {
        About::Levy(Levy {
            home,
            town: 0,
            due,
            street: true,
            day: MONTH,
            noticed: false,
        })
    };
    for (due, first) in [(299, second), (301, home)] {
        let mut case = eve.clone();
        case.edit().moments.waiting.push(Moment {
            person: head,
            usual: 0,
            about: levy(due),
        });
        case.month(1);
        assert_eq!(case.asked_times() == 1, first == home, "{due}");
    }
}

#[test]
fn a_twentieth_of_the_residents_stay() {
    let mut base = eve();
    base.edit().followed = None;
    let mut stayed = 0;
    for _ in 0..1_000 {
        let mut case = base.clone();
        case.month(1);
        let stays = case.town(case.home) == case.origin;
        assert_eq!(
            stays,
            case.campaign().moments.stays.contains_key(&case.home)
        );
        stayed += u32::from(stays);
        roll(base.world.rng.stream("campaign.surprises").unwrap(), 1_000);
    }
    assert!((30..=70).contains(&stayed), "{stayed}");
}

#[test]
fn without_the_layer_they_leave_as_ever() {
    let mut off = eve();
    off.edit().surprises_on = false;
    let mut alone = off.clone();
    alone.edit().followed = None;
    let before = off.dice("campaign.surprises");
    for case in [&mut off, &mut alone] {
        case.world.advance_day();
    }
    assert_eq!(off.town(off.home), off.destination);
    assert_eq!(whole(&off), whole(&alone));
    assert_eq!(off.dice("campaign.surprises"), before);
    assert_eq!(
        (off.asked_times(), off.world.moment_kind(off.head)),
        (0, None)
    );
    // They went before the rest of the day, not after it.
    off.month(1);
    assert_eq!(whole(&off), whole(&alone));
}

/// A town looked at later sends as many homes as if those held for it had arrived.
#[test]
fn homes_held_for_a_town_count_in_its_quota() {
    let base = case();
    let (origin, destination) = (base.origin, base.destination);
    assert!(origin < destination, "looked at later");
    let size = base.members(base.home).len() as u32;
    let sent = |answered: bool| {
        let mut case = base.clone();
        // One short of a second home a month without those who arrive.
        case.world.towns[destination].population = 400 - size;
        if answered {
            case.answer(GO).unwrap();
        }
        case.edit().crisis = [0; MAX_TOWNS];
        case.edit().crisis[destination] = 3;
        case.world.towns[origin].capacity = 10_000;
        case.world.towns[origin].order = None;
        case.world.towns[origin].weather = 100;
        for home in 0..case.campaign().homes.len() {
            if case.town(home) == destination && home != case.home {
                case.edit().moved.remove(&home);
            }
        }
        case.both_go();
        let before = case.campaign().migration_totals.households;
        case.with(|campaign, world| campaign.departures(world));
        case.campaign().migration_totals.households - before
    };
    assert_eq!(sent(true), 2);
    assert_eq!(sent(false), 2);
}
