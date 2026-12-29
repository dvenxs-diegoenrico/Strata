//! The page of a mind for those who are not a grown person alive, the dead and small children, and
//! part by part, as the panel lays it out.
use super::stress::{carry, feel};
use super::view::{lines, name, remembers, view};
use super::*;

/// Whoever is remembered, or thought of, may be long dead, and what happened long ago: the page
/// still reads. So does the page of the dead, and nobody's is no page.
#[test]
fn a_page_reads_after_everyone_in_it_is_gone() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 2);
    let (person, foe) = (people[0], people[1]);
    aged(&mut world, person, 5);
    let bond = tell(&mut world, EventKind::Bond, 0, &[person, foe]);
    remembers(&mut world, person, bond, Feeling::Anger, Blame::Person(foe));
    let memory = &mut campaign(&mut world).psyche.minds[person].memories[0];
    // They fell out.
    (memory.formative, memory.latest.tone) = (true, -1);
    with(&mut world, |campaign, _| {
        campaign.move_opinion(person, foe, -60)
    });
    with(&mut world, |campaign, _| {
        campaign.never_forgive(person, foe, bond)
    });
    feel(&mut world, person, Feeling::Anger, 100);
    dies(&mut world, foe, DeathCause::OldAge, None);
    // A hundred and sixty years later.
    world.month = 160 * 12;
    campaign(&mut world).day = 160 * DAYS_PER_YEAR;
    let campaign_ = world.campaign().unwrap();
    assert_eq!(campaign_.opinion_reason(person, foe), Some(bond));
    let about = format!("contra {}, por su riña", name(&world, foe));
    for alive in [true, false] {
        let page = view(&world, person);
        assert_eq!(page.feelings[0].about, about);
        assert_eq!(
            (page.memories[0].year, page.memories[0].formative),
            (1, true)
        );
        // Of the dead, everything is said in the past.
        let stays = if alive { "no se borra" } else { "no se borró" };
        assert!(lines(&world, person)
            .iter()
            .any(|line| line.contains(&format!("año 1, {stays}"))));
        if alive {
            dies(&mut world, person, DeathCause::OldAge, None);
        }
    }
    let campaign = world.campaign().unwrap();
    let nobody = world.people.len();
    assert_eq!(campaign.mind_view(&world, nobody), None);
    assert_eq!(campaign.mind_lines(&world, nobody), None);
    assert_eq!(campaign.opinion_reason(nobody, person), None);
}

/// Nobody can say yet what a small child is like: nothing is named, changed or torn, whatever they
/// were born with. The rest of the page reads as anyone's.
#[test]
fn a_small_child_has_no_character_to_speak_of() {
    let mut world = island(1_100);
    let person = neighbours(&world, 0, 1)[0];
    make(&mut world, person, Disposition::Devotion, 220);
    make(&mut world, person, Disposition::Doubt, 200);
    aged(&mut world, person, 2);
    let page = view(&world, person);
    assert_eq!((page.character, page.changes), (vec![], vec![]));
    assert_eq!(page.pull, None);
    let said = lines(&world, person);
    assert!(said.contains(&"Carácter: aún por formarse.".to_owned()));
    aged(&mut world, person, 6);
    let page = view(&world, person);
    assert!(page.pull.is_some() && page.character.len() == 2);
}

/// The dead no longer feel, debate or remember, and whoever died too young for a character is not
/// still to have one.
#[test]
fn the_dead_are_told_in_the_past() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 2);
    let (person, child) = (people[0], people[1]);
    aged(&mut world, person, 30);
    aged(&mut world, child, 2);
    make(&mut world, person, Disposition::Devotion, 220);
    make(&mut world, person, Disposition::Doubt, 200);
    let fire = tell(&mut world, EventKind::Fire, 0, &[]);
    remembers(&mut world, person, fire, Feeling::Fear, Blame::Nobody);
    carry(&mut world, person, 600);
    campaign(&mut world).psyche.minds[person].coping = Some(Coping::Pray);
    for id in [person, child] {
        dies(&mut world, id, DeathCause::OldAge, None);
    }
    let said = lines(&world, person).join("\n");
    for words in [
        "Al morir: en calma.",
        "Carga: alta; lo llevaba rezando.",
        "Había cambiado: más devot",
        "Se debatía entre devoción y duda; podía más: devoción.",
        "Recordaba: ",
    ] {
        assert!(said.contains(words), "{words} is not in {said}");
    }
    let said = lines(&world, child);
    assert!(
        said.contains(&"Carácter: no llegó a formarse.".to_owned()),
        "{said:?}"
    );
}

/// The panel lays the page out part by part, in the words of the report's lines.
#[test]
fn the_page_is_told_part_by_part() {
    let mut world = island(1_100);
    let person = neighbours(&world, 0, 1)[0];
    aged(&mut world, person, 40);
    carry(&mut world, person, 600);
    make(&mut world, person, Disposition::Devotion, 220);
    make(&mut world, person, Disposition::Doubt, 200);
    let fire = tell(&mut world, EventKind::Fire, 0, &[]);
    remembers(&mut world, person, fire, Feeling::Fear, Blame::God);
    feel(&mut world, person, Feeling::Fear, 100);
    campaign(&mut world).psyche.minds[person].memories[0].formative = true;
    let page = view(&world, person);
    let campaign = world.campaign().unwrap();
    let told = campaign.mind_told(&world, person, &page);
    let of = |part: MindPart| told.iter().find(|said| said.part == part).unwrap();
    let fear = of(MindPart::Now);
    assert_eq!(
        (&*fear.text, &*fear.note),
        ("miedo", &*page.feelings[0].about)
    );
    assert_eq!(fear.event, Some(fire));
    let memory = of(MindPart::Memory);
    assert_eq!(memory.note, "año 1, no se borra");
    assert!(memory.text.starts_with('«') && memory.text.ends_with('»'));
    assert_eq!(memory.event, Some(fire));
    assert_eq!(
        of(MindPart::Pull).text,
        "devoción y duda; puede más: devoción"
    );
    let heads = [MindPart::Now, MindPart::Pull, MindPart::Early].map(|part| part.name(true));
    assert_eq!(
        heads,
        ["Ahora", "Se debate entre", "Le marcó sin que lo recuerde"]
    );
    let said = lines(&world, person);
    for one in &told {
        let line = said.iter().find(|line| line.contains(&one.text));
        let line = line.unwrap_or_else(|| panic!("{one:?} is not in {said:?}"));
        assert!(line.starts_with(one.part.name(true)) && line.contains(&one.note));
    }
    assert!(!Feeling::Fear.lifts() && Feeling::Hope.lifts());
}
