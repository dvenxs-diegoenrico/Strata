//! Who is before whom the day a child is judged: the child's day and that of whoever judged agree,
//! and nobody who had no part in it is named.
use super::judge::*;
use super::readers::Near;
use super::*;
use crate::routine::{self, Because, Doing, Place, Stop, TownDay};

/// A case in a town with a day of its own already lived, and who rules it.
fn town_with_a_hall(age: u32) -> (Case, usize) {
    town_with(age, CampaignOptions::NONE)
}

fn town_with(age: u32, options: CampaignOptions) -> (Case, usize) {
    let mut case = case_on(CampaignOptions {
        polity: true,
        ..options
    });
    for _ in 0..=DAYS_PER_MONTH {
        case.world.advance_day();
    }
    let child = case.child;
    case.aged(child, age);
    honest(&mut case, child, 0);
    for life in &mut case.campaign().lives {
        life.condition = None;
    }
    let ruler = case.outsiders()[0];
    seat(&mut case, ruler, MIDDLING);
    purse(&mut case, RICH);
    (case, ruler)
}

/// Makes somebody a judge by trade.
fn appoint(case: &mut Case, id: usize) {
    let job = careers::Job {
        track: careers::track_index("judge").unwrap() as u8,
        rank: 4,
        skill: 100,
        since: 0,
    };
    case.campaign().jobs.insert(id, job);
}

fn day_of_the_town(case: &Case) -> TownDay {
    let town = case.world.people[case.child].town;
    let day = routine::town_day_on(&case.world, town, &Near);
    assert_eq!(routine::faults(&case.world, &day, &Near), [""; 0]);
    day
}

/// The only stop somebody makes that day because of this event.
fn the_stop(day: &TownDay, id: usize, event: usize) -> Stop {
    let stops = because_of(day, id, event);
    assert_eq!(stops.len(), 1, "{id}: {stops:?}");
    stops[0]
}

/// The stops somebody makes that day because of this event.
fn because_of(day: &TownDay, id: usize, event: usize) -> Vec<Stop> {
    let stops = day.of(id).unwrap().iter();
    let of = stops.filter(|stop| stop.because == Because::Event(event));
    of.copied().collect()
}

/// Both are at the hall at the same time, each with the other, and the page names nobody else.
fn face_to_face(case: &Case, judge: usize, event: usize) {
    let day = day_of_the_town(case);
    let child = the_stop(&day, case.child, event);
    assert_eq!(child.with, Some(judge), "who judged and nobody else");
    let other = the_stop(&day, judge, event);
    assert_eq!(other.with, Some(case.child));
    assert_eq!((child.place, other.place), (Place::Hall, Place::Hall));
    assert_eq!((child.from, child.until), (other.from, other.until));
    assert_eq!((child.doing, other.doing), (Doing::Judge, Doing::Hear));
    let [who, by] = [case.child, judge].map(|id| name(case, id));
    let told = child.told(&case.world);
    assert!(
        told.ends_with(&format!("está ante el juez, con {by}.")),
        "{told}"
    );
    let told = other.told(&case.world);
    assert!(
        told.ends_with(&format!("juzga un caso, con {who}.")),
        "{told}"
    );
}

/// The child is at the hall, and with nobody.
fn alone(case: &Case, event: usize) {
    let day = day_of_the_town(case);
    let stop = the_stop(&day, case.child, event);
    assert_eq!((stop.place, stop.with), (Place::Hall, None));
    assert_eq!(stop.doing, Doing::Answer);
    let told = stop.told(&case.world);
    assert!(told.ends_with(": responde por lo que hizo."), "{told}");
    for (id, _) in &day.people {
        assert!(*id == case.child || because_of(&day, *id, event).is_empty());
    }
}

/// Whoever keeps the hall open is the child's mother, and somebody else judged. A child of nine has
/// the day free, and one of thirteen is called from the fields.
#[test]
fn a_child_is_before_who_judged_and_not_before_who_keeps_the_hall() {
    for age in [9, 13] {
        let (mut case, _) = town_with_a_hall(age);
        let (child, mother) = (case.child, case.grown);
        case.world.people[child].parents = Some([mother, mother]);
        seat(&mut case, mother, MIDDLING);
        let judge = case.outsiders()[1];
        appoint(&mut case, judge);
        // Hard enough for a child of nine to be warned before the town, which is not done on the spot.
        let life = &mut case.campaign().lives[judge];
        (life.values[5], life.traits[3]) = (STERN[0], STERN[1]);
        let (given, _) = judged(&mut case, Reason::Wanting);
        assert_eq!(given.judge, Some(judge));
        face_to_face(&case, judge, given.event);
    }
}

/// The ruler judges two children the same day, one after the other.
#[test]
fn a_ruler_who_judges_is_at_the_hall_with_each() {
    for age in [9, 13] {
        let (mut case, ruler) = town_with_a_hall(age);
        seat(&mut case, ruler, STERN);
        let (first, _) = judged(&mut case, Reason::Wanting);
        assert_eq!(first.judge, Some(ruler));
        face_to_face(&case, ruler, first.event);
        let (one, two) = (case.child, case.friends[1]);
        case.aged(two, age);
        case.child = two;
        let (second, _) = judged(&mut case, Reason::Wanting);
        face_to_face(&case, ruler, second.event);
        case.child = one;
        face_to_face(&case, ruler, first.event);
    }
}

/// Nobody could judge, or whoever did is ill or away: nobody is said to be there with them.
#[test]
fn a_child_is_alone_at_the_hall_when_the_judge_is_not_there() {
    let (mut case, _) = town_with_a_hall(13);
    let (child, mother) = (case.child, case.grown);
    case.world.people[child].parents = Some([mother, mother]);
    seat(&mut case, mother, MIDDLING);
    let (given, _) = judged(&mut case, Reason::Wanting);
    assert_eq!(given.judge, None);
    alone(&case, given.event);
    for away in [false, true] {
        let judge = case.outsiders()[1];
        appoint(&mut case, judge);
        let (given, _) = judged(&mut case, Reason::Wanting);
        assert_eq!(given.judge, Some(judge));
        if away {
            case.moved(&[judge]);
        } else {
            case.campaign().lives[judge].condition = Some(people::Condition::Fever);
        }
        alone(&case, given.event);
        case.campaign().lives[judge].condition = None;
    }
}

/// Whoever is ill in bed stays there, and is not shown before anybody.
#[test]
fn an_ill_child_stays_in_bed() {
    for age in [9, 13] {
        let (mut case, ruler) = town_with_a_hall(age);
        seat(&mut case, ruler, STERN);
        let (given, _) = judged(&mut case, Reason::Wanting);
        let child = case.child;
        case.campaign().lives[child].condition = Some(people::Condition::Fever);
        let day = day_of_the_town(&case);
        let stops = day.of(child).unwrap();
        assert!(
            stops.iter().all(|stop| stop.doing == Doing::Ail),
            "{stops:?}"
        );
        assert_eq!(because_of(&day, ruler, given.event), []);
    }
}

/// Nobody is taken from beside their dead: it is told in what is left of the day.
#[test]
fn a_child_at_a_bier_is_not_called_away() {
    let options = CampaignOptions {
        funerals: true,
        ties: true,
        ..CampaignOptions::NONE
    };
    let (mut case, ruler) = town_with(13, options);
    let (child, dead) = (case.child, case.small);
    let mut campaign = case.world.campaign.take().unwrap();
    let text = "Fiebre".to_owned();
    let plague = campaign.event_add(EventKind::Epidemic, None, &[dead], None, text);
    campaign.die(&mut case.world, dead, DeathCause::Illness, Some(plague));
    case.world.campaign = Some(campaign);
    let watch = |case: &Case| {
        let day = day_of_the_town(case);
        let stops = day.of(child).unwrap().iter();
        let watch: Vec<Stop> = (stops.copied())
            .filter(|stop| stop.place == Place::Bier(dead))
            .collect();
        (day, watch)
    };
    let (_, before) = watch(&case);
    assert_eq!(before.len(), 1);
    let (given, _) = judged(&mut case, Reason::Wanting);
    let (day, after) = watch(&case);
    assert_eq!(after, before);
    let at_the_hall = the_stop(&day, child, given.event);
    assert!(at_the_hall.from > after[0].until);
    assert_eq!(at_the_hall.with, Some(ruler));
}
