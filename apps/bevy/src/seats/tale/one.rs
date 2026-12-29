//! Stories of one life. What it came from and what it came to are side by side: the same person
//! on two days, each at the age they had, with a path between the two.
use strata_sim::campaign::{DeathCause, Event, EventKind};

use super::super::furniture::{Thing, DAIS};
use super::super::ground::Ground;
use super::super::life::props::{building, form, outdoors, thing, walls};
use super::super::room::Use;
use super::super::set::{Actor, Gesture, Prop, Set, What};
use super::told::{crowned, eye, scene, under, Told};
use crate::kit::figures::Trade;
use crate::scenery::{Home, Point};

/// Where each of the two days is.
const BEFORE: f32 = -0.165;
const AFTER: f32 = 0.165;

/// The land of the two days, with stones from one to the other.
fn two_days(told: &Told) -> Vec<Prop> {
    let mut props = outdoors(&told.host, Ground::Yard, false);
    for n in 0..4 {
        let x = -0.057 + 0.038 * n as f32;
        let z = 0.045 + 0.01 * if n % 2 == 0 { 1.0 } else { -1.0 };
        props.push(Prop::new(What::Step, [x, 0.0, z], n as f32 * 1.7).sized(0.8));
    }
    props
}

fn tag(told: &Told, id: usize, day: u32, at: Point) -> (Point, String) {
    let words = format!("{}\na los {} años", told.name(id), told.age_on(id, day));
    (at, words)
}

/// The top of a life: the chair of a town, or a master at the table of their trade. Returns
/// where they stand.
fn top(told: &Told, event: &Event, props: &mut Vec<Prop>, actors: &mut Vec<Actor>) -> Point {
    let host = &told.host;
    let id = told.story.cast[0];
    if event.kind == EventKind::Politics {
        props.push(Prop::kit(building(host, "civic"), [0.24, 0.0, -0.4], -0.3));
        props.push(thing(host, Thing::Throne(3), [AFTER, 0.0, -0.08], -0.15));
        let at = [AFTER - 0.005, DAIS, -0.04];
        actors.push(crowned(told.person_on(
            id,
            event.day,
            Gesture::Preach,
            at,
            -0.1,
        )));
        return [AFTER, 0.0, 0.012];
    }
    let trade = told.host.trade(id);
    let house = match trade {
        Trade::Commerce => "market",
        Trade::Faith => "chapel",
        Trade::Craft => "workshop",
        Trade::Soldier | Trade::Guard | Trade::Mercenary => "watchtower",
        _ => "civic",
    };
    props.push(Prop::kit(building(host, house), [0.24, 0.0, -0.36], -0.35));
    let at_hand = crate::seats::life::callings::things(host, trade, [AFTER, 0.0, -0.055]);
    let desk = match trade {
        _ if trade.is_calling() => None,
        Trade::Commerce => Some(Prop::kit(
            form(host, "prop_stall"),
            [AFTER, 0.0, -0.05],
            -0.1,
        )),
        Trade::Craft => Some(thing(host, Thing::Workbench, [AFTER, 0.0, -0.045], -0.1)),
        Trade::Faith => Some(thing(host, Thing::Altar, [AFTER, 0.0, -0.06], -0.1)),
        _ => Some(thing(host, Thing::Desk, [AFTER, 0.0, -0.05], -0.1)),
    };
    match desk {
        Some(desk) => props.push(desk),
        None => props.extend(at_hand),
    }
    props.push(thing(host, Thing::Chest(3), [0.26, 0.0, -0.04], -0.5).sized(1.2));
    let at = [AFTER - 0.01, 0.0, 0.015];
    actors.push(told.person_on(id, event.day, Gesture::Talk, at, -0.2));
    under(at)
}

/// A bare table before a poor door.
fn misery(told: &Told, day: u32, x: f32, gesture: Gesture, set: (&mut Vec<Prop>, &mut Vec<Actor>)) {
    let host = &told.host;
    let (props, actors) = set;
    props.push(Prop::kit(
        Home::Hut.in_look(host.look).model(),
        [x * 1.55, 0.0, -0.22],
        -x * 2.0,
    ));
    props.push(thing(host, Thing::Table(0), [x, 0.0, -0.025], 0.0));
    props.push(thing(host, Thing::Stool, [x - 0.052, 0.0, 0.01], 0.0));
    let id = told.story.cast[0];
    let at = [x - 0.052, 0.0, 0.01];
    actors.push(told.person_on(id, day, gesture, at, 0.5));
}

/// Hunger before twenty, and the top.
pub fn summit(told: &Told) -> Set {
    let mut props = two_days(told);
    let (mut actors, mut names) = (Vec::new(), Vec::new());
    let id = told.story.cast[0];
    if let Some(first) = told.first(EventKind::Hunger) {
        let parts = (&mut props, &mut actors);
        misery(told, first.day, BEFORE, Gesture::SitHungry, parts);
        if told.age_on(id, first.day) < 3 {
            // Too small to sit at any table.
            actors.pop();
            let cradle = [BEFORE - 0.035, 0.0, 0.02];
            props.push(thing(&told.host, Thing::Cradle(true), cradle, 0.4));
        }
        names.push(tag(told, id, first.day, [BEFORE - 0.03, 0.0, 0.045]));
    }
    if let Some(event) = told.events().last() {
        let at = top(told, event, &mut props, &mut actors);
        names.push(tag(told, id, event.day, at));
    }
    scene(
        props,
        actors,
        names,
        eye([0.0, 0.075, -0.05], 0.62, 0.3),
        false,
    )
}

/// The highest place, and misery. Whoever then starved has their grave by the bare table.
pub fn disgrace(told: &Told) -> Set {
    let host = &told.host;
    let mut props = two_days(told);
    let (mut actors, mut names) = (Vec::new(), Vec::new());
    let id = told.story.cast[0];
    let days: Vec<&Event> = told.events().collect();
    if let [high, .., low] = days[..] {
        // The good years are on the left here: this path goes down.
        let trade = told.host.trade(id);
        let house = if trade == Trade::Commerce {
            "market"
        } else {
            "workshop"
        };
        props.push(Prop::kit(building(host, house), [-0.25, 0.0, -0.36], 0.35));
        props.push(thing(host, Thing::Table(3), [BEFORE, 0.0, -0.03], 0.1));
        props.push(thing(host, Thing::Chest(3), [-0.27, 0.0, -0.05], 0.5).sized(1.2));
        let at = [BEFORE + 0.01, 0.0, 0.025];
        actors.push(told.person_on(id, high.day, Gesture::Cheer, at, 0.2));
        names.push(tag(told, id, high.day, under(at)));
        let parts = (&mut props, &mut actors);
        misery(told, low.day, AFTER, Gesture::SitHungry, parts);
        props.push(thing(host, Thing::Chest(0), [0.255, 0.0, -0.05], -0.5).sized(1.2));
        names.push(tag(told, id, low.day, [AFTER - 0.03, 0.0, 0.045]));
        let death = told.campaign.life(id).and_then(|life| life.death);
        if death == Some(DeathCause::Hunger) {
            props.push(Prop::kit("prop_grave_cross", [0.25, 0.0, 0.035], -0.3));
        }
    }
    scene(
        props,
        actors,
        names,
        eye([0.0, 0.075, -0.05], 0.62, 0.3),
        false,
    )
}

/// The day they left with what they had, and what they came to be where they arrived.
pub fn anew(told: &Told) -> Set {
    let host = &told.host;
    let mut props = two_days(told);
    let (mut actors, mut names) = (Vec::new(), Vec::new());
    let id = told.story.cast[0];
    if let Some(flight) = told.first(EventKind::Relocation) {
        props.push(Prop::kit("building_ruin", [-0.27, 0.0, -0.25], 0.5));
        props.push(Prop::kit(
            form(host, "prop_cart"),
            [-0.255, 0.0, -0.01],
            1.3,
        ));
        // Those who went along are the ones the event names.
        let mut with: Vec<usize> = flight.actors.clone();
        with.retain(|&other| other != id && told.age_on(other, flight.day) >= 3);
        let at = [BEFORE + 0.015, 0.0, 0.025];
        actors.push(told.person_on(id, flight.day, Gesture::Walk, at, 1.2));
        names.push(tag(told, id, flight.day, under(at)));
        let spots = [
            [-0.2, 0.0, 0.05],
            [-0.13, 0.0, -0.035],
            [-0.185, 0.0, -0.05],
        ];
        for (&other, at) in with.iter().zip(spots) {
            actors.push(told.person_on(other, flight.day, Gesture::Carry, at, 1.2));
        }
    }
    if let Some(event) = told.events().last() {
        let at = top(told, event, &mut props, &mut actors);
        names.push(tag(told, id, event.day, at));
    }
    scene(
        props,
        actors,
        names,
        eye([0.0, 0.075, -0.05], 0.64, 0.3),
        false,
    )
}

/// Caught at a stranger's door, and years later on the chair.
pub fn thief(told: &Told) -> Set {
    let host = &told.host;
    let mut props = two_days(told);
    let (mut actors, mut names) = (Vec::new(), Vec::new());
    let id = told.story.cast[0];
    if let Some(caught) = told.first(EventKind::Justice) {
        let house = Home::House.in_look(host.look).model();
        props.push(Prop::kit(house, [-0.23, 0.0, -0.17], 0.4));
        props.push(Prop::kit("prop_sacks", [BEFORE + 0.055, 0.0, 0.0], 0.4).sized(0.8));
        let at = [BEFORE, 0.0, 0.03];
        actors.push(told.person_on(id, caught.day, Gesture::Grieve, at, 0.3));
        names.push(tag(told, id, caught.day, under(at)));
        let then = Told::at(
            told.world,
            told.story,
            caught.day,
            caught.town.unwrap_or(told.town),
        );
        let watch = then.map_or(Vec::new(), |then| then.folk(2, &[id]));
        for (&other, x) in watch.iter().zip([-0.055, 0.06]) {
            let at = [BEFORE + x, 0.0, -0.035];
            actors.push(told.person_on(other, caught.day, Gesture::Argue, at, -x * 12.0));
            props.push(Prop::kit("tool_spear", [at[0] - 0.022, 0.0, at[2]], 0.0));
        }
    }
    if let Some(event) = told.events().last() {
        let at = top(told, event, &mut props, &mut actors);
        names.push(tag(told, id, event.day, at));
    }
    scene(
        props,
        actors,
        names,
        eye([0.0, 0.075, -0.05], 0.62, 0.3),
        false,
    )
}

/// Someone old who came through every illness, up and about beside the bed they left each time.
/// There is a jar on the shelves and a candle for as many as they were, up to those that fit.
pub fn tough(told: &Told) -> Set {
    let host = &told.host;
    let id = told.story.cast[0];
    // The story ends the day they died: this is the last month they were well.
    let day = told.day.saturating_sub(28);
    let mut props = walls(host, Use::Home);
    props.extend([
        thing(host, Thing::Bed, [-0.165, 0.0, -0.07], 0.0),
        thing(host, Thing::Hearth, [0.02, 0.0, -0.125], 0.0),
        thing(host, Thing::Shelf(true), [0.14, 0.0, -0.138], 0.0),
        thing(host, Thing::Table(2), [0.1, 0.0, 0.0], 0.0),
        thing(host, Thing::Rug, [-0.03, 0.0, 0.03], 0.0),
    ]);
    let ills = told.story.events.len();
    for n in 0..ills.min(12) {
        let (row, place) = (n / 6, n % 6);
        let at = [
            0.075 + 0.0105 * place as f32,
            0.034,
            -0.012 + 0.017 * row as f32,
        ];
        props.push(thing(host, Thing::Candle, at, 0.0).sized(0.62));
    }
    let at = [-0.035, 0.0, 0.03];
    let mut actors = vec![told.person_on(id, day, Gesture::Cheer, at, 0.15)];
    let mut near: Vec<usize> = told.world.person(id).partner.into_iter().collect();
    near.extend(told.children(id));
    near.extend(told.descendants(id, 8));
    let mut met = std::collections::BTreeSet::new();
    near.retain(|&other| told.lived(other) && told.age_on(other, day) >= 3 && met.insert(other));
    let spots = [
        ([0.045, 0.0, 0.06], -1.1),
        ([-0.105, 0.0, 0.035], 1.2),
        ([0.17, 0.0, 0.05], -1.3),
        ([-0.085, 0.0, 0.095], 0.9),
    ];
    for (&other, (at, yaw)) in near.iter().zip(spots) {
        actors.push(told.person_on(other, day, Gesture::Listen, at, yaw));
    }
    let words = format!("{}\n{} años", told.name(id), told.age(id));
    let view = eye([0.0, 0.066, -0.01], 0.54, 0.36);
    scene(props, actors, vec![(under(at), words)], view, true)
}
