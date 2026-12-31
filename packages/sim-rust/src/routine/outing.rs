//! Room in a day for going out for food, past one free stretch: whoever is short of bread goes on
//! through the midday meal there is not at home, and whoever works leaves a little early and
//! passes by on the way home, or gets away for a while.
//!
//! The game says that they worked and went out too: `survival` counts only part of the day of
//! whoever has a wage. So work gives way here, but never a place whose door is open because they
//! are there, a boat at sea, a stretch somebody counts on them for, nor a meal or a rest that
//! holds something that changes hands.
use std::collections::BTreeMap;

use super::build::{Day, Wish};
use super::meet::Meet;
use super::plan::Plan;
use super::rules::rules;
use super::{Because, Doing, Good, Place, Stop};

/// What somebody gives up to go out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Spare {
    /// Time of their own, and the meal or the nap in the middle of it.
    Own,
    /// A while of their work.
    Work,
}

/// Leaving one stop, being out from one minute to another, and joining the day again at a later
/// stop (or at the same one): what lies between the two is let go.
#[derive(Debug, Clone, Copy)]
pub(super) struct Outing {
    pub leaves: usize,
    pub joins: usize,
    pub from: u16,
    pub until: u16,
}

/// When others count on each person being where they are: with them, by their own day.
pub(super) type Company = BTreeMap<usize, Vec<(u16, u16)>>;

/// Work somebody can get away from for a while. Not the minding of a place (`Because::Keeps`),
/// nor a stall whose keeper is down at the landing: whoever helps there is alone at it then.
fn work(stop: &Stop) -> bool {
    let theirs = matches!(
        stop.because,
        Because::Job { .. }
            | Because::Hands(_)
            | Because::Heads(_)
            | Because::Rules
            | Because::Hired(_)
    ) || matches!(stop.because, Because::Week(week) if week.works());
    let out_of_reach = matches!(stop.place, Place::Sea | Place::Road { .. } | Place::Away(_));
    let alone = matches!(stop.place, Place::Stall(_)) && stop.with.is_none();
    theirs && !out_of_reach && !alone && !matches!(stop.doing, Doing::Sleep | Doing::Eat)
}

impl Day {
    /// What can be skipped between leaving and joining the day again: a meal, a nap, idle time.
    /// Not the sleep of whoever was up all night.
    fn skips(&self, at: usize) -> bool {
        let stop = &self.stops[at];
        let nap = stop.doing == Doing::Sleep && stop.until - stop.from <= rules().hours.nap_most;
        let idle = self.free[at] || nap || stop.doing == Doing::Eat;
        idle && stop.with.is_none() && stop.carrying.is_none()
    }

    /// Whether a stop gives way, and how much of it has to be left before.
    fn gives(&self, at: usize, spare: Spare) -> Option<u16> {
        let stop = &self.stops[at];
        match spare {
            Spare::Own => (self.free[at] && stop.with.is_none()).then_some(1),
            Spare::Work => work(stop).then_some(rules().hours.fend_worked),
        }
    }

    /// Lays an outing down. `walks` are the way there and the way on.
    fn go(&mut self, outing: Outing, walks: (u16, u16), errand: Wish) -> usize {
        let (first, last) = (self.stops[outing.leaves], self.stops[outing.joins]);
        let same = outing.leaves == outing.joins;
        let frees = [self.free[outing.leaves], false, self.free[outing.joins]];
        let parts = [
            Stop {
                until: outing.from - walks.0,
                ..first
            },
            Stop {
                from: outing.from,
                until: outing.until,
                place: errand.place,
                doing: errand.doing,
                with: errand.with,
                carrying: errand.carrying,
                because: errand.because,
            },
            Stop {
                from: outing.until + walks.1,
                // What they had in their hands at work did not come along.
                carrying: last.carrying.filter(|_| !same || walks.1 == 0),
                ..last
            },
        ];
        let range = outing.leaves..=outing.joins;
        self.stops.splice(range.clone(), parts);
        self.free.splice(range.clone(), frees);
        self.least.splice(range.clone(), [1; 3]);
        self.meant.splice(range, parts.map(|part| part.until));
        outing.leaves + 1
    }
}

impl Plan<'_> {
    /// Whom each resident's day is counted on by, as the days stand now.
    pub(super) fn company(&self) -> Company {
        let mut company = Company::new();
        for stop in self.days.values().flat_map(|day| &day.stops) {
            if let Some(with) = stop.with {
                company
                    .entry(with)
                    .or_default()
                    .push((stop.from, stop.until));
            }
        }
        company
    }

    /// The best time to be at a place between two minutes, for at least and at most so long.
    pub(super) fn outing(
        &self,
        id: usize,
        spare: Spare,
        (place, within): (Place, (u16, u16)),
        [least, most]: [u16; 2],
        company: &Company,
    ) -> Option<Outing> {
        let day = self.days.get(&id)?;
        let mut engaged: Vec<(u16, u16)> = company.get(&id).cloned().unwrap_or_default();
        let theirs = self.handovers.iter();
        let theirs = theirs.filter(|hand| hand.from == id || hand.to == id);
        engaged.extend(theirs.map(|hand| (hand.minute, hand.minute + 1)));
        let wild = matches!(place, Place::Woods | Place::Shore);
        let longest = most * rules().hours.fend_longer;
        let mut best: Option<((i32, u16, i32), Outing)> = None;
        for leaves in 0..day.stops.len() {
            let Some(keep) = day.gives(leaves, spare) else {
                continue;
            };
            let first = &day.stops[leaves];
            let there = self.ground.minutes(first.place, place);
            let earliest = (first.from + keep + there).max(within.0);
            for joins in leaves..day.stops.len() {
                if joins > leaves + 1 && !day.skips(joins - 1) {
                    break;
                }
                let last = &day.stops[joins];
                let on = self.ground.minutes(place, last.place);
                // Nobody walks back to stand at a door, on either side of it.
                if matches!(last.doing, Doing::Locked | Doing::Wait) {
                    continue;
                }
                // Nobody goes into the wild with a load from elsewhere on their back, nor asks
                // for bread with milk or a sack of the harvest in their arms: firewood at most.
                let load = last.carrying.filter(|_| joins > leaves && there > 0);
                if load.is_some_and(|load| wild || load != Good::Firewood) {
                    continue;
                }
                let gives = joins == leaves || day.gives(joins, spare).is_some();
                // The next thing never begins before it did; it begins later only if it gives way.
                let soonest = if joins == leaves {
                    0
                } else {
                    last.from.saturating_sub(on)
                };
                let latest = if gives {
                    last.until.saturating_sub(on + 1)
                } else {
                    soonest
                };
                let latest = latest.min(within.1);
                if soonest > latest {
                    continue;
                }
                let until = earliest.saturating_add(most).clamp(soonest, latest);
                // Nor do they stay on where they were to pass the time: they go when that ends,
                // if it means a somewhat longer while out.
                let ends = first.until + there;
                let from = earliest.max(until.saturating_sub(most).min(ends));
                if from > ends || until < from + least || until - from > longest {
                    continue;
                }
                let (gone, back) = (from - there, until + on);
                if engaged.iter().any(|&(a, b)| a < back && gone < b) {
                    continue;
                }
                let joined = (joins - leaves) as i32;
                let score = match spare {
                    // The longest stay, and the day that changes least.
                    Spare::Own => (0, until - from, -joined),
                    // The least walking for it, which is on the way home where that passes by,
                    // and as late as can be: the work comes first.
                    Spare::Work => {
                        let straight = self.ground.minutes(first.place, last.place);
                        let astray = (there + on).saturating_sub(straight);
                        (
                            -i32::from(astray),
                            until - from,
                            2 * leaves as i32 + joined.min(1),
                        )
                    }
                };
                if best.is_none_or(|(other, _)| score > other) {
                    let outing = Outing {
                        leaves,
                        joins,
                        from,
                        until,
                    };
                    best = Some((score, outing));
                }
            }
        }
        best.map(|(_, outing)| outing)
    }

    /// Sends them out as found. Says the place of the outing in their day.
    pub(super) fn go_out(&mut self, id: usize, outing: Outing, mut errand: Wish) -> Option<usize> {
        let day = self.days.get_mut(&id)?;
        let last = day.stops[outing.joins];
        let there = self
            .ground
            .minutes(day.stops[outing.leaves].place, errand.place);
        let on = self.ground.minutes(errand.place, last.place);
        if outing.joins > outing.leaves && there > 0 {
            // The day's load goes with them on their way home.
            errand.carrying = last.carrying;
        }
        Some(day.go(outing, (there, on), errand))
    }

    /// `meet` for whoever has no free time that reaches the other: out of the day of the first
    /// as [`Plan::outing`] finds it. Says when and where.
    pub(super) fn call_by(
        &mut self,
        (a, b): (usize, usize),
        meet: Meet,
        spare: Spare,
        company: &Company,
    ) -> Option<(u16, Place)> {
        // Whoever moved today into the very home that gave has nobody to call on.
        if a == b {
            return None;
        }
        let stops = self.days.get(&b)?.stops.clone();
        let found = stops.iter().enumerate().find_map(|(at, there)| {
            if !super::meet::receives(there) || there.with.is_some() {
                return None;
            }
            let within = ((there.from + 20).max(meet.after), there.until - 1);
            let target = (there.place, within);
            let outing = self.outing(a, spare, target, [meet.len; 2], company)?;
            let shut =
                self.kept(there.place) && !self.open_for(there.place, outing.from, outing.until);
            (!shut).then_some((at, there.place, outing))
        });
        let (at, place, outing) = found?;
        let (from, until) = (outing.from, outing.until);
        let errand = Wish::new(place, from, until, meet.doing.0, meet.because.0).with(b);
        self.go_out(a, outing, errand)?;
        self.receive(b, (at, from, until), a, meet);
        Some((from, place))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::campaign::{CampaignOptions, Difficulty};
    use crate::demo_world::World;
    use crate::routine::{facts::Town, ground::Paces};

    #[test]
    fn a_stall_is_left_only_to_its_keeper() {
        let helps = Stop {
            from: 480,
            until: 900,
            place: Place::Stall(7),
            doing: Doing::Carry,
            with: Some(7),
            carrying: Some(Good::Grain),
            because: Because::Job { track: 0, rank: 1 },
        };
        assert!(work(&helps), "the keeper is there");
        let alone = Stop {
            with: None,
            ..helps
        };
        assert!(!work(&alone), "the keeper is down at the landing");
    }

    #[test]
    fn nobody_calls_on_themselves() {
        // A home gives to somebody who joins it that same evening and heads it now.
        let world =
            World::new_seeded_campaign(5, 1_100, Difficulty::Historical, CampaignOptions::GAME);
        let town = Town::of(&world, world.campaign().expect("a campaign"), 0);
        let mut plan = Plan::of(&town, &Paces);
        for who in &town.who {
            let day = plan.day_of(who);
            plan.days.insert(who.id, day);
        }
        let company = Company::new();
        for who in &town.who {
            let because = Because::Week(who.activity);
            let meet = Meet {
                doing: (Doing::Beg, Doing::Give),
                because: (because, because),
                len: 20,
                after: 0,
                carrying: None,
            };
            for spare in [Spare::Own, Spare::Work] {
                let met = plan.call_by((who.id, who.id), meet, spare, &company);
                assert_eq!(met, None, "{} on {spare:?}", who.id);
            }
        }
    }
}
