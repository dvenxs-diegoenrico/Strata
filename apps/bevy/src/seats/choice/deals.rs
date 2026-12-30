//! What is decided about fields and houses: the rent of a home, somebody who wants to buy and
//! something on sale. Whose thing it is and which one come from the card; how it would end does not.
use super::board::{home_of, Board};
use crate::kit::figures::Trade;
use crate::scenery::Point;
use crate::seats::furniture::{Thing, TABLE};
use crate::seats::ground::Ground;
use crate::seats::life::props::form;
use crate::seats::life::{furnished, Seen};
use crate::seats::room::Use;
use crate::seats::set::{toward, Gesture, Prop, Set};
use strata_sim::campaign::HoldingKind;

const MINE: Point = [0.06, 0.0, 0.005];
const THEIRS: Point = [-0.055, 0.0, 0.02];
const BETWEEN: Point = [0.002, 0.0, -0.012];
/// Those who live with whoever is at their door.
const DOOR: [Point; 3] = [[-0.16, 0.0, -0.03], [-0.2, 0.0, 0.01], [-0.15, 0.0, 0.05]];
const SIDE: [Point; 2] = [[0.15, 0.0, -0.03], [0.18, 0.0, 0.03]];

fn ledger(board: &mut Board) {
    board.thing(Thing::Desk, BETWEEN, 0.0);
    board.put(Prop::kit(
        "tool_ledger",
        [BETWEEN[0], TABLE, BETWEEN[2]],
        0.2,
    ));
}

/// The two of them face to face, each doing something.
fn pair(board: &mut Board, me: Gesture, other: Option<usize>, them: Gesture) {
    let id = board.seen.id;
    board.who(id, me, MINE, toward(MINE, THEIRS));
    board.name(id, MINE, "");
    if let Some(other) = other {
        board.who(other, them, THEIRS, toward(THEIRS, MINE));
        board.name(other, THEIRS, "");
    }
}

/// The tenants before the house they rent, and its owner, who has come about it.
pub fn late(seen: &Seen, tenant: usize, option: Option<usize>) -> Set {
    let mut board = Board::outdoors(seen, Ground::Yard);
    board.house([-0.14, 0.0, -0.17], 0.3);
    let family = home_of(seen, tenant);
    match option {
        None => {
            ledger(&mut board);
            pair(&mut board, Gesture::Talk, Some(tenant), Gesture::Listen);
        }
        Some(0) => {
            // Off home with nothing in hand.
            let away = [0.17, 0.0, 0.04];
            board.goes(seen.id, Gesture::Walk, MINE, away, (Gesture::Idle, 0.9));
            board.name(seen.id, away, "");
            board.who(tenant, Gesture::Idle, THEIRS, toward(THEIRS, away));
            board.name(tenant, THEIRS, "");
        }
        Some(1) => pair(&mut board, Gesture::Talk, Some(tenant), Gesture::Cheer),
        Some(_) => {
            for at in [[-0.1, 0.0, -0.05], [-0.075, 0.0, -0.035]] {
                board.put(Prop::kit("tool_bundle", at, 0.3));
            }
            pair(&mut board, Gesture::Argue, Some(tenant), Gesture::Grieve);
            board.onlookers(3, [0.0, 0.0, 0.01], [0.17, 0.11]);
        }
    }
    let theirs = match option {
        Some(2) => Gesture::Grieve,
        _ => Gesture::Listen,
    };
    board.group(&family, &DOOR, MINE, &[theirs]);
    board.finish(0.5)
}

/// The home that owes its rent: its own table, or the owner's door.
pub fn owing(seen: &Seen, owner: usize, option: Option<usize>) -> Set {
    if matches!(option, None | Some(2)) {
        let mut board = Board::room(seen, Use::Home);
        board.props = furnished(seen);
        let (mine, desk) = ([0.055, 0.0, 0.045], [0.012, 0.0, 0.045]);
        board.thing(Thing::Stool, mine, 0.0);
        board.thing(Thing::Chest(u8::from(option.is_none())), desk, 0.0);
        let me = if option.is_none() {
            Gesture::SitRead
        } else {
            Gesture::Sit
        };
        board.who(seen.id, me, mine, toward(mine, desk));
        board.name(seen.id, [0.075, 0.0, 0.055], "");
        return board.finish(0.46);
    }
    let mut board = Board::outdoors(seen, Ground::Yard);
    board.house([-0.14, 0.0, -0.17], 0.3);
    if option == Some(0) {
        board.thing(Thing::Chest(1), BETWEEN, 0.0);
        pair(&mut board, Gesture::Buy, Some(owner), Gesture::Listen);
    } else {
        pair(&mut board, Gesture::Talk, Some(owner), Gesture::Listen);
    }
    board.group(&seen.household(), &SIDE, THEIRS, &[Gesture::Listen]);
    board.finish(0.5)
}

/// Where the thing they speak of is seen behind them.
fn before<'a, 'w>(seen: &'a Seen<'w>, holding: usize) -> Board<'a, 'w> {
    match seen.campaign.holdings()[holding].kind {
        HoldingKind::Workshop(kind) => {
            let mut board = Board::outdoors(seen, Ground::Yard);
            super::shop::stand(&mut board, kind, [0.0, 0.0, -0.18]);
            board
        }
        HoldingKind::Field => {
            let mut board = Board::outdoors(seen, Ground::Field);
            let fence = form(seen, "prop_fence");
            for x in [-0.15, -0.05, 0.05, 0.15] {
                board.put(Prop::kit(fence, [x, 0.0, -0.13], 0.0));
            }
            board
        }
        HoldingKind::House => {
            let mut board = Board::outdoors(seen, Ground::Yard);
            board.house([0.0, 0.0, -0.18], 0.0);
            board
        }
    }
}

/// Somebody who wants something of theirs.
pub fn bid(seen: &Seen, buyer: Option<usize>, holding: usize, option: Option<usize>) -> Set {
    let mut board = before(seen, holding);
    match option {
        None => {
            board.thing(Thing::Chest(2), BETWEEN, 0.0);
            pair(&mut board, Gesture::Listen, buyer, Gesture::Talk);
        }
        Some(0) => {
            ledger(&mut board);
            pair(&mut board, Gesture::Talk, buyer, Gesture::Buy);
        }
        Some(1) => {
            board.thing(Thing::Chest(2), BETWEEN, 0.0);
            pair(&mut board, Gesture::Argue, buyer, Gesture::Listen);
        }
        Some(_) => {
            board.who(seen.id, Gesture::Stand, MINE, toward(MINE, THEIRS));
            board.name(seen.id, MINE, "");
            if let Some(buyer) = buyer {
                let away = [-0.16, 0.0, 0.045];
                board.goes(buyer, Gesture::Walk, THEIRS, away, (Gesture::Stand, -0.9));
                board.name(buyer, away, "");
            }
        }
    }
    board.group(&seen.household(), &SIDE, THEIRS, &[Gesture::Listen]);
    board.finish(0.5)
}

/// Something on sale. The town sells through whoever keeps its accounts, if there is one.
pub fn bargain(seen: &Seen, seller: Option<usize>, holding: usize, option: Option<usize>) -> Set {
    let mut board = before(seen, holding);
    let post = [-0.12, 0.0, -0.075];
    board.put(Prop::kit(form(seen, "prop_signpost"), post, 0.2));
    board.sign([-0.12, 0.0, -0.05], "en venta".into());
    let seller = seller.or_else(|| seen.professional(Trade::Commerce));
    match option {
        None => pair(&mut board, Gesture::Listen, seller, Gesture::Talk),
        Some(0) => {
            board.thing(Thing::Chest(2), BETWEEN, 0.0);
            pair(&mut board, Gesture::Buy, seller, Gesture::Listen);
        }
        Some(1) => {
            board.thing(Thing::Chest(1), BETWEEN, 0.0);
            pair(&mut board, Gesture::Argue, seller, Gesture::Listen);
        }
        Some(_) => {
            let away = [0.17, 0.0, 0.05];
            board.goes(seen.id, Gesture::Walk, MINE, away, (Gesture::Idle, 0.9));
            board.name(seen.id, away, "");
            if let Some(seller) = seller {
                board.who(seller, Gesture::Stand, THEIRS, toward(THEIRS, away));
                board.name(seller, THEIRS, "");
            }
        }
    }
    board.group(&seen.household(), &SIDE, THEIRS, &[Gesture::Listen]);
    board.finish(0.5)
}
