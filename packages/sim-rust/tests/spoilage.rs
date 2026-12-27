use strata_sim::campaign::{CampaignOptions, Difficulty};
use strata_sim::demo_world::World;
use strata_sim::replay;

const DAYS: u32 = 336;
const FLOODS: CampaignOptions = CampaignOptions {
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
    spoilage: false,
    epidemics: false,
    volcano: false,
    fire: false,
    damage: false,
    aftermath: false,
    economy: false,
    traits: false,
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
    codes: false,
};
const SPOILAGE: CampaignOptions = CampaignOptions {
    spoilage: true,
    epidemics: false,
    volcano: false,
    fire: false,
    damage: false,
    aftermath: false,
    economy: false,
    traits: false,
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
    codes: false,
    ..FLOODS
};

fn run(seed: u32, years: u32, options: CampaignOptions) -> World {
    let mut world = World::new_campaign_with_options(seed, 1_100, Difficulty::Historical, options);
    for _ in 0..years * DAYS {
        world.advance_day();
    }
    world
}

fn version_of(world: &World) -> u32 {
    u32::from_le_bytes(replay::encode(world)[8..12].try_into().unwrap())
}

fn days_of_grain(world: &World, town: usize) -> u32 {
    let campaign = world.campaign().unwrap();
    world.towns()[town].grain / campaign.food_report(town).unwrap().demand.max(1)
}

#[test]
fn spoilage_never_touches_money() {
    let start = World::new_campaign_with_options(1, 1_100, Difficulty::Historical, SPOILAGE)
        .campaign()
        .unwrap()
        .total_coins();
    let world = run(1, 30, SPOILAGE);
    assert_eq!(world.campaign().unwrap().total_coins(), start);
}

#[test]
fn stores_stop_growing_without_limit() {
    let with = run(2, 25, SPOILAGE);
    let without = run(2, 25, FLOODS);
    let campaign = with.campaign().unwrap();
    for town in 0..5 {
        assert!(campaign.grain_spoiled(town) > 0);
        assert!(
            days_of_grain(&with, town) < 500,
            "town {town}: {} days",
            days_of_grain(&with, town)
        );
    }
    assert_eq!(without.campaign().unwrap().grain_spoiled(0), 0);
    let kept = |w: &World| (0..5).map(|t| days_of_grain(w, t)).sum::<u32>();
    assert!(kept(&with) < kept(&without));
}

#[test]
fn spoilage_games_replay_exactly_and_earlier_versions_do_not_change() {
    let world = run(5, 12, SPOILAGE);
    assert_eq!(version_of(&world), 23);
    let restored = replay::restore(&replay::encode(&world)).unwrap();
    assert!(restored.campaign().unwrap().spoilage_enabled());
    assert_eq!(restored.towns(), world.towns());
    for town in 0..5 {
        assert_eq!(
            restored.campaign().unwrap().grain_spoiled(town),
            world.campaign().unwrap().grain_spoiled(town)
        );
    }
    assert_eq!(version_of(&run(5, 3, FLOODS)), 22);
}

#[test]
fn a_forged_spoilage_header_is_refused() {
    let world = run(
        5,
        1,
        CampaignOptions {
            floods: false,
            ..FLOODS
        },
    );
    let mut data = replay::encode(&world);
    let flags = u32::from_le_bytes(data[16..20].try_into().unwrap()) | 1 << 17;
    data[16..20].copy_from_slice(&flags.to_le_bytes());
    assert!(replay::restore(&data).is_err());
}
