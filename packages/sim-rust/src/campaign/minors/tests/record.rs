//! What is kept of a case: weeks of work worked and told, debts that end, and the clean start.
use super::*;
use crate::{replay, routine, stories};

/// A child of 13 who owes two weeks to somebody whose weekly day is another.
fn owing(options: CampaignOptions) -> (Case, usize, usize) {
    let mut case = case_on(options);
    case.aged(case.child, 13);
    let owner = case.owner(case.world.campaign().unwrap());
    let child = case.child;
    let (_, event) = case.caught(40, 0);
    let campaign = case.campaign();
    campaign.lives[child].offset = 3;
    campaign.lives[owner].offset = 5;
    assert_eq!(campaign.record_of(child).unwrap().owed, Some((owner, 2)));
    (case, owner, event.id)
}

fn justice_of(case: &Case, child: usize) -> Vec<Event> {
    let events = case.world.campaign().unwrap().events();
    events
        .filter(|event| event.kind == EventKind::Justice && event.actors[0] == child)
        .cloned()
        .collect()
}

#[test]
fn the_weeks_owed_are_worked_and_told() {
    let (mut case, owner, sentence) = owing(CampaignOptions::NONE);
    let child = case.child;
    let mut liked = Vec::new();
    for _ in 0..3 * DAYS_PER_WEEK {
        // Nobody is hungry or ill, whatever the days bring.
        case.campaign().lives[child].condition = None;
        let before = case.campaign().opinion_of(owner, child);
        case.world.advance_day();
        let campaign = case.campaign();
        if campaign.day % DAYS_PER_WEEK == 3 {
            liked.push(campaign.opinion_of(owner, child) - before);
            if liked.len() <= 2 {
                assert_eq!(campaign.lives[child].activity, Activity::Chore);
            }
        }
    }
    assert_eq!(liked, [4, 4, 0]);
    assert_eq!(case.campaign().minor_totals().work_weeks, 2);
    let record = case.record().unwrap();
    assert_eq!((record.owed, record.cases), (None, vec![sentence]));
    let told = justice_of(&case, child);
    assert_eq!(told.len(), 2);
    let done = &told[1];
    let name = |id: usize| case.world.people[id].name(id);
    assert_eq!(
        done.text,
        format!(
            "{} terminó las semanas de trabajo que debía a {}.",
            name(child),
            name(owner)
        )
    );
    assert_eq!(done.cause, Some(sentence));
    assert_eq!(done.actors, [child, owner]);
    assert!(!case.world.campaign().unwrap().is_sentence(done));
}

/// An order comes first, and nobody ill is sent to work: the week is owed still.
#[test]
fn an_order_or_an_illness_puts_the_work_off() {
    for ill in [false, true] {
        let (mut case, _, _) = owing(CampaignOptions::NONE);
        let child = case.child;
        if ill {
            let life = &mut case.campaign().lives[child];
            life.condition = Some(Condition::Fever);
            life.illness_until = u32::MAX;
        } else {
            case.world.decide(child, Activity::Rest).unwrap();
        }
        for _ in 0..DAYS_PER_WEEK {
            case.world.advance_day();
        }
        assert_eq!(case.record().unwrap().owed.unwrap().1, 2, "ill: {ill}");
        case.campaign().lives[child].condition = None;
        for _ in 0..DAYS_PER_WEEK {
            case.world.advance_day();
        }
        assert_eq!(case.record().unwrap().owed.unwrap().1, 1, "ill: {ill}");
    }
}

#[test]
fn work_ends_with_whoever_dies_or_leaves() {
    for what in 0..6 {
        let (mut case, owner, _) = owing(CampaignOptions::NONE);
        let child = case.child;
        let home = |case: &mut Case, id: usize| {
            let campaign = case.campaign();
            campaign.homes[campaign.lives[id].household].members.clone()
        };
        let dies = |case: &mut Case, id: usize| {
            let mut campaign = case.world.campaign.take().unwrap();
            campaign.die(&mut case.world, id, DeathCause::Illness, None);
            case.world.campaign = Some(campaign);
        };
        match what {
            0 => dies(&mut case, child),
            1 => dies(&mut case, owner),
            2 => {
                let people = home(&mut case, child);
                case.moved(&people);
            }
            3 => {
                let people = home(&mut case, owner);
                case.moved(&people);
            }
            4 => case.moved(&[child, owner]),
            // Another home of the same town took them in: they go on owing.
            _ => {
                let to = case.friends[1];
                let to = case.campaign().lives[to].household;
                case.campaign().move_home(child, to);
            }
        }
        let weeks = |case: &Case| {
            let campaign = case.world.campaign().unwrap();
            campaign.weeks_of_work(&case.world, child)
        };
        let owed = if what == 5 { 2 } else { 0 };
        assert_eq!(weeks(&case), owed, "case {what}, that very moment");
        case.evening();
        let record = case.record();
        assert_eq!(record.is_none(), what == 0, "case {what}");
        let left = record.and_then(|record| record.owed);
        assert_eq!(left.map_or(0, |(_, weeks)| weeks), owed, "case {what}");
        // Coming back brings nothing back, and an end like this is not told as work done.
        if what == 2 || what == 4 {
            let town = case.world.people[case.friends[1]].town;
            case.world.people[child].town = town;
            case.world.people[owner].town = town;
            assert_eq!(weeks(&case), 0);
        }
        assert_eq!(justice_of(&case, child).len(), 1, "case {what}");
    }
}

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

/// A plan yields to a week owed, and the page says where the days went.
#[test]
fn a_week_owed_comes_before_the_plan_and_the_page_says_so() {
    let live = |owes: bool| {
        let mut case = case_on(CampaignOptions {
            choices: true,
            ..CampaignOptions::NONE
        });
        let child = case.child;
        case.aged(child, 13);
        case.world.follow(child).unwrap();
        let free = case.world.year_page(child).unwrap();
        if owes {
            case.caught(300, 0);
            let page = case.world.year_page(child).unwrap();
            assert_eq!(page.owed_days, free.owed_days + 6 * DAYS_PER_WEEK);
        }
        let page = case.world.year_page(child).unwrap();
        let options = page.options.iter();
        let plays = options.clone().find(|o| o.activity == Activity::Learn);
        let index = plays.unwrap().index;
        case.world.lean(child, index, true).unwrap();
        case.world.begin_year(child).unwrap();
        let mut lived = Vec::new();
        while case.campaign().year.as_ref().unwrap().begun {
            let life = &mut case.campaign().lives[child];
            (life.condition, life.hunger) = (None, 0);
            let page = case.world.year_page(child).unwrap();
            let days: u32 = page.options.iter().map(|option| option.lived).sum();
            lived.push((case.campaign().day, days));
            case.world.advance_day();
        }
        let page = case.world.year_page(child).unwrap();
        (lived, page.last_year)
    };
    let (_, told): (_, Vec<String>) = live(false);
    let works = |lines: &[String]| {
        let line = "Trabajaste 6 semanas para otro hogar por lo que hiciste.";
        lines.iter().any(|told| told == line)
    };
    assert!(!works(&told), "{told:?}");
    let (lived, told) = live(true);
    assert!(works(&told), "{told:?}");
    let six = lived.iter().filter(|(day, _)| *day <= 6 * DAYS_PER_WEEK);
    assert!(six.clone().count() > 0 && six.clone().all(|(_, days)| *days == 0));
    // The plan is made up later: it is all lived by the end.
    let lost = |line: &String| line.contains("No hubo tiempo") || line.contains("a medias");
    assert!(!told.iter().any(lost), "{told:?}");
}

/// Only a fine given to an adult makes the story, whatever came of an older case.
#[test]
fn a_ruler_warned_as_a_child_is_no_thief_on_the_throne() {
    let story = |case: &Case| {
        let all = stories::sift(&case.world, usize::MAX);
        all.into_iter()
            .find(|story| story.pattern == "Ladrón en el trono")
    };
    let mut case = case();
    let child = case.child;
    case.aged(child, 8);
    case.caught(40, 10_000);
    case.aged(child, 13);
    case.caught(40, 0);
    let mut campaign = case.world.campaign.take().unwrap();
    campaign.work_off(&case.world, child);
    campaign.work_off(&case.world, child);
    case.world.campaign = Some(campaign);
    case.aged(child, 16);
    case.evening();
    assert_eq!(justice_of(&case, child).len(), 4);
    let rules = |case: &mut Case| {
        let text = format!("{} gobierna Alba.", case.world.people[child].name(child));
        (case.campaign()).event_add(EventKind::Politics, Some(0), &[child], None, text);
    };
    rules(&mut case);
    assert_eq!(story(&case), None);
    let (_, fine) = case.caught(40, 10_000);
    rules(&mut case);
    let story = story(&case).unwrap();
    assert_eq!(story.events[0], fine.id);
    assert!(story.summary.contains("robando una vez"), "{story:?}");
}

/// What comes of a sentence is no new example at home.
#[test]
fn a_clean_start_is_no_example() {
    let mut case = case();
    let (child, sibling) = (case.child, case.grown);
    case.child = sibling;
    case.aged(sibling, 15);
    let (_, sentence) = case.caught(40, 10_000);
    case.aged(sibling, 16);
    case.evening();
    case.child = child;
    let (_, crime) = case.steal(Reason::Example(sibling), false);
    assert_eq!(crime.cause, Some(sentence.id));
}

/// A town with every place at two steps, so that whoever is called has time to go.
struct Near;

impl routine::Ground for Near {
    fn minutes(&self, from: routine::Place, to: routine::Place) -> u16 {
        u16::from(from != to)
    }
}

/// The day of a town shows before the judge only whoever was judged that day.
#[test]
fn only_the_judged_are_before_the_judge() {
    // With somebody who rules, the hall is open. A child of nine has the day free to be there.
    let mut case = case_on(CampaignOptions {
        polity: true,
        ..CampaignOptions::NONE
    });
    let (child, town) = (case.child, case.world.people[case.child].town);
    for _ in 0..=DAYS_PER_MONTH {
        case.world.advance_day();
    }
    case.aged(child, 9);
    let (_, event) = case.caught(40, 10_000);
    let judged = |case: &Case| {
        let day = routine::town_day_on(&case.world, town, &Near);
        let stops = &day.people.iter().find(|(id, _)| *id == child).unwrap().1;
        stops.iter().any(|stop| stop.doing == routine::Doing::Judge)
    };
    assert!(!judged(&case), "a warning is given on the spot");
    let fine = Sentence::Half { fine: 40 };
    case.campaign().minors.sentences.insert(event.id, fine);
    assert!(judged(&case));
    // Another day, what comes of it: the work is done.
    case.campaign().day += 1;
    let (kind, actors) = (EventKind::Justice, &event.actors);
    let text = "Terminó.".to_owned();
    (case.campaign()).event_add(kind, Some(town), actors, Some(event.id), text.clone());
    assert!(!judged(&case));
    // A sentence of that day would have shown.
    (case.campaign()).event_add(kind, Some(town), actors, None, text);
    assert!(judged(&case));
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
