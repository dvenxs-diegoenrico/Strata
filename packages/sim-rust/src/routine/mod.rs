//! The living day: what every resident does today, hour by hour, and what sets it off.
//!
//! Read-only, like `stories`: a pure function of the world as it stands this morning. It keeps no
//! state, has no save flag, throws no dice of the simulation and writes nothing back, so a game
//! where every day is planned has the same `state_digest` as one where none is
//! (`tests/routine.rs`). The simulation decides a person's week (one of thirteen activities), their
//! trade, their home, who is ill and who has died; this module only chooses the hour, and which
//! real person meets which.
//!
//! **Truth rule.** A plan may choose the hour, and which real resident handed which part of a real
//! total to which other. It never contradicts the simulation and never invents a total, a motive
//! or an event: every [`Because`] points at something the world really holds. Being locked in or
//! made to wait changes nothing in the game.
//!
//! **Shape.** A day is a list of [`Stop`]s in order, from minute 0 to minute 1440. A person is at
//! `place` from `from` until `until`; the gap before the next stop is the walk there. The first
//! stop starts at 0 and the last ends at 1440, and both are where that person spends the night,
//! so one day joins the next. A place with a keeper is open only while its keeper is there
//! ([`Opening`]); goods pass from one named person to another at a place and a minute
//! ([`Handover`]), and each handover can name the one it came from, back to its source.
//!
//! Timings live in `data/people/routines.json`.

use crate::campaign::{Activity, Area, Condition, Post, WorkshopKind};
use crate::demo_world::World;

mod rules;

/// Minutes in a day: a stop runs from 0 up to this.
pub const DAY_MINUTES: u16 = 1_440;

/// Somewhere a resident can be. Places are of the person's own town unless they say otherwise.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
pub enum Place {
    /// The house of this household: their own, or the one they visit.
    Home(usize),
    /// One of the town's fields, counted from 0. With property on it is the field's holding.
    Field(usize),
    /// The water's edge: nets, lines, boats pulled up.
    Shore,
    /// Where boats and ships tie up.
    Dock,
    /// Out on the water in a boat.
    Sea,
    Woods,
    /// The quarry or the mine.
    Rock,
    Pasture,
    /// The town hall: ruler, council, clerks, judges, the treasury.
    Hall,
    /// The open plaza in front of the hall.
    Plaza,
    Well,
    Bench,
    /// The stall this person sets up on the plaza. It exists only while they keep one.
    Stall(usize),
    /// The town's grain store: the market's grain and the pósito.
    Granary,
    Library,
    School,
    Chapel,
    Smithy,
    Mill,
    Bakery,
    Brewery,
    Bank,
    /// A building site of the town, by the number the scene gives it.
    Works(usize),
    /// Beside the body of this person, until the burial.
    Bier(usize),
    Graveyard,
    /// The round of the watch: about the plaza and along the streets.
    Rounds,
    /// One of the town's hamlets, counted from 0: its well and its green.
    Hamlet(usize),
    /// On the road between two towns.
    Road {
        from: usize,
        to: usize,
    },
    /// In another town, as its guest.
    Away(usize),
}

/// What someone is doing at a stop. The view picks the gesture; the panel reads [`Doing::name`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
pub enum Doing {
    Sleep,
    /// Getting up, or getting ready for bed.
    Wake,
    Eat,
    Cook,
    /// To the well and back.
    Fetch,
    /// Taking something from one place to another.
    Carry,
    Farm,
    Fish,
    Sail,
    Herd,
    Fell,
    Mine,
    /// Working at the trade of the craft guild.
    Forge,
    Build,
    Mill,
    Bake,
    Brew,
    /// Minding the place they keep: it is open because they are there.
    Keep,
    Sell,
    Buy,
    Teach,
    Learn,
    Read,
    /// At a desk with the town's papers.
    Write,
    Judge,
    Govern,
    /// Collecting the levy from door to door.
    Collect,
    /// On watch.
    Guard,
    Drill,
    /// Carrying the town's word to another.
    Parley,
    Heal,
    /// Looking after someone ill of their own home.
    Nurse,
    Pray,
    Preach,
    Play,
    Talk,
    Quarrel,
    Visit,
    Comfort,
    Court,
    /// Passing on something heard.
    Tell,
    /// Crossing the street not to meet someone.
    Avoid,
    Rest,
    Loaf,
    /// In bed, ill.
    Ail,
    Grieve,
    Bury,
    Celebrate,
    Protest,
    Rise,
    /// At a shut door, until its keeper comes.
    Wait,
    /// Inside a place whose keeper left and shut the door.
    Locked,
    /// In the line for the town's alms.
    Queue,
    /// On the way between towns.
    Travel,
    Lend,
    /// Asking for what is owed.
    Dun,
}

/// A thing that can be carried or change hands. Only things the simulation keeps a real total of,
/// or that a real weekly activity fetches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
pub enum Good {
    Water,
    Grain,
    Flour,
    Bread,
    Beer,
    Fish,
    Firewood,
    Timber,
    Milk,
    Meat,
    Coin,
    /// A book or a paper, where the town writes.
    Book,
}

/// Why a door is shut today.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
pub enum Shut {
    /// Its keeper is ill.
    Ill,
    /// Its keeper died, and nobody has taken the place yet.
    Died,
    /// Its keeper is mourning one of their own.
    Mourning,
    /// Its keeper is away from the town.
    Away,
    /// Nobody keeps it.
    Nobody,
    /// The town has forbidden or closed it.
    Closed,
}

/// Why someone is where they are. Every variant names something the world holds: the click panel
/// says it in words ([`Because::told`]), and a test checks that what it points at exists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Because {
    /// It is night.
    Night,
    /// The hour of a meal.
    Meal,
    /// Too small or too old to go anywhere alone: they stay with this person of their home.
    With(usize),
    /// What they chose to do this week.
    Week(Activity),
    /// Their trade: the ladder and the rank they hold on it.
    Job {
        track: u8,
        rank: u8,
    },
    /// The town sent them to this area.
    Hands(Area),
    /// They head this area of the town.
    Heads(Post),
    /// They rule the town.
    Rules,
    /// They are hired at a workshop of this kind.
    Hired(WorkshopKind),
    /// They keep this place.
    Keeps(Place),
    /// The door is shut until its keeper comes, at this minute.
    Opens {
        keeper: usize,
        at: u16,
    },
    /// The keeper left with them inside, and comes back at this minute.
    LockedIn {
        keeper: usize,
        until: u16,
    },
    /// They counted on a place that is shut today, and do this instead.
    ShutDoor {
        place: Place,
        keeper: Option<usize>,
        why: Shut,
    },
    Hunger,
    /// The town's alms reached them today.
    Ration,
    Ill(Condition),
    /// Someone of their home is ill.
    Tends(usize),
    /// Someone of theirs has died.
    Mourns(usize),
    /// An event of the chronicle, by its id: a birth, a wedding, a burial, a rising.
    Event(usize),
    /// They think well of this person.
    Friend(usize),
    /// They think ill of this person.
    Rival(usize),
    /// A tale that is going round, by the event that began it, heard from this person.
    Rumor {
        event: usize,
        from: usize,
    },
    /// They owe this household.
    Owes(usize),
    /// This household owes them.
    Lends(usize),
    /// A handover of today, by its place in [`TownDay::handovers`].
    Handover(usize),
    /// An order of whoever holds this person's seat: the page of their year.
    Seat,
}

/// One stretch of a person's day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stop {
    /// Minute of the day they are there from (0 to 1440).
    pub from: u16,
    /// Minute they leave. The gap until the next stop's `from` is the walk.
    pub until: u16,
    pub place: Place,
    pub doing: Doing,
    /// Whom they are with, when the stop is about someone.
    pub with: Option<usize>,
    /// What they hold while they are here and on the way here.
    pub carrying: Option<Good>,
    pub because: Because,
}

/// A place is open while its keeper is there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Opening {
    pub place: Place,
    pub keeper: usize,
    pub from: u16,
    pub until: u16,
}

/// A door that would be open on an ordinary day and is not: the gap someone leaves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Closed {
    pub place: Place,
    /// Who kept it, when somebody did.
    pub keeper: Option<usize>,
    pub why: Shut,
}

/// Something passes from one person to another: both are at `place` at `minute`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Handover {
    pub minute: u16,
    pub good: Good,
    pub from: usize,
    pub to: usize,
    pub place: Place,
    /// How much, in the simulation's own units, when it keeps the figure: a real part of a real
    /// total. None when the thing is real and uncounted (a bucket of water).
    pub amount: Option<u32>,
    /// The handover of today this one came from, by its place in the list: follow it back to
    /// reach the boat or the field.
    pub source: Option<usize>,
}

/// A whole town's day: everybody's stops, what is open, what is shut and what changes hands.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TownDay {
    pub town: usize,
    /// The day it was planned for (`Campaign::day`).
    pub day: u32,
    /// Each resident's day, in ascending id.
    pub people: Vec<(usize, Vec<Stop>)>,
    pub openings: Vec<Opening>,
    pub closed: Vec<Closed>,
    /// In the order they happen.
    pub handovers: Vec<Handover>,
}

impl TownDay {
    /// The day of one resident, if they live here.
    pub fn of(&self, person: usize) -> Option<&[Stop]> {
        self.people
            .binary_search_by_key(&person, |(id, _)| *id)
            .ok()
            .map(|at| self.people[at].1.as_slice())
    }

    /// Whether a place is open at a minute, and who keeps it then.
    pub fn open(&self, place: Place, minute: u16) -> Option<usize> {
        self.openings
            .iter()
            .find(|o| o.place == place && o.from <= minute && minute < o.until)
            .map(|o| o.keeper)
    }

    /// A handover and everything it came from, newest first: from the plate back to the boat.
    pub fn trace(&self, handover: usize) -> Vec<Handover> {
        let mut chain = Vec::new();
        let mut next = Some(handover);
        while let Some(at) = next {
            let Some(&step) = self.handovers.get(at) else {
                break;
            };
            chain.push(step);
            // A source is always earlier in the list, so this ends.
            next = step.source.filter(|&source| source < at);
        }
        chain
    }
}

/// Where someone is at a minute of their day: the stop they are at, or the two they walk between.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Now<'a> {
    At(&'a Stop),
    /// On the way: `part` of `whole` minutes walked.
    Between {
        from: &'a Stop,
        to: &'a Stop,
        part: u16,
        whole: u16,
    },
}

/// Reads a day at a minute. None only for an empty day.
pub fn now(stops: &[Stop], minute: u16) -> Option<Now<'_>> {
    let minute = minute.min(DAY_MINUTES - 1);
    let next = stops.partition_point(|stop| stop.from <= minute);
    let Some(at) = next.checked_sub(1) else {
        return stops.first().map(Now::At);
    };
    let stop = &stops[at];
    match stops.get(next) {
        Some(to) if minute >= stop.until => Some(Now::Between {
            from: stop,
            to,
            part: minute - stop.until,
            whole: (to.from - stop.until).max(1),
        }),
        _ => Some(Now::At(stop)),
    }
}

/// The day of one living resident, as the world stands this morning. Empty for the dead, for
/// someone who never lived and for a world without a campaign.
pub fn day_of(world: &World, person: usize) -> Vec<Stop> {
    let Some(campaign) = world.campaign() else {
        return Vec::new();
    };
    let Some(life) = campaign.life(person).filter(|_| alive(world, person)) else {
        return Vec::new();
    };
    let hours = rules::rules().hours;
    let home = Place::Home(life.household);
    let stop = |from, until, place, doing, because| Stop {
        from,
        until,
        place,
        doing,
        with: None,
        carrying: None,
        because,
    };
    let (place, doing) = match life.activity {
        Activity::Work | Activity::Thrift => (Place::Field(0), Doing::Farm),
        Activity::Rest => (home, Doing::Rest),
        Activity::Loaf => (Place::Bench, Doing::Loaf),
        Activity::Socialize | Activity::Help => (Place::Plaza, Doing::Talk),
        Activity::Spend => (Place::Plaza, Doing::Buy),
        Activity::Pray => (Place::Plaza, Doing::Pray),
        Activity::Study | Activity::Learn => (home, Doing::Learn),
        Activity::Quarrel => (Place::Plaza, Doing::Quarrel),
        Activity::Play => (Place::Plaza, Doing::Play),
        Activity::Chore => (Place::Well, Doing::Fetch),
    };
    let week = Because::Week(life.activity);
    let mut stops = vec![
        stop(0, hours.wake, home, Doing::Sleep, Because::Night),
        stop(hours.wake, hours.out, home, Doing::Eat, Because::Meal),
    ];
    if place == home {
        stops.push(stop(hours.out, hours.back, home, doing, week));
    } else {
        // The walk there and the walk back are the gaps on either side.
        stops.push(stop(
            hours.out + hours.walk,
            hours.back - hours.walk,
            place,
            doing,
            week,
        ));
    }
    stops.push(stop(hours.back, hours.bed, home, Doing::Eat, Because::Meal));
    stops.push(stop(
        hours.bed,
        DAY_MINUTES,
        home,
        Doing::Sleep,
        Because::Night,
    ));
    stops
}

/// The day of a whole town: everyone who lives there, ascending by id.
pub fn town_day(world: &World, town: usize) -> TownDay {
    let Some(campaign) = world.campaign() else {
        return TownDay::default();
    };
    TownDay {
        town,
        day: campaign.day(),
        people: world
            .residents(town)
            .map(|id| (id, day_of(world, id)))
            .filter(|(_, stops)| !stops.is_empty())
            .collect(),
        ..TownDay::default()
    }
}

fn alive(world: &World, person: usize) -> bool {
    world
        .try_person(person)
        .is_some_and(|person| person.died.is_none())
}
