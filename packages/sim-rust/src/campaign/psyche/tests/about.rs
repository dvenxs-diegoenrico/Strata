//! Whom or what the page of a mind says a feeling is about, and what it does not give away.
use super::stress::feel;
use super::view::{name, remembers, view};
use super::*;

#[test]
fn a_feeling_says_whom_or_what_it_is_about() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 3);
    let (person, one, two) = (people[0], people[1], people[2]);
    let [first, second] = [one, two].map(|id| name(&world, id));
    use EventKind::{Birth, Crime, Death, Flood, Hunger, Illness, Justice, Marriage, Relief, War};
    let cases: [(EventKind, &[usize], Feeling, Blame, String); 14] = [
        (
            Justice,
            &[one, person],
            Feeling::Anger,
            Blame::Person(one),
            format!("contra {first}"),
        ),
        (
            Hunger,
            &[person],
            Feeling::Anger,
            Blame::Ruler,
            "contra quien gobierna".into(),
        ),
        (
            Death,
            &[one],
            Feeling::Anger,
            Blame::God,
            "contra Dios".into(),
        ),
        (
            War,
            &[],
            Feeling::Anger,
            Blame::Group,
            "contra los suyos".into(),
        ),
        (Flood, &[], Feeling::Fear, Blame::God, "de Dios".into()),
        (
            Flood,
            &[],
            Feeling::Fear,
            Blame::Nobody,
            "por la crecida".into(),
        ),
        (
            Relief,
            &[],
            Feeling::Gratitude,
            Blame::Ruler,
            "hacia quien gobierna".into(),
        ),
        (
            Death,
            &[one],
            Feeling::Joy,
            Blame::Nobody,
            format!("por la muerte de {first}"),
        ),
        (
            Birth,
            &[person, one, two],
            Feeling::Joy,
            Blame::God,
            format!("por el nacimiento de {second}"),
        ),
        (
            Marriage,
            &[one, person],
            Feeling::Joy,
            Blame::Nobody,
            format!("por su boda con {first}"),
        ),
        (
            Marriage,
            &[one, two],
            Feeling::Joy,
            Blame::Nobody,
            format!("por la boda de {first} y {second}"),
        ),
        (
            Crime,
            &[person, one],
            Feeling::Guilt,
            Blame::Myself,
            format!("por haber robado a {first}"),
        ),
        (
            Crime,
            &[one, person],
            Feeling::Anger,
            Blame::Nobody,
            "por un robo".into(),
        ),
        (
            Illness,
            &[one],
            Feeling::Fear,
            Blame::Nobody,
            format!("por la enfermedad de {first}"),
        ),
    ];
    for (kind, actors, feeling, blame, about) in cases {
        let event = tell(&mut world, kind, 0, actors);
        campaign(&mut world).psyche.minds[person].memories.clear();
        remembers(&mut world, person, event, feeling, blame);
        campaign(&mut world).psyche.minds[person].feelings = [0; 10];
        feel(&mut world, person, feeling, 100);
        let line = &view(&world, person).feelings[0];
        assert_eq!(
            (&line.about, line.event),
            (&about, Some(event)),
            "{kind:?} {feeling:?}"
        );
    }
}

/// The chronicle knows who the thief was; whoever was robbed does not.
#[test]
fn the_robbed_do_not_remember_a_name_they_never_learned() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 2);
    let (thief, owner) = (people[0], people[1]);
    let text = format!("{} se llevó 9 monedas.", name(&world, thief));
    let campaign_ = campaign(&mut world);
    let crime = campaign_.event_add(EventKind::Crime, Some(0), &[thief, owner], None, text);
    remembers(&mut world, owner, crime, Feeling::Anger, Blame::Nobody);
    remembers(&mut world, thief, crime, Feeling::Guilt, Blame::Myself);
    let said = |person| view(&world, person).memories[0].text.clone();
    assert_eq!(said(owner), "Un robo en casa de los suyos");
    assert_eq!(
        said(thief),
        format!("{} se llevó 9 monedas", name(&world, thief))
    );
}
