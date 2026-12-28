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
                for town in 0..5 {
                    let people = u64::from(case.world.towns[town].population);
                    case.edit().treasury[town] = people * 10;
                }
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
