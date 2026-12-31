//! Beside what caused a crisis, what weighed on them lately: as much as they know, and nothing when
//! there is nothing to add.
use super::breaks::{breaks, burden, mourner};
use super::stress::feel;
use super::*;

/// The line beside their last crisis.
fn lately(world: &World, person: usize) -> Option<String> {
    let (_, event) = mind(world, person).crisis.unwrap();
    world
        .campaign()
        .unwrap()
        .weighed_lately(world, person, event)
}

/// Someone who still mourns a loss of ten years ago.
fn old_mourner(world: &mut World) -> (usize, usize) {
    let (person, other, _) = mourner(world);
    campaign(world).day += 10 * DAYS_PER_YEAR;
    (person, other)
}

#[test]
fn a_crisis_says_what_weighed_in_its_last_year() {
    let mut world = island(1_100);
    let (person, other) = old_mourner(&mut world);
    let name = super::view::name(&world, other);
    let grief = (Feeling::Grief, 120, Blame::Nobody, Role::Friend);
    burden(&mut world, person, EventKind::Death, &[other], grief);
    let fear = (Feeling::Fear, 90, Blame::Nobody, Role::Subject);
    burden(&mut world, person, EventKind::Hunger, &[person], fear);
    // Heavier than the hunger, but one grief is enough.
    let again = (Feeling::Grief, 110, Blame::Nobody, Role::Subject);
    burden(&mut world, person, EventKind::Illness, &[person], again);
    campaign(&mut world).day += DAYS_PER_YEAR - 1;
    breaks(&mut world, person);
    let line = format!("Últimamente le pesaba: el duelo por {name} y el miedo por el hambre.");
    assert_eq!(lately(&world, person), Some(line.clone()));
    // Years later it still says what weighed then.
    campaign(&mut world).day += 20 * DAYS_PER_YEAR;
    assert_eq!(lately(&world, person), Some(line));
    let (_, event) = mind(&world, person).crisis.unwrap();
    let campaign = world.campaign().unwrap();
    assert_eq!(campaign.weighed_lately(&world, other, event), None);
    assert_eq!(campaign.weighed_lately(&world, person, event - 1), None);
    world.people[person].died = Some(1);
    let line = format!("Por entonces le pesaba: el duelo por {name} y el miedo por el hambre.");
    assert_eq!(lately(&world, person), Some(line));
}

#[test]
fn with_nothing_recent_it_says_what_hurts_or_nothing() {
    let mut world = island(1_100);
    let (person, _) = old_mourner(&mut world);
    breaks(&mut world, person);
    assert_eq!(lately(&world, person), None);
    feel(&mut world, person, Feeling::Joy, 200);
    feel(&mut world, person, Feeling::Loneliness, 90);
    let line = "Últimamente le pesaba: la soledad.";
    assert_eq!(lately(&world, person).as_deref(), Some(line));
    // What hurts them a season later is not what weighed then.
    campaign(&mut world).day += 3 * DAYS_PER_MONTH;
    assert_eq!(lately(&world, person), None);
}

/// Nor is what has befallen them since: the crisis did not know of it.
#[test]
fn it_never_says_what_came_after() {
    let mut world = island(1_100);
    let (person, other) = old_mourner(&mut world);
    breaks(&mut world, person);
    let grief = (Feeling::Grief, 200, Blame::Nobody, Role::Kin);
    burden(&mut world, person, EventKind::Death, &[other], grief);
    feel(&mut world, person, Feeling::Grief, 200);
    assert_eq!(lately(&world, person), None);
    feel(&mut world, person, Feeling::Loneliness, 90);
    let line = "Últimamente le pesaba: la soledad.";
    assert_eq!(lately(&world, person).as_deref(), Some(line));
}

/// The cause is already said.
#[test]
fn the_cause_is_not_said_twice() {
    let mut world = island(1_100);
    let (person, ..) = mourner(&mut world);
    feel(&mut world, person, Feeling::Grief, 200);
    breaks(&mut world, person);
    assert_eq!(lately(&world, person), None);
}

#[test]
fn it_never_names_a_thief_they_did_not_see() {
    let mut world = island(1_100);
    let (person, thief) = old_mourner(&mut world);
    let theft = (Feeling::Anger, 90, Blame::Ruler, Role::Subject);
    burden(
        &mut world,
        person,
        EventKind::Crime,
        &[thief, person],
        theft,
    );
    breaks(&mut world, person);
    let line = lately(&world, person).unwrap();
    assert_eq!(
        line,
        "Últimamente le pesaba: la rabia contra quien gobierna, por un robo."
    );
    assert!(!line.contains(&super::view::name(&world, thief)));
}

/// The line beside a crisis that came between two sentences of the same memory, the second in this
/// tone. It has to be the same before and after the second.
fn fined_twice(world: &mut World, whose: Role, tone: i8) -> String {
    let (person, other) = old_mourner(world);
    let fined = match whose {
        Role::Subject => person,
        _ => other,
    };
    let shame = (Feeling::Shame, 90, Blame::Myself, whose);
    burden(world, person, EventKind::Justice, &[fined], shame);
    breaks(world, person);
    let then = lately(world, person).unwrap();
    campaign(world).day += DAYS_PER_MONTH;
    let again = tell(world, EventKind::Justice, 0, &[fined]);
    let campaign = campaign(world);
    let day = campaign.day;
    campaign.psyche.minds[person].memories.change(|memories| {
        let mut memories = memories.iter_mut();
        let memory = memories.find(|memory| memory.kind == EventKind::Justice);
        let latest = &mut memory.unwrap().latest;
        (latest.event, latest.day, latest.tone) = (again, day, tone);
    });
    assert_eq!(lately(world, person).as_ref(), Some(&then));
    then.replace(&super::view::name(world, other), "Ana")
}

/// The words of a sentence of somebody young went with its tone: an adult's that renews the memory
/// lends it none, and nothing is said.
#[test]
fn a_sentence_of_somebody_young_does_not_come_back_as_an_adults() {
    // With a file, and at 16 or 17 where the full age is higher, which has only its sentence.
    for filed in [true, false] {
        let mut world = island(1_100);
        let (person, young) = old_mourner(&mut world);
        let actors = [young, person];
        let theft = tell(&mut world, EventKind::Crime, 0, &actors);
        let law = campaign(&mut world);
        let sentence = if filed {
            law.open_case(theft, minors::Reason::Wanting, 0, true);
            let text = String::new();
            law.add_step(theft, minors::Step::Judged, &actors, theft, text)
        } else {
            let (kind, cause) = (EventKind::Justice, Some(theft));
            law.event_add(kind, Some(0), &actors, cause, String::new())
        };
        law.keep_case(minors::Case {
            thief: young,
            owner: person,
            town: 0,
            sentence: minors::Sentence::Half { fine: 20 },
            cost: [0; 2],
            event: sentence,
        });
        let shame = (Feeling::Shame, 90, Blame::Myself, Role::Household);
        burden(&mut world, person, EventKind::Justice, &[young], shame);
        fn law_memory(world: &mut World, person: usize, change: impl FnOnce(&mut Memory)) {
            let mind = &mut campaign(world).psyche.minds[person];
            mind.memories.change(|memories| {
                let mut memories = memories.iter_mut();
                change(memories.find(|m| m.kind == EventKind::Justice).unwrap());
            });
        }
        law_memory(&mut world, person, |memory| {
            (memory.event, memory.latest.event, memory.latest.tone) = (sentence, sentence, -2);
        });
        breaks(&mut world, person);
        let then = lately(&world, person).unwrap();
        assert!(then.contains("tras un hurto"), "{then}");
        campaign(&mut world).day += DAYS_PER_MONTH;
        let again = tell(&mut world, EventKind::Justice, 0, &[young]);
        let day = campaign(&mut world).day;
        law_memory(&mut world, person, |memory| {
            let latest = &mut memory.latest;
            (latest.event, latest.day, latest.tone) = (again, day, -1);
        });
        assert_eq!(lately(&world, person), None, "filed: {filed}");
    }
}

/// An adult's sentence has no words of its own for its tone, so they are not lost when another
/// renews the memory.
#[test]
fn a_punishment_that_comes_back_still_weighed_then() {
    let mut world = island(1_100);
    let line = fined_twice(&mut world, Role::Subject, -1);
    assert_eq!(line, "Últimamente le pesaba: la vergüenza por su castigo.");
    // Nor does it take the words of what came later, which was of somebody young.
    let mut world = island(1_100);
    let line = fined_twice(&mut world, Role::Household, -2);
    let then = "Últimamente le pesaba: la vergüenza por el castigo de Ana.";
    assert_eq!(line, then);
}
