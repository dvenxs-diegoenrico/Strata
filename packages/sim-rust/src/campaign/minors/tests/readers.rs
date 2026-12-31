//! Who reads a sentence: the stories, the example at home and the day of the town.
use super::*;
use crate::{reports, routine, stories};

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
    case.caught(20, 0);
    let mut campaign = case.world.campaign.take().unwrap();
    campaign.begin_owed_week(child);
    campaign.begin_owed_week(child);
    campaign.end_owed_week(&case.world, child);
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
pub(super) struct Near;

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

/// Whoever owes a week is in the owner's home that day, and says why.
#[test]
fn a_week_owed_is_seen_at_the_owners_home() {
    let (mut case, owner, _) = owing(CampaignOptions::NONE);
    let (child, town) = (case.child, case.world.people[case.child].town);
    let place = routine::Place::Home(case.campaign().lives[owner].household);
    let mut days = Vec::new();
    for _ in 0..3 * DAYS_PER_WEEK {
        case.campaign().lives[child].condition = None;
        case.world.advance_day();
        let day = routine::town_day_on(&case.world, town, &Near);
        assert_eq!(routine::faults(&case.world, &day, &Near), [""; 0]);
        let stops = day.of(child).unwrap();
        let why = routine::Because::MakesUp(owner);
        let works = stops.iter().filter(|stop| stop.because == why);
        let minutes: u16 = works.clone().map(|stop| stop.until - stop.from).sum();
        assert!(works.clone().all(|stop| stop.place == place));
        let campaign = case.world.campaign().unwrap();
        assert_eq!(minutes > 0, campaign.works_for(child).is_some());
        if minutes > 0 {
            // A morning, as in a week of chores at home: from the meal after waking, which moves
            // with the sun, to midday. What is left of the day is a child's: they eat and play.
            assert!((270..=360).contains(&minutes), "{minutes}");
            assert!(
                works.clone().all(|stop| stop.until <= 720),
                "over by midday"
            );
            let plays = stops
                .iter()
                .filter(|stop| stop.doing == routine::Doing::Play);
            let plays: u16 = plays.map(|stop| stop.until - stop.from).sum();
            assert!(plays >= 120, "{plays}");
            let name = case.world.people[owner].name(owner);
            let told = format!("Trabaja esta semana para {name}, por lo que hizo.");
            assert_eq!(why.told(&case.world), told);
            days.push(campaign.day);
        }
    }
    assert_eq!(days, (3..17).collect::<Vec<u32>>());
}

/// A case is of the lives in it, and no news of the island; an adult's still is.
#[test]
fn a_case_is_told_apart_from_the_news_of_the_island() {
    let (mut case, _, sentence) = owing(CampaignOptions::NONE);
    let child = case.child;
    let (_, theft) = case.steal(Reason::Wanting, false);
    case.campaign().begin_owed_week(child);
    case.campaign().begin_owed_week(child);
    let mut campaign = case.world.campaign.take().unwrap();
    campaign.end_owed_week(&case.world, child);
    case.world.campaign = Some(campaign);
    case.aged(child, 16);
    case.evening();
    let told = justice_of(&case, child);
    assert_eq!((told.len(), told[0].id), (3, sentence));
    let (_, grown) = case.caught(40, 10_000);
    let campaign = case.world.campaign().unwrap();
    assert!(told.iter().all(|event| campaign.is_young_case(event)));
    assert!(campaign.is_young_case(&theft));
    assert!(!campaign.is_young_case(&grown));
    for event in told.iter().chain([&theft]) {
        assert!(campaign.lives[child].history.contains(&event.id));
    }
}

/// The report lists each theft of a child with its reason and how it was judged.
#[test]
fn the_report_lists_every_case() {
    let mut case = case();
    let (child, small) = (case.child, case.small);
    case.aged(child, 8);
    let owner = case.owner(case.world.campaign().unwrap());
    let (_, seen) = case.steal(Reason::Sibling(small), true);
    let (_, unseen) = case.steal(Reason::Wanting, false);
    let of = |event: &Event, reason, sentence| reports::minors::Case {
        event: event.id,
        child,
        age: 8,
        reason,
        owner,
        sentence,
    };
    assert_eq!(
        reports::minors::cases(&case.world),
        [
            of(
                &seen,
                Reason::Sibling(small),
                Some((seen.id + 1, Sentence::Warning))
            ),
            of(&unseen, Reason::Wanting, None),
        ]
    );
    let often = reports::minors::how_often(&case.world);
    assert_eq!((often.judged, often.by_adults), (1, 0));
}
