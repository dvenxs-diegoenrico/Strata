//! Stories of thefts and of those who can't stand each other.
use strata_sim::campaign::EventKind;

use super::super::furniture::Thing;
use super::super::ground::Ground;
use super::super::life::props::{building, form, outdoors, thing};
use super::super::set::{toward, Gesture, Prop, Set};
use super::told::{eye, scene, under, wings, Told};
use crate::scenery::Home;

/// The two face to face in the square, and the town that has to choose where to stand.
pub fn rivals(told: &Told) -> Set {
    let host = &told.host;
    let (a, b) = (told.story.cast[0], told.story.cast[1]);
    let mut props = outdoors(host, Ground::Plaza, true);
    props.push(Prop::kit(form(host, "prop_well"), [0.0, 0.0, -0.17], 0.2));
    props.push(Prop::kit(form(host, "prop_lamp"), [-0.24, 0.0, -0.15], 0.0));
    let mut actors = Vec::new();
    let mut names = Vec::new();
    for (id, other, x) in [(a, b, -0.05_f32), (b, a, 0.05)] {
        let at = [x, 0.0, 0.015];
        actors.push(told.person(id, Gesture::Argue, at, -x.signum() * 1.25));
        let opinion = told.campaign.life(id).and_then(|life| {
            let held = life.opinions.iter().find(|(who, _)| *who == other);
            held.map(|(_, opinion)| *opinion)
        });
        let words = opinion.map_or(String::new(), |n| format!("\nopina {n}"));
        names.push(([x * 1.35, 0.0, 0.045], format!("{}{words}", told.name(id))));
    }
    for (n, &id) in told.folk(8, &[a, b]).iter().enumerate() {
        let side = if n % 2 == 0 { -1.0 } else { 1.0 };
        let (row, place) = (n / 2 / 2, n / 2 % 2);
        let at = [
            side * (0.155 + 0.052 * row as f32),
            0.0,
            -0.065 + 0.075 * place as f32 + 0.02 * row as f32,
        ];
        let gesture = if n % 4 < 2 {
            Gesture::Listen
        } else {
            Gesture::Talk
        };
        actors.push(told.person(id, gesture, at, toward(at, [0.0; 3])));
    }
    scene(
        props,
        actors,
        names,
        eye([0.0, 0.07, -0.02], 0.52, 0.25),
        false,
    )
}

/// The house of a friend, its chest open and empty, and the friend on the way out.
pub fn betrayal(told: &Told) -> Set {
    let host = &told.host;
    let (thief, victim) = (told.story.cast[0], told.story.cast[1]);
    let mut props = outdoors(host, Ground::Yard, true);
    let house = Home::House.in_look(host.look).model();
    props.push(Prop::kit(house, [-0.17, 0.0, -0.15], 0.35));
    // The table and the two seats where they used to sit.
    props.push(thing(host, Thing::Table(1), [0.045, 0.0, -0.06], 0.1));
    for (x, z) in [(-0.02, -0.055), (0.11, -0.055)] {
        props.push(thing(host, Thing::Stool, [x, 0.0, z], 0.0));
    }
    props.push(thing(host, Thing::Chest(0), [-0.115, 0.0, 0.0], 0.4).sized(1.25));
    let (left, robbed) = ([0.17, 0.0, 0.035], [-0.055, 0.0, 0.03]);
    let mut actors = vec![told.person(victim, Gesture::Grieve, robbed, 0.9)];
    let walk = told.person(thief, Gesture::Carry, left, 1.4);
    actors.push(walk);
    let names = vec![
        (under(left), format!("{}\nse lo lleva", told.name(thief))),
        (under(robbed), format!("{}\nlo sabe", told.name(victim))),
    ];
    scene(
        props,
        actors,
        names,
        eye([0.02, 0.07, -0.03], 0.5, 0.26),
        false,
    )
}

/// Two houses, each with its chest open, and each neighbour coming out of the other's.
pub fn swapped(told: &Told) -> Set {
    let host = &told.host;
    let mut props = outdoors(host, Ground::Yard, true);
    let house = Home::House.in_look(host.look).model();
    let mut actors = Vec::new();
    let mut names = Vec::new();
    // The one who began it goes in front.
    let answer = told.story.cast[0];
    let began = told.story.cast[1];
    let crimes: Vec<u32> = told
        .events()
        .filter(|event| event.kind == EventKind::Crime)
        .map(|event| event.day)
        .collect();
    let (first, second) = (
        crimes.first().copied().unwrap_or(told.day),
        crimes.last().copied().unwrap_or(told.day),
    );
    for (id, x, z, day, order) in [
        (began, 0.2_f32, 0.055, first, "primero"),
        (answer, -0.2, -0.005, second, "después"),
    ] {
        props.push(Prop::kit(house, [-x * 1.15, 0.0, -0.17], x.signum() * 0.4));
        props.push(
            thing(
                host,
                Thing::Chest(0),
                [-x * 0.98, 0.0, -0.045],
                x.signum() * 0.5,
            )
            .sized(1.15),
        );
        // Each carries off what was the other's, along a path of their own.
        let from = [-x * 0.55, 0.0, z];
        actors.push(
            told.person_on(id, day, Gesture::Carry, from, x.signum() * 1.5)
                .walking([x * 0.55, 0.0, z], 7.0),
        );
        names.push(([x * 0.85, 0.0, 0.06], format!("{}\n{order}", told.name(id))));
    }
    scene(
        props,
        actors,
        names,
        eye([0.0, 0.075, -0.04], 0.56, 0.3),
        false,
    )
}

/// The town round someone who did not do it, and behind everyone, whoever did: not when it was a
/// child, whom the story leaves out.
pub fn innocent(told: &Told) -> Set {
    let host = &told.host;
    let cast = &told.story.cast;
    let blamed = cast[0];
    let (thief, victim) = match cast[1..] {
        [thief, victim] => (Some(thief), Some(victim)),
        _ => (None, cast.get(1).copied()),
    };
    let mut props = outdoors(host, Ground::Plaza, true);
    props.push(Prop::kit(building(host, "civic"), [-0.1, 0.0, -0.45], 0.1));
    let centre = [0.0, 0.0, 0.0];
    let folk = told.folk(9, cast);
    let mut actors = wings(told, &folk, centre, 0.125, &[Gesture::Argue, Gesture::Talk]);
    actors.push(told.person(blamed, Gesture::Grieve, centre, 0.0));
    let mut names = vec![(under(centre), format!("{}\nno fue", told.name(blamed)))];
    if let Some(victim) = victim.filter(|&id| told.lived(id)) {
        let at = [-0.075, 0.0, -0.075];
        actors.push(told.person(victim, Gesture::Argue, at, toward(at, centre)));
    }
    if let Some(thief) = thief.filter(|&id| told.lived(id)) {
        let at = [0.235, 0.0, -0.09];
        props.push(Prop::kit("prop_sacks", [0.275, 0.0, -0.11], 0.3).sized(0.7));
        actors.push(told.person(thief, Gesture::Idle, at, 0.5));
        names.push((under(at), format!("{}\nfue", told.name(thief))));
    }
    scene(
        props,
        actors,
        names,
        eye([0.02, 0.08, -0.04], 0.6, 0.3),
        false,
    )
}
