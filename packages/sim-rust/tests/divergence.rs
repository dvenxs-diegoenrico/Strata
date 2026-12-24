//! M2: the towns must not turn into five copies of one town. A century, every layer. The thresholds
//! were set after measuring (docs/PROGRESS.md, M2) and are never relaxed to pass.
//!
//! Population, wealth and survival are checked on three seeds. Laws and levy are checked on twelve
//! seeds and must hold in at least ten (since 2026-12-24): on three seeds the check only said
//! whether those seeds were lucky. The rules of that date reach 10 of 12; the rules before them
//! reached 6 of 12, so this is stricter than what the old rules passed (docs/PROGRESS.md).
use std::sync::OnceLock;
use strata_sim::calendar::HOURS_PER_YEAR;
use strata_sim::campaign::{CampaignOptions, Difficulty};
use strata_sim::demo_world::{World, TOWN_COUNT};

const SEEDS: [u32; 3] = [1, 2, 3];
/// Seeds for the laws-and-levy check, and how many of them must pass at every checkpoint.
const LAW_SEEDS: std::ops::RangeInclusive<u32> = 1..=12;
const LAW_SEEDS_PASSING: usize = 10;
const CHECKPOINTS: [u32; 2] = [50, 100];

#[derive(Clone)]
struct Snapshot {
    year: u32,
    population: [u32; TOWN_COUNT],
    wealth_per_head: [u64; TOWN_COUNT],
    levy: [u64; TOWN_COUNT],
    laws: [[u8; 4]; TOWN_COUNT],
}

struct Run {
    seed: u32,
    snapshots: Vec<Snapshot>,
}

fn simulate(seed: u32) -> Run {
    let mut world =
        World::new_campaign_with_options(seed, 1_100, Difficulty::Gentle, CampaignOptions::ALL);
    let mut snapshots = Vec::new();
    for year in CHECKPOINTS {
        while world.tick() < year * HOURS_PER_YEAR && !world.finished() {
            world.advance_day();
        }
        let campaign = world.campaign().unwrap();
        let population: [u32; TOWN_COUNT] = std::array::from_fn(|t| world.towns()[t].population);
        snapshots.push(Snapshot {
            year,
            population,
            wealth_per_head: std::array::from_fn(|t| {
                campaign.town_wealth(t) / u64::from(population[t].max(1))
            }),
            levy: std::array::from_fn(|t| campaign.seat(t).map_or(0, |s| s.levy_permille)),
            laws: std::array::from_fn(|t| campaign.seat(t).map_or([0; 4], |s| s.laws)),
        });
    }
    Run { seed, snapshots }
}

fn runs() -> &'static [Run] {
    static RUNS: OnceLock<Vec<Run>> = OnceLock::new();
    RUNS.get_or_init(|| {
        let handles: Vec<_> = SEEDS
            .iter()
            .map(|&seed| std::thread::spawn(move || simulate(seed)))
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    })
}

fn law_runs() -> &'static [Run] {
    static RUNS: OnceLock<Vec<Run>> = OnceLock::new();
    RUNS.get_or_init(|| {
        let handles: Vec<_> = LAW_SEEDS
            .map(|seed| std::thread::spawn(move || simulate(seed)))
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    })
}

/// Relative range of a metric over the inhabited towns, in thousandths of its maximum.
fn range_permille(values: impl Iterator<Item = u64>) -> u64 {
    let values: Vec<u64> = values.collect();
    let (max, min) = (
        values.iter().copied().max().unwrap_or(0),
        values.iter().copied().min().unwrap_or(0),
    );
    (max - min) * 1_000 / max.max(1)
}

fn inhabited(s: &Snapshot) -> impl Iterator<Item = usize> + '_ {
    (0..TOWN_COUNT).filter(|&t| s.population[t] > 0)
}

#[test]
fn towns_differ_in_population_and_wealth_at_years_50_and_100() {
    for run in runs() {
        for s in &run.snapshots {
            let population = range_permille(inhabited(s).map(|t| u64::from(s.population[t])));
            let wealth = range_permille(inhabited(s).map(|t| s.wealth_per_head[t]));
            assert!(
                population >= 300,
                "seed {} year {}: population range only {population} ‰",
                run.seed,
                s.year
            );
            assert!(
                wealth >= 300,
                "seed {} year {}: wealth-per-head range only {wealth} ‰",
                run.seed,
                s.year
            );
        }
    }
}

#[test]
fn towns_differ_in_laws_and_levy_at_years_50_and_100() {
    let mut failures = Vec::new();
    for run in law_runs() {
        for s in &run.snapshots {
            let levies: std::collections::BTreeSet<u64> = inhabited(s).map(|t| s.levy[t]).collect();
            let laws: std::collections::BTreeSet<[u8; 4]> =
                inhabited(s).map(|t| s.laws[t]).collect();
            if levies.len() < 2 || laws.len() < 3 {
                failures.push(format!(
                    "seed {} year {}: {} levies, {} sets of laws",
                    run.seed,
                    s.year,
                    levies.len(),
                    laws.len()
                ));
            }
        }
    }
    let failed: std::collections::BTreeSet<&str> = failures
        .iter()
        .map(|f| f.split(" year").next().unwrap())
        .collect();
    let passing = law_runs().len() - failed.len();
    assert!(
        passing >= LAW_SEEDS_PASSING,
        "only {passing} of {} seeds keep different laws and levies: {failures:?}",
        law_runs().len()
    );
}

/// The traits are a tension, not an extinction (the lesson of M1).
#[test]
fn divergence_does_not_empty_the_island() {
    for run in runs() {
        let last = run.snapshots.last().unwrap();
        let living: u32 = last.population.iter().sum();
        let towns = inhabited(last).count();
        assert!(living >= 400, "seed {}: {living} people left", run.seed);
        assert!(
            towns >= 3,
            "seed {}: only {towns} towns inhabited",
            run.seed
        );
    }
}
