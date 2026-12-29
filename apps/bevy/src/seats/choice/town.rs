//! What is decided before the whole town: an accusation, the levy and a rising.
use super::board::Board;
use crate::scenery::Point;
use crate::seats::furniture::{Thing, TABLE};
use crate::seats::ground::Ground;
use crate::seats::life::props::{building, form};
use crate::seats::life::Seen;
use crate::seats::room::Use;
use crate::seats::set::{Gesture, Prop, Set};

/// Whoever misses their coins, and the person they point at, with the town around.
pub fn accusation(seen: &Seen, accuser: usize, option: Option<usize>) -> Set {
    let mut board = Board::outdoors(seen, Ground::Plaza);
    let well = form(seen, "prop_well");
    board.put(Prop::kit(well, [0.0, 0.0, -0.21], 0.2));
    let (mine, theirs) = ([-0.055, 0.0, 0.02], [0.055, 0.0, 0.015]);
    let (me, yaw, them) = match option {
        None => (Gesture::Listen, 1.1, Gesture::Argue),
        // Not a word, and their eyes elsewhere.
        Some(0) => (Gesture::Stand, -0.55, Gesture::Argue),
        Some(1) => (Gesture::Argue, 1.2, Gesture::Argue),
        Some(_) => {
            board.thing(Thing::Chest(1), [0.0, 0.0, -0.012], 0.0);
            (Gesture::Buy, 1.1, Gesture::Listen)
        }
    };
    board.who(seen.id, me, mine, yaw);
    board.name(seen.id, [-0.065, 0.0, 0.02], "");
    board.who(accuser, them, theirs, -1.2);
    board.name(accuser, [0.065, 0.0, 0.015], "");
    // The town looks on from both sides, and nobody stands behind the two of them.
    let around = [
        [-0.135, 0.0, -0.015],
        [0.135, 0.0, -0.02],
        [0.0, 0.0, -0.105],
        [-0.185, 0.0, 0.02],
        [0.185, 0.0, 0.015],
        [-0.17, 0.0, -0.075],
        [0.17, 0.0, -0.08],
    ];
    let others = seen.others(9, |age| age >= 14);
    let gestures = [Gesture::Listen, Gesture::Talk, Gesture::Listen];
    board.group(&others, &around, [0.0, 0.0, 0.0], &gestures);
    board.finish(0.5)
}

/// The desk of the town where the levy is paid, or the home where it is hidden.
pub fn levy(seen: &Seen, town: usize, option: Option<usize>) -> Set {
    if option == Some(1) {
        let mut board = Board::room(seen, Use::Home);
        board.thing(Thing::Hearth, [0.165, 0.0, -0.118], 0.0);
        board.thing(Thing::Shelf(false), [0.06, 0.0, -0.138], 0.0);
        board.thing(
            Thing::Bed,
            [-0.075, 0.0, -0.075],
            std::f32::consts::FRAC_PI_2,
        );
        board.thing(Thing::Chest(1), [0.1, 0.0, 0.0], -0.4);
        board.thing(Thing::Rug, [0.0, 0.0, 0.04], 0.0);
        let (from, to) = ([0.07, 0.0, 0.03], [-0.1, 0.0, -0.02]);
        board.goes(seen.id, Gesture::Carry, from, to, (Gesture::Buy, 2.7));
        board.name(seen.id, [-0.08, 0.0, 0.01], "");
        let places = [[0.16, 0.0, 0.0], [0.17, 0.0, 0.05], [0.05, 0.0, 0.08]];
        board.group(&seen.household(), &places, to, &[Gesture::Idle]);
        return board.finish(0.5);
    }
    let mut board = Board::room(seen, Use::Hall);
    let desk = [0.03, 0.0, -0.07];
    board.thing(Thing::Desk, desk, 0.0);
    board.put(Prop::kit("tool_ledger", [0.045, TABLE, -0.07], 0.2));
    board.thing(Thing::Chest(2), [0.125, 0.0, -0.065], -0.3);
    let ruler = seen.campaign.seat(town).map(|seat| seat.ruler);
    if let Some(ruler) = ruler.filter(|&id| id != seen.id && seen.alive(id)) {
        let mut actor = seen.plain(ruler, Gesture::Idle, [0.03, 0.0, -0.112], 0.0);
        actor.who.rules = true;
        board.own(actor);
        board.name(ruler, [0.03, 0.0, -0.04], "gobierna");
    }
    let pays = option.is_some();
    let me: Point = if pays {
        [0.095, 0.0, 0.0]
    } else {
        [-0.055, 0.0, 0.035]
    };
    if pays {
        board.goes(
            seen.id,
            Gesture::Carry,
            [-0.055, 0.0, 0.035],
            me,
            (Gesture::Buy, 2.6),
        );
    } else {
        board.who(seen.id, Gesture::Idle, me, 0.7);
    }
    board.name(seen.id, [me[0], 0.0, me[2] + 0.005], "");
    // The street pays too, one after another.
    let others = seen.others(4, |age| age >= 18);
    let queue = [
        [-0.13, 0.0, 0.01],
        [-0.175, 0.0, 0.045],
        [-0.2, 0.0, -0.02],
        [-0.15, 0.0, -0.05],
    ];
    board.group(&others, &queue, desk, &[Gesture::Listen, Gesture::Idle]);
    board.finish(0.5)
}

/// Whoever leads the rising at one side of the square, the ruler at the other, and the person
/// where the option would put them. Nobody else is given a side: that is for each to say.
pub fn rising(
    seen: &Seen,
    leader: Option<usize>,
    ruler: Option<usize>,
    option: Option<usize>,
) -> Set {
    if option == Some(2) {
        // At their own door, with the banners far off.
        let mut board = Board::outdoors(seen, Ground::Yard);
        board.house([0.0, 0.0, -0.17], 0.0);
        for (x, yaw) in [(-0.36, 0.5), (0.36, -0.5)] {
            board.put(Prop::kit("disaster_barricade", [x, 0.0, -0.4], yaw));
            board.put(Prop::kit("tool_banner", [x * 0.9, 0.0, -0.36], yaw));
        }
        let me = [0.0, 0.0, 0.0];
        board.who(seen.id, Gesture::Stand, me, 0.3);
        board.name(seen.id, me, "");
        let places = [
            [0.07, 0.0, -0.025],
            [-0.07, 0.0, -0.02],
            [0.125, 0.0, 0.01],
            [-0.125, 0.0, 0.015],
        ];
        let front = [0.0, 0.0, 0.4];
        board.group(&seen.household(), &places, front, &[Gesture::Idle]);
        return board.finish(0.48);
    }
    let mut board = Board::outdoors(seen, Ground::Plaza);
    let hall = building(seen, "civic");
    board.put(Prop::kit(hall, [0.2, 0.0, -0.36], -0.25));
    for (x, z, yaw) in [(-0.2, -0.1, 0.4), (-0.1, -0.16, 0.15)] {
        board.put(Prop::kit("disaster_barricade", [x, 0.0, z], yaw));
    }
    for (x, z) in [(-0.225, -0.03), (-0.045, -0.125)] {
        board.put(Prop::kit("tool_banner", [x, 0.0, z], 0.3));
    }
    let (rebel, seated) = ([-0.145, 0.0, -0.025], [0.15, 0.0, -0.035]);
    if let Some(leader) = leader.filter(|&id| id != seen.id) {
        let mut actor = seen.plain(leader, Gesture::Preach, rebel, 0.5);
        actor.who.rules = ruler == Some(leader);
        board.own(actor);
        board.name(leader, [-0.16, 0.0, -0.025], "encabeza el alzamiento");
    }
    if let Some(ruler) = ruler.filter(|&id| id != seen.id) {
        let mut actor = seen.plain(ruler, Gesture::Idle, seated, -0.6);
        actor.who.rules = true;
        board.own(actor);
        board.name(ruler, [0.16, 0.0, -0.035], "gobierna");
    }
    let from = [0.0, 0.0, 0.06];
    match option {
        None => {
            board.who(seen.id, Gesture::Idle, from, 0.0);
            board.name(seen.id, from, "");
        }
        Some(0) => {
            let to = [-0.065, 0.0, 0.05];
            board.goes(seen.id, Gesture::Walk, from, to, (Gesture::Argue, 0.9));
            board.name(seen.id, to, "");
        }
        Some(_) => {
            let to = [0.09, 0.0, 0.02];
            board.goes(seen.id, Gesture::Walk, from, to, (Gesture::Argue, -0.9));
            board.name(seen.id, to, "");
        }
    }
    board.onlookers(4, [0.01, 0.0, -0.06], [0.07, 0.05]);
    board.finish(0.52)
}
