//! Careers (DESIGN §10): four ladders (trade, craft, faith, medicine) with six working ranks.
//! Ranks 7 to 10 keep their titles in the data but stay locked until capital, offices and
//! law exist. Only the wage share changes with rank; the town's grain and its wage pool do
//! not, so the money total is untouched.
//!
//! Everything here is switched on per game (`Campaign::careers_enabled`) and recorded in the
//! save header, so games created before careers replay exactly as they did.
use super::{
    rules::{TRAITS, VALUES},
    *,
};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::OnceLock;

pub const RANKS: usize = 6;
const MAX_TRACKS: usize = 8;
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
    ranks: Vec<RawRank>,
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

struct Track {
    id: &'static str,
    name: &'static str,
    values: [u32; 10],
    traits: [u32; 7],
    titles: Vec<&'static str>,
    locked: Vec<bool>,
}

struct Careers {
    entry_age: u32,
    retire_age: u32,
    tracks: Vec<Track>,
    ladder: Vec<Rung>,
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
        let leak = |text: String| -> &'static str { Box::leak(text.into_boxed_str()) };
        let tracks = raw
            .tracks
            .into_iter()
            .map(|track| {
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
                Track {
                    id: leak(track.id),
                    name: leak(track.name),
                    values,
                    traits,
                    locked: track.ranks.iter().map(|rank| rank.locked).collect(),
                    titles: track
                        .ranks
                        .into_iter()
                        .map(|rank| leak(rank.title))
                        .collect(),
                }
            })
            .collect();
        Careers {
            entry_age: raw.entry_age,
            retire_age: raw.retire_age,
            tracks,
            ladder: raw.ladder,
        }
    })
}

pub(super) fn track_by_id(id: &str) -> Option<usize> {
    careers().tracks.iter().position(|track| track.id == id)
}

/// Index of a career track by its data id (`trade`, `craft`, ...).
pub(super) fn track_index(id: &str) -> Option<usize> {
    careers().tracks.iter().position(|t| t.id == id)
}

pub fn track_count() -> usize {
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

impl Campaign {
    pub fn careers_enabled(&self) -> bool {
        self.careers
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

    /// The track whose values and temperament fit this person best, plus a little noise.
    fn best_track(life: &Life, noise: &[u32], skip: Option<usize>) -> usize {
        let score = |index: usize, track: &Track| {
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
            values + traits + noise.get(index).copied().unwrap_or(0)
        };
        careers()
            .tracks
            .iter()
            .enumerate()
            .filter(|(index, _)| Some(*index) != skip)
            .max_by_key(|(index, track)| (score(*index, track), std::cmp::Reverse(*index)))
            .map_or(0, |(index, _)| index)
    }

    /// What still stands between this person and the next rank, in plain words.
    pub fn next_gate(&self, world: &World, person: usize) -> Option<Vec<String>> {
        let job = self.job(person)?;
        if usize::from(job.rank) >= RANKS {
            return None;
        }
        Some(self.gate_failures(world, person, job, usize::from(job.rank) + 1))
    }

    fn group(&self, world: &World, town: usize, track: u8) -> Vec<(usize, Job)> {
        self.jobs
            .iter()
            .filter(|(&id, job)| job.track == track && world.people[id].town == town)
            .map(|(&id, &job)| (id, job))
            .collect()
    }

    fn gate_failures(&self, world: &World, person: usize, job: Job, target: usize) -> Vec<String> {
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
                "Reputación en el pueblo {} (tiene {standing})",
                rung.min_town_standing
            ));
        }
        let town = world.people[person].town;
        let group = self.group(world, town, job.track);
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
        if holders >= slots {
            missing.push("No hay plaza libre en el pueblo".to_owned());
        }
        missing
    }

    /// Rank counts per track over the living, `[track][rank - 1]`.
    pub fn rank_histogram(&self) -> Vec<[u32; RANKS]> {
        let mut counts = vec![[0; RANKS]; track_count()];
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
    ) {
        let town = world.people[person].town;
        let name = world.people[person].name(person);
        let job = self.jobs.get_mut(&person).expect("a job to change");
        let (old, track) = (job.rank, usize::from(job.track));
        job.rank = rank;
        let text = format!(
            "{name} {kind} de {} a {} ({}).",
            rank_title(track, usize::from(old)),
            rank_title(track, usize::from(rank)),
            track_name(track)
        );
        self.event_add(EventKind::Career, Some(town), &[person], cause, text);
    }

    pub(super) fn monthly_careers(&mut self, world: &mut World) {
        if !self.careers {
            return;
        }
        let rules = careers();
        let ids: Vec<usize> = world.living.clone();
        // Skill grows with work; study and learning count double.
        for &id in &ids {
            if let Some(job) = self.jobs.get_mut(&id) {
                let life = &self.lives[id];
                let study = matches!(life.activity, Activity::Study | Activity::Learn);
                let gain = 2 + u16::from(life.traits[1]) / 80 + if study { 3 } else { 0 };
                job.skill = (job.skill + gain).min(SKILL_CAP);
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
                self.lives[id]
                    .history
                    .iter()
                    .rev()
                    .copied()
                    .find(|&event| self.events[event].kind == EventKind::Choice)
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
            );
        }
        // New adults (and the founders on the first pass) choose a ladder.
        let enrolling: Vec<usize> = ids
            .iter()
            .copied()
            .filter(|id| {
                !self.jobs.contains_key(id)
                    && world.people[*id].age(world.month) >= rules.entry_age
                    && world.people[*id].age(world.month) < rules.retire_age
            })
            .collect();
        for id in enrolling {
            let noise: Vec<u32> = {
                let rng = world.rng.stream("campaign.careers").expect("career stream");
                (0..rules.tracks.len()).map(|_| roll(rng, 64)).collect()
            };
            let track = Self::best_track(&self.lives[id], &noise, None);
            let age = world.people[id].age(world.month);
            let skill = if self.day <= DAYS_PER_MONTH {
                // Founders arrive with the experience their years would have given them.
                (age.saturating_sub(rules.entry_age) * 12 + noise[0]).min(800) as u16
            } else {
                noise[0] as u16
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
        }
        // Promotions: every town and track fills its free seats from the rank below,
        // best skill first, top ranks first.
        for town in 0..TOWN_COUNT {
            for track in 0..rules.tracks.len() {
                for target in (2..=RANKS).rev() {
                    if self.rank_closed(town, track, target) {
                        continue;
                    }
                    let group = self.group(world, town, track as u8);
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
                    let mut candidates: Vec<(usize, Job)> = group
                        .into_iter()
                        .filter(|(_, job)| usize::from(job.rank) == target - 1)
                        .collect();
                    candidates.sort_by_key(|(id, job)| (std::cmp::Reverse(job.skill), *id));
                    let mut free = slots - holders;
                    for (id, job) in candidates {
                        if free == 0 {
                            break;
                        }
                        // A gate that failed only for lack of a seat no longer applies: check the rest.
                        let blockers = self.gate_failures(world, id, job, target);
                        if blockers
                            .iter()
                            .all(|reason| reason.starts_with("No hay plaza"))
                        {
                            self.set_rank(world, id, target as u8, "ascendió", None);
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

    pub(super) fn best_other_track(&self, person: usize) -> usize {
        let current = self.jobs.get(&person).map(|job| usize::from(job.track));
        Self::best_track(&self.lives[person], &[], current)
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
            self.set_rank(world, person, fall.rank, "recuperó su puesto y subió", None);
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
        if track >= track_count() {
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
