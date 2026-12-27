//! What happens in the square: a calm day or a protest, a new ruler, a law read aloud, those who
//! rise and those who go to war.
use strata_sim::campaign::EventKind;

use super::super::furniture::{Thing, DAIS};
use super::super::ground::Ground;
use super::super::life::props::{building, form, outdoors, thing};
use super::super::set::{toward, Gesture, Prop, Set, What};
use super::people::{crowd, eye, outside, person};
use super::Reign;

/// The square before the hall of the town.
fn square(reign: &Reign) -> Vec<Prop> {
    let host = &reign.host;
    let mut props = outdoors(host, Ground::Plaza, true);
    props.push(Prop::kit(building(host, "civic"), [0.0, 0.0, -0.42], 0.0));
    props.push(Prop::kit(form(host, "prop_lamp"), [-0.27, 0.0, -0.12], 0.0));
    props
}

pub fn street(reign: &Reign) -> Set {
    let host = &reign.host;
    let unrest = reign.campaign.unrest(reign.town);
    let mut props = square(reign);
    if unrest < 100 {
        props.push(Prop::kit(form(host, "prop_well"), [0.2, 0.0, -0.1], 0.3));
        props.push(Prop::kit(
            form(host, "prop_stall"),
            [-0.15, 0.0, -0.09],
            0.35,
        ));
        props.push(Prop::kit("animal_dog", [0.055, 0.0, 0.085], 0.8));
        let spots = [
            ([-0.145, 0.0, 0.0], Gesture::Buy, 2.9),
            ([-0.02, 0.0, 0.02], Gesture::Talk, 1.2),
            ([0.045, 0.0, 0.03], Gesture::Listen, -1.2),
            ([0.17, 0.0, -0.015], Gesture::Idle, -0.4),
            ([-0.09, 0.0, 0.08], Gesture::Idle, 0.5),
            ([0.125, 0.0, 0.07], Gesture::Rest, -0.6),
        ];
        let mut actors = Vec::new();
        for (&id, (at, gesture, yaw)) in reign.grown.iter().zip(spots) {
            actors.push(person(reign, id, gesture, at, yaw));
        }
        if let Some(&id) = reign.grown.get(spots.len()) {
            let walk = person(reign, id, Gesture::Walk, [-0.22, 0.0, -0.04], 0.0);
            actors.push(walk.walking([0.22, 0.0, -0.035], 13.0));
        }
        let small = reign
            .living
            .iter()
            .copied()
            .filter(|&id| (4..=11).contains(&reign.age(id)));
        for (id, x) in small.zip([0.09, 0.02]) {
            actors.push(person(reign, id, Gesture::Cheer, [x, 0.0, 0.105], -0.3));
        }
        return outside(props, actors, eye([0.0, 0.092, -0.07], 0.56, 0.26));
    }
    // They come down the square from the hall, more of them the worse it is.
    let count = (3 + unrest as usize / 40).min(24);
    let mut actors = Vec::new();
    for (n, &id) in reign.grown.iter().take(count).enumerate() {
        let (row, place) = (n / 6, n % 6);
        let side = if place % 2 == 0 { 1.0 } else { -1.0 };
        let luck = (crate::relief::scatter(id) % 100) as f32 / 100.0 - 0.5;
        let x =
            side * (0.031 + 0.062 * (place / 2) as f32) + 0.016 * luck + 0.014 * (row % 2) as f32;
        let at = [x, 0.0, 0.09 - 0.056 * row as f32 + 0.012 * luck];
        let gesture = match (unrest, n % 3) {
            (300.., 0) => Gesture::Cheer,
            (300.., _) => Gesture::Argue,
            (_, 0) => Gesture::Talk,
            _ => Gesture::Listen,
        };
        let yaw = if unrest >= 300 {
            luck * 0.8
        } else {
            side * -1.1
        };
        actors.push(person(reign, id, gesture, at, yaw));
    }
    if unrest >= 300 {
        for x in [-0.205, 0.215] {
            props.push(Prop::kit("tool_banner", [x, 0.0, 0.04], x));
        }
    }
    outside(props, actors, eye([0.0, 0.092, -0.07], 0.56, 0.3))
}

/// The first days of a rule: before the chair in the open, with the town round it.
pub fn accession(reign: &Reign) -> Set {
    let host = &reign.host;
    let mut props = square(reign);
    props.push(thing(
        host,
        Thing::Throne(reign.firm()),
        [0.0, 0.0, -0.11],
        0.0,
    ));
    for (x, z) in [(-0.095, -0.1), (0.095, -0.1)] {
        props.push(Prop::kit("nature_flowers", [x, 0.0, z], x * 9.0));
    }
    let loved = reign.seat.legitimacy as usize;
    let gestures: &[Gesture] = match reign.firm() {
        3 => &[Gesture::Cheer, Gesture::Cheer, Gesture::Listen],
        2 => &[Gesture::Cheer, Gesture::Listen, Gesture::Listen],
        _ => &[Gesture::Listen, Gesture::Argue, Gesture::Listen],
    };
    let mut actors = crowd(reign, &reign.grown, 6 + loved / 90, gestures);
    if let Some(id) = reign.ruler {
        let at = [0.0, DAIS, -0.072];
        actors.push(person(reign, id, Gesture::Preach, at, 0.0));
    }
    outside(props, actors, eye([0.0, 0.09, -0.08], 0.64, 0.32))
}

/// A law read to the town, and how it takes it.
pub fn law(reign: &Reign) -> Set {
    let host = &reign.host;
    let mut props = square(reign);
    props.push(thing(host, Thing::Board, [0.0, 0.0, -0.13], 0.0).sized(1.25));
    props.push(Prop::new(What::Step, [0.0, 0.0, -0.065], 0.0));
    let turned_down = reign
        .latest(EventKind::Law)
        .is_some_and(|event| event.text.contains("rechazada"));
    let gestures: &[Gesture] = if turned_down {
        &[Gesture::Argue, Gesture::Listen, Gesture::Argue]
    } else {
        &[Gesture::Listen, Gesture::Talk, Gesture::Cheer]
    };
    let mut actors = crowd(reign, &reign.grown, 14, gestures);
    if let Some(id) = reign.ruler {
        actors.push(person(
            reign,
            id,
            Gesture::Preach,
            [0.0, 0.004, -0.065],
            0.0,
        ));
    }
    outside(props, actors, eye([0.0, 0.09, -0.08], 0.62, 0.32))
}

/// Those who have risen, behind what they have piled up, and who leads them.
pub fn rising(reign: &Reign) -> Set {
    let mut props = square(reign);
    for (x, yaw) in [(-0.13, 0.12), (0.13, -0.12)] {
        props.push(Prop::kit("disaster_barricade", [x, 0.0, -0.14], yaw));
    }
    for x in [-0.085, 0.085] {
        props.push(Prop::kit("prop_brazier", [x, 0.0, -0.095], 0.0));
    }
    props.push(Prop::kit("tool_banner", [0.045, 0.0, -0.075], 0.3));
    props.push(Prop::new(What::Step, [0.0, 0.0, -0.06], 0.0));
    let leader = reign
        .campaign
        .rebellion(reign.town)
        .map(|rising| rising.organizer);
    let leader = leader.filter(|id| reign.living.contains(id) && Some(*id) != reign.ruler);
    let ids: Vec<usize> = reign
        .grown
        .iter()
        .copied()
        .filter(|&id| Some(id) != leader)
        .collect();
    let mut actors = crowd(
        reign,
        &ids,
        18,
        &[Gesture::Cheer, Gesture::Argue, Gesture::Argue],
    );
    let mut names = Vec::new();
    if let Some(id) = leader {
        let at = [0.0, 0.004, -0.06];
        actors.push(person(reign, id, Gesture::Preach, at, 0.0));
        names.push((
            [0.0, 0.0, -0.03],
            format!("{}\nlos encabeza", reign.world.person(id).name(id)),
        ));
    }
    let mut set = outside(props, actors, eye([0.0, 0.09, -0.07], 0.66, 0.32));
    set.names = names;
    set
}

/// The camp of those who go to war, with the ruler before them.
pub fn war(reign: &Reign) -> Set {
    let mut props = outdoors(&reign.host, Ground::Meadow, true);
    props.push(Prop::kit("disaster_war_camp", [-0.2, 0.0, -0.24], 0.4));
    props.push(Prop::kit("disaster_barricade", [0.24, 0.0, -0.17], -0.5));
    props.push(Prop::kit("prop_brazier", [0.075, 0.0, -0.09], 0.0));
    let fit = |id: &usize| (16..=45).contains(&reign.age(*id));
    let mut actors = Vec::new();
    for (n, id) in reign.grown.iter().copied().filter(fit).take(10).enumerate() {
        let (row, place) = (n / 5, n % 5);
        let at = [
            -0.17 + 0.062 * place as f32 + 0.02 * row as f32,
            0.0,
            0.055 - 0.065 * row as f32,
        ];
        actors.push(person(reign, id, Gesture::Stand, at, 0.75));
        // Each with a spear at the right hand, stuck in the ground.
        props.push(Prop::kit(
            "tool_spear",
            [at[0] - 0.021, 0.0, at[2] + 0.012],
            0.0,
        ));
    }
    if let Some(id) = reign.ruler {
        let at = [0.17, 0.0, 0.03];
        actors.push(person(
            reign,
            id,
            Gesture::Preach,
            at,
            toward(at, [-0.05, 0.0, 0.06]),
        ));
        props.push(Prop::kit("tool_banner", [0.205, 0.0, 0.01], -0.4));
    }
    outside(props, actors, eye([0.0, 0.08, -0.06], 0.56, 0.27))
}
