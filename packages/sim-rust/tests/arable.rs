//! Arable land: fixed hectares, soil that wears out, and a harvest that grows with the square
//! root of land times labour.
use std::sync::OnceLock;
use strata_sim::campaign::{effective_labour, CampaignOptions, Difficulty, EventKind, SOIL_MAX};
use strata_sim::demo_world::{World, TOWN_COUNT};
use strata_sim::hash::Hasher;
use strata_sim::{audit, replay};

const DAYS: u32 = 336;
const ON: CampaignOptions = CampaignOptions {
    arable: true,
    ..CampaignOptions::GAME
};
const SEEDS: [u32; 4] = [1, 2, 3, 4];

fn game(seed: u32, years: u32, options: CampaignOptions) -> World {
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
    for _ in 0..years * DAYS {
        world.advance_day();
    }
    world
}

/// Four centuries with the layer.
fn centuries() -> &'static [World] {
    static RUNS: OnceLock<Vec<World>> = OnceLock::new();
    RUNS.get_or_init(|| {
        std::thread::scope(|scope| {
            let jobs = SEEDS.map(|seed| scope.spawn(move || game(seed, 100, ON)));
            jobs.into_iter().map(|job| job.join().unwrap()).collect()
        })
    })
}

#[test]
fn twice_the_hands_on_the_same_land_gather_1_41_times_the_grain() {
    // 400 hectares at 4 each are 100 standard plots.
    assert_eq!(effective_labour(400, 100_000, 4, 8), 100_000);
    assert_eq!(effective_labour(400, 200_000, 4, 8), 141_421);
    assert_eq!(effective_labour(400, 400_000, 4, 8), 200_000);
    // Twice the land does the same, until nobody can till more.
    assert_eq!(effective_labour(800, 100_000, 4, 8), 141_421);
    assert_eq!(effective_labour(8_000, 100_000, 4, 8), 141_421);
    assert_eq!(effective_labour(0, 100_000, 4, 8), 0);
    assert_eq!(effective_labour(400, 0, 4, 8), 0);
    let most = effective_labour(u32::MAX, u32::MAX, 4, 1_000);
    assert!(most > 0, "no overflow at the limits");
    let mut before = 0;
    for labour in (0..400_000).step_by(1_000) {
        let now = effective_labour(400, labour, 4, 8);
        assert!(now >= before, "more hands never gather less");
        before = now;
    }
}

#[test]
fn land_is_fixed_and_soil_stays_in_bounds_for_a_century() {
    for world in centuries() {
        let series = world.campaign().unwrap().economy_series();
        for row in series {
            for town in 0..TOWN_COUNT {
                assert!(row.hectares[town] > 0);
                assert_eq!(row.hectares[town], series[0].hectares[town]);
                assert!(row.soil[town] <= SOIL_MAX);
            }
        }
    }
}

/// Years of one town compared two by two: with clearly more workers per hectare the wage is lower.
#[test]
fn the_real_wage_falls_as_the_fields_fill() {
    let (mut pairs, mut lower) = (0u32, 0u32);
    for world in centuries() {
        let campaign = world.campaign().unwrap();
        for town in 0..TOWN_COUNT {
            let decades: Vec<(u64, u64)> = campaign
                .economy_series()
                .chunks(120)
                .map(|rows| {
                    let labour: u64 = rows.iter().map(|r| r.field_labour[town]).sum();
                    let grown: u64 = rows.iter().map(|r| r.grown[town]).sum();
                    (labour, grown * 10_000 / labour.max(1))
                })
                .filter(|(labour, _)| *labour > 0)
                .collect();
            for (i, a) in decades.iter().enumerate() {
                for b in &decades[i + 1..] {
                    let (few, many) = if a.0 < b.0 { (a, b) } else { (b, a) };
                    if many.0 * 2 >= few.0 * 3 {
                        pairs += 1;
                        lower += u32::from(many.1 < few.1);
                    }
                }
            }
        }
    }
    assert!(pairs > 100, "only {pairs} pairs to compare");
    assert!(lower * 10 >= pairs * 9, "lower in {lower} of {pairs} pairs");
}

#[test]
fn soil_events_are_caused_by_the_towns_harvest() {
    let mut seen = 0;
    for world in centuries() {
        let campaign = world.campaign().unwrap();
        for event in campaign.events().filter(|e| e.kind == EventKind::Soil) {
            let cause = campaign.event(event.cause.expect("a cause")).unwrap();
            assert_eq!(cause.kind, EventKind::Harvest);
            assert_eq!(cause.town, event.town);
            assert_eq!(cause.day, event.day);
            seen += 1;
        }
    }
    assert!(seen > 0, "no field ever wore out in four centuries");
}

#[test]
fn no_coin_is_made_or_lost_in_a_century() {
    for (world, seed) in centuries().iter().zip(SEEDS) {
        let start = game(seed, 0, ON).campaign().unwrap().total_coins();
        assert_eq!(world.campaign().unwrap().total_coins(), start);
    }
}

#[test]
fn seeds_audit_alike_in_parallel_and_in_sequence() {
    let run = |seed| audit::run_seed(seed, 15, Difficulty::Gentle, ON);
    let sequence = SEEDS.map(run);
    let parallel: Vec<_> = std::thread::scope(|scope| {
        let jobs = SEEDS.map(|seed| scope.spawn(move || run(seed)));
        jobs.into_iter().map(|job| job.join().unwrap()).collect()
    });
    for (a, b) in sequence.iter().zip(&parallel) {
        assert!(audit::diff(a, b).is_empty());
    }
}

#[test]
fn it_replays_exactly_and_is_flagged_in_extra_bit_19() {
    let world = &centuries()[0];
    let bytes = replay::encode(world);
    let extra = u32::from_le_bytes(bytes[28..32].try_into().unwrap());
    assert_eq!(extra >> 19 & 1, 1);
    let (restored, fidelity) = replay::restore_checked(&bytes).unwrap();
    assert_eq!(fidelity, replay::Fidelity::Verified);
    let (a, b) = (world.campaign().unwrap(), restored.campaign().unwrap());
    assert!(b.arable_enabled());
    assert_eq!(a.economy_series(), b.economy_series());
    assert!(a.events().eq(b.events()));

    // The same save with the flag forged off rebuilds another world, and the load says so.
    let mut forged = bytes[..bytes.len() - 8].to_vec();
    forged[28..32].copy_from_slice(&(extra & !(1 << 19)).to_le_bytes());
    for part in Hasher::default().bytes(&forged).digest_parts() {
        forged.extend_from_slice(&part.to_le_bytes());
    }
    let (_, fidelity) = replay::restore_checked(&forged).unwrap();
    assert_eq!(fidelity, replay::Fidelity::Diverged);
}

#[test]
fn games_and_all_leave_it_off() {
    assert!([CampaignOptions::GAME, CampaignOptions::ALL]
        .iter()
        .all(|options| !options.arable));
    let off = game(1, 1, CampaignOptions::GAME);
    let campaign = off.campaign().unwrap();
    assert!(!campaign.arable_enabled() && campaign.fields(0).is_none());
}

/// A chartered town farms part of its parent's land: hectares are shared out, never made.
#[test]
fn a_chartered_town_takes_its_fields_from_its_parent() {
    let world = game(
        42,
        100,
        CampaignOptions {
            charters: true,
            ..ON
        },
    );
    let campaign = world.campaign().unwrap();
    assert!(!campaign.charters().is_empty(), "no charter to look at");
    let series = campaign.economy_series();
    let total = |hectares: &[u32]| hectares.iter().sum::<u32>();
    for row in series {
        assert_eq!(total(&row.hectares), total(&series[0].hectares));
    }
    for charter in campaign.charters() {
        for town in [charter.town, charter.parent] {
            let fields = campaign.fields(town).unwrap();
            assert!(fields.hectares > 0 && fields.soil > 0 && fields.soil <= SOIL_MAX);
        }
    }
    let (restored, fidelity) = replay::restore_checked(&replay::encode(&world)).unwrap();
    assert_eq!(fidelity, replay::Fidelity::Verified);
    assert_eq!(
        restored.campaign().unwrap().economy_series(),
        campaign.economy_series()
    );
}
