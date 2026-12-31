//! Read-only views over a finished or running campaign: life tables, descent
//! trees and population statistics. Pure functions of the world; no I/O.
//! Only `+ - * /` are used so the numbers are identical on every platform.

use crate::campaign::{DeathCause, EventKind};
use crate::demo_world::{World, MAX_TOWNS};

pub mod goods;
pub mod holdings;
pub mod minors;

const BAND_YEARS: u32 = 5;
const BANDS: usize = 20;
const MONTHS_PER_YEAR: i32 = 12;
const DAYS_PER_YEAR: u32 = 336;
pub const CAUSES: [DeathCause; 8] = [
    DeathCause::OldAge,
    DeathCause::Infant,
    DeathCause::Accident,
    DeathCause::Hunger,
    DeathCause::Illness,
    DeathCause::Childbirth,
    DeathCause::War,
    DeathCause::Suicide,
];

#[derive(Debug, Clone, PartialEq)]
pub struct Band {
    pub from: u32,
    pub deaths: u32,
    pub exposure_years: f64,
    /// Probability of dying within the band, from the actuarial estimate.
    pub q: f64,
    /// Survivors per 1,000 births at the start of the band.
    pub survivors: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Demography {
    pub bands: Vec<Band>,
    pub life_expectancy: f64,
    pub deaths_by_cause: [u32; 8],
    pub first_marriage_men: Option<(u32, f64)>,
    pub first_marriage_women: Option<(u32, f64)>,
}

/// Life table over every person observed since month 0 (founders enter at the
/// age they had then), plus deaths by cause and mean age at first marriage.
pub fn demography(world: &World) -> Demography {
    let now = world.month() as i32;
    let mut deaths = [0u32; BANDS];
    let mut exposure = [0f64; BANDS];
    for (_, person) in world.people() {
        let enter = (-person.born).max(0) as f64 / f64::from(MONTHS_PER_YEAR);
        let left = person.died.map_or(now, |month| month as i32);
        let exit = (left - person.born) as f64 / f64::from(MONTHS_PER_YEAR);
        if exit < enter {
            continue;
        }
        for (i, slot) in exposure.iter_mut().enumerate() {
            let low = (i as u32 * BAND_YEARS) as f64;
            let high = low + f64::from(BAND_YEARS);
            let overlap = exit.min(high) - enter.max(low);
            if overlap > 0.0 {
                *slot += overlap;
            }
        }
        if person.died.is_some() {
            let band = ((exit as u32) / BAND_YEARS).min(BANDS as u32 - 1) as usize;
            deaths[band] += 1;
        }
    }
    let mut bands = Vec::with_capacity(BANDS);
    let mut alive = 1_000.0;
    let mut person_years = 0.0;
    for i in 0..BANDS {
        let rate = if exposure[i] > 0.0 {
            f64::from(deaths[i]) / exposure[i]
        } else {
            0.0
        };
        let width = f64::from(BAND_YEARS);
        let q = (width * rate / (1.0 + width * rate / 2.0)).min(1.0);
        bands.push(Band {
            from: i as u32 * BAND_YEARS,
            deaths: deaths[i],
            exposure_years: exposure[i],
            q,
            survivors: alive,
        });
        let next = alive * (1.0 - q);
        person_years += width * (alive + next) / 2.0;
        alive = next;
    }
    let mut by_cause = [0u32; 8];
    let mut men = (0u32, 0f64);
    let mut women = (0u32, 0f64);
    if let Some(campaign) = world.campaign() {
        for (id, _) in world.people() {
            if let Some(cause) = campaign.life(id).and_then(|life| life.death) {
                by_cause[cause as usize] += 1;
            }
        }
        let mut married = vec![false; world.people().len()];
        for event in campaign
            .events()
            .filter(|event| event.kind == EventKind::Marriage)
        {
            for &actor in &event.actors {
                let (Some(person), Some(life)) = (world.try_person(actor), campaign.life(actor))
                else {
                    continue;
                };
                if std::mem::replace(&mut married[actor], true) {
                    continue;
                }
                let days = event.day as i64 - i64::from(life.born_day);
                let tally = if person.female { &mut women } else { &mut men };
                tally.0 += 1;
                tally.1 += days as f64 / f64::from(DAYS_PER_YEAR);
            }
        }
    }
    let mean = |(n, sum): (u32, f64)| (n > 0).then(|| (n, sum / f64::from(n)));
    Demography {
        bands,
        life_expectancy: person_years / 1_000.0,
        deaths_by_cause: by_cause,
        first_marriage_men: mean(men),
        first_marriage_women: mean(women),
    }
}

/// Children of every person, in id order. One pass over the archive.
pub fn children_index(world: &World) -> Vec<Vec<usize>> {
    let mut index = vec![Vec::new(); world.people().len()];
    for (id, person) in world.people() {
        if let Some(parents) = person.parents {
            // A child appears once under each distinct parent.
            index[parents[0]].push(id);
            if parents[1] != parents[0] {
                index[parents[1]].push(id);
            }
        }
    }
    index
}

/// Living plus dead descendants of `root` (not counting `root`).
pub fn descendants(world: &World, root: usize) -> usize {
    let index = children_index(world);
    let mut seen = vec![false; index.len()];
    let mut count = 0;
    let mut stack = vec![root];
    while let Some(id) = stack.pop() {
        for &child in index.get(id).map_or(&[][..], |kids| kids) {
            if !std::mem::replace(&mut seen[child], true) {
                count += 1;
                stack.push(child);
            }
        }
    }
    count
}

/// The founder with the most descendants; ties go to the lowest id.
pub fn largest_lineage(world: &World) -> Option<usize> {
    let index = children_index(world);
    let mut reach: Vec<Vec<usize>> = vec![Vec::new(); index.len()];
    let mut best: Option<(usize, usize)> = None;
    for (id, person) in world.people().collect::<Vec<_>>().into_iter().rev() {
        let mut set: Vec<usize> = index[id].clone();
        for &child in &index[id] {
            set.extend_from_slice(&reach[child]);
        }
        set.sort_unstable();
        set.dedup();
        if person.parents.is_none() {
            let count = set.len();
            if best.is_none_or(|(n, _)| count >= n) {
                best = Some((count, id));
            }
        }
        reach[id] = set;
    }
    best.map(|(_, id)| id)
}

/// ASCII descent tree, children in id order, cut at `depth` generations.
pub fn descent_tree(world: &World, root: usize, depth: u32) -> Vec<String> {
    let mut lines = Vec::new();
    if world.try_person(root).is_some() {
        let index = children_index(world);
        walk(world, &index, root, depth, "", true, true, &mut lines);
    }
    lines
}

fn label(world: &World, id: usize) -> String {
    let person = world.person(id);
    let end = person.died.unwrap_or(world.month());
    let years = (end as i32 - person.born) / MONTHS_PER_YEAR;
    let mark = if person.died.is_some() { "†" } else { "" };
    let house = world
        .campaign()
        .and_then(|campaign| campaign.life(id))
        .map_or(String::new(), |life| format!(" · casa {}", life.house + 1));
    format!("{} {}{} años{}", person.name(id), mark, years, house)
}

#[allow(clippy::too_many_arguments)]
fn walk(
    world: &World,
    index: &[Vec<usize>],
    id: usize,
    depth: u32,
    prefix: &str,
    last: bool,
    root: bool,
    out: &mut Vec<String>,
) {
    let branch = if root {
        ""
    } else if last {
        "└─ "
    } else {
        "├─ "
    };
    out.push(format!("{prefix}{branch}{}", label(world, id)));
    if depth == 0 {
        return;
    }
    let kids = &index[id];
    let next = if root {
        String::new()
    } else {
        format!("{prefix}{}", if last { "   " } else { "│  " })
    };
    for (i, &kid) in kids.iter().enumerate() {
        walk(
            world,
            index,
            kid,
            depth - 1,
            &next,
            i + 1 == kids.len(),
            false,
            out,
        );
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stats {
    /// `(year, population)` sampled every `step` years from month 0.
    pub history: Vec<(u32, u32)>,
    pub towns: [u32; MAX_TOWNS],
    pub deaths_by_cause: [u32; 8],
    pub oldest_living: u32,
}

/// Population history rebuilt from births and deaths, per-town headcount and
/// causes of death.
pub fn stats(world: &World, step_years: u32) -> Stats {
    let now = world.month();
    let step = step_years.max(1) * MONTHS_PER_YEAR as u32;
    let mut history = Vec::new();
    let mut month = 0;
    loop {
        let alive = world
            .people()
            .filter(|(_, p)| p.born <= month as i32 && p.died.is_none_or(|d| d > month))
            .count() as u32;
        history.push((month / MONTHS_PER_YEAR as u32, alive));
        if month >= now {
            break;
        }
        month = (month + step).min(now);
    }
    let mut towns = [0u32; MAX_TOWNS];
    let mut oldest = 0;
    for (_, person) in world.people().filter(|(_, p)| p.died.is_none()) {
        towns[person.town] += 1;
        oldest = oldest.max(person.age(now));
    }
    Stats {
        history,
        towns,
        deaths_by_cause: demography(world).deaths_by_cause,
        oldest_living: oldest,
    }
}
