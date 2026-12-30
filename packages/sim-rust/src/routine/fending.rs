//! Homes short of bread: who goes out for food, and how (`campaign/survival`).
//!
//! The game says who went, which way, whether they came back with something and, when a door
//! gave, which home. The hour is chosen here, out of time that is their own.
use super::build::Wish;
use super::meet::Meet;
use super::plan::Plan;
use super::rules::rules;
use super::{Because, Doing, Good, Place};
use crate::campaign::FendSeen;

/// The ways of `data/people/survival.json`, in its order.
const GATHER: u8 = 0;
const TRAP: u8 = 1;
const ERRANDS: u8 = 2;

impl Plan<'_> {
    pub(super) fn fendings(&mut self) {
        for seen in self.today.fends.clone() {
            let why = Because::Fends {
                way: seen.way,
                dearth: seen.dearth,
            };
            let (place, doing) = match seen.way {
                GATHER => (Place::Woods, Doing::Forage),
                // Line and traps: by the water where the town has any.
                TRAP if seen.shore => (Place::Shore, Doing::Fish),
                TRAP => (Place::Woods, Doing::Forage),
                // A load only for whoever was given one.
                ERRANDS if seen.won => (Place::Plaza, Doing::Carry),
                ERRANDS => (Place::Plaza, Doing::Offer),
                _ => {
                    if !self.given(&seen, why) {
                        self.out(seen.person, Place::Plaza, Doing::Beg, why, false);
                    }
                    continue;
                }
            };
            let found = seen.won && seen.way != ERRANDS;
            self.out(seen.person, place, doing, why, found);
        }
    }

    /// Whoever asked and was given: at the door of the home that gave, coin in hand.
    fn given(&mut self, seen: &FendSeen, why: Because) -> bool {
        let giver = seen.giver.filter(|_| seen.won);
        let Some(giver) = giver.and_then(|home| self.town.head(home)) else {
            return false;
        };
        let meet = Meet {
            doing: (Doing::Beg, Doing::Give),
            because: (why, Because::Gives(seen.person)),
            len: rules().hours.call,
            after: 0,
            carrying: None,
        };
        let Some((at, place)) = self.meet(seen.person, giver, meet) else {
            return false;
        };
        let coins = Some(u32::try_from(seen.coins).unwrap_or(u32::MAX));
        self.hand(at + 1, Good::Coin, (giver, seen.person), place, coins, None);
        true
    }

    /// Takes them out to a place for as long as their own time allows, by daylight; with what
    /// they found, they carry it back.
    fn out(&mut self, id: usize, place: Place, doing: Doing, why: Because, found: bool) {
        let [least, most] = rules().hours.fend;
        let frame = self.town.frame;
        let Some(day) = self.days.get(&id) else {
            return;
        };
        let mut best: Option<(usize, u16, u16)> = None;
        for (at, stop) in day.stops.iter().enumerate() {
            if !day.free[at] || stop.with.is_some() {
                continue;
            }
            let walk = self.ground.minutes(stop.place, place);
            let from = (stop.from + walk + 1).max(frame.rise);
            let last = stop.until.saturating_sub(walk + 1).min(frame.set);
            if last < from + least {
                continue;
            }
            let len = (last - from).min(most);
            if best.is_none_or(|(_, _, longest)| len > longest) {
                best = Some((at, from, len));
            }
        }
        let Some((at, from, len)) = best else {
            return;
        };
        let wish = Wish::new(place, from, from + len, doing, why);
        let day = self.days.get_mut(&id).expect("their day");
        let left = day.stops[at].place;
        let walked = self.ground.minutes(left, place) > 0;
        let Some(at) = day.leave(self.ground, at, wish) else {
            return;
        };
        if !found || !walked {
            return;
        }
        // What they bring is seen on the way back, and set down: a short while that is spoken
        // for, so that no later call splits it and carries the find about again.
        let Some(back) = day
            .stops
            .get(at + 1)
            .copied()
            .filter(|back| back.place == left)
        else {
            return;
        };
        let until = (back.from + 10).min(back.until);
        if let Some(piece) = day.cut(at + 1, back.from, until) {
            day.stops[piece].carrying = Some(Good::Found);
        }
    }
}
