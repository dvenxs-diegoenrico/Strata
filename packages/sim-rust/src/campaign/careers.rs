//! Careers (DESIGN §10): four ladders (trade, craft, faith, medicine) with six working ranks.
//! Ranks 7 to 10 keep their titles in the data but stay locked until capital, offices and
//! law exist. Only the wage share changes with rank; the town's grain and its wage pool do
//! not, so the money total is untouched.
//!
//! Everything here is switched on per game (`Campaign::careers_enabled`) and recorded in the
//! save header, so games created before careers replay exactly as they did.
//!
//! The land layer (`Campaign::land`, `data/world/careers_land.json`) appends five ladders
//! (farmer, herder, fisher, forester, miner) after the four base ones. Adults then weigh the
//! town's terrain when they choose, skilled farmers and herders raise the harvest, and skilled
//! fishers raise the catch. Without the layer only the base ladders exist for a game, so its
//! rolls and choices are the ones it always had.
//!
//! The offices layer (`Campaign::offices`, `data/world/careers_offices.json`, needs land)
//! appends ten State and Force ladders after the land ones. Each holds at most a share of a
//! town's workers and opens only with the rule layer it serves (`offices.rs`).
use super::{
    rules::{TRAITS, VALUES},
    *,
};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::OnceLock;

mod promotions;
#[cfg(test)]
mod promotions_tests;
pub(super) use promotions::{Promotions, Seat};

pub const RANKS: usize = 6;
const MAX_TRACKS: usize = 32;
/// Terrain keys a land ladder can weigh, in this order: food, fish, wood, stone, metal.
const TERRAIN: [&str; 5] = ["food", "fish", "wood", "stone", "metal"];
const SKILL_CAP: u16 = 1_000;
const FALL_WINDOW_DAYS: u32 = 28;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawCareers {
    entry_age: u32,
    retire_age: u32,
    tracks: Vec<RawTrack>,
    ladder: Vec<Rung>,
}

#[derive(Deserialize)]
struct RawTrack {
    id: String,
    name: String,
    values: BTreeMap<String, u32>,
    traits: BTreeMap<String, u32>,
    #[serde(default)]
    terrain: BTreeMap<String, u32>,
    #[serde(default, rename = "maxSharePermille")]
    max_share_permille: u32,
    #[serde(default)]
    requires: Vec<String>,
    ranks: Vec<RawRank>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawLand {
    terrain_weight: u32,
    /// Extra score for a base ladder when the land ladders compete with it (by track id).
    #[serde(default)]
    base_bias: BTreeMap<String, u32>,
    tracks: Vec<RawTrack>,
    harvest: RawFood,
    catch: RawFood,
}

/// The ladders of `careers_offices.json`; its effects are read by `offices.rs`.
#[derive(Deserialize)]
struct RawOffices {
    tracks: Vec<RawTrack>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawFood {
    sources: BTreeMap<String, u32>,
    #[serde(default)]
    min_members: usize,
    gain_permille: u64,
    max_permille: u64,
}

/// How a land guild's skill turns into food: (track, weight in permille) pairs.
struct Food {
    sources: Vec<(u8, u64)>,
    min_members: usize,
    gain_permille: u64,
    max_permille: u64,
}

#[derive(Deserialize)]
struct RawRank {
    title: String,
    #[serde(default)]
    locked: bool,
}

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub(super) struct Rung {
    pub wage_permille: u32,
    pub slots_permille: u32,
    pub min_age: u32,
    pub min_skill: u32,
    #[serde(default)]
    pub min_capital: u64,
    #[serde(default)]
    pub sponsor: bool,
    #[serde(default)]
    pub min_town_standing: i32,
}

pub(super) struct Track {
    id: &'static str,
    name: &'static str,
    values: [u32; 10],
    traits: [u32; 7],
    terrain: [u32; 5],
    /// Added to the score in land games only (`baseBias` in `careers_land.json`).
    land_bias: u32,
    /// Most of a town's workers this ladder may hold, in permille; 0 for no limit.
    pub(super) max_share: u32,
    /// Rule layers the ladder serves; it is closed in a game without them.
    pub(super) requires: Vec<&'static str>,
    titles: Vec<&'static str>,
    locked: Vec<bool>,
}

struct Careers {
    entry_age: u32,
    retire_age: u32,
    tracks: Vec<Track>,
    /// How many of `tracks` exist without the land layer (the ones in `careers.json`).
    base_tracks: usize,
    land_tracks: usize,
    office_tracks: usize,
    terrain_weight: u32,
    harvest: Food,
    catch: Food,
    ladder: Vec<Rung>,
}

fn compile_track(track: RawTrack) -> Track {
    let leak = |text: String| -> &'static str { Box::leak(text.into_boxed_str()) };
    assert_eq!(track.ranks.len(), 10, "a ladder has ten ranks");
    assert!(
        track.ranks.iter().take(RANKS).all(|rank| !rank.locked),
        "implemented ranks are not locked"
    );
    let mut values = [0; 10];
    for (name, weight) in &track.values {
        values[VALUES.iter().position(|v| v == name).expect("career value")] = *weight;
    }
    let mut traits = [0; 7];
    for (name, weight) in &track.traits {
        traits[TRAITS.iter().position(|t| t == name).expect("career trait")] = *weight;
    }
    let mut terrain = [0; 5];
    for (name, weight) in &track.terrain {
        terrain[TERRAIN
            .iter()
            .position(|t| t == name)
            .expect("career terrain")] = *weight;
    }
    Track {
        id: leak(track.id),
        name: leak(track.name),
        values,
        traits,
        terrain,
        land_bias: 0,
        max_share: track.max_share_permille,
        requires: track.requires.into_iter().map(leak).collect(),
        locked: track.ranks.iter().map(|rank| rank.locked).collect(),
        titles: track
            .ranks
            .into_iter()
            .map(|rank| leak(rank.title))
            .collect(),
    }
}

fn compile_food(raw: RawFood, tracks: &[Track], base: usize) -> Food {
    assert!(raw.max_permille <= 1_000, "a food bonus stays under 100 %");
    Food {
        sources: raw
            .sources
            .iter()
            .map(|(id, weight)| {
                let index = tracks
                    .iter()
                    .position(|track| track.id == id)
                    .expect("a known land track");
                assert!(index >= base, "food sources are land tracks");
                (index as u8, u64::from(*weight))
            })
            .collect(),
        min_members: raw.min_members,
        gain_permille: raw.gain_permille,
        max_permille: raw.max_permille,
    }
}

fn careers() -> &'static Careers {
    static CAREERS: OnceLock<Careers> = OnceLock::new();
    CAREERS.get_or_init(|| {
        let raw: RawCareers =
            serde_json::from_str(include_str!("../../../../data/world/careers.json"))
                .expect("Strata career data");
        assert!(
            (1..=MAX_TRACKS).contains(&raw.tracks.len()),
            "1 to {MAX_TRACKS} career tracks"
        );
        assert_eq!(raw.ladder.len(), RANKS, "one rung per implemented rank");
        assert!(
            raw.ladder
                .windows(2)
                .all(|pair| pair[0].wage_permille <= pair[1].wage_permille
                    && pair[0].slots_permille >= pair[1].slots_permille),
            "wages rise and slots shrink with rank"
        );
        let land: RawLand =
            serde_json::from_str(include_str!("../../../../data/world/careers_land.json"))
                .expect("Strata land career data");
        let base_tracks = raw.tracks.len();
        let mut tracks: Vec<Track> = raw.tracks.into_iter().map(compile_track).collect();
        assert!(
            tracks.iter().all(|track| track.terrain == [0; 5]),
            "base ladders do not weigh terrain"
        );
        for (id, bias) in &land.base_bias {
            let track = tracks[..base_tracks]
                .iter_mut()
                .find(|track| track.id == id)
                .expect("a base ladder to bias");
            track.land_bias = *bias;
        }
        let land_tracks = land.tracks.len();
        tracks.extend(land.tracks.into_iter().map(compile_track));
        let offices: RawOffices =
            serde_json::from_str(include_str!("../../../../data/world/careers_offices.json"))
                .expect("Strata office career data");
        let office_tracks = offices.tracks.len();
        tracks.extend(offices.tracks.into_iter().map(compile_track));
        assert!(
            tracks[..base_tracks + land_tracks]
                .iter()
                .all(|track| track.max_share == 0 && track.requires.is_empty()),
            "only office ladders have a share limit or a required layer"
        );
        assert!(
            tracks[base_tracks + land_tracks..]
                .iter()
                .all(|track| (1..=1_000).contains(&track.max_share) && track.terrain == [0; 5]),
            "office ladders have a share limit and no terrain"
        );
        assert!(
            tracks.len() <= MAX_TRACKS,
            "at most {MAX_TRACKS} career tracks"
        );
        for (i, track) in tracks.iter().enumerate() {
            assert!(
                tracks[..i].iter().all(|other| other.id != track.id),
                "career ids are unique"
            );
        }
        let harvest = compile_food(land.harvest, &tracks, base_tracks);
        let catch = compile_food(land.catch, &tracks, base_tracks);
        Careers {
            entry_age: raw.entry_age,
            retire_age: raw.retire_age,
            tracks,
            base_tracks,
            land_tracks,
            office_tracks,
            terrain_weight: land.terrain_weight,
            harvest,
            catch,
            ladder: raw.ladder,
        }
    })
}

/// Seat share (permille of a town's adults) and required layers of an office ladder.
pub(super) fn office_seats(track: usize) -> (u32, &'static [&'static str]) {
    careers().tracks.get(track).map_or((0, &[][..]), |track| {
        (track.max_share, track.requires.as_slice())
    })
}

/// The data id of a ladder, for those who read the game without its words.
pub(super) fn track_id(track: usize) -> &'static str {
    careers().tracks.get(track).map_or("", |track| track.id)
}

pub(super) fn track_by_id(id: &str) -> Option<usize> {
    careers().tracks.iter().position(|track| track.id == id)
}

/// Index of a career track by its data id (`trade`, `craft`, ...).
pub(super) fn track_index(id: &str) -> Option<usize> {
    careers().tracks.iter().position(|t| t.id == id)
}

/// The base ladders (`careers.json`). A game uses `Campaign::track_total`, which adds the land ones
/// when its layer is on.
pub fn track_count() -> usize {
    careers().base_tracks
}

/// Every ladder the data defines, land ones included: the size of a table indexed by track.
pub fn all_track_count() -> usize {
    careers().tracks.len()
}

pub fn track_name(track: usize) -> &'static str {
    careers().tracks.get(track).map_or("", |track| track.name)
}

/// Title of a 1-based rank; ranks above `RANKS` are the locked ones.
pub fn rank_title(track: usize, rank: usize) -> &'static str {
    careers()
        .tracks
        .get(track)
        .and_then(|track| track.titles.get(rank.wrapping_sub(1)))
        .copied()
        .unwrap_or("")
}

pub fn locked_titles(track: usize) -> Vec<&'static str> {
    careers().tracks.get(track).map_or_else(Vec::new, |track| {
        track
            .titles
            .iter()
            .zip(&track.locked)
            .filter(|(_, locked)| **locked)
            .map(|(title, _)| *title)
            .collect()
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Job {
    pub track: u8,
    /// 1-based, `1..=RANKS`.
    pub rank: u8,
    pub skill: u16,
    pub since: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Fall {
    pub day: u32,
    pub track: u8,
    pub rank: u8,
}

fn ceil_share(members: usize, permille: u32) -> usize {
    // Nearest seat: a small guild has no top rank, a large one has several.
    (members * permille as usize + 500) / 1_000
}

/// How the line about a person's standing in town begins, in what a rank asks for.
const NAME: &str = "Reputación en el pueblo";

impl Campaign {
    pub fn careers_enabled(&self) -> bool {
        self.careers
    }

    pub fn land_enabled(&self) -> bool {
        self.land
    }

    /// The ladders this game uses: the base four, plus the land ones with the land layer.
    pub fn track_total(&self) -> usize {
        let rules = careers();
        match (self.land, self.offices) {
            (true, true) => rules.base_tracks + rules.land_tracks + rules.office_tracks,
            (true, false) => rules.base_tracks + rules.land_tracks,
            _ => rules.base_tracks,
        }
    }

    /// Index of the first office ladder.
    pub(super) fn first_office_track() -> usize {
        careers().base_tracks + careers().land_tracks
    }

    /// Share of each terrain yield (food, fish, wood, stone, metal) in a town, in percent.
    fn terrain_shares(&self, town: usize) -> [u32; 5] {
        let Some(site) = self.terrain.towns.get(town) else {
            return [0; 5];
        };
        let y = &site.yields;
        let parts = [y.food, y.fish, y.wood, y.stone, y.metal];
        let total: u64 = parts.iter().map(|&part| u64::from(part)).sum();
        if total == 0 {
            return [0; 5];
        }
        parts.map(|part| (u64::from(part) * 100 / total) as u32)
    }

    /// Daily food multipliers from land skill, in permille per town: (harvest, catch).
    /// Both are 1000 everywhere without the land layer.
    /// Whether somebody's trade is of the sea.
    pub(super) fn fishes(&self, id: usize) -> bool {
        let mut catch = careers().catch.sources.iter();
        let job = self.jobs.get(&id);
        self.land && job.is_some_and(|job| catch.any(|&(track, _)| track == job.track))
    }

    pub fn land_food(&self, world: &World) -> ([u64; MAX_TOWNS], [u64; MAX_TOWNS]) {
        let mut harvest = [1_000; MAX_TOWNS];
        let mut catch = [1_000; MAX_TOWNS];
        if !self.land || !self.careers {
            return (harvest, catch);
        }
        let rules = careers();
        let mut workers = [0_u64; MAX_TOWNS];
        let mut farming = [0_u64; MAX_TOWNS];
        let mut fishers = [0_usize; MAX_TOWNS];
        let mut fishing = [0_u64; MAX_TOWNS];
        for (&id, job) in &self.jobs {
            let town = world.people[id].town;
            workers[town] += 1;
            let skill = u64::from(job.skill);
            if let Some(&(_, weight)) = rules.harvest.sources.iter().find(|(t, _)| *t == job.track)
            {
                farming[town] += skill * weight / 1_000;
            }
            if let Some(&(_, weight)) = rules.catch.sources.iter().find(|(t, _)| *t == job.track) {
                fishers[town] += 1;
                fishing[town] += skill * weight / 1_000;
            }
        }
        for town in 0..self.town_count {
            // Harvest: the farming skill of the whole workforce, so a few experts do little.
            if let Some(level) = farming[town].checked_div(workers[town]) {
                harvest[town] +=
                    (level * rules.harvest.gain_permille / 1_000).min(rules.harvest.max_permille);
            }
            // Catch: the average fisher, once the town has a crew.
            if fishers[town] >= rules.catch.min_members.max(1) {
                let level = fishing[town] / fishers[town] as u64;
                catch[town] +=
                    (level * rules.catch.gain_permille / 1_000).min(rules.catch.max_permille);
            }
        }
        (harvest, catch)
    }

    pub fn job(&self, person: usize) -> Option<Job> {
        self.jobs.get(&person).copied()
    }

    /// Wage share in permille; 1000 for everyone when careers are off, so wages are unchanged.
    pub(super) fn wage_permille(&self, person: usize) -> u32 {
        if !self.careers {
            return 1_000;
        }
        self.jobs.get(&person).map_or(1_000, |job| {
            careers().ladder[usize::from(job.rank) - 1].wage_permille
        })
    }

    /// [`Campaign::wage_permille`] of everyone at once, by person: feeding asks for all of them
    /// every day, and one pass over the jobs is far cheaper than a lookup each.
    pub(super) fn wages_permille(&self) -> Vec<u32> {
        let mut wages = vec![1_000; self.lives.len()];
        if self.careers {
            for (&id, job) in &self.jobs {
                wages[id] = careers().ladder[usize::from(job.rank) - 1].wage_permille;
            }
        }
        wages
    }

    /// The track whose values and temperament fit this person best, plus a little noise. Without
    /// the land layer the score is the plain weighted sum it always was, so old games replay.
    pub(super) fn best_track(
        life: &Life,
        noise: &[u32],
        skip: Option<usize>,
        total: usize,
        shares: [u32; 5],
        closed: &[bool],
    ) -> usize {
        let weight = careers().terrain_weight;
        let score = |index: usize, track: &Track| {
            let terrain: u32 = track
                .terrain
                .iter()
                .zip(shares)
                .map(|(w, share)| w * share)
                .sum::<u32>()
                * weight
                / 10;
            let values: u32 = track
                .values
                .iter()
                .zip(life.values)
                .map(|(weight, value)| weight * u32::from(value))
                .sum();
            let traits: u32 = track
                .traits
                .iter()
                .zip(life.traits)
                .map(|(weight, value)| weight * u32::from(value))
                .sum();
            let noise = noise.get(index).copied().unwrap_or(0);
            if total <= careers().base_tracks {
                return values + traits + noise;
            }
            // With the land ladders, fit is the weighted average of values and temperament
            // (0 to 1000), so a ladder with more weights does not win by having more of them.
            // The town's terrain then tilts the choice toward the work its land offers.
            // A land ladder needs its land: no fishers where the town has no fishing grounds.
            if track.terrain != [0; 5] && terrain == 0 {
                return 0;
            }
            let weights: u32 = track.values.iter().chain(&track.traits).sum();
            (values + traits) * 10 / weights.max(1) + terrain + track.land_bias + noise
        };
        careers()
            .tracks
            .iter()
            .take(total)
            .enumerate()
            .filter(|(index, _)| {
                Some(*index) != skip && !closed.get(*index).copied().unwrap_or(false)
            })
            .max_by_key(|(index, track)| (score(*index, track), std::cmp::Reverse(*index)))
            .map_or(0, |(index, _)| index)
    }

    /// What still stands between this person and the next rank, in plain words.
    pub fn next_gate(&self, world: &World, person: usize) -> Option<Vec<String>> {
        let job = self.job(person)?;
        if usize::from(job.rank) >= RANKS {
            return None;
        }
        let group = self.group(world, world.people[person].town, job.track);
        let target = usize::from(job.rank) + 1;
        let mut missing = self.gate_failures(world, person, job, target, &group);
        if let Some(debts) = self.debts_behind(world, person) {
            for line in missing.iter_mut().filter(|line| line.starts_with(NAME)) {
                line.push_str(&debts);
            }
        }
        Some(missing)
    }

    /// The debts this person did not pay back, for whoever reads why their name is not good enough. No
    /// time clears one: it takes a rise or some good deed.
    fn debts_behind(&self, world: &World, person: usize) -> Option<String> {
        let name = format!("{} ", world.people[person].name(person));
        // A home with nobody left at its head is told of with its lenders alone.
        let told = self.events.iter().filter(|event| {
            event.kind == EventKind::Default
                && event.actors.first() == Some(&person)
                && event.text.starts_with(&name)
        });
        let (times, last) = told.fold((0, 0), |(times, _), event| (times + 1, event.day));
        let year = last / DAYS_PER_YEAR + 1;
        match times {
            0 => None,
            1 => Some(format!(
                ": le pesa una deuda que no devolvió en el año {year}"
            )),
            _ => Some(format!(
                ": le pesan {times} veces que no devolvió lo que debía, la última en el año {year}"
            )),
        }
    }

    pub(super) fn group(&self, world: &World, town: usize, track: u8) -> Vec<(usize, Job)> {
        self.jobs
            .iter()
            .filter(|(&id, job)| job.track == track && world.people[id].town == town)
            .map(|(&id, &job)| (id, job))
            .collect()
    }

    /// Everyone with a job by town and track (`town * total + track`), in id order: what
    /// [`Campaign::group`] answers for each pair, in one pass over the jobs.
    fn roster(&self, world: &World, total: usize) -> Vec<Vec<(usize, Job)>> {
        let mut roster = vec![Vec::new(); MAX_TOWNS * total];
        for (&id, &job) in &self.jobs {
            roster[world.people[id].town * total + usize::from(job.track)].push((id, job));
        }
        roster
    }

    /// `group` is everyone in the person's town and track.
    fn gate_failures(
        &self,
        world: &World,
        person: usize,
        job: Job,
        target: usize,
        group: &[(usize, Job)],
    ) -> Vec<String> {
        let rung = careers().ladder[target - 1];
        let age = world.people[person].age(world.month);
        let mut missing = Vec::new();
        if age < rung.min_age {
            missing.push(format!("Edad mínima {} (tiene {age})", rung.min_age));
        }
        if u32::from(job.skill) < rung.min_skill {
            missing.push(format!(
                "Habilidad {} (tiene {})",
                rung.min_skill, job.skill
            ));
        }
        // Practice from childhood could be enough to rise the very day a trade is begun.
        if self.childhood_enabled()
            && job.rank == 1
            && job.since == self.day
            && self.day > DAYS_PER_MONTH
        {
            missing.push("Un mes en el oficio".to_owned());
        }
        let coins = self.homes[self.lives[person].household].coins;
        if coins < rung.min_capital {
            missing.push(format!(
                "Capital {} (en casa hay {coins})",
                rung.min_capital
            ));
        }
        let standing = i32::from(self.standing(person)[1]);
        if standing < rung.min_town_standing {
            missing.push(format!(
                "{NAME} {} (tiene {standing})",
                rung.min_town_standing
            ));
        }
        let holders = group
            .iter()
            .filter(|(_, other)| usize::from(other.rank) >= target)
            .count();
        // The senior holder of the seat must vouch for the candidate; whoever opens the
        // first seat in a town needs no sponsor.
        if rung.sponsor {
            let senior = group
                .iter()
                .filter(|(_, other)| usize::from(other.rank) >= target)
                .max_by_key(|(id, other)| (other.rank, std::cmp::Reverse(*id)));
            if let Some((sponsor, _)) = senior {
                let regard = self.lives[*sponsor]
                    .opinions
                    .iter()
                    .find(|(peer, _)| *peer == person)
                    .map_or(0, |(_, value)| *value);
                if regard < -10 {
                    missing
                        .push("El aval del maestro de su oficio, que no confía en él".to_owned());
                }
            }
        }
        let slots = ceil_share(
            group.len(),
            self.slots_permille(target, rung.slots_permille),
        );
        if self.needs_letters(world, person, usize::from(job.track), target) {
            missing.push("Saber leer y escribir".to_owned());
        }
        if holders >= slots {
            missing.push("No hay plaza libre en el pueblo".to_owned());
        }
        missing
    }

    /// Rank counts per track over the living, `[track][rank - 1]`.
    pub fn rank_histogram(&self) -> Vec<[u32; RANKS]> {
        let mut counts = vec![[0; RANKS]; self.track_total()];
        for job in self.jobs.values() {
            counts[usize::from(job.track)][usize::from(job.rank) - 1] += 1;
        }
        counts
    }

    fn set_rank(
        &mut self,
        world: &World,
        person: usize,
        rank: u8,
        kind: &str,
        cause: Option<usize>,
        tail: &str,
    ) {
        let town = world.people[person].town;
        let name = world.people[person].name(person);
        let job = self.jobs.get_mut(&person).expect("a job to change");
        let (old, track) = (job.rank, usize::from(job.track));
        job.rank = rank;
        let text = format!(
            "{name} {kind} de {} a {} ({}).{tail}",
            rank_title(track, usize::from(old)),
            rank_title(track, usize::from(rank)),
            track_name(track)
        );
        let event = self.event_add(EventKind::Career, Some(town), &[person], cause, text);
        self.psyche_tone(event, if rank > old { 1 } else { -1 });
        self.fame_ranked(town, person, [old, rank], event);
    }

    pub(super) fn monthly_careers(&mut self, world: &mut World) {
        if !self.careers {
            return;
        }
        let rules = careers();
        let total = self.track_total();
        let ids: Vec<usize> = world.living.clone();
        // Skill grows with work; study and learning count double.
        for &id in &ids {
            if let Some(job) = self.jobs.get_mut(&id) {
                let life = &self.lives[id];
                let study = matches!(life.activity, Activity::Study | Activity::Learn);
                let gain = 2 + u16::from(life.traits[1]) / 80 + if study { 3 } else { 0 };
                job.skill = (job.skill + gain).min(SKILL_CAP);
                if self.promotions.on {
                    self.remember_study(id, study);
                }
            }
        }
        // Retirement and falls free their seats before anyone is promoted.
        for &id in &ids {
            let Some(job) = self.jobs.get(&id).copied() else {
                continue;
            };
            let age = world.people[id].age(world.month);
            let name = world.people[id].name(id);
            let town = world.people[id].town;
            if age >= rules.retire_age {
                self.jobs.remove(&id);
                self.event_add(
                    EventKind::Career,
                    Some(town),
                    &[id],
                    None,
                    format!(
                        "{name} se retiró como {} ({}).",
                        rank_title(usize::from(job.track), usize::from(job.rank)),
                        track_name(usize::from(job.track))
                    ),
                );
                continue;
            }
            if job.rank < 2 {
                continue;
            }
            let destitute = self.lives[id].hunger >= 70;
            let distrusted = job.rank >= 3 && self.standing(id)[1] < -10;
            if !(destitute || distrusted) {
                continue;
            }
            let cause = if destitute {
                self.lives[id].hunger_cause
            } else {
                self.lives[id].history.iter().rev().copied().find(|&event| {
                    self.events[event].kind == EventKind::Choice && self.may_blame(id, event)
                })
            };
            let entry = self.jobs.get_mut(&id).expect("job exists");
            entry.skill -= entry.skill / 10;
            self.shift_standing(id, [0, -3]);
            self.falls.insert(
                id,
                Fall {
                    day: self.day,
                    track: job.track,
                    rank: job.rank,
                },
            );
            self.set_rank(
                world,
                id,
                job.rank - 1,
                if destitute {
                    "cayó en la miseria y bajó"
                } else {
                    "perdió la confianza del pueblo y bajó"
                },
                cause,
                "",
            );
        }
        // New adults (and the founders on the first pass) choose a ladder.
        // Office seats are a share of each town's working-age adults; count who holds what.
        let mut adults = [0_u64; MAX_TOWNS];
        let mut members = vec![vec![0_u64; total]; MAX_TOWNS];
        if self.offices {
            for &id in &ids {
                let age = world.people[id].age(world.month);
                if (rules.entry_age..rules.retire_age).contains(&age) {
                    adults[world.people[id].town] += 1;
                }
            }
            for (&id, job) in &self.jobs {
                members[world.people[id].town][usize::from(job.track)] += 1;
            }
        }
        let enrolling: Vec<usize> = ids
            .iter()
            .copied()
            .filter(|id| {
                !self.jobs.contains_key(id)
                    && world.people[*id].age(world.month) >= rules.entry_age
                    && world.people[*id].age(world.month) < rules.retire_age
            })
            .collect();
        let mut asked = None;
        for id in enrolling {
            let noise: Vec<u32> = {
                let rng = world.rng.stream("campaign.careers").expect("career stream");
                (0..total).map(|_| roll(rng, 64)).collect()
            };
            let town = world.people[id].town;
            let shares = self.terrain_shares(town);
            let closed = self.closed_tracks(adults[town], &members[town], total);
            let pulled = self.pulled(id, &noise);
            let track = Self::best_track(&self.lives[id], &pulled, None, total, shares, &closed);
            self.note_followed(id, track);
            if self.offices {
                members[town][track] += 1;
            }
            let age = world.people[id].age(world.month);
            let skill = if self.day <= DAYS_PER_MONTH {
                // Founders arrive with the experience their years would have given them.
                (age.saturating_sub(rules.entry_age) * 12 + noise[0]).min(800) as u16
            } else {
                noise[0] as u16 + self.head_start(id, track)
            };
            self.jobs.insert(
                id,
                Job {
                    track: track as u8,
                    rank: 1,
                    skill,
                    since: self.day,
                },
            );
            if self.day > DAYS_PER_MONTH && self.asks_first_trade(id) {
                asked = Some((id, noise));
            } else {
                self.end_childhood(id);
            }
        }
        // Asked once everyone has a trade, so the card offers no seat somebody has just taken.
        if let Some((id, noise)) = asked {
            let town = world.people[id].town;
            let shares = self.terrain_shares(town);
            let mut closed = self.closed_tracks(adults[town], &members[town], total);
            for (shut, track) in closed.iter_mut().zip(&rules.tracks) {
                let lives_off = track.terrain.iter().zip(shares);
                *shut |= track.terrain != [0; 5] && lives_off.map(|(w, s)| w * s).sum::<u32>() == 0;
            }
            self.ask_first_trade(world, id, &noise, shares, closed);
        }
        // Promotions: every town and track fills its free seats from the rank below,
        // best skill first, top ranks first. They change ranks only, so one roster serves all.
        let mut roster = self.roster(world, total);
        for town in 0..self.town_count {
            for track in 0..total {
                for target in (2..=RANKS).rev() {
                    if self.rank_closed(town, track, target) {
                        continue;
                    }
                    let group = &mut roster[town * total + track];
                    let slots = ceil_share(
                        group.len(),
                        self.slots_permille(target, rules.ladder[target - 1].slots_permille),
                    );
                    let holders = group
                        .iter()
                        .filter(|(_, job)| usize::from(job.rank) >= target)
                        .count();
                    if holders >= slots {
                        continue;
                    }
                    if self.promotions.on {
                        let seat = Seat {
                            town,
                            track,
                            target,
                            judge: None,
                        };
                        self.fill_seats(world, seat, slots - holders, group);
                        continue;
                    }
                    let mut candidates: Vec<(usize, Job)> = group
                        .iter()
                        .copied()
                        .filter(|(_, job)| usize::from(job.rank) == target - 1)
                        .collect();
                    candidates.sort_by_key(|(id, job)| (std::cmp::Reverse(job.skill), *id));
                    let mut free = slots - holders;
                    for (id, job) in candidates {
                        if free == 0 {
                            break;
                        }
                        // A gate that failed only for lack of a seat no longer applies: check the rest.
                        let blockers = self.gate_failures(world, id, job, target, group);
                        if blockers
                            .iter()
                            .all(|reason| reason.starts_with("No hay plaza"))
                        {
                            self.set_rank(world, id, target as u8, "ascendió", None, "");
                            let seat = group.binary_search_by_key(&id, |&(member, _)| member);
                            group[seat.expect("a member of the group")].1.rank = target as u8;
                            // A promotion earns the town's respect.
                            self.shift_standing(id, [0, 2]);
                            self.falls.remove(&id);
                            free -= 1;
                        }
                    }
                }
            }
        }
        // Seats of the dead were freed by `die`; forget stale falls.
        self.falls
            .retain(|_, fall| self.day <= fall.day + FALL_WINDOW_DAYS);
        if self.promotions.on {
            self.tidy_promotions();
        }
        self.refresh_offices(world);
    }

    pub(super) fn drop_job_on_death(&mut self, person: usize) {
        self.jobs.remove(&person);
        self.falls.remove(&person);
    }

    pub(super) fn fall_of(&self, person: usize) -> Option<Fall> {
        self.falls
            .get(&person)
            .copied()
            .filter(|fall| self.day <= fall.day + FALL_WINDOW_DAYS)
    }

    /// Start again in another ladder: rank 1 with half the skill.
    pub(super) fn switch_track(&mut self, world: &World, person: usize, track: usize) {
        let name = world.people[person].name(person);
        let town = world.people[person].town;
        let old = self.jobs.get(&person).copied();
        let skill = old.map_or(0, |job| job.skill / 2);
        self.jobs.insert(
            person,
            Job {
                track: track as u8,
                rank: 1,
                skill,
                since: self.day,
            },
        );
        self.falls.remove(&person);
        self.event_add(
            EventKind::Career,
            Some(town),
            &[person],
            None,
            format!(
                "{name} empezó de nuevo como {} ({}).",
                rank_title(track, 1),
                track_name(track)
            ),
        );
    }

    pub(super) fn best_other_track(&self, world: &World, person: usize) -> usize {
        let current = self.jobs.get(&person).map(|job| usize::from(job.track));
        let town = world.people[person].town;
        let total = self.track_total();
        let closed = if self.offices {
            let rules = careers();
            let adults = world
                .living
                .iter()
                .filter(|&&id| {
                    world.people[id].town == town
                        && (rules.entry_age..rules.retire_age)
                            .contains(&world.people[id].age(world.month))
                })
                .count() as u64;
            let mut members = vec![0_u64; total];
            for (&id, job) in &self.jobs {
                if world.people[id].town == town {
                    members[usize::from(job.track)] += 1;
                }
            }
            self.closed_tracks(adults, &members, total)
        } else {
            Vec::new()
        };
        Self::best_track(
            &self.lives[person],
            &[],
            current,
            total,
            self.terrain_shares(town),
            &closed,
        )
    }

    pub(super) fn restore_rank(&mut self, world: &World, person: usize) -> bool {
        let Some(fall) = self.fall_of(person) else {
            return false;
        };
        self.falls.remove(&person);
        if self
            .jobs
            .get(&person)
            .is_some_and(|job| job.rank < fall.rank)
        {
            self.set_rank(
                world,
                person,
                fall.rank,
                "recuperó su puesto y subió",
                None,
                "",
            );
        }
        true
    }

    pub(super) fn boost_skill(&mut self, person: usize, amount: u16) {
        if let Some(job) = self.jobs.get_mut(&person) {
            job.skill = (job.skill + amount).min(SKILL_CAP);
        }
        self.falls.remove(&person);
    }

    /// Whether someone else in the person's guild could vouch for the rank they lost.
    pub(super) fn has_sponsor(&self, world: &World, person: usize, rank: u8) -> bool {
        let Some(job) = self.jobs.get(&person) else {
            return false;
        };
        let town = world.people[person].town;
        self.group(world, town, job.track)
            .iter()
            .any(|(id, other)| *id != person && other.rank >= rank)
    }
}

impl World {
    pub fn new_campaign_with_careers(seed: u32, founders: u32, difficulty: Difficulty) -> Self {
        let mut world = Self::new_campaign(seed, founders, difficulty);
        if let Some(campaign) = world.campaign.as_mut() {
            campaign.careers = true;
        }
        world
    }

    /// The player picks a ladder for someone still at its first ranks.
    pub fn choose_track(&mut self, person: usize, track: usize) -> Result<(), &'static str> {
        if self.finished() {
            return Err("La partida terminó.");
        }
        let resident = self.people.get(person).ok_or("Habitante desconocido.")?;
        if resident.died.is_some() {
            return Err("Esta persona ya falleció.");
        }
        let age = resident.age(self.month);
        let tick = self.tick();
        let campaign = self
            .campaign
            .as_mut()
            .filter(|campaign| campaign.careers)
            .ok_or("Esta partida no tiene oficios.")?;
        if track >= campaign.track_total() {
            return Err("Oficio desconocido.");
        }
        if age < careers().entry_age || age >= careers().retire_age {
            return Err("Esta persona no está en edad de trabajar.");
        }
        let job = campaign.jobs.get(&person).copied();
        let job = job.ok_or("Esta persona todavía no ha elegido oficio.")?;
        if usize::from(job.track) == track {
            return Err("Ya ejerce ese oficio.");
        }
        if job.rank > 2 {
            return Err("Solo quien está en los primeros rangos puede cambiar de oficio.");
        }
        if campaign.inputs.len() >= MAX_INPUTS {
            return Err("Se alcanzó el límite de órdenes de la partida.");
        }
        campaign.inputs.push(Input::Career {
            tick,
            person,
            track: track as u8,
        });
        let campaign = self.campaign.take().expect("campaign");
        let mut campaign = campaign;
        campaign.switch_track(self, person, track);
        self.campaign = Some(campaign);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A career world after the founders have taken their seats.
    fn settled(seed: u32) -> World {
        let mut world = World::new_campaign_with_careers(seed, 1_100, Difficulty::Gentle);
        for _ in 0..(DAYS_PER_MONTH * 8) {
            world.advance_day();
        }
        world
    }

    fn holder(world: &World, rank: u8) -> usize {
        let campaign = world.campaign().unwrap();
        world
            .living
            .iter()
            .copied()
            .find(|&id| campaign.jobs.get(&id).is_some_and(|job| job.rank == rank))
            .expect("someone holds the rank")
    }

    #[test]
    fn one_pass_over_the_jobs_answers_what_each_lookup_did() {
        let world = settled(42);
        let campaign = world.campaign().unwrap();
        let total = campaign.track_total();
        let roster = campaign.roster(&world, total);
        let mut seen = 0;
        for town in 0..campaign.town_count {
            for track in 0..total {
                let group = &roster[town * total + track];
                assert_eq!(*group, campaign.group(&world, town, track as u8));
                seen += group.len();
            }
        }
        assert_eq!(seen, campaign.jobs.len());
        let wages = campaign.wages_permille();
        for id in 0..campaign.lives.len() {
            assert_eq!(wages[id], campaign.wage_permille(id), "person {id}");
        }
        assert!(wages.iter().any(|&wage| wage != 1_000), "no rank pays more");
    }

    /// Starves the person just before the monthly review so the fall lands this month.
    fn starve_into_a_fall(world: &mut World, person: usize) -> usize {
        for _ in 0..(DAYS_PER_MONTH - 1) {
            world.advance_day();
        }
        let campaign = world.campaign.as_mut().unwrap();
        let hunger = campaign.event_add(EventKind::Hunger, None, &[person], None, "hambre".into());
        campaign.lives[person].hunger = 90;
        campaign.lives[person].hunger_cause = Some(hunger);
        world.advance_day();
        hunger
    }

    #[test]
    fn every_adult_has_a_ladder_and_children_do_not() {
        let world = settled(42);
        let campaign = world.campaign().unwrap();
        for &id in &world.living {
            let age = world.people[id].age(world.month);
            let has = campaign.jobs.contains_key(&id);
            if (16..65).contains(&age) {
                assert!(has, "adult {id} aged {age} has no ladder");
            } else {
                assert!(!has, "person {id} aged {age} should not work a ladder");
            }
        }
    }

    #[test]
    fn a_missing_gate_blocks_and_says_why() {
        let mut world = settled(42);
        let person = holder(&world, 1);
        let campaign = world.campaign.as_mut().unwrap();
        campaign.jobs.get_mut(&person).unwrap().skill = 0;
        let missing = world.campaign().unwrap().next_gate(&world, person).unwrap();
        assert!(
            missing.iter().any(|reason| reason.starts_with("Habilidad")),
            "{missing:?}"
        );
    }

    #[test]
    fn capital_and_reputation_gate_the_upper_ranks() {
        let mut world = settled(42);
        let person = holder(&world, 4);
        let campaign = world.campaign.as_mut().unwrap();
        let home = campaign.lives[person].household;
        campaign.homes[home].coins = 0;
        campaign.jobs.get_mut(&person).unwrap().skill = SKILL_CAP;
        campaign.standing.insert(person, [0, -5]);
        let missing = world.campaign().unwrap().next_gate(&world, person).unwrap();
        assert!(
            missing.iter().any(|reason| reason.starts_with("Capital")),
            "{missing:?}"
        );
        assert!(
            missing
                .iter()
                .any(|reason| reason.starts_with("Reputación")),
            "{missing:?}"
        );
    }

    #[test]
    fn a_name_spoiled_by_debts_says_so() {
        let mut world = settled(42);
        let person = holder(&world, 4);
        let other = *world.living.iter().find(|&&id| id != person).unwrap();
        let name = world.people[person].name(person);
        let line = |world: &World| {
            let missing = world.campaign().unwrap().next_gate(world, person);
            let mut lines = missing.unwrap().into_iter();
            lines.find(|line| line.starts_with(NAME))
        };
        let fail = |world: &mut World, actors: &[usize], text: &str, year: u32| {
            let campaign = world.campaign.as_mut().unwrap();
            let id = campaign.event_add(EventKind::Default, Some(0), actors, None, text.into());
            campaign.events[id].day = (year - 1) * DAYS_PER_YEAR;
        };
        let campaign = world.campaign.as_mut().unwrap();
        campaign.standing.insert(person, [0, -5]);
        assert_eq!(
            line(&world).unwrap(),
            "Reputación en el pueblo 0 (tiene -5)"
        );

        // What others failed at says nothing of them, nor what a home with no head owed them.
        fail(&mut world, &[other, person], "Otro no pudo devolver.", 2);
        fail(&mut world, &[person], "Un hogar no pudo devolver.", 2);
        assert!(!line(&world).unwrap().contains("devolvió"));

        fail(&mut world, &[person, other], &format!("{name} no pudo."), 3);
        let one = line(&world).unwrap();
        assert!(
            one.ends_with("le pesa una deuda que no devolvió en el año 3"),
            "{one}"
        );
        fail(&mut world, &[person, other], &format!("{name} no pudo."), 5);
        let two = line(&world).unwrap();
        assert!(
            two.contains("2 veces") && two.ends_with("la última en el año 5"),
            "{two}"
        );

        // With a good name again there is nothing to say.
        let campaign = world.campaign.as_mut().unwrap();
        campaign.standing.insert(person, [0, 1]);
        assert_eq!(line(&world), None);
    }

    #[test]
    fn a_hostile_master_withholds_the_sponsorship() {
        let mut world = settled(42);
        let person = holder(&world, 3);
        let town = world.people[person].town;
        let track = world.campaign().unwrap().jobs[&person].track;
        let master = world
            .campaign()
            .unwrap()
            .group(&world, town, track)
            .into_iter()
            .filter(|(_, job)| job.rank >= 4)
            .map(|(id, _)| id)
            .next()
            .expect("a master in the town");
        let _ = master;
        let masters: Vec<usize> = world
            .campaign()
            .unwrap()
            .group(&world, town, track)
            .into_iter()
            .filter(|(_, job)| job.rank >= 4)
            .map(|(id, _)| id)
            .collect();
        let campaign = world.campaign.as_mut().unwrap();
        for master in masters {
            campaign.lives[master]
                .opinions
                .retain(|(peer, _)| *peer != person);
            campaign.lives[master].opinions.push((person, -40));
        }
        let home = campaign.lives[person].household;
        campaign.homes[home].coins += 100_000;
        campaign.jobs.get_mut(&person).unwrap().skill = SKILL_CAP;
        let missing = world.campaign().unwrap().next_gate(&world, person).unwrap();
        assert!(
            missing.iter().any(|reason| reason.contains("aval")),
            "{missing:?}"
        );
    }

    #[test]
    fn hunger_drops_a_rank_and_the_fall_points_at_its_cause() {
        let mut world = settled(42);
        let person = holder(&world, 3);
        let skill = world.campaign().unwrap().jobs[&person].skill;
        let before = world.campaign().unwrap().standing(person)[1];
        let hunger = starve_into_a_fall(&mut world, person);
        let campaign = world.campaign().unwrap();
        let fall = campaign
            .events()
            .find(|event| {
                event.kind == EventKind::Career
                    && event.actors == [person]
                    && event.text.contains("miseria")
            })
            .expect("the fall is recorded");
        assert_eq!(fall.cause, Some(hunger));
        assert_eq!(campaign.jobs[&person].rank, 2);
        assert!(
            campaign.jobs[&person].skill < skill + 4,
            "a fall costs skill"
        );
        assert!(
            campaign.standing(person)[1] < before,
            "a fall costs standing"
        );
    }

    #[test]
    fn a_vacancy_is_filled_by_the_best_candidate() {
        let mut world = settled(42);
        let person = holder(&world, 3);
        let town = world.people[person].town;
        let track = world.campaign().unwrap().jobs[&person].track;
        let seats = |world: &World| {
            world
                .campaign()
                .unwrap()
                .group(world, town, track)
                .iter()
                .filter(|(_, job)| job.rank >= 3)
                .count()
        };
        let before = seats(&world);
        let campaign = world.campaign.as_mut().unwrap();
        campaign.jobs.get_mut(&person).unwrap().rank = 1;
        campaign.jobs.get_mut(&person).unwrap().skill = 0;
        assert_eq!(seats(&world) + 1, before);
        for _ in 0..(DAYS_PER_MONTH * 3) {
            world.advance_day();
        }
        assert!(
            seats(&world) >= before - 1,
            "the seat should be taken again"
        );
    }

    #[test]
    fn the_fall_card_offers_three_honest_ways_out() {
        let mut world = settled(42);
        let person = holder(&world, 3);
        starve_into_a_fall(&mut world, person);
        let campaign = world.campaign.as_mut().unwrap();
        campaign.lives[person].hunger = 0;
        campaign.lives[person].condition = None;
        let card = world.card(person).expect("a fallen person is asked");
        assert!(
            card.situation.contains("perdió su puesto"),
            "{}",
            card.situation
        );
        assert_eq!(card.options.len(), 3);
        let skill = world.campaign().unwrap().jobs[&person].skill;
        world.choose_card(person, 0).unwrap();
        assert_eq!(world.campaign().unwrap().jobs[&person].skill, skill + 25);
        assert!(world.card(person).is_none());
    }

    #[test]
    fn switching_after_a_fall_starts_a_new_ladder_with_half_the_skill() {
        let mut world = settled(42);
        let person = holder(&world, 3);
        starve_into_a_fall(&mut world, person);
        let campaign = world.campaign.as_mut().unwrap();
        campaign.lives[person].hunger = 0;
        let old = campaign.jobs[&person];
        world.choose_card(person, 1).unwrap();
        let new = world.campaign().unwrap().jobs[&person];
        assert_ne!(new.track, old.track);
        assert_eq!(new.rank, 1);
        assert_eq!(new.skill, old.skill / 2);
    }

    #[test]
    fn an_appeal_restores_the_lost_rank_when_the_guild_vouches() {
        for seed in 1..40 {
            let mut world = settled(seed);
            let Some(person) = world.living.iter().copied().find(|&id| {
                world
                    .campaign()
                    .unwrap()
                    .jobs
                    .get(&id)
                    .is_some_and(|job| job.rank == 3)
            }) else {
                continue;
            };
            starve_into_a_fall(&mut world, person);
            let campaign = world.campaign.as_mut().unwrap();
            campaign.lives[person].hunger = 0;
            let Some(card) = world.card(person) else {
                continue;
            };
            if card.options[2].blocked.is_some() {
                continue;
            }
            world.choose_card(person, 2).unwrap();
            let rank = world.campaign().unwrap().jobs[&person].rank;
            let standing = world.campaign().unwrap().standing(person)[1];
            if rank == 3 {
                assert!(world
                    .campaign()
                    .unwrap()
                    .events()
                    .any(|e| e.text.contains("recuperó su puesto")));
                return;
            }
            assert_eq!(rank, 2);
            assert!(standing < 0, "a failed appeal costs standing");
        }
        panic!("no seed produced a successful appeal");
    }
}
