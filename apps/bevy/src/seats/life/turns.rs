//! The turns of a life that happen out of doors: a wedding, and a burial.
use super::props::{building, form, outdoors, outdoors_eye, thing};
use super::{Scene, Seen};
use crate::kit::figures::Trade;
use crate::seats::furniture::Thing;
use crate::seats::ground::Ground;
use crate::seats::set::{round, toward, Gesture, Prop, Set};

pub fn wedding(seen: &Seen) -> Set {
    let mut props = outdoors(seen, Ground::Meadow, true);
    let spot = [0.0, 0.0, -0.03];
    props.push(thing(seen, Thing::Arch, [0.0, 0.0, -0.07], 0.0));
    props.push(thing(seen, Thing::Table(3), [0.24, 0.0, -0.08], -0.5));
    props.push(thing(seen, Thing::Vase, [0.205, 0.034, -0.095], 0.0));
    props.push(Prop::kit(
        building(seen, "chapel"),
        [-0.42, 0.0, -0.42],
        0.6,
    ));
    for (n, (x, z)) in [(-0.13, -0.11), (0.12, -0.12), (-0.2, 0.0), (0.19, 0.05)]
        .into_iter()
        .enumerate()
    {
        props.push(Prop::kit("nature_flowers", [x, 0.0, z], n as f32));
    }
    let mut actors = vec![seen.plain(seen.id, Gesture::Talk, [-0.034, 0.0, -0.045], 0.95)];
    if let Some(partner) = seen.partner() {
        actors.push(seen.plain(partner, Gesture::Listen, [0.034, 0.0, -0.045], -0.95));
    }
    // (Whoever marries does not also say the words: a priest who is one of the two stands as that.)
    let wed = [Some(seen.id), seen.partner()];
    if let Some(priest) = seen
        .professional(Trade::Faith)
        .filter(|id| !wed.contains(&Some(*id)))
    {
        actors.push(seen.actor(priest, Gesture::Preach, [0.0, 0.0, -0.09], 0.0));
    }
    // Family first, then friends, in two wings that leave the middle to the couple.
    let mut guests: Vec<usize> = seen
        .close()
        .into_iter()
        .filter(|&id| seen.alive(id) && Some(id) != seen.partner() && seen.age(id) >= 3)
        .collect();
    let friends = seen.neighbours(true, 8);
    guests.extend(
        friends
            .iter()
            .filter(|id| !guests.contains(id))
            .collect::<Vec<_>>(),
    );
    let mut taken: Vec<usize> = actors.iter().map(|actor| actor.id).collect();
    // Each once: somebody can be close in two ways.
    guests.retain(|id| {
        let new = !taken.contains(id);
        taken.push(*id);
        new
    });
    for (n, id) in guests.into_iter().take(8).enumerate() {
        let side = if n % 2 == 0 { -1.0 } else { 1.0 };
        let turn = side * (0.15 + 0.05 * (n / 2) as f32);
        let at = round(spot, [0.155, 0.13], turn);
        let gesture = if n % 3 == 2 {
            Gesture::Listen
        } else {
            Gesture::Cheer
        };
        actors.push(seen.plain(id, gesture, at, toward(at, spot)));
    }
    Set {
        props,
        actors,
        eye: outdoors_eye(0.46),
        indoors: false,
        names: Vec::new(),
    }
}

/// The burial ground: of the followed life itself when it ends, or of whom it has lost.
pub fn grave(seen: &Seen, scene: Scene) -> Set {
    let mut props = outdoors(seen, Ground::Meadow, false);
    props.push(Prop::kit(building(seen, "chapel"), [-0.38, 0.0, -0.4], 0.5));
    let spot = [0.0, 0.0, 0.0];
    props.push(Prop::kit("prop_grave_cross", spot, 0.0));
    // The family's older graves, up to as many as it has.
    let dead = seen
        .close()
        .into_iter()
        .filter(|&id| !seen.alive(id) && Some(id) != seen.lost())
        .count();
    let rows = [
        (-0.13, -0.13),
        (0.0, -0.16),
        (0.13, -0.14),
        (-0.24, -0.1),
        (0.25, -0.08),
    ];
    for (n, (x, z)) in rows.into_iter().take(dead).enumerate() {
        props.push(Prop::kit(
            "prop_grave",
            [x, 0.0, z],
            0.12 * (n as f32 - 2.0),
        ));
    }
    for (n, (x, z)) in [(-0.05, 0.035), (0.052, 0.03)].into_iter().enumerate() {
        props.push(Prop::kit("nature_flowers", [x, 0.0, z], n as f32).sized(0.7));
    }
    props.push(Prop::kit(form(seen, "prop_lamp"), [0.17, 0.0, -0.05], 0.0));
    let mut mourners: Vec<usize> = if scene == Scene::Mourning {
        vec![seen.id]
    } else {
        Vec::new()
    };
    let kin = seen.household().into_iter().chain(seen.close());
    for id in kin.chain(seen.neighbours(true, 2)) {
        if seen.alive(id) && seen.age(id) >= 4 && !mourners.contains(&id) {
            mourners.push(id);
        }
    }
    let mut actors = Vec::new();
    for (n, id) in mourners.into_iter().take(7).enumerate() {
        let side = if n % 2 == 0 { -1.0 } else { 1.0 };
        let turn = side * (0.17 + 0.07 * (n / 2) as f32);
        let at = round(spot, [0.105, 0.085], turn);
        let gesture = match n {
            0 | 3 => Gesture::Grieve,
            1 => Gesture::Pray,
            _ => Gesture::Listen,
        };
        actors.push(seen.plain(id, gesture, at, toward(at, spot)));
    }
    if let Some(priest) = seen.professional(Trade::Faith) {
        if actors.iter().all(|actor| actor.id != priest) {
            actors.push(seen.actor(priest, Gesture::Preach, [0.0, 0.0, -0.085], 0.0));
        }
    }
    Set {
        props,
        actors,
        eye: outdoors_eye(0.42),
        indoors: false,
        names: Vec::new(),
    }
}
