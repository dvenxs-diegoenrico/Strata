//! What an onlooker saw, and no rule reads (like `scene.rs`).
//!
//! The game decides some things and forgets them the same day: whom a week was spent with, which
//! child played with which, who told whom a tale, and what the dead did for a living. The living
//! day (`crate::routine`) shows them, so they are kept here as they happen. No flag of its own:
//! by itself it must never change a person, a coin, an event or a throw of any dice. It is
//! rebuilt by replaying a save and is outside `state_digest`.
//!
//! The rest of this file is read-only accessors to things the campaign keeps to itself and a day
//! needs: who mourns whom, the burials to come, who is making a thing today.
use super::*;

/// How long a tale told, a game played and a place left are remembered here, in days.
const KEPT_DAYS: u32 = 28;

/// The week a person is living: what the game chose with it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WeekSeen {
    /// The day it was chosen: it stands for the seven days from then.
    pub day: u32,
    /// Whom it is spent with, when the activity takes somebody.
    pub with: Option<usize>,
    /// What passed between them, when it was more than the plain activity (`ties`).
    pub act: Option<Act>,
    /// A week of chores spent at a parent's work.
    pub at_work: bool,
    /// Coins of the home that went with it: to the other's home in a week of help, to the town
    /// in a week of treats.
    pub coins: u64,
}

/// Two children at play on one's day of the week.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlaySeen {
    pub day: u32,
    pub child: usize,
    pub mate: usize,
    pub fought: bool,
}

/// A tale passed from one mouth to another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TaleSeen {
    pub day: u32,
    pub teller: usize,
    pub listener: usize,
    /// The event that began the tale (`EventKind::Rumor`). It names whom the tale blames, never
    /// who did it.
    pub tale: usize,
    pub believed: bool,
}

/// What someone was when they died: the gap they leave.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Left {
    pub day: u32,
    pub person: usize,
    pub town: usize,
    pub job: Option<Job>,
    pub post: Option<Post>,
    pub workshop: Option<WorkshopKind>,
    /// Whether they kept a home's or the town's practice of medicine.
    pub practitioner: bool,
}

/// Somebody of a home short of bread went out for food today (`survival`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FendSeen {
    pub day: u32,
    /// Where they went out: a home can move to another town before the day is over.
    pub town: usize,
    pub person: usize,
    /// The way they took, as `way_told` words it.
    pub way: u8,
    /// Whether they came back with something.
    pub won: bool,
    /// They went out because the market holds less grain than their home eats in a day, not
    /// for want of coin.
    pub dearth: bool,
    /// The sea had something to give the town's lines today.
    pub shore: bool,
    /// The home that gave, to whoever asked and was given.
    pub giver: Option<usize>,
    /// Coins it brought their home: an errand's pay or what a door gave.
    pub coins: u64,
}

#[derive(Debug, Clone, Default)]
pub(super) struct Onlooker {
    /// By person.
    weeks: Vec<Option<WeekSeen>>,
    played: Vec<PlaySeen>,
    told: Vec<TaleSeen>,
    left: Vec<Left>,
    /// Today's only.
    fended: Vec<FendSeen>,
    /// What the one who is out right now was paid, and by which home, until they are noted.
    fend_pay: Option<(Option<usize>, u64)>,
}

impl Onlooker {
    pub(super) fn saw_week(&mut self, person: usize, week: WeekSeen) {
        if self.weeks.len() <= person {
            self.weeks.resize(person + 1, None);
        }
        self.weeks[person] = Some(week);
    }

    pub(super) fn saw_play(&mut self, seen: PlaySeen) {
        self.played.retain(|old| old.day + KEPT_DAYS > seen.day);
        self.played.push(seen);
    }

    pub(super) fn saw_tale(&mut self, seen: TaleSeen) {
        self.told.retain(|old| old.day + KEPT_DAYS > seen.day);
        self.told.push(seen);
    }

    /// Coins that whoever is out for food has just been given: by a home, or by the town's
    /// business for an errand.
    pub(super) fn fend_paid(&mut self, giver: Option<usize>, coins: u64) {
        self.fend_pay = Some((giver, coins));
    }

    pub(super) fn saw_fend(&mut self, mut seen: FendSeen) {
        // All of one day: yesterday's go when today's first comes.
        if self.fended.last().is_some_and(|old| old.day != seen.day) {
            self.fended.clear();
        }
        if let Some((giver, coins)) = self.fend_pay.take() {
            (seen.giver, seen.coins) = (giver, coins);
        }
        self.fended.push(seen);
    }

    fn saw_leave(&mut self, left: Left) {
        self.left.retain(|old| old.day + KEPT_DAYS > left.day);
        self.left.push(left);
    }
}

impl Campaign {
    /// Notes what the dead were, before their seat is freed.
    pub(super) fn onlooker_left(&mut self, person: usize, town: usize) {
        let post = Post::ALL
            .into_iter()
            .find(|&post| self.holder(town, post).is_some_and(|h| h.person == person));
        let left = Left {
            day: self.day,
            person,
            town,
            job: self.job(person),
            post,
            workshop: self.workplace(person),
            practitioner: self.lives[person].practitioner,
        };
        self.onlooker.saw_leave(left);
    }

    /// The week a person is living, as the game chose it on their day. None before their first
    /// turn, or when the week it tells of is over.
    pub fn week_seen(&self, person: usize) -> Option<WeekSeen> {
        let week = self.onlooker.weeks.get(person).copied().flatten()?;
        (week.day + DAYS_PER_WEEK > self.day).then_some(week)
    }

    /// The children's games of the last four weeks, oldest first.
    pub fn play_seen(&self) -> &[PlaySeen] {
        &self.onlooker.played
    }

    /// The tales told in the last four weeks, oldest first.
    pub fn tales_seen(&self) -> &[TaleSeen] {
        &self.onlooker.told
    }

    /// Who went out for food today because their home could not buy its bread, in the order
    /// they went.
    pub fn fend_seen(&self) -> impl Iterator<Item = &FendSeen> + '_ {
        let day = self.day;
        self.onlooker
            .fended
            .iter()
            .filter(move |seen| seen.day == day)
    }

    /// Those who died in the last four weeks and what they were, oldest first.
    pub fn left_seen(&self) -> &[Left] {
        &self.onlooker.left
    }

    /// Whose death a person still mourns: the event of that death (`ties`).
    pub fn mourning(&self, person: usize) -> Option<usize> {
        self.mourned(person)
    }

    /// The burials to come: the day, the dead and the event of their death, soonest first.
    pub fn burials_due(&self) -> &[(u32, usize, usize)] {
        &self.funerals
    }

    /// Whether a person spends today making a thing for their home (an oven, a hand mill).
    pub fn makes_today(&self, person: usize) -> bool {
        self.making_today(person)
    }

    /// Who bakes for a home (`goods`).
    pub fn baker_of(&self, world: &World, home: usize) -> Option<usize> {
        self.home_baker(world, home)
    }

    /// Whether the town's reserve is open to all for nothing (`posito`, after a riot or by order).
    pub fn posito_is_open(&self, town: usize) -> bool {
        self.day < self.posito_open[town]
    }

    /// The day of the week a person takes their turn (0 to 6): it never changes.
    pub fn turn_day(&self, person: usize) -> Option<u32> {
        self.lives.get(person).map(|life| life.offset)
    }

    /// The data id of a ladder (`trade`, `fisher`, `guard`...), which never changes with the
    /// words on screen.
    pub fn track_id(track: usize) -> &'static str {
        careers::track_id(track)
    }
}
