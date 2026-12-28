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
    // As kind as anyone can be: a fifth give, a fifth lend and the rest refuse.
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
        for kind in MomentKind::ALL {
            if kind != MomentKind::Plea {
                player.world.delegate(player.asked, kind, true).unwrap();
            }
        }
        let mut left = base.clone();
        for kind in MomentKind::ALL {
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

/// A levy the followed home was asked about is still in its purse; a resident home has paid it.
#[test]
fn coin_owed_to_the_levy_is_not_counted() {
    let eve = eve();
    let rich = eve.homes[1];
    let enough = 14 * eve.campaign().day_cost(eve.homes[0], &eve.world);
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
    let usual = |case: &Case, dice| case.campaign().usual_help(asked, dice);
    case.edit().lives[asked].traits[3] = 255;
    assert_eq!([0, 199].map(|r| usual(&case, r)), [GIVE; 2]);
    assert_eq!([200, 399].map(|r| usual(&case, r)), [LEND; 2]);
    assert_eq!([400, 999].map(|r| usual(&case, r)), [REFUSE; 2]);
    case.edit().lives[asked].traits[3] = 0;
    assert_eq!([0, 199].map(|r| usual(&case, r)), [LEND; 2]);
    assert_eq!(usual(&case, 200), REFUSE);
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
