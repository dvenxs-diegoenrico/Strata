//! Whom or what the page of a mind says a feeling is about, and what it does not give away.
use super::stress::feel;
use super::view::{lines, name, remembers, view};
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
        (Flood, &[], Feeling::Fear, Blame::God, "a Dios".into()),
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
        feel(&mut world, person, feeling, 80);
        let line = &view(&world, person).feelings[0];
        // A theft leads nobody but the thief to whoever did it.
        let known = kind != Crime || actors[0] == person;
        assert_eq!(
            (&line.about, line.event),
            (&about, known.then_some(event)),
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

/// Nor does the page lead them to the event that names the thief: not by what they remember, nor by
/// what they feel, nor by how it changed them. The words stay. Whoever did it may look it up.
#[test]
fn no_event_of_a_page_names_a_thief_to_the_robbed() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 3);
    let (thief, owner, kin) = (people[0], people[1], people[2]);
    for person in [thief, owner, kin] {
        aged(&mut world, person, 30);
    }
    world.people[kin].parents = Some([owner, owner]);
    let text = format!("{} se llevó 9 monedas.", name(&world, thief));
    let campaign_ = campaign(&mut world);
    let crime = campaign_.event_add(EventKind::Crime, Some(0), &[thief, owner], None, text);
    for (person, feeling, blame, side) in [
        (owner, Feeling::Anger, Blame::Ruler, Disposition::Trust),
        (kin, Feeling::Anger, Blame::Ruler, Disposition::Trust),
        (thief, Feeling::Guilt, Blame::Myself, Disposition::Pride),
    ] {
        remembers(&mut world, person, crime, feeling, blame);
        feel(&mut world, person, feeling, 100);
        make(&mut world, person, side, 90);
        let known = (person == thief).then_some(crime);
        let page = view(&world, person);
        assert_eq!(page.memories[0].event, known, "remembered");
        assert_eq!(page.feelings[0].event, known, "felt");
        assert!(!page.feelings[0].about.is_empty());
        assert_eq!(page.changes, [(side, -38, known)], "changed");
        let said = world.campaign().unwrap().mind_lines(&world, person);
        let said = said.unwrap().join("\n");
        let robbery = "desde «Un robo en casa de los suyos» (año 1).";
        assert_eq!(said.contains(robbery), person != thief, "{said}");
        assert_eq!(said.contains(&name(&world, thief)), person == thief);
    }
}

/// The guards name a thief they catch, to everyone; and what took nothing is not told as a robbery.
#[test]
fn a_foiled_theft_is_told_as_it_was() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 3);
    let (thief, owner, kin) = (people[0], people[1], people[2]);
    for person in people {
        aged(&mut world, person, 30);
    }
    world.people[kin].parents = Some([owner, owner]);
    let text = format!("{} intentó llevarse 9 monedas", name(&world, thief));
    let campaign_ = campaign(&mut world);
    let actors = [thief, owner];
    let crime = campaign_.event_add(EventKind::Crime, Some(0), &actors, None, format!("{text}."));
    campaign_.event_add(
        EventKind::Justice,
        Some(0),
        &actors,
        Some(crime),
        "Una multa.".into(),
    );
    for (person, feeling, blame, about) in [
        (
            owner,
            Feeling::Anger,
            Blame::Nobody,
            "por un intento de robo".to_owned(),
        ),
        (
            kin,
            Feeling::Anger,
            Blame::Nobody,
            "por un intento de robo".to_owned(),
        ),
        (
            thief,
            Feeling::Guilt,
            Blame::Myself,
            format!("por haber intentado robar a {}", name(&world, owner)),
        ),
    ] {
        remembers(&mut world, person, crime, feeling, blame);
        feel(&mut world, person, feeling, 100);
        let page = view(&world, person);
        assert_eq!(page.memories[0].text, text);
        assert_eq!(page.memories[0].event, Some(crime));
        assert_eq!(page.feelings[0].about, about);
        assert_eq!(page.feelings[0].event, Some(crime));
    }
}

/// A great feeling says why besides whom it is towards, and so do two towards the same one; of slight
/// ones towards two, whom is enough.
#[test]
fn two_feelings_towards_one_say_why() {
    let mut world = island(1_100);
    let person = neighbours(&world, 0, 1)[0];
    let hunger = tell(&mut world, EventKind::Hunger, 0, &[person]);
    let relief = tell(&mut world, EventKind::Relief, 0, &[]);
    remembers(&mut world, person, hunger, Feeling::Anger, Blame::Ruler);
    for (thanked, [anger, gratitude], now) in [
        (
            Blame::Ruler,
            [200, 80],
            "rabia enorme contra quien gobierna, por el hambre; \
             gratitud leve hacia quien gobierna, por el socorro",
        ),
        (
            Blame::God,
            [200, 100],
            "rabia enorme contra quien gobierna, por el hambre; \
             gratitud fuerte dando gracias a Dios por el socorro",
        ),
        (
            Blame::God,
            [89, 80],
            "rabia leve contra quien gobierna; gratitud leve dando gracias a Dios por el socorro",
        ),
    ] {
        campaign(&mut world).psyche.minds[person]
            .memories
            .truncate(1);
        remembers(&mut world, person, relief, Feeling::Gratitude, thanked);
        feel(&mut world, person, Feeling::Anger, anger);
        feel(&mut world, person, Feeling::Gratitude, gratitude);
        assert_eq!(lines(&world, person)[0], format!("Ahora: {now}."));
    }
}

/// The robbed are angry with a thief for the theft and not for the thief's sentence, and so on: the
/// reason is what was done to whoever feels it.
#[test]
fn a_great_anger_says_what_was_done_to_them() {
    use EventKind::{Bond, Choice, Justice, Rumor};
    for (kind, tone, first, why) in [
        (Justice, -1, true, "por el robo"),
        (Rumor, 0, true, "por lo que se dice en la calle"),
        (Rumor, 0, false, "por un robo"),
        (Bond, -1, true, "por su riña"),
        (Choice, -1, true, "por no haberle ayudado"),
        (Choice, -3, true, "por haberle fallado"),
    ] {
        let mut world = island(1_100);
        let people = neighbours(&world, 0, 2);
        let (person, other) = (people[0], people[1]);
        aged(&mut world, person, 30);
        // Quick to blame, and to anger.
        make(&mut world, person, Disposition::Pride, 200);
        make(&mut world, person, Disposition::Resilience, 60);
        campaign(&mut world).lives[person].traits[4] = 100;
        let actors = if first {
            [other, person]
        } else {
            [person, other]
        };
        let event = tell(&mut world, kind, 0, &actors);
        campaign(&mut world).psyche_tone(event, tone);
        day_ends(&mut world);
        feel(&mut world, person, Feeling::Anger, 100);
        let page = view(&world, person);
        let anger = &page.feelings[0];
        assert_eq!(anger.feeling, Feeling::Anger, "{kind:?}");
        let about = format!("contra {}, {why}", name(&world, other));
        assert_eq!(anger.about, about, "{kind:?} {tone} {first}");
    }
}

/// Losing a post or being passed over is not what they are glad of a post for.
#[test]
fn what_was_lost_is_not_told_as_what_was_won() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 2);
    let (person, judge) = (people[0], people[1]);
    let who = name(&world, person);
    use EventKind::{Career, Politics};
    for (kind, tone, own, other) in [
        (
            Career,
            1,
            "por su oficio".into(),
            format!("por el oficio de {who}"),
        ),
        (
            Career,
            -1,
            "por haber bajado en su oficio".into(),
            format!("por la caída de {who} en su oficio"),
        ),
        (
            Career,
            -2,
            "por el puesto que no le dieron".into(),
            format!("por el puesto que no le dieron a {who}"),
        ),
        (
            Politics,
            1,
            "por su cargo".into(),
            format!("por el cargo de {who}"),
        ),
        (
            Politics,
            -1,
            "por haber perdido su cargo".into(),
            format!("por el cargo que perdió {who}"),
        ),
        (
            Politics,
            -2,
            "por el cargo que no le dieron".into(),
            format!("por el cargo que no le dieron a {who}"),
        ),
    ] {
        let kin = housemate(&world, person);
        let event = tell(&mut world, kind, 0, &[person, judge]);
        for (reader, about) in [(person, &own), (kin, &other)] {
            campaign(&mut world).psyche.minds[reader].memories.clear();
            remembers(&mut world, reader, event, Feeling::Anger, Blame::Nobody);
            campaign(&mut world).psyche.minds[reader].memories[0]
                .latest
                .tone = tone;
            feel(&mut world, reader, Feeling::Anger, 100);
            let said: &String = &view(&world, reader).feelings[0].about;
            assert_eq!(said, about, "{kind:?} {tone}");
        }
    }
}

/// A great feeling with nothing they remember behind it has built up, and the page says so; a slight
/// one needs no reason, and one with a reason gives it.
#[test]
fn a_great_feeling_is_never_left_bare() {
    let mut world = island(1_100);
    let person = neighbours(&world, 0, 1)[0];
    let now = |world: &World| lines(world, person)[0].clone();
    feel(&mut world, person, Feeling::Loneliness, 89);
    assert_eq!(now(&world), "Ahora: soledad leve.");
    feel(&mut world, person, Feeling::Loneliness, 90);
    let grown = "Ahora: soledad fuerte que se ha ido acumulando con el tiempo.";
    assert_eq!(now(&world), grown);
    assert_eq!(view(&world, person).feelings[0].event, None);
    let hunger = tell(&mut world, EventKind::Hunger, 0, &[person]);
    remembers(
        &mut world,
        person,
        hunger,
        Feeling::Loneliness,
        Blame::Nobody,
    );
    assert_eq!(now(&world), "Ahora: soledad fuerte por el hambre.");
    campaign(&mut world).psyche.minds[person].memories.clear();
    world.people[person].died = Some(0);
    let grown = "Al morir: soledad fuerte que se fue acumulando con el tiempo.";
    assert_eq!(now(&world), grown);
}

/// What other rules tell with a nought in it is said otherwise in what someone remembers, and stays
/// as it is in the chronicle.
#[test]
fn nobody_remembers_a_nought() {
    let mut world = island(1_100);
    let person = neighbours(&world, 0, 1)[0];
    for (told, remembered) in [
        (
            "El pósito de Alba vende 0 raciones a precio justo a quienes no podían pagar el pan.",
            "El pósito de Alba vende algo de grano a precio justo a quienes no podían pagar el pan",
        ),
        (
            "El pósito de Alba vende 10 raciones a precio justo a quienes no podían pagar el pan.",
            "El pósito de Alba vende 10 raciones a precio justo a quienes no podían pagar el pan",
        ),
        (
            "Tras el motín, el concejo abre el pósito de Alba: 40 raciones, 0 gratis para quien no tenía nada.",
            "Tras el motín, el concejo abre el pósito de Alba: 40 raciones",
        ),
        (
            "Ana no pudo devolver lo que debía a Luis: le embargan 0 monedas y parte del jornal durante 6 meses; aún debe 90.",
            "Ana no pudo devolver lo que debía a Luis: le embargan parte del jornal durante 6 meses; aún debe 90",
        ),
        (
            "Ana no pudo devolver lo que debía a Luis: le embargan 0 monedas y las 90 que faltan se dan por perdidas.",
            "Ana no pudo devolver lo que debía a Luis: no hay nada que embargarle y las 90 que faltan se dan por perdidas",
        ),
        (
            "Ana no pudo devolver lo que debía a Luis: le embargan 20 monedas y las 90 que faltan se dan por perdidas.",
            "Ana no pudo devolver lo que debía a Luis: le embargan 20 monedas y las 90 que faltan se dan por perdidas",
        ),
        (
            "El incendio golpea Alba (gravedad 2): 0 muertos y 90 de grano quemado.",
            "El incendio golpea Alba (gravedad 2): ningún muerto y 90 de grano quemado",
        ),
        (
            "La guardia de Alba sorprendió a Ana y le impuso 0 monedas de multa; no se llevó nada.",
            "La guardia de Alba sorprendió a Ana y no le impuso multa; no se llevó nada",
        ),
        (
            "La guardia de Alba sorprendió a Ana y le impuso 10 monedas de multa; no se llevó nada.",
            "La guardia de Alba sorprendió a Ana y le impuso 10 monedas de multa; no se llevó nada",
        ),
    ] {
        let event = tell(&mut world, EventKind::Granary, 0, &[]);
        campaign(&mut world).events[event].text = told.into();
        campaign(&mut world).psyche.minds[person].memories.clear();
        remembers(&mut world, person, event, Feeling::Gratitude, Blame::God);
        assert_eq!(view(&world, person).memories[0].text, remembered);
        assert_eq!(world.campaign().unwrap().event(event).unwrap().text, told);
    }
}

/// Grief is for someone; any other feeling is about their death.
#[test]
fn only_grief_is_for_the_dead() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 2);
    let (person, dead) = (people[0], people[1]);
    let death = tell(&mut world, EventKind::Death, 0, &[dead]);
    let relief = tell(&mut world, EventKind::Relief, 0, &[]);
    remembers(&mut world, person, death, Feeling::Anger, Blame::Ruler);
    remembers(&mut world, person, relief, Feeling::Gratitude, Blame::Ruler);
    remembers(&mut world, person, death, Feeling::Grief, Blame::Nobody);
    for (feeling, level) in [
        (Feeling::Anger, 200),
        (Feeling::Gratitude, 100),
        (Feeling::Grief, 50),
    ] {
        feel(&mut world, person, feeling, level);
    }
    let name = name(&world, dead);
    let page = view(&world, person);
    let about: Vec<_> = page.feelings.iter().map(|line| &*line.about).collect();
    assert_eq!(
        about,
        [
            format!("contra quien gobierna, por la muerte de {name}"),
            "hacia quien gobierna, por el socorro".to_owned(),
            format!("por {name}"),
        ]
    );
}
