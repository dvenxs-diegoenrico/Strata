//! Climate cycles (`data/world/climate.json`): the island's rain follows an irregular cycle that
//! ends in dry years, so droughts come together.
use strata_sim::campaign::{climate_year, CampaignOptions, ClimatePhase, Difficulty, EventKind};
use strata_sim::demo_world::{World, TOWN_COUNT};
use strata_sim::replay;

const DAYS: u32 = 336;
const ON: CampaignOptions = CampaignOptions::GAME;
const OFF: CampaignOptions = CampaignOptions {
    climate: false,
    ..CampaignOptions::GAME
};

/// Town-years in drought, in dry-phase years and in the others, over several seeds.
fn droughts(options: CampaignOptions) -> ([u32; 2], [u32; 2]) {
    let (mut dry, mut other) = ([0; 2], [0; 2]);
    for seed in 1..=4 {
        let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
        for year in 0..100 {
            for _ in 0..DAYS {
                world.advance_day();
            }
            // The year that has just been lived (the yearly rain is set on its first day).
            let tally = if year > 0 && climate_year(seed, year).phase == ClimatePhase::Dry {
                &mut dry
            } else {
                &mut other
            };
            let c = world.campaign().unwrap();
            for town in 0..TOWN_COUNT {
                let rain = c.weather_status(town).unwrap().rainfall_yield;
                tally[0] += u32::from(rain < 82);
                tally[1] += 1;
            }
        }
    }
    (dry, other)
}

/// With the cycle, droughts gather in the dry years; without it they fall anywhere.
#[test]
fn droughts_come_together_in_the_dry_years() {
    const { assert!(CampaignOptions::GAME.climate && CampaignOptions::ALL.climate) };
    let (dry, other) = droughts(ON);
    let (dry_rate, other_rate) = (dry[0] * 1_000 / dry[1], other[0] * 1_000 / other[1]);
    assert!(dry[1] >= 200, "{} town-years in dry years", dry[1]);
    assert!(
        dry_rate >= 80 && dry_rate >= other_rate * 5,
        "droughts per 1000 town-years: {dry_rate} in dry years, {other_rate} in the rest"
    );
    let (dry, other) = droughts(OFF);
    let (dry_rate, other_rate) = (dry[0] * 1_000 / dry[1], other[0] * 1_000 / other[1]);
    assert!(
        dry_rate < other_rate * 3 + 30,
        "without the cycle the same years are no drier: {dry_rate} against {other_rate}"
    );
}

/// The island is told when a dry year begins and when the rains return, each linked to the last.
#[test]
fn the_island_hears_of_dry_years_and_of_the_rains_returning() {
    let mut world = World::new_seeded_campaign(42, 1_100, Difficulty::Gentle, ON);
    for _ in 0..60 * DAYS {
        world.advance_day();
    }
    let c = world.campaign().unwrap();
    let turns: Vec<_> = c
        .events()
        .filter(|e| e.kind == EventKind::Weather && e.town.is_none())
        .collect();
    let dry = turns.iter().filter(|e| e.text.contains("año seco")).count();
    let wet = turns
        .iter()
        .filter(|e| e.text.contains("Vuelven las lluvias"))
        .count();
    assert!(
        dry >= 6 && wet >= 6,
        "{dry} dry turns and {wet} returns in sixty years"
    );
    let second = turns[1];
    assert_eq!(second.cause, Some(turns[0].id));
    assert_eq!(c.climate().unwrap(), climate_year(42, 60));
    assert_eq!(c.climate_forecast().unwrap(), climate_year(42, 61));
    // Without the layer there is no island-wide weather news and no climate to read.
    let mut plain = World::new_seeded_campaign(42, 1_100, Difficulty::Gentle, OFF);
    for _ in 0..20 * DAYS {
        plain.advance_day();
    }
    let p = plain.campaign().unwrap();
    assert!(p.climate().is_none() && p.climate_forecast().is_none());
    assert!(p
        .events()
        .all(|e| !(e.kind == EventKind::Weather && e.town.is_none())));
}

/// The rules ride in save layout 2 (extra flag bit 27) and a replay rebuilds the same weather.
#[test]
fn climate_survives_a_save() {
    for options in [ON, OFF] {
        let mut world = World::new_seeded_campaign(7, 1_100, Difficulty::Gentle, options);
        for _ in 0..40 * DAYS {
            world.advance_day();
        }
        let bytes = replay::encode(&world);
        let extra = u32::from_le_bytes(bytes[28..32].try_into().unwrap());
        assert_eq!(extra >> 27 & 1 == 1, options.climate);
        let (restored, fidelity) = replay::restore_checked(&bytes).unwrap();
        assert_eq!(fidelity, replay::Fidelity::Verified);
        let (a, b) = (world.campaign().unwrap(), restored.campaign().unwrap());
        assert_eq!(b.climate_enabled(), options.climate);
        for town in 0..TOWN_COUNT {
            assert_eq!(a.weather_status(town), b.weather_status(town));
        }
        assert_eq!(replay::encode(&restored), bytes);
    }
}
