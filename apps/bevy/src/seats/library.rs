//! Inside the town's library at an hour of the day: its shelves, the keeper's desk, the reading
//! table and the door, which stands open while the keeper is there and is barred and locked when
//! they are not. Who keeps it, who reads, who was left inside and why it is shut are what the plan
//! of the day says (`strata_sim::routine`); nothing here is made up.
use strata_sim::demo_world::{World, TOWN_NAMES};
use strata_sim::routine::{clock, now, Doing, Now, Place, TownDay};

use super::choice::board::Board;
use super::furniture::Thing;
use super::life::Seen;
use super::room::Use;
use super::set::{Gesture, Set};

/// Who is in the library, or at its door, at a minute of the day.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Hour {
    /// The keeper, while the place is open.
    pub keeper: Option<usize>,
    pub open: bool,
    pub readers: Vec<usize>,
    /// Those the keeper went out and left inside.
    pub locked: Vec<usize>,
    /// Those at the shut door.
    pub waiting: Vec<usize>,
}

pub fn hour(day: &TownDay, minute: u16) -> Hour {
    let keeper = day.open(Place::Library, minute);
    let mut there = Hour {
        keeper,
        open: keeper.is_some(),
        ..Hour::default()
    };
    for (id, stops) in &day.people {
        let Some(Now::At(stop)) = now(stops, minute) else {
            continue;
        };
        if stop.place != Place::Library || keeper == Some(*id) {
            continue;
        }
        match stop.doing {
            Doing::Wait => there.waiting.push(*id),
            Doing::Locked => there.locked.push(*id),
            _ => there.readers.push(*id),
        }
    }
    there
}

/// Where readers sit, behind the table and at its ends so that nobody has their back to whoever
/// looks, and which way they face.
const SEATS: [([f32; 3], f32); 4] = [
    ([-0.045, 0.0, -0.036], 0.0),
    ([0.03, 0.0, -0.036], 0.0),
    ([-0.108, 0.0, 0.015], std::f32::consts::FRAC_PI_2),
    ([0.108, 0.0, 0.015], -std::f32::consts::FRAC_PI_2),
];
const DESK: [f32; 3] = [0.105, 0.0, -0.09];
const WAY_IN: [f32; 3] = [0.175, 0.0, -0.1555];

/// The inside of the library at `minute` of a day planned for this town.
pub fn set(seen: &Seen, day: &TownDay, minute: u16) -> Set {
    room(seen, day, minute, None)
}

/// The same, with `first` given one of the places when they are there.
pub fn room(seen: &Seen, day: &TownDay, minute: u16, first: Option<usize>) -> Set {
    let mut there = hour(day, minute);
    for list in [&mut there.readers, &mut there.locked] {
        list.sort_by_key(|&id| (Some(id) != first, id));
    }
    let mut board = Board::room(seen, Use::Shop);
    // The shelves leave the window of the older rooms clear.
    for x in [-0.208, -0.045, 0.028] {
        board.thing(Thing::Lore(3, 4), [x, 0.0, -0.148], 0.0);
    }
    board.thing(Thing::Door(!there.open), WAY_IN, 0.0);
    board.thing(Thing::Desk, DESK, 0.0);
    board.thing(Thing::Stool, [DESK[0], 0.0, DESK[2] - 0.036], 0.0);
    board.thing(Thing::ReadingTable, [0.0, 0.0, 0.015], 0.0);
    if let Some(keeper) = there.keeper {
        board.who(keeper, Gesture::Read, [DESK[0], 0.0, DESK[2] - 0.036], 0.0);
        board.name(keeper, [DESK[0], 0.0, DESK[2]], "guarda la biblioteca");
    }
    // Whoever was left inside tries the door, looks out and goes back to the book.
    let tries = [
        (Gesture::Reach, [WAY_IN[0], 0.0, WAY_IN[2] + 0.035], 3.0),
        (Gesture::Idle, [-0.125, 0.0, -0.11], std::f32::consts::PI),
    ];
    for (&id, (gesture, at, yaw)) in there.locked.iter().zip(tries) {
        board.who(id, gesture, at, yaw);
    }
    let gesture = if there.open {
        Gesture::SitRead
    } else {
        Gesture::SitGrieve
    };
    let sitting = there
        .readers
        .iter()
        .chain(there.locked.iter().skip(tries.len()));
    for (&id, (at, yaw)) in sitting.zip(SEATS) {
        board.thing(Thing::Stool, at, 0.0);
        board.who(id, gesture, at, yaw);
    }
    if !there.open {
        board.sign([WAY_IN[0], 0.0, WAY_IN[2] + 0.03], "cerrada".to_owned());
    }
    board.finish(0.58)
}

/// The same hour in a line or two.
pub fn caption(world: &World, town: usize, day: &TownDay, minute: u16) -> String {
    let there = hour(day, minute);
    let place = TOWN_NAMES[town];
    let name = |id: usize| world.person(id).name(id);
    let time = clock(minute);
    if let Some(keeper) = there.keeper {
        let readers = match there.readers.len() {
            0 => "no hay nadie leyendo".to_owned(),
            1 => format!("lee {}", name(there.readers[0])),
            n => format!("leen {n}"),
        };
        return format!(
            "La biblioteca de {place}, a las {time}. La guarda {}; {readers}.",
            name(keeper)
        );
    }
    let shut = day
        .closed
        .iter()
        .find(|closed| closed.place == Place::Library);
    let why = shut.map(|closed| {
        let keeper = closed
            .keeper
            .map_or_else(|| "quien la guarda".to_owned(), name);
        format!(" {}.", closed.why.told(&keeper))
    });
    let inside = match there.locked.len() {
        0 => String::new(),
        1 => format!(" {} se ha quedado dentro.", name(there.locked[0])),
        n => format!(" {n} se han quedado dentro."),
    };
    format!(
        "La biblioteca de {place} está cerrada a las {time}.{}{inside}",
        why.unwrap_or_default()
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seats::rule::Reign;
    use crate::seats::set::What;
    use crate::sim::Sim;
    use strata_sim::routine::town_day;

    /// A town with its library and the plan of a day in which somebody keeps it.
    fn town() -> (Sim, usize, TownDay) {
        let mut sim = Sim::new(42);
        sim.skip_days(40 * 336);
        let found = (0..sim.world().town_count()).find_map(|town| {
            let day = town_day(sim.world(), town);
            let kept = day.openings.iter().any(|o| o.place == Place::Library);
            kept.then_some((town, day))
        });
        let (town, day) = found.expect("a library with a keeper after forty years");
        (sim, town, day)
    }

    fn door(set: &Set) -> Option<bool> {
        set.props.iter().find_map(|prop| match prop.what {
            What::Thing(Thing::Door(locked), _) => Some(locked),
            _ => None,
        })
    }

    #[test]
    fn it_is_open_with_its_keeper_and_locked_without() {
        let (sim, town, day) = town();
        let reign = Reign::of(sim.world(), town).unwrap();
        let opening = day.openings.iter().find(|o| o.place == Place::Library);
        let opening = *opening.unwrap();
        let inside = hour(&day, opening.from);
        assert!(inside.open);
        assert_eq!(inside.keeper, Some(opening.keeper));
        let shown = set(&reign.host, &day, opening.from);
        assert_eq!(door(&shown), Some(false));
        assert!(shown.actors.iter().any(|a| a.id == opening.keeper));
        // In the small hours nobody keeps it.
        let night = hour(&day, 120);
        assert_eq!((night.open, night.keeper), (false, None));
        let dark = set(&reign.host, &day, 120);
        assert_eq!(door(&dark), Some(true));
        assert!(!dark.actors.iter().any(|a| a.id == opening.keeper));
        assert_eq!(set(&reign.host, &day, 120), dark, "same world, same scene");
        let words = caption(sim.world(), town, &day, 120);
        assert!(
            words.contains(TOWN_NAMES[town]) && words.contains(&clock(120)),
            "{words}"
        );
    }

    #[test]
    fn everyone_shown_is_where_the_plan_puts_them() {
        let (sim, town, day) = town();
        let reign = Reign::of(sim.world(), town).unwrap();
        for minute in (0..1440).step_by(30) {
            let there = hour(&day, minute);
            let shown = set(&reign.host, &day, minute);
            for actor in &shown.actors {
                let stops = day.of(actor.id).expect("lives here");
                let at = match now(stops, minute) {
                    Some(Now::At(stop)) => stop.place,
                    _ => panic!("{minute}: {} is on the road", actor.id),
                };
                assert_eq!(at, Place::Library, "{minute}");
            }
            for &id in &there.locked {
                assert!(!there.open, "{minute}: {id} is locked in an open library");
            }
        }
    }
}
