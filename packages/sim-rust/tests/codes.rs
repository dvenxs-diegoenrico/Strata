use std::collections::BTreeSet;
use strata_sim::campaign::{CampaignOptions, Difficulty};
use strata_sim::demo_world::World;
use strata_sim::replay;

const DAYS: u32 = 336;
const BASE: CampaignOptions = CampaignOptions {
    careers: true,
    trade: true,
    state: true,
    justice: true,
    rumors: true,
    unrest: true,
    polity: true,
    council: true,
    rebellion: true,
    diplomacy: true,
    migration: true,
    funerals: true,
    floods: true,
    spoilage: true,
    epidemics: true,
    volcano: true,
    fire: true,
    damage: true,
    aftermath: true,
    economy: false,
    traits: false,
    codes: false,
    era_rules: false,
    discoveries: false,
    land: false,
    offices: false,
    later_eras: false,
    letters: false,
    politics: false,
    learned_health: false,
    treasury: false,
    posito: false,
    hamlets: false,
    building: false,
    husbandry: false,
    wounds: false,
    largesse: false,
    charters: false,
    districts: false,
    empty_hamlets: false,
    indexation: false,
    ecology: false,
    mint: false,
    price_signal: false,
    diseases: false,
    climate: false,
    diet: false,
    credit: false,
    choices: false,
    necessity: false,
    psyche: false,
};
const CODED: CampaignOptions = CampaignOptions {
    codes: true,
    ..BASE
};

fn run(seed: u32, years: u32, options: CampaignOptions) -> World {
    let mut world = World::new_campaign_with_options(seed, 1_100, Difficulty::Historical, options);
    for _ in 0..years * DAYS {
        world.advance_day();
    }
    world
}

#[test]
fn without_a_council_codes_are_neutral() {
    let base = CampaignOptions {
        council: false,
        rebellion: false,
        ..BASE
    };
    let (a, b) = (
        run(3, 20, base),
        run(
            3,
            20,
            CampaignOptions {
                codes: true,
                ..base
            },
        ),
    );
    assert!(a
        .campaign()
        .unwrap()
        .events()
        .eq(b.campaign().unwrap().events()));
    assert_eq!(a.towns(), b.towns());
}

#[test]
fn the_works_statute_is_a_real_lever_on_hazards() {
    let mut seen = BTreeSet::new();
    let mut world = World::new_campaign_with_options(2, 1_100, Difficulty::Historical, CODED);
    for day in 0..60 * DAYS {
        world.advance_day();
        if day % 28 == 0 {
            let campaign = world.campaign().unwrap();
            for town in 0..5 {
                seen.insert(campaign.code_effects(town));
            }
        }
    }
    assert!(
        seen.len() >= 2,
        "codes never differed between towns or years: {seen:?}"
    );
    assert!(seen
        .iter()
        .all(|&(fire, rebuild)| { [(70, 170), (100, 100), (120, 60)].contains(&(fire, rebuild)) }));
}

#[test]
fn codes_change_the_history_but_never_mint_or_burn_money() {
    let start = run(4, 0, CODED).campaign().unwrap().total_coins();
    let (plain, coded) = (run(4, 40, BASE), run(4, 40, CODED));
    assert_eq!(coded.campaign().unwrap().total_coins(), start);
    assert!(!plain
        .campaign()
        .unwrap()
        .events()
        .eq(coded.campaign().unwrap().events()));
}

#[test]
fn coded_games_replay_exactly_without_a_new_version() {
    let world = run(5, 30, CODED);
    let bytes = replay::encode(&world);
    let plain = replay::encode(&run(5, 3, BASE));
    assert_eq!(
        bytes[8..10],
        plain[8..10],
        "codes reuse the existing ruleset"
    );
    let restored = replay::restore(&bytes).unwrap();
    let (a, b) = (world.campaign().unwrap(), restored.campaign().unwrap());
    assert!(b.codes_enabled());
    assert!(a.events().eq(b.events()));
    assert_eq!(restored.towns(), world.towns());
    assert!(!replay::restore(&plain)
        .unwrap()
        .campaign()
        .unwrap()
        .codes_enabled());
}

#[test]
fn a_forged_codes_header_is_refused() {
    let world = run(
        5,
        1,
        CampaignOptions {
            council: false,
            rebellion: false,
            ..BASE
        },
    );
    let mut data = replay::encode(&world);
    let version = u32::from_le_bytes(data[8..12].try_into().unwrap()) | 1 << 17;
    data[8..12].copy_from_slice(&version.to_le_bytes());
    assert!(replay::restore(&data).is_err());
}
