//! What is said of a sentence harder than another child's for the same.
use super::judge::*;
use super::*;

/// Two girls of 13 who took something because they wanted it, the one judged by somebody hard and
/// the other by somebody kind, in this order and with these days between.
fn two_alike(
    harder_first: bool,
    days: u32,
    options: CampaignOptions,
) -> (Case, [usize; 2], [usize; 2]) {
    let (mut case, first) = before_with(STERN, 13, options);
    let [kind, uncle, stranger] = [1, 2, 3].map(|place| case.outsiders()[place]);
    let girls = [case.child, case.friends[1]];
    case.aged(girls[1], 13);
    honest(&mut case, girls[1], 0);
    for girl in girls {
        case.world.people[girl].female = true;
        case.world.people[girl].parents = None;
    }
    case.campaign().move_opinion(uncle, girls[0], 30);
    case.campaign().move_opinion(stranger, girls[0], 19);
    // The first girl is always the one who is given more.
    let turns = [(girls[0], first, STERN), (girls[1], kind, KIND)];
    let turns = if harder_first {
        turns
    } else {
        [turns[1], turns[0]]
    };
    for (place, (girl, judge, nature)) in turns.into_iter().enumerate() {
        case.child = girl;
        case.campaign().day += place as u32 * days;
        purse(&mut case, RICH);
        seat(&mut case, judge, nature);
        judged(&mut case, Reason::Wanting);
    }
    case.child = girls[0];
    (case, [first, uncle], [girls[1], stranger])
}

fn unjust(case: &Case) -> Vec<Event> {
    let campaign = case.world.campaign().unwrap();
    let steps = campaign.case_files().flat_map(|(_, file)| &file.steps);
    let unjust = steps.filter(|(_, step)| *step == Step::Unjust);
    unjust.map(|&(id, _)| campaign.events[id].clone()).collect()
}

#[test]
fn the_harder_of_two_alike_is_unjust() {
    for harder_first in [true, false] {
        let psyche = CampaignOptions {
            psyche: true,
            ..CampaignOptions::NONE
        };
        let (mut case, [judge, uncle], [other, stranger]) = two_alike(harder_first, 336, psyche);
        let (child, grown) = (case.child, case.grown);
        let told = unjust(&case);
        assert_eq!(told.len(), 1, "harder first: {harder_first}");
        let town = TOWN_NAMES[case.world.people[child].town];
        let names = [child, other].map(|id| name(&case, id));
        let text = format!(
            "En {town} se comenta que a {} le tocó un castigo más duro que a {} por algo parecido.",
            names[0], names[1]
        );
        assert_eq!(told[0].text, text);
        assert_eq!(told[0].actors, [child, judge]);
        let files: Vec<usize> = case.campaign().case_files().map(|(id, _)| id).collect();
        for theft in files {
            let (judged, file) = (
                judgement(&case, theft),
                case.campaign().case_file(theft).unwrap().clone(),
            );
            assert_eq!(judged.unjust, file.child == child);
            if judged.unjust {
                assert_eq!(told[0].cause, Some(judged.event));
            }
        }
        assert_eq!(case.campaign().test_tone(told[0].id), Some(-4));
        let opinions = |case: &Case| [grown, uncle, stranger].map(|id| thinks(case, id, judge));
        assert_eq!(opinions(&case), [-12, -6, 0]);
        // The mind adds nothing to those, and knows why; the child is as angry as anybody.
        let before = thinks(&case, child, judge);
        let mut campaign = case.world.campaign.take().unwrap();
        campaign.psyche_day(&case.world);
        case.world.campaign = Some(campaign);
        assert_eq!(opinions(&case), [-12, -6, 0]);
        assert!(thinks(&case, child, judge) < before);
        for person in [grown, uncle] {
            let reason = case.campaign().opinion_reason(person, judge);
            assert_eq!(reason, Some(told[0].id));
        }
        // It is said once, however many are given less after.
        case.child = other;
        case.campaign()
            .minors
            .files
            .retain(|_, file| file.child == child);
        judged(&mut case, Reason::Wanting);
        assert_eq!(unjust(&case).len(), 1);
    }
    // More than a year later nobody holds one against the other.
    for harder_first in [true, false] {
        let (case, ..) = two_alike(harder_first, 337, CampaignOptions::NONE);
        assert!(unjust(&case).is_empty());
    }
}

/// Beside a pardon, what somebody was given is told as it was.
#[test]
fn what_is_harder_than_a_pardon_is_told_as_it_was() {
    for (age, what) in [
        (13, "un castigo y a {} ninguno"),
        (9, "una advertencia y a {} nada"),
    ] {
        let (mut case, judge) = before(MIDDLING, age);
        let first = case.child;
        judged(&mut case, Reason::Hunger);
        case.child = case.friends[1];
        let second = case.child;
        case.aged(second, age);
        honest(&mut case, second, 0);
        seat(&mut case, judge, KIND);
        let (given, _) = judged(&mut case, Reason::Hunger);
        assert_eq!(given.sentence, Sentence::Pardon);
        let town = TOWN_NAMES[case.world.people[first].town];
        let [first, second] = [first, second].map(|id| name(&case, id));
        let what = what.replace("{}", &second);
        assert_eq!(
            unjust(&case)[0].text,
            format!("En {town} se comenta que a {first} le tocó {what} por algo parecido.")
        );
    }
}

/// Two children of eleven are alike, though one of them died at twelve.
#[test]
fn the_age_that_counts_is_that_of_the_day() {
    let (mut case, stern) = before(KIND, 11);
    let first = case.child;
    judged(&mut case, Reason::Wanting);
    case.campaign().day += 200;
    let born = case.world.people[first].born;
    case.world.people[first].died = Some((born + 12 * 12) as u32);
    case.child = case.friends[1];
    let second = case.child;
    case.aged(second, 11);
    honest(&mut case, second, 0);
    purse(&mut case, RICH);
    seat(&mut case, stern, STERN);
    judged(&mut case, Reason::Wanting);
    assert_eq!(unjust(&case).len(), 1);
}

/// Only what is alike is compared, and only while there is somebody to be wronged and to blame.
#[test]
fn what_is_not_alike_is_not_unjust() {
    for what in 0..6 {
        let (mut case, judge) = before(STERN, 13);
        let first = case.child;
        judged(&mut case, Reason::Wanting);
        case.child = case.friends[1];
        let second = case.child;
        case.aged(second, if what == 0 { 11 } else { 13 });
        honest(&mut case, second, 0);
        let kind = case.outsiders()[1];
        seat(&mut case, kind, KIND);
        match what {
            // Hunger is another matter, and so is what comes after another time.
            1 | 2 => _ = judged(&mut case, Reason::Hunger),
            3 => case.world.people[first].died = Some(0),
            4 => case.world.people[judge].died = Some(0),
            // The town has forgotten what she did.
            5 => case.aged(first, 16),
            _ => {}
        }
        if what != 1 {
            judged(&mut case, Reason::Wanting);
        }
        assert!(unjust(&case).is_empty(), "case {what}");
    }
}
