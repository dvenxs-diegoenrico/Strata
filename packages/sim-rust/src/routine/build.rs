//! Lays a day down stop after stop, leaving between two the time the walk takes.
use super::ground::Ground;
use super::{Because, Doing, Good, Place, Stop, DAY_MINUTES};

/// What a walk takes of whoever is late for where they are going: they hurry.
pub(super) fn hurried(walk: u16) -> u16 {
    let percent = u32::from(super::rules::rules().hours.hurry);
    (u32::from(walk) * percent).div_ceil(100) as u16
}

/// Somewhere to be for a while.
#[derive(Debug, Clone, Copy)]
pub(super) struct Wish {
    pub place: Place,
    /// Not before this minute.
    pub from: u16,
    /// Gone by this minute.
    pub until: u16,
    /// Not worth going for less than this.
    pub least: u16,
    pub doing: Doing,
    pub because: Because,
    pub with: Option<usize>,
    pub carrying: Option<Good>,
    /// Time of their own: somebody can come to them here, or they can leave it for somebody.
    pub free: bool,
}

impl Wish {
    pub fn new(place: Place, from: u16, until: u16, doing: Doing, because: Because) -> Self {
        Self {
            place,
            from,
            until,
            least: 10,
            doing,
            because,
            with: None,
            carrying: None,
            free: false,
        }
    }

    pub fn least(mut self, least: u16) -> Self {
        self.least = least;
        self
    }

    pub fn with(mut self, with: usize) -> Self {
        self.with = Some(with);
        self
    }

    pub fn carrying(mut self, good: Good) -> Self {
        self.carrying = Some(good);
        self
    }

    pub fn free(mut self) -> Self {
        self.free = true;
        self
    }
}

/// A day being laid down. Its last stop is open-ended until the next one says when to leave.
#[derive(Debug, Clone)]
pub(super) struct Day {
    pub stops: Vec<Stop>,
    /// The earliest each stop may be left, and whether it is time of their own.
    pub least: Vec<u16>,
    pub free: Vec<bool>,
    /// When each stop was meant to end, before the next one said when to leave.
    pub meant: Vec<u16>,
}

impl Day {
    /// Starts at midnight where the night is spent.
    pub fn at(place: Place, doing: Doing, because: Because) -> Self {
        Self {
            stops: vec![Stop {
                from: 0,
                until: 0,
                place,
                doing,
                with: None,
                carrying: None,
                because,
            }],
            least: vec![1],
            free: vec![false],
            meant: vec![0],
        }
    }

    pub fn place(&self) -> Place {
        self.stops.last().map_or(Place::Plaza, |stop| stop.place)
    }

    /// The earliest they can be somewhere else from where they are.
    pub fn reach(&self, ground: &dyn Ground, place: Place) -> u16 {
        let last = self.stops.last().expect("a day has a first stop");
        let least = *self.least.last().expect("a day has a first stop");
        let leave = u32::from(last.from) + u32::from(least);
        (leave + u32::from(ground.minutes(last.place, place))).min(u32::from(DAY_MINUTES)) as u16
    }

    /// When they would be somewhere else if they left the last stop when it was meant to end.
    pub fn after(&self, ground: &dyn Ground, place: Place) -> u16 {
        let last = self.stops.last().expect("a day has a first stop");
        let there = u32::from(last.until) + u32::from(ground.minutes(last.place, place));
        (there.min(u32::from(DAY_MINUTES)) as u16).max(self.reach(ground, place))
    }

    /// Goes there and stays: from the wish's hour, or as soon as the walk allows. Says from when
    /// until when, or nothing if the stay would be too short to be worth it.
    pub fn then(&mut self, ground: &dyn Ground, wish: Wish) -> Option<(u16, u16)> {
        let last = *self.stops.last().expect("a day has a first stop");
        let mut walk = ground.minutes(last.place, wish.place);
        let mut from = wish.from.max(self.reach(ground, wish.place));
        if from > wish.from {
            // Late: they hurry, and make up what a quick step can.
            let least = *self.least.last().expect("a day has a first stop");
            walk = hurried(walk);
            from = wish.from.max(last.from + least + walk);
        }
        if u32::from(from) + u32::from(wish.least.max(1)) > u32::from(wish.until) {
            return None;
        }
        let leave = from - walk;
        if last.from == leave && self.stops.len() > 1 {
            // Nothing was left of the stop before: they never stopped there.
            self.pop();
            return self.then(ground, wish);
        }
        self.stops.last_mut().expect("a first stop").until = leave;
        self.stops.push(Stop {
            from,
            until: wish.until,
            place: wish.place,
            doing: wish.doing,
            with: wish.with,
            carrying: wish.carrying,
            because: wish.because,
        });
        self.least.push(wish.least.max(1));
        self.free.push(wish.free);
        self.meant.push(wish.until);
        Some((from, wish.until))
    }

    /// Lets go of whatever was to come and goes somewhere instead, in time to be there when it
    /// begins: something calls them away from the rest of their day.
    pub fn turn_to(&mut self, ground: &dyn Ground, wish: Wish) -> bool {
        let mut cut = self.clone();
        while cut.stops.len() > 1 && cut.reach(ground, wish.place) > wish.from {
            cut.pop();
        }
        let at = cut.stops.len() - 1;
        let stop = cut.stops[at];
        let walk = ground.minutes(stop.place, wish.place);
        let meant = cut.meant[at].max(stop.from + 1);
        if stop.doing == Doing::Locked && u32::from(meant) + u32::from(walk) > u32::from(wish.from)
        {
            // Shut in until the keeper is back: they cannot come.
            return false;
        }
        let early = u32::from(meant) + u32::from(walk) + 20 < u32::from(wish.from);
        if at > 0 && early && !matches!(stop.place, Place::Home(_)) {
            // Done where they were long before: they do not stand there, they go and wait
            // where the others will come.
            cut.stops[at].until = meant;
            let wait = Wish::new(
                wish.place,
                meant + walk,
                wish.from,
                Doing::Loaf,
                wish.because,
            );
            cut.then(ground, wait.least(1).free());
        }
        if cut.then(ground, wish).is_none() {
            return false;
        }
        *self = cut;
        true
    }

    fn pop(&mut self) {
        self.stops.pop();
        self.least.pop();
        self.free.pop();
        self.meant.pop();
    }

    /// Whoever is done somewhere long before they are due at the next place does not stand
    /// there waiting: they pass the time on the plaza, where others can find them.
    pub fn tidy(&mut self, ground: &dyn Ground) {
        let visiting = |doing: Doing| {
            matches!(
                doing,
                Doing::Buy | Doing::Queue | Doing::Carry | Doing::Pray | Doing::Read | Doing::Visit
            )
        };
        let mut at = 0;
        while at + 1 < self.stops.len() {
            let (stop, next) = (self.stops[at], self.stops[at + 1]);
            let meant = self.meant[at].max(stop.from + 1);
            let home = matches!(stop.place, Place::Home(_));
            if home || !visiting(stop.doing) || stop.until <= meant + 20 || stop.place == next.place
            {
                at += 1;
                continue;
            }
            self.stops[at].until = meant;
            let from = meant + ground.minutes(stop.place, Place::Plaza);
            let until = next
                .from
                .saturating_sub(ground.minutes(Place::Plaza, next.place));
            if from + 10 <= until {
                // What they are killing time for: the next thing they do, past any wait at a door.
                let because = self.stops[at + 1..]
                    .iter()
                    .map(|later| later.because)
                    .find(|why| !matches!(why, Because::Opens { .. } | Because::LockedIn { .. }))
                    .unwrap_or(stop.because);
                let idle = Stop {
                    from,
                    until,
                    place: Place::Plaza,
                    doing: Doing::Loaf,
                    with: None,
                    carrying: stop.carrying,
                    because,
                };
                self.stops.insert(at + 1, idle);
                self.least.insert(at + 1, 1);
                self.free.insert(at + 1, true);
                self.meant.insert(at + 1, until);
                at += 1;
            }
            at += 1;
        }
    }

    /// Ends the day where the night is spent. What cannot be fitted before it is dropped, last
    /// first, so that the night is always reached.
    pub fn night(mut self, ground: &dyn Ground, mut wish: Wish) -> Day {
        wish.until = DAY_MINUTES;
        wish.least = 1;
        loop {
            // Whoever comes home late goes to bed late, but goes to bed.
            let mut late = wish;
            late.from = wish.from.min(DAY_MINUTES - 1);
            if self.then(ground, late).is_some() {
                break;
            }
            if self.stops.len() == 1 {
                // The whole day in one place.
                let only = &mut self.stops[0];
                only.until = DAY_MINUTES;
                return self;
            }
            self.pop();
        }
        self
    }

    /// Cuts a stop in three: before, a stretch with something else in it, and after. The place
    /// does not change, so nobody walks. Says the place of the new stretch in the list.
    pub fn cut(&mut self, at: usize, from: u16, until: u16) -> Option<usize> {
        let stop = *self.stops.get(at)?;
        if from < stop.from || until > stop.until || from >= until {
            return None;
        }
        let (least, free) = (self.least[at], self.free[at]);
        let mut parts = Vec::with_capacity(3);
        if stop.from < from {
            parts.push(Stop {
                until: from,
                ..stop
            });
        }
        let middle = parts.len();
        parts.push(Stop {
            from,
            until,
            ..stop
        });
        if until < stop.until {
            parts.push(Stop {
                from: until,
                ..stop
            });
        }
        let count = parts.len();
        self.stops.splice(at..=at, parts);
        self.least.splice(at..=at, vec![least.min(1); count]);
        // The stretch cut out is spoken for: nobody leaves it for something else.
        let mut frees = vec![free; count];
        frees[middle] = false;
        self.free.splice(at..=at, frees);
        let ends: Vec<u16> = self.stops[at..at + count]
            .iter()
            .map(|part| part.until)
            .collect();
        self.meant.splice(at..=at, ends);
        Some(at + middle)
    }

    /// Leaves a stop for a while to be somewhere else, and comes back: before, the walk, the
    /// errand, the walk back, after. Nothing if the walks do not fit inside the stop.
    pub fn leave(&mut self, ground: &dyn Ground, at: usize, errand: Wish) -> Option<usize> {
        let stop = *self.stops.get(at)?;
        let walk = ground.minutes(stop.place, errand.place);
        if walk == 0 {
            let at = self.cut(at, errand.from, errand.until)?;
            let part = &mut self.stops[at];
            // Two places can be one step apart (two homes behind one door): it is still a move.
            part.place = errand.place;
            (part.doing, part.because) = (errand.doing, errand.because);
            (part.with, part.carrying) = (errand.with, errand.carrying);
            return Some(at);
        }
        let out = u32::from(stop.from) + u32::from(walk) + 1;
        let back = u32::from(errand.until) + u32::from(walk) + 1;
        if u32::from(errand.from) < out || back > u32::from(stop.until) {
            return None;
        }
        let (least, free) = (self.least[at], self.free[at]);
        let parts = vec![
            Stop {
                until: errand.from - walk,
                ..stop
            },
            Stop {
                from: errand.from,
                until: errand.until,
                place: errand.place,
                doing: errand.doing,
                with: errand.with,
                carrying: errand.carrying,
                because: errand.because,
            },
            Stop {
                from: errand.until + walk,
                ..stop
            },
        ];
        let ends: Vec<u16> = parts.iter().map(|part| part.until).collect();
        self.stops.splice(at..=at, parts);
        self.least.splice(at..=at, vec![least.min(1), 1, 1]);
        self.free.splice(at..=at, vec![free, false, free]);
        self.meant.splice(at..=at, ends);
        Some(at + 1)
    }
}
