use strata_sim::campaign::{CampaignOptions, Difficulty, EventKind};
use strata_sim::demo_world::World;
use strata_sim::replay;

const DAYS: u32 = 336;
const DIPLOMACY: CampaignOptions = CampaignOptions {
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
    migration: false,
    funerals: false,
    floods: false,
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
const MIGRATION: CampaignOptions = CampaignOptions {
    migration: true,
    funerals: false,
    floods: false,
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
    ..DIPLOMACY
};

fn run(seed: u32, years: u32, difficulty: Difficulty, options: CampaignOptions) -> World {
    let mut world = World::new_campaign_with_options(seed, 1_100, difficulty, options);
    for _ in 0..years * DAYS {
        world.advance_day();
    }
    world
}

fn version_of(world: &World) -> u32 {
    u32::from_le_bytes(replay::encode(world)[8..12].try_into().unwrap())
}

#[test]
fn migration_never_mints_or_burns_money() {
    for (seed, difficulty) in [
        (1, Difficulty::Historical),
        (4, Difficulty::Historical),
        (2, Difficulty::Gentle),
    ] {
        let start = World::new_campaign_with_options(seed, 1_100, difficulty, MIGRATION)
            .campaign()
            .unwrap()
            .total_coins();
        let world = run(seed, 40, difficulty, MIGRATION);
        assert_eq!(
            world.campaign().unwrap().total_coins(),
            start,
            "seed {seed}"
        );
    }
}

#[test]
fn households_move_whole_and_town_counts_stay_true() {
    let mut moved = 0;
    for seed in [2u32, 4, 5] {
        let world = run(seed, 40, Difficulty::Historical, MIGRATION);
        moved += world.campaign().unwrap().migration_totals().people;
        let mut living = [0u32; 5];
        for (_, person) in world.people() {
            if person.died.is_none() {
                living[person.town] += 1;
            }
        }
        for (town, count) in living.iter().enumerate() {
            assert_eq!(
                *count,
                world.towns()[town].population,
                "seed {seed} town {town}"
            );
        }
    }
    assert!(moved > 0);
}

#[test]
fn every_departure_is_in_the_chronicle_with_a_cause_or_none() {
    let world = run(4, 40, Difficulty::Historical, MIGRATION);
    let campaign = world.campaign().unwrap();
    let totals = campaign.migration_totals();
    let events = campaign
        .events()
        .filter(|e| e.kind == EventKind::Relocation && e.text.contains("emigra"))
        .count() as u32;
    assert_eq!(events, totals.households);
    assert!(totals.people >= totals.households);
}

#[test]
fn without_the_rule_nobody_emigrates() {
    let world = run(4, 30, Difficulty::Historical, DIPLOMACY);
    assert_eq!(world.campaign().unwrap().migration_totals().households, 0);
}

#[test]
fn migration_games_replay_exactly_and_earlier_versions_do_not_change() {
    let world = run(5, 12, Difficulty::Historical, MIGRATION);
    assert_eq!(version_of(&world), 20);
    let restored = replay::restore(&replay::encode(&world)).unwrap();
    let (a, b) = (world.campaign().unwrap(), restored.campaign().unwrap());
    assert!(b.migration_enabled());
    assert_eq!(a.migration_totals(), b.migration_totals());
    assert_eq!(restored.towns(), world.towns());
    assert!(a.events().eq(b.events()));
    let earlier = run(5, 4, Difficulty::Gentle, DIPLOMACY);
    assert_eq!(version_of(&earlier), 19);
}

#[test]
fn a_forged_migration_header_is_refused() {
    let world = run(
        5,
        1,
        Difficulty::Gentle,
        CampaignOptions {
            diplomacy: false,
            ..DIPLOMACY
        },
    );
    let mut data = replay::encode(&world);
    let flags = u32::from_le_bytes(data[16..20].try_into().unwrap()) | 1 << 20;
    data[16..20].copy_from_slice(&flags.to_le_bytes());
    assert!(replay::restore(&data).is_err());
}
