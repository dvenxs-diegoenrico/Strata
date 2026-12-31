//! A child who was judged is at the hall with whoever judged them. Laid after everything two people
//! do together, so that nothing pulls either of them away.
use super::build::{Day, Wish};
use super::meet::receives;
use super::plan::Plan;
use super::rules::rules;
use super::{Because, Doing, Ground, Place, Stop};

/// A case of a child judged today.
#[derive(Debug, Clone, Copy)]
pub(super) struct Judged {
    /// The event of the sentence.
    pub event: usize,
    pub child: usize,
    /// `None` when nobody could judge it.
    pub judge: Option<usize>,
}

/// Minutes between one time tried and the next.
const STEP: usize = 5;

impl Plan<'_> {
    /// Whoever judged and the child at the hall together when both can be there; else the child
    /// alone, and never in the company of somebody who had no part in it.
    pub(super) fn judged(&mut self) {
        for case in self.today.judged.clone() {
            let judge = case.judge.filter(|&judge| {
                let who = self.town.get(judge);
                who.is_some_and(|who| who.able())
            });
            if !judge.is_some_and(|judge| self.before(case, judge)) {
                self.answers(case);
            }
        }
    }

    /// Every time of the day the hall is open for as long as it takes.
    fn times_at_the_hall(&self) -> Vec<Wish> {
        let len = rules().hours.visit;
        let mut times = Vec::new();
        for open in self.hours(Place::Hall) {
            let last = open.until.saturating_sub(len);
            times.extend((open.from + 30..last).step_by(STEP));
        }
        let wish = |from| Wish::new(Place::Hall, from, from + len, Doing::Answer, Because::Rules);
        times.into_iter().map(wish).collect()
    }

    /// Whether the hall can call them away from their work: no door is open only because of them.
    fn can_be_called(&self, child: usize) -> bool {
        !self.keepers.keeps.contains_key(&child)
    }

    fn before(&mut self, case: Judged, judge: usize) -> bool {
        let (Some(child), Some(other)) = (self.days.get(&case.child), self.days.get(&judge)) else {
            return false;
        };
        let part = |time: Wish, doing: Doing, with: usize| Wish {
            doing,
            because: Because::Event(case.event),
            with: Some(with),
            ..time
        };
        let both = self.times_at_the_hall().into_iter().find_map(|time| {
            let called = self.can_be_called(case.child);
            let child = at_the_hall(self.ground, child, called, part(time, Doing::Judge, judge))?;
            let hears = part(time, Doing::Hear, case.child);
            let other = at_the_hall(self.ground, other, false, hears)?;
            Some((child, other))
        });
        let Some((child, other)) = both else {
            return false;
        };
        self.days.insert(case.child, child);
        self.days.insert(judge, other);
        true
    }

    fn answers(&mut self, case: Judged) {
        let Some(child) = self.days.get(&case.child) else {
            return;
        };
        let because = Because::Event(case.event);
        let called = self.can_be_called(case.child);
        let mut times = self.times_at_the_hall().into_iter();
        let day = times
            .find_map(|time| at_the_hall(self.ground, child, called, Wish { because, ..time }));
        if let Some(day) = day {
            self.days.insert(case.child, day);
        }
    }
}

/// The day of somebody with this in it: where they were at the hall already and with nobody, out
/// of time that is their own or, for whoever is called there, out of what gives way to it. `None`
/// when it does not fit.
fn at_the_hall(ground: &dyn Ground, day: &Day, called: bool, wish: Wish) -> Option<Day> {
    (0..day.stops.len()).find_map(|at| {
        let stop = day.stops[at];
        // (Another case of the same day is not written over.)
        let there = stop.place == wish.place && !matches!(stop.because, Because::Event(_));
        let mut day = day.clone();
        if there && stop.with.is_none() && receives(&stop) {
            let at = day.cut(at, wish.from, wish.until)?;
            let part = &mut day.stops[at];
            (part.doing, part.because, part.with) = (wish.doing, wish.because, wish.with);
        } else if day.free[at] || called && gives_way(&stop) {
            day.leave(ground, at, wish)?;
        } else {
            return None;
        }
        Some(day)
    })
}

/// Whether a child can be called away from a stop: only from the work or the chores of an ordinary
/// day, done alone. Said by what does give way, so that a sickbed, a bier, a burial, a feast, a week
/// owed or anything new that fills a day does not.
fn gives_way(stop: &Stop) -> bool {
    let ordinary = matches!(
        stop.because,
        Because::Job { .. } | Because::Hands(_) | Because::Hired(_) | Because::Week(_)
    );
    // Whoever is alone at a stall is minding it.
    let minds = matches!(stop.place, Place::Stall(_));
    ordinary && !minds && stop.with.is_none() && receives(stop)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::campaign::{Activity, Condition};

    #[test]
    fn only_ordinary_work_done_alone_gives_way() {
        let stop = |because| Stop {
            from: 480,
            until: 720,
            place: Place::Field(0),
            doing: Doing::Farm,
            with: None,
            carrying: None,
            because,
        };
        let work = stop(Because::Week(Activity::Work));
        assert!(gives_way(&work));
        assert!(gives_way(&stop(Because::Job { track: 0, rank: 1 })));
        for because in [
            Because::Ill(Condition::Fever),
            Because::Mourns(3),
            Because::Tends(3),
            Because::MakesUp(3),
            Because::Keeps(Place::Hall),
            // A burial, a wedding, a crowd or a day of remembrance.
            Because::Event(3),
            Because::Meal,
        ] {
            assert!(!gives_way(&stop(because)), "{because:?}");
        }
        for other in [
            Stop {
                with: Some(3),
                ..work
            },
            Stop {
                place: Place::Stall(3),
                ..work
            },
            Stop {
                place: Place::Sea,
                ..work
            },
            Stop {
                doing: Doing::Sleep,
                ..work
            },
        ] {
            assert!(!gives_way(&other), "{other:?}");
        }
    }
}
