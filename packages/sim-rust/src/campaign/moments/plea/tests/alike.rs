//! The same answer from the followed life and from a resident, day after day.
use super::*;

const STREAMS: [&str; 4] = [
    "campaign.surprises",
    "campaign.choices",
    "campaign.crime",
    "campaign.rumor",
];

/// Everything a plea and its answer can touch.
fn whole(case: &Case) -> impl PartialEq + std::fmt::Debug {
    let campaign = case.campaign();
    let lives = campaign.lives.iter();
    let opinions: Vec<_> = lives.map(|life| life.opinions.clone()).collect();
    let events = campaign.events().map(|e| (e.text.clone(), e.cause));
    (
        state(&case.world, case.asked),
        (opinions, campaign.standing.clone()),
        campaign.obligations.clone(),
        campaign.moments.asked_until.clone(),
        campaign.moments.harmless.clone(),
        events.collect::<Vec<_>>(),
        STREAMS.map(|name| case.dice(name)),
        crate::replay::state_digest(&case.world),
    )
}

/// The eve of the plea with the dice of surprises `skip` ahead.
fn ahead(eve: &Case, skip: u32) -> Case {
    let mut case = eve.clone();
    let asked = case.asked;
    // As kind as anyone can be: six in ten give, three lend and one refuses.
    case.edit().lives[asked].traits[3] = 255;
    let rng = case.world.rng.stream("campaign.surprises").unwrap();
    for _ in 0..skip {
        roll(rng, 1_000);
    }
    case
}

#[test]
fn a_resident_and_a_player_leave_the_same_state() {
    let eve = eve();
    for option in [GIVE, LEND, REFUSE] {
        let base = (0..200)
            .map(|skip| ahead(&eve, skip))
            .find(|base| {
                let mut tried = base.clone();
                tried.world.advance_day();
                tried.campaign().moments.waiting[0].usual == option
            })
            .expect("the dice for it");
        let mut resident = base.clone();
        resident.edit().followed = None;
        let mut player = base.clone();
        for kind in player.campaign().moment_kinds() {
            if kind != MomentKind::Plea {
                player.world.delegate(player.asked, kind, true).unwrap();
            }
        }
        let mut left = base.clone();
        for kind in left.campaign().moment_kinds() {
            left.world.delegate(left.asked, kind, true).unwrap();
        }
        for case in [&mut resident, &mut player, &mut left] {
            case.world.advance_day();
        }
        assert_ne!(whole(&player), whole(&resident));
        player.answer(option).unwrap();
        // The very day, and after the loan came due.
        for day in 0..100 {
            assert_eq!(whole(&player), whole(&resident), "{option} day {day}");
            assert_eq!(whole(&left), whole(&resident), "{option} day {day}");
            for case in [&mut resident, &mut player, &mut left] {
                case.world.advance_day();
            }
            if player.world.moment(player.asked).is_some() {
                break;
            }
        }
        assert!(player.campaign().day > 2 * MONTH);
        assert_eq!(left.asked_times(), 1);
    }
}

/// What happens is judged when there is nothing more to answer, or at dawn when nobody answers.
#[test]
fn the_day_waits_for_the_answer_and_no_longer_than_dawn() {
    let mut case = eve();
    case.world.advance_day();
    assert!(!case.campaign().psyche_judged());
    let mut silent = case.clone();
    case.answer(GIVE).unwrap();
    assert!(case.campaign().psyche_judged());
    silent.world.advance_day();
    assert!(silent.campaign().psyche_judged());
}

/// The rarest death comes before the day is judged. If it is the followed life's, nothing waits for an
/// answer any more; if it is another's, whoever loved them mourns once, answered or not.
#[test]
fn a_death_of_that_evening_is_judged_once_with_the_day() {
    let mut own = eve();
    let asked = own.asked;
    own.edit().psyche_will_part(asked, 0);
    own.world.advance_day();
    assert!(!own.world.alive(asked) && own.world.moment(asked).is_none());
    assert!(own.campaign().psyche_judged());

    let mut case = eve();
    let (homes, person) = (case.homes, case.asked);
    let away = |id: usize| !homes.contains(&case.campaign().lives[id].household);
    let mut others = case.world.people().filter_map(|(id, one)| {
        let grown = one.age(case.world.month()) >= 18;
        (case.world.alive(id) && grown && id != person && away(id)).then_some(id)
    });
    let (gone, left) = (others.next().unwrap(), others.next().unwrap());
    drop(others);
    for (one, other) in [(gone, left), (left, gone)] {
        case.world.people[one].partner = Some(other);
        case.edit().lives[one].opinions = vec![(other, 90)];
    }
    case.edit().psyche_know_opinions();
    let griefs = case.campaign().psyche_griefs(left);
    case.edit().psyche_will_part(gone, 0);
    case.world.advance_day();
    assert!(!case.world.alive(gone) && case.world.moment(person).is_some());
    assert_eq!(
        case.campaign().psyche_griefs(left),
        griefs,
        "not judged yet"
    );
    let saved = case.clone();
    let mut silent = case.clone();
    case.answer(GIVE).unwrap();
    assert_eq!(case.campaign().psyche_griefs(left), griefs + 1);
    silent.world.advance_day();
    case.world.advance_day();
    for case in [&case, &silent] {
        assert_eq!(case.campaign().psyche_griefs(left), griefs + 1);
        assert!(case.campaign().psyche_judged());
    }
    // Held, it is the same whenever it is taken up again.
    let mut again = saved;
    again.answer(GIVE).unwrap();
    again.world.advance_day();
    assert_eq!(
        crate::replay::state_digest(&again.world),
        crate::replay::state_digest(&case.world)
    );
}

/// Somebody dies in the morning after an evening that waited: they had taken in what happened the day
/// before, and those they leave mourn them once.
#[test]
fn a_death_the_morning_after_a_day_that_waited_is_judged_once() {
    let mut case = eve();
    let homes = case.homes;
    let month = case.world.month();
    let away: Vec<usize> = case
        .world
        .living
        .iter()
        .copied()
        .filter(|&id| case.world.people[id].age(month) >= 18)
        .filter(|&id| !homes.contains(&case.campaign().lives[id].household))
        .take(3)
        .collect();
    let [first, second, last] = away[..] else {
        panic!("three grown people")
    };
    for (one, other) in [(first, second), (second, last), (last, second)] {
        case.world.people[one].partner = Some(other);
        case.edit().lives[one].opinions = vec![(other, 90)];
    }
    case.edit().lives[second].opinions = vec![(first, 90), (last, 90)];
    case.edit().psyche_know_opinions();
    case.world.people[second].partner = Some(first);
    let griefs = |case: &Case, id: usize| case.campaign().psyche_griefs(id);
    let before = [second, last].map(|id| griefs(&case, id));
    case.edit().psyche_will_part(first, 0);
    case.world.advance_day();
    assert!(!case.world.alive(first) && case.world.moment(case.asked).is_some());
    assert_eq!(griefs(&case, second), before[0], "not judged yet");

    // Past saving, even by the bread of that morning.
    case.edit().lives[second].hunger = 200;
    let mut silent = case.clone();
    case.answer(GIVE).unwrap();
    for case in [&mut case, &mut silent] {
        case.world.advance_day();
        assert!(!case.world.alive(second) && case.world.alive(last));
        assert!(case.campaign().psyche_judged());
        assert_eq!(griefs(case, second), before[0] + 1, "they mourned first");
        assert_eq!(griefs(case, last), before[1] + 1);
        case.world.advance_day();
        assert_eq!(griefs(case, last), before[1] + 1, "once");
    }
}

/// A levy the followed home was asked about is still in its purse; a resident home has paid it.
#[test]
fn coin_owed_to_the_levy_is_not_counted() {
    let eve = eve();
    let rich = eve.homes[1];
    // Twice the least anyone asks for, two days of bread.
    let enough = 4 * eve.campaign().day_cost(eve.homes[0], &eve.world);
    let due = 300;
    for (paid, asks) in [(enough, true), (enough - 1, false)] {
        let mut resident = eve.clone();
        resident.edit().homes[rich].coins = paid;
        resident.month(MONTH);
        let mut seat = eve.clone();
        seat.edit().homes[rich].coins = paid + due;
        let levy = Levy {
            home: rich,
            town: seat.world.people[seat.asked].town,
            due,
            street: true,
            day: MONTH,
            noticed: false,
        };
        let person = seat.asked;
        seat.edit().moments.waiting.push(Moment {
            person,
            usual: 0,
            about: About::Levy(levy),
        });
        let mut other = seat.clone();
        if let About::Levy(levy) = &mut other.edit().moments.waiting[0].about {
            levy.home = seat.homes[0];
        }
        seat.month(MONTH);
        assert_eq!(
            (resident.asked_times(), seat.asked_times()),
            (asks.into(), asks.into())
        );
        // The levy of another home takes nothing from this one.
        other.month(MONTH);
        assert_eq!(other.asked_times(), 1);
    }
}

#[test]
fn residents_give_lend_or_refuse_by_their_kindness() {
    let mut case = eve();
    let asked = case.asked;
    let usual = |case: &Case, owes, dice| case.campaign().usual_help(asked, owes, dice);
    case.edit().lives[asked].traits[3] = 255;
    let of = |case: &Case, owes, dice: [u32; 2]| dice.map(|dice| usual(case, owes, dice));
    assert_eq!(of(&case, false, [0, 599]), [GIVE; 2]);
    assert_eq!(of(&case, false, [600, 899]), [LEND; 2]);
    assert_eq!(of(&case, false, [900, 999]), [REFUSE; 2]);
    // Nobody lends to a home that owes: half of those who would, give.
    assert_eq!(of(&case, true, [0, 749]), [GIVE; 2]);
    assert_eq!(of(&case, true, [750, 999]), [REFUSE; 2]);
    case.edit().lives[asked].traits[3] = 0;
    assert_eq!(of(&case, false, [0, 299]), [LEND; 2]);
    assert_eq!(usual(&case, false, 300), REFUSE);
    assert_eq!(of(&case, true, [0, 149]), [GIVE; 2]);
    assert_eq!(usual(&case, true, 150), REFUSE);
    // Games from before play by the first values.
    case.edit().surprise_level = 0;
    case.edit().lives[asked].traits[3] = 255;
    assert_eq!(of(&case, false, [0, 199]), [GIVE; 2]);
    assert_eq!(of(&case, false, [200, 399]), [LEND; 2]);
    assert_eq!(of(&case, true, [200, 999]), [REFUSE; 2]);
}

#[test]
fn without_the_layer_nobody_pleads() {
    let mut off = eve();
    off.edit().surprises_on = false;
    let before = (off.dice("campaign.surprises"), off.campaign().events.len());
    let mut twin = off.clone();
    // The month's end, twin hearing nobody and having nobody to hear.
    let asked = twin.asked;
    twin.edit().lives[asked].opinions.clear();
    off.month(MONTH);
    twin.month(MONTH);
    assert_eq!((off.asked_times(), off.world.moment_kind(asked)), (0, None));
    assert!(off.campaign().moments.asked_until.is_empty());
    let after = (off.dice("campaign.surprises"), off.campaign().events.len());
    assert_eq!(before, after);
    assert_eq!(state(&off.world, asked), state(&twin.world, asked));
}
