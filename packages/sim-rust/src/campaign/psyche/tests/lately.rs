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
