//! The followed life and any other leave the same war behind.
use super::*;

/// The rising, a round and its end, with everything the war can touch at each step.
fn war(case: &mut Case, mut each: impl FnMut(&Case)) {
    each(case);
    for momentum in [0, 9_000] {
        case.edit().rebellions[0].as_mut().unwrap().momentum = momentum;
        case.edit().day += DAYS_PER_MONTH;
        case.month();
        each(case);
    }
    assert!(case.campaign().rebellion(0).is_none());
}

#[test]
fn a_resident_and_a_player_leave_the_same_state() {
    let answers = [Some(DEFEND), Some(JOIN), Some(KEEP_OUT), None];
    for (band, answer) in BANDS.into_iter().zip(answers) {
        let mut base = eve();
        base.until_dice(band);
        let mut resident = base.clone();
        resident.edit().followed = None;
        resident.month();
        let mut left = Vec::new();
        let mut steps = |case: &Case| left.push((whole(case), told(case), case.stances().clone()));
        war(&mut resident, &mut steps);
        // Answered as the dice said, left to character that evening, for ever, or by the dawn.
        for way in ["answers", "lets", "delegates", "delegated", "waits"] {
            let mut player = base.clone();
            let who = player.who;
            let kind = MomentKind::Rising;
            if way == "delegated" {
                player.world.delegate(who, kind, true).unwrap();
            }
            player.month();
            match way {
                "answers" => match answer {
                    Some(option) => player.answer(option).unwrap(),
                    None => player.world.answer(who, None).unwrap(),
                },
                "lets" => player.world.answer(who, None).unwrap(),
                "delegates" => player.world.delegate(who, kind, true).unwrap(),
                "waits" => player.dawn(),
                _ => {}
            }
            let choices = player.campaign().events();
            let choices = choices
                .filter(|e| e.kind == EventKind::Choice && e.cause == Some(player.war().event));
            assert_eq!(choices.count(), usize::from(answer.is_some()), "{way}");
            let mut step = 0;
            war(&mut player, |case| {
                let now = (whole(case), told(case), case.stances().clone());
                assert!(now == left[step], "{way} {answer:?} at step {step}");
                step += 1;
            });
        }
    }
}

/// The first round is a month away: whether character takes that side in the evening or at dawn matters
/// to nobody.
#[test]
fn an_answer_the_next_day_changes_nothing() {
    let mut base = eve();
    base.until_dice(BANDS[1].clone());
    base.month();
    let mut evening = base.clone();
    evening.world.answer(evening.who, None).unwrap();
    let mut next = base;
    for case in [&mut evening, &mut next] {
        case.world.advance_day();
        assert_eq!(case.stances().get(&case.who), Some(&Stance::Rebels));
    }
    assert_eq!(evening.stances(), next.stances());
    for day in 0..DAYS_PER_MONTH {
        assert_eq!(whole(&evening), whole(&next), "{day}");
        assert_eq!(told(&evening), told(&next), "{day}");
        let [a, b] = [&evening, &next].map(|case| case.world.rng.export_states());
        assert_eq!(a, b, "{day}");
        for case in [&mut evening, &mut next] {
            if case.world.moment(case.who).is_some() {
                case.world.answer(case.who, None).unwrap();
            }
            case.world.advance_day();
        }
    }
    assert!(evening.campaign().rebellion_totals.dead > 0);
}

#[test]
fn following_another_changes_no_side() {
    let mut case = risen();
    let (who, other) = (case.who, case.plain(PEOPLE)[2]);
    case.take(other, Stance::Government);
    case.answer(JOIN).unwrap();
    let before = case.stances().clone();
    case.world.follow(other).unwrap();
    assert!(case.world.moment(other).is_none());
    case.world.advance_day();
    case.world.follow(who).unwrap();
    assert_eq!(*case.stances(), before);
    // With the question open, whoever is left behind does what their dice said, in silence.
    let mut case = risen();
    case.edit().moments.waiting[0].usual = KEEP_OUT;
    let events = case.campaign().events.len();
    case.world.follow(other).unwrap();
    case.dawn();
    assert_eq!(case.stances().get(&who), Some(&Stance::Out));
    assert_eq!(case.campaign().events.len(), events);
}

/// What everybody feels and thinks once that evening is judged.
fn felt(case: &mut Case) -> Vec<(Mind, Vec<(usize, i8)>)> {
    // What came before is of no matter here, and is the same for all.
    case.with(|campaign, world| campaign.psyche_evening(world));
    let campaign = case.campaign();
    let lives = campaign.lives.iter().enumerate();
    let each = lives.map(|(id, life)| (campaign.mind(id).unwrap().clone(), life.opinions.clone()));
    each.collect()
}

/// A side that character takes is as quiet as a resident's: the leader and the ruler feel nothing of it,
/// followed or not. One that the player declares is for all to see.
#[test]
fn only_a_side_the_player_declares_is_felt_by_whoever_has_them_against() {
    for (band, answer) in BANDS
        .into_iter()
        .zip([Some(DEFEND), Some(JOIN), Some(KEEP_OUT), None])
    {
        let mut base = eve();
        assert!(base.campaign().psyche_enabled());
        base.until_dice(band);
        let mut resident = base.clone();
        resident.edit().followed = None;
        resident.month();
        let quiet = felt(&mut resident);
        for way in ["lets", "delegates", "delegated", "waits"] {
            let mut player = base.clone();
            let (who, kind) = (player.who, MomentKind::Rising);
            if way == "delegated" {
                player.world.delegate(who, kind, true).unwrap();
            }
            player.month();
            match way {
                "lets" => player.world.answer(who, None).unwrap(),
                "delegates" => player.world.delegate(who, kind, true).unwrap(),
                "waits" => player.dawn(),
                _ => {}
            }
            assert!(felt(&mut player) == quiet, "{way} {answer:?}");
        }
        let Some(option) = answer else { continue };
        let mut player = base.clone();
        player.month();
        let against = match option {
            DEFEND => Some(player.war().organizer),
            JOIN => Some(player.ruler()),
            _ => None,
        };
        player.answer(option).unwrap();
        let declared = felt(&mut player);
        for (id, (now, then)) in declared.iter().zip(&quiet).enumerate() {
            assert_eq!(now != then, Some(id) == against, "{id} {answer:?}");
        }
    }
}
