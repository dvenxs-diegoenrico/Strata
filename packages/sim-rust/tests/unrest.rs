use strata_sim::campaign::{CampaignOptions, Difficulty, EventKind};
use strata_sim::demo_world::World;
use strata_sim::replay;

const DAYS: u32 = 336;
const REVOLT: CampaignOptions = CampaignOptions {
    careers: true,
    trade: true,
    state: true,
    justice: true,
    rumors: true,
    unrest: true,
    polity: false,
    council: false,
    rebellion: false,
    diplomacy: false,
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
const GOSSIP: CampaignOptions = CampaignOptions {
    unrest: false,
    polity: false,
    council: false,
    rebellion: false,
    diplomacy: false,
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
    ..REVOLT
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
fn riots_never_mint_or_burn_money() {
    for difficulty in [Difficulty::Gentle, Difficulty::Historical] {
        let start = World::new_campaign_with_options(5, 1_100, difficulty, REVOLT)
            .campaign()
            .unwrap()
            .total_coins();
        let world = run(5, 30, difficulty, REVOLT);
        let campaign = world.campaign().unwrap();
        assert!(campaign.unrest_totals().protests > 0);
        assert_eq!(campaign.total_coins(), start, "{difficulty:?}");
    }
}

#[test]
fn famine_makes_more_riots_than_plenty() {
    let (mut gentle, mut historical) = (0, 0);
    for seed in [1u32, 2, 3] {
        gentle += run(seed, 30, Difficulty::Gentle, REVOLT)
            .campaign()
            .unwrap()
            .unrest_totals()
            .riots;
        historical += run(seed, 30, Difficulty::Historical, REVOLT)
            .campaign()
            .unwrap()
            .unrest_totals()
            .riots;
    }
    assert!(historical > gentle, "{historical} vs {gentle}");
    assert!(historical > 0);
}

#[test]
fn unrest_events_chain_within_their_town() {
    let world = run(3, 30, Difficulty::Historical, REVOLT);
    let campaign = world.campaign().unwrap();
    let events: Vec<_> = campaign.events().collect();
    let unrest: Vec<_> = events
        .iter()
        .filter(|event| event.kind == EventKind::Unrest)
        .collect();
    assert!(unrest.len() > 10);
    for event in unrest {
        assert!(event.town.is_some());
        if let Some(cause) = event.cause {
            let before = events.iter().find(|e| e.id == cause).unwrap();
            assert_eq!(before.kind, EventKind::Unrest);
            assert_eq!(before.town, event.town);
            assert!(before.id < event.id);
        }
    }
}

#[test]
fn unrest_games_replay_exactly_and_earlier_versions_do_not_change() {
    let world = run(5, 10, Difficulty::Historical, REVOLT);
    assert_eq!(version_of(&world), 15);
    let restored = replay::restore(&replay::encode(&world)).unwrap();
    let (a, b) = (world.campaign().unwrap(), restored.campaign().unwrap());
    assert!(b.unrest_enabled());
    assert_eq!(a.unrest_totals(), b.unrest_totals());
    assert_eq!(restored.towns(), world.towns());
    assert!(a.events().eq(b.events()));
    let gossip = run(5, 4, Difficulty::Gentle, GOSSIP);
    assert_eq!(version_of(&gossip), 14);
    let campaign = gossip.campaign().unwrap();
    assert!(!campaign.unrest_enabled());
    assert!(campaign
        .events()
        .all(|event| event.kind != EventKind::Unrest));
}

#[test]
fn a_forged_unrest_header_is_refused() {
    let world = run(5, 1, Difficulty::Gentle, GOSSIP);
    let mut data = replay::encode(&world);
    let flags = u32::from_le_bytes(data[16..20].try_into().unwrap()) | 1 << 25;
    data[16..20].copy_from_slice(&flags.to_le_bytes());
    assert!(replay::restore(&data).is_err());
}
