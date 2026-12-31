//! The followed home beside the same home with nobody followed.
use super::*;

fn stream(world: &World, name: &'static str) -> [u32; 4] {
    world.clone().rng.stream(name).unwrap().state()
}

/// The dice of the watch when character pays come from the seat; nobody else's move.
#[test]
fn holding_the_seat_moves_no_other_dice() {
    for hides in [false, true] {
        for option in [PAY, HIDE] {
            let mut seat = case(hides, 300);
            let mut none = case(hides, 300);
            none.edit().followed = None;
            let mut seat_dice = 0;
            for _ in 0..14 {
                let before = stream(&seat.world, "campaign.seat");
                seat.month(300);
                none.month(300);
                seat_dice += u32::from(stream(&seat.world, "campaign.seat") != before);
                if seat.waits() {
                    seat.answer(option);
                }
                for name in ["campaign.crime", "campaign.surprises", "campaign.choices"] {
                    assert_eq!(stream(&seat.world, name), stream(&none.world, name));
                }
            }
            assert!(seat.asked() > 0);
            assert_eq!(seat_dice > 0, !hides, "{hides} {option}");
        }
    }
}

/// The followed home, or the same one with nobody followed, lives the last day of the month and
/// the next one; the first answers in between.
fn two_days(base: &Case, answer: Option<usize>) -> Case {
    let mut case = Case {
        world: base.world.clone(),
        ..*base
    };
    if answer.is_none() {
        case.edit().followed = None;
    }
    case.world.advance_day();
    assert_eq!(case.waits(), answer.is_some());
    if let Some(option) = answer {
        case.answer(option);
    }
    case.world.advance_day();
    assert_eq!(case.campaign().day, MONTH + 1);
    case
}

#[test]
fn a_resident_and_a_player_leave_the_same_state_the_next_day() {
    for (option, watch) in [(PAY, 0), (HIDE, 0), (HIDE, 1_000)] {
        // Dice of the month that give this home the chance.
        let base = (0..200)
            .find_map(|skip| {
                let mut case = case(option == HIDE, watch);
                let rng = case.world.rng.stream("campaign.crime").unwrap();
                for _ in 0..skip {
                    roll(rng, 1_000);
                }
                // Enough for the watch and too little for works, which would spend a share of
                // what is paid on time and not of what is paid a day late.
                // The laws of an era pay for works too, from whatever there is.
                case.edit().era = None;
                for town in 0..5 {
                    let people = u64::from(case.world.towns[town].population);
                    case.edit().treasury[town] = people * 10;
                }
                // Here this home alone pays its town's levy, so the news of it is told with the
                // answer, a day late, and the whole town feels it then.
                case.edit().psyche = Default::default();
                let mut tried = case.world.clone();
                tried.advance_day();
                (tried.moment_kind(case.couple[0]) == Some(MomentKind::Levy)).then_some(case)
            })
            .expect("a chance");
        let resident = two_days(&base, None);
        let player = two_days(&base, Some(option));
        let first = base.couple[0];
        assert_eq!(
            state(&player.world, first),
            state(&resident.world, first),
            "{option} {watch}"
        );
        let (a, b) = (player.campaign(), resident.campaign());
        assert_eq!(a.justice_totals(), b.justice_totals());
        assert_eq!(a.state_totals(), b.state_totals());
        assert_eq!(a.total_coins(), b.total_coins());
    }
}

#[test]
fn without_the_layer_or_the_choice_nobody_is_asked() {
    for off in [true, false] {
        let mut asked = case(true, 300);
        let mut none = case(true, 300);
        none.edit().followed = None;
        let first = asked.couple[0];
        if off {
            asked.edit().surprises_on = false;
        } else {
            asked.world.delegate(first, MomentKind::Levy, true).unwrap();
        }
        for _ in 0..24 {
            asked.month(300);
            none.month(300);
            assert!(!asked.waits());
            assert_eq!(state(&asked.world, first), state(&none.world, first));
        }
        for name in ["campaign.crime", "campaign.seat", "campaign.surprises"] {
            assert_eq!(stream(&asked.world, name), stream(&none.world, name));
        }
        let totals = asked.campaign().justice_totals();
        assert_eq!(totals, none.campaign().justice_totals());
        let events = |case: &Case| case.campaign().events().count();
        assert_eq!(events(&asked), events(&none));
        assert_eq!(asked.asked() == 0, off, "left to character, it is counted");
    }
}

/// Left to character each time it comes up, by saying so or by letting the day pass, the home does
/// what it does when the kind is left to character for good.
#[test]
fn a_word_left_to_character_is_what_character_does_each_month() {
    for silent in [false, true] {
        let mut seat = case(true, 300);
        let mut twin = case(true, 300);
        let first = seat.couple[0];
        // Someone who sometimes hides it and sometimes does not.
        for case in [&mut seat, &mut twin] {
            let life = &mut case.edit().lives[first];
            life.traits = [127; 7];
            life.values = [127; 10];
        }
        twin.world.delegate(first, MomentKind::Levy, true).unwrap();
        let mut asked: Vec<u32> = Vec::new();
        let (mut paid, mut hidden) = (0, 0);
        for _ in 0..60 {
            let before = seat.campaign().justice_totals().evasions;
            let dice = stream(&seat.world, "campaign.seat");
            seat.month(300);
            twin.month(300);
            if seat.waits() {
                asked.push(seat.campaign().day);
                if silent {
                    seat.with(|campaign, world| {
                        campaign.day += 1;
                        campaign.settle_moments(world);
                    });
                } else {
                    seat.world.answer(first, None).unwrap();
                }
            } else {
                assert_eq!(stream(&seat.world, "campaign.seat"), dice);
                let hid = seat.campaign().justice_totals().evasions > before;
                *if hid { &mut hidden } else { &mut paid } += 1;
            }
            assert_eq!(seat.coins(), twin.coins());
            let (a, b) = (seat.campaign(), twin.campaign());
            // Coin a day late to the treasury is late for the watch's pay too.
            let filed = |campaign: &Campaign| JusticeTotals {
                watch_paid: 0,
                ..campaign.justice_totals()
            };
            assert_eq!(filed(a), filed(b));
            assert_eq!(a.state_totals().wealth_levy, b.state_totals().wealth_levy);
            let crime = [&seat, &twin].map(|case| stream(&case.world, "campaign.crime"));
            assert_eq!(crime[0], crime[1]);
        }
        assert!(asked.len() > 2, "{asked:?}");
        assert!(asked.windows(2).all(|two| two[1] - two[0] >= YEAR));
        assert!(paid > 0 && hidden > 0);
    }
}

/// Leaving the levy to character on its card and taking it back gives the next chance to the
/// player, also when the game was asked and answered before.
#[test]
fn taking_the_levy_back_asks_at_the_next_chance() {
    for (answered, hides) in [(None, true), (Some(HIDE), false), (Some(PAY), true)] {
        let mut case = case(hides, 0);
        let first = case.couple[0];
        case.until_asked(0);
        if let Some(option) = answered {
            case.answer(option);
        }
        case.world.delegate(first, MomentKind::Levy, true).unwrap();
        assert!(!case.waits(), "character decides it at once");
        let left = case.campaign().day;
        case.month(0);
        assert!(!case.waits());
        case.world.delegate(first, MomentKind::Levy, false).unwrap();
        case.until_asked(0);
        assert!(case.campaign().day < left + YEAR, "{answered:?}");
    }
}
