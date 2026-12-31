//! Weeks of work owed to an owner: worked, told, passed on and ended.
use super::*;
use crate::replay;

/// The days until their next weekly turn, that one too, with nobody ill in their place.
fn turn(case: &mut Case) {
    let child = case.child;
    loop {
        case.campaign().lives[child].condition = None;
        case.world.advance_day();
        let campaign = case.campaign();
        if campaign.day % DAYS_PER_WEEK == campaign.lives[child].offset {
            return;
        }
    }
}

fn works_for(case: &Case) -> Option<usize> {
    case.world.campaign().unwrap().works_for(case.child)
}

/// The last week is told as finished when it has been lived, and the owner is known until then.
#[test]
fn the_weeks_owed_are_worked_and_told() {
    let (mut case, owner, sentence) = owing(CampaignOptions::NONE);
    let child = case.child;
    assert_eq!(works_for(&case), None);
    let mut liked = Vec::new();
    for _ in 0..4 * DAYS_PER_WEEK {
        // Nobody is ill, whatever the days bring.
        case.campaign().lives[child].condition = None;
        let before = case.campaign().opinion_of(owner, child);
        case.world.advance_day();
        let campaign = case.campaign();
        let day = campaign.day;
        if day % DAYS_PER_WEEK == 3 {
            liked.push(campaign.opinion_of(owner, child) - before);
        }
        let works = (3..17).contains(&day);
        assert_eq!(works_for(&case), works.then_some(owner), "day {day}");
        if works {
            assert_eq!(case.campaign().lives[child].activity, Activity::Chore);
        }
        let told = justice_of(&case, child).len();
        assert_eq!(told, 1 + usize::from(day >= 17), "day {day}");
    }
    assert_eq!(liked, [4, 4, 0, 0]);
    assert_eq!(case.campaign().minor_totals().work_weeks, 2);
    let record = case.record().unwrap();
    assert_eq!((record.owed, record.cases), (None, vec![sentence]));
    let done = &justice_of(&case, child)[1];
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

/// A week owed comes before an order, which is told as lost and never as lived.
#[test]
fn a_week_owed_comes_before_an_order() {
    let (mut case, owner, _) = owing(CampaignOptions::NONE);
    let child = case.child;
    case.world.decide(child, Activity::Rest).unwrap();
    let order = case.campaign().events.len() - 1;
    turn(&mut case);
    assert_eq!(works_for(&case), Some(owner));
    assert_eq!(case.record().unwrap().owed.unwrap().1, 1);
    let campaign = case.world.campaign().unwrap();
    assert_eq!(campaign.lives[child].activity, Activity::Chore);
    assert_eq!(campaign.activity_due(child), None);
    let told: Vec<&Event> = (campaign.events())
        .filter(|event| event.kind == EventKind::Decision && event.actors == [child])
        .collect();
    assert_eq!(told.len(), 1);
    assert_eq!(told[0].cause, Some(order));
    let name = |id: usize| case.world.people[id].name(id);
    assert_eq!(
        told[0].text,
        format!(
            "{} no pudo hacer «{}»: esta semana trabaja para {}, como mandó la guardia.",
            name(child),
            Activity::Rest.name(),
            name(owner)
        )
    );
}

/// Where somebody judged it, it was their order and not the guards'.
#[test]
fn an_order_lost_names_who_sent_them_to_work() {
    let (mut case, judge) = judge::before(judge::STERN, 13);
    judge::purse(&mut case, 0);
    let (given, _) = judge::judged(&mut case, Reason::Wanting);
    assert!(matches!(given.sentence, Sentence::Work { .. }));
    let child = case.child;
    case.world.decide(child, Activity::Rest).unwrap();
    turn(&mut case);
    let end = format!("como mandó {}.", case.world.people[judge].name(judge));
    let campaign = case.world.campaign().unwrap();
    assert!(campaign.events().any(|event| event.text.ends_with(&end)));
}

/// Nobody ill is sent to work: the week is owed still, and an order goes on.
#[test]
fn an_illness_puts_the_work_off() {
    for ordered in [false, true] {
        let (mut case, _, _) = owing(CampaignOptions::NONE);
        let child = case.child;
        let life = &mut case.campaign().lives[child];
        life.condition = Some(Condition::Fever);
        life.illness_until = u32::MAX;
        if ordered {
            case.world.decide(child, Activity::Rest).unwrap();
        }
        for _ in 0..DAYS_PER_WEEK {
            case.world.advance_day();
        }
        assert_eq!(case.record().unwrap().owed.unwrap().1, 2);
        assert_eq!(works_for(&case), None);
        let events = &case.campaign().events;
        let chose = events
            .iter()
            .any(|e| e.kind == EventKind::Decision && e.text.contains("eligió"));
        assert_eq!(chose, ordered);
        turn(&mut case);
        assert_eq!(case.record().unwrap().owed.unwrap().1, 1);
    }
}

/// Whoever is of age on their weekly day works no more: that day the town only forgets.
#[test]
fn nobody_of_age_is_sent_to_work() {
    for begun in [false, true] {
        let (mut case, owner, _) = owing(CampaignOptions::NONE);
        let child = case.child;
        case.campaign().lives[child].offset = 0;
        if begun {
            // Their last week is under way when the birthday comes.
            case.campaign().begin_owed_week(child);
            case.campaign().begin_owed_week(child);
        }
        case.aged(child, 16);
        case.world.people[child].born += 1;
        case.campaign().day = DAYS_PER_MONTH - 1;
        let before = case.campaign().opinion_of(owner, child);
        let worked = case.campaign().minor_totals().work_weeks;
        case.campaign().lives[child].activity = Activity::Rest;
        case.world.advance_day();
        let campaign = case.campaign();
        assert_ne!(campaign.lives[child].activity, Activity::Chore);
        assert_eq!(campaign.opinion_of(owner, child), before);
        assert_eq!(campaign.minor_totals().work_weeks, worked);
        let told = justice_of(&case, child);
        assert_eq!(told.len(), 2, "{told:?}");
        assert!(told[1].text.contains("olvida lo que hizo de"));
        assert_eq!(works_for(&case), None);
    }
}

/// What was owed to the first passes to whoever they went to rob next, and the sentence says so.
#[test]
fn a_new_debt_takes_the_old_one_along() {
    for passes in [true, false] {
        let (mut case, first, _) = owing(CampaignOptions::NONE);
        let child = case.child;
        let told = case.world.people[first].name(first);
        case.campaign().begin_owed_week(child);
        if !passes {
            case.campaign().begin_owed_week(child);
        }
        case.friends.reverse();
        let second = case.owner(case.world.campaign().unwrap());
        assert_ne!(first, second);
        let (_, event) = case.caught(20, 0);
        let name = case.world.people[second].name(second);
        let what = if passes {
            format!("trabajará 2 semanas para {name}, a quien pasan las que debía a {told}; no")
        } else {
            format!("trabajará 2 semanas para {name}; no")
        };
        assert!(event.text.contains(&what), "{}", event.text);
        // The week under way is still the first one's.
        assert_eq!(works_for(&case), Some(first));
        turn(&mut case);
        assert_eq!(works_for(&case), Some(second));
        let done = |case: &Case, owner: usize| {
            let told = justice_of(case, child);
            told.iter()
                .any(|e| e.text.contains("terminó") && e.actors[1] == owner)
        };
        assert_eq!(done(&case, first), !passes);
        turn(&mut case);
        turn(&mut case);
        assert!(done(&case, second));
    }
}

/// More weeks for the same owner in the last one: it is told once, when all are lived.
#[test]
fn more_weeks_for_the_same_owner_end_once() {
    let (mut case, _, _) = owing(CampaignOptions::NONE);
    let child = case.child;
    case.campaign().begin_owed_week(child);
    case.campaign().begin_owed_week(child);
    let (_, event) = case.caught(20, 0);
    assert!(!event.text.contains("pasan"));
    let done = |case: &Case| {
        let told = justice_of(case, child);
        told.iter().filter(|e| e.text.contains("terminó")).count()
    };
    for ended in [0, 0, 1, 1] {
        turn(&mut case);
        assert_eq!(done(&case), ended);
    }
}

#[test]
fn work_ends_with_whoever_dies_or_leaves() {
    // With both weeks to come, and in the middle of the last one.
    for (what, last) in (0..7).flat_map(|what| [(what, false), (what, true)]) {
        let (mut case, owner, _) = owing(CampaignOptions::NONE);
        let child = case.child;
        if last {
            case.campaign().begin_owed_week(child);
            case.campaign().begin_owed_week(child);
        }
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
            5 => {
                let to = case.friends[1];
                let to = case.campaign().lives[to].household;
                case.campaign().move_home(child, to);
            }
            // The owner's own home did.
            _ => {
                let to = case.campaign().lives[owner].household;
                case.campaign().move_home(child, to);
            }
        }
        let weeks = |case: &Case| {
            let campaign = case.world.campaign().unwrap();
            campaign.weeks_of_work(&case.world, child)
        };
        let owed = if what == 5 && !last { 2 } else { 0 };
        assert_eq!(weeks(&case), owed, "case {what}, that very moment");
        case.evening();
        let record = case.record();
        assert_eq!(record.is_none(), what == 0, "case {what}");
        let left = record.and_then(|record| record.owed);
        assert_eq!(left.map_or(0, |(_, weeks)| weeks), owed, "case {what}");
        let works = (what == 5 && last).then_some(owner);
        assert_eq!(works_for(&case), works, "case {what}");
        // Coming back brings nothing back, and an end like this is not told as work done.
        if what == 2 || what == 4 {
            let town = case.world.people[case.friends[1]].town;
            case.world.people[child].town = town;
            case.world.people[owner].town = town;
            assert_eq!(weeks(&case), 0);
        }
        if what != 0 {
            turn(&mut case);
        }
        let told = 1 + usize::from(works.is_some());
        assert_eq!(justice_of(&case, child).len(), told, "case {what}");
    }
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

/// A life left to character works its weeks as anybody: nobody can tell that it is followed.
#[test]
fn a_debt_left_to_character_is_worked_as_by_anybody() {
    let live = |followed: bool| {
        let (mut case, _, _) = owing(CampaignOptions {
            choices: true,
            ..CampaignOptions::GAME
        });
        let child = case.child;
        if followed {
            case.world.follow(child).unwrap();
            let kinds = case.campaign().moment_kinds();
            for kind in kinds.into_iter().chain(MomentKind::YOUNG) {
                case.world.delegate(child, kind, true).unwrap();
            }
        }
        for _ in 0..DAYS_PER_YEAR {
            case.world.advance_day();
            assert!(case.world.moment(child).is_none());
        }
        assert_eq!(case.campaign().minor_totals().work_weeks, 2);
        assert_eq!(
            case.world.campaign().unwrap().followed,
            followed.then_some(child)
        );
        replay::state_digest(&case.world)
    };
    assert_eq!(live(true), live(false));
}

/// The digest of a save sees the week under way, not only the weeks to come.
#[test]
fn the_week_under_way_is_part_of_the_digest() {
    let (mut case, _, _) = owing(CampaignOptions::NONE);
    let child = case.child;
    case.campaign().begin_owed_week(child);
    let under_way = replay::state_digest(&case.world);
    let events = case.campaign().events.len();
    let mut campaign = case.world.campaign.take().unwrap();
    campaign.end_owed_week(&case.world, child);
    case.world.campaign = Some(campaign);
    // It is not the last one, so nothing else changes.
    assert_eq!(case.campaign().events.len(), events);
    assert_ne!(replay::state_digest(&case.world), under_way);
}
