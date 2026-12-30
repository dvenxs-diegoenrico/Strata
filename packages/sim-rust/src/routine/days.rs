//! The day of each kind of resident: where the game says they belong today, and at what hours.
use super::build::{Day, Wish};
use super::events::Pull;
use super::facts::{Stage, Track, Who};
use super::keepers::shop_place;
use super::plan::{Door, Plan};
use super::rules::rules;
use super::{Because, Doing, Good, Place, DAY_MINUTES};
use crate::campaign::{Activity, Area, DwellingState, HoldingKind, Post, WorkshopKind};

/// Where the game puts someone to work, for a day's purposes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Calling {
    /// Minding the place they keep.
    Keeper(Place),
    /// One of a workshop's staff, on a day they are there.
    Shop(WorkshopKind),
    Head(Post),
    Ruler,
    Sea,
    /// At a place on the land all day: field, woods, rock, pasture, shore, a building site.
    Land(Place, Doing),
    WatchDay,
    WatchNight,
    /// Helping at a stall and carrying for it.
    Porter(usize),
    /// At a kept place as one of its people.
    At(Place, Doing),
    Healer,
    /// About the plaza: a politician speaking, a spy listening, a soldier at drill.
    Plaza(Doing),
}

impl Plan<'_> {
    fn job(&self, who: &Who) -> Because {
        match who.job {
            Some(job) => Because::Job {
                track: job.track,
                rank: job.rank,
            },
            None => Because::Week(who.activity),
        }
    }

    /// A field for someone the game put on the land: their holding, else one of the town's.
    fn field(&self, who: &Who) -> Place {
        let campaign = self.town.campaign;
        if let Some(field) = campaign.field_of(who.id) {
            return Place::Field(field);
        }
        let fields: Vec<usize> = campaign
            .holdings()
            .iter()
            .enumerate()
            .filter(|(_, h)| h.kind == HoldingKind::Field && h.town == self.town.town && !h.gone)
            .map(|(at, _)| at)
            .collect();
        match fields.len() {
            0 => Place::Field(0),
            count => Place::Field(fields[who.id % count]),
        }
    }

    /// A house or a workshop going up in the town, for the hands sent to the works.
    fn site(&self, who: &Who) -> Option<Place> {
        let campaign = self.town.campaign;
        for kind in WorkshopKind::ALL {
            if let Some(raising) = campaign.raising_shop(self.town.town, kind) {
                if raising.builder == who.id || raising.helpers.contains(&who.id) {
                    return Some(Place::Works(1_000 + kind as usize));
                }
            }
        }
        let sites: Vec<usize> = campaign
            .dwellings(self.town.town)
            .iter()
            .enumerate()
            .filter(|(_, d)| matches!(d.state(self.town.day), DwellingState::Works { .. }))
            .map(|(at, _)| at)
            .collect();
        (who.area == Some(Area::Works) && !sites.is_empty())
            .then(|| Place::Works(sites[who.id % sites.len()]))
    }

    /// Whether today is a day of work for them, as the game has it: nothing pulls them out.
    pub(super) fn at_work(&self, who: &Who) -> bool {
        who.paid
            && who.stage >= Stage::Youth
            && who.able()
            && !self.today.pulls.contains_key(&who.id)
            && !(self.keepers.elder == Some(who.id) && self.pupils())
    }

    /// Whether the town has them at sea today.
    pub(super) fn at_sea(&self, who: &Who) -> bool {
        self.at_work(who) && self.calling(who).0 == Calling::Sea
    }

    /// Whether they head the fishing and are at the landing today.
    pub(super) fn heads_landing(&self, who: &Who) -> bool {
        self.at_work(who) && self.calling(who).0 == Calling::Head(Post::Sea)
    }

    fn calling(&self, who: &Who) -> (Calling, Because) {
        let job = self.job(who);
        if let Some(&place) = self.keepers.keeps.get(&who.id) {
            return (Calling::Keeper(place), Because::Keeps(place));
        }
        if let Some((kind, true)) = who.shop {
            return (Calling::Shop(kind), Because::Hired(kind));
        }
        if who.rules {
            return (Calling::Ruler, Because::Rules);
        }
        if let Some(post) = who.post {
            return (Calling::Head(post), Because::Heads(post));
        }
        if who.healer || who.track == Some(Track::Medicine) {
            return (Calling::Healer, job);
        }
        if self.town.campaign.makes_today(who.id) {
            // Building an oven or a hand mill for their own home.
            return (
                Calling::Land(self.home(who), Doing::Build),
                Because::Week(who.activity),
            );
        }
        if let Some(site) = self.site(who) {
            let because = match who.area {
                Some(Area::Works) => Because::Hands(Area::Works),
                _ => job,
            };
            return (Calling::Land(site, Doing::Build), because);
        }
        // The town's count of hands, where it sends them away from the fields.
        match who.area {
            Some(Area::Sea) => return (Calling::Sea, Because::Hands(Area::Sea)),
            Some(Area::Woods) => {
                return (
                    Calling::Land(Place::Woods, Doing::Fell),
                    Because::Hands(Area::Woods),
                )
            }
            Some(Area::Watch) => {
                let night = who.id % 2 == 1;
                let shift = if night {
                    Calling::WatchNight
                } else {
                    Calling::WatchDay
                };
                return (shift, Because::Hands(Area::Watch));
            }
            _ => {}
        }
        let stall = |plan: &Self| {
            let stalls = &plan.keepers.stalls;
            (!stalls.is_empty()).then(|| stalls[who.id % stalls.len()])
        };
        let at = |place: Place, doing: Doing, plan: &Self| {
            if plan.kept(place) {
                Calling::At(place, doing)
            } else {
                Calling::Land(plan.home(who), doing)
            }
        };
        let calling = match who.track {
            Some(Track::Trade) => match stall(self) {
                Some(keeper) => Calling::Porter(keeper),
                None => Calling::Plaza(Doing::Sell),
            },
            Some(Track::Craft) => at(Place::Smithy, Doing::Forge, self),
            Some(Track::Faith) => at(Place::Chapel, Doing::Pray, self),
            Some(Track::Herder) => Calling::Land(Place::Pasture, Doing::Herd),
            Some(Track::Fisher) => Calling::Land(Place::Shore, Doing::Fish),
            Some(Track::Forester) => Calling::Land(Place::Woods, Doing::Fell),
            Some(Track::Miner) => Calling::Land(Place::Rock, Doing::Mine),
            Some(Track::Clerk) => Calling::At(Place::Hall, Doing::Write),
            // The day the levy is gathered they go from door to door.
            Some(Track::Collector) if self.today.levy.is_some() => Calling::Plaza(Doing::Collect),
            Some(Track::Collector) => Calling::At(Place::Hall, Doing::Collect),
            Some(Track::Envoy) => Calling::At(Place::Hall, Doing::Parley),
            Some(Track::Judge) => Calling::At(Place::Hall, Doing::Judge),
            Some(Track::Mercenary) => Calling::At(Place::Hall, Doing::Guard),
            Some(Track::Politician) => Calling::Plaza(Doing::Preach),
            Some(Track::Spy) => Calling::Plaza(Doing::Loaf),
            Some(Track::Soldier) => Calling::Plaza(Doing::Drill),
            Some(Track::Sailor) => Calling::Land(Place::Dock, Doing::Sail),
            // The Sereno is the night watchman by name: the first rank of the guard.
            Some(Track::Guard) if who.rank() == 1 => Calling::WatchNight,
            Some(Track::Guard) => Calling::WatchDay,
            Some(Track::Farmer | Track::Medicine) | None => {
                Calling::Land(self.field(who), Doing::Farm)
            }
        };
        (calling, job)
    }

    /// Where people gather out of doors: the plaza, or the green of their own hamlet.
    fn green(&self, who: &Who) -> Place {
        match who.hamlet {
            0 => Place::Plaza,
            hamlet => Place::Hamlet(usize::from(hamlet) - 1),
        }
    }

    /// Where a home draws its water: the plaza's well, or the one of its hamlet.
    fn well(&self, who: &Who) -> Place {
        match who.hamlet {
            0 => Place::Well,
            hamlet => Place::Hamlet(usize::from(hamlet) - 1),
        }
    }

    /// Where the idle sit.
    fn bench(&self, who: &Who) -> Place {
        match who.hamlet {
            0 => Place::Bench,
            hamlet => Place::Hamlet(usize::from(hamlet) - 1),
        }
    }

    /// Asleep at home until it is time, then the morning meal.
    pub(super) fn rise_day(&self, who: &Who, wake: u16) -> Day {
        self.rise(who, wake)
    }

    fn rise(&self, who: &Who, wake: u16) -> Day {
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
    fn wake_for(&self, who: &Who, place: Place, at: u16) -> u16 {
        let walk = self.walk(self.home(who), place);
        let needed = at.saturating_sub(walk + rules().hours.meal);
        needed.min(self.town.frame.wake).max(120)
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

    fn retire(&self, mut day: Day, who: &Who, bed: u16) -> Day {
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
    fn labour(&self, day: &mut Day, place: Place, hours: (u16, u16), doing: Doing, why: Because) {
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
    fn end_at(&self, who: &Who, place: Place, end: u16) -> u16 {
        let walk = self.walk(self.home(who), place);
        let frame = self.town.frame;
        let home_by = frame.end + 100;
        end.min(home_by.saturating_sub(walk)).max(frame.start + 150)
    }

    pub fn day_of(&mut self, who: &Who) -> Day {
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
        if self.keepers.elder == Some(who.id) && self.pupils() {
            return self.elder_day(who);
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
    fn working_day(&mut self, who: &Who) -> Day {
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
                day = self.rise(who, frame.wake);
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
                day = self.rise(who, frame.wake.saturating_sub(20));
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
                day = self.rise(who, self.wake_for(who, place, frame.start));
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
                day = self.rise(who, frame.wake);
                let stall = Place::Stall(keeper);
                let open = self.first_open(stall);
                if open < DAY_MINUTES {
                    let early = Wish::new(Place::Granary, 0, open, Doing::Carry, why).least(5);
                    self.enter(&mut day, early);
                    let shut = self.hours(stall).last().map_or(end, |open| open.until);
                    let help = Wish::new(stall, open, end.min(shut), Doing::Carry, why)
                        .carrying(Good::Grain)
                        .with(keeper);
                    day.then(self.ground, help.least(30));
                } else {
                    let because = self.shut_because(stall);
                    let idle = Wish::new(Place::Plaza, frame.start, end, Doing::Loaf, because);
                    day.then(self.ground, idle.least(30).free());
                }
            }
            Calling::At(place, doing) => {
                day = self.rise(who, frame.wake);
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
                day = self.rise(who, frame.wake);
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
    fn carry_home(&mut self, day: &mut Day, who: &Who, place: Place, doing: Doing) {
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
    fn morning_errands(&mut self, day: &mut Day, who: &Who, leave_by: u16) {
        if self.errands.contains_key(&who.id) {
            self.run_errands(day, who, leave_by, false);
        }
    }

    /// What the week adds once the work is done.
    fn after_work(&mut self, day: &mut Day, who: &Who) {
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

    /// The keeper of a place: there while it is open, and it is open while they are there.
    fn keeper_day(&mut self, who: &Who, place: Place) -> Day {
        let frame = self.town.frame;
        let rule = rules().hours;
        let home = self.home(who);
        let why = Because::Keeps(place);
        let [noon, after] = rule.midday;
        let mut day;
        // The midday meal: at home when it is near enough, else something from a stall eaten
        // on the bench. The door is shut meanwhile. Says when they are back at their place.
        let lunch = |plan: &mut Self, day: &mut Day, from: u16| -> u16 {
            let walk = plan.walk(place, home);
            if walk * 2 + 25 <= 120 {
                let at = from + walk;
                let eat = Wish::new(home, at, at + 25, Doing::Eat, Because::Meal);
                day.then(plan.ground, eat.least(10));
                return day.after(plan.ground, place);
            }
            let stall = plan
                .keepers
                .stalls
                .iter()
                .map(|&keeper| Place::Stall(keeper))
                .find(|&stall| !plan.hours(stall).is_empty() && stall != place);
            if let Some(stall) = stall {
                let at = from + plan.walk(place, stall);
                let buy = Wish::new(stall, at, at + rule.call, Doing::Buy, Because::Meal);
                if let Door::In {
                    from: at, keeper, ..
                } = plan.enter(day, buy.least(3))
                {
                    let source = plan.goods.stock.get(&keeper).copied();
                    plan.hand(at + 1, Good::Grain, (keeper, who.id), stall, None, source);
                }
            }
            let at = day
                .after(plan.ground, Place::Bench)
                .max(from + plan.walk(place, Place::Bench));
            let eat = Wish::new(Place::Bench, at, at + 30, Doing::Eat, Because::Meal);
            day.then(plan.ground, eat.least(10).free());
            day.after(plan.ground, place)
        };
        match place {
            Place::Stall(_) => {
                // Stock from the granary as it opens, then the stall until dusk. They eat at it.
                let open = self.first_open(Place::Granary);
                let early = open.min(frame.start);
                day = self.rise(who, self.wake_for(who, Place::Granary, early));
                let until = day
                    .reach(self.ground, Place::Granary)
                    .max(open.min(frame.end))
                    + rule.stock;
                let stock = Wish::new(Place::Granary, 0, until, Doing::Carry, why);
                if let Door::In { from, keeper, .. } = self.enter(&mut day, stock.least(5)) {
                    let at = self.hand(
                        from + 2,
                        Good::Grain,
                        (keeper, who.id),
                        Place::Granary,
                        None,
                        None,
                    );
                    self.goods.stock.insert(who.id, at);
                    // A cargo of theirs sails today: it goes down to the dock before the stall opens.
                    let sailing = self
                        .today
                        .sailings
                        .iter()
                        .find(|s| s.merchant == who.id)
                        .copied();
                    if let Some(sailing) = sailing {
                        let ends = (keeper, who.id);
                        let cargo = (sailing.grain > 0).then_some(sailing.grain);
                        self.hand(from + 3, Good::Grain, ends, Place::Granary, cargo, None);
                        let at = day.after(self.ground, Place::Dock);
                        let load = Wish::new(
                            Place::Dock,
                            at,
                            at + rule.stock,
                            Doing::Carry,
                            Because::Event(sailing.event),
                        );
                        day.then(self.ground, load.carrying(Good::Grain).least(5));
                        self.goods.loaded.push(who.id);
                    }
                }
                let from = day.after(self.ground, place);
                let shut = if frame.lit { frame.set + 90 } else { frame.set };
                let sell = Wish::new(place, from, shut, Doing::Sell, why).carrying(Good::Grain);
                day.then(self.ground, sell.least(60));
            }
            Place::Granary => {
                // Open early: alms and stock go out before the working day.
                let open = frame.start.saturating_sub(rule.granary_early);
                day = self.rise(who, self.wake_for(who, place, open));
                let wish = Wish::new(place, open, noon, Doing::Keep, why);
                day.then(self.ground, wish.least(60));
                let back = lunch(self, &mut day, noon).max(after);
                let wish = Wish::new(place, back, frame.end + 30, Doing::Keep, why);
                day.then(self.ground, wish.least(30));
            }
            Place::Hall => {
                let [meal, back] = rule.hall_midday;
                day = self.rise(who, frame.wake);
                let wish = Wish::new(place, frame.start, meal, Doing::Write, why);
                day.then(self.ground, wish.least(60));
                let back = lunch(self, &mut day, meal).max(back);
                let wish = Wish::new(place, back, frame.end.max(back + 60), Doing::Write, why);
                day.then(self.ground, wish.least(30));
            }
            Place::Mill => {
                // Flour has to be ready when the bakers light the oven.
                let early = rule.bakers.saturating_sub(40);
                let open = if self.kept(Place::Bakery) {
                    early
                } else {
                    frame.start
                };
                day = self.rise(who, self.wake_for(who, place, open));
                let wish = Wish::new(place, open, noon, Doing::Mill, why);
                day.then(self.ground, wish.least(60));
                let back = lunch(self, &mut day, noon).max(after);
                let until = if open == early {
                    back + 120
                } else {
                    frame.end.max(back + 60)
                };
                let wish = Wish::new(place, back, until, Doing::Mill, why);
                day.then(self.ground, wish.least(30));
            }
            Place::Bakery => {
                // Flour from the mill, the oven before dawn, the counter all morning, then sleep.
                day = self.rise(who, self.wake_for(who, Place::Mill, rule.bakers));
                let flour = Wish::new(
                    Place::Mill,
                    rule.bakers.saturating_sub(20),
                    rule.bakers + 20,
                    Doing::Carry,
                    why,
                );
                if let Door::In { from, keeper, .. } = self.enter(&mut day, flour.least(3)) {
                    let at = self.hand(
                        from + 1,
                        Good::Flour,
                        (keeper, who.id),
                        Place::Mill,
                        None,
                        None,
                    );
                    self.goods.flour = Some(at);
                }
                let counter = (frame.wake + rule.bakery[0]).max(rule.bakers + 120);
                let from = day.after(self.ground, place).max(rule.bakers);
                let bake = Wish::new(place, from, counter, Doing::Bake, why).carrying(Good::Flour);
                day.then(self.ground, bake.least(60));
                let sell = Wish::new(
                    place,
                    counter,
                    rule.bakery[1].max(counter + 120),
                    Doing::Sell,
                    why,
                );
                day.then(self.ground, sell.least(60));
                let nap = Wish::new(home, 0, frame.end, Doing::Sleep, why).free();
                let from = day.after(self.ground, home);
                day.then(self.ground, Wish { from, ..nap }.least(30));
            }
            Place::Brewery => {
                day = self.rise(who, frame.wake);
                let wish = Wish::new(place, frame.start, noon, Doing::Brew, why);
                day.then(self.ground, wish.least(60));
                let back = lunch(self, &mut day, noon).max(after);
                // Open into the evening: that is when people come.
                let wish = Wish::new(
                    place,
                    back,
                    (frame.set + 60).max(back + 60),
                    Doing::Brew,
                    why,
                );
                day.then(self.ground, wish.least(30));
            }
            Place::School => {
                let [from, until] = rule.school;
                day = self.rise(who, self.wake_for(who, place, from - 20));
                let wish = Wish::new(place, from - 20, until, Doing::Teach, why);
                day.then(self.ground, wish.least(60));
                lunch(self, &mut day, until);
            }
            Place::Chapel => {
                // The bell and a service at dawn, the door open all day, vespers at dusk.
                let dawn = frame.rise.max(frame.wake);
                day = self.rise(who, self.wake_for(who, place, dawn));
                let wish = Wish::new(place, dawn, dawn + rule.service, Doing::Preach, why);
                day.then(self.ground, wish.least(10));
                let wish = Wish::new(place, dawn + rule.service, noon, Doing::Keep, why);
                day.then(self.ground, wish.least(30));
                let back = lunch(self, &mut day, noon).max(after);
                let dusk = frame.set.saturating_sub(rule.service).max(back + 60);
                let wish = Wish::new(place, back, dusk, Doing::Keep, why);
                day.then(self.ground, wish.least(30));
                let wish = Wish::new(place, dusk, dusk + rule.service, Doing::Preach, why);
                day.then(self.ground, wish.least(10));
            }
            _ => {
                // Library, smithy, bank: the working day with the midday meal away.
                let doing = match place {
                    Place::Smithy => Doing::Forge,
                    Place::Bank => Doing::Lend,
                    _ => Doing::Keep,
                };
                day = self.rise(who, frame.wake);
                let wish = Wish::new(place, frame.start, noon, doing, why);
                day.then(self.ground, wish.least(60));
                let back = lunch(self, &mut day, noon).max(after);
                let wish = Wish::new(place, back, frame.end.max(back + 60), doing, why);
                day.then(self.ground, wish.least(30));
            }
        }
        day
    }

    /// Out before dawn, the catch landed in the middle of the morning, nets in the afternoon.
    fn sea_day(&mut self, who: &Who, why: Because) -> Day {
        let frame = self.town.frame;
        let rule = rules().hours;
        let landing = rule.landing;
        let out = if self.open_season() {
            rule.boats
                .max(frame.rise.saturating_sub(rule.boats_before_dawn))
        } else {
            // A closed season: little, near and late.
            frame.rise + 30
        };
        let mut day = self.rise(who, self.wake_for(who, Place::Shore, out));
        let boat = Wish::new(Place::Shore, out.saturating_sub(15), out, Doing::Carry, why);
        day.then(self.ground, boat.least(5));
        let fishing = Wish::new(
            Place::Sea,
            out,
            landing.saturating_sub(self.walk(Place::Sea, Place::Dock)),
            Doing::Fish,
            why,
        );
        day.then(self.ground, fishing.least(60));
        let land = Wish::new(
            Place::Dock,
            landing,
            landing + rule.landed,
            Doing::Carry,
            why,
        )
        .carrying(Good::Fish);
        if let Some((from, _)) = day.then(self.ground, land.least(10)) {
            let part = self.goods.parts.get(&who.id).copied().unwrap_or(0);
            match self.keepers.dock {
                Some(head) if head != who.id && part > 0 => {
                    // Staggered along the quay, each boat in turn.
                    let minute = from + 2 + (who.id % 20) as u16;
                    let at = self.hand(
                        minute.min(landing + rule.landed - 2),
                        Good::Fish,
                        (who.id, head),
                        Place::Dock,
                        Some(part),
                        None,
                    );
                    self.goods.landed.push(at);
                }
                _ => {}
            }
        }
        let until = self.end_at(who, Place::Shore, frame.end);
        let [noon, after] = rule.midday;
        let eat = Wish::new(
            Place::Shore,
            noon.max(landing + rule.landed),
            after,
            Doing::Eat,
            Because::Meal,
        );
        day.then(self.ground, eat.least(10));
        let nets = Wish::new(Place::Shore, after, until, Doing::Fish, why);
        day.then(self.ground, nets.least(30));
        day
    }

    /// The night watch: on the round from dusk to dawn, asleep by day.
    fn night_watch(&mut self, who: &Who, why: Because) -> Day {
        let frame = self.town.frame;
        let rule = rules().hours;
        let home = self.home(who);
        let mut day = Day::at(Place::Rounds, Doing::Guard, why);
        let back = frame.rise + self.walk(Place::Rounds, home);
        let eat = Wish::new(home, back, back + rule.meal, Doing::Eat, Because::Meal);
        day.then(self.ground, eat.least(10));
        let sleep = Wish::new(
            home,
            back + rule.meal,
            frame.end.saturating_sub(60),
            Doing::Sleep,
            why,
        );
        day.then(self.ground, sleep.least(120));
        let supper = Wish::new(
            home,
            frame.end.saturating_sub(60),
            frame.set,
            Doing::Eat,
            Because::Meal,
        );
        day.then(self.ground, supper.least(10).free());
        let round = Wish::new(
            Place::Rounds,
            frame.set + 30,
            DAY_MINUTES,
            Doing::Guard,
            why,
        );
        day.night(self.ground, round)
    }

    /// A week of one's own: rest, the bench, people, books, a quarrel.
    fn own_day(&mut self, who: &Who, wake: u16) -> Day {
        let frame = self.town.frame;
        let rule = rules().hours;
        let home = self.home(who);
        let week = Because::Week(who.activity);
        let [noon, after] = rule.midday;
        let mut day = self.rise(who, wake);
        // The home's errands fall to whoever has the day to themselves.
        let out = wake + rule.meal;
        if let Some(good) = self.run_errands(&mut day, who, noon, false) {
            let back = day.after(self.ground, home);
            let drop = Wish::new(home, back, back + 15, Doing::Carry, Because::Meal).carrying(good);
            day.then(self.ground, drop.least(5));
        }
        let morning = day.after(self.ground, home).max(out);
        let old = who.stage == Stage::Elder;
        let (green, bench, well) = (self.green(who), self.bench(who), self.well(who));
        let (place, doing) = match who.activity {
            Activity::Loaf => (bench, Doing::Loaf),
            Activity::Socialize | Activity::Help => (green, Doing::Talk),
            Activity::Quarrel => (green, Doing::Quarrel),
            Activity::Study | Activity::Learn => (Place::Library, Doing::Read),
            Activity::Spend => (green, Doing::Buy),
            Activity::Pray => (Place::Chapel, Doing::Pray),
            Activity::Chore => (Place::Well, Doing::Fetch),
            _ if old => (bench, Doing::Rest),
            _ => (home, Doing::Rest),
        };
        let leisure = (morning + 20).min(noon.saturating_sub(30));
        match place {
            Place::Library => self.study(&mut day, who, leisure, frame.end.saturating_sub(60)),
            Place::Chapel => {
                let wish = Wish::new(place, leisure, noon, doing, week)
                    .least(20)
                    .free();
                let door = self.enter(&mut day, wish);
                if let Door::Shut(_) | Door::Late = door {
                    let shut = matches!(door, Door::Shut(_)) && self.kept(place);
                    let because = if shut { self.shut_because(place) } else { week };
                    let wish = Wish::new(home, leisure, noon, doing, because).free();
                    day.then(self.ground, wish.least(20));
                }
            }
            Place::Well => {
                // Water first, then the day is theirs.
                let fetch = Wish::new(well, leisure, leisure + 15, Doing::Fetch, week);
                day.then(self.ground, fetch.least(5));
                let back = day.after(self.ground, home);
                let pour = Wish::new(home, back, noon, Doing::Rest, week).carrying(Good::Water);
                day.then(self.ground, pour.least(10).free());
            }
            _ => {
                let wish = Wish::new(place, leisure, noon, doing, week)
                    .least(20)
                    .free();
                day.then(self.ground, wish);
            }
        }
        // The midday meal at home, a rest, and the afternoon out again.
        let back = day.after(self.ground, home).max(noon);
        let eat = Wish::new(home, back, back + 40, Doing::Eat, Because::Meal);
        day.then(self.ground, eat.least(10));
        if old || who.activity == Activity::Rest {
            let [from, until] = rule.nap;
            let nap = Wish::new(home, from.max(back + 40), until, Doing::Sleep, week);
            day.then(self.ground, nap.least(20));
        }
        let again = day.after(self.ground, bench).max(after + 60);
        let until = frame.end.max(again + 30);
        let afternoon = match who.activity {
            Activity::Study | Activity::Learn | Activity::Pray | Activity::Chore => None,
            // A week of rest is not a week indoors: one in two takes the air on the plaza.
            Activity::Rest if !old && who.id.is_multiple_of(2) => Some((home, Doing::Rest)),
            Activity::Rest if !old => Some((green, Doing::Loaf)),
            Activity::Loaf => Some((green, Doing::Loaf)),
            _ => Some((bench, Doing::Rest)),
        };
        match afternoon {
            Some((place, doing)) => {
                let wish = Wish::new(place, again, until, doing, week).least(20).free();
                day.then(self.ground, wish);
            }
            None => {
                let from = day.after(self.ground, home);
                let wish = Wish::new(home, from, until, Doing::Rest, week)
                    .least(20)
                    .free();
                day.then(self.ground, wish);
            }
        }
        self.after_work(&mut day, who);
        self.retire(day, who, frame.bed)
    }

    /// To the library while it is open; early readers wait, and whoever is inside when the
    /// keeper goes for the midday meal stays in. Without one, with whoever in town reads.
    fn study(&mut self, day: &mut Day, who: &Who, from: u16, until: u16) {
        let week = Because::Week(who.activity);
        let home = self.home(who);
        let wish = Wish::new(Place::Library, from, until, Doing::Read, week).least(30);
        let because = match self.enter(day, wish) {
            Door::In { .. } => return,
            Door::Shut(_) => self.shut_because(Place::Library),
            _ => week,
        };
        // Before there is a library, learning is from an elder who reads: on the bench, or at home.
        let elder = self.keepers.elder.filter(|&elder| elder != who.id);
        let noon = rules().hours.midday[0];
        let from = from.max(rules().hours.school[0]);
        match elder {
            Some(elder) => {
                let wish = Wish::new(Place::Bench, from, noon, Doing::Learn, because).with(elder);
                day.then(self.ground, wish.least(20));
            }
            None => {
                let wish = Wish::new(home, from, noon, Doing::Read, because).free();
                day.then(self.ground, wish.least(20));
            }
        }
    }

    /// Whether anybody in town learns from the elder on the bench today.
    fn pupils(&self) -> bool {
        let library = self.kept(Place::Library);
        self.town.who.iter().any(|who| {
            let learns = matches!(who.activity, Activity::Learn | Activity::Study);
            learns && who.able() && !who.paid && (who.stage <= Stage::Youth || !library)
        })
    }

    /// Before the town has a school: the eldest reader teaches letters on the plaza's bench.
    fn elder_day(&mut self, who: &Who) -> Day {
        let frame = self.town.frame;
        let rule = rules().hours;
        let home = self.home(who);
        let week = Because::Week(who.activity);
        let [noon, after] = rule.midday;
        let from = rule.school[0].saturating_sub(10);
        let mut day = self.rise(who, self.wake_for(who, Place::Bench, from));
        let teach = Wish::new(Place::Bench, from, noon, Doing::Teach, week);
        day.then(self.ground, teach.least(30));
        let back = day.after(self.ground, home).max(noon);
        let eat = Wish::new(home, back, back + 40, Doing::Eat, Because::Meal);
        day.then(self.ground, eat.least(10));
        let rest = Wish::new(
            home,
            back + 40,
            frame.end.max(after + 60),
            Doing::Rest,
            week,
        );
        day.then(self.ground, rest.least(20).free());
        self.retire(day, who, frame.bed)
    }

    /// Children, and the young in a week that is not work: school, play, chores, a parent's work.
    fn child_day(&mut self, who: &Who) -> Day {
        let frame = self.town.frame;
        let rule = rules().hours;
        let home = self.home(who);
        let week = Because::Week(who.activity);
        let [noon, after] = rule.midday;
        let bed = frame.bed.saturating_sub(rule.child_bed).max(frame.end + 90);
        let mut day = self.rise(who, frame.wake + 20);
        let out = frame.wake + 20 + rule.meal;
        let dusk = frame.set.saturating_sub(20).min(bed.saturating_sub(100));
        let (green, bench, well) = (self.green(who), self.bench(who), self.well(who));
        match who.activity {
            Activity::Learn | Activity::Study => {
                let [from, until] = rule.school;
                let lesson = Wish::new(Place::School, from, until, Doing::Learn, week).least(30);
                match self.enter(&mut day, lesson) {
                    Door::In { .. } => {}
                    door => {
                        let because = match door {
                            Door::Shut(_) => self.shut_because(Place::School),
                            _ => week,
                        };
                        // No school, or its door shut: letters from whoever reads.
                        match self.keepers.elder.filter(|&elder| elder != who.id) {
                            Some(elder) => {
                                let wish = Wish::new(
                                    Place::Bench,
                                    from.max(out + 20),
                                    noon,
                                    Doing::Learn,
                                    because,
                                )
                                .with(elder);
                                day.then(self.ground, wish.least(20));
                            }
                            None => {
                                let wish = Wish::new(home, out, noon, Doing::Learn, because).free();
                                day.then(self.ground, wish.least(20));
                            }
                        }
                    }
                }
                let back = day.after(self.ground, home).max(noon);
                let eat = Wish::new(home, back, back + 40, Doing::Eat, Because::Meal);
                day.then(self.ground, eat.least(10));
                let play = Wish::new(green, after + 60, dusk, Doing::Play, week).free();
                day.then(self.ground, play.least(20));
            }
            Activity::Chore => {
                // Weeks at a parent's work are spent where that parent is; the rest, at the well.
                let parent = who
                    .week
                    .filter(|week| week.at_work)
                    .and_then(|_| self.town.world.trade_at_home(who.id))
                    .and_then(|(parent, _)| self.town.get(parent))
                    .filter(|parent| parent.paid && parent.able());
                let along = parent.and_then(|parent| {
                    let stops = &self.days.get(&parent.id)?.stops;
                    let work = stops.iter().max_by_key(|stop| {
                        let away =
                            stop.place != Place::Home(parent.home) && stop.place != Place::Sea;
                        (away, stop.until - stop.from)
                    })?;
                    (work.place != Place::Home(parent.home) && work.place != Place::Sea)
                        .then_some((parent.id, *work))
                });
                match along {
                    Some((parent, work)) => {
                        let wish = Wish::new(
                            work.place,
                            work.from.max(out),
                            work.until.min(dusk),
                            Doing::Learn,
                            Because::With(parent),
                        );
                        day.then(self.ground, wish.with(parent).least(30));
                    }
                    None => {
                        if let Some(good) = self.run_errands(&mut day, who, noon, false) {
                            let back = day.after(self.ground, home);
                            let drop =
                                Wish::new(home, back, back + 15, Doing::Carry, Because::Meal);
                            day.then(self.ground, drop.carrying(good).least(5));
                        }
                        let from = day.after(self.ground, well).max(out);
                        let fetch = Wish::new(well, from, from + 15, Doing::Fetch, week);
                        day.then(self.ground, fetch.least(5));
                        let back = day.after(self.ground, home);
                        let chores = Wish::new(home, back, noon + 40, Doing::Cook, week)
                            .carrying(Good::Water);
                        day.then(self.ground, chores.least(10).free());
                        let play = Wish::new(green, after + 60, dusk, Doing::Play, week).free();
                        day.then(self.ground, play.least(20));
                    }
                }
            }
            _ => {
                // Play, and the other weeks a child can have: errands first, then the plaza.
                if let Some(good) = self.run_errands(&mut day, who, noon, false) {
                    let back = day.after(self.ground, home);
                    let drop = Wish::new(home, back, back + 15, Doing::Carry, Because::Meal);
                    day.then(self.ground, drop.carrying(good).least(5));
                }
                let (place, doing) = match who.activity {
                    Activity::Play => (green, Doing::Play),
                    Activity::Pray => (home, Doing::Pray),
                    Activity::Rest => (home, Doing::Rest),
                    Activity::Loaf => (bench, Doing::Loaf),
                    _ => (green, Doing::Talk),
                };
                let from = day.after(self.ground, place).max(out + 30);
                let wish = Wish::new(place, from, noon, doing, week).least(15).free();
                day.then(self.ground, wish);
                let back = day.after(self.ground, home).max(noon);
                let eat = Wish::new(home, back, back + 40, Doing::Eat, Because::Meal);
                day.then(self.ground, eat.least(10));
                let again = Wish::new(place, after + 30, dusk, doing, week)
                    .least(20)
                    .free();
                day.then(self.ground, again);
            }
        }
        self.retire(day, who, bed)
    }

    /// The smallest: at home, up late, a nap after the midday meal, early to bed. A baby's day is
    /// replaced by that of whoever carries them, once it is known.
    fn small_day(&mut self, who: &Who) -> Day {
        let frame = self.town.frame;
        let rule = rules().hours;
        let home = self.home(who);
        let week = Because::Week(who.activity);
        let [noon, _] = rule.midday;
        let [nap, up] = rule.nap;
        let bed = frame.bed.saturating_sub(rule.small_bed).max(frame.end + 30);
        let mut day = self.rise(who, frame.wake + rule.late_wake);
        let play = Wish::new(
            home,
            frame.wake + rule.late_wake + rule.meal,
            noon,
            Doing::Play,
            week,
        );
        day.then(self.ground, play.least(10).free());
        let eat = Wish::new(home, noon, nap, Doing::Eat, Because::Meal);
        day.then(self.ground, eat.least(10));
        let sleep = Wish::new(home, nap, up, Doing::Sleep, Because::Night);
        day.then(self.ground, sleep.least(20));
        let play = Wish::new(home, up, bed.saturating_sub(40), Doing::Play, week);
        day.then(self.ground, play.least(10).free());
        self.retire(day, who, bed)
    }
}
