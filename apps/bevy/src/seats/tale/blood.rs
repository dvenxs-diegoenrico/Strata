//! Stories of couples and families.
use strata_sim::campaign::{DeathCause, EventKind};

use super::super::furniture::Thing;
use super::super::ground::Ground;
use super::super::life::props::{building, form, outdoors, thing};
use super::super::set::{round, toward, Gesture, Prop, Set};
use super::told::{eye, grave_places, graves, scene, wings, year, Told};
use crate::scenery::Home;

/// Those of a list who lived that day and could stand, each once.
fn there(told: &Told, ids: impl IntoIterator<Item = usize>, but: &[usize]) -> Vec<usize> {
    let mut out: Vec<usize> = Vec::new();
    for id in ids {
        let fits = told.lived(id) && told.age(id) >= 3;
        if fits && !but.contains(&id) && !out.contains(&id) {
            out.push(id);
        }
    }
    out
}

/// Two graves under one tree, and those who came from them.
pub fn together(told: &Told) -> Set {
    let host = &told.host;
    let (a, b) = (told.story.cast[0], told.story.cast[1]);
    let mut props = outdoors(host, Ground::Meadow, true);
    props.push(Prop::kit("nature_oak", [0.0, 0.0, -0.15], 0.8).sized(1.7));
    let row = [0.0, 0.0, -0.045];
    props.extend(graves(row, 2, 0.062));
    for (n, x) in [-0.07, -0.02, 0.03, 0.075].into_iter().enumerate() {
        props.push(Prop::kit("nature_flowers", [x, 0.0, -0.005], n as f32).sized(0.42));
    }
    let family = there(told, told.descendants(a, 12), &[a, b]);
    let gestures = [Gesture::Grieve, Gesture::Pray, Gesture::Listen];
    let actors = wings(told, &family, row, 0.125, &gestures);
    let names = [(a, -0.08), (b, 0.08)]
        .map(|(id, x)| {
            let words = format!(
                "{}\n{} años",
                told.name(id),
                told.age_on(id, told.died(id).unwrap_or(told.day))
            );
            ([x, 0.0, 0.012], words)
        })
        .into();
    scene(
        props,
        actors,
        names,
        eye([0.0, 0.075, -0.03], 0.5, 0.24),
        false,
    )
}

/// A wedding with a family on each side: those who blamed one another are still at it.
pub fn enemies(told: &Told) -> Set {
    let host = &told.host;
    let (a, b) = (told.story.cast[0], told.story.cast[1]);
    let mut props = outdoors(host, Ground::Meadow, true);
    props.push(thing(host, Thing::Arch, [0.0, 0.0, -0.075], 0.0));
    props.push(Prop::kit(building(host, "chapel"), [-0.4, 0.0, -0.42], 0.6));
    for (n, (x, z)) in [(-0.1, -0.12), (0.1, -0.12)].into_iter().enumerate() {
        props.push(Prop::kit("nature_flowers", [x, 0.0, z], n as f32));
    }
    let blame = told.first(EventKind::Rumor);
    let sore: &[usize] = blame.map_or(&[], |event| &event.actors);
    let mut actors = Vec::new();
    let mut names = Vec::new();
    for (id, side) in [(a, -1.0_f32), (b, 1.0)] {
        let at = [side * 0.03, 0.0, -0.045];
        let gesture = if side < 0.0 {
            Gesture::Talk
        } else {
            Gesture::Listen
        };
        actors.push(told.person(id, gesture, at, -side * 0.95));
        names.push(([side * 0.055, 0.0, -0.015], told.name(id)));
        // Parents first, then their other children.
        let parents = told.parents(id);
        let kin = parents.iter().copied();
        let siblings = parents.iter().flat_map(|&parent| told.children(parent));
        let kin = there(told, kin.chain(siblings), &[a, b]);
        for (n, &other) in kin.iter().take(5).enumerate() {
            let at = [
                side * (0.135 + 0.055 * (n % 2) as f32),
                0.0,
                -0.05 + 0.05 * (n / 2) as f32 + 0.02 * (n % 2) as f32,
            ];
            if actors.iter().any(|actor| actor.id == other) {
                continue;
            }
            let bitter = sore.contains(&other);
            let gesture = match n {
                _ if bitter => Gesture::Argue,
                0 | 3 => Gesture::Cheer,
                _ => Gesture::Listen,
            };
            // Whoever blamed the other house looks at it, not at the couple.
            let look = if bitter {
                [-at[0], 0.0, at[2]]
            } else {
                [0.0, 0.0, -0.045]
            };
            actors.push(told.person(other, gesture, at, toward(at, look)));
            if bitter {
                let role = if sore[0] == other {
                    "culpaba"
                } else {
                    "señalado"
                };
                names.push((
                    [at[0] * 1.12, 0.0, at[2] + 0.03],
                    format!("{}\n{role}", told.name(other)),
                ));
            }
        }
    }
    // Neighbours fill the places that the families leave.
    let mut there: Vec<usize> = actors.iter().map(|actor| actor.id).collect();
    there.extend([a, b]);
    let folk = told.folk(9usize.saturating_sub(actors.len()), &there);
    let gestures = [Gesture::Cheer, Gesture::Listen, Gesture::Talk];
    actors.extend(wings(told, &folk, [0.0, 0.0, -0.045], 0.19, &gestures));
    scene(
        props,
        actors,
        names,
        eye([0.0, 0.07, -0.02], 0.54, 0.24),
        false,
    )
}

/// The house with its door shut, a seat for each one gone and their graves. If hunger took them,
/// the table is bare.
pub fn dark(told: &Told) -> Set {
    /// The names that can be read under a row.
    const NAMED: usize = 4;
    let host = &told.host;
    let lost = &told.story.cast;
    let mut props = outdoors(host, Ground::Meadow, false);
    let house = Home::House.in_look(host.look).model();
    props.push(Prop::kit(house, [-0.2, 0.0, -0.22], 0.35));
    let hungry = lost
        .iter()
        .filter_map(|&id| told.campaign.life(id)?.death)
        .any(|cause| cause == DeathCause::Hunger);
    let food = if hungry { 0 } else { 1 };
    props.push(thing(host, Thing::Table(food), [0.12, 0.0, -0.17], -0.2));
    for n in 0..lost.len().min(6) {
        let at = round([0.12, 0.0, -0.17], [0.085, 0.052], n as f32 / 6.0 + 0.06);
        props.push(thing(host, Thing::Stool, at, n as f32));
    }
    let apart = (0.5 / lost.len() as f32).min(0.09);
    let row = [0.0, 0.0, -0.03];
    props.extend(graves(row, lost.len().min(9), apart));
    let mut names = Vec::new();
    let places = grave_places(row, lost.len().min(9), apart);
    let step = places.len().div_ceil(NAMED).max(1);
    for (&id, at) in lost.iter().zip(places).step_by(step) {
        let age = told.age_on(id, told.died(id).unwrap_or(told.day));
        names.push(([at[0], 0.0, 0.0], format!("{}\n{age} años", told.name(id))));
    }
    // Whoever is left of them: the couple of the wedding and the children they had.
    let kin = lost.iter().flat_map(|&id| {
        let mut near = told.parents(id);
        near.extend(told.world.person(id).partner);
        near.extend(told.children(id));
        near
    });
    let left = there(told, kin, lost);
    let mut actors = Vec::new();
    for (n, &id) in left.iter().take(3).enumerate() {
        let at = [0.03 - 0.07 * n as f32, 0.0, 0.065];
        actors.push(told.person(id, Gesture::Grieve, at, std::f32::consts::PI - 0.7));
    }
    scene(
        props,
        actors,
        names,
        eye([0.0, 0.075, -0.07], 0.6, 0.28),
        false,
    )
}

/// A parent before the graves of the grown children, with those who are left.
pub fn buried(told: &Told) -> Set {
    let host = &told.host;
    let (parent, lost) = (told.story.cast[0], &told.story.cast[1..]);
    let mut props = outdoors(host, Ground::Meadow, true);
    props.push(Prop::kit(
        building(host, "chapel"),
        [-0.36, 0.0, -0.42],
        0.5,
    ));
    props.push(Prop::kit(form(host, "prop_lamp"), [0.29, 0.0, -0.12], 0.0));
    let shown = lost.len().min(8);
    let apart = (0.32 / shown.max(2).saturating_sub(1) as f32).min(0.115);
    // The later rows of a long list stand behind.
    let row = [0.0, 0.0, -0.07];
    props.extend(graves(row, shown, apart));
    let mut names = Vec::new();
    let places = grave_places(row, shown, apart);
    let step = if shown > 5 { 2 } else { 1 };
    for (&id, at) in lost.iter().zip(places).step_by(step) {
        let when = told.died(id).map_or(String::new(), year);
        names.push(([at[0], 0.0, -0.04], format!("{}\n{when}", told.name(id))));
    }
    // Between two graves, so that none is hidden.
    let aside = if shown % 2 == 1 { apart / 2.0 } else { 0.0 };
    let at = [aside, 0.0, 0.062];
    let mut actors = Vec::new();
    if told.lived(parent) {
        actors.push(told.person(parent, Gesture::Grieve, at, 2.5));
        names.push(([aside, 0.0, 0.09], told.name(parent)));
    }
    let partner = told.world.person(parent).partner;
    let left = there(
        told,
        partner.into_iter().chain(told.children(parent)),
        &[parent],
    );
    let edge = apart * (shown - 1) as f32 / 2.0 + 0.062;
    for (n, &id) in left.iter().take(4).enumerate() {
        let side = if n % 2 == 0 { -1.0 } else { 1.0 };
        let at = [
            side * (edge - 0.012 * (n / 2) as f32),
            0.0,
            0.005 + 0.062 * (n / 2) as f32,
        ];
        actors.push(told.person(id, Gesture::Pray, at, -side * 2.2));
    }
    scene(
        props,
        actors,
        names,
        eye([0.0, 0.07, -0.02], 0.58, 0.26),
        false,
    )
}

/// A great old tree with everyone who comes from the one who was there first.
pub fn trunk(told: &Told) -> Set {
    let host = &told.host;
    let root = told.story.cast[0];
    let mut props = outdoors(host, Ground::Meadow, true);
    let foot = [0.0, 0.0, -0.11];
    props.push(Prop::kit("nature_oak", foot, 0.4).sized(2.5));
    let mut actors = Vec::new();
    // Whoever began it, or their stone if they are gone today.
    let gone = told.world.person(root).died.is_some();
    let words = if gone {
        props.push(Prop::kit("prop_grave_cross", [0.0, 0.0, 0.005], 0.0));
        "de aquí vienen"
    } else {
        actors.push(told.person(root, Gesture::Talk, [0.0, 0.0, -0.03], 0.0));
        "aún vive"
    };
    let names = vec![([0.0, 0.0, 0.03], format!("{}\n{words}", told.name(root)))];
    let mut family = told.descendants(root, usize::MAX);
    family.sort_by_key(|&id| crate::relief::scatter(id * 7 + 5));
    family.truncate(24);
    // The young in front.
    family.sort_by_key(|&id| (told.age(id) >= 13, id));
    let gestures = [
        Gesture::Cheer,
        Gesture::Talk,
        Gesture::Listen,
        Gesture::Idle,
    ];
    actors.extend(wings(told, &family, [0.0, 0.0, -0.04], 0.12, &gestures));
    scene(
        props,
        actors,
        names,
        eye([0.0, 0.11, -0.06], 0.7, 0.26),
        false,
    )
}
