//! «Ahora mismo»: the followed life at this minute of its day, seen up close. Where they are, what
//! they do, who is there with them and what is in their hands are the plan's
//! (`strata_sim::routine`); a walk between two places is seen as a walk.
use strata_sim::demo_world::World;
use strata_sim::routine::{clock, now, Doing, Good, Now, Place, Stop, TownDay};

use super::choice::board::Board;
use super::furniture::{Thing, BED};
use super::ground::Ground;
use super::library;
use super::life::props::{building, form};
use super::life::Seen;
use super::room::Use;
use super::set::{Actor, Gesture, Prop, Set};
use crate::kit::carry;
use crate::kit::figures::Hold;
use crate::market;
use crate::people::Kit;

/// The most people shown with the followed life.
const COMPANY: usize = 3;

/// What a good of the plan looks like in somebody's hands. Coin goes in a purse nobody sees.
pub fn in_hand(good: Good) -> Option<carry::Good> {
    Some(match good {
        Good::Water | Good::Beer | Good::Milk => carry::Good::Jug,
        Good::Grain => carry::Good::Sack,
        Good::Flour => carry::Good::Flour,
        Good::Bread => carry::Good::Bread,
        Good::Fish => carry::Good::FishString,
        Good::Firewood | Good::Timber => carry::Good::Firewood,
        Good::Meat => carry::Good::Dish,
        Good::Book => carry::Good::Books,
        _ => return None,
    })
}

fn gesture(doing: Doing) -> Gesture {
    match doing {
        Doing::Sleep => Gesture::Sleep,
        Doing::Eat => Gesture::SitEat,
        Doing::Ail => Gesture::Ail,
        Doing::Read | Doing::Learn | Doing::Write | Doing::Judge | Doing::Hear => Gesture::SitRead,
        Doing::Sell | Doing::Talk | Doing::Visit | Doing::Comfort | Doing::Court | Doing::Tell => {
            Gesture::Talk
        }
        Doing::Buy | Doing::Lend | Doing::Dun => Gesture::Buy,
        Doing::Teach | Doing::Preach | Doing::Govern => Gesture::Preach,
        Doing::Pray => Gesture::Pray,
        Doing::Quarrel => Gesture::Argue,
        Doing::Wait | Doing::Locked => Gesture::Reach,
        Doing::Grieve | Doing::Bury => Gesture::Grieve,
        Doing::Celebrate => Gesture::Cheer,
        Doing::Rest | Doing::Loaf => Gesture::Sit,
        Doing::Carry | Doing::Queue | Doing::Fetch => Gesture::Carry,
        Doing::Farm
        | Doing::Fish
        | Doing::Sail
        | Doing::Herd
        | Doing::Fell
        | Doing::Mine
        | Doing::Forge
        | Doing::Build
        | Doing::Mill
        | Doing::Bake
        | Doing::Brew
        | Doing::Heal
        | Doing::Nurse
        | Doing::Cook
        | Doing::Collect
        | Doing::Guard
        | Doing::Drill => Gesture::Ply,
        _ => Gesture::Idle,
    }
}

/// Somebody at their stop, with what they hold.
fn actor(seen: &Seen, id: usize, stop: &Stop, at: [f32; 3], yaw: f32) -> Actor {
    let how = gesture(stop.doing);
    let mut actor = if how == Gesture::Ply {
        seen.actor(id, how, at, yaw)
    } else {
        seen.plain(id, how, at, yaw)
    };
    if let Some(good) = stop.carrying.and_then(in_hand) {
        actor.who.holds = Hold::Good(good);
    }
    actor
}

/// Who is with them: whoever the stop names, then the others at the same place then.
fn company<'a>(day: &'a TownDay, id: usize, stop: &Stop, minute: u16) -> Vec<(usize, &'a Stop)> {
    let mut there: Vec<(usize, &Stop)> = day
        .people
        .iter()
        .filter(|(other, _)| *other != id)
        .filter_map(|(other, stops)| match now(stops, minute) {
            Some(Now::At(theirs)) if theirs.place == stop.place => Some((*other, theirs)),
            _ => None,
        })
        .collect();
    there.sort_by_key(|&(other, theirs)| {
        (
            Some(other) != stop.with,
            theirs.doing != Doing::Keep && theirs.doing != Doing::Sell,
            other,
        )
    });
    there.truncate(COMPANY);
    there
}

/// The building a place is, in this era's form.
fn house_of(seen: &Seen, place: Place) -> Option<&'static str> {
    Some(match place {
        Place::Hall => building(seen, "civic"),
        Place::Chapel => building(seen, "chapel"),
        Place::School => building(seen, "school"),
        Place::Smithy => building(seen, "workshop"),
        Place::Mill => building(seen, "mill"),
        Place::Bakery => building(seen, "bakery"),
        Place::Brewery => building(seen, "brewery"),
        Place::Granary => building(seen, "granary"),
        Place::Bank => "works_bank",
        Place::Works(_) => "building_construction",
        Place::Well | Place::Hamlet(_) => form(seen, "prop_well"),
        Place::Bench => form(seen, "prop_bench"),
        _ => return None,
    })
}

/// Indoors at home: the table, the hearth and a bed or two.
fn at_home(seen: &Seen, id: usize, stop: &Stop, others: &[(usize, &Stop)]) -> Set {
    const BEDS: [[f32; 3]; 2] = [[-0.165, 0.0, -0.085], [0.165, 0.0, -0.085]];
    const PLACES: [([f32; 3], f32); 4] = [
        ([-0.085, 0.0, 0.03], 1.57),
        ([0.085, 0.0, 0.03], -1.57),
        ([0.0, 0.0, -0.035], 0.0),
        ([0.035, 0.0, 0.085], 3.0),
    ];
    let mut board = Board::room(seen, Use::Home);
    board.thing(Thing::Hearth, [0.0, 0.0, -0.13], 0.0);
    board.thing(Thing::Table(seen.food()), [0.0, 0.0, 0.03], 0.0);
    let (mut beds, mut seats) = (BEDS.into_iter(), PLACES.into_iter());
    board.thing(Thing::Bed, BEDS[0], 0.0);
    board.thing(Thing::Bed, BEDS[1], 0.0);
    for (who, theirs) in std::iter::once((id, stop)).chain(others.iter().copied()) {
        let lies = matches!(theirs.doing, Doing::Sleep | Doing::Ail);
        if lies {
            if let Some(bed) = beds.next() {
                board.own(actor(seen, who, theirs, [bed[0], BED, bed[2]], 0.0));
            }
        } else if let Some((at, yaw)) = seats.next() {
            board.own(actor(seen, who, theirs, at, yaw));
        }
    }
    board.finish(0.54)
}

/// At a stall: the keeper behind it and whoever buys before it.
fn at_stall(
    seen: &Seen,
    day: &TownDay,
    keeper: usize,
    (id, stop): (usize, &Stop),
    others: &[(usize, &Stop)],
    minute: u16,
) -> Set {
    let mut board = Board::outdoors(seen, Ground::Plaza);
    let dye = Kit::of(seen.world, keeper).villager(false).cloth;
    let stall = Thing::Stall(market::level(day, keeper, minute), dye);
    board.thing(stall, [0.0, 0.0, -0.04], 0.0);
    let mut line = [
        [0.0, 0.0, 0.045],
        [-0.055, 0.0, 0.06],
        [-0.11, 0.0, 0.075],
        [-0.165, 0.0, 0.09],
    ]
    .into_iter();
    for (who, theirs) in std::iter::once((id, stop)).chain(others.iter().copied()) {
        if who == keeper {
            board.own(actor(seen, who, theirs, [0.0, 0.0, -0.095], 0.0));
        } else if let Some(at) = line.next() {
            board.own(actor(seen, who, theirs, at, std::f32::consts::PI));
        }
    }
    board.finish(0.56)
}

/// Out of doors at a place: what stands there behind, and whoever is at it.
fn outdoors(seen: &Seen, (id, stop): (usize, &Stop), others: &[(usize, &Stop)]) -> Set {
    let ground = match stop.place {
        Place::Shore | Place::Dock | Place::Sea => Ground::Shore,
        Place::Field(_) => Ground::Field,
        Place::Woods | Place::Rock | Place::Pasture | Place::Road { .. } | Place::Away(_) => {
            Ground::Meadow
        }
        _ => Ground::Plaza,
    };
    let mut board = Board::outdoors(seen, ground);
    let shut = matches!(stop.doing, Doing::Wait | Doing::Locked);
    if let Some(model) = house_of(seen, stop.place) {
        board.put(Prop::kit(model, [0.0, 0.0, -0.19], 0.0));
    }
    match stop.place {
        Place::Shore | Place::Dock | Place::Sea => {
            let boat = form(seen, "prop_fishing_boat");
            board.put(Prop::kit(boat, [0.17, 0.0, 0.13], 0.4));
        }
        Place::Woods => board.put(Prop::kit("nature_pine", [-0.2, 0.0, -0.14], 0.0)),
        _ => {}
    }
    let mine = if shut {
        ([0.0, 0.0, -0.075], std::f32::consts::PI)
    } else {
        ([0.0, 0.0, 0.02], 0.0)
    };
    board.own(actor(seen, id, stop, mine.0, mine.1));
    let around = [
        ([0.075, 0.0, 0.03], -1.2),
        ([-0.08, 0.0, 0.015], 1.2),
        ([0.05, 0.0, -0.06], -0.4),
    ];
    for (&(who, theirs), (at, yaw)) in others.iter().zip(around) {
        board.own(actor(seen, who, theirs, at, yaw));
    }
    board.finish(0.6)
}

/// On the way: across the grass, with what is taken there.
fn walking(seen: &Seen, id: usize, to: &Stop) -> Set {
    let mut board = Board::outdoors(seen, Ground::Yard);
    let how = if to.carrying.and_then(in_hand).is_some() {
        Gesture::Carry
    } else {
        Gesture::Walk
    };
    let mut me = seen.plain(id, how, [-0.17, 0.0, 0.03], 1.57);
    if let Some(good) = to.carrying.and_then(in_hand) {
        me.who.holds = Hold::Good(good);
    }
    board.own(me.walking([0.17, 0.0, 0.03], 7.0));
    board.finish(0.6)
}

/// The followed life at `minute` of its day, planned in `day`.
pub fn set(seen: &Seen, day: &TownDay, minute: u16) -> Set {
    let id = seen.id;
    let stops = day.of(id).unwrap_or_default();
    let stop = match now(stops, minute) {
        Some(Now::At(stop)) => stop,
        Some(Now::Between { to, .. }) => return walking(seen, id, to),
        None => {
            let mut board = Board::room(seen, Use::Home);
            board.who(id, Gesture::Idle, [0.0; 3], 0.0);
            return board.finish(0.54);
        }
    };
    if stop.place == Place::Library && !matches!(stop.doing, Doing::Wait) {
        let room = library::room(seen, day, minute, Some(id));
        // Whoever keeps it, reads in it or was left inside is in the room.
        if room.actors.iter().any(|actor| actor.id == id) {
            return room;
        }
    }
    let others = company(day, id, stop, minute);
    match stop.place {
        Place::Home(_) => at_home(seen, id, stop, &others),
        Place::Stall(keeper) => at_stall(seen, day, keeper, (id, stop), &others, minute),
        _ => outdoors(seen, (id, stop), &others),
    }
}

/// The same in words: where, what and why.
pub fn caption(world: &World, id: usize, day: &TownDay, minute: u16) -> String {
    let stops = day.of(id).unwrap_or_default();
    let stop = match now(stops, minute) {
        Some(Now::At(stop)) => stop,
        Some(Now::Between { to, .. }) => to,
        None => return world.person(id).name(id),
    };
    format!(
        "{} · {} {}",
        clock(minute),
        stop.told(world),
        stop.because.told(world)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::figures::Hold;
    use crate::seats::furniture::Thing;
    use crate::seats::set::What;
    use crate::sim::Sim;
    use strata_sim::routine::{now, town_day, Doing, Now, Place};

    fn town() -> (Sim, TownDay) {
        let mut sim = Sim::new(42);
        sim.skip_days(12 * 336);
        let day = town_day(sim.world(), 0);
        (sim, day)
    }

    #[test]
    fn the_followed_life_is_in_every_hour_of_its_day_with_those_who_are_there() {
        let (sim, day) = town();
        let world = sim.world();
        for (id, stops) in day.people.iter().step_by(23) {
            let seen = Seen::of(world, *id).unwrap();
            for minute in (0..1440).step_by(60) {
                let shown = set(&seen, &day, minute);
                let me = shown.actors.iter().find(|a| a.id == *id);
                assert!(me.is_some(), "{id} at {minute}: {:?}", now(stops, minute));
                let mut ids: Vec<usize> = shown.actors.iter().map(|a| a.id).collect();
                ids.sort_unstable();
                ids.dedup();
                assert_eq!(ids.len(), shown.actors.len(), "{id} at {minute}: twice");
                // Whoever else is shown is at the same place then.
                if let Some(Now::At(stop)) = now(stops, minute) {
                    for other in ids.iter().filter(|&&other| other != *id) {
                        let there = day.of(*other).and_then(|s| now(s, minute));
                        let place = match there {
                            Some(Now::At(stop)) => Some(stop.place),
                            _ => None,
                        };
                        assert_eq!(place, Some(stop.place), "{other} at {minute}");
                    }
                }
                assert!(!caption(world, *id, &day, minute).is_empty());
                assert_eq!(set(&seen, &day, minute), shown, "same plan, same scene");
            }
        }
    }

    #[test]
    fn night_is_sleep_a_walk_is_a_walk_and_loads_are_carried() {
        let (sim, day) = town();
        let world = sim.world();
        let (mut asleep, mut walking, mut loaded) = (false, false, false);
        for (id, stops) in &day.people {
            let seen = Seen::of(world, *id).unwrap();
            if let Some(Now::At(stop)) = now(stops, 60) {
                if !asleep && stop.doing == Doing::Sleep && matches!(stop.place, Place::Home(_)) {
                    let shown = set(&seen, &day, 60);
                    let bed = shown
                        .props
                        .iter()
                        .any(|p| matches!(p.what, What::Thing(Thing::Bed, _)));
                    assert!(bed, "{id} sleeps without a bed");
                    let me = shown.actors.iter().find(|a| a.id == *id).unwrap();
                    assert_eq!(me.gesture, Gesture::Sleep);
                    asleep = true;
                }
            }
            for pair in stops.windows(2) {
                let (from, to) = (&pair[0], &pair[1]);
                if !walking && to.from > from.until + 2 && from.place != to.place {
                    let shown = set(&seen, &day, from.until + 1);
                    let me = shown.actors.iter().find(|a| a.id == *id).unwrap();
                    assert!(me.path.is_some() || me.goes.is_some(), "{id} stands still");
                    walking = true;
                }
                if !loaded && to.carrying.and_then(in_hand).is_some() && to.until > to.from {
                    let shown = set(&seen, &day, to.from);
                    let me = shown.actors.iter().find(|a| a.id == *id).unwrap();
                    assert!(matches!(me.who.holds, Hold::Good(_)), "{id}: empty hands");
                    loaded = true;
                }
            }
            if asleep && walking && loaded {
                break;
            }
        }
        assert!(asleep && walking && loaded, "{asleep} {walking} {loaded}");
    }

    #[test]
    fn every_good_that_can_be_held_is_drawn_and_coin_is_not() {
        for good in [
            Good::Water,
            Good::Grain,
            Good::Flour,
            Good::Bread,
            Good::Fish,
        ] {
            assert!(in_hand(good).is_some(), "{good:?}");
        }
        assert_eq!(in_hand(Good::Coin), None);
    }
}
