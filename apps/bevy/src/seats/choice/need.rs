//! The cards of need: hunger at home, an illness and a rank lost.
use super::board::{home_of, master, Board};
use super::trades::stand;
use crate::kit::figures::Trade;
use crate::scenery::Point;
use crate::seats::furniture::{Thing, TABLE};
use crate::seats::ground::Ground;
use crate::seats::life::props::{building, form};
use crate::seats::life::{self, Scene, Seen};
use crate::seats::room::Use;
use crate::seats::set::{Actor, Gesture, Prop, Set};
use strata_sim::campaign::Activity;

/// Where their trade is worked at, with them doing something else. Whoever would hide them or be
/// hidden behind them is left out.
fn at_work(seen: &Seen, change: impl FnOnce(Actor) -> Actor) -> Set {
    let trade = seen.trade(seen.id);
    let mut set = life::set(seen, Scene::of_activity(Activity::Work, trade));
    let Some(n) = set.actors.iter().position(|actor| actor.id == seen.id) else {
        return set;
    };
    // Whoever only passes by comes from beyond the picture and leaves it: a card shows all it has.
    let near = |at: Point| at[0].abs() < 0.16;
    let me = set.actors[n].id;
    set.actors.retain(|other| {
        other.id == me || other.path.is_none_or(|(to, _)| near(other.at) && near(to))
    });
    let n = set.actors.iter().position(|a| a.id == me).unwrap_or(0);
    let before = set.actors[n].at;
    let me = change(set.actors[n]);
    set.actors[n] = me;
    let at = me.goes.map_or(me.at, |(to, ..)| to);
    if at != before {
        set.actors.retain(|other| {
            other.id == me.id || (other.at[0] - at[0]).abs() > 0.05 || at[2] - other.at[2] > 0.14
        });
    }
    let name = seen.world.person(me.id).name(me.id);
    set.names.push(([at[0], 0.0, at[2] + 0.022], name));
    set
}

pub fn hunger(
    seen: &Seen,
    kin: Option<usize>,
    neighbour: Option<usize>,
    option: Option<usize>,
) -> Set {
    match option {
        None => life::set(seen, Scene::Home),
        Some(0) => {
            // The lamp is lit: the day was over.
            let mut set = at_work(seen, |me| me);
            if set.indoors {
                set.props
                    .push(Prop::kit("tool_torch", [0.14, 0.0, 0.06], 0.0));
            } else {
                let lamp = form(seen, "prop_lamp");
                set.props.push(Prop::kit(lamp, [-0.13, 0.0, 0.04], 0.0));
            }
            set
        }
        Some(1) => borrow(seen, kin, true),
        Some(2) => borrow(seen, neighbour, false),
        Some(_) => waiting(seen),
    }
}

/// At the door of a relative, or before the desk of a neighbour who will want it back.
fn borrow(seen: &Seen, lender: Option<usize>, kin: bool) -> Set {
    let ground = if kin { Ground::Yard } else { Ground::Plaza };
    let mut board = Board::outdoors(seen, ground);
    let (mine, theirs) = ([-0.055, 0.0, 0.02], [0.075, 0.0, -0.005]);
    board.house([0.17, 0.0, -0.17], -0.35);
    if kin {
        board.thing(Thing::Table(2), [0.185, 0.0, 0.0], -0.3);
    } else {
        board.thing(Thing::Desk, [0.012, 0.0, -0.02], 0.0);
        board.put(Prop::kit("tool_ledger", [0.012, TABLE, -0.02], 0.2));
        let well = form(seen, "prop_well");
        board.put(Prop::kit(well, [-0.2, 0.0, -0.15], 0.0));
    }
    board.thing(Thing::Chest(2), [0.125, 0.0, 0.035], -0.5);
    board.who(seen.id, Gesture::Talk, mine, 1.15);
    board.name(seen.id, mine, "");
    if let Some(lender) = lender {
        board.who(lender, Gesture::Listen, theirs, -1.1);
        board.name(lender, theirs, "");
        let home = home_of(seen, lender);
        let places = [[0.18, 0.0, -0.055], [0.225, 0.0, -0.02]];
        board.group(&home, &places, mine, &[Gesture::Idle]);
    }
    let places = [
        [-0.125, 0.0, 0.005],
        [-0.155, 0.0, 0.045],
        [-0.19, 0.0, 0.0],
    ];
    board.group(&seen.household(), &places, theirs, &[Gesture::Listen]);
    board.finish(0.5)
}

/// Before the shut granary, with those of the town who are hungry too.
fn waiting(seen: &Seen) -> Set {
    let mut board = Board::outdoors(seen, Ground::Plaza);
    board.put(Prop::kit(
        building(seen, "granary"),
        [0.08, 0.0, -0.27],
        -0.1,
    ));
    for x in [-0.13, 0.02] {
        board.thing(Thing::Form, [x, 0.0, 0.0], 0.1);
    }
    let me = [-0.1, 0.0, 0.0];
    board.who(seen.id, Gesture::SitHungry, me, 0.2);
    board.name(seen.id, [me[0], 0.0, 0.015], "");
    let ahead = [0.05, 0.0, 0.3];
    let seats = [
        [-0.16, 0.0, 0.0],
        [-0.01, 0.0, 0.0],
        [0.05, 0.0, 0.0],
        [-0.22, 0.0, 0.03],
    ];
    let sat = [
        Gesture::SitHungry,
        Gesture::Sit,
        Gesture::SitHungry,
        Gesture::Idle,
    ];
    board.group(&seen.household(), &seats, ahead, &sat);
    let hungry: Vec<usize> = seen
        .others(usize::MAX, |age| age >= 10)
        .into_iter()
        .filter(|&id| seen.campaign.life(id).is_some_and(|life| life.hunger > 0))
        .take(4)
        .collect();
    let queue = [
        [0.115, 0.0, -0.07],
        [0.165, 0.0, -0.045],
        [0.2, 0.0, 0.0],
        [0.15, 0.0, 0.03],
    ];
    board.group(&hungry, &queue, [0.08, 0.0, -0.2], &[Gesture::Idle]);
    board.finish(0.5)
}

pub fn illness(seen: &Seen, option: Option<usize>) -> Set {
    match option {
        None => {
            // On the doorstep, with the day's work waiting.
            let mut board = Board::outdoors(seen, Ground::Yard);
            board.house([-0.13, 0.0, -0.16], 0.3);
            stand(&mut board, seen.trade(seen.id), [0.16, 0.0, -0.06]);
            let me = [0.0, 0.0, 0.02];
            board.who(seen.id, Gesture::Ail, me, 0.35);
            board.name(seen.id, me, "");
            let places = [[-0.085, 0.0, 0.0], [-0.14, 0.0, 0.04], [-0.19, 0.0, 0.01]];
            board.group(&seen.household(), &places, me, &[Gesture::Listen]);
            board.finish(0.5)
        }
        Some(0) => {
            let mut board = Board::room(seen, Use::Shop);
            board.thing(Thing::Bed, [-0.1, 0.0, -0.06], std::f32::consts::FRAC_PI_2);
            for x in [0.02, 0.1] {
                board.thing(Thing::Shelf(true), [x, 0.0, -0.148], 0.0);
            }
            board.thing(Thing::Desk, [0.15, 0.0, 0.0], -0.5);
            board.thing(Thing::Candle, [0.14, TABLE, 0.0], 0.0);
            let seat = [-0.03, 0.0, 0.03];
            board.thing(Thing::Stool, seat, 0.0);
            board.who(seen.id, Gesture::SitHungry, seat, 0.7);
            board.name(seen.id, seat, "");
            if let Some(healer) = seen.professional(Trade::Medicine) {
                let at = [0.055, 0.0, 0.015];
                board.who(healer, Gesture::Talk, at, -1.0);
                board.name(healer, [0.08, 0.0, -0.02], "");
            }
            let places = [[-0.12, 0.0, 0.03], [-0.17, 0.0, 0.0]];
            board.group(&seen.household(), &places, seat, &[Gesture::Listen]);
            board.finish(0.5)
        }
        Some(1) => life::set(seen, Scene::Rest),
        Some(_) => at_work(seen, |mut me| {
            me.gesture = Gesture::Ail;
            me
        }),
    }
}

pub fn fall(seen: &Seen, track: usize, option: Option<usize>) -> Set {
    /// In front of the work, where everybody sees them.
    const BEFORE: Point = [-0.03, 0.0, 0.085];
    match option {
        None => at_work(seen, |me| seen.plain(me.id, Gesture::Grieve, BEFORE, -0.3)),
        // They fetch and carry, and learn from the others again.
        Some(0) => at_work(seen, |me| {
            seen.plain(me.id, Gesture::Carry, [-0.13, 0.0, 0.085], 0.0)
                .going([0.05, 0.0, 0.085], Gesture::Listen, 2.6)
        }),
        Some(1) => {
            let mut board = Board::outdoors(seen, Ground::Plaza);
            let old = seen.trade(seen.id);
            let trades = [
                Trade::None,
                Trade::Commerce,
                Trade::Craft,
                Trade::Faith,
                Trade::Medicine,
            ];
            let spots = [
                [-0.09, 0.0, -0.13],
                [0.05, 0.0, -0.14],
                [0.18, 0.0, -0.1],
                [0.2, 0.0, 0.02],
            ];
            for (trade, at) in trades.into_iter().filter(|&t| t != old).zip(spots) {
                stand(&mut board, trade, at);
            }
            // The old one stays behind.
            stand(&mut board, old, [-0.21, 0.0, 0.0]);
            board.put(Prop::kit("prop_signpost", [0.05, 0.0, -0.035], 0.2));
            let to = [0.0, 0.0, 0.03];
            let from = [-0.15, 0.0, 0.045];
            board.goes(seen.id, Gesture::Walk, from, to, (Gesture::Idle, 0.9));
            board.name(seen.id, to, "");
            board.finish(0.52)
        }
        Some(_) => {
            let mut board = Board::outdoors(seen, Ground::Plaza);
            let hall = building(seen, "civic");
            board.put(Prop::kit(hall, [0.02, 0.0, -0.36], 0.0));
            stand(&mut board, seen.trade(seen.id), [0.17, 0.0, -0.07]);
            let (mine, theirs) = ([-0.055, 0.0, 0.02], [0.06, 0.0, 0.01]);
            board.who(seen.id, Gesture::Talk, mine, 1.1);
            board.name(seen.id, mine, "");
            if let Some(senior) = master(seen, track, &[]) {
                board.who(senior, Gesture::Listen, theirs, -1.1);
                let rank = seen.campaign.job(senior).map_or("", |job| {
                    strata_sim::campaign::rank_title(track, usize::from(job.rank))
                });
                board.name(senior, theirs, rank);
            }
            let places = [[0.14, 0.0, 0.03], [0.2, 0.0, 0.0], [-0.15, 0.0, -0.03]];
            board.group(&seen.workmates(4), &places, mine, &[Gesture::Listen]);
            board.finish(0.5)
        }
    }
}
