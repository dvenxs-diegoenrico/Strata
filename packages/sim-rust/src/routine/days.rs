//! The day of each resident: what the game says of them today decides which day they get.
use super::build::{Day, Wish};
use super::calling::Calling;
use super::events::Pull;
use super::facts::{Stage, Who};
use super::keepers::shop_place;
use super::plan::{Door, Plan};
use super::rules::rules;
use super::{Because, Doing, Good, Place, DAY_MINUTES};
use crate::campaign::{Activity, Post, WorkshopKind};

impl Plan<'_> {
    pub(super) fn green(&self, who: &Who) -> Place {
        match who.hamlet {
            0 => Place::Plaza,
            hamlet => Place::Hamlet(usize::from(hamlet) - 1),
        }
    }

    /// Where a home draws its water: the plaza's well, or the one of its hamlet.
    pub(super) fn well(&self, who: &Who) -> Place {
        match who.hamlet {
            0 => Place::Well,
            hamlet => Place::Hamlet(usize::from(hamlet) - 1),
        }
    }

    /// Where the idle sit.
    pub(super) fn bench(&self, who: &Who) -> Place {
        match who.hamlet {
            0 => Place::Bench,
            hamlet => Place::Hamlet(usize::from(hamlet) - 1),
        }
    }

    /// Asleep at home until it is time, then the morning meal.
    pub(super) fn rise_day(&self, who: &Who, wake: u16) -> Day {
        self.rise(who, wake)
    }

    pub(super) fn rise(&self, who: &Who, wake: u16) -> Day {
        let home = self.home(who);
        let mut day = Day::at(home, Doing::Sleep, Because::Night);
        let meal = rules().hours.meal;
        day.then(
            self.ground,
            Wish::new(home, wake, wake + meal, Doing::Eat, Because::Meal).least(10),
        );
        day
    }

    /// When someone has to wake to be at a place at an hour, the walk counted.
    pub(super) fn wake_for(&self, who: &Who, place: Place, at: u16) -> u16 {
        let walk = self.walk(self.home(who), place);
        let needed = at.saturating_sub(walk + rules().hours.meal);
        needed.min(self.town.frame.wake).max(120)
    }

    /// The same for a working day like any other: nobody is up long before dawn for it, so
    /// whoever lives far comes late.
    pub(super) fn up_for(&self, who: &Who, place: Place, at: u16) -> u16 {
        let frame = self.town.frame;
        let earliest = frame.rise.saturating_sub(120).min(frame.wake);
        self.wake_for(who, place, at).max(earliest)
    }

    /// Home, supper, the evening and bed.
    pub(super) fn close(&self, day: Day, who: &Who, bed: u16) -> Day {
        self.retire(day, who, bed)
    }

    /// The day of whoever keeps a place, for the days something calls them away from it.
    pub(super) fn keeper_day_of(&mut self, who: &Who) -> Day {
        match self.keepers.keeps.get(&who.id).copied() {
            Some(place) => self.keeper_day(who, place),
            None => self.rise(who, self.town.frame.wake),
        }
    }

    pub(super) fn retire(&self, mut day: Day, who: &Who, bed: u16) -> Day {
        let home = self.home(who);
        let rule = rules().hours;
        let back = day.after(self.ground, home);
        if u32::from(back) + u32::from(rule.supper) + 10 < u32::from(bed) {
            let supper = Wish::new(home, back, back + rule.supper, Doing::Eat, Because::Meal);
            day.then(self.ground, supper.least(10));
            let evening = Wish::new(home, back + rule.supper, bed, Doing::Rest, Because::Night);
            day.then(self.ground, evening.least(1).free());
        }
        // Whoever comes home too late for supper goes straight to bed.
        let night = Wish::new(
            home,
            back.min(DAY_MINUTES - 1),
            DAY_MINUTES,
            Doing::Sleep,
            Because::Night,
        );
        let fits = u32::from(back) + u32::from(rule.supper) + 10 < u32::from(bed);
        let night = if fits {
            Wish { from: bed, ..night }
        } else {
            night
        };
        day.night(self.ground, night)
    }

    /// A stretch of work at a place, with the midday meal eaten there.
    pub(super) fn labour(
        &self,
        day: &mut Day,
        place: Place,
        hours: (u16, u16),
        doing: Doing,
        why: Because,
    ) {
        let [noon, after] = rules().hours.midday;
        let (from, until) = hours;
        let eat = noon + 30;
        if from + 60 < noon && eat + 30 < until {
            day.then(
                self.ground,
                Wish::new(place, from, noon, doing, why).least(30),
            );
            day.then(
                self.ground,
                Wish::new(place, noon, eat, Doing::Eat, Because::Meal).least(10),
            );
            day.then(
                self.ground,
                Wish::new(place, eat, until, doing, why).least(20),
            );
            let _ = after;
        } else {
            day.then(
                self.ground,
                Wish::new(place, from, until, doing, why).least(30),
            );
        }
    }

    /// When work at a place ends so that home is reached while there is still an evening.
    pub(super) fn end_at(&self, who: &Who, place: Place, end: u16) -> u16 {
        let walk = self.walk(self.home(who), place);
        let frame = self.town.frame;
        let home_by = frame.end + 100;
        end.min(home_by.saturating_sub(walk)).max(frame.start + 150)
    }

    pub fn day_of(&mut self, who: &Who) -> Day {
        let mut day = self.usual_day(who);
        self.keep_the_day(&mut day, who);
        day
    }

    fn usual_day(&mut self, who: &Who) -> Day {
        let frame = self.town.frame;
        let home = self.home(who);
        if let Some(illness) = who.ill {
            // In bed all day.
            let mut day = Day::at(home, Doing::Ail, Because::Ill(illness));
            day.stops[0].until = DAY_MINUTES;
            return day;
        }
        if who.stage <= Stage::Small {
            // Minded at home; a baby's day becomes that of whoever carries them, once known.
            return self.small_day(who);
        }
        match self.today.pulls.get(&who.id).copied() {
            Some(Pull::Burial(at)) => return self.burial_day(who, at),
            Some(Pull::Birth(at, mother)) => return self.birth_day(who, at, mother),
            Some(Pull::Wedding(at)) => return self.wedding_day(who, at),
            Some(Pull::Crowd) => return self.crowd_day(who),
            None => {}
        }
        if let Some(dead) = who.mourns {
            return self.vigil(who, dead);
        }
        if let Some(trip) = self.road_trip(who.id) {
            return self.road_day(who, trip);
        }
        if self.keepers.elder == Some(who.id) && self.pupils() {
            return self.elder_day(who);
        }
        if let Some(owner) = who.works_for {
            return self.owed_day(who, owner);
        }
        match who.stage {
            Stage::Baby | Stage::Small => self.small_day(who),
            Stage::Child => self.child_day(who),
            Stage::Youth if !who.paid => self.child_day(who),
            _ if who.paid => self.working_day(who),
            _ => self.own_day(who, frame.wake + rules().hours.late_wake),
        }
    }

    /// The day of someone the game pays this week: their work, and what the week adds to it.
    pub(super) fn working_day(&mut self, who: &Who) -> Day {
        let frame = self.town.frame;
        let rule = rules().hours;
        let home = self.home(who);
        let (calling, why) = self.calling(who);
        // The old do half a day.
        let end = if who.stage == Stage::Elder {
            rule.midday[0]
        } else {
            frame.end
        };
        let mut day;
        match calling {
            Calling::Keeper(place) => day = self.keeper_day(who, place),
            Calling::Shop(kind) => {
                let place = shop_place(kind);
                let doing = match kind {
                    WorkshopKind::Mill => Doing::Mill,
                    WorkshopKind::Bakery => Doing::Bake,
                    WorkshopKind::Brewery => Doing::Brew,
                };
                // The bakers are at the oven long before dawn, and done by noon.
                let hours = match kind {
                    WorkshopKind::Bakery => (rule.bakers, rule.bakery[1]),
                    _ if frame.engines && who.id % 2 == 1 => (rule.shift[1], rule.shift[2]),
                    _ if frame.engines => (rule.shift[0], rule.shift[1]),
                    _ => (frame.start, end),
                };
                day = self.rise(who, self.wake_for(who, place, hours.0));
                self.morning_errands(
                    &mut day,
                    who,
                    hours.0.saturating_sub(self.walk(home, place)),
                );
                self.labour(&mut day, place, hours, doing, why);
            }
            Calling::Ruler => {
                day = self.rise(who, self.up_for(who, Place::Hall, frame.start));
                let [noon, _] = rule.midday;
                let [meal, after] = rule.hall_midday;
                let hall = Wish::new(Place::Hall, frame.start, noon, Doing::Govern, why);
                day.then(self.ground, hall.least(30));
                // Seen by everybody at noon.
                let seen = Wish::new(Place::Plaza, noon, meal, Doing::Talk, why).free();
                day.then(self.ground, seen.least(10));
                let eat = Wish::new(home, meal, after, Doing::Eat, Because::Meal);
                day.then(self.ground, eat.least(10));
                let hall = Wish::new(Place::Hall, after, end.max(after + 30), Doing::Govern, why);
                day.then(self.ground, hall.least(20));
            }
            Calling::Head(post) => {
                // The day's orders at the hall, then out with their people.
                day = self.rise(who, self.up_for(who, Place::Hall, frame.start - 20));
                let orders = Wish::new(
                    Place::Hall,
                    frame.start - 20,
                    frame.start + 10,
                    Doing::Govern,
                    why,
                );
                day.then(self.ground, orders.least(5));
                let (place, doing) = match post {
                    Post::Fields => (self.field(who), Doing::Farm),
                    Post::Sea => (Place::Dock, Doing::Fish),
                    Post::Woods => (Place::Woods, Doing::Fell),
                    Post::Works => (self.site(who).unwrap_or(Place::Hall), Doing::Build),
                    Post::Watch => (Place::Rounds, Doing::Guard),
                    Post::Treasury => (Place::Hall, Doing::Write),
                };
                let until = self.end_at(who, place, end);
                self.labour(&mut day, place, (frame.start + 10, until), doing, why);
            }
            Calling::Sea => day = self.sea_day(who, why),
            Calling::Land(place, doing) => {
                let until = self.end_at(who, place, end);
                day = self.rise(who, self.up_for(who, place, frame.start));
                let leave = frame.start.saturating_sub(self.walk(home, place));
                self.morning_errands(&mut day, who, leave);
                self.labour(&mut day, place, (frame.start, until), doing, why);
                self.carry_home(&mut day, who, place, doing);
            }
            Calling::WatchDay => {
                day = self.rise(who, frame.rise.saturating_sub(rule.meal + 15));
                let round = (frame.rise, frame.set);
                self.labour(&mut day, Place::Rounds, round, Doing::Guard, why);
            }
            Calling::WatchNight => return self.night_watch(who, why),
            Calling::Porter(keeper) => {
                // To the granary with the stallholder, then at the stall, then a second load.
                day = self.rise(who, self.up_for(who, Place::Granary, frame.start));
                let stall = Place::Stall(keeper);
                let open = self.first_open(stall);
                if open < DAY_MINUTES {
                    let early = Wish::new(Place::Granary, 0, open, Doing::Carry, why).least(5);
                    self.enter(&mut day, early);
                    let shut = self.hours(stall).last().map_or(end, |open| open.until);
                    let help = Wish::new(stall, open, end.min(shut), Doing::Carry, why)
                        .carrying(Good::Grain)
                        .with(keeper);
                    if day.then(self.ground, help.least(30)).is_some() {
                        // While the keeper is away from the stall (down at the landing for
                        // fish) they mind it alone.
                        for pair in self.hours(stall).windows(2) {
                            let at = day.stops.len() - 1;
                            let stop = day.stops[at];
                            let from = pair[0].until.max(stop.from);
                            let until = pair[1].from.min(stop.until);
                            if let Some(alone) = day.cut(at, from, until) {
                                day.stops[alone].with = None;
                            }
                        }
                    }
                } else {
                    let because = self.shut_because(stall);
                    let idle = Wish::new(Place::Plaza, frame.start, end, Doing::Loaf, because);
                    day.then(self.ground, idle.least(30).free());
                }
            }
            Calling::At(place, doing) => {
                day = self.rise(who, self.up_for(who, place, frame.start));
                self.morning_errands(
                    &mut day,
                    who,
                    frame.start.saturating_sub(self.walk(home, place)),
                );
                let wish = Wish::new(place, frame.start, end, doing, why).least(30);
                let door = self.enter(&mut day, wish);
                if let Door::Shut(_) | Door::Late = door {
                    // The place is shut today: they do what they can at their own door.
                    let because = match door {
                        Door::Shut(_) => self.shut_because(place),
                        _ => why,
                    };
                    let wish = Wish::new(home, frame.start, end, doing, because).free();
                    day.then(self.ground, wish.least(30));
                }
            }
            Calling::Healer => {
                // Mornings are for calling on the ill (laid when their days are known);
                // afternoons at their own door.
                day = self.rise(who, frame.wake);
                let [noon, after] = rule.midday;
                let round = Wish::new(home, frame.start, noon, Doing::Heal, why).free();
                day.then(self.ground, round.least(20));
                let eat = Wish::new(home, noon, after, Doing::Eat, Because::Meal);
                day.then(self.ground, eat.least(10));
                let door = Wish::new(home, after, end.max(after + 30), Doing::Heal, why);
                day.then(self.ground, door.least(20));
            }
            Calling::Plaza(doing) => {
                day = self.rise(who, self.up_for(who, Place::Plaza, frame.start));
                if doing == Doing::Collect {
                    // Out all day; the doors they knock at are laid once everybody's day is known.
                    let round = Wish::new(Place::Plaza, frame.start, end, doing, why).free();
                    day.then(self.ground, round.least(30));
                } else if doing == Doing::Drill {
                    let drill = Wish::new(Place::Plaza, frame.rise, frame.rise + 90, doing, why);
                    day.then(self.ground, drill.least(20));
                    self.labour(
                        &mut day,
                        Place::Rounds,
                        (frame.rise + 90, end),
                        Doing::Guard,
                        why,
                    );
                } else {
                    self.labour(&mut day, Place::Plaza, (frame.start, end), doing, why);
                }
            }
        }
        self.after_work(&mut day, who);
        self.retire(day, who, frame.bed)
    }

    /// Whatever the land gave goes home on the last walk; in harvest months, grain to the granary.
    pub(super) fn carry_home(&mut self, day: &mut Day, who: &Who, place: Place, doing: Doing) {
        let rule = rules().hours;
        let home = self.home(who);
        let good = match doing {
            Doing::Fell => Good::Firewood,
            Doing::Herd => Good::Milk,
            Doing::Farm => {
                let reaped = self
                    .town
                    .campaign
                    .food_report(self.town.town)
                    .is_some_and(|report| report.harvest > 0);
                if !reaped || !matches!(place, Place::Field(_)) {
                    return;
                }
                // The sacks go to the granary while it is open, else home till morning.
                let from = day.after(self.ground, Place::Granary);
                let wish = Wish::new(
                    Place::Granary,
                    from,
                    from + rule.call,
                    Doing::Carry,
                    self.job(who),
                )
                .carrying(Good::Grain)
                .least(5);
                self.enter(day, wish);
                return;
            }
            _ => return,
        };
        let back = day.after(self.ground, home);
        let wish = Wish::new(home, back, back + 10, Doing::Carry, self.job(who)).carrying(good);
        day.then(self.ground, wish.least(5));
    }

    /// Errands on the way to work, when they fit before it.
    pub(super) fn morning_errands(&mut self, day: &mut Day, who: &Who, leave_by: u16) {
        if self.errands.contains_key(&who.id) {
            self.run_errands(day, who, leave_by, false);
        }
    }

    /// What the week adds once the work is done.
    pub(super) fn after_work(&mut self, day: &mut Day, who: &Who) {
        let rule = rules().hours;
        let frame = self.town.frame;
        let home = self.home(who);
        // Errands that did not fit before work, while the stalls are still open.
        if self.errands.contains_key(&who.id) && day.place() != home {
            let ran = self
                .handovers
                .iter()
                .any(|handover| handover.to == who.id && handover.good == Good::Grain);
            if !ran {
                self.run_errands(day, who, frame.bed.saturating_sub(90), true);
            }
        }
        let week = Because::Week(who.activity);
        match who.activity {
            Activity::Spend => {
                // A treat at the brewery when it is open, else at a stall.
                let place = [Place::Brewery]
                    .into_iter()
                    .chain(
                        self.keepers
                            .stalls
                            .iter()
                            .map(|&keeper| Place::Stall(keeper)),
                    )
                    .find(|&place| !self.hours(place).is_empty());
                if let Some(place) = place {
                    let from = day.after(self.ground, place);
                    let wish =
                        Wish::new(place, from, from + rule.visit, Doing::Buy, week).least(10);
                    if let Door::In { from, keeper, .. } = self.enter(day, wish) {
                        let spent = who.week.filter(|_| who.turn).map_or(0, |week| week.coins);
                        if spent > 0 {
                            // Their coin, counted by the game on their day of the week.
                            let coins = u32::try_from(spent).unwrap_or(u32::MAX);
                            let ends = (who.id, keeper);
                            self.hand(from + 1, Good::Coin, ends, place, Some(coins), None);
                        }
                    }
                }
            }
            Activity::Pray => {
                // Vespers, where there is a chapel open; else a prayer at home.
                let from = day
                    .after(self.ground, Place::Chapel)
                    .max(frame.set.saturating_sub(rule.service));
                let wish = Wish::new(Place::Chapel, from, from + rule.service, Doing::Pray, week);
                let door = self.enter(day, wish.least(10));
                if let Door::Shut(_) | Door::Late = door {
                    let shut = matches!(door, Door::Shut(_)) && self.kept(Place::Chapel);
                    let because = if shut {
                        self.shut_because(Place::Chapel)
                    } else {
                        week
                    };
                    let from = day.after(self.ground, home);
                    let wish = Wish::new(home, from, from + rule.service / 2, Doing::Pray, because);
                    day.then(self.ground, wish.least(5));
                }
            }
            _ => {}
        }
    }
}
