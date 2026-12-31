//! What is decided about a town's customs: a table to begin, and one to take on when its keeper is
//! gone. Who is at it are neighbours: the card names nobody else, and does not say who would come.
use super::board::{home_of, Board};
use crate::scenery::Point;
use crate::seats::furniture::Thing;
use crate::seats::ground::Ground;
use crate::seats::life::props::form;
use crate::seats::life::Seen;
use crate::seats::set::{toward, Gesture, Prop, Set};

const TABLE: Point = [0.0, 0.0, -0.02];
const SEATS: [Point; 4] = [
    [-0.09, 0.0, -0.025],
    [0.09, 0.0, -0.025],
    [-0.035, 0.0, -0.075],
    [0.035, 0.0, -0.075],
];

/// Bread on the table, and neighbours of the town sitting at it.
fn laid(board: &mut Board, seen: &Seen, but: usize) {
    board.thing(Thing::Table(2), TABLE, 0.0);
    let guests = seen.others(SEATS.len() + 1, |age| age >= 6);
    let guests = guests.into_iter().filter(|&id| id != but);
    for (at, id) in SEATS.into_iter().zip(guests) {
        board.thing(Thing::Stool, at, at[0]);
        board.who(id, Gesture::Sit, at, toward(at, TABLE));
    }
}

/// Somebody went hungry or died of it, and a table could be laid every year.
pub fn begin(seen: &Seen, other: usize, option: Option<usize>) -> Set {
    let mut board = Board::outdoors(seen, Ground::Yard);
    board.house([0.17, 0.0, -0.18], -0.3);
    let mine = [0.045, 0.0, 0.045];
    let door = [[0.15, 0.0, -0.03], [0.19, 0.0, 0.01], [0.15, 0.0, 0.05]];
    match option {
        None => {
            // Their own table, bare, and whoever went hungry, or those they left.
            board.thing(Thing::Table(0), TABLE, 0.0);
            board.who(seen.id, Gesture::Idle, mine, toward(mine, TABLE));
            let theirs = [-0.11, 0.0, 0.02];
            let mut left = home_of(seen, other);
            left.retain(|&id| id != other && id != seen.id && seen.alive(id));
            if other != seen.id && seen.alive(other) {
                board.who(other, Gesture::Stand, theirs, toward(theirs, mine));
                board.name(other, theirs, "");
            }
            let behind = [[-0.16, 0.0, -0.01], [-0.18, 0.0, 0.04]];
            if !seen.household().contains(&other) && other != seen.id {
                board.group(&left, &behind, mine, &[Gesture::Stand, Gesture::Idle]);
            }
            board.group(&seen.household(), &door, mine, &[Gesture::Listen]);
        }
        Some(0) => {
            laid(&mut board, seen, seen.id);
            let from = [0.13, 0.0, 0.03];
            board.goes(seen.id, Gesture::Carry, from, mine, (Gesture::Carry, -2.4));
            board.group(&seen.household(), &door, TABLE, &[Gesture::Listen]);
        }
        Some(_) => {
            board.thing(Thing::Table(0), TABLE, 0.0);
            let away = [0.1, 0.0, 0.0];
            board.goes(seen.id, Gesture::Walk, mine, away, (Gesture::Stand, 2.4));
            board.group(&seen.household(), &door, away, &[Gesture::Listen]);
            board.name(seen.id, away, "");
            return board.finish(0.5);
        }
    }
    board.name(seen.id, mine, "");
    board.finish(0.5)
}

/// A neighbour's table, and whether to bring something to it.
pub fn join(seen: &Seen, keeper: usize, option: Option<usize>) -> Set {
    let mut board = Board::outdoors(seen, Ground::Plaza);
    let well = form(seen, "prop_well");
    board.put(Prop::kit(well, [-0.2, 0.0, -0.18], 0.2));
    let mine = [0.06, 0.0, 0.05];
    let theirs = [-0.055, 0.0, 0.045];
    board.who(keeper, Gesture::Talk, theirs, toward(theirs, mine));
    board.name(keeper, theirs, "");
    let at = match option {
        None => {
            board.thing(Thing::Table(1), TABLE, 0.0);
            board.who(seen.id, Gesture::Listen, mine, toward(mine, theirs));
            mine
        }
        Some(0) => {
            board.thing(Thing::Table(2), TABLE, 0.0);
            let from = [0.15, 0.0, 0.06];
            board.goes(seen.id, Gesture::Carry, from, mine, (Gesture::Carry, -1.6));
            mine
        }
        Some(_) => {
            board.thing(Thing::Table(1), TABLE, 0.0);
            let away = [0.13, 0.0, 0.065];
            board.goes(seen.id, Gesture::Walk, mine, away, (Gesture::Stand, 1.2));
            away
        }
    };
    board.name(seen.id, at, "");
    let around = [[-0.15, 0.0, 0.0], [0.15, 0.0, -0.03], [-0.19, 0.0, 0.05]];
    let mut others = seen.others(around.len() + 1, |age| age >= 6);
    others.retain(|&id| id != keeper);
    board.group(&others, &around, TABLE, &[Gesture::Stand, Gesture::Listen]);
    board.finish(0.5)
}

/// The eve of a table whose keeper is gone.
pub fn take(seen: &Seen, option: Option<usize>) -> Set {
    let mut board = Board::outdoors(seen, Ground::Plaza);
    let well = form(seen, "prop_well");
    board.put(Prop::kit(well, [-0.2, 0.0, -0.18], 0.2));
    let mine = [0.045, 0.0, 0.045];
    let around = [
        [-0.13, 0.0, 0.0],
        [0.14, 0.0, -0.02],
        [-0.17, 0.0, 0.045],
        [0.18, 0.0, 0.03],
    ];
    match option {
        Some(0) => {
            laid(&mut board, seen, seen.id);
            let from = [0.13, 0.0, 0.05];
            board.goes(seen.id, Gesture::Carry, from, mine, (Gesture::Carry, -2.4));
            board.name(seen.id, mine, "");
        }
        _ => {
            board.thing(Thing::Table(0), TABLE, 0.0);
            let others = seen.others(around.len(), |age| age >= 14);
            let at = if option.is_none() {
                board.who(seen.id, Gesture::Idle, mine, toward(mine, TABLE));
                mine
            } else {
                let away = [0.09, 0.0, 0.06];
                board.goes(seen.id, Gesture::Walk, mine, away, (Gesture::Stand, 1.0));
                away
            };
            board.name(seen.id, at, "");
            let says = [Gesture::Listen, Gesture::Talk];
            board.group(&others, &around, TABLE, &says);
        }
    }
    board.finish(0.5)
}
