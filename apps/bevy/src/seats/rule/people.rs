//! Who is in the scenes of a ruler and where they stand.
use super::super::set::{round, toward, Actor, Eye, Gesture, Prop, Set};
use super::Reign;
use crate::people::Kit;
use crate::relief::scatter;
use crate::scenery::Point;

/// Someone with nothing in their hands.
pub fn person(reign: &Reign, id: usize, gesture: Gesture, at: Point, yaw: f32) -> Actor {
    worker(reign, id, gesture, at, yaw).bare()
}

/// Someone with the tool of their trade.
pub fn worker(reign: &Reign, id: usize, gesture: Gesture, at: Point, yaw: f32) -> Actor {
    let mut actor = Actor::new(
        id,
        Kit::of(reign.world, id).villager(false),
        gesture,
        at,
        yaw,
    );
    actor.who.rules = Some(id) == reign.ruler;
    actor
}

/// Up to `count` people at both sides of the middle, in rows that bend round it, looking at
/// it: the way there is free, so whoever is in the middle is seen.
pub fn crowd(reign: &Reign, ids: &[usize], count: usize, gestures: &[Gesture]) -> Vec<Actor> {
    ids.iter()
        .take(count)
        .enumerate()
        .map(|(n, &id)| {
            let (row, place) = (n / 6, n % 6);
            let side = if place % 2 == 0 { 1.0 } else { -1.0 };
            let luck = (scatter(id) % 100) as f32 / 100.0 - 0.5;
            let turn = side * (0.13 + 0.075 * (place / 2) as f32 + 0.012 * luck);
            let far = 0.135 + 0.056 * row as f32 + 0.012 * luck;
            let at = round([0.0, 0.0, -0.05], [far * 1.05, far], turn);
            let gesture = gestures[n % gestures.len()];
            person(reign, id, gesture, at, toward(at, [0.0, 0.0, -0.06]) * 0.8)
        })
        .collect()
}

/// A scene in the open.
pub fn outside(props: Vec<Prop>, actors: Vec<Actor>, eye: Eye) -> Set {
    Set {
        props,
        actors,
        eye,
        indoors: false,
        names: Vec::new(),
    }
}

pub fn eye(at: Point, wide: f32, pitch: f32) -> Eye {
    Eye {
        at,
        wide,
        tall: wide * 0.52,
        pitch,
        yaw: 0.0,
    }
}
