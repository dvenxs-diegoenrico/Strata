//! What happens to a child: a parent in bed, the blame for what a sibling did, a dare, somebody
//! who laughs at them, and a friend whose family leaves.
use super::board::{home_of, Board};
use crate::scenery::Point;
use crate::seats::furniture::{Thing, TABLE};
use crate::seats::ground::Ground;
use crate::seats::life::props::form;
use crate::seats::life::{care, furnished, in_bed, Seen, COT, COT_YAW};
use crate::seats::room::Use;
use crate::seats::set::{toward, Gesture, Prop, Set};
use strata_sim::demo_world::TOWN_NAMES;

/// Their home, with what it has.
fn at_home<'a, 'w>(seen: &'a Seen<'w>) -> Board<'a, 'w> {
    let mut board = Board::room(seen, Use::Home);
    board.props = furnished(seen);
    board
}

pub fn sick_parent(seen: &Seen, parent: usize, option: Option<usize>) -> Set {
    if option == Some(1) {
        // Out in the yard with their own things, and the house behind.
        let mut board = Board::outdoors(seen, Ground::Yard);
        board.house([-0.1, 0.0, -0.17], 0.25);
        board.thing(Thing::Toys, [0.1, 0.0, 0.05], 0.4);
        board.put(Prop::kit("animal_dog", [0.17, 0.0, 0.0], -1.2).sized(0.9));
        let (from, to) = ([-0.07, 0.0, -0.05], [0.055, 0.0, 0.03]);
        board.goes(seen.id, Gesture::Walk, from, to, (Gesture::Idle, 0.7));
        board.name(seen.id, to, "");
        return board.finish(0.46);
    }
    let mut board = at_home(seen);
    board.thing(Thing::Bed, COT, COT_YAW);
    if seen.alive(parent) {
        board.own(in_bed(seen, parent, COT, COT_YAW));
        for prop in care(seen, parent) {
            board.put(prop);
        }
        board.name(parent, [COT[0], 0.0, COT[2] + 0.03], "");
    }
    let places = if option.is_some() {
        // At the bedside, with a light and water for the night.
        let seat = [0.105, 0.0, 0.03];
        board.thing(Thing::Stool, seat, 0.0);
        board.who(seen.id, Gesture::SitTalk, seat, toward(seat, COT));
        board.name(seen.id, [0.125, 0.0, 0.05], "");
        board.thing(Thing::Stool, [0.0, 0.0, -0.075], 0.0);
        board.thing(Thing::Candle, [0.0, 0.0205, -0.075], 0.0);
        [[-0.1, 0.0, 0.07], [-0.15, 0.0, 0.05]]
    } else {
        // On the way out of the door, looking back.
        let at = [0.14, 0.0, 0.055];
        board.who(seen.id, Gesture::Listen, at, toward(at, COT));
        board.name(seen.id, at, "");
        [[-0.1, 0.0, 0.055], [-0.06, 0.0, -0.06]]
    };
    board.group(&seen.household(), &places, COT, &[Gesture::Listen]);
    board.finish(0.46)
}

pub fn blamed(seen: &Seen, sibling: usize, parent: usize, option: Option<usize>) -> Set {
    let mut board = at_home(seen);
    board.thing(Thing::Rug, [0.0, 0.0, 0.04], 0.0);
    let (grown, mut mine, mut theirs) = ([-0.075, 0.0, 0.02], [0.03, 0.0, 0.03], [0.13, 0.0, 0.0]);
    let (scolds, me, other) = match option {
        None => (Gesture::Argue, Gesture::Listen, Gesture::Stand),
        // They speak up, and the parent hears them.
        Some(0) => (Gesture::Listen, Gesture::Talk, Gesture::Stand),
        Some(1) => (Gesture::Argue, Gesture::Grieve, Gesture::Stand),
        Some(_) => {
            // Between the two of them, with the other behind.
            mine = [0.015, 0.0, 0.03];
            theirs = [0.085, 0.0, 0.015];
            (Gesture::Argue, Gesture::Stand, Gesture::Idle)
        }
    };
    board.who(parent, scolds, grown, toward(grown, mine));
    board.name(parent, [-0.1, 0.0, 0.03], "");
    board.who(seen.id, me, mine, toward(mine, grown));
    board.name(seen.id, [0.0, 0.0, 0.075], "");
    // Whoever did it looks elsewhere unless they are being covered for.
    let looks = if matches!(option, Some(2)) {
        grown
    } else {
        [0.4, 0.0, 0.2]
    };
    board.who(sibling, other, theirs, toward(theirs, looks));
    board.name(sibling, [theirs[0].max(0.11), 0.0, 0.03], "");
    board.group(
        &seen.household(),
        &[[-0.15, 0.0, 0.0]],
        mine,
        &[Gesture::Listen],
    );
    board.finish(0.46)
}

/// A rock in the yard, and the flat of its peak, as high as one can climb.
const ROCK: Point = [0.075, 0.0, -0.09];
const ROCK_SIZE: f32 = 0.85;
const TOP: Point = [
    ROCK[0] + 0.028 * ROCK_SIZE,
    0.15 * ROCK_SIZE,
    ROCK[2] - 0.011 * ROCK_SIZE,
];

pub fn dare(seen: &Seen, mate: usize, option: Option<usize>) -> Set {
    let mut board = Board::outdoors(seen, Ground::Yard);
    board.put(Prop::kit("nature_outcrop", ROCK, 0.0).sized(ROCK_SIZE));
    let theirs = [-0.075, 0.0, 0.02];
    let foot = [0.02, 0.0, 0.03];
    match option {
        None => {
            board.who(mate, Gesture::Talk, theirs, 0.8);
            board.who(seen.id, Gesture::Listen, foot, toward(foot, TOP));
            board.name(seen.id, foot, "");
        }
        Some(0) => {
            // Up there, before the jump.
            board.who(mate, Gesture::Cheer, theirs, toward(theirs, TOP));
            board.who(seen.id, Gesture::Idle, TOP, -0.2);
            board.name(seen.id, [0.09, 0.0, 0.0], "");
        }
        Some(_) => {
            board.who(mate, Gesture::Stand, theirs, toward(theirs, foot));
            board.who(seen.id, Gesture::Cheer, foot, toward(foot, theirs));
            board.name(seen.id, foot, "");
        }
    }
    board.name(mate, theirs, "");
    board.finish(0.46)
}

pub fn bully(seen: &Seen, rival: usize, option: Option<usize>) -> Set {
    if option == Some(1) {
        let mut board = at_home(seen);
        let mine = [0.04, 0.0, 0.04];
        board.who(seen.id, Gesture::Talk, mine, -1.0);
        board.name(seen.id, [0.05, 0.0, 0.05], "");
        // The grown-ups of the home, and nobody else, listen to them.
        let mut home = seen.household();
        home.sort_by_key(|&id| std::cmp::Reverse(seen.age(id)));
        let places = [
            [-0.055, 0.0, 0.03],
            [-0.08, 0.0, -0.035],
            [0.12, 0.0, -0.01],
        ];
        board.group(&home, &places, mine, &[Gesture::Listen]);
        return board.finish(0.46);
    }
    let mut board = Board::outdoors(seen, Ground::Plaza);
    let lamp = form(seen, "prop_lamp");
    board.put(Prop::kit(lamp, [0.19, 0.0, -0.09], 0.0));
    board.house([-0.05, 0.0, -0.24], 0.1);
    let theirs = [0.08, 0.0, 0.0];
    let mine = [-0.05, 0.0, 0.03];
    match option {
        None => {
            board.who(rival, Gesture::Cheer, theirs, toward(theirs, mine));
            board.who(seen.id, Gesture::Listen, mine, toward(mine, theirs));
            board.name(seen.id, mine, "");
        }
        Some(0) => {
            let near = [0.01, 0.0, 0.025];
            board.who(rival, Gesture::Argue, theirs, toward(theirs, near));
            board.goes(
                seen.id,
                Gesture::Walk,
                [-0.11, 0.0, 0.05],
                near,
                (Gesture::Argue, toward(near, theirs)),
            );
            board.name(seen.id, [-0.03, 0.0, 0.05], "");
        }
        Some(_) => {
            // The long way round.
            let away = [-0.17, 0.0, 0.05];
            board.who(rival, Gesture::Stand, theirs, toward(theirs, away));
            board.goes(seen.id, Gesture::Walk, mine, away, (Gesture::Idle, -0.9));
            board.name(seen.id, [-0.15, 0.0, 0.06], "");
        }
    }
    board.name(rival, [0.1, 0.0, 0.01], "");
    if option != Some(2) {
        board.onlookers(4, [0.02, 0.0, 0.01], [0.17, 0.11]);
    }
    board.finish(0.5)
}

pub fn goodbye(seen: &Seen, friend: usize, destination: usize, option: Option<usize>) -> Set {
    if option == Some(2) {
        // Alone at home, their back to the street.
        let mut board = at_home(seen);
        let seat = [0.02, 0.0, 0.03];
        board.thing(Thing::Stool, seat, 0.0);
        board.who(seen.id, Gesture::SitHungry, seat, 0.4);
        board.name(seen.id, seat, "");
        return board.finish(0.46);
    }
    let mut board = Board::outdoors(seen, Ground::Yard);
    board.house([-0.15, 0.0, -0.18], 0.3);
    board.put(Prop::kit("prop_signpost", [0.215, 0.0, -0.09], -0.2));
    let town = format!("a {}", TOWN_NAMES[destination]);
    board.sign([0.2, 0.0, -0.06], town);
    let cart = form(seen, "prop_cart");
    board.put(Prop::kit(cart, [0.13, 0.0, -0.07], 1.2));
    let theirs = [0.06, 0.0, 0.03];
    let (mine, me, them) = match option {
        None => ([-0.13, 0.0, 0.04], Gesture::Idle, Gesture::Stand),
        Some(0) => ([-0.005, 0.0, 0.035], Gesture::Talk, Gesture::Talk),
        Some(_) => {
            // A word that they will write, with the paper between them.
            let desk = [0.015, 0.0, 0.0];
            board.thing(Thing::Desk, desk, 0.0);
            board.put(Prop::kit("tool_ledger", [desk[0], TABLE, desk[2]], 0.2));
            ([-0.05, 0.0, 0.035], Gesture::Talk, Gesture::Listen)
        }
    };
    if option == Some(0) {
        let from = [-0.14, 0.0, 0.0];
        let then = (me, toward(mine, theirs));
        board.goes(seen.id, Gesture::Walk, from, mine, then);
    } else {
        board.who(seen.id, me, mine, toward(mine, theirs));
    }
    board.name(seen.id, [mine[0] - 0.02, 0.0, mine[2]], "");
    let theirs = if option.is_some() {
        theirs
    } else {
        [0.05, 0.0, 0.03]
    };
    board.who(friend, them, theirs, toward(theirs, mine));
    board.name(friend, [theirs[0] + 0.02, 0.0, theirs[2]], "");
    let places = [[0.125, 0.0, 0.02], [0.18, 0.0, 0.0], [0.2, 0.0, 0.05]];
    board.group(
        &home_of(seen, friend),
        &places,
        [0.4, 0.0, 0.0],
        &[Gesture::Stand, Gesture::Carry],
    );
    board.finish(0.5)
}
