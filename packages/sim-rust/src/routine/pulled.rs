//! Days the chronicle bends: a burial, a birth, a wedding, a crowd on the plaza, a death at home.
use super::build::{Day, Wish};
use super::facts::{Stage, Who};
use super::plan::Plan;
use super::rules::rules;
use super::{Because, Doing, Place, DAY_MINUTES};
use crate::campaign::DayPart;

impl Plan<'_> {
    /// Weddings are held on the plaza, before everybody: the priest comes out to it.
    pub(super) fn wedding_place(&self) -> Place {
        Place::Plaza
    }

    /// The day of a burial for those the game names at it.
    pub fn burial_day(&mut self, who: &Who, at: usize) -> Day {
        let rule = rules().hours;
        let frame = self.town.frame;
        let burial = self.today.burials[at].clone();
        let why = Because::Event(burial.event);
        let [from, until] = rule.burial;
        let home = self.home(who);
        if burial.priest == Some(who.id) && !burial.cast.contains(&who.id) {
            // The priest leaves the chapel for the grave, and its door is shut meanwhile.
            let mut day = self.keeper_day_of(who);
            let words = Wish::new(Place::Graveyard, from, until, Doing::Preach, why);
            if let Some(at) = day.stops.iter().position(|stop| {
                stop.place == Place::Chapel && stop.from < from && until < stop.until
            }) {
                day.leave(self.ground, at, words);
            }
            return self.retire_day(day, who);
        }
        // The body lies where it died: at home, or on its bier in the plaza after a disaster.
        let unburied = self
            .town
            .campaign
            .casualties()
            .iter()
            .any(|casualty| casualty.person == burial.dead && casualty.town == self.town.town);
        let wake_place = if unburied {
            Place::Bier(burial.dead)
        } else {
            let dead_home = self
                .town
                .campaign
                .life(burial.dead)
                .map(|life| life.household);
            dead_home.map_or(home, Place::Home)
        };
        let mut day = self.rise_day(who, frame.wake);
        let gather = from.saturating_sub(self.walk(wake_place, Place::Graveyard) + 40);
        let wake = Wish::new(
            wake_place,
            gather,
            from,
            Doing::Grieve,
            Because::Mourns(burial.dead),
        );
        day.then(self.ground, wake.least(10));
        let grave = Wish::new(Place::Graveyard, from, until, Doing::Bury, why);
        day.then(self.ground, grave.least(10));
        let back = day.after(self.ground, home);
        let after = Wish::new(
            home,
            back,
            frame.end,
            Doing::Grieve,
            Because::Mourns(burial.dead),
        );
        day.then(self.ground, after.least(10).free());
        self.retire_day(day, who)
    }

    /// The day a child is born: the mother keeps to the house, and so does her home.
    pub fn birth_day(&mut self, who: &Who, at: usize, mother: bool) -> Day {
        let frame = self.town.frame;
        let birth = self.today.births[at];
        let why = Because::Event(birth.event);
        let home = self.home(who);
        let mut day = self.rise_day(who, frame.wake);
        let doing = if mother {
            Doing::Rest
        } else {
            Doing::Celebrate
        };
        let stay = Wish::new(home, frame.wake + rules().hours.meal, frame.end, doing, why);
        day.then(self.ground, stay.least(10).free());
        self.retire_day(day, who)
    }

    /// The day two people marry: together at the chapel, or the plaza where there is none.
    pub fn wedding_day(&mut self, who: &Who, at: usize) -> Day {
        let rule = rules().hours;
        let frame = self.town.frame;
        let wedding = self.today.weddings[at];
        let why = Because::Event(wedding.event);
        let [from, until] = rule.gathering;
        if wedding.priest == Some(who.id) && !wedding.pair.contains(&who.id) {
            // The priest leaves the chapel to marry them on the plaza; its door is shut meanwhile.
            let mut day = self.keeper_day_of(who);
            let words = Wish::new(self.wedding_place(), from, until, Doing::Preach, why);
            if let Some(at) = day.stops.iter().position(|stop| {
                stop.place == Place::Chapel && stop.from < from && until < stop.until
            }) {
                day.leave(self.ground, at, words);
            }
            return self.retire_day(day, who);
        }
        let other = wedding.pair[usize::from(wedding.pair[0] == who.id)];
        // Whoever marries from a sickbed is not on the plaza.
        let up = self
            .town
            .get(other)
            .is_some_and(|other| other.ill.is_none());
        let home = self.home(who);
        let place = self.wedding_place();
        let mut day = self.rise_day(who, frame.wake);
        let ready = Wish::new(home, frame.wake + rule.meal, from, Doing::Rest, why);
        day.then(self.ground, ready.least(10).free());
        let mut vows = Wish::new(place, from, until, Doing::Celebrate, why);
        vows.with = up.then_some(other);
        day.then(self.ground, vows.least(10));
        let back = day.after(self.ground, home);
        let feast = Wish::new(home, back, frame.end, Doing::Celebrate, why);
        day.then(self.ground, feast.least(10).free());
        self.retire_day(day, who)
    }

    /// In the plaza with the others, the day of a protest, a riot or a rising.
    pub fn crowd_day(&mut self, who: &Who) -> Day {
        let frame = self.town.frame;
        let crowd = self.today.crowd.clone().expect("a crowd today");
        let why = Because::Event(crowd.event);
        let [from, until] = rules().hours.crowd;
        let doing = if crowd.rising {
            Doing::Rise
        } else {
            Doing::Protest
        };
        let mut day = self.rise_day(who, frame.wake);
        let stand = Wish::new(Place::Plaza, from, until, doing, why);
        day.then(self.ground, stand.least(30));
        self.retire_day(day, who)
    }

    /// The first days after a death: those of the home keep to it, or stand by the body.
    pub fn vigil(&mut self, who: &Who, dead: usize) -> Day {
        let frame = self.town.frame;
        let why = Because::Mourns(dead);
        let home = self.home(who);
        let [noon, after] = rules().hours.midday;
        let on_bier = self
            .town
            .campaign
            .unburied(self.town.town)
            .any(|casualty| casualty.person == dead);
        let mut day = self.rise_day(who, frame.wake);
        if on_bier && who.stage >= Stage::Youth {
            let stand = Wish::new(Place::Bier(dead), frame.start, noon, Doing::Grieve, why);
            day.then(self.ground, stand.least(20));
            let eat = Wish::new(
                home,
                noon + self.walk(Place::Bier(dead), home),
                after + 30,
                Doing::Eat,
                Because::Meal,
            );
            day.then(self.ground, eat.least(10));
        }
        let from = day
            .after(self.ground, home)
            .max(frame.wake + rules().hours.meal);
        let keep = Wish::new(home, from, frame.end, Doing::Grieve, why);
        day.then(self.ground, keep.least(10).free());
        self.retire_day(day, who)
    }

    /// A day ends at home, at the hour of their age.
    /// On a day the town keeps, whoever has a part in it leaves what they are at and comes: to
    /// the graves while it is mourned, to the plaza once it is a feast.
    pub(super) fn keep_the_day(&self, day: &mut Day, who: &Who) {
        let Some(kept) = &self.today.kept else {
            return;
        };
        let Some(&part) = kept.parts.get(&who.id) else {
            return;
        };
        if who.ill.is_some() || who.stage <= Stage::Small || self.today.pulls.contains_key(&who.id)
        {
            return;
        }
        let [from, until] = rules().hours.remembrance;
        let place = if kept.feast {
            Place::Plaza
        } else {
            Place::Graveyard
        };
        let doing = if kept.leader == Some(who.id) {
            Doing::Recount
        } else if kept.feast {
            Doing::Celebrate
        } else if part == DayPart::Mourns {
            Doing::Grieve
        } else {
            Doing::Remember
        };
        let wish = Wish::new(place, from, until, doing, Because::Event(kept.event));
        // Not whoever is with somebody then, nor whoever is in bed.
        let busy = |stop: &super::Stop| {
            stop.until > from
                && stop.from < until
                && (stop.with.is_some() || stop.doing == Doing::Ail)
        };
        // Nor whoever spends the night at a post: their day does not end at home.
        let home = self.home(who);
        let at_home = |stop: Option<&super::Stop>| stop.is_some_and(|stop| stop.place == home);
        if day.stops.iter().any(busy) || !at_home(day.stops.first()) || !at_home(day.stops.last()) {
            return;
        }
        // The rest of the day is let go: from the gathering they go home.
        if day.turn_to(self.ground, wish.least(30)) {
            *day = self.retire_day(day.clone(), who);
        }
    }

    pub(super) fn retire_day(&self, day: Day, who: &Who) -> Day {
        let frame = self.town.frame;
        let rule = rules().hours;
        let bed = match who.stage {
            Stage::Baby | Stage::Small => frame.bed.saturating_sub(rule.small_bed),
            Stage::Child => frame.bed.saturating_sub(rule.child_bed),
            _ => frame.bed,
        };
        self.close(day, who, bed.max(frame.end + 30).min(DAY_MINUTES - 30))
    }
}
