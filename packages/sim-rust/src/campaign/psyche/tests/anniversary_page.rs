//! What a page says of a day of remembrance that stirred somebody: which day it was, and what it was
//! to them.
use super::anniversary::{case, famine_in, lived, Case};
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
        "por quienes perdió, al recordar el hambre del año 1"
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
        "Ahora: duelo fuerte por quienes perdió, al recordar el hambre del año 1."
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
        "por la fiesta de haber salido del hambre del año 1"
    );
    assert_eq!(
        says(&case, mourner),
        "por echar en falta a los suyos en la fiesta de haber salido del hambre del año 1"
    );
    feel(&mut case.world, mourner, Loneliness, 0);
    case.hold(&[(mourner, lived(case.event, true))]);
    case.keep(3);
    assert_eq!(
        says(&case, mourner),
        "por no tener ya casi con quién recordar el hambre del año 1"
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
    let said =
        "Últimamente le pesaba: el duelo por quienes perdió, al recordar el hambre del año 1.";
    assert_eq!(line.as_deref(), Some(said));
}

/// Nobody goes on remembering, or dancing, on the page of the dead or beside a crisis of years ago.
#[test]
fn its_words_are_true_at_any_date() {
    for (ends, feeling, said) in [
        (
            true,
            Loneliness,
            "por no tener ya casi con quién recordar el hambre del año 1",
        ),
        (
            false,
            Feeling::Joy,
            "por la fiesta de haber salido del hambre del año 1",
        ),
    ] {
        let mut case = case();
        let people = case.grown(3);
        let person = people[0];
        let holds = if ends {
            vec![(person, lived(case.event, true))]
        } else {
            case.hearsay(&people[1..])
        };
        case.hold(&holds);
        for life in &mut campaign(&mut case.world).lives {
            life.traits[4] = 250;
        }
        case.keep(1);
        assert_eq!(says(&case, person), said);
        if ends {
            feel(&mut case.world, person, feeling, 200);
            make(&mut case.world, person, Disposition::Discipline, 200);
            let old = (Feeling::Shame, 90, Blame::Nobody, Role::Subject);
            burden(&mut case.world, person, EventKind::Career, &[person], old);
            breaks(&mut case.world, person);
        }
        campaign(&mut case.world).day += 3;
        dies(&mut case.world, person, DeathCause::OldAge, None);
        campaign(&mut case.world).day += 5 * DAYS_PER_YEAR;
        assert_eq!(says(&case, person), said);
        let now = &lines(&case.world, person)[0];
        assert!(now.contains(said) && !now.contains("Ahora"), "{now}");
        if ends {
            let (_, crisis) = mind(&case.world, person).crisis.unwrap();
            let campaign = case.world.campaign().unwrap();
            let line = campaign.weighed_lately(&case.world, person, crisis);
            let said = format!("la soledad {said}");
            assert!(line.as_deref().unwrap().contains(&said), "{line:?}");
        }
    }
}

/// Whoever took their own life is nobody's calamity: the day neither counts them nor speaks of it,
/// whether it was years ago or that very day.
#[test]
fn it_never_speaks_of_a_suicide() {
    for that_day in [false, true] {
        let mut world = island(1_100);
        let person = neighbours(&world, 0, 1)[0];
        let gone = housemate(&world, person);
        aged(&mut world, person, 40);
        if !that_day {
            let hunger = tell(&mut world, EventKind::Hunger, 0, &[gone]);
            dies(&mut world, gone, DeathCause::Suicide, Some(hunger));
        }
        let mut case = famine_in(world, &[person, gone]);
        let campaign_ = case.world.campaign().unwrap();
        let held = campaign_.holds_of(person).next().copied().unwrap();
        assert!(held.lived && !held.loss, "of theirs the famine took nobody");
        case.hold(&(case.here.iter().map(|&id| (id, held))).collect::<Vec<_>>());
        campaign(&mut case.world).lives[person].traits[4] = 250;
        case.comes(1);
        let event = case.last();
        if that_day {
            dies(&mut case.world, gone, DeathCause::Suicide, None);
        }
        day_ends(&mut case.world);
        let page = view(&case.world, person);
        let of_the_day = |line: &&FeelingLine| line.event == Some(event);
        let day = page.feelings.iter().find(of_the_day).unwrap();
        assert_eq!(day.feeling, Feeling::Gratitude);
        assert_eq!(day.about, "por haber dejado atrás el hambre del año 1");
        let name = name(&case.world, gone);
        for line in lines(&case.world, person) {
            let day = line.contains("el hambre del año 1");
            assert!(!day || !line.contains("quitó"), "{line}");
        }
        let text = &case.world.campaign().unwrap().events[event].text;
        assert!(!text.contains(&name) && !text.contains("quitó"), "{text}");
    }
}
