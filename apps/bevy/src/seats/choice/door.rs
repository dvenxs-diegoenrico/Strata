//! What is decided at somebody's door: a chest left open, a wedding, a neighbour in need and a
//! home about to leave.
use super::board::{home_of, Board};
use crate::kit::figures::Trade;
use crate::seats::furniture::{Thing, TABLE};
use crate::seats::ground::Ground;
use crate::seats::life::props::{building, form};
use crate::seats::life::Seen;
use crate::seats::set::{toward, Gesture, Prop, Set};
use strata_sim::demo_world::TOWN_NAMES;

/// Someone's chest stands open at their door while they look the other way.
pub fn temptation(seen: &Seen, owner: usize, option: Option<usize>) -> Set {
    let mut board = Board::outdoors(seen, Ground::Yard);
    board.house([0.1, 0.0, -0.17], -0.2);
    board.put(Prop::kit(
        form(seen, "prop_barrel"),
        [-0.02, 0.0, -0.13],
        0.0,
    ));
    let chest = [0.035, 0.0, -0.03];
    let left = if option == Some(0) { 1 } else { 2 };
    board.thing(Thing::Chest(left), chest, 0.25);
    let (near, away) = ([0.0, 0.0, 0.02], [-0.16, 0.0, 0.045]);
    let mut theirs = [0.19, 0.0, -0.035];
    match option {
        None => {
            let me = [-0.075, 0.0, 0.025];
            board.who(seen.id, Gesture::Idle, me, toward(me, chest));
            board.name(seen.id, me, "");
        }
        Some(0) => {
            board.goes(seen.id, Gesture::Carry, near, away, (Gesture::Carry, -1.2));
            board.name(seen.id, away, "");
        }
        Some(1) => {
            board.goes(seen.id, Gesture::Walk, near, away, (Gesture::Idle, -0.5));
            board.name(seen.id, away, "");
        }
        Some(_) => {
            theirs = [0.125, 0.0, 0.02];
            let me = [0.02, 0.0, 0.035];
            board.goes(seen.id, Gesture::Walk, away, me, (Gesture::Talk, 1.2));
            board.name(seen.id, me, "");
        }
    }
    if option.is_some_and(|option| option > 1) {
        board.who(owner, Gesture::Listen, theirs, -1.1);
    } else {
        // Their back to the chest.
        board.who(owner, Gesture::Idle, theirs, 1.9);
    }
    board.name(owner, theirs, "");
    board.finish(0.48)
}

/// Two who could marry, and the families of both.
pub fn pledge(seen: &Seen, other: usize, option: Option<usize>) -> Set {
    let mut board = Board::outdoors(seen, Ground::Meadow);
    let (mut mine, mut theirs) = ([-0.05, 0.0, 0.005], [0.05, 0.0, 0.005]);
    for (n, (x, z)) in [(-0.11, -0.12), (0.12, -0.12), (-0.24, 0.05), (0.23, 0.06)]
        .into_iter()
        .enumerate()
    {
        board.put(Prop::kit("nature_flowers", [x, 0.0, z], n as f32));
    }
    let watch = [0.0, 0.0, 0.0];
    match option {
        None => {
            board.put(Prop::kit("nature_oak", [0.0, 0.0, -0.17], 0.4).sized(1.3));
            board.who(seen.id, Gesture::Listen, mine, 1.0);
            board.who(other, Gesture::Talk, theirs, -1.0);
        }
        Some(0) => {
            let chapel = building(seen, "chapel");
            board.put(Prop::kit(chapel, [-0.36, 0.0, -0.42], 0.6));
            board.thing(Thing::Arch, [0.0, 0.0, -0.045], 0.0);
            (mine, theirs) = ([-0.034, 0.0, -0.02], [0.034, 0.0, -0.02]);
            board.who(seen.id, Gesture::Talk, mine, 0.95);
            board.who(other, Gesture::Listen, theirs, -0.95);
            if let Some(priest) = seen.professional(Trade::Faith) {
                board.who(priest, Gesture::Preach, [0.0, 0.0, -0.075], 0.0);
            }
        }
        Some(1) => {
            // Each on a bench of their own: there is time.
            board.put(Prop::kit("nature_oak", [0.0, 0.0, -0.17], 0.4).sized(1.3));
            (mine, theirs) = ([-0.075, 0.0, 0.0], [0.075, 0.0, 0.0]);
            board.thing(Thing::Form, mine, 0.35);
            board.thing(Thing::Form, theirs, -0.35);
            board.who(seen.id, Gesture::SitTalk, mine, 0.6);
            board.who(other, Gesture::Sit, theirs, -0.6);
        }
        Some(_) => {
            board.put(Prop::kit("nature_oak", [0.0, 0.0, -0.17], 0.4).sized(1.3));
            let from = mine;
            mine = [-0.105, 0.0, 0.055];
            board.goes(seen.id, Gesture::Walk, from, mine, (Gesture::Idle, -0.7));
            board.who(other, Gesture::Stand, theirs, -0.8);
        }
    }
    let name = |z: f32| if option == Some(0) { 0.02 } else { z };
    board.name(seen.id, [mine[0] * 1.35, 0.0, name(mine[2])], "");
    board.name(other, [theirs[0] * 1.35, 0.0, name(theirs[2])], "");
    for (home, side) in [(seen.household(), -1.0), (home_of(seen, other), 1.0)] {
        let places = [
            [side * 0.15, 0.0, -0.055],
            [side * 0.2, 0.0, -0.015],
            [side * 0.21, 0.0, -0.08],
        ];
        board.group(&home, &places, watch, &[Gesture::Listen, Gesture::Idle]);
    }
    board.finish(0.5)
}

/// A neighbour whose home has no bread, at the door with those who live with them.
pub fn plea(seen: &Seen, asker: usize, option: Option<usize>) -> Set {
    let mut board = Board::outdoors(seen, Ground::Yard);
    board.house([0.14, 0.0, -0.17], -0.3);
    let (mine, theirs) = ([0.065, 0.0, 0.005], [-0.055, 0.0, 0.02]);
    let between = [0.004, 0.0, -0.012];
    let behind = [[-0.125, 0.0, 0.0], [-0.15, 0.0, 0.045], [-0.19, 0.0, 0.005]];
    let at_door = [[0.15, 0.0, -0.03], [0.2, 0.0, 0.0], [0.17, 0.0, 0.04]];
    let family = home_of(seen, asker);
    if option == Some(2) {
        let door = [0.105, 0.0, -0.05];
        board.goes(seen.id, Gesture::Walk, mine, door, (Gesture::Stand, 2.6));
        board.name(seen.id, [0.09, 0.0, -0.005], "");
        let away = [-0.13, 0.0, 0.045];
        board.goes(asker, Gesture::Walk, theirs, away, (Gesture::Stand, -0.9));
        board.name(asker, away, "");
        let behind = [[-0.19, 0.0, 0.0], [-0.21, 0.0, 0.05], [-0.145, 0.0, -0.02]];
        board.group(&family, &behind, [-0.4, 0.0, 0.2], &[Gesture::Stand]);
        board.group(&seen.household(), &at_door, away, &[Gesture::Listen]);
        return board.finish(0.5);
    }
    let (me, them) = match option {
        None => (Gesture::Listen, Gesture::Talk),
        Some(0) => {
            board.thing(Thing::Chest(1), between, 0.0);
            (Gesture::Buy, Gesture::Listen)
        }
        Some(_) => {
            // What is lent is written down.
            board.thing(Thing::Desk, between, 0.0);
            board.put(Prop::kit("tool_ledger", [0.004, TABLE, -0.012], 0.2));
            (Gesture::Talk, Gesture::Listen)
        }
    };
    board.who(seen.id, me, mine, -1.1);
    board.name(seen.id, mine, "");
    board.who(asker, them, theirs, 1.1);
    board.name(asker, theirs, "");
    board.group(&family, &behind, mine, &[Gesture::Idle, Gesture::Listen]);
    board.group(&seen.household(), &at_door, theirs, &[Gesture::Listen]);
    board.finish(0.5)
}

/// The whole home before its house, with a cart to load and the road to another town.
pub fn leaving(seen: &Seen, destination: usize, option: Option<usize>) -> Set {
    let mut board = Board::outdoors(seen, Ground::Yard);
    board.house([-0.15, 0.0, -0.17], 0.3);
    let post = [0.215, 0.0, -0.06];
    board.put(Prop::kit("prop_signpost", post, -0.2));
    board.sign([0.2, 0.0, -0.03], format!("a {}", TOWN_NAMES[destination]));
    let cart = form(seen, "prop_cart");
    let family = seen.household();
    let family: Vec<usize> = family.into_iter().filter(|&id| seen.age(id) >= 3).collect();
    let row = |n: usize| {
        let (back, side) = ((n / 2) as f32, if n.is_multiple_of(2) { 1.0 } else { -1.0 });
        [0.005 - 0.06 * back, 0.0, 0.04 - 0.028 * side + 0.012 * back]
    };
    match option {
        None => {
            board.put(Prop::kit(cart, [0.09, 0.0, -0.06], -0.5));
            let me = [0.01, 0.0, 0.03];
            board.who(seen.id, Gesture::Idle, me, 0.5);
            board.name(seen.id, me, "");
            let places = [
                [-0.075, 0.0, 0.0],
                [-0.12, 0.0, 0.035],
                [-0.165, 0.0, 0.005],
                [-0.055, 0.0, -0.045],
            ];
            board.group(&family, &places, me, &[Gesture::Listen, Gesture::Talk]);
        }
        Some(0) => {
            board.put(Prop::kit(cart, [0.13, 0.0, -0.045], 1.2));
            let bundle = [[0.09, 0.0, -0.06], [0.07, 0.0, -0.035]];
            for at in bundle {
                board.put(Prop::kit("tool_bundle", at, 0.3));
            }
            let mine = [0.09, 0.0, 0.03];
            let from = [-0.06, 0.0, 0.03];
            board.goes(seen.id, Gesture::Carry, from, mine, (Gesture::Carry, 1.2));
            board.name(seen.id, mine, "");
            for (n, &id) in family.iter().take(5).enumerate() {
                let to = row(n);
                let from = [to[0] - 0.09, 0.0, to[2]];
                board.goes(id, Gesture::Carry, from, to, (Gesture::Carry, 1.2));
            }
        }
        Some(_) => {
            // The cart is left where it was, and the table stays before the house.
            board.put(Prop::kit(cart, [0.13, 0.0, -0.13], -0.9));
            let table = [0.0, 0.0, -0.005];
            board.thing(Thing::Table(seen.food()), table, 0.0);
            let places = [
                [-0.09, 0.0, -0.01],
                [0.035, 0.0, -0.055],
                [0.09, 0.0, -0.01],
                [-0.035, 0.0, -0.055],
                [0.045, 0.0, 0.05],
            ];
            for (n, id) in std::iter::once(seen.id)
                .chain(family)
                .take(places.len())
                .enumerate()
            {
                let at = places[n];
                board.thing(Thing::Stool, at, n as f32);
                let sat = if n == 1 {
                    Gesture::SitTalk
                } else {
                    Gesture::Sit
                };
                board.who(id, sat, at, toward(at, table));
            }
            board.name(seen.id, places[0], "");
        }
    }
    board.finish(0.5)
}
