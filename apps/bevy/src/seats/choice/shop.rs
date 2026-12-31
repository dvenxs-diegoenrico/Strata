//! What whoever runs a workshop decides, inside it: how to run it, somebody who is away, a month that
//! did not pay the wages and a free place. The mill, the oven or the brewery is the town's own
//! (`pantry`), and who is there is who the card is about.
use super::board::Board;
use crate::scenery::Point;
use crate::seats::furniture::{Thing, TABLE};
use crate::seats::life::props::building;
use crate::seats::life::{in_bed, Seen, COT, COT_YAW};
use crate::seats::pantry;
use crate::seats::room::Use;
use crate::seats::set::{toward, Gesture, Prop, Set};
use strata_sim::campaign::{Absence, WorkshopKind};

const DESK: Point = [0.095, 0.0, -0.005];
const MINE: Point = [0.145, 0.0, 0.03];
const THEIRS: Point = [0.045, 0.0, 0.05];
/// Whoever goes on working stands aside, by the fire or the stones: the middle is for whoever the card
/// is about, and in front of the trough stands whoever is taken on.
const HAND: Point = [-0.13, 0.0, -0.035];
const STONES: Point = [-0.05, 0.0, -0.05];

/// The building itself, for whoever talks before it.
pub fn stand(board: &mut Board, kind: WorkshopKind, at: Point) {
    let model = building(board.seen, pantry::model(kind));
    board.put(Prop::kit(model, at, 0.12));
}

/// Its room with the accounts on a desk, and those who work there at it but for the ones named.
fn room<'a, 'w>(seen: &'a Seen<'w>, kind: WorkshopKind, but: &[usize]) -> Board<'a, 'w> {
    let mut board = Board::room(seen, Use::Shop);
    let (_, gesture, _) = pantry::fit_out(&mut board, kind, true);
    board.thing(Thing::Desk, DESK, 0.0);
    board.put(Prop::kit("tool_ledger", [DESK[0], TABLE, DESK[2]], 0.2));
    let mut hands = pantry::workers(seen, kind, None).into_iter();
    if let Some(id) = hands.find(|id| *id != seen.id && !but.contains(id)) {
        let fire = match kind {
            WorkshopKind::Mill => STONES,
            WorkshopKind::Bakery | WorkshopKind::Brewery => pantry::OVEN,
        };
        board.who(id, gesture, HAND, toward(HAND, fire));
        board.name(id, [HAND[0], 0.0, 0.0], "");
    }
    board
}

fn me(board: &mut Board, gesture: Gesture, look: Point) {
    let id = board.seen.id;
    board.who(id, gesture, MINE, toward(MINE, look));
    board.name(id, MINE, "");
}

/// How it is run: over the accounts, with the wages on the desk, or with the chest shut.
pub fn manner(seen: &Seen, kind: WorkshopKind, option: Option<usize>) -> Set {
    let mut board = room(seen, kind, &[]);
    match option {
        None => me(&mut board, Gesture::Read, DESK),
        Some(0) => {
            board.thing(Thing::Chest(1), THEIRS, 0.0);
            me(&mut board, Gesture::Talk, [-0.05, 0.0, 0.0]);
        }
        Some(1) => me(&mut board, Gesture::Idle, [-0.05, 0.0, 0.0]),
        Some(_) => {
            board.thing(Thing::Chest(2), THEIRS, 0.0);
            me(&mut board, Gesture::Argue, [-0.05, 0.0, 0.0]);
        }
    }
    board.finish(0.44)
}

/// Whoever is away is seen where they are: at home, with whoever runs the workshop at their side, or
/// not at all, with somebody else at their work.
pub fn absence(seen: &Seen, kind: WorkshopKind, other: usize, option: Option<usize>) -> Set {
    if let Some(kept @ (0 | 1)) = option {
        let mut board = Board::room(seen, Use::Home);
        let sick = seen.campaign.absence(other) == Some(Absence::Ill);
        let seat = [-0.03, 0.0, 0.02];
        let at = if sick {
            board.thing(Thing::Bed, COT, COT_YAW);
            if seen.alive(other) {
                board.own(in_bed(seen, other, COT, COT_YAW));
            }
            [COT[0], 0.0, COT[2] + 0.03]
        } else {
            board.thing(Thing::Stool, seat, 0.0);
            board.who(other, Gesture::SitGrieve, seat, 0.4);
            seat
        };
        board.name(other, at, "");
        let mine = [0.105, 0.0, 0.03];
        let gesture = if kept == 0 {
            board.thing(Thing::Chest(1), [0.055, 0.0, 0.065], 0.0);
            Gesture::Reach
        } else {
            Gesture::Talk
        };
        board.who(seen.id, gesture, mine, toward(mine, at));
        board.name(seen.id, mine, "");
        return board.finish(0.44);
    }
    let mut board = room(seen, kind, &[other]);
    if option.is_none() {
        me(&mut board, Gesture::Read, DESK);
    } else {
        // Whoever would come is not known yet: somebody of the town asks for the place.
        me(&mut board, Gesture::Talk, THEIRS);
        let mut asks = seen.others(6, |age| (16..60).contains(&age));
        asks.retain(|&id| id != other && !pantry::workers(seen, kind, None).contains(&id));
        asks.truncate(1);
        board.group(&asks, &[THEIRS], MINE, &[Gesture::Listen]);
    }
    board.finish(0.44)
}

/// A month that did not pay the wages: an empty chest, and who would go.
pub fn lean(seen: &Seen, kind: WorkshopKind, other: Option<usize>, option: Option<usize>) -> Set {
    let leaves = other.filter(|_| option == Some(2));
    let mut board = room(seen, kind, leaves.as_slice());
    let chest = u8::from(option == Some(0)) * 2;
    board.thing(Thing::Chest(chest), [0.06, 0.0, -0.045], 0.0);
    match option {
        Some(0) => me(&mut board, Gesture::Buy, DESK),
        Some(1) => me(&mut board, Gesture::Idle, DESK),
        Some(_) => {
            me(&mut board, Gesture::Talk, THEIRS);
            if let Some(id) = leaves {
                let away = [-0.03, 0.0, 0.095];
                board.goes(id, Gesture::Walk, THEIRS, away, (Gesture::Grieve, 0.0));
                board.name(id, away, "");
            }
        }
        None => me(&mut board, Gesture::Read, DESK),
    }
    board.finish(0.44)
}

/// Those who could have a free place, side by side; whoever gets it goes to the work.
pub fn hire(seen: &Seen, kind: WorkshopKind, picks: [usize; 3], option: Option<usize>) -> Set {
    let mut board = room(seen, kind, &picks);
    let spots = [[-0.03, 0.0, 0.07], [0.03, 0.0, 0.085], [0.085, 0.0, 0.07]];
    let centre = [0.03, 0.0, 0.07];
    me(&mut board, Gesture::Talk, centre);
    // Once one of them goes to the work, the others leave the place beside it free.
    let mut places = spots.into_iter().skip(usize::from(option.is_some()));
    for (n, id) in picks.into_iter().enumerate() {
        if option == Some(n) {
            let at = spots[n];
            let work = [-0.05, 0.0, 0.0];
            board.goes(id, Gesture::Walk, at, work, (Gesture::Work, 0.3));
            board.name(id, [work[0], 0.0, 0.02], "");
        } else if let Some(at) = places.next() {
            board.who(id, Gesture::Listen, at, toward(at, MINE));
            board.name(id, at, "");
        }
    }
    board.finish(0.44)
}
