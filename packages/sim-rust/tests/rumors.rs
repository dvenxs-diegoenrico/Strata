use strata_sim::campaign::{CampaignOptions, Difficulty, EventKind};
use strata_sim::demo_world::World;
use strata_sim::replay;

const DAYS: u32 = 336;
const GOSSIP: CampaignOptions = CampaignOptions {
    careers: true,
    trade: true,
    state: true,
    justice: true,
    rumors: true,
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
const LAW: CampaignOptions = CampaignOptions {
    rumors: false,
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
    ..GOSSIP
};

fn run(seed: u32, years: u32, options: CampaignOptions) -> World {
    let mut world = World::new_campaign_with_options(seed, 1_100, Difficulty::Gentle, options);
    for _ in 0..years * DAYS {
        world.advance_day();
    }
    world
}

fn version_of(world: &World) -> u32 {
    u32::from_le_bytes(replay::encode(world)[8..12].try_into().unwrap())
}

#[test]
fn rumors_never_move_money() {
    let start = World::new_campaign_with_options(5, 1_100, Difficulty::Gentle, GOSSIP)
        .campaign()
        .unwrap()
        .total_coins();
    let world = run(5, 25, GOSSIP);
    assert_eq!(world.campaign().unwrap().total_coins(), start);
}

#[test]
fn false_suspicions_start_and_are_believed() {
    let world = run(5, 25, GOSSIP);
    let totals = world.campaign().unwrap().rumor_totals();
    assert!(totals.started > 50, "{totals:?}");
    assert!(totals.false_started > 5, "{totals:?}");
    assert!(totals.false_believed > 5, "{totals:?}");
    assert!(totals.believed >= totals.false_believed);
}

#[test]
fn every_rumor_answers_a_crime() {
    let world = run(5, 15, GOSSIP);
    let campaign = world.campaign().unwrap();
    let events: Vec<_> = campaign.events().collect();
    let rumors: Vec<_> = events
        .iter()
        .filter(|event| event.kind == EventKind::Rumor)
        .collect();
    assert!(!rumors.is_empty());
    for rumor in rumors {
        let cause = events.iter().find(|e| Some(e.id) == rumor.cause).unwrap();
        assert!(matches!(cause.kind, EventKind::Crime | EventKind::Rumor));
        assert!(cause.id < rumor.id);
    }
}

#[test]
fn rumor_games_replay_exactly_and_earlier_versions_do_not_change() {
    let world = run(5, 8, GOSSIP);
    assert_eq!(version_of(&world), 14);
    let restored = replay::restore(&replay::encode(&world)).unwrap();
    let (a, b) = (world.campaign().unwrap(), restored.campaign().unwrap());
    assert!(b.rumors_enabled() && b.justice_enabled());
    assert_eq!(a.rumor_totals(), b.rumor_totals());
    assert_eq!(a.tales(), b.tales());
    assert!(a.events().eq(b.events()));
    let law = run(5, 4, LAW);
    assert_eq!(version_of(&law), 13);
    let campaign = law.campaign().unwrap();
    assert!(!campaign.rumors_enabled() && campaign.tales().is_empty());
    assert!(campaign
        .events()
        .all(|event| event.kind != EventKind::Rumor));
}

#[test]
fn rumors_without_the_law_header_are_refused() {
    let world = run(5, 1, LAW);
    let mut data = replay::encode(&world);
    let flags = u32::from_le_bytes(data[16..20].try_into().unwrap()) | 1 << 26;
    data[16..20].copy_from_slice(&flags.to_le_bytes());
    assert!(replay::restore(&data).is_err());
}

#[test]
fn rumors_lower_how_the_innocent_are_seen() {
    // Same crimes, same seed: the rumor game must leave more people thinking badly of someone.
    let (mut with, mut without) = (0i64, 0i64);
    for seed in [1u32, 2, 3] {
        for (options, total) in [(GOSSIP, &mut with), (LAW, &mut without)] {
            let world = run(seed, 20, options);
            let campaign = world.campaign().unwrap();
            for id in 0..world.people().len() {
                *total += i64::from(campaign.standing(id)[1].min(0));
            }
        }
    }
    assert!(with < without, "{with} vs {without}");
}
