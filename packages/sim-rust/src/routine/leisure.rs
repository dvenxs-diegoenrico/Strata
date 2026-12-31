//! Days that are not work: a week of one's own, books, the old, children and the smallest.
use super::build::{Day, Wish};
use super::facts::{Stage, Who};
use super::plan::{Door, Plan};
use super::rules::rules;
use super::{Because, Doing, Good, Place};
use crate::campaign::Activity;

impl Plan<'_> {
    pub(super) fn own_day(&mut self, who: &Who, wake: u16) -> Day {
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
    pub(super) fn study(&mut self, day: &mut Day, who: &Who, from: u16, until: u16) {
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
    pub(super) fn pupils(&self) -> bool {
        let library = self.kept(Place::Library);
        self.town.who.iter().any(|who| {
            let learns = matches!(who.activity, Activity::Learn | Activity::Study);
            learns && who.able() && !who.paid && (who.stage <= Stage::Youth || !library)
        })
    }

    /// Before the town has a school: the eldest reader teaches letters on the plaza's bench.
    pub(super) fn elder_day(&mut self, who: &Who) -> Day {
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

    /// A week of work owed for a theft: the morning goes in the chores of the owner's home, as at
    /// their own in a week of chores. Then they eat at home and the rest of the day is theirs.
    pub(super) fn owed_day(&mut self, who: &Who, owner: usize) -> Day {
        let frame = self.town.frame;
        let rule = rules().hours;
        let bed = frame.bed.saturating_sub(rule.child_bed).max(frame.end + 90);
        let home = self.home(who);
        let green = self.green(who);
        let week = Because::Week(who.activity);
        let [noon, after] = rule.midday;
        let out = frame.wake + 20 + rule.meal;
        let dusk = frame.set.saturating_sub(20).min(bed.saturating_sub(100));
        let mut day = self.rise(who, frame.wake + 20);
        let owner_home = self.town.get(owner).map(|owner| self.home(owner));
        if let Some(place) = owner_home {
            let why = Because::MakesUp(owner);
            let work = Wish::new(place, out, noon, Doing::Cook, why);
            day.then(self.ground, work.least(30));
        }
        let back = day.after(self.ground, home).max(noon);
        let eat = Wish::new(home, back, back + 40, Doing::Eat, Because::Meal);
        day.then(self.ground, eat.least(10));
        let play = Wish::new(green, after + 60, dusk, Doing::Play, week).free();
        day.then(self.ground, play.least(20));
        self.retire(day, who, bed)
    }

    /// Children, and the young in a week that is not work: school, play, chores, a parent's work.
    pub(super) fn child_day(&mut self, who: &Who) -> Day {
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
                    // Where the parent works, not where an event of the day takes them.
                    let work = stops.iter().filter(|stop| {
                        !matches!(stop.because, Because::Event(_) | Because::Mourns(_))
                    });
                    // (No child goes along to sea, nor out of town.)
                    let reach = |place: Place| {
                        let out = matches!(place, Place::Sea | Place::Road { .. } | Place::Away(_));
                        place != Place::Home(parent.home) && !out
                    };
                    let work =
                        work.max_by_key(|stop| (reach(stop.place), stop.until - stop.from))?;
                    reach(work.place).then_some((parent.id, *work))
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
    pub(super) fn small_day(&mut self, who: &Who) -> Day {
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
