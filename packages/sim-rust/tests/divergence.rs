//! M2: the towns must not turn into five copies of one town. A century, every layer. The thresholds
//! were set after measuring (docs/PROGRESS.md, M2) and are never relaxed to pass.
//!
//! Since 2026-12-25 (agreed with the user, docs/PROGRESS.md) every difference check runs on 24
//! seeds and must hold in a set number of them: on three seeds a check only said whether those
//! seeds were lucky. Laws are checked in a new form too: a snapshot count of statute sets rewarded
//! dying towns (a hamlet of 20 keeps odd laws), so it now asks that towns differ in what they hold
//! (statutes plus techniques) and that their laws keep moving. Survival stays on three seeds.
use std::collections::BTreeSet;
use std::sync::OnceLock;
use strata_sim::calendar::HOURS_PER_YEAR;
use strata_sim::campaign::{CampaignOptions, Difficulty};
use strata_sim::demo_world::{World, TOWN_COUNT};

const SEEDS: std::ops::RangeInclusive<u32> = 1..=24;
/// Seeds for the survival check.
const SURVIVAL_SEEDS: std::ops::RangeInclusive<u32> = 1..=3;
const CHECKPOINTS: [u32; 2] = [50, 100];
/// Each check and the number of the 24 seeds that must pass it, at every checkpoint unless it says.
/// Population is checked at year 50 only since indexation (2026-12-27, agreed with the user): at
/// year 100 it rewarded towns that collapse, and fewer do. It was 17 of 24 at both years.
///
/// Since 2026-12-29 (agreed with the user, docs/PROGRESS.md) it runs on 48 islands and asks for 44: on
/// 24 it hung on one lucky island. The game passes 45 of 48 with fending and shelter and without them.
///
/// Since 2026-12-30 (agreed with the user, docs/PROGRESS.md) it asks for 41: over 182 islands 92 % pass,
/// 168 without family workshops and 167 with them, so 48 give 44 on average and that limit failed by luck.
const POPULATION_SEEDS_PASSING: usize = 41;
const POPULATION_SEEDS: std::ops::RangeInclusive<u32> = 1..=48;
const WEALTH_SEEDS_PASSING: usize = 23;
const PROFILE_SEEDS_PASSING: usize = 22;
const LIVING_SEEDS_PASSING: usize = 23;
/// A metric differs between towns when its range is at least this share of its maximum.
const RANGE_PERMILLE: u64 = 300;
/// Statute sets the towns must pass through between years 50 and 100.
const LIVING_SETS: usize = 5;

/// What one seed's century shows.
struct Run {
    seed: u32,
    /// Range of wealth per head over the inhabited towns, per checkpoint.
    wealth: [u64; 2],
    /// Different (statutes, techniques) profiles over the inhabited towns, per checkpoint.
    profiles: [usize; 2],
    /// Statute sets seen in the towns from year 50 to 100, sampled yearly.
    seen: usize,
    /// People and inhabited towns at the end.
    living: u32,
    towns: usize,
}

/// Relative range of a metric, in thousandths of its maximum.
fn range_permille(values: impl Iterator<Item = u64>) -> u64 {
    let values: Vec<u64> = values.collect();
    let (max, min) = (
        values.iter().copied().max().unwrap_or(0),
        values.iter().copied().min().unwrap_or(0),
    );
    (max - min) * 1_000 / max.max(1)
}

fn simulate(seed: u32) -> Run {
    let mut world =
        World::new_campaign_with_options(seed, 1_100, Difficulty::Gentle, CampaignOptions::ALL);
    let mut run = Run {
        seed,
        wealth: [0; 2],
        profiles: [0; 2],
        seen: 0,
        living: 0,
        towns: 0,
    };
    let mut seen = BTreeSet::new();
    for year in 1..=100 {
        while world.tick() < year * HOURS_PER_YEAR && !world.finished() {
            world.advance_day();
        }
        let campaign = world.campaign().unwrap();
        let people = |t: usize| world.towns()[t].population;
        let inhabited: Vec<usize> = (0..TOWN_COUNT).filter(|&t| people(t) > 0).collect();
        if year >= 50 {
            seen.extend(
                inhabited
                    .iter()
                    .filter_map(|&t| campaign.seat(t))
                    .map(|s| s.laws),
            );
        }
        if let Some(at) = CHECKPOINTS.iter().position(|&c| c == year) {
            run.wealth[at] = range_permille(
                inhabited
                    .iter()
                    .map(|&t| campaign.town_wealth(t) / u64::from(people(t))),
            );
            let held: BTreeSet<([u8; 4], Vec<&str>)> = inhabited
                .iter()
                .map(|&t| {
                    let laws = campaign.seat(t).map_or([0; 4], |s| s.laws);
                    (laws, campaign.techniques(t))
                })
                .collect();
            run.profiles[at] = held.len();
        }
        if year == 100 {
            run.living = inhabited.iter().map(|&t| people(t)).sum();
            run.towns = inhabited.len();
        }
    }
    run.seen = seen.len();
    run
}

fn runs() -> &'static [Run] {
    static RUNS: OnceLock<Vec<Run>> = OnceLock::new();
    RUNS.get_or_init(|| {
        let handles: Vec<_> = SEEDS
            .map(|seed| std::thread::spawn(move || simulate(seed)))
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    })
}

/// Seeds failing a check, with what they showed; asserts at most `24 - passing` of them.
fn at_least(passing: usize, what: &str, fails: impl Fn(&Run) -> Option<String>) {
    let failing: Vec<String> = runs()
        .iter()
        .filter_map(|run| fails(run).map(|why| format!("seed {}: {why}", run.seed)))
        .collect();
    let ok = runs().len() - failing.len();
    assert!(
        ok >= passing,
        "{what}: only {ok} of {} seeds pass (need {passing}): {failing:?}",
        runs().len()
    );
}

/// The range of population between the inhabited towns after fifty years.
fn population_range(seed: u32) -> u64 {
    let mut world =
        World::new_campaign_with_options(seed, 1_100, Difficulty::Gentle, CampaignOptions::ALL);
    while world.tick() < 50 * HOURS_PER_YEAR {
        world.advance_day();
    }
    let people = world.towns().iter().map(|town| u64::from(town.population));
    range_permille(people.filter(|&people| people > 0))
}

#[test]
fn towns_differ_in_population_at_year_50() {
    let ranges: Vec<_> = std::thread::scope(|scope| {
        let runs = POPULATION_SEEDS.map(|seed| scope.spawn(move || (seed, population_range(seed))));
        let runs: Vec<_> = runs.collect();
        runs.into_iter().map(|run| run.join().unwrap()).collect()
    });
    let alike: Vec<_> = ranges
        .iter()
        .filter(|(_, range)| *range < RANGE_PERMILLE)
        .collect();
    assert!(
        ranges.len() - alike.len() >= POPULATION_SEEDS_PASSING,
        "too alike, (seed, range ‰): {alike:?}"
    );
}

#[test]
fn towns_differ_in_wealth_at_years_50_and_100() {
    at_least(WEALTH_SEEDS_PASSING, "wealth per head", |run| {
        run.wealth
            .iter()
            .any(|&r| r < RANGE_PERMILLE)
            .then(|| format!("range {:?} ‰", run.wealth))
    });
}

/// Towns differ in what they hold, statutes and techniques, at years 50 and 100.
#[test]
fn towns_differ_in_laws_or_knowledge_at_years_50_and_100() {
    at_least(PROFILE_SEEDS_PASSING, "different towns", |run| {
        run.profiles
            .iter()
            .any(|&p| p < 3)
            .then(|| format!("{:?} profiles", run.profiles))
    });
}

/// Laws keep moving: the towns pass through several statute sets in the second half century.
#[test]
fn laws_keep_moving_from_year_50_to_100() {
    at_least(LIVING_SEEDS_PASSING, "living laws", |run| {
        (run.seen < LIVING_SETS).then(|| format!("{} statute sets", run.seen))
    });
}

/// The traits are a tension, not an extinction (the lesson of M1).
#[test]
fn divergence_does_not_empty_the_island() {
    for run in runs()
        .iter()
        .filter(|run| SURVIVAL_SEEDS.contains(&run.seed))
    {
        assert!(
            run.living >= 400,
            "seed {}: {} people left",
            run.seed,
            run.living
        );
        assert!(
            run.towns >= 3,
            "seed {}: only {} towns inhabited",
            run.seed,
            run.towns
        );
    }
}
