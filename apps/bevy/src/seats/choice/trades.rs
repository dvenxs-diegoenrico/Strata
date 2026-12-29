//! Decisions about trades: a free seat, to give or to take, and the trade one begins with.
use super::board::{master, trade_of, Board};
use crate::kit::figures::Trade;
use crate::scenery::Point;
use crate::seats::furniture::{Thing, TABLE};
use crate::seats::ground::Ground;
use crate::seats::life::props::form;
use crate::seats::life::Seen;
use crate::seats::room::Use;
use crate::seats::set::{Gesture, Prop, Set};
use strata_sim::campaign::track_name;

/// What a trade is worked with, at a place of its own out of doors.
pub fn stand(board: &mut Board, trade: Trade, at: Point) {
    let on = |x: f32, y: f32, z: f32| [at[0] + x, y, at[2] + z];
    let seen = board.seen;
    match trade {
        Trade::None => {
            let plough = form(seen, "prop_plough");
            board.put(Prop::kit(plough, on(0.0, 0.0, 0.0), -0.5));
            board.put(Prop::kit("prop_sacks", on(0.05, 0.0, -0.03), 0.4).sized(0.8));
        }
        Trade::Commerce => {
            board.put(Prop::kit(form(seen, "prop_stall"), at, 0.0).sized(0.85));
        }
        Trade::Craft => {
            board.thing(Thing::Workbench, at, 0.0);
        }
        Trade::Faith => {
            board.thing(Thing::Altar, at, 0.0);
            for x in [-0.035, 0.035] {
                board.thing(Thing::Candle, on(x, 0.045, 0.0), 0.0);
            }
        }
        Trade::Medicine => {
            board.thing(Thing::Shelf(true), on(0.0, 0.0, -0.02), 0.0);
            board.put(Prop::kit("tool_mortar", on(0.035, 0.0, 0.02), 0.0));
        }
    }
}

/// The room of a trade: its things along the wall, and a desk whose seat nobody has.
fn room<'a, 'w>(seen: &'a Seen<'w>, track: usize) -> Board<'a, 'w> {
    let mut board = Board::room(seen, Use::Shop);
    stand(&mut board, trade_of(track), [-0.13, 0.0, -0.115]);
    board.thing(Thing::Shelf(false), [0.15, 0.0, -0.148], 0.0);
    board.thing(Thing::Rug, [0.0, 0.0, -0.02], 0.0);
    board.thing(Thing::Desk, DESK, 0.0);
    board.put(Prop::kit("tool_ledger", [0.015, TABLE, -0.035], 0.2));
    board.thing(Thing::Stool, CHAIR, 0.0);
    board
}

const DESK: Point = [0.0, 0.0, -0.035];
/// Behind the desk, looking out over it.
const CHAIR: Point = [0.0, 0.0, -0.075];

fn skill(seen: &Seen, id: usize) -> String {
    let job = seen.campaign.job(id);
    job.map_or_else(String::new, |job| format!("habilidad {}", job.skill))
}

/// A seat to give, with whoever could have it at each side.
pub fn seat(
    seen: &Seen,
    track: usize,
    best: usize,
    other: Option<usize>,
    option: Option<usize>,
) -> Set {
    let mut board = room(seen, track);
    let me = [-0.13, 0.0, 0.01];
    let given = match option {
        Some(0) => Some(best),
        Some(1) => other,
        _ => None,
    };
    let gesture = if option.is_none() {
        Gesture::Idle
    } else {
        Gesture::Talk
    };
    board.who(seen.id, gesture, me, 0.9);
    board.name(seen.id, me, "");
    let spots = [[0.045, 0.0, 0.05], [0.15, 0.0, 0.015]];
    for (id, at) in std::iter::once(best).chain(other).zip(spots) {
        if given == Some(id) {
            board.goes(id, Gesture::Walk, at, CHAIR, (Gesture::Sit, 0.0));
            // Under the desk: the chair is behind it.
            board.name(id, [0.0, 0.0, -0.02], &skill(seen, id));
        } else {
            board.who(id, Gesture::Listen, at, -1.0);
            board.name(id, at, &skill(seen, id));
        }
    }
    board.finish(0.5)
}

/// A seat they are given, by whoever leads the trade or by their workmates.
pub fn offer(
    seen: &Seen,
    track: usize,
    judge: Option<usize>,
    next: Option<usize>,
    option: Option<usize>,
) -> Set {
    let mut board = room(seen, track);
    let (mine, away) = ([-0.05, 0.0, 0.04], [-0.17, 0.0, 0.035]);
    match option {
        None => {
            board.who(seen.id, Gesture::Listen, mine, 1.0);
            board.name(seen.id, mine, "");
        }
        Some(0) => {
            board.goes(seen.id, Gesture::Walk, mine, CHAIR, (Gesture::Sit, 0.0));
            board.name(seen.id, [0.0, 0.0, -0.02], "");
        }
        Some(_) => {
            board.goes(seen.id, Gesture::Walk, mine, away, (Gesture::Idle, 0.6));
            board.name(seen.id, [-0.15, 0.0, 0.035], "");
            if let Some(next) = next {
                let from = [0.15, 0.0, -0.02];
                board.goes(next, Gesture::Walk, from, CHAIR, (Gesture::Sit, 0.0));
                board.name(next, [0.0, 0.0, -0.02], "");
            }
        }
    }
    let theirs = [0.075, 0.0, 0.035];
    if let Some(judge) = judge {
        board.who(judge, Gesture::Talk, theirs, -1.0);
        board.name(judge, [0.09, 0.0, 0.035], "");
    }
    let mates: Vec<usize> = seen
        .others(usize::MAX, |age| age >= 14)
        .into_iter()
        .filter(|&id| {
            let job = seen.campaign.job(id);
            job.is_some_and(|job| usize::from(job.track) == track) && Some(id) != next
        })
        .take(3)
        .collect();
    let places = if judge.is_some() {
        [[0.17, 0.0, 0.0], [0.2, 0.0, 0.045], [0.13, 0.0, -0.06]]
    } else {
        [theirs, [0.14, 0.0, 0.015], [0.19, 0.0, 0.045]]
    };
    let said = if judge.is_some() {
        Gesture::Listen
    } else {
        Gesture::Talk
    };
    board.group(&mates, &places, mine, &[said, Gesture::Listen]);
    board.finish(0.5)
}

/// The trades someone can begin with, each at its place with whoever knows most about it.
pub fn first(seen: &Seen, tracks: [Option<usize>; 3], option: Option<usize>) -> Set {
    let mut board = Board::outdoors(seen, Ground::Plaza);
    let from = [0.0, 0.0, 0.075];
    let mut masters = Vec::new();
    let (mut mine, mut taken) = (from, "");
    for (n, (track, x)) in tracks.into_iter().zip([-0.17, 0.0, 0.17]).enumerate() {
        let Some(track) = track else {
            continue;
        };
        stand(&mut board, trade_of(track), [x, 0.0, -0.075]);
        let chosen = option == Some(n);
        if let Some(id) = master(seen, track, &masters) {
            masters.push(id);
            let at = [x + 0.055, 0.0, -0.035];
            let (gesture, yaw) = if chosen {
                (Gesture::Talk, -1.0)
            } else {
                (Gesture::Listen, -0.2)
            };
            let actor = seen.actor(id, gesture, at, yaw);
            board.own(actor);
        }
        if chosen {
            mine = [x - 0.045, 0.0, -0.02];
            taken = track_name(track);
        } else {
            board.sign([x, 0.0, -0.012], track_name(track).to_owned());
        }
    }
    if option.is_some() {
        board.goes(seen.id, Gesture::Walk, from, mine, (Gesture::Listen, 0.9));
    } else {
        board.who(seen.id, Gesture::Idle, from, 0.0);
    }
    board.name(seen.id, mine, taken);
    board.finish(0.52)
}
