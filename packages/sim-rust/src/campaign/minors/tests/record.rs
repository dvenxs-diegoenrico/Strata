//! What is kept of a case, and the clean start.
use super::*;
use crate::replay;

#[test]
fn full_age_wipes_the_slate_but_not_what_people_think() {
    for female in [false, true] {
        let (mut case, owner, _) = owing(CampaignOptions::NONE);
        let child = case.child;
        case.world.people[child].female = female;
        let campaign = case.campaign();
        campaign.shift_standing(child, [3, 0]);
        campaign.move_opinion(owner, child, -40);
        let thought = campaign.opinion_of(owner, child);
        assert_eq!(campaign.standing(child), [-2, -10]);
        case.evening();
        assert!(case.record().is_some());
        case.aged(child, 16);
        for _ in 0..2 {
            case.evening();
            // What they earned besides stays with them.
            assert_eq!(case.campaign().standing(child), [3, 0]);
        }
        assert_eq!(case.record(), None);
        assert_eq!(case.campaign().opinion_of(owner, child), thought);
        let told = justice_of(&case, child);
        assert_eq!(told.len(), 2, "told once");
        let person = &case.world.people[child];
        assert_eq!(
            told[1].text,
            format!(
                "{} llega a la edad de responder por sí y {} olvida lo que hizo de {}.",
                person.name(child),
                TOWN_NAMES[person.town],
                if female { "niña" } else { "niño" }
            )
        );
        assert_eq!(told[1].cause, Some(told[0].id));
        let campaign = case.world.campaign().unwrap();
        assert!(campaign.lives[child].history.contains(&told[0].id));
        assert_eq!(campaign.weeks_of_work(&case.world, child), 0);
    }
}

/// It comes on the very day of their birthday, and only for whoever had a record.
#[test]
fn the_clean_start_comes_on_the_day_they_are_of_age() {
    let mut case = case();
    let (child, other) = (case.child, case.friends[1]);
    case.aged(child, 16);
    case.aged(other, 16);
    case.world.people[child].born += 1;
    case.world.people[other].born += 1;
    case.caught(40, 10_000);
    for day in 1..=DAYS_PER_MONTH {
        assert!(case.record().is_some(), "day {day}");
        case.world.advance_day();
    }
    assert_eq!(case.record(), None);
    let last = justice_of(&case, child).pop().unwrap();
    assert_eq!(last.day, DAYS_PER_MONTH);
    assert!(last.text.contains("olvida lo que hizo de"));
    assert!(justice_of(&case, other).is_empty());
}

/// Where the young answer until eighteen the town remembers until then.
#[test]
fn the_clean_start_waits_for_the_full_age_of_the_town() {
    let mut case = case();
    let child = case.child;
    case.campaign().minors.full_age = 18;
    case.aged(child, 15);
    case.caught(40, 10_000);
    for (age, kept) in [(16, true), (17, true), (18, false)] {
        case.aged(child, age);
        case.evening();
        assert_eq!(case.record().is_some(), kept, "at {age}");
        assert_eq!(justice_of(&case, child).len(), 2 - usize::from(kept));
    }
}

/// Standing has a floor: only what it really took is given back.
#[test]
fn no_more_standing_is_given_back_than_was_taken() {
    let mut case = case();
    let child = case.child;
    case.aged(child, 13);
    case.campaign().shift_standing(child, [-97, -97]);
    case.caught(40, 10_000);
    case.caught(40, 10_000);
    assert_eq!(case.campaign().standing(child), [-100, -100]);
    case.aged(child, 16);
    case.evening();
    assert_eq!(case.campaign().standing(child), [-97, -97]);
}

/// What is there or not says so in the list, so it can be read back: two records never share one.
#[test]
fn what_is_on_record_can_be_read_back() {
    for step in 0..3 {
        let (mut case, _, _) = owing(CampaignOptions::NONE);
        let child = case.child;
        for _ in 0..step {
            case.campaign().begin_owed_week(child);
        }
        let list = case.campaign().what_is_on_record();
        let mut left = list.into_iter();
        let mut take = |count: u32| (0..count).map(|_| left.next().unwrap()).last();
        assert_eq!(take(1), Some(1), "one record");
        assert_eq!(take(1), Some(child as u32));
        let cases = take(1).unwrap();
        take(cases);
        let owed = take(1).unwrap();
        take(2 * owed);
        take(4);
        let week = take(1).unwrap();
        take(4 * week);
        assert_eq!((owed, week), (u32::from(step < 2), u32::from(step > 0)));
        let sentences = take(1).unwrap();
        take(3 * sentences);
        assert_eq!(take(1), Some(1), "one file");
        // The theft, the child, the owner, the town, the reason and whose, the coins it was of
        // and those still missing, foiled, public.
        take(10);
        let knows = take(1).unwrap();
        take(knows);
        let steps = take(1).unwrap();
        take(3 * steps);
        assert_eq!((knows, steps), (1, 1));
        assert_eq!(take(1), Some(1), "it was judged");
        // The sentence, by whom, its event, unjust.
        take(5);
        let parts = take(1).unwrap();
        take(2 * parts);
        assert_eq!(left.next(), None);
    }
}

/// The digest of a save sees what is held of each, and only with the layer on.
#[test]
fn a_record_is_part_of_the_digest() {
    let (mut case, _, event) = owing(CampaignOptions::NONE);
    let child = case.child;
    let mut seen = vec![replay::state_digest(&case.world)];
    let mut change = |case: &mut Case, what: &dyn Fn(&mut Campaign)| {
        what(case.campaign());
        seen.push(replay::state_digest(&case.world));
    };
    change(&mut case, &|campaign| {
        campaign.minors.records.get_mut(&child).unwrap().owed = None;
    });
    change(&mut case, &|campaign| {
        campaign.minors.records.get_mut(&child).unwrap().standing = [0, -9];
    });
    change(&mut case, &|campaign| {
        campaign.minors.records.clear();
    });
    change(&mut case, &|campaign| {
        campaign.minors.sentences.insert(event, Sentence::Warning);
    });
    // And each thing in the file of the theft.
    let changes: [fn(&mut CaseFile); 18] = [
        |file| file.child += 1,
        |file| file.owner += 1,
        |file| file.town += 1,
        |file| file.reason = Reason::Dare(3),
        |file| file.reason = Reason::Dare(4),
        |file| file.took += 1,
        |file| file.missing += 1,
        |file| file.foiled = false,
        |file| file.public = false,
        |file| file.knows.push(usize::MAX),
        |file| file.steps[0].1 = Step::Home(HomeAnswer::Talk),
        |file| file.steps[0].1 = Step::Home(HomeAnswer::Deny),
        |file| file.judged.as_mut().unwrap().unjust = true,
        |file| file.judged.as_mut().unwrap().judge = Some(0),
        |file| file.judged.as_mut().unwrap().sentence = Sentence::Pardon,
        |file| file.judged.as_mut().unwrap().event += 1,
        |file| (file.judged.as_mut().unwrap().weighing.parts).push((Weighed::Usual, 1)),
        |file| file.judged = None,
    ];
    for changed in changes {
        change(&mut case, &|campaign| {
            changed(campaign.minors.files.values_mut().next().unwrap());
        });
    }
    let count = seen.len();
    seen.sort_unstable();
    seen.dedup();
    assert_eq!(seen.len(), count);
    let without = World::new_seeded_campaign(
        5,
        1_100,
        Difficulty::Gentle,
        CampaignOptions {
            rumors: true,
            ..CampaignOptions::NONE
        },
    );
    assert!(without.campaign().unwrap().what_is_on_record().is_empty());
}
