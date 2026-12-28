//! Stories of those who rule.
use strata_sim::campaign::EventKind;
use strata_sim::demo_world::TOWN_NAMES;

use super::super::furniture::{Thing, DAIS};
use super::super::ground::Ground;
use super::super::life::props::{building, outdoors, thing, walls};
use super::super::room::Use;
use super::super::set::{toward, Gesture, Prop, Set};
use super::told::{crowned, eye, graves, scene, under, wings, year, Told};

/// The square before the hall.
fn square(told: &Told) -> Vec<Prop> {
    let host = &told.host;
    let mut props = outdoors(host, Ground::Plaza, true);
    props.push(Prop::kit(building(host, "civic"), [0.0, 0.0, -0.43], 0.0));
    props
}

/// Those of one blood who held the chair one after another, each as they were the day they took
/// it: the first far off and the last by the chair.
pub fn dynasty(told: &Told) -> Set {
    /// Those who fit, the last ones.
    const MOST: usize = 6;
    let mut props = square(told);
    let chair = [0.2, 0.0, -0.13];
    props.push(thing(&told.host, Thing::Throne(3), chair, -0.35));
    let line: Vec<_> = told.events().collect();
    let line = &line[line.len().saturating_sub(MOST)..];
    let count = line.len().max(2);
    let mut actors = Vec::new();
    let mut names = Vec::new();
    for (n, event) in line.iter().enumerate() {
        let Some(&id) = event.actors.first() else {
            continue;
        };
        let last = n + 1 == line.len();
        // In two rows by turns, so that no name covers the next.
        let near = if n % 2 == 0 { 0.035 } else { -0.035 };
        let at = if last {
            [chair[0] - 0.013, DAIS, chair[2] + 0.042]
        } else {
            // The last ones by the chair, whatever their number.
            [0.1 - 0.085 * (count - 2 - n) as f32, 0.0, near]
        };
        let gesture = if last { Gesture::Preach } else { Gesture::Idle };
        let yaw = if last { -0.25 } else { 0.3 };
        actors.push(crowned(told.person_on(id, event.day, gesture, at, yaw)));
        let foot = if last {
            [chair[0], 0.0, chair[2] + 0.085]
        } else {
            under(at)
        };
        names.push((foot, format!("{}\n{}", told.name(id), year(event.day))));
        if n > 0 && !last {
            props.push(Prop::kit(
                "nature_flowers",
                [at[0] - 0.06, 0.0, at[2] - 0.05],
                n as f32,
            ));
        }
    }
    scene(
        props,
        actors,
        names,
        eye([0.0, 0.075, -0.05], 0.68, 0.28),
        false,
    )
}

/// Whoever led the rising, before the chair it won and what it piled up to win it.
pub fn risen(told: &Told) -> Set {
    let host = &told.host;
    let mut props = square(told);
    props.push(thing(host, Thing::Throne(1), [0.0, 0.0, -0.12], 0.0));
    for (x, yaw) in [(-0.17, 0.3), (0.17, -0.3)] {
        props.push(Prop::kit("disaster_barricade", [x, 0.0, -0.15], yaw));
    }
    for (x, z) in [
        (-0.105, -0.075),
        (0.105, -0.075),
        (0.27, 0.03),
        (-0.27, 0.03),
    ] {
        props.push(Prop::kit("tool_banner", [x, 0.0, z], -x * 2.0));
    }
    let lead = told.story.cast[0];
    let folk = told.folk(18, &[lead]);
    let gestures = [Gesture::Cheer, Gesture::Cheer, Gesture::Argue];
    let mut actors = wings(told, &folk, [0.0, 0.0, -0.06], 0.14, &gestures);
    actors.push(told.ruler(lead, Gesture::Preach, [0.0, DAIS, -0.08], 0.0));
    let names = vec![([0.0, 0.0, -0.03], format!("{}\ngobierna", told.name(lead)))];
    scene(
        props,
        actors,
        names,
        eye([0.0, 0.09, -0.07], 0.66, 0.32),
        false,
    )
}

/// The one who takes the chair, and the one who leaves the hall with what they can carry.
pub fn fallen(told: &Told) -> Set {
    let host = &told.host;
    let (old, new) = (told.story.cast[0], told.story.cast[1]);
    let chair = [0.0, 0.0, -0.13];
    let mut props = walls(host, Use::Hall);
    props.extend([
        thing(host, Thing::Throne(1), chair, 0.0),
        thing(host, Thing::Rug, [0.0, 0.0, 0.03], 0.0).sized(1.4),
        thing(host, Thing::Chest(1), [0.15, 0.0, -0.14], -0.2).sized(1.4),
    ]);
    let folk = told.folk(9, &[old, new]);
    let gestures = [Gesture::Argue, Gesture::Listen, Gesture::Talk];
    let mut actors = Vec::new();
    for (n, &id) in folk.iter().enumerate() {
        let side = if n % 2 == 0 { -1.0 } else { 1.0 };
        let at = [
            side * (0.13 + 0.05 * (n / 2 % 2) as f32),
            0.0,
            -0.07 + 0.047 * (n / 2) as f32,
        ];
        actors.push(told.person(id, gestures[n % 3], at, -side * 1.2));
    }
    actors.push(told.ruler(new, Gesture::Talk, [0.0, DAIS, -0.09], 0.0));
    let mut names = vec![(
        [0.0, 0.0, -0.045],
        format!("{}\ntoma el gobierno", told.name(new)),
    )];
    if told.lived(old) {
        let away = [0.095, 0.0, 0.075];
        let walk = told.person(old, Gesture::Grieve, away, 0.7);
        actors.push(walk);
        names.push((under(away), format!("{}\nlo pierde", told.name(old))));
    }
    scene(
        props,
        actors,
        names,
        eye([0.0, 0.08, -0.04], 0.66, 0.42),
        true,
    )
}

/// A ruler before the graves of both parents, with the hall behind.
pub fn orphan(told: &Told) -> Set {
    let host = &told.host;
    let lead = told.story.cast[0];
    let parents = told.parents(lead);
    let mut props = outdoors(host, Ground::Meadow, true);
    props.push(Prop::kit(building(host, "civic"), [0.3, 0.0, -0.45], -0.35));
    let row = [-0.06, 0.0, -0.05];
    props.extend(graves(row, parents.len(), 0.11));
    for x in [-0.115, -0.005] {
        props.push(Prop::kit("nature_flowers", [x, 0.0, -0.012], x * 9.0).sized(0.42));
    }
    let at = [0.115, 0.0, 0.0];
    let mut actors = vec![told.ruler(lead, Gesture::Grieve, at, toward(at, row))];
    // The watch that goes with whoever rules keeps its distance.
    for (&id, x) in told.folk(3, &[lead]).iter().zip([0.225, 0.275, 0.25]) {
        let at = [x, 0.0, -0.06 + 0.3 * (x - 0.225)];
        actors.push(told.person(id, Gesture::Listen, at, -1.2));
    }
    let mut names = vec![(
        under(at),
        format!("{}\ngobierna con {} años", told.name(lead), told.age(lead)),
    )];
    for (&id, x) in parents.iter().zip([-0.115, -0.005]) {
        let end = told.died(id).map_or(String::new(), year);
        names.push(([x, 0.0, 0.0], format!("{}\n{end}", told.name(id))));
    }
    scene(
        props,
        actors,
        names,
        eye([0.05, 0.065, -0.02], 0.52, 0.24),
        false,
    )
}

/// Two chairs and one blood: both rulers, or the same one between the two.
pub fn thrones(told: &Told) -> Set {
    let host = &told.host;
    let mut props = outdoors(host, Ground::Plaza, false);
    let offices: Vec<_> = told
        .events()
        .filter(|event| event.kind == EventKind::Politics)
        .collect();
    let places = [-0.15_f32, 0.15];
    let mut actors = Vec::new();
    let mut names = Vec::new();
    let alone = told.story.cast.len() == 1;
    for (event, x) in offices.iter().zip(places) {
        let town = event.town.unwrap_or(told.town);
        props.push(Prop::kit(
            building(host, "civic"),
            [x * 1.9, 0.0, -0.42],
            -x * 1.6,
        ));
        props.push(thing(host, Thing::Throne(3), [x, 0.0, -0.11], -x * 1.4));
        props.push(Prop::kit("tool_banner", [x * 1.55, 0.0, -0.1], -x));
        let who = event.actors.first().copied().filter(|_| !alone);
        if let Some(id) = who.filter(|&id| told.lived(id)) {
            let at = [x - 0.09 * x, DAIS, -0.071];
            actors.push(told.ruler(id, Gesture::Talk, at, -x * 5.0));
            names.push((
                [x, 0.0, -0.02],
                format!("{}\n{}", told.name(id), TOWN_NAMES[town]),
            ));
        } else {
            names.push((
                [x, 0.0, -0.02],
                format!("{}\n{}", TOWN_NAMES[town], year(event.day)),
            ));
        }
    }
    if alone {
        let id = told.story.cast[0];
        actors.push(told.ruler(id, Gesture::Preach, [0.0, 0.0, -0.02], 0.0));
        names.push((
            [0.0, 0.0, 0.015],
            format!("{}\ngobierna los dos", told.name(id)),
        ));
    }
    let used: Vec<usize> = actors.iter().map(|actor| actor.id).collect();
    for (n, &id) in told.folk(6, &used).iter().enumerate() {
        let side = if n % 2 == 0 { -1.0 } else { 1.0 };
        let at = [
            side * (0.235 + 0.02 * (n / 2) as f32),
            0.0,
            -0.02 + 0.045 * (n / 2) as f32,
        ];
        actors.push(told.person(id, Gesture::Listen, at, -side * 1.9));
    }
    scene(
        props,
        actors,
        names,
        eye([0.0, 0.08, -0.05], 0.66, 0.28),
        false,
    )
}
