//! M1 acceptance: a century with the game's options must have tension. These fail on the flat
//! economy measured in docs/MEDICION_BASE.md and pass once the `economy` layer is part of
//! `CampaignOptions::ALL`. Thresholds are provisional and get pinned with the calibration.
use std::sync::OnceLock;
use strata_sim::calendar::{DAYS_PER_MONTH, MONTHS_PER_YEAR};
use strata_sim::campaign::{CampaignOptions, Difficulty};
use strata_sim::demo_world::{World, TOWN_COUNT};

const SEEDS: [u32; 3] = [1, 2, 3];
const CENTURY_DAYS: u32 = 100 * MONTHS_PER_YEAR * DAYS_PER_MONTH;
const FLOOR: u32 = 20;
const HOARD_DAYS: u64 = 240;

struct Century {
    seed: u32,
    harvest_percent: u64,
    above_floor_percent: u64,
    hoarding_percent: u64,
    no_grain: u32,
    unaffordable: u32,
    rows_with_spread: usize,
    coins: (u64, u64),
    survivors: u32,
}

fn simulate(seed: u32, options: CampaignOptions) -> Century {
    let mut world = World::new_campaign_with_options(seed, 1_100, Difficulty::Gentle, options);
    let start = world.campaign().unwrap().total_coins();
    for _ in 0..CENTURY_DAYS {
        world.advance_day();
    }
    let campaign = world.campaign().unwrap();
    let series = campaign.economy_series();
    let produced: u64 = series.iter().flat_map(|row| row.produced).sum();
    let demand: u64 = series.iter().flat_map(|row| row.demand).sum();
    let cells = (series.len() * TOWN_COUNT) as u64;
    let above = series
        .iter()
        .flat_map(|row| row.price)
        .filter(|&price| price * 10 > FLOOR * 11)
        .count() as u64;
    let hoarding = series
        .iter()
        .flat_map(|row| (0..TOWN_COUNT).map(|t| row.reserve_days(t)))
        .filter(|&days| days > HOARD_DAYS)
        .count() as u64;
    let rows_with_spread = (0..TOWN_COUNT)
        .filter(|&a| {
            let row: Vec<i32> = (0..TOWN_COUNT)
                .filter(|&b| b != a)
                .map(|b| campaign.relation(a, b))
                .collect();
            row.iter().max().unwrap() - row.iter().min().unwrap() >= 10
        })
        .count();
    let hunger = campaign.hunger_deaths();
    Century {
        seed,
        harvest_percent: 100 * produced / demand.max(1),
        above_floor_percent: 100 * above / cells.max(1),
        hoarding_percent: 100 * hoarding / cells.max(1),
        no_grain: hunger.no_grain,
        unaffordable: hunger.unaffordable,
        rows_with_spread,
        coins: (start, campaign.total_coins()),
        survivors: world.towns().iter().map(|t| t.population).sum(),
    }
}

fn centuries() -> &'static [Century] {
    static RUNS: OnceLock<Vec<Century>> = OnceLock::new();
    RUNS.get_or_init(|| {
        std::thread::scope(|scope| {
            let jobs: Vec<_> = SEEDS
                .iter()
                .map(|&seed| scope.spawn(move || simulate(seed, CampaignOptions::ALL)))
                .collect();
            jobs.into_iter().map(|job| job.join().unwrap()).collect()
        })
    })
}

#[test]
fn the_harvest_tracks_consumption() {
    for run in centuries() {
        assert!(
            // 112, not 110 (approved by the user, 2026-12-25): over 24 seeds the island lands at
            // 104-111 %, so any new layer tips a seed past 110. Ecology did (seed 2: 111 %).
            (100..=112).contains(&run.harvest_percent),
            "seed {}: harvest is {} % of consumption over the century",
            run.seed,
            run.harvest_percent
        );
    }
}

#[test]
fn prices_leave_the_floor() {
    for run in centuries() {
        assert!(
            run.above_floor_percent >= 30,
            "seed {}: only {} % of town-months priced above the floor",
            run.seed,
            run.above_floor_percent
        );
    }
}

#[test]
fn no_town_sits_on_a_hoard() {
    for run in centuries() {
        assert!(
            run.hoarding_percent <= 20,
            "seed {}: {} % of town-months hold more than {HOARD_DAYS} days of grain",
            run.seed,
            run.hoarding_percent
        );
    }
}

/// Hunger deaths over the three centuries, without grain and beside bread too dear.
fn starved(runs: &[Century]) -> (u32, u32) {
    runs.iter().fold((0, 0), |(a, b), run| {
        assert!(
            run.no_grain + run.unaffordable > 0,
            "seed {}: nobody starved in a century",
            run.seed
        );
        (a + run.no_grain, b + run.unaffordable)
    })
}

/// While each town had only its own grain, both causes killed. Provision (2026-12-28, asked by the
/// user: grain comes to a town without it) is there to end the first, so this looks without it
/// and asks that with it most of those deaths are gone.
#[test]
fn people_starve_from_both_causes_until_grain_travels() {
    let alone = CampaignOptions {
        provision: false,
        ..CampaignOptions::ALL
    };
    let before = std::thread::scope(|scope| {
        let jobs = SEEDS.map(|seed| scope.spawn(move || simulate(seed, alone)));
        jobs.map(|job| job.join().unwrap())
    });
    let (no_grain, unaffordable) = starved(&before);
    let total = no_grain + unaffordable;
    assert!(
        no_grain * 10 >= total && unaffordable * 10 >= total,
        "hunger deaths: {no_grain} without grain, {unaffordable} unaffordable (each needs >= 10 %)"
    );
    let (now, _) = starved(centuries());
    assert!(
        now * 4 < no_grain,
        "{no_grain} without grain before, {now} now"
    );
}

#[test]
fn towns_do_not_all_feel_the_same_about_each_other() {
    for run in centuries() {
        assert!(
            run.rows_with_spread >= 4,
            "seed {}: only {} of 5 towns tell their neighbours apart",
            run.seed,
            run.rows_with_spread
        );
    }
}

#[test]
fn money_is_conserved_over_the_century() {
    for run in centuries() {
        assert_eq!(run.coins.0, run.coins.1, "seed {}", run.seed);
    }
}

/// Scarcity must hurt, not end the island: the layer is a tension, not an extinction.
#[test]
fn scarcity_does_not_empty_the_island() {
    for run in centuries() {
        assert!(
            run.survivors >= 400,
            "seed {}: only {} people left after a century",
            run.seed,
            run.survivors
        );
    }
}
