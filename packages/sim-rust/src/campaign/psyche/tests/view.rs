//! What the page of a mind says (`view.rs`): true to the state, with its causes, and readable for
//! anyone who ever lived.
use super::memory::memory;
use super::stress::{carry, feel, week};
use super::*;

pub(super) fn view(world: &World, person: usize) -> MindView {
    let campaign = world.campaign().unwrap();
    campaign.mind_view(world, person).unwrap()
}

pub(super) fn lines(world: &World, person: usize) -> Vec<String> {
    let campaign = world.campaign().unwrap();
    campaign.mind_lines(world, person).unwrap()
}

pub(super) fn name(world: &World, person: usize) -> String {
    world.people[person].name(person)
}

/// Puts a memory of `event` in someone's mind.
pub(super) fn remembers(
    world: &mut World,
    person: usize,
    event: usize,
    feeling: Feeling,
    blame: Blame,
) {
    let campaign = campaign(world);
    let (kind, day) = (campaign.events[event].kind, campaign.events[event].day);
    let mind = &mut campaign.psyche.minds[person];
    mind.memories.push(Memory {
        feeling,
        blame,
        kind,
        day,
        latest: Latest {
            event,
            day,
            blame,
            amount: 120,
        },
        ..memory(event, 120, false)
    });
    mind.tally();
}

#[test]
fn the_view_names_the_cause() {
    let mut world = island(1_100);
    let dead = neighbours(&world, 0, 1)[0];
    let widow = housemate(&world, dead);
    aged(&mut world, widow, 40);
    let death = dies(&mut world, dead, DeathCause::OldAge, None);
    day_ends(&mut world);
    let page = view(&world, widow);
    let grief = &page.feelings[0];
    assert_eq!((grief.feeling, grief.level), (Feeling::Grief, 160));
    assert_eq!(grief.about, format!("por {}", name(&world, dead)));
    assert_eq!(grief.event, Some(death));
    assert_eq!(page.memories.len(), 1);
    let memory = &page.memories[0];
    assert_eq!(
        memory.text,
        format!("{} falleció por vejez", name(&world, dead))
    );
    assert_eq!(
        (memory.year, memory.formative, memory.event),
        (1, false, Some(death))
    );
    let said = lines(&world, widow);
    let now = format!("Ahora: duelo fuerte por {}.", name(&world, dead));
    assert_eq!(said[0], now);
    let recalled = format!(
        "Recuerda: «{} falleció por vejez» (año 1).",
        name(&world, dead)
    );
    assert_eq!(said.last(), Some(&recalled));
}

#[test]
fn a_calm_person_has_a_short_page() {
    let mut world = island(1_100);
    let person = neighbours(&world, 0, 1)[0];
    feel(&mut world, person, Feeling::Joy, 39);
    carry(&mut world, person, 299);
    // A crisis can leave the way of coping behind when the load is already gone.
    campaign(&mut world).psyche.minds[person].coping = Some(Coping::Pray);
    let page = view(&world, person);
    assert_eq!(page.feelings, []);
    assert_eq!((page.load, page.coping), (Load::Low, None));
    assert_eq!((page.character, page.changes), (vec![], vec![]));
    assert_eq!((page.pull, page.memories), (None, vec![]));
    assert_eq!(
        lines(&world, person),
        [
            "Ahora: en calma.",
            "Carga: ligera.",
            "Carácter: sin nada que destaque."
        ]
    );
}

#[test]
fn a_divided_person_shows_the_pull() {
    let mut world = island(1_100);
    let person = neighbours(&world, 0, 1)[0];
    let is = |world: &mut World, devotion, doubt| {
        make(world, person, Disposition::Devotion, devotion);
        make(world, person, Disposition::Doubt, doubt);
        view(world, person).pull
    };
    assert_eq!(is(&mut world, 200, 180), Some(("devoción", "duda", true)));
    let said = lines(&world, person);
    assert!(
        said.contains(&"Se debate entre devoción y duda; puede más: devoción.".to_owned()),
        "{said:?}"
    );
    assert_eq!(is(&mut world, 150, 151), Some(("devoción", "duda", false)));
    assert_eq!(is(&mut world, 200, 149), None);
    // Feelings pull too, and of two pairs the one that pulls harder both ways is shown.
    feel(&mut world, person, Feeling::Anger, 160);
    feel(&mut world, person, Feeling::Fear, 170);
    assert_eq!(is(&mut world, 200, 149), Some(("rabia", "miedo", false)));
    assert_eq!(is(&mut world, 200, 165), Some(("devoción", "duda", true)));
}

#[test]
fn the_load_has_three_steps_and_the_page_says_how_it_is_carried() {
    let mut world = island(1_100);
    let person = neighbours(&world, 0, 1)[0];
    aged(&mut world, person, 40);
    make(&mut world, person, Disposition::Devotion, 200);
    for (stress, load) in [(300, Load::Mid), (499, Load::Mid), (500, Load::High)] {
        // A week without news takes 8.
        carry(&mut world, person, stress + 8);
        week(&mut world, person);
        let page = view(&world, person);
        assert_eq!(
            (page.load, page.coping),
            (load, Some(Coping::Pray)),
            "{stress}"
        );
    }
    assert_eq!(lines(&world, person)[1], "Carga: alta; lo lleva rezando.");
}

#[test]
fn the_strongest_four_feelings_come_first() {
    let mut world = island(1_100);
    let person = neighbours(&world, 0, 1)[0];
    campaign(&mut world).psyche.minds[person].feelings = [50, 90, 40, 200, 39, 0, 60, 90, 0, 0];
    let felt: Vec<_> = view(&world, person).feelings;
    let of = felt.iter().map(|line| (line.feeling, line.level));
    assert_eq!(
        of.collect::<Vec<_>>(),
        [
            (Feeling::Anger, 200),
            (Feeling::Grief, 90),
            (Feeling::Hope, 90),
            (Feeling::Envy, 60)
        ]
    );
    // Nothing they remember is behind them.
    assert!(felt
        .iter()
        .all(|line| line.about.is_empty() && line.event.is_none()));
}

#[test]
fn character_and_its_changes_are_told_in_the_gender_of_the_person() {
    for female in [false, true] {
        let mut world = island(1_100);
        let people = neighbours(&world, 0, 2);
        let (person, foe) = (people[0], people[1]);
        world.people[person].female = female;
        aged(&mut world, person, 30);
        make(&mut world, person, Disposition::Ambition, 168);
        make(&mut world, person, Disposition::Trust, 88);
        make(&mut world, person, Disposition::Honour, 167);
        campaign(&mut world).psyche.minds[person].born[Disposition::Ambition as usize] = 168;
        campaign(&mut world).psyche.minds[person].born[Disposition::Honour as usize] = 148;
        let bond = tell(&mut world, EventKind::Bond, 0, &[person, foe]);
        campaign(&mut world).events[bond].text = "Se pelearon.".into();
        remembers(&mut world, person, bond, Feeling::Anger, Blame::Person(foe));
        let page = view(&world, person);
        assert_eq!(
            page.character,
            [(Disposition::Ambition, true), (Disposition::Trust, false)]
        );
        // Less than 20 from birth is not a change.
        assert_eq!(page.changes, [(Disposition::Trust, -40, Some(bond))]);
        let said = lines(&world, person);
        let [character, change] = if female {
            ["ambiciosa, desconfiada", "más desconfiada"]
        } else {
            ["ambicioso, desconfiado", "más desconfiado"]
        };
        assert!(
            said.contains(&format!("Carácter: {character}.")),
            "{said:?}"
        );
        let change = format!("Ha cambiado: {change}, desde «Se pelearon» (año 1).");
        assert!(said.contains(&change), "{said:?}");
    }
}

/// The cause of a change is one that pushed that way: the heaviest, a crisis included.
#[test]
fn a_change_names_what_pushed_that_way() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 3);
    let (person, kin, stranger) = (people[0], people[1], people[2]);
    aged(&mut world, person, 30);
    world.people[person].parents = Some([kin, kin]);
    let change = |world: &mut World, side: Disposition, level: u8| {
        make(world, person, side, level);
        let page = view(world, person).changes;
        make(world, person, side, 128);
        page.first().and_then(|&(_, _, event)| event)
    };
    assert_eq!(
        change(&mut world, Disposition::Doubt, 90),
        None,
        "nothing remembered"
    );
    let far = tell(&mut world, EventKind::Death, 0, &[stranger]);
    remembers(&mut world, person, far, Feeling::Anger, Blame::God);
    let near = tell(&mut world, EventKind::Death, 0, &[kin]);
    assert_eq!(
        change(&mut world, Disposition::Doubt, 160),
        None,
        "a stranger's death moves no faith"
    );
    remembers(&mut world, person, near, Feeling::Anger, Blame::God);
    assert_eq!(change(&mut world, Disposition::Doubt, 160), Some(near));
    assert_eq!(
        change(&mut world, Disposition::Doubt, 90),
        None,
        "it pushed the other way"
    );
    let told = tell(&mut world, EventKind::Feeling, 0, &[person]);
    campaign(&mut world).psyche.minds[person].crisis = Some((Crisis::LossOfFaith, told));
    assert_eq!(change(&mut world, Disposition::Doubt, 160), Some(told));
}

/// The first patient an outbreak names lived it as their town did, for the data judges it as no
/// other sort of news: it moved nothing in their faith, and is not named as what did.
#[test]
fn the_first_patient_lived_the_epidemic_as_the_town_did() {
    let mut world = island(1_100);
    let person = neighbours(&world, 0, 1)[0];
    aged(&mut world, person, 30);
    make(&mut world, person, Disposition::Devotion, 200);
    let outbreak = tell(&mut world, EventKind::Epidemic, 0, &[person]);
    campaign(&mut world).psyche_tone(outbreak, -1);
    day_ends(&mut world);
    let memory = mind(&world, person).memories[0].clone();
    assert_eq!((memory.event, memory.blame), (outbreak, Blame::God));
    assert_eq!(is(&world, person, Disposition::Devotion), 200);
    assert!(is(&world, person, Disposition::Courage) < 128);
    let pushed = |side, up| {
        let campaign = world.campaign().unwrap();
        campaign.pushed(&world, person, side, up)
    };
    assert_eq!(pushed(Disposition::Courage, false), Some(outbreak));
    assert_eq!(pushed(Disposition::Devotion, true), None);
}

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
    campaign(&mut world).psyche.minds[person].memories[0].formative = true;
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
    let about = format!("contra {}", name(&world, foe));
    for alive in [true, false] {
        let page = view(&world, person);
        assert_eq!(page.feelings[0].about, about);
        assert_eq!(
            (page.memories[0].year, page.memories[0].formative),
            (1, true)
        );
        assert!(lines(&world, person)
            .iter()
            .any(|line| line.contains("año 1, no se borra")));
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

/// A crisis is known by what the chronicle says of it, long after another has taken its place.
#[test]
fn a_crisis_can_be_told_from_a_change() {
    let mut world = island(1_100);
    let person = neighbours(&world, 0, 1)[0];
    let kind = |world: &World, event| world.campaign().unwrap().crisis_told(world, event);
    for (text, crisis) in [
        ("se vino abajo.", Some(Crisis::Collapse)),
        ("se volvió hacia Dios.", Some(Crisis::TurnToGod)),
        ("se ha vuelto más valiente.", None),
    ] {
        let event = tell(&mut world, EventKind::Feeling, 0, &[person]);
        let text = format!("{} {text}", name(&world, person));
        campaign(&mut world).events[event].text = text;
        assert_eq!(kind(&world, event), crisis);
    }
    assert_eq!(kind(&world, usize::MAX), None);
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
    let heads = [MindPart::Now, MindPart::Pull, MindPart::Early].map(MindPart::name);
    assert_eq!(
        heads,
        ["Ahora", "Se debate entre", "Le marcó sin que lo recuerde"]
    );
    let said = lines(&world, person);
    for one in &told {
        let line = said.iter().find(|line| line.contains(&one.text));
        let line = line.unwrap_or_else(|| panic!("{one:?} is not in {said:?}"));
        assert!(line.starts_with(one.part.name()) && line.contains(&one.note));
    }
    assert!(!Feeling::Fear.lifts() && Feeling::Hope.lifts());
}
