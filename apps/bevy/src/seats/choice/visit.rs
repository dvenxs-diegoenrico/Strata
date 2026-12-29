//! Someone they know at the door: a friend who looks for comfort, and a rival who comes to argue.
use super::board::Board;
use crate::seats::furniture::Thing;
use crate::seats::ground::Ground;
use crate::seats::life::{furnished, Seen};
use crate::seats::room::Use;
use crate::seats::set::{toward, Gesture, Set};

/// The front of their house, where whoever comes stands.
fn at_the_door<'a, 'w>(seen: &'a Seen<'w>) -> Board<'a, 'w> {
    let mut board = Board::outdoors(seen, Ground::Yard);
    board.house([0.14, 0.0, -0.17], -0.3);
    board
}

/// Where the two stand, and those of the home behind.
const MINE: [f32; 3] = [0.06, 0.0, 0.005];
const THEIRS: [f32; 3] = [-0.05, 0.0, 0.02];
const HOME: [[f32; 3]; 2] = [[0.15, 0.0, -0.03], [0.18, 0.0, 0.03]];

pub fn comfort(seen: &Seen, visitor: usize, option: Option<usize>) -> Set {
    if option == Some(0) {
        // Inside, side by side, with a light: it takes the afternoon.
        let mut board = Board::room(seen, Use::Home);
        board.props = furnished(seen);
        let (mine, theirs) = ([0.055, 0.0, 0.045], [-0.03, 0.0, 0.045]);
        for at in [mine, theirs, [0.0125, 0.0, -0.02]] {
            board.thing(Thing::Stool, at, 0.0);
        }
        board.thing(Thing::Candle, [0.0125, 0.0205, -0.02], 0.0);
        board.who(seen.id, Gesture::Sit, mine, toward(mine, theirs));
        board.who(visitor, Gesture::SitTalk, theirs, toward(theirs, mine));
        board.name(seen.id, [0.075, 0.0, 0.055], "");
        board.name(visitor, [-0.05, 0.0, 0.055], "");
        return board.finish(0.46);
    }
    let mut board = at_the_door(seen);
    if option == Some(2) {
        let (door, away) = ([0.105, 0.0, -0.05], [-0.13, 0.0, 0.045]);
        board.goes(seen.id, Gesture::Walk, MINE, door, (Gesture::Stand, 2.6));
        board.name(seen.id, [0.09, 0.0, -0.005], "");
        board.goes(visitor, Gesture::Walk, THEIRS, away, (Gesture::Stand, -0.9));
        board.name(visitor, away, "");
        return board.finish(0.5);
    }
    let me = if option.is_some() {
        board.thing(Thing::Chest(1), [0.004, 0.0, -0.012], 0.0);
        Gesture::Buy
    } else {
        Gesture::Listen
    };
    let them = if option.is_some() {
        Gesture::Listen
    } else {
        Gesture::Grieve
    };
    board.who(seen.id, me, MINE, toward(MINE, THEIRS));
    board.name(seen.id, MINE, "");
    board.who(visitor, them, THEIRS, toward(THEIRS, MINE));
    board.name(visitor, THEIRS, "");
    board.group(&seen.household(), &HOME, THEIRS, &[Gesture::Listen]);
    board.finish(0.5)
}

pub fn quarrel(seen: &Seen, visitor: usize, option: Option<usize>) -> Set {
    let mut board = at_the_door(seen);
    if option == Some(2) {
        // Off down the street, and the other left talking.
        let away = [0.17, 0.0, 0.05];
        board.goes(seen.id, Gesture::Walk, MINE, away, (Gesture::Idle, 0.9));
        board.name(seen.id, away, "");
        board.who(visitor, Gesture::Argue, THEIRS, toward(THEIRS, away));
        board.name(visitor, THEIRS, "");
        return board.finish(0.5);
    }
    let me = match option {
        None => Gesture::Idle,
        Some(0) => Gesture::Argue,
        Some(_) => Gesture::Listen,
    };
    let them = if option == Some(1) {
        Gesture::Talk
    } else {
        Gesture::Argue
    };
    board.who(seen.id, me, MINE, toward(MINE, THEIRS));
    board.name(seen.id, MINE, "");
    board.who(visitor, them, THEIRS, toward(THEIRS, MINE));
    board.name(visitor, THEIRS, "");
    board.group(&seen.household(), &HOME, THEIRS, &[Gesture::Listen]);
    if option == Some(0) {
        // Raised voices bring the street out.
        board.onlookers(3, [0.0, 0.0, 0.01], [0.17, 0.11]);
    }
    board.finish(0.5)
}
