//! What a page says of a day of remembrance that stirred somebody: which day it was, and what it was
//! to them.
use super::anniversary::{case, lived, Case};
use super::anniversary_limits::in_mourning;
use super::breaks::{breaks, burden};
use super::memory::memory;
use super::stress::feel;
use super::view::{lines, name, view};
use super::*;
use Feeling::{Grief, Loneliness};

/// The words for what somebody feels most, of whoever feels everything threefold: what an ordinary
/// temper feels of it seldom reaches the page by itself.
fn says(case: &Case, person: usize) -> String {
    view(&case.world, person).feelings[0].about.clone()
}

#[test]
fn the_page_says_which_day_it_was_and_what_it_was_to_them() {
    let mut case = case();
    let [mourner, witness, stranger] = case.grown(3)[..] else {
        unreachable!()
    };
    let child = housemate(&case.world, mourner);
    let mut holds = case.half_lived(&[mourner, witness, child, stranger]);
    holds.extend([
        (mourner, lived(case.event, true)),
        (witness, lived(case.event, false)),
    ]);
    case.hold(&holds);
    aged(&mut case.world, child, 8);
    for life in &mut campaign(&mut case.world).lives {
        life.traits[4] = 250;
    }
    let event = case.keep(1);
    assert_eq!(
        says(&case, mourner),
        "por quienes se llevó el hambre del año 1"
    );
    assert_eq!(
        says(&case, witness),
        "por haber dejado atrás el hambre del año 1"
    );
    assert_eq!(
        says(&case, child),
        "por lo que le contaron del hambre del año 1"
    );
    assert_eq!(view(&case.world, mourner).feelings[0].event, Some(event));
    let now = &lines(&case.world, mourner)[0];
    assert_eq!(
        now,
        "Ahora: duelo fuerte por quienes se llevó el hambre del año 1."
    );
    // It is in what they feel and not in what they remember.
    assert!(view(&case.world, mourner).memories.is_empty());
    // Once it has gone, it is not said to be behind what comes later.
    campaign(&mut case.world).day += 45 * DAYS_PER_WEEK;
    feel(&mut case.world, mourner, Grief, 80);
    assert_eq!(says(&case, mourner), "");
    // Then the feast, and the end.
    let mut holds = case.hearsay(&[mourner, witness]);
    holds.push((mourner, lived(case.event, true)));
    case.hold(&holds);
    campaign(&mut case.world).psyche_forget(&[mourner, stranger]);
    for person in [mourner, stranger] {
        campaign(&mut case.world).lives[person].traits[4] = 250;
    }
    case.keep(2);
    assert_eq!(
        says(&case, stranger),
        "por la fiesta que celebra haber salido del hambre del año 1"
    );
    assert_eq!(
        says(&case, mourner),
        "por recordar en plena fiesta a quienes se llevó el hambre del año 1"
    );
    feel(&mut case.world, mourner, Loneliness, 0);
    case.hold(&[(mourner, lived(case.event, true))]);
    case.keep(3);
    assert_eq!(
        says(&case, mourner),
        "porque ya casi nadie recuerda el hambre del año 1"
    );
}

/// Whoever is still in mourning grieves for whom they lost, that day too.
#[test]
fn a_long_mourning_is_still_for_whom_they_lost() {
    let (mut case, person) = in_mourning();
    let dead = mind(&case.world, person).griefs[0];
    let mut loss = memory(dead.event, 200, false);
    (loss.kind, loss.feeling) = (EventKind::Death, Grief);
    campaign(&mut case.world).psyche.minds[person].memories = vec![loss].into();
    feel(&mut case.world, person, Grief, 100);
    case.keep(1);
    let of = format!("por {}", name(&case.world, dead.dead));
    assert_eq!(says(&case, person), of);
}

#[test]
fn beside_a_crisis_it_says_what_day_had_just_been() {
    let mut case = case();
    let person = case.here[0];
    aged(&mut case.world, person, 40);
    make(&mut case.world, person, Disposition::Discipline, 200);
    let holds: Vec<(usize, Held)> = (case.here.iter())
        .map(|&id| (id, lived(case.event, true)))
        .collect();
    case.hold(&holds);
    let old = (Feeling::Shame, 90, Blame::Nobody, Role::Subject);
    burden(&mut case.world, person, EventKind::Career, &[person], old);
    case.keep(2);
    feel(&mut case.world, person, Grief, 90);
    breaks(&mut case.world, person);
    let campaign_ = case.world.campaign().unwrap();
    let (_, crisis) = mind(&case.world, person).crisis.unwrap();
    let line = campaign_.weighed_lately(&case.world, person, crisis);
    let said = "Últimamente le pesaba: el duelo por quienes se llevó el hambre del año 1.";
    assert_eq!(line.as_deref(), Some(said));
}
