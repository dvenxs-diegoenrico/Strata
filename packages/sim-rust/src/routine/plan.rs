//! A town's day being put together: whose day is laid first, and how a door is entered.
//!
//! Order matters because one day leans on another: a visitor needs the hours of the place, and
//! those are whatever its keeper's own day turned out to be. So the keepers of the granary and
//! the hall come first, then the workshops and the stalls, then the other keepers, then everybody
//! else, and last those who only go where somebody takes them.
use std::collections::BTreeMap;

use super::build::{Day, Wish};
use super::facts::{Stage, Town, Who};
use super::ground::Ground;
use super::keepers::{keepers, Keepers};
use super::rules::rules;
use super::{Because, Closed, Doing, Handover, Opening, Place, Shut, TownDay};

/// How a visit to a kept place went.
#[derive(Debug, Clone, Copy)]
pub(super) enum Door {
    In {
        from: u16,
        keeper: usize,
    },
    Shut(Closed),
    /// Open today, but not at an hour they could be there.
    Late,
}

pub(super) struct Plan<'a> {
    pub town: &'a Town<'a>,
    pub ground: &'a dyn Ground,
    pub keepers: Keepers,
    pub days: BTreeMap<usize, Day>,
    pub openings: Vec<Opening>,
    pub handovers: Vec<Handover>,
    /// What each home sends somebody for today, and who goes.
    pub errands: BTreeMap<usize, Vec<super::goods::Errand>>,
    pub goods: super::goods::Goods,
    pub today: super::events::Today,
}

/// What a keeper is doing while the door is open.
fn opens(doing: Doing) -> bool {
    matches!(
        doing,
        Doing::Keep
            | Doing::Sell
            | Doing::Teach
            | Doing::Forge
            | Doing::Preach
            | Doing::Write
            | Doing::Mill
            | Doing::Brew
            | Doing::Govern
            | Doing::Lend
    )
}

fn locks(place: Place) -> bool {
    let key = match place {
        Place::Library => "library",
        Place::Bank => "bank",
        Place::Hall => "hall",
        Place::School => "school",
        Place::Mill => "mill",
        Place::Smithy => "smithy",
        _ => return false,
    };
    rules().lock_in.iter().any(|name| name == key)
}

impl<'a> Plan<'a> {
    pub fn of(town: &'a Town<'a>, ground: &'a dyn Ground) -> Self {
        let mut keepers = keepers(town);
        let today = super::events::Today::of(town, &keepers);
        // Whoever teaches on the bench does not on a day something calls them away.
        keepers.elder = keepers
            .elder
            .filter(|elder| !today.pulls.contains_key(elder));
        Self {
            town,
            ground,
            keepers,
            days: BTreeMap::new(),
            openings: Vec::new(),
            handovers: Vec::new(),
            errands: BTreeMap::new(),
            goods: super::goods::Goods::default(),
            today,
        }
    }

    pub fn home(&self, who: &Who) -> Place {
        Place::Home(who.home)
    }

    pub fn walk(&self, from: Place, to: Place) -> u16 {
        self.ground.minutes(from, to)
    }

    /// The hours a kept place is open today, earliest first.
    pub fn hours(&self, place: Place) -> Vec<Opening> {
        self.openings
            .iter()
            .filter(|opening| opening.place == place)
            .copied()
            .collect()
    }

    /// Whether a place has a door and a keeper at all.
    pub fn kept(&self, place: Place) -> bool {
        self.keepers.has.contains(&place)
    }

    /// Goes to a kept place. Whoever comes early waits at the door; whoever is inside one of the
    /// places that lock when the keeper leaves for a meal stays in until they are back.
    pub fn enter(&self, day: &mut Day, wish: Wish) -> Door {
        let place = wish.place;
        let hours = self.hours(place);
        if hours.is_empty() {
            return match self.keepers.shut(place) {
                Some(closed) => Door::Shut(*closed),
                // Its keeper's day is not laid yet: whoever asks this early cannot count on it.
                None if self.keepers.of.contains_key(&place) => Door::Late,
                None => Door::Shut(Closed {
                    place,
                    keeper: None,
                    why: Shut::Nobody,
                }),
            };
        }
        let rule = rules().hours;
        let arrive = wish.from.max(day.reach(self.ground, place));
        let Some(at) = hours.iter().position(|open| arrive < open.until) else {
            return Door::Late;
        };
        let open = hours[at];
        let from = arrive.max(open.from);
        let until = wish.until.min(open.until);
        if u32::from(from) + u32::from(wish.least) > u32::from(until) {
            return Door::Late;
        }
        if arrive < open.from {
            let come = arrive.max(open.from.saturating_sub(rule.wait));
            if come < open.from {
                let because = Because::Opens {
                    keeper: open.keeper,
                    at: open.from,
                };
                day.then(
                    self.ground,
                    Wish::new(place, come, open.from, Doing::Wait, because).least(1),
                );
            }
        }
        let mut stay = wish;
        (stay.from, stay.until) = (from, until);
        if day.then(self.ground, stay).is_none() {
            return Door::Late;
        }
        // The keeper goes for a meal and shuts the door on whoever is inside.
        let next = hours.get(at + 1).copied();
        if let Some(next) = next.filter(|_| wish.until > open.until && locks(place)) {
            // (Or something else takes them away: the reason says which.)
            let gone = self.days.get(&open.keeper);
            let gone = gone.and_then(|day| day.stops.iter().find(|stop| stop.from >= open.until));
            let because = Because::LockedIn {
                keeper: open.keeper,
                until: next.from,
                meal: gone.is_none_or(|stop| stop.because == Because::Meal),
            };
            let locked = Wish::new(place, open.until, next.from, Doing::Locked, because).least(1);
            if day.then(self.ground, locked).is_some() {
                let mut rest = wish;
                (rest.from, rest.until) = (next.from, wish.until.min(next.until));
                rest.least = 1;
                day.then(self.ground, rest);
            }
        }
        Door::In {
            from,
            keeper: open.keeper,
        }
    }

    /// Records when a keeper's place is open: while they are at it, minding it.
    fn open(&mut self, keeper: usize, place: Place) {
        let Some(day) = self.days.get(&keeper) else {
            return;
        };
        let mut hours: Vec<Opening> = Vec::new();
        for stop in &day.stops {
            // (Whoever eats at their own post is still there to open the door.)
            if stop.place != place || !(opens(stop.doing) || stop.doing == Doing::Eat) {
                continue;
            }
            match hours.last_mut() {
                Some(last) if last.until == stop.from => last.until = stop.until,
                _ => hours.push(Opening {
                    place,
                    keeper,
                    from: stop.from,
                    until: stop.until,
                }),
            }
        }
        if hours.is_empty() {
            // They never got there today.
            self.keepers.closed.push(Closed {
                place,
                keeper: Some(keeper),
                why: Shut::Away,
            });
        }
        self.openings.extend(hours);
    }

    /// Whose day is laid in what order.
    fn order(&self) -> Vec<usize> {
        let tier = |who: &Who| -> u8 {
            match self.keepers.keeps.get(&who.id) {
                Some(Place::Granary | Place::Hall) => 0,
                Some(Place::Mill) => 1,
                Some(Place::Bakery | Place::Brewery | Place::Stall(_)) => 2,
                Some(_) => 3,
                // A boat with fish of its own: after the stalls it carries to, before the homes
                // that buy of it; also when it is the first of the landing.
                None if self.goods.owned && self.goods.parts.contains_key(&who.id) => 3,
                None if Some(who.id) == self.keepers.dock => 1,
                None if who.shop.is_some_and(|(_, today)| today) => 2,
                None if who.stage == Stage::Baby => 6,
                None if who.stage <= Stage::Child => 5,
                None => 4,
            }
        };
        let mut order: Vec<(u8, usize)> = self.town.who.iter().map(|w| (tier(w), w.id)).collect();
        order.sort_unstable();
        order.into_iter().map(|(_, id)| id).collect()
    }

    pub fn build(mut self) -> TownDay {
        self.share_errands();
        for id in self.order() {
            let who = self.town.get(id).expect("a resident");
            let mut day = self.day_of(who);
            // A keeper's hours are theirs to keep; everybody else kills time on the plaza.
            if !self.keepers.keeps.contains_key(&id) {
                day.tidy(self.ground);
            }
            self.days.insert(id, day);
            if let Some(&place) = self.keepers.keeps.get(&id) {
                self.open(id, place);
            }
        }
        self.gather();
        self.receive_visitors();
        self.finish()
    }

    /// The last word on a handover: both hands are there, or it did not happen.
    fn prune(&mut self) {
        let there = |plan: &Self, person: usize, minute: u16, place: Place| {
            plan.days.get(&person).is_some_and(|day| {
                day.stops
                    .iter()
                    .any(|stop| stop.place == place && stop.from <= minute && minute < stop.until)
            })
        };
        let keep: Vec<bool> = self
            .handovers
            .iter()
            .map(|h| there(self, h.from, h.minute, h.place) && there(self, h.to, h.minute, h.place))
            .collect();
        let mut moved = vec![None; keep.len()];
        let mut kept = Vec::new();
        for (was, handover) in self.handovers.iter().enumerate() {
            if keep[was] {
                moved[was] = Some(kept.len());
                kept.push(*handover);
            }
        }
        for handover in &mut kept {
            handover.source = handover.source.and_then(|source| moved[source]);
        }
        self.handovers = kept;
    }

    fn finish(mut self) -> TownDay {
        self.prune();
        // Handovers in the order they happen; what points at them follows.
        let mut order: Vec<usize> = (0..self.handovers.len()).collect();
        order.sort_by_key(|&at| (self.handovers[at].minute, at));
        let mut moved = vec![0; order.len()];
        for (now, &was) in order.iter().enumerate() {
            moved[was] = now;
        }
        let mut handovers: Vec<Handover> = order.iter().map(|&at| self.handovers[at]).collect();
        for handover in &mut handovers {
            handover.source = handover.source.map(|source| moved[source]);
        }
        // A source is always earlier: a thing cannot come from where it has not been yet.
        for at in 0..handovers.len() {
            if handovers[at].source.is_some_and(|source| source >= at) {
                handovers[at].source = None;
            }
        }
        self.openings
            .sort_by_key(|open| (open.place, open.from, open.keeper));
        self.keepers
            .closed
            .sort_by_key(|closed| (closed.place, closed.keeper));
        self.keepers.closed.dedup();
        let all = std::mem::take(&mut self.days)
            .into_iter()
            .map(|(id, mut day)| {
                for stop in &mut day.stops {
                    if let Because::Handover(at) = &mut stop.because {
                        *at = moved.get(*at).copied().unwrap_or(0);
                    }
                }
                (id, day.stops)
            });
        // Whoever does not live here came for the day.
        let (people, visitors) = all.partition(|(id, _)| self.town.get(*id).is_some());
        TownDay {
            town: self.town.town,
            day: self.town.day,
            people,
            openings: self.openings,
            closed: self.keepers.closed,
            handovers,
            visitors,
        }
    }
}
