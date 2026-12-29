//! The scenes under the home's own roof: the table, the sickbed, a birth, a book and a rest.
use super::props::{indoors_eye, thing, walls};
use super::Seen;
use crate::kit::ailments::Ailment;
use crate::kit::figures::Trade;
use crate::scenery::Point;
use crate::seats::furniture::{Thing, BED, TABLE};
use crate::seats::room::Use;
use crate::seats::set::{toward, Actor, Gesture, Prop, Set};

/// The walls, the hearth, the chest with what is in it and the shelf: every home has them.
pub(in crate::seats) fn furnished(seen: &Seen) -> Vec<Prop> {
    let mut out = walls(seen, Use::Home);
    out.extend([
        thing(seen, Thing::Hearth, [0.165, 0.0, -0.118], 0.0),
        thing(seen, Thing::Chest(seen.chest()), [-0.19, 0.0, -0.02], 0.9),
        thing(seen, Thing::Shelf(false), [0.06, 0.0, -0.138], 0.0),
        thing(seen, Thing::Hanging, [-0.035, 0.088, -0.147], 0.0),
    ]);
    out.extend(crate::seats::pantry::kitchen(seen));
    out
}

fn indoors(props: Vec<Prop>, actors: Vec<Actor>) -> Set {
    Set {
        props,
        actors,
        eye: indoors_eye(Use::Home),
        indoors: true,
        names: Vec::new(),
    }
}

/// Where the middle of the table is.
const MIDDLE: Point = [0.0, 0.0, 0.02];

/// Places at the table, the person's first: they are seen from the front, at the far side.
const SEATS: [Point; 6] = [
    [-0.032, 0.0, -0.032],
    [0.032, 0.0, -0.032],
    [0.09, 0.0, 0.012],
    [-0.09, 0.0, 0.012],
    [0.045, 0.0, 0.076],
    [-0.045, 0.0, 0.076],
];

pub fn table(seen: &Seen) -> Set {
    let mut props = furnished(seen);
    props.push(thing(seen, Thing::Rug, MIDDLE, 0.0));
    let table = if seen.boils() {
        Thing::Gruel(seen.food())
    } else {
        Thing::Table(seen.food())
    };
    props.push(thing(seen, table, MIDDLE, 0.0));
    if seen.food() == 3 {
        props.push(thing(
            seen,
            Thing::Vase,
            [MIDDLE[0] - 0.052, TABLE, MIDDLE[2]],
            0.0,
        ));
    }
    let mut actors = Vec::new();
    let at_table = |n: usize, id: usize| {
        let at = SEATS[n];
        let own = seen.campaign.life(id);
        let gesture = if own.is_some_and(|life| life.hunger >= 40) || seen.food() == 0 {
            Gesture::SitHungry
        } else if own.is_some_and(|life| life.condition.is_some()) || seen.ill(id).is_some() {
            Gesture::Sit
        } else if n == 1 {
            // Someone is always telling the rest about their day.
            Gesture::SitTalk
        } else {
            Gesture::SitEat
        };
        seen.plain(id, gesture, at, toward(at, MIDDLE))
    };
    let mut place = 0;
    let mut on_the_floor = 0;
    let family = std::iter::once(seen.id).chain(seen.household());
    for id in family {
        let age = seen.age(id);
        if age < 2 {
            if on_the_floor == 0 {
                props.push(thing(seen, Thing::Cradle(true), [0.112, 0.0, -0.062], -0.5));
            }
            on_the_floor += 1;
            continue;
        }
        if place < SEATS.len() {
            props.push(thing(seen, Thing::Stool, SEATS[place], place as f32));
            actors.push(at_table(place, id));
            place += 1;
        } else if place < SEATS.len() + 2 {
            // No more room at the table: the rest stand by the hearth.
            let at = [0.14 + 0.045 * (place - SEATS.len()) as f32, 0.0, -0.06];
            actors.push(seen.plain(id, Gesture::Eat, at, 0.3));
            place += 1;
        }
    }
    if family_has(seen, 2..=9) {
        props.push(thing(seen, Thing::Toys, [-0.15, 0.0, 0.07], 0.4));
    }
    props.push(Prop::kit("animal_cat", [0.125, 0.0, -0.075], -0.6).sized(0.9));
    indoors(props, actors)
}

fn family_has(seen: &Seen, ages: std::ops::RangeInclusive<u32>) -> bool {
    std::iter::once(seen.id)
        .chain(seen.household())
        .any(|id| ages.contains(&seen.age(id)))
}

/// Where the bed stands, across the room, and how whoever lies in it is laid down: the head on
/// the pillow at the left, the feet to the right.
pub(in crate::seats) const COT: Point = [-0.02, 0.0, 0.0];
pub(in crate::seats) const COT_YAW: f32 = std::f32::consts::FRAC_PI_2;

/// Someone lying in a bed set at `at` and turned by `yaw`.
pub(in crate::seats) fn in_bed(seen: &Seen, id: usize, at: Point, yaw: f32) -> Actor {
    // A figure lies with its head to where it faces, and the pillow is at the far end.
    let head = yaw + std::f32::consts::PI;
    seen.plain(id, Gesture::Sleep, [at[0], BED + 0.001, at[2]], head)
}

/// What is by the bed of someone ill, on the side the family does not take: the care that
/// illness asks for, or the mosquitoes that bring it back every third day.
pub(in crate::seats) fn care(seen: &Seen, id: usize) -> Vec<Prop> {
    let by = [0.05, 0.0, 0.058];
    let Some(ill) = seen.ill(id) else {
        return Vec::new();
    };
    match ill {
        Ailment::Fever => vec![thing(seen, Thing::Basin, by, 0.3)],
        Ailment::Flux => vec![thing(seen, Thing::Pail, by, 0.2)],
        Ailment::Lung => vec![thing(seen, Thing::Brazier, by, 0.0)],
        Ailment::Pox => vec![
            thing(seen, Thing::Stool, by, 0.0),
            thing(seen, Thing::Salves, [by[0], 0.0205, by[2]], 0.2).sized(0.62),
        ],
        Ailment::Marsh => vec![
            thing(seen, Thing::Basin, by, 0.3),
            thing(seen, Thing::Gnats, [-0.03, 0.055, 0.0], 0.0),
        ],
        Ailment::Plague => vec![
            thing(seen, Thing::Basin, by, 0.3),
            thing(
                seen,
                Thing::Salves,
                [by[0] + 0.045, 0.0, by[2] + 0.012],
                0.4,
            )
            .sized(0.8),
        ],
    }
}

pub fn sickbed(seen: &Seen) -> Set {
    let mut props = furnished(seen);
    props.extend(care(seen, seen.id));
    props.push(thing(seen, Thing::Bed, COT, COT_YAW));
    props.push(thing(seen, Thing::Stool, [0.105, 0.0, 0.03], 0.0));
    props.push(thing(seen, Thing::Candle, [0.105, 0.0205, 0.03], 0.0));
    let mut actors = vec![in_bed(seen, seen.id, COT, COT_YAW)];
    // Whoever knows of herbs, if the town has anyone, and the family round the bed.
    if let Some(healer) = seen.professional(Trade::Medicine) {
        let at = [-0.075, 0.0, -0.052];
        actors.push(seen.actor(healer, Gesture::Talk, at, 0.35));
    }
    for (n, id) in seen
        .household()
        .into_iter()
        .filter(|&id| seen.age(id) >= 3)
        .take(3)
        .enumerate()
    {
        let (at, gesture) = [
            ([0.0, 0.0, -0.055], Gesture::Listen),
            ([0.062, 0.0, -0.058], Gesture::Grieve),
            ([-0.1, 0.0, 0.055], Gesture::Listen),
        ][n];
        actors.push(seen.plain(id, gesture, at, toward(at, COT)));
    }
    indoors(props, actors)
}

pub fn birth(seen: &Seen) -> Set {
    let mut props = furnished(seen);
    let person = seen.world.person(seen.id);
    // The child's mother is in bed, whichever of the two is followed.
    let mother = seen
        .newborn()
        .and_then(|child| seen.world.person(child).parents)
        .and_then(|pair| {
            pair.into_iter()
                .find(|&id| seen.world.person(id).female && seen.alive(id))
        })
        .or(person.female.then_some(seen.id));
    let cradle = [0.085, 0.0, 0.045];
    props.push(thing(seen, Thing::Bed, COT, COT_YAW));
    props.push(thing(
        seen,
        Thing::Cradle(seen.newborn().is_some()),
        cradle,
        -0.4,
    ));
    props.push(thing(seen, Thing::Stool, [-0.115, 0.0, 0.03], 0.0));
    props.push(thing(seen, Thing::Vase, [-0.115, 0.02, 0.03], 0.0));
    let mut actors = Vec::new();
    if let Some(mother) = mother {
        actors.push(in_bed(seen, mother, COT, COT_YAW));
    }
    let mut spots = [
        ([0.135, 0.0, 0.02], Gesture::Listen),
        ([0.045, 0.0, -0.05], Gesture::Talk),
        ([0.075, 0.0, 0.095], Gesture::Cheer),
        ([-0.06, 0.0, 0.08], Gesture::Idle),
    ]
    .into_iter();
    let around = std::iter::once(seen.id)
        .chain(seen.household())
        .filter(|&id| Some(id) != mother && seen.age(id) >= 3);
    for (id, (at, gesture)) in around.zip(&mut spots) {
        actors.push(seen.plain(id, gesture, at, toward(at, cradle)));
    }
    indoors(props, actors)
}

pub fn study(seen: &Seen) -> Set {
    let mut props = furnished(seen);
    let desk = [0.0, 0.0, 0.0];
    props.extend([
        thing(seen, Thing::Rug, desk, 0.0),
        thing(seen, Thing::Desk, desk, std::f32::consts::PI),
        thing(seen, Thing::Stool, [0.0, 0.0, -0.034], 0.0),
        thing(seen, Thing::Candle, [0.03, TABLE, 0.006], 0.0),
        thing(seen, Thing::Shelf(false), [-0.02, 0.0, -0.138], 0.0),
        Prop::kit("animal_cat", [0.12, 0.0, -0.07], -0.7).sized(0.9),
    ]);
    let mut actors = vec![seen.plain(seen.id, Gesture::SitRead, [0.0, 0.0, -0.034], 0.0)];
    // A child of the house looks on.
    if let Some(child) = seen
        .household()
        .into_iter()
        .find(|&id| (4..=12).contains(&seen.age(id)))
    {
        actors.push(seen.plain(child, Gesture::Read, [0.075, 0.0, 0.06], -0.4));
    }
    indoors(props, actors)
}

/// Asleep in the middle of the day, with the house going on round them.
pub fn rest(seen: &Seen) -> Set {
    let mut props = furnished(seen);
    props.push(thing(seen, Thing::Bed, COT, COT_YAW));
    props.push(thing(seen, Thing::Rug, [0.02, 0.0, 0.07], 0.0));
    props.push(Prop::kit("animal_dog", [0.05, 0.0, 0.062], -0.8).sized(0.9));
    let mut actors = vec![in_bed(seen, seen.id, COT, COT_YAW)];
    if let Some(other) = seen.household().into_iter().find(|&id| seen.age(id) >= 5) {
        actors.push(seen.plain(other, Gesture::Eat, [0.125, 0.0, -0.06], 0.9));
    }
    indoors(props, actors)
}
