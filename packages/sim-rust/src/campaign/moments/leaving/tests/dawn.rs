//! A home that leaves on an evening when a moment of the followed life needs someone of it.
use super::super::super::{accusation, matches, plea, rising, tests, theft};
use super::*;
use crate::campaign::careers::Job;
use crate::campaign::rumors::Tale;

/// Someone of the home that leaves, who is not at its head, and someone of another home.
pub(super) struct Pair {
    pub(super) case: Case,
    inside: usize,
    outside: usize,
}

/// Day 27; character would have the home go. Both are single adults of different sex.
fn pair() -> Pair {
    let mut case = eve();
    case.both_go();
    let inside = case.members(case.home)[2];
    let second = case.second();
    let outside = case.members(second)[0];
    case.hold_the_rest();
    for (id, female) in [(inside, true), (outside, false)] {
        let person = &mut case.world.people[id];
        person.female = female;
        person.partner = None;
        person.born = case.world.month as i32 - 25 * 12;
    }
    let town = case.origin;
    assert_eq!(
        [inside, outside].map(|id| case.world.people[id].town),
        [town; 2]
    );
    let bond = &mut case.edit().lives[inside].opinions;
    *bond = vec![(outside, 20)];
    Pair {
        case,
        inside,
        outside,
    }
}

type Setting = fn(&mut Pair) -> (usize, About);

/// Who is followed, what they are asked, and an answer that acts, for each kind that needs someone
/// of the home.
const SETTINGS: [(&str, Setting, usize); 10] = [
    (
        "their own wedding",
        |p| (p.inside, About::Match { other: p.outside }),
        matches::MARRY,
    ),
    (
        "a wedding",
        |p| (p.outside, About::Match { other: p.inside }),
        matches::MARRY,
    ),
    (
        "a wedding refused",
        |p| (p.outside, About::Match { other: p.inside }),
        matches::REFUSE,
    ),
    (
        "a plea",
        |p| {
            let home = p.case.campaign().lives[p.outside].household;
            (
                p.outside,
                About::Plea {
                    asker: p.inside,
                    amount: 50,
                    days: 7,
                    home,
                },
            )
        },
        plea::LEND,
    ),
    (
        "an accusation",
        |p| {
            let (accuser, suspect, town) = (p.inside, p.outside, p.case.origin);
            let campaign = p.case.edit();
            let text = String::new();
            let who = [accuser, suspect];
            let event = campaign.event_add(EventKind::Rumor, Some(town), &who, None, text);
            campaign.tales.push(Tale {
                subject: suspect,
                culprit: suspect,
                origin: event,
                believers: 0,
                event,
                taken: 50,
            });
            let tale = campaign.tales.len() - 1;
            campaign.learn(accuser, tale, 70);
            (
                suspect,
                About::Accusation {
                    tale,
                    asker: accuser,
                    believed: true,
                },
            )
        },
        accusation::PAY_BACK,
    ),
    (
        "a temptation",
        |p| {
            let victim = p.case.home;
            p.case.edit().homes[victim].coins = 900;
            (
                p.outside,
                About::Theft {
                    victim,
                    noticed: false,
                },
            )
        },
        theft::STEAL,
    ),
    (
        "a rising",
        |p| {
            let (town, war) = (p.case.origin, tests::rising(p.outside, 0));
            p.case.edit().rebellions[town] = Some(war);
            (p.inside, About::Rising { town, event: 0 })
        },
        rising::KEEP_OUT,
    ),
    (
        "a seat to give",
        |p| {
            let seat = seat(p, p.outside, p.inside);
            (
                p.outside,
                About::Seat {
                    seat,
                    best: p.inside,
                    other: None,
                },
            )
        },
        0,
    ),
    (
        "a seat to take",
        |p| {
            let seat = seat(p, p.inside, p.outside);
            (
                p.outside,
                About::Offer {
                    seat,
                    next: None,
                    passed: None,
                },
            )
        },
        0,
    ),
    (
        "a seat of their own",
        |p| {
            let seat = seat(p, p.outside, p.inside);
            (
                p.inside,
                About::Offer {
                    seat,
                    next: None,
                    passed: None,
                },
            )
        },
        0,
    ),
];

/// A free seat of rank 3 in the first trade, with this judge above it and this candidate below.
fn seat(pair: &mut Pair, judge: usize, candidate: usize) -> Seat {
    let town = pair.case.origin;
    let campaign = pair.case.edit();
    for (id, rank) in [(judge, 5), (candidate, 2)] {
        let job = Job {
            track: 0,
            rank,
            skill: 500,
            since: 0,
        };
        campaign.jobs.insert(id, job);
    }
    Seat {
        town,
        track: 0,
        target: 3,
        judge: Some(judge),
    }
}

/// The moment comes up, and then the homes of the month leave.
fn evening(pair: &mut Pair, moment: Moment) {
    pair.case.edit().day = MONTH;
    pair.case
        .with(|campaign, world| campaign.arise(world, moment));
    pair.case.month(1);
}

#[test]
fn the_moment_survives_and_the_home_leaves_at_dawn() {
    for (name, setting, option) in SETTINGS {
        let mut player = pair();
        let (person, about) = setting(&mut player);
        player.case.world.follow(person).unwrap();
        let moment = Moment {
            person,
            usual: option,
            about,
        };
        let mut resident = Pair {
            case: player.case.clone(),
            ..player
        };
        resident.case.edit().followed = None;
        for pair in [&mut resident, &mut player] {
            evening(pair, moment.clone());
        }
        let (resident, mut player) = (resident.case, player.case);
        let home = player.home;
        assert_eq!(resident.town(home), player.destination, "{name}");
        // No card, no count, and its places are taken.
        assert_eq!(player.asked_times(), 0, "{name}");
        assert_eq!(
            player.world.moment_kind(person),
            Some(moment.kind()),
            "{name}"
        );
        assert_eq!(player.town(home), player.origin, "{name}");
        let seen = |case: &Case| {
            [case.origin, case.destination]
                .map(|town| case.campaign().headcount(&case.world, town, None))
        };
        // Whoever may still marry out of the home counts with it until they answer.
        if player.members(home) == resident.members(home) {
            assert_eq!(seen(&player), seen(&resident), "{name}");
        }
        let mut silent = player.clone();
        player.world.answer(person, Some(option)).unwrap();
        // The answer does not bring it forward.
        assert_eq!(player.town(home), player.origin, "{name}");
        assert!(player.world.moment(person).is_none(), "{name}");
        for case in [&mut player, &mut silent] {
            case.dawn();
            assert_eq!(people(case), people(&resident), "{name}");
            assert_eq!(case.campaign().moved.get(&home), Some(&1), "{name}");
        }
    }
}

/// Where everyone is and what they have, and what is told of those who left.
fn people(case: &Case) -> impl PartialEq + std::fmt::Debug {
    let campaign = case.campaign();
    let lives = campaign.lives.iter();
    let lives: Vec<_> = lives.map(|l| (l.household, l.opinions.clone())).collect();
    let homes = campaign.homes.iter();
    let homes: Vec<_> = homes
        .map(|h| (h.town, h.coins, h.members.clone()))
        .collect();
    let jobs: Vec<_> = campaign
        .jobs
        .iter()
        .map(|(id, job)| (*id, job.rank))
        .collect();
    let events = campaign.events().filter(|e| e.kind == RELOCATED);
    let left: Vec<_> = events.map(|e| (e.text.clone(), e.cause)).collect();
    (
        (lives, homes, jobs, left),
        case.world
            .towns
            .iter()
            .map(|town| town.population)
            .collect::<Vec<_>>(),
        campaign.obligations.clone(),
        (campaign.migration_totals, campaign.practitioners),
        case.dice("campaign.surprises"),
    )
}

pub(super) fn waiting_wedding() -> Pair {
    let mut pair = pair();
    pair.case.world.follow(pair.outside).unwrap();
    let moment = Moment {
        person: pair.outside,
        usual: matches::WAIT,
        about: About::Match { other: pair.inside },
    };
    evening(&mut pair, moment);
    pair
}

#[test]
fn it_goes_only_if_it_still_can() {
    let base = waiting_wedding();
    let size = base.case.members(base.case.home).len();
    for (name, goes) in [("fits", true), ("full", false), ("moved", false)] {
        let mut case = base.case.clone();
        match name {
            "fits" => case.places(size),
            "full" => case.places(size - 1),
            _ => drop(
                case.world
                    .relocate_household(base.inside, case.destination)
                    .unwrap(),
            ),
        }
        let gone = case.campaign().migration_totals.households;
        case.dawn();
        let now = case.campaign().migration_totals.households;
        assert_eq!(now - gone, u32::from(goes), "{name}");
        // It is not tried again.
        assert!(case.campaign().moments.bound.0.is_empty());
    }
}

#[test]
fn a_home_that_stays_stays_at_once() {
    let mut pair = pair();
    pair.case.world.follow(pair.outside).unwrap();
    let stays = |case: &Case| {
        let mut rng = case.world.rng.clone();
        roll(rng.stream("campaign.surprises").unwrap(), 1_000) < 50
    };
    while !stays(&pair.case) {
        roll(
            pair.case.world.rng.stream("campaign.surprises").unwrap(),
            1_000,
        );
    }
    let moment = Moment {
        person: pair.outside,
        usual: matches::WAIT,
        about: About::Match { other: pair.inside },
    };
    evening(&mut pair, moment);
    let moments = &pair.case.campaign().moments;
    assert!(moments.stays.contains_key(&pair.case.home) && moments.bound.0.is_empty());
}

/// The head of the home is tempted and leaves the departure to character, before or after.
#[test]
fn leaving_it_to_character_waits_for_the_other_moment_too() {
    for before in [true, false] {
        let mut pair = pair();
        let head = pair.case.head;
        let victim = pair.case.campaign().lives[pair.outside].household;
        let moment = Moment {
            person: head,
            usual: theft::LEAVE,
            about: About::Theft {
                victim,
                noticed: false,
            },
        };
        let kind = MomentKind::Leaving;
        if before {
            pair.case.world.delegate(head, kind, true).unwrap();
        }
        evening(&mut pair, moment);
        let mut case = pair.case;
        if !before {
            case.world.delegate(head, kind, true).unwrap();
        }
        assert_eq!(case.world.moment_kind(head), Some(MomentKind::Temptation));
        assert_eq!(case.town(case.home), case.origin);
        case.world.answer(head, Some(theft::LEAVE)).unwrap();
        assert!(!case.world.moment(head).is_some());
        case.dawn();
        assert_eq!(case.town(case.home), case.destination);
    }
}

#[test]
fn printing_does_not_say_that_it_leaves() {
    let mut pair = waiting_wedding();
    let printed = format!("{:?}", pair.case.campaign().moments);
    pair.case.edit().moments.bound.0.clear();
    assert_eq!(format!("{:?}", pair.case.campaign().moments), printed);
}

/// Whoever is followed since the evening finds their home about to leave, and is not asked.
#[test]
fn a_life_followed_that_evening_leaves_with_its_home() {
    let mut pair = waiting_wedding();
    let (head, home) = (pair.case.head, pair.case.home);
    pair.case.world.follow(head).unwrap();
    assert!(pair.case.world.moment(head).is_none());
    assert_eq!(pair.case.campaign().moments.bound.0.len(), 1);
    assert_eq!(pair.case.town(home), pair.case.origin);
    pair.case.world.advance_day();
    assert_eq!(pair.case.asked_times(), 0);
    assert_eq!(pair.case.town(home), pair.case.destination);
    assert_eq!(pair.case.world.people[head].town, pair.case.destination);
}
