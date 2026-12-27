//! What the town has and what it is making: grain, coin, houses and knowledge.
use strata_sim::campaign::{DwellingState, EventKind};

use super::super::furniture::{Thing, PILE, TABLE};
use super::super::ground::Ground;
use super::super::life::props::{building, form, indoors_eye, outdoors, thing, walls};
use super::super::room::Use;
use super::super::set::{toward, Gesture, Prop, Set, What};
use super::people::{eye, outside, person, worker};
use super::Reign;
use crate::kit::figures::Trade;
use crate::kit::stages::PARTS;
use crate::scenery::Home;

/// Days of grain a sack of the pile stands for.
const SACK: u64 = 10;

/// What is in store and what is held back, as sacks before the granary, and who comes for it.
pub fn granary(reign: &Reign) -> Set {
    let host = &reign.host;
    let mut props = outdoors(host, Ground::Yard, true);
    props.push(Prop::kit(
        building(host, "granary"),
        [-0.05, 0.0, -0.36],
        0.12,
    ));
    let days = reign.grain_days().unwrap_or(60);
    let held = reign.reserve_days();
    // What is held back is part of what there is.
    let free = days.saturating_sub(held.unwrap_or(0));
    let pile = |days: u64| Thing::Sacks(days.div_ceil(SACK).min(u64::from(PILE)) as u8);
    let mut names = vec![([-0.1, 0.0, 0.03], format!("a la venta\n{free} días"))];
    props.push(thing(host, pile(free), [-0.1, 0.0, -0.04], 0.1));
    if let Some(held) = held {
        props.push(thing(host, pile(held), [0.1, 0.0, -0.05], -0.1));
        props.push(Prop::kit("prop_fence", [0.1, 0.0, -0.105], 0.0));
        names.push(([0.12, 0.075, -0.11], format!("el pósito\n{held} días")));
    }
    props.push(Prop::kit("prop_cart", [-0.27, 0.0, -0.06], 0.9));
    props.push(Prop::kit("animal_cat", [0.02, 0.0, 0.045], 0.6));
    props.push(Prop::kit(form(host, "prop_lamp"), [0.215, 0.0, -0.13], 0.0));
    let giving =
        reign.campaign.ration_days(reign.town) > 0 || reign.latest(EventKind::Granary).is_some();
    let mut ids = reign.best_at(Trade::Commerce);
    let mut actors = Vec::new();
    if let Some(id) = ids.next() {
        let at = [0.005, 0.0, -0.03];
        actors.push(worker(reign, id, Gesture::Talk, at, 0.4));
    }
    let rest: Vec<usize> = reign.groups[1]
        .iter()
        .copied()
        .filter(|id| actors.iter().all(|a| a.id != *id))
        .collect();
    if giving {
        // A line of those who come for bread.
        for (n, &id) in rest.iter().take(6).enumerate() {
            let x = 0.055 + 0.044 * n as f32;
            let at = [x, 0.0, 0.055 + 0.006 * (n % 2) as f32];
            let gesture = if n == 0 { Gesture::Buy } else { Gesture::Idle };
            let look = if n == 0 {
                [0.005, 0.0, -0.03]
            } else {
                [x - 0.1, 0.0, 0.08]
            };
            actors.push(person(reign, id, gesture, at, toward(at, look)));
        }
    } else if let Some(&id) = rest.first() {
        let walk = person(reign, id, Gesture::Carry, [-0.2, 0.0, 0.045], 0.0);
        actors.push(walk.walking([-0.12, 0.0, 0.02], 5.0));
    }
    let mut set = outside(props, actors, eye([0.0, 0.085, -0.07], 0.58, 0.3));
    set.names = names;
    set
}

/// The town's chest, whoever keeps its books, and who comes to pay.
pub fn treasury(reign: &Reign) -> Set {
    let host = &reign.host;
    let mut props = walls(host, Use::Shop);
    let desk = [-0.02, 0.0, -0.02];
    let chest = [0.13, 0.0, -0.045];
    props.extend([
        thing(host, Thing::Rug, [0.02, 0.0, 0.03], 0.0).sized(1.2),
        thing(host, Thing::Desk, desk, std::f32::consts::PI),
        thing(host, Thing::Stool, [desk[0], 0.0, desk[2] - 0.034], 0.0),
        thing(
            host,
            Thing::Candle,
            [desk[0] + 0.03, TABLE, desk[2] + 0.006],
            0.0,
        ),
        thing(host, Thing::Shelf(false), [0.05, 0.0, -0.148], 0.0),
        thing(host, Thing::Shelf(false), [-0.2, 0.0, -0.148], 0.0),
        thing(host, Thing::Chest(reign.chest()), chest, -0.35).sized(2.1),
    ]);
    let mut actors = Vec::new();
    if let Some(id) = reign.ruler {
        let at = [0.07, 0.0, -0.085];
        actors.push(person(reign, id, Gesture::Talk, at, 0.3));
    }
    if let Some(id) = reign.best_at(Trade::Commerce).next() {
        let at = [desk[0], 0.0, desk[2] - 0.034];
        actors.push(person(reign, id, Gesture::SitRead, at, 0.0));
    }
    // One of each group: the levy asks them all.
    for (ids, (x, z)) in reign
        .groups
        .iter()
        .zip([(-0.085, 0.035), (-0.14, 0.055), (-0.195, 0.07)])
    {
        let id = ids
            .iter()
            .find(|&&id| actors.iter().all(|actor| actor.id != id));
        if let Some(&id) = id {
            let gesture = if x > -0.1 {
                Gesture::Buy
            } else {
                Gesture::Idle
            };
            let at = [x, 0.0, z];
            actors.push(person(reign, id, gesture, at, toward(at, desk) * 0.75));
        }
    }
    let coins = reign.campaign.treasury(reign.town);
    let mut set = outside(props, actors, indoors_eye(Use::Shop));
    set.indoors = true;
    set.names = vec![(
        [chest[0], 0.0, chest[2] + 0.055],
        format!("el tesoro\n{coins} monedas"),
    )];
    set
}

/// The houses going up, each as far as it is, and those a disaster left.
pub fn works(reign: &Reign) -> Set {
    let host = &reign.host;
    let mut props = outdoors(host, Ground::Yard, true);
    let house = Home::House.in_look(host.look).model();
    let homes = reign.works();
    let (mut actors, mut names) = (Vec::new(), Vec::new());
    let places: &[f32] = match homes.len() {
        0 | 1 => &[0.0],
        2 => &[-0.17, 0.17],
        _ => &[0.0, -0.31, 0.31],
    };
    let mut crew = reign.best_at(Trade::Craft);
    for (&(state, left), &x) in homes.iter().zip(places) {
        let (z, yaw) = (-0.17, x * -0.6);
        let label = match state {
            DwellingState::Works { stage, of } => {
                let part = (stage * u32::from(PARTS) / (of + 1)).clamp(1, u32::from(PARTS) - 1);
                props.push(Prop::new(What::Raised(house, part as u8), [x, 0.0, z], yaw));
                match left {
                    0 | 1 => "lista mañana".to_owned(),
                    n => format!("lista en {n} días"),
                }
            }
            _ => {
                props.push(Prop::kit(Home::Ruin.model(), [x, 0.0, z], yaw));
                "en ruinas".to_owned()
            }
        };
        names.push(([x, 0.0, 0.055], label));
        for (n, id) in crew.by_ref().take(2).enumerate() {
            let side = if n == 0 { -0.052 } else { 0.056 };
            let at = [x + side, 0.0, 0.01 + 0.012 * n as f32];
            let gesture = match (n, left) {
                (0, _) => Gesture::Work,
                _ => Gesture::Talk,
            };
            actors.push(worker(reign, id, gesture, at, -side * 12.0));
        }
        props.push(Prop::kit("prop_logpile", [x + 0.13, 0.0, -0.03], 0.3).sized(0.8));
    }
    if let Some(id) = reign.ruler {
        let at = [0.1, 0.0, 0.085];
        actors.push(person(reign, id, Gesture::Idle, at, -2.6 * 0.9));
    }
    let wide = if homes.len() > 1 { 0.92 } else { 0.56 };
    let mut set = outside(props, actors, eye([0.0, 0.095, -0.1], wide, 0.3));
    set.names = names;
    set
}

/// A shelf for each field of what the town knows, as full as it is near what comes next, and
/// how many of those in the room can read.
pub fn learning(reign: &Reign) -> Set {
    let host = &reign.host;
    let (campaign, town) = (reign.campaign, reign.town);
    let mut props = walls(host, Use::Hall);
    let fields = campaign.field_progress(town);
    let mut names = Vec::new();
    let middle = fields.len().saturating_sub(1) as f32 / 2.0;
    let apart = (0.5 / fields.len().max(1) as f32).min(0.13);
    for (n, field) in fields.iter().enumerate() {
        let (full, told) = match field.next {
            Some((_, goal)) => {
                let part = (field.points.min(goal) * 100) / goal.max(1);
                ((part * 4).div_ceil(100) as u8, format!("al {part} %"))
            }
            None => (4, "todo".to_owned()),
        };
        let x = (n as f32 - middle) * apart;
        props.push(thing(
            host,
            Thing::Lore(n as u8, full),
            [x, 0.0, -0.18],
            0.0,
        ));
        names.push(([x, 0.158, -0.17], format!("{}\n{told}", field.label)));
    }
    props.extend([
        thing(host, Thing::Rug, [0.0, 0.0, 0.04], 0.0).sized(1.4),
        thing(host, Thing::Form, [-0.09, 0.0, 0.03], 0.35),
        thing(host, Thing::Form, [0.09, 0.0, 0.03], -0.35),
    ]);
    // Out of ten in the room, as many read as in the town.
    let places = [
        (-0.11, 0.036),
        (0.11, 0.036),
        (-0.07, 0.022),
        (0.07, 0.022),
        (-0.02, 0.075),
        (0.045, 0.085),
        (-0.2, 0.0),
        (0.2, 0.0),
        (-0.16, 0.09),
        (0.17, 0.09),
    ];
    let read = campaign.literacy_permille(reign.world, town).unwrap_or(0) as usize;
    let readers = (read * places.len()).div_ceil(1_000);
    let (lettered, plain): (Vec<usize>, Vec<usize>) =
        reign.grown.iter().partition(|&&id| campaign.reads(id));
    let mut ids: Vec<(usize, bool)> = lettered
        .iter()
        .take(readers)
        .map(|&id| (id, true))
        .collect();
    ids.extend(plain.iter().map(|&id| (id, false)));
    let mut actors = Vec::new();
    for (n, ((id, reads), (x, z))) in ids.into_iter().zip(places).enumerate() {
        let seated = n < 4;
        let gesture = match (reads, seated) {
            (true, true) => Gesture::SitRead,
            (true, false) => Gesture::Read,
            (false, true) => Gesture::Sit,
            (false, false) => Gesture::Listen,
        };
        actors.push(person(reign, id, gesture, [x, 0.0, z], -x * 5.0));
    }
    let mut set = outside(props, actors, eye([0.0, 0.075, -0.07], 0.6, 0.4));
    set.indoors = true;
    set.names = names;
    set
}
