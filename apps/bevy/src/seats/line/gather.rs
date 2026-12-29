//! The family brought together: the living for their portrait, their houses in a row, their
//! trades side by side, and the dead in their ground.
use super::super::furniture::Thing;
use super::super::ground::Ground;
use super::super::life::callings;
use super::super::life::props::{building, form, outdoors, thing};
use super::super::life::Seen;
use super::super::set::{toward, Actor, Eye, Gesture, Prop, Set, What};
use super::slope::stone;
use super::Kin;
use crate::kit::figures::Trade;
use crate::people::Kit;
use crate::scenery::{Home, Point};

/// The age from which somebody has a trade to be seen at.
pub const WORKS: u32 = 14;

/// How many houses are seen together.
pub const HOUSES: usize = 5;

fn eye(at: Point, wide: f32, pitch: f32) -> Eye {
    Eye {
        at,
        wide,
        tall: wide * 0.5,
        pitch,
        yaw: 0.0,
    }
}

fn person(kin: &Kin, id: usize, gesture: Gesture, at: Point, yaw: f32) -> Actor {
    Actor::new(id, Kit::of(kin.world, id).villager(false), gesture, at, yaw)
}

/// Places of a row, evenly apart round the middle.
fn along(count: usize, apart: f32) -> impl Iterator<Item = f32> {
    let middle = count.saturating_sub(1) as f32 / 2.0;
    (0..count).map(move |n| (n as f32 - middle) * apart)
}

/// The living in front of the house as if for a picture: the old ones seated in the middle, the
/// small ones before them, the rest standing behind and the last row up on benches.
pub fn portrait(kin: &Kin) -> Set {
    let mut props = outdoors(&kin.host, Ground::Yard, false);
    let home = Home::House.in_look(kin.host.look);
    props.push(Prop::kit(home.model(), [0.0, 0.0, -0.36], 0.0).sized(1.25));
    if let Some([x, y, z]) = home.hearth() {
        let top = [x * 1.25, y * 1.25, z * 1.25 - 0.36];
        props.push(Prop::new(What::Smoke, top, 0.0));
    }
    let grown: Vec<usize> = kin
        .living
        .iter()
        .copied()
        .filter(|&id| kin.age(id) >= 13)
        .collect();
    let small = kin.living.iter().copied().filter(|&id| kin.age(id) < 13);
    let (seated, rest) = grown.split_at(grown.len().min(2));
    let (standing, rest) = rest.split_at(rest.len().min(8));
    let raised = &rest[..rest.len().min(9)];
    let mut actors = Vec::new();
    for (&id, x) in seated.iter().zip(along(seated.len(), 0.05)) {
        let at = [x, 0.0, 0.03];
        props.push(thing(&kin.host, Thing::Stool, at, x));
        actors.push(person(kin, id, Gesture::Sit, at, 0.0).bare());
    }
    let rows = standing.iter().zip(along(standing.len(), 0.054));
    for (n, (&id, x)) in rows.enumerate() {
        let gesture = if n % 3 == 1 {
            Gesture::Talk
        } else {
            Gesture::Idle
        };
        actors.push(person(kin, id, gesture, [x, 0.0, -0.04], x * -0.8).bare());
    }
    for x in along(raised.len().div_ceil(2), 0.112) {
        props.push(thing(&kin.host, Thing::Form, [x, 0.0, -0.092], 0.0));
    }
    for (&id, x) in raised.iter().zip(along(raised.len(), 0.054)) {
        // On the bench, over the heads of the row before them.
        let at = [x, 0.02, -0.092];
        actors.push(person(kin, id, Gesture::Stand, at, x * -0.8).bare());
    }
    // Babies too young to stand are in the cradle, the rest at both sides of the old ones.
    let (walk, babies): (Vec<usize>, Vec<usize>) = small.partition(|&id| kin.age(id) >= 2);
    for (n, &id) in walk.iter().take(8).enumerate() {
        let gesture = if n % 3 == 0 {
            Gesture::Cheer
        } else {
            Gesture::Idle
        };
        let side = if n % 2 == 0 { -1.0 } else { 1.0 };
        let x = side * (0.072 + 0.044 * (n / 2) as f32);
        let at = [x, 0.0, 0.034 + 0.006 * (n / 2) as f32];
        actors.push(person(kin, id, gesture, at, x * -1.2).bare());
    }
    if !babies.is_empty() {
        let at = [0.245, 0.0, 0.0];
        props.push(thing(&kin.host, Thing::Cradle(true), at, -0.6));
    }
    for (id, x, z) in [
        ("nature_flowers", -0.29, 0.02),
        ("nature_bush", -0.26, -0.13),
        ("nature_bush", 0.27, -0.12),
    ] {
        props.push(Prop::kit(id, [x, 0.0, z], x * 9.0));
    }
    props.push(Prop::kit("animal_dog", [-0.09, 0.0, 0.1], 0.5));
    let lamp = form(&kin.host, "prop_lamp");
    props.push(Prop::kit(lamp, [-0.265, 0.0, -0.05], 0.0));
    Set {
        props,
        actors,
        eye: eye([0.0, 0.058, -0.02], 0.6, 0.27),
        indoors: false,
        names: Vec::new(),
    }
}

/// A house for each household with someone of the family, the richest in the middle: who is at
/// the door is the oldest of the family there, and the chest is as full as theirs.
pub fn homes(kin: &Kin) -> Set {
    let mut props = outdoors(&kin.host, Ground::Meadow, false);
    let model = Home::House.in_look(kin.host.look);
    let homes = kin.households();
    let (mut actors, mut names) = (Vec::new(), Vec::new());
    let places: [(f32, f32); HOUSES] = [
        (0.0, -0.36),
        (-0.31, -0.3),
        (0.31, -0.3),
        (-0.17, 0.29),
        (0.17, 0.29),
    ];
    for (&(home, id), (x, z)) in homes.iter().zip(places) {
        let Some(house) = kin.campaign.household(home) else {
            continue;
        };
        let yaw = x * -0.7;
        props.push(Prop::kit(model.model(), [x, 0.0, z], yaw));
        let (s, c) = f32::sin_cos(yaw);
        let on = |dx: f32, dz: f32| [x + dx * c + dz * s, 0.0, z + dz * c - dx * s];
        if let Some([hx, hy, hz]) = model.hearth() {
            let [px, _, pz] = on(hx, hz);
            props.push(Prop::new(What::Smoke, [px, hy, pz], x * 5.0));
        }
        let level = Seen::of(kin.world, id).map_or(0, |seen| seen.chest());
        props.push(thing(&kin.host, Thing::Chest(level), on(0.075, 0.13), yaw));
        actors.push(person(kin, id, Gesture::Idle, on(-0.02, 0.135), yaw));
        props.push(Prop::new(What::Step, on(-0.02, 0.17), x));
        let live = house.members.iter().filter(|&&id| kin.alive(id)).count();
        let [lx, _, lz] = on(0.02, 0.165);
        names.push((
            [lx, 0.0, lz],
            format!(
                "{}\n{live} en casa · {} monedas",
                kin.world.person(id).name(id),
                house.coins
            ),
        ));
    }
    let lamp = form(&kin.host, "prop_lamp");
    props.push(Prop::kit(lamp, [0.0, 0.0, 0.1], 0.0));
    Set {
        props,
        actors,
        eye: eye([0.0, 0.08, 0.03], 1.02, 0.58),
        indoors: false,
        names,
    }
}

/// The living of each trade, from the oldest; the trades in the order of `Trade`.
pub fn by_trade(kin: &Kin) -> Vec<(Trade, Vec<usize>)> {
    Trade::ALL
        .into_iter()
        .map(|trade| {
            let ids = kin.living.iter().copied();
            let ids = ids.filter(|&id| kin.age(id) >= WORKS && kin.host.trade(id) == trade);
            (trade, ids.collect::<Vec<_>>())
        })
        .filter(|(_, ids)| !ids.is_empty())
        .collect()
}

/// A place of work for each trade there is in the family, with two of those who do it.
pub fn trades(kin: &Kin) -> Set {
    let mut props = outdoors(&kin.host, Ground::Yard, true);
    let groups = by_trade(kin);
    let (mut actors, mut names) = (Vec::new(), Vec::new());
    let host = &kin.host;
    for ((trade, ids), x) in groups.iter().zip(along(groups.len(), 0.19)) {
        let back = -0.045;
        match trade {
            Trade::None => {
                props.push(Prop::kit("prop_sacks", [x + 0.055, 0.0, back], 0.4));
                props.push(Prop::kit("nature_vegetables", [x, 0.0, 0.05], 0.0).sized(0.32));
                props.push(Prop::kit(
                    form(host, "prop_haystack"),
                    [x - 0.03, 0.0, back - 0.05],
                    0.0,
                ));
            }
            Trade::Commerce => {
                props.push(Prop::kit(
                    form(host, "prop_stall"),
                    [x, 0.0, back - 0.03],
                    0.0,
                ));
            }
            Trade::Craft => {
                props.push(thing(host, Thing::Workbench, [x, 0.0, back], 0.0));
                props.push(Prop::kit("prop_logpile", [x + 0.03, 0.0, back - 0.08], 0.2));
            }
            Trade::Faith => {
                props.push(thing(host, Thing::Altar, [x, 0.0, back], 0.0));
                props.push(Prop::kit(building(host, "chapel"), [x, 0.0, -0.4], 0.0));
            }
            Trade::Medicine => {
                props.push(thing(host, Thing::Shelf(true), [x, 0.0, back - 0.03], 0.0));
            }
            calling => props.extend(callings::things(host, *calling, [x, 0.0, back - 0.01])),
        }
        for (n, (&id, side)) in ids.iter().zip([-0.03, 0.036]).enumerate() {
            let at = [x + side, 0.0, 0.012 - 0.006 * n as f32];
            let gesture = match trade {
                Trade::None | Trade::Craft => Gesture::Work,
                Trade::Faith if n == 0 => Gesture::Preach,
                Trade::Faith => Gesture::Pray,
                Trade::Medicine => Gesture::Read,
                Trade::Commerce if n == 0 => Gesture::Talk,
                Trade::Commerce => Gesture::Buy,
                calling => callings::at_work(host, *calling),
            };
            let mut actor = person(kin, id, gesture, at, -side * 9.0);
            actor.who.field = *trade == Trade::None;
            actors.push(actor);
        }
        let first = ids[0];
        let label = format!(
            "{}{}\n{}",
            kin.world.person(first).name(first),
            match ids.len() {
                1 => String::new(),
                n => format!(" y {} más", n - 1),
            },
            super::place(*trade)
        );
        names.push(([x, 0.0, 0.08], label));
    }
    let lamp = form(host, "prop_lamp");
    props.push(Prop::kit(lamp, [0.0, 0.0, -0.14], 0.0));
    let wide = (groups.len() as f32 * 0.19 + 0.12).max(0.5);
    Set {
        props,
        actors,
        eye: eye([0.0, 0.055, 0.0], wide, 0.26),
        indoors: false,
        names,
    }
}

/// The ground where the family's dead lie, the last to go in front, and who of the living
/// comes to them: the partner, the parents and the children of the last one.
pub fn graves(kin: &Kin) -> Set {
    let host = &kin.host;
    let mut props = outdoors(host, Ground::Meadow, false);
    props.push(Prop::kit(building(host, "chapel"), [-0.42, 0.0, -0.5], 0.5));
    let mut names = Vec::new();
    for (n, &id) in kin.dead.iter().take(24).enumerate() {
        let (row, place) = (n / 6, n % 6);
        // Out from the middle, so a few graves are together.
        let side = if place % 2 == 0 { 1.0 } else { -1.0 };
        let x = side * (0.0575 + 0.115 * (place / 2) as f32);
        let bend = 0.02 * x * x * 9.0;
        let at = [x, 0.0, 0.05 - 0.135 * row as f32 - bend];
        stone(kin, &mut props, id, at);
        if row == 0 {
            let years = match kin.world.person(id).age(0) {
                0 => "murió sin cumplir 1".to_owned(),
                1 => "vivió 1 año".to_owned(),
                n => format!("vivió {n} años"),
            };
            let name = kin.world.person(id).name(id);
            names.push(([at[0], 0.0, at[2] + 0.055], format!("{name}\n{years}")));
        }
    }
    let mut actors = Vec::new();
    if let Some(seen) = kin.dead.first().and_then(|&id| Seen::of(kin.world, id)) {
        let close = seen.close().into_iter();
        let close = close.filter(|&id| kin.alive(id) && kin.age(id) >= 4);
        // Between the graves, never on one: the last to go lies at the right of the first.
        for (n, (id, x)) in close.zip([0.0, 0.115, -0.115, 0.23]).enumerate() {
            let at = [x, 0.0, 0.085];
            let gesture = if kin.lately(seen.id) && n == 0 {
                Gesture::Grieve
            } else {
                Gesture::Pray
            };
            actors.push(person(kin, id, gesture, at, toward(at, [0.0575, 0.0, 0.05])).bare());
        }
    }
    for (x, z) in [(-0.4, 0.02), (0.41, 0.0), (-0.38, -0.25), (0.42, -0.26)] {
        props.push(Prop::kit("nature_bush", [x, 0.0, z], x * 9.0));
    }
    let lamp = form(host, "prop_lamp");
    props.push(Prop::kit(lamp, [-0.4, 0.0, -0.1], 0.0));
    Set {
        props,
        actors,
        eye: eye([0.0, 0.04, -0.06], 0.86, 0.4),
        indoors: false,
        names,
    }
}
