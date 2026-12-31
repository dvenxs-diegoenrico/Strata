//! From the field to the table: the town's mill, oven and brewery with whoever works in them, and
//! how a home gets its bread. A life and a town share these scenes: each sees them from its seat.
//! What stands, who is at it, who buys there and how much there is are read from the world; a
//! workshop that is shut is seen shut, and one that is going up, as far as it has got.
use strata_sim::campaign::{BreadWay, Order, Raising, Skill, Thing as Owned, WorkshopKind};
use strata_sim::demo_world::TOWN_NAMES;

use super::choice::board::Board;
use super::furniture::{Thing, CELLAR, RACK, RISING};
use super::ground::Ground;
use super::life::props::{building, form, outdoors_eye, thing};
use super::life::{furnished, Seen};
use super::line::many;
use super::room::Use;
use super::set::{toward, Blow, Gesture, Prop, Set, What};
use crate::kit::stages::PARTS;
use crate::scenery::Point;

/// Neighbours served for each loaf on the racks, and weeks of beer for each cask.
const A_LOAF: u32 = 6;
const A_CASK: u32 = 60;

/// How a workshop of the town is today.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    /// Whoever works there is at it.
    Open,
    /// The fire shut it until it is mended.
    Burnt,
    /// It stands and there is nobody in it.
    Empty,
    /// It is going up.
    Rising(Raising),
    /// The town has none.
    Missing,
}

pub fn state(seen: &Seen, kind: WorkshopKind) -> State {
    let (campaign, town) = (seen.campaign, seen.town());
    if let Some(raising) = campaign.raising_shop(town, kind) {
        return State::Rising(raising);
    }
    let shop = campaign.workshops(town).iter().find(|s| s.kind == kind);
    match shop {
        None => State::Missing,
        Some(shop) if shop.closed_until > campaign.day() => State::Burnt,
        Some(shop) if shop.workers.is_empty() => State::Empty,
        Some(_) => State::Open,
    }
}

/// How far up a building is, in the drawings it has on its way.
pub fn part(raising: &Raising) -> u8 {
    let done = raising.of.saturating_sub(raising.left);
    let part = done * u32::from(PARTS) / raising.of.max(1);
    part.min(u32::from(PARTS) - 1) as u8
}

pub(super) fn model(kind: WorkshopKind) -> &'static str {
    match kind {
        WorkshopKind::Mill => "mill",
        WorkshopKind::Bakery => "bakery",
        WorkshopKind::Brewery => "brewery",
    }
}

/// Those who work there, `first` before the rest.
pub(super) fn workers(seen: &Seen, kind: WorkshopKind, first: Option<usize>) -> Vec<usize> {
    let shops = seen.campaign.workshops(seen.town()).iter();
    let mut ids: Vec<usize> = shops
        .filter(|shop| shop.kind == kind)
        .flat_map(|shop| shop.workers.iter().copied())
        .filter(|&id| seen.alive(id) && seen.world.person(id).town == seen.town())
        .collect();
    ids.sort_by_key(|&id| (Some(id) != first, id));
    ids
}

/// One grown person of each home of the town that `fits`, in an order that mixes them.
pub(super) fn callers(seen: &Seen, count: usize, fits: impl Fn(usize) -> bool) -> Vec<usize> {
    let mut homes = std::collections::BTreeSet::new();
    let mut ids: Vec<usize> = seen
        .world
        .residents(seen.town())
        .filter(|&id| seen.age(id) >= 16)
        .collect();
    ids.sort_by_key(|&id| (crate::relief::scatter(id * 13 + 5), id));
    ids.retain(|&id| {
        let home = seen.campaign.life(id).map(|life| life.household);
        home.is_some_and(|home| homes.len() < count && fits(home) && homes.insert(home))
    });
    ids
}

/// The workshop as it is today. `first` works there and is seen at the main task, and `buyer`
/// has come for something.
pub fn shop(seen: &Seen, kind: WorkshopKind, first: Option<usize>, buyer: Option<usize>) -> Set {
    match state(seen, kind) {
        State::Rising(raising) => rising(seen, kind, &raising),
        State::Burnt => burnt(seen, kind, first),
        State::Missing => missing(seen),
        open => inside(seen, kind, open == State::Open, first, buyer),
    }
}

/// Where whoever works in each shop stands, the main task first, and what is seen of them.
pub(super) type Post = (Point, Gesture, f32);

fn inside(
    seen: &Seen,
    kind: WorkshopKind,
    open: bool,
    first: Option<usize>,
    buyer: Option<usize>,
) -> Set {
    let mut board = Board::room(seen, Use::Shop);
    let campaign = seen.campaign;
    let post = fit_out(&mut board, kind, open);
    if open {
        staff(&mut board, seen, kind, first, post);
        let wants = |home: usize| match kind {
            WorkshopKind::Mill => campaign.order(home) == Order::Flour,
            WorkshopKind::Bakery => campaign.bread_way(home) == BreadWay::TownOven,
            // Whoever drinks the beer is not written down: nobody is said to.
            WorkshopKind::Brewery => false,
        };
        let mut line: Vec<usize> = buyer.into_iter().collect();
        line.extend(callers(seen, 6, wants));
        let look = [0.02, 0.0, 0.0];
        let places = [[0.095, 0.0, 0.05], [0.145, 0.0, 0.035], [0.19, 0.0, 0.06]];
        let gestures = [Gesture::Buy, Gesture::Idle, Gesture::Listen];
        board.group(&line, &places, look, &gestures);
    }
    board.finish(0.44)
}

/// What a workshop has inside, as far as it is working. Returns where its main task is done.
pub(super) fn fit_out(board: &mut Board, kind: WorkshopKind, open: bool) -> Post {
    let seen = board.seen;
    let (campaign, town) = (seen.campaign, seen.town());
    let served = campaign
        .workshops(town)
        .iter()
        .find(|shop| shop.kind == kind)
        .map_or(0, |shop| shop.served);
    match kind {
        WorkshopKind::Mill => {
            let stones = Thing::Millstones(open);
            board
                .props
                .push(thing(seen, stones, [-0.05, 0.0, -0.05], 0.0).sized(1.25));
            let days = campaign.grain_days(seen.world, town);
            let grain = days.div_ceil(20).min(12) as u8;
            board.thing(Thing::Sacks(grain), [-0.205, 0.0, -0.09], 0.5);
            if open {
                board.put(Prop::kit("prop_sacks", [0.105, 0.0, -0.11], -0.3));
            }
            ([0.03, 0.0, 0.055], Gesture::Work, -0.4)
        }
        WorkshopKind::Bakery => {
            let oven = thing(seen, Thing::Oven(open), OVEN, 0.12);
            board.put(oven.sized(1.3));
            board.thing(Thing::Trough, [-0.02, 0.0, 0.03], 0.0);
            let loaves = if open { served.div_ceil(A_LOAF) } else { 0 };
            let near = loaves.min(u32::from(RACK));
            let far = (loaves - near).min(u32::from(RACK));
            board.thing(Thing::Rack(near as u8), [0.03, 0.0, -0.142], 0.0);
            board.thing(Thing::Rack(far as u8), [0.145, 0.0, -0.142], 0.0);
            board.put(Prop::kit("prop_sacks", [-0.215, 0.0, 0.0], 0.8).sized(0.9));
            ([-0.044, 0.0, -0.022], Gesture::Work, 0.0)
        }
        WorkshopKind::Brewery => {
            let boiler = thing(seen, Thing::Boiler(open), OVEN, 0.0);
            board.put(boiler.sized(1.35));
            let beer = campaign.beer(town);
            for x in [-0.03, 0.05] {
                board.thing(Thing::Tub(open), [x, 0.0, -0.115], x * 4.0);
            }
            let casks = beer.div_ceil(A_CASK).min(u32::from(CELLAR)) as u8;
            let pile = thing(seen, Thing::Casks(casks), [0.17, 0.0, -0.11], -0.2);
            board.put(pile.sized(1.2));
            board.thing(Thing::Sacks(3), [-0.215, 0.0, 0.0], 0.8);
            (
                [-0.085, 0.0, -0.045],
                Gesture::Work,
                toward([-0.085, 0.0, -0.045], OVEN) * 0.55,
            )
        }
    }
}

/// Where the oven or the boiler of a workshop is.
pub(super) const OVEN: Point = [-0.145, 0.0, -0.105];

fn staff(
    board: &mut Board,
    seen: &Seen,
    kind: WorkshopKind,
    first: Option<usize>,
    (at, gesture, yaw): Post,
) {
    let mut ids = workers(seen, kind, first).into_iter();
    if let Some(id) = ids.next() {
        board.who(id, gesture, at, yaw);
        board.name(id, [at[0], 0.0, at[2].max(0.045) + 0.02], "");
    }
    // The next one goes to and fro with what is made, and the third is by the fire.
    let to = match kind {
        WorkshopKind::Mill => ([-0.14, 0.0, 0.02], [0.02, 0.0, 0.1]),
        WorkshopKind::Bakery => ([-0.1, 0.0, -0.035], [0.05, 0.0, -0.09]),
        WorkshopKind::Brewery => ([-0.02, 0.0, -0.06], [0.12, 0.0, -0.055]),
    };
    if let Some(id) = ids.next() {
        board.own(seen.plain(id, Gesture::Carry, to.0, 0.0).walking(to.1, 6.0));
    }
    let last = [-0.185, 0.0, -0.02];
    if let Some(id) = ids.next() {
        board.who(id, Gesture::Talk, last, 1.0);
    }
}

fn rising(seen: &Seen, kind: WorkshopKind, raising: &Raising) -> Set {
    let mut board = Board::outdoors(seen, Ground::Yard);
    let whole = building(seen, model(kind));
    let up = What::Raised(whole, part(raising));
    board.put(Prop::new(up, [0.0, 0.0, -0.21], 0.12));
    board.put(Prop::kit(form(seen, "prop_logpile"), [0.215, 0.0, -0.06], 0.3).sized(0.8));
    board.put(Prop::kit("prop_crate", [-0.21, 0.0, -0.08], 0.4));
    let crew = std::iter::once(raising.builder).chain(raising.helpers.iter().copied());
    let places = [
        ([-0.06, 0.0, 0.01], Gesture::Work, 0.6),
        ([0.075, 0.0, 0.0], Gesture::Work, -0.6),
        ([0.15, 0.0, 0.045], Gesture::Talk, -0.9),
    ];
    let here = |&id: &usize| seen.alive(id) && seen.world.person(id).town == seen.town();
    for (id, (at, gesture, yaw)) in crew.filter(here).zip(places) {
        if raising.builder == id {
            board.own(seen.actor(id, gesture, at, yaw));
            board.name(id, [at[0], 0.0, at[2] + 0.01], "sabe levantarlo");
        } else {
            board.own(seen.actor(id, gesture, at, yaw));
        }
    }
    let mut set = board.finish(0.44);
    // Far enough back to see all of it, however tall.
    set.eye = outdoors_eye(0.5);
    set.eye.at = [0.0, 0.12, -0.06];
    set
}

fn burnt(seen: &Seen, kind: WorkshopKind, first: Option<usize>) -> Set {
    let mut board = Board::outdoors(seen, Ground::Yard);
    let black = What::Struck(building(seen, model(kind)), Blow::Charred);
    board.put(Prop::new(black, [0.0, 0.0, -0.16], 0.12));
    let ids = workers(seen, kind, first);
    let places = [[-0.05, 0.0, 0.03], [0.05, 0.0, 0.02], [0.12, 0.0, 0.045]];
    let gestures = [Gesture::Grieve, Gesture::Listen, Gesture::Talk];
    board.group(&ids, &places, [0.0, 0.0, -0.05], &gestures);
    board.finish(0.44)
}

/// The ground where there is none: only for whoever asks to see it.
fn missing(seen: &Seen) -> Set {
    let mut board = Board::outdoors(seen, Ground::Yard);
    board.put(Prop::kit("prop_sacks", [-0.05, 0.0, -0.05], 0.3));
    board.put(Prop::kit("prop_cart", [0.09, 0.0, -0.08], -0.5));
    board.finish(0.44)
}

/// What is to be seen in a workshop, in words.
pub fn shop_caption(seen: &Seen, kind: WorkshopKind) -> String {
    let (campaign, town) = (seen.campaign, seen.town());
    let place = TOWN_NAMES[town];
    let name = |id: usize| seen.world.person(id).name(id);
    let the = match kind {
        WorkshopKind::Mill => "El molino",
        WorkshopKind::Bakery => "El horno",
        WorkshopKind::Brewery => "La cervecería",
    };
    match state(seen, kind) {
        State::Rising(raising) => format!(
            "{the} de {place} se está levantando. Dirige la obra {}; faltan {} de trabajo.",
            name(raising.builder),
            many(raising.left as usize, "jornada")
        ),
        State::Burnt => {
            let days = campaign
                .workshops(town)
                .iter()
                .find(|shop| shop.kind == kind)
                .map_or(0, |shop| shop.closed_until.saturating_sub(campaign.day()));
            let shut = if kind == WorkshopKind::Brewery {
                "cerrada"
            } else {
                "cerrado"
            };
            format!(
                "El fuego ha dejado {} {shut}. Faltan {} para que vuelva a abrir.",
                the.to_lowercase(),
                many(days as usize, "día")
            )
        }
        State::Missing => match kind {
            WorkshopKind::Mill => format!("{place} no tiene molino."),
            WorkshopKind::Bakery => format!("{place} no tiene horno del pueblo."),
            WorkshopKind::Brewery => format!("{place} no tiene cervecería."),
        },
        State::Empty if kind == WorkshopKind::Brewery && campaign.brewing_banned(town) => {
            format!("Las calderas de {place} están frías: está prohibido hacer cerveza.")
        }
        State::Empty => {
            let inside = match kind {
                WorkshopKind::Brewery => "ella",
                _ => "él",
            };
            format!("{the} de {place} está en silencio: nadie trabaja en {inside}.")
        }
        State::Open => {
            let shops = campaign.workshops(town).iter();
            let Some(shop) = shops.into_iter().find(|shop| shop.kind == kind) else {
                return String::new();
            };
            let days = match shop.days {
                7 => "todos los días".to_owned(),
                n => format!("{} por semana", many(n as usize, "día")),
            };
            match kind {
                WorkshopKind::Mill => format!(
                    "{the} de {place} muele {days} para {}.",
                    many(shop.served as usize, "vecino")
                ),
                WorkshopKind::Bakery => format!(
                    "{the} de {place} cuece {days} el pan de {}.",
                    many(shop.served as usize, "vecino")
                ),
                WorkshopKind::Brewery => {
                    let left = match campaign.beer(town) {
                        0 => "No queda cerveza hecha.".to_owned(),
                        1 => "Queda 1 jarra.".to_owned(),
                        n => format!("Quedan {}.", many(n as usize, "jarra")),
                    };
                    format!("{the} de {place} trabaja {days}. {left}")
                }
            }
        }
    }
}

/// Where the oven of a home stands, and its hand mill.
pub const HOME_OVEN: Point = [-0.122, 0.0, -0.112];
const HOME_MILL: Point = [0.2, 0.0, -0.03];

/// What a home has to make its bread with: its oven, or as much of it as there is, and its mill.
pub fn kitchen(seen: &Seen) -> Vec<Prop> {
    let home = seen.life.household;
    let put = |what, at, yaw| thing(seen, what, at, yaw);
    let mut out = Vec::new();
    for owned in seen.campaign.owned(home) {
        out.push(match owned.thing {
            Owned::Oven => put(Thing::Oven(false), HOME_OVEN, 0.1),
            Owned::HandMill => put(Thing::HandMill(false), HOME_MILL, 0.0),
        });
    }
    if let Some((Owned::Oven, raising)) = seen.campaign.raising_thing(home) {
        out.push(put(Thing::OvenRising(ring(&raising)), HOME_OVEN, 0.1));
    }
    out
}

fn ring(raising: &Raising) -> u8 {
    let done = raising.of.saturating_sub(raising.left);
    (done * u32::from(RISING) / raising.of.max(1)).min(u32::from(RISING) - 1) as u8
}

/// Of a home, whoever knows most of baking among those who can stand at the board.
fn baker(seen: &Seen, home: usize) -> Option<usize> {
    let members = &seen.campaign.household(home)?.members;
    members
        .iter()
        .copied()
        .filter(|&id| seen.alive(id) && seen.age(id) >= 10)
        .max_by_key(|&id| {
            let knows = seen.campaign.skill_in(id, Skill::Baking);
            (knows, std::cmp::Reverse(id))
        })
}

/// How the bread of a home is made, or what it eats instead.
pub fn bread(seen: &Seen) -> Set {
    let (campaign, home) = (seen.campaign, seen.life.household);
    match campaign.bread_way(home) {
        BreadWay::TownOven if state(seen, WorkshopKind::Bakery) == State::Open => {
            shop(seen, WorkshopKind::Bakery, None, Some(seen.id))
        }
        BreadWay::OwnOven => baking(seen, home),
        BreadWay::LentOven => baking(seen, campaign.bakes_in(home).unwrap_or(home)),
        BreadWay::Neighbour | BreadWay::TownOven => bought(seen),
        BreadWay::Boiled => boiled(seen),
    }
}

/// A home where there is an oven, on the day it bakes: whoever knows how, whoever lives there
/// and whoever comes, to bake their own or to buy.
fn baking(seen: &Seen, home: usize) -> Set {
    let hers = baker(seen, home).and_then(|id| Seen::of(seen.world, id));
    let host = hers.as_ref().unwrap_or(seen);
    let mut board = Board::room(seen, Use::Home);
    board.props = furnished(host);
    for prop in &mut board.props {
        match &mut prop.what {
            What::Thing(Thing::Oven(lit), _) => *lit = true,
            // Whoever has a mill grinds as they bake.
            What::Thing(Thing::HandMill(works), _) => *works = true,
            _ => {}
        }
    }
    let trough = [0.0, 0.0, 0.022];
    board.thing(Thing::Trough, trough, 0.0);
    let guests = seen.campaign.oven_guests(home);
    let lent = home != seen.life.household;
    let hand = seen.campaign.good_hands(seen.town()).contains(&host.id);
    let at = [-0.026, 0.0, -0.028];
    if host.life.death.is_none() {
        board.who(host.id, Gesture::Work, at, 0.0);
        let line = if hand { "hornea para la calle" } else { "" };
        board.name(host.id, [at[0], 0.0, 0.055], line);
    }
    if lent || seen.id != host.id {
        // The followed one is at the board too, with their own dough or lending a hand.
        let near = [0.045, 0.0, -0.026];
        let gesture = if seen.age(seen.id) >= 10 {
            Gesture::Work
        } else {
            Gesture::Listen
        };
        board.who(seen.id, gesture, near, -0.15);
    }
    let mut others: Vec<usize> = guests
        .iter()
        .filter(|&&guest| guest != seen.life.household)
        .filter_map(|&guest| baker(seen, guest))
        .collect();
    if hand {
        let buys = |home| seen.campaign.bread_way(home) == BreadWay::Neighbour;
        // Nobody is said to buy from this one when there are others who bake for the street.
        if seen.campaign.good_hands(seen.town()).len() == 1 {
            others.extend(callers(seen, 3, buys));
        }
    }
    let own = host.household().into_iter().filter(|&id| host.age(id) >= 3);
    others.extend(own);
    let places = [
        [0.11, 0.0, 0.035],
        [-0.105, 0.0, 0.03],
        [0.07, 0.0, 0.085],
        [-0.06, 0.0, 0.09],
    ];
    let gestures = [Gesture::Buy, Gesture::Listen, Gesture::Talk, Gesture::Idle];
    board.group(&others, &places, trough, &gestures);
    board.finish(0.44)
}

/// The bread comes made from outside: on the board of the home, and nobody bakes.
fn bought(seen: &Seen) -> Set {
    let mut board = Board::room(seen, Use::Home);
    board.props = furnished(seen);
    let table = [0.0, 0.0, 0.02];
    board.thing(Thing::Table(seen.food()), table, 0.0);
    let loaves = seen.household().len() as u8 + 1;
    board.thing(Thing::Rack(loaves.min(RACK)), [0.06, 0.0, -0.09], 0.0);
    board.own(
        seen.plain(seen.id, Gesture::Carry, [-0.12, 0.0, 0.085], 0.0)
            .going([0.045, 0.0, -0.045], Gesture::Buy, 2.8),
    );
    family(&mut board, seen, table);
    board.finish(0.44)
}

/// The pot of grain on the fire: there is no oven to use, or it is still being made.
fn boiled(seen: &Seen) -> Set {
    let mut board = Board::room(seen, Use::Home);
    board.props = furnished(seen);
    let table = [0.0, 0.0, 0.025];
    board.thing(Thing::Gruel(seen.food()), table, 0.0);
    let hearth = [0.165, 0.0, -0.118];
    let making = seen.campaign.raising_thing(seen.life.household);
    if let Some((Owned::Oven, raising)) = &making {
        let at = [-0.075, 0.0, -0.05];
        let id = raising.builder;
        if seen.alive(id) && seen.world.person(id).town == seen.town() {
            board.own(seen.actor(id, Gesture::Work, at, toward(at, HOME_OVEN)));
            board.name(id, [-0.12, 0.0, -0.03], "hace el horno");
        }
    }
    let at = [0.115, 0.0, -0.075];
    board.who(seen.id, Gesture::Eat, at, toward(at, hearth) * 0.6);
    family(&mut board, seen, table);
    board.finish(0.44)
}

fn family(board: &mut Board, seen: &Seen, table: Point) {
    let places = [
        [-0.09, 0.0, 0.03],
        [0.09, 0.0, 0.04],
        [-0.045, 0.0, 0.085],
        [0.045, 0.0, 0.09],
    ];
    let gestures = [
        Gesture::Listen,
        Gesture::Talk,
        Gesture::Idle,
        Gesture::Listen,
    ];
    board.group(&seen.household(), &places, table, &gestures);
}

pub fn bread_caption(seen: &Seen) -> String {
    let (campaign, home) = (seen.campaign, seen.life.household);
    let name = |id: usize| seen.world.person(id).name(id);
    let me = name(seen.id);
    match campaign.bread_way(home) {
        BreadWay::TownOven => format!("En casa de {me} se come pan del horno del pueblo."),
        BreadWay::Neighbour => {
            let hands = campaign.good_hands(seen.town());
            match hands {
                [one] => format!("En casa de {me} se come el pan que hornea {}.", name(*one)),
                _ => format!("En casa de {me} se come pan de un vecino que hornea para la calle."),
            }
        }
        BreadWay::OwnOven => {
            let guests = campaign.oven_guests(home).len();
            let lends = match guests {
                0 => String::new(),
                n => format!(
                    " También lo {} {}.",
                    if n == 1 { "usa" } else { "usan" },
                    homes(n)
                ),
            };
            format!("En casa de {me} hay horno propio.{lends}")
        }
        BreadWay::LentOven => {
            let host = campaign.bakes_in(home).and_then(|host| baker(seen, host));
            match host {
                Some(host) => format!("En casa de {me} no hay horno: se usa el de {}.", name(host)),
                None => format!("En casa de {me} no hay horno: se usa uno prestado."),
            }
        }
        BreadWay::Boiled => match campaign.raising_thing(home) {
            Some((Owned::Oven, raising)) => format!(
                "En casa de {me} todavía se hierve el grano. Al horno le quedan {} de trabajo.",
                many(raising.left as usize, "jornada")
            ),
            _ => format!("En casa de {me} no hay horno: el grano se hierve."),
        },
    }
}

fn homes(count: usize) -> String {
    match count {
        1 => "otra casa".to_owned(),
        n => format!("otras {n} casas"),
    }
}

/// The ways a town's homes get their bread, side by side: a place for each that is in use, with
/// the homes that use it and as many people as their part of the town.
pub fn ways(seen: &Seen) -> Set {
    let mut board = Board::outdoors(seen, Ground::Plaza);
    let ways = seen.campaign.bread_ways(seen.town());
    let all = [
        (BreadWay::Boiled, ways.boiled, "grano hervido"),
        (BreadWay::OwnOven, ways.own_oven, "horno propio"),
        (BreadWay::LentOven, ways.lent_oven, "horno prestado"),
        (BreadWay::Neighbour, ways.neighbour, "de un vecino"),
        (BreadWay::TownOven, ways.town_oven, "horno del pueblo"),
    ];
    let used: Vec<_> = all.into_iter().filter(|&(_, homes, _)| homes > 0).collect();
    let total: u32 = used.iter().map(|&(_, homes, _)| homes).sum();
    let apart = (0.5 / used.len().max(1) as f32).min(0.16);
    let middle = used.len().saturating_sub(1) as f32 / 2.0;
    for (n, &(way, homes, words)) in used.iter().enumerate() {
        let x = (n as f32 - middle) * apart;
        let at = [x, 0.0, -0.13];
        match way {
            // The oldest fire is on the ground and has no pot: the cauldron stands in for it.
            BreadWay::Boiled if seen.look == 0 => board.thing(Thing::Boiler(true), at, 0.0),
            BreadWay::Boiled => board.thing(Thing::Hearth, at, 0.0),
            BreadWay::OwnOven | BreadWay::LentOven => board.thing(Thing::Oven(true), at, 0.0),
            BreadWay::Neighbour => board.thing(Thing::Rack(12), at, 0.0),
            BreadWay::TownOven => {
                let oven = building(seen, "bakery");
                board.put(Prop::kit(oven, [x, 0.0, -0.34], -x * 0.8));
                board.thing(Thing::Rack(RACK), at, 0.0);
            }
        }
        // Out of ten, as many as their part, and at least one of each.
        let people = ((homes * 10 + total / 2) / total.max(1)).clamp(1, 6) as usize;
        let who = callers(seen, people, |home| seen.campaign.bread_way(home) == way);
        let places: Vec<Point> = (0..people)
            .map(|k| {
                let row = k / 2;
                let side = if k % 2 == 0 { -0.5 } else { 0.5 };
                let wide = 0.074 - 0.018 * row as f32;
                [x + side * wide, 0.0, 0.035 + 0.042 * row as f32]
            })
            .collect();
        let gestures = [Gesture::Talk, Gesture::Listen, Gesture::Eat, Gesture::Idle];
        board.group(&who, &places, at, &gestures);
        let homes = many(homes as usize, "casa");
        board.sign([x, 0.0, 0.13], format!("{words}\n{homes}"));
    }
    let mut set = board.finish(0.44);
    set.eye = super::set::Eye {
        at: [0.0, 0.03, -0.02],
        wide: 0.6,
        tall: 0.3,
        pitch: 0.4,
        yaw: 0.0,
    };
    set
}

pub fn ways_caption(seen: &Seen) -> String {
    let ways = seen.campaign.bread_ways(seen.town());
    let bread = ways.own_oven + ways.lent_oven + ways.neighbour + ways.town_oven;
    let all = bread + ways.boiled;
    let place = TOWN_NAMES[seen.town()];
    match (bread, all) {
        (0, _) => format!("En {place} todas las casas hierven el grano: aún no se come pan."),
        (some, all) if some == all => format!("En {place} se come pan en todas las casas."),
        (some, all) => format!("En {place} se come pan en {some} de {all} casas."),
    }
}

#[cfg(test)]
mod tests;
