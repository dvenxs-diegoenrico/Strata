//! What comes upon a town: water, fire, sickness and the mountain, with what has been done about
//! it, and a town with nobody left.
use super::super::furniture::{Thing, BED};
use super::super::ground::Ground;
use super::super::life::props::{building, form, outdoors, thing};
use super::super::set::{toward, Actor, Gesture, Prop, Set, What};
use super::people::{eye, outside, person, worker};
use super::Reign;
use crate::kit::figures::{Hold, Trade};
use crate::scenery::Home;

const HALF: f32 = std::f32::consts::FRAC_PI_2;

/// People going from one side to the other with what they can carry.
fn carriers(reign: &Reign, from: f32, to: f32, z: f32, count: usize) -> Vec<Actor> {
    let ids = reign.grown.iter().take(count);
    ids.enumerate()
        .map(|(n, &id)| {
            let z = z + 0.028 * n as f32;
            let walk = person(reign, id, Gesture::Carry, [from, 0.0, z], 0.0);
            walk.walking([to, 0.0, z], 6.0 + 0.7 * n as f32)
        })
        .collect()
}

/// The ruler, looking at what is coming.
fn watching(reign: &Reign, actors: &mut Vec<Actor>, at: [f32; 3], look: [f32; 3]) {
    if let Some(id) = reign.ruler {
        actors.push(person(reign, id, Gesture::Talk, at, toward(at, look)));
    }
}

/// By the water: the wall of earth going up, or nothing between it and the houses.
pub fn flood(reign: &Reign) -> Set {
    let host = &reign.host;
    let dikes = reign
        .campaign
        .flood_watch(reign.town)
        .is_some_and(|watch| watch.dikes);
    let mut props = outdoors(host, Ground::Shore, true);
    let house = Home::House.in_look(host.look).model();
    for (x, yaw) in [(-0.2, 0.25), (0.16, -0.2)] {
        props.push(Prop::kit(house, [x, 0.0, -0.24], yaw));
    }
    let mut actors = if dikes {
        for x in [-0.24, -0.12, 0.0, 0.12, 0.24, 0.36, -0.36] {
            props.push(Prop::kit("prop_levee", [x, 0.0, 0.1], 0.0).sized(0.66));
        }
        props.push(thing(host, Thing::Sacks(12), [-0.17, 0.0, -0.06], 0.2));
        carriers(reign, -0.12, 0.12, -0.05, 3)
    } else {
        props.push(Prop::kit(
            form(host, "prop_rowboat"),
            [0.27, 0.0, 0.1],
            -0.6,
        ));
        let mut out = Vec::new();
        for (&id, (x, gesture)) in reign.grown.iter().zip([
            (-0.09, Gesture::Talk),
            (-0.03, Gesture::Grieve),
            (0.05, Gesture::Listen),
        ]) {
            out.push(person(reign, id, gesture, [x, 0.0, 0.02], -x * 6.0));
        }
        out
    };
    watching(reign, &mut actors, [0.17, 0.0, -0.02], [-0.05, 0.0, 0.03]);
    outside(props, actors, eye([0.0, 0.055, 0.03], 0.6, 0.4))
}

/// The dry woods by the houses: a strip cut bare, or buckets from hand to hand.
pub fn fire(reign: &Reign) -> Set {
    let host = &reign.host;
    let watch = reign.campaign.fire_watch(reign.town);
    let mut props = outdoors(host, Ground::Meadow, true);
    let house = Home::House.in_look(host.look).model();
    props.push(Prop::kit(house, [-0.24, 0.0, -0.17], 0.35));
    for (n, (x, z)) in [
        (0.24, -0.16),
        (0.32, -0.05),
        (0.33, -0.25),
        (0.17, -0.3),
        (0.28, -0.36),
    ]
    .into_iter()
    .enumerate()
    {
        props.push(Prop::kit("nature_pine", [x, 0.0, z], n as f32 * 1.3).sized(0.9));
    }
    if watch.is_some_and(|watch| watch.urgent) {
        props.push(Prop::kit("disaster_smoke", [0.36, 0.0, -0.55], 0.0).sized(1.6));
    }
    let mut actors = Vec::new();
    if watch.is_some_and(|watch| watch.firebreak) {
        for (n, (x, z)) in [
            (0.07, -0.05),
            (0.13, -0.11),
            (0.03, -0.15),
            (0.12, 0.03),
            (0.09, -0.22),
        ]
        .into_iter()
        .enumerate()
        {
            props.push(Prop::kit("nature_stump", [x, 0.0, z], n as f32));
        }
        props.push(Prop::kit("prop_logpile", [-0.07, 0.0, -0.07], 0.2));
        for (id, (x, z)) in
            reign
                .best_at(Trade::Craft)
                .zip([(0.035, -0.03), (0.09, 0.055), (0.085, -0.1)])
        {
            actors.push(worker(reign, id, Gesture::Work, [x, 0.0, z], 0.9));
        }
    } else {
        props.push(Prop::kit(form(host, "prop_well"), [-0.13, 0.0, -0.06], 0.2));
        for (n, &id) in reign.grown.iter().take(5).enumerate() {
            let at = [-0.08 + 0.055 * n as f32, 0.0, 0.03 - 0.012 * n as f32];
            let mut actor = person(reign, id, Gesture::Talk, at, 1.0);
            actor.who.holds = Hold::Bucket;
            actors.push(actor);
        }
    }
    watching(reign, &mut actors, [-0.12, 0.0, 0.05], [0.2, 0.0, 0.0]);
    outside(props, actors, eye([0.02, 0.085, -0.08], 0.56, 0.3))
}

/// The sick of the town in the open, whoever heals, and the rope that keeps the rest away.
pub fn sickness(reign: &Reign) -> Set {
    let host = &reign.host;
    let closed = reign
        .campaign
        .epidemic_watch(reign.town)
        .is_some_and(|watch| watch.quarantine);
    let mut props = outdoors(host, Ground::Yard, true);
    props.push(Prop::kit(
        building(host, "chapel"),
        [-0.2, 0.0, -0.42],
        0.25,
    ));
    let mut ill = reign.campaign.epidemic_cases(reign.town);
    ill.retain(|&id| Some(id) != reign.ruler && reign.living.contains(&id));
    ill.truncate(4);
    let beds = ill.len().max(2);
    let mut actors = Vec::new();
    for (n, (x, z)) in [(-0.14, 0.02), (0.02, 0.02), (-0.1, -0.075), (0.06, -0.075)]
        .into_iter()
        .take(beds)
        .enumerate()
    {
        props.push(thing(host, Thing::Bed, [x, 0.0, z], HALF));
        if let Some(&id) = ill.get(n) {
            let at = [x, BED + 0.001, z];
            actors.push(person(
                reign,
                id,
                Gesture::Sleep,
                at,
                HALF + std::f32::consts::PI,
            ));
        }
    }
    props.push(thing(host, Thing::Shelf(true), [0.155, 0.0, -0.12], -0.3));
    props.push(Prop::kit(form(host, "prop_lamp"), [-0.24, 0.0, -0.08], 0.0));
    let healers = reign
        .best_at(Trade::Medicine)
        .filter(|id| !ill.contains(id));
    let mut well = healers.zip([
        ([-0.045, 0.0, -0.028], Gesture::Talk),
        ([0.125, 0.0, -0.05], Gesture::Read),
        ([0.24, 0.0, 0.05], Gesture::Grieve),
    ]);
    for (id, (at, gesture)) in well.by_ref() {
        actors.push(worker(reign, id, gesture, at, -at[0] * 3.0));
    }
    if closed {
        props.push(Prop::kit("disaster_quarantine", [0.18, 0.0, 0.02], 0.0));
    }
    watching(reign, &mut actors, [0.25, 0.0, -0.03], [0.0, 0.0, 0.03]);
    outside(props, actors, eye([0.02, 0.07, -0.06], 0.6, 0.38))
}

/// The mountain smoking behind the houses, and whether anyone is leaving.
pub fn volcano(reign: &Reign) -> Set {
    let host = &reign.host;
    let mut props = outdoors(host, Ground::Meadow, true);
    let foot = [0.16, -0.03, -1.7];
    props.push(thing(host, Thing::Peak, foot, 0.2));
    // Its smoke comes from inside the crater.
    let inside = [foot[0], foot[1] + 0.43, foot[2]];
    props.push(Prop::kit("disaster_smoke", inside, 0.0).sized(2.4));
    let house = Home::House.in_look(host.look).model();
    props.push(Prop::kit(house, [-0.25, 0.0, -0.2], 0.4));
    let leaving = reign
        .campaign
        .volcano_watch(reign.town)
        .is_some_and(|watch| watch.evacuated);
    let mut actors = if leaving {
        props.push(Prop::kit("prop_cart", [0.16, 0.0, -0.04], 1.2));
        carriers(reign, -0.2, 0.2, 0.0, 4)
    } else {
        let mut out = Vec::new();
        for (&id, (x, gesture, yaw)) in reign.grown.iter().zip([
            (-0.1, Gesture::Talk, 2.2),
            (-0.03, Gesture::Grieve, 0.4),
            (0.045, Gesture::Listen, -2.3),
            (0.19, Gesture::Pray, 0.2),
        ]) {
            out.push(person(reign, id, gesture, [x, 0.0, 0.02], yaw));
        }
        out
    };
    watching(reign, &mut actors, [0.12, 0.0, 0.0], [-0.1, 0.0, 0.05]);
    outside(props, actors, eye([0.0, 0.15, -0.05], 0.6, 0.1))
}

/// Houses fallen in and nobody at the doors.
pub fn empty(reign: &Reign) -> Set {
    let mut props = outdoors(&reign.host, Ground::Meadow, false);
    for (x, z, yaw) in [(-0.2, -0.16, 0.4), (0.09, -0.24, -0.15), (0.3, -0.08, -0.6)] {
        props.push(Prop::kit(Home::Ruin.model(), [x, 0.0, z], yaw));
    }
    for (n, (x, z)) in [(-0.07, 0.0), (-0.01, 0.015), (0.05, 0.0), (0.11, 0.02)]
        .into_iter()
        .enumerate()
    {
        let stone = if n % 2 == 0 {
            "prop_grave"
        } else {
            "prop_grave_cross"
        };
        props.push(Prop::kit(stone, [x, 0.0, z], 0.1 * n as f32));
    }
    for (n, (x, z)) in [(-0.13, 0.05), (0.18, 0.04), (0.02, -0.09), (-0.28, 0.0)]
        .into_iter()
        .enumerate()
    {
        props.push(Prop::kit("nature_scrub", [x, 0.0, z], n as f32));
    }
    props.push(Prop::new(
        What::Thing(Thing::Throne(0), reign.host.look),
        [-0.02, -0.006, -0.1],
        0.35,
    ));
    outside(props, Vec::new(), eye([0.02, 0.08, -0.1], 0.6, 0.3))
}
