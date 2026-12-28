//! The islands of an experiment, living. The ones on the table live here, a slice of every frame,
//! all in the same year. Their repeats with other luck live beside the game: in threads on a
//! desktop, in web workers in a browser (`helpers`), or here after the table when a browser gives
//! no workers.
use std::collections::{BTreeMap, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use bevy::platform::time::Instant;
use strata_panels::lab::news::{News, Reporter};
use strata_panels::lab::{Lab, Speed};
use strata_sim::demo_world::World;
use strata_sim::lab::trial::{Reading, Trial};
use strata_sim::lab::DAYS_PER_YEAR;

use super::helpers;

/// One island to repeat: which island of the table it repeats, and the trial.
pub(super) type Job = (usize, Trial);

/// What the game and its helpers share.
#[derive(Default)]
pub(super) struct Shared {
    queue: Mutex<VecDeque<Job>>,
    done: Mutex<Vec<(Job, Reading)>>,
    stop: AtomicBool,
    /// A helper is missing: the repeats still in the queue live in the game's own time.
    alone: AtomicBool,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Shared {
    pub(super) fn next(&self) -> Option<Job> {
        (!self.stopped()).then(|| lock(&self.queue).pop_front())?
    }

    pub(super) fn finish(&self, job: Job, reading: Reading) {
        lock(&self.done).push((job, reading));
    }

    pub(super) fn stopped(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }

    /// A helper failed: what it had in hand goes back, to be lived here.
    #[cfg(target_arch = "wasm32")]
    pub(super) fn give_back(&self, job: Option<Job>) {
        if let Some(job) = job {
            lock(&self.queue).push_front(job);
        }
        self.alone.store(true, Ordering::Relaxed);
    }
}

/// How much of a frame the table takes. With threads every island gets all of it at once.
const SLICE: Duration = Duration::from_millis(if cfg!(target_arch = "wasm32") { 30 } else { 12 });
/// The most seconds of the islands' time that a slow frame can owe to the next.
const DEBT: f32 = 0.25;

pub struct Islands {
    worlds: Vec<World>,
    /// What each island was like at the end of each year.
    history: Vec<Vec<Reading>>,
    /// The final reading of each island, by its dice.
    lived: Vec<Vec<Option<Reading>>>,
    years: u32,
    /// The day the clock is on: the islands follow it as fast as the machine lets them.
    clock: f32,
    reporters: Vec<Reporter>,
    shared: Arc<Shared>,
    /// A repeat living here because there are no helpers.
    here: Option<(Job, World)>,
}

impl Islands {
    pub fn new(lab: &Lab) -> Self {
        let trials = lab.trials();
        let count = lab.rules().len();
        let (table, repeats) = trials.split_at(count);
        let dice = trials.len() / count;
        let shared = Arc::new(Shared {
            queue: Mutex::new(repeats.iter().copied().collect()),
            ..Shared::default()
        });
        if !helpers::start(&shared) {
            shared.alone.store(true, Ordering::Relaxed);
        }
        Self {
            worlds: table.iter().map(|(_, trial)| trial.begin()).collect(),
            history: vec![Vec::new(); count],
            lived: vec![vec![None; dice]; count],
            years: lab.years,
            clock: 0.0,
            reporters: vec![Reporter::default(); count],
            shared,
            here: None,
        }
    }

    /// Only the islands on the table, with no repeats: for a picture, which gives no verdict.
    pub fn sample(lab: &Lab) -> Self {
        let count = lab.rules().len();
        let trials = lab.trials();
        let table = trials.iter().take(count);
        Self {
            worlds: table.map(|(_, trial)| trial.begin()).collect(),
            history: vec![Vec::new(); count],
            lived: vec![vec![None; 1]; count],
            years: lab.years,
            clock: 0.0,
            reporters: vec![Reporter::default(); count],
            shared: Arc::default(),
            here: None,
        }
    }

    pub fn worlds(&self) -> &[World] {
        &self.worlds
    }

    /// Years every island on the table has lived whole.
    pub fn year(&self) -> u32 {
        self.history.iter().map(Vec::len).min().unwrap_or(0) as u32
    }

    pub fn years(&self) -> u32 {
        self.years
    }

    pub fn history(&self, island: usize) -> &[Reading] {
        &self.history[island]
    }

    /// The readings of every island that lived all its years, in the order of their dice.
    pub fn lived(&self) -> Vec<Vec<Reading>> {
        self.lived
            .iter()
            .map(|dice| dice.iter().flatten().copied().collect())
            .collect()
    }

    /// Islands that finished, and how many there are in all.
    pub fn progress(&self) -> (usize, usize) {
        let all = self.lived.iter().flatten();
        (all.clone().flatten().count(), all.count())
    }

    pub fn finished(&self) -> bool {
        self.lived.iter().flatten().all(Option::is_some)
    }

    /// Takes in what the helpers finished.
    pub fn collect(&mut self) {
        for ((island, trial), reading) in lock(&self.shared.done).drain(..) {
            self.lived[island][trial.dice as usize] = Some(reading);
        }
    }

    /// The day every island has reached.
    pub fn day(&self) -> u32 {
        self.worlds.iter().map(day).min().unwrap_or(0)
    }

    /// How many ships sailed each way on an island in the last month.
    pub fn traffic(&self, island: usize) -> BTreeMap<(usize, usize), u32> {
        self.reporters
            .get(island)
            .map_or_else(BTreeMap::new, Reporter::traffic)
    }

    /// Lets the islands live for a slice of a frame that lasts `seconds`, and gives the news.
    pub fn live(&mut self, speed: Speed, seconds: f32) -> Vec<News> {
        let end = Instant::now() + SLICE;
        if self.year() < self.years {
            return self.live_table(speed, seconds, end);
        }
        if self.shared.alone.load(Ordering::Relaxed) {
            self.live_here(end);
        }
        Vec::new()
    }

    fn live_table(&mut self, speed: Speed, seconds: f32, end: Instant) -> Vec<News> {
        // Every island waits for the slowest at the end of the year.
        let turn = (self.year() + 1) * DAYS_PER_YEAR;
        let goal = match speed.days_a_second() {
            None => turn,
            Some(days) => {
                let here = self.day() as f32;
                self.clock = (self.clock + seconds * days).clamp(here, here + 1.0 + DEBT * days);
                (self.clock as u32).min(turn)
            }
        };
        advance_all(&mut self.worlds, goal, end);
        self.clock = self.clock.max(self.day() as f32);
        let mut news = Vec::new();
        for (island, (world, reporter)) in self.worlds.iter().zip(&mut self.reporters).enumerate() {
            news.extend(reporter.read(island, world));
        }
        if self.day() >= turn {
            for (world, history) in self.worlds.iter().zip(&mut self.history) {
                history.push(Reading::of(world));
            }
            let usual = self.history[0].last().copied().unwrap_or_default();
            for island in 1..self.worlds.len() {
                if let Some(now) = self.history[island].last() {
                    news.extend(self.reporters[island].compare(island, turn, now, &usual));
                }
            }
        }
        if self.year() == self.years {
            for (lived, history) in self.lived.iter_mut().zip(&self.history) {
                lived[0] = history.last().copied();
            }
        }
        news
    }

    fn live_here(&mut self, end: Instant) {
        let Some((job, mut world)) = self
            .here
            .take()
            .or_else(|| self.shared.next().map(|job| (job, job.1.begin())))
        else {
            return;
        };
        let goal = self.years * DAYS_PER_YEAR;
        advance(&mut world, goal, end);
        if day(&world) >= goal {
            self.shared.finish(job, Reading::of(&world));
        } else {
            self.here = Some((job, world));
        }
    }
}

impl Drop for Islands {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::Relaxed);
        helpers::stop();
    }
}

fn day(world: &World) -> u32 {
    world.campaign().map_or(u32::MAX, |campaign| campaign.day())
}

fn advance(world: &mut World, goal: u32, end: Instant) {
    while day(world) < goal && Instant::now() < end {
        for _ in 0..(goal - day(world)).min(7) {
            world.advance_day();
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn advance_all(worlds: &mut [World], goal: u32, end: Instant) {
    std::thread::scope(|scope| {
        for world in worlds {
            scope.spawn(move || advance(world, goal, end));
        }
    });
}

/// One thread for all: each island gets its share of the slice.
#[cfg(target_arch = "wasm32")]
fn advance_all(worlds: &mut [World], goal: u32, end: Instant) {
    let mut left = worlds.iter().filter(|world| day(world) < goal).count() as u32;
    for world in worlds.iter_mut().filter(|world| day(world) < goal) {
        let now = Instant::now();
        let share = now + end.saturating_duration_since(now) / left.max(1);
        advance(world, goal, share);
        left -= 1;
    }
}
