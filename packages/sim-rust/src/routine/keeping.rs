//! Days at a post: the keeper of a place, the boats, the night watch.
use super::build::{Day, Wish};
use super::facts::Who;
use super::plan::{Door, Plan};
use super::rules::rules;
use super::{Because, Doing, Good, Place, DAY_MINUTES};

impl Plan<'_> {
    pub(super) fn keeper_day(&mut self, who: &Who, place: Place) -> Day {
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
            if plan.walk(place, Place::Bench) * 2 + rule.call + 30 > rule.lunch_away {
                // Home and the plaza are both too far for a meal: they eat at their post, as
                // the stallholders do, and nobody finds the door shut.
                let eat = Wish::new(place, from, from + 30, Doing::Eat, Because::Meal);
                day.then(plan.ground, eat.least(10));
                return from + 30;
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
                // No stall is set up in the middle of the night, stock or no stock.
                let from = day
                    .after(self.ground, place)
                    .max(frame.start.saturating_sub(60));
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
                day = self.rise(who, self.up_for(who, place, frame.start));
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
                day = self.rise(who, self.up_for(who, place, frame.start));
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
                day = self.rise(who, self.up_for(who, place, frame.start));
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
    pub(super) fn sea_day(&mut self, who: &Who, why: Because) -> Day {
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
        let part = self.goods.parts.get(&who.id).copied().unwrap_or(0);
        let land = Wish::new(
            Place::Dock,
            landing,
            landing + rule.landed,
            Doing::Carry,
            why,
        );
        // Fish in hand only for a boat that landed some.
        let land = if part > 0 {
            land.carrying(Good::Fish)
        } else {
            land
        };
        if let Some((from, _)) = day.then(self.ground, land.least(10)) {
            match self.keepers.dock {
                // (Where the catch has owners each boat keeps its own, to eat and to sell.)
                Some(head) if head != who.id && part > 0 && !self.goods.owned => {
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
        if self.fish_to_the_stalls(&mut day, who, why) {
            // They eat on the plaza, then back to the nets if the day still has room for it;
            // else home from there, with the afternoon their own.
            let at = day.after(self.ground, Place::Bench).max(noon);
            let eat = Wish::new(Place::Bench, at, at + 30, Doing::Eat, Because::Meal);
            day.then(self.ground, eat.least(10));
            let back = day.after(self.ground, Place::Shore);
            if u32::from(back) + 90 <= u32::from(until) {
                let nets = Wish::new(Place::Shore, back, until, Doing::Fish, why);
                day.then(self.ground, nets.least(30));
            } else {
                let home = self.home(who);
                let from = day.after(self.ground, home);
                let rest = Wish::new(home, from, frame.end, Doing::Rest, why);
                day.then(self.ground, rest.least(20).free());
            }
            return day;
        }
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
    pub(super) fn night_watch(&mut self, who: &Who, why: Because) -> Day {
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
}
