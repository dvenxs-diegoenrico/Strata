//! Homes short of bread: who goes out for food, and how (`campaign/survival`).
//!
//! The game says who went, which way, whether they came back with something and, when a door
//! gave, which home. The hour is chosen here: out of time that is their own when it reaches,
//! else past the meal there is not at home, else a while of their work (`outing.rs`). Not seen
//! at it: whoever lies ill, whoever minds an open door until dark, whoever an event of the day
//! holds, the night watch while it sleeps, and whoever is too far for the light there is.
use super::build::{Day, Wish};
use super::meet::Meet;
use super::outing::{Company, Spare};
use super::plan::Plan;
use super::rules::rules;
use super::{Because, Doing, Good, Place};
use crate::campaign::FendSeen;

/// The ways of `data/people/survival.json`, in its order.
const GATHER: u8 = 0;
const TRAP: u8 = 1;
const ERRANDS: u8 = 2;

/// How long after sunset there is still light to see who asks on the plaza.
const DUSK: u16 = 40;

impl Plan<'_> {
    pub(super) fn fendings(&mut self) {
        if self.today.fends.is_empty() {
            return;
        }
        let mut company = self.company();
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
                    if !self.given(&seen, why, &mut company) {
                        let errand = (Place::Plaza, Doing::Beg, why);
                        self.out(seen.person, errand, false, &company);
                    }
                    continue;
                }
            };
            let found = seen.won && seen.way != ERRANDS;
            self.out(seen.person, (place, doing, why), found, &company);
        }
    }

    /// Whoever asked and was given: at the door of the home that gave, coin in hand.
    fn given(&mut self, seen: &FendSeen, why: Because, company: &mut Company) -> bool {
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
        let ends = (seen.person, giver);
        let met = self
            .meet(seen.person, giver, meet)
            .or_else(|| self.call_by(ends, meet, Spare::Own, company))
            .or_else(|| self.call_by(ends, meet, Spare::Work, company));
        let Some((at, place)) = met else {
            return false;
        };
        for id in [seen.person, giver] {
            company.entry(id).or_default().push((at, at + meet.len));
        }
        let coins = Some(u32::try_from(seen.coins).unwrap_or(u32::MAX));
        self.hand(at + 1, Good::Coin, (giver, seen.person), place, coins, None);
        true
    }

    /// Takes them out to a place for as long as their day allows; with what they found, they
    /// carry it back. By daylight, or on the plaza a little past it: those who come home from
    /// the land cross it then, whoever asks and whoever is asked.
    fn out(
        &mut self,
        id: usize,
        (place, doing, why): (Place, Doing, Because),
        found: bool,
        company: &Company,
    ) {
        let rule = rules().hours;
        let frame = self.town.frame;
        let (at, back) = match self.free_stretch(id, place) {
            Some((at, from, until)) => {
                let wish = Wish::new(place, from, until, doing, why);
                let Some(day) = self.days.get_mut(&id) else {
                    return;
                };
                let left = day.stops[at].place;
                let Some(at) = day.leave(self.ground, at, wish) else {
                    return;
                };
                (at, left)
            }
            None => {
                let light = (frame.rise, frame.set);
                let dusk = match place {
                    Place::Plaza => (frame.rise, frame.set + DUSK),
                    _ => light,
                };
                // Whoever has a wage has only part of the day for it.
                let short = [rule.fend[0], rule.visit.max(rule.fend[0])];
                let outing = self
                    .outing(id, Spare::Own, (place, light), rule.fend, company)
                    .or_else(|| self.outing(id, Spare::Work, (place, dusk), short, company));
                let Some(outing) = outing else {
                    return;
                };
                let wish = Wish::new(place, outing.from, outing.until, doing, why);
                let back = self.days[&id].stops[outing.joins].place;
                let Some(at) = self.go_out(id, outing, wish) else {
                    return;
                };
                (at, back)
            }
        };
        if found && self.ground.minutes(place, back) > 0 {
            let day = self.days.get_mut(&id).expect("their day");
            bring(day, at + 1, back, why);
        }
    }

    /// The longest they can be at a place by daylight out of one stretch of their own time.
    fn free_stretch(&self, id: usize, place: Place) -> Option<(usize, u16, u16)> {
        let [least, most] = rules().hours.fend;
        let frame = self.town.frame;
        let day = self.days.get(&id)?;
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
        best.map(|(at, from, len)| (at, from, from + len))
    }
}

/// What they bring is seen on the way back, and set down: a short while that is spoken for, so
/// that no later call splits it and carries the find about again.
fn bring(day: &mut Day, at: usize, place: Place, why: Because) {
    let Some(back) = day.stops.get(at).copied().filter(|b| b.place == place) else {
        return;
    };
    let until = (back.from + 10).min(back.until);
    if let Some(piece) = day.cut(at, back.from, until) {
        let stop = &mut day.stops[piece];
        if stop.carrying.is_some() {
            // Their hands are full: today they bring this home, and not what their work gives.
            stop.because = why;
        }
        stop.carrying = Some(Good::Found);
    }
}
