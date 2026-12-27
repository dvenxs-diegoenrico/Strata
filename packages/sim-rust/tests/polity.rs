use strata_sim::campaign::{CampaignOptions, Difficulty, EventKind};
use strata_sim::demo_world::{World, TOWN_COUNT};
use strata_sim::replay;

const DAYS: u32 = 336;
const REALM: CampaignOptions = CampaignOptions {
    careers: true,
    trade: true,
    state: true,
    justice: true,
    rumors: true,
    unrest: true,
    polity: true,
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
const REVOLT: CampaignOptions = CampaignOptions {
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
    ..REALM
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
fn government_never_mints_or_burns_money() {
    for difficulty in [Difficulty::Gentle, Difficulty::Historical] {
        let start = World::new_campaign_with_options(5, 1_100, difficulty, REALM)
            .campaign()
            .unwrap()
            .total_coins();
        let world = run(5, 30, difficulty, REALM);
        assert_eq!(world.campaign().unwrap().total_coins(), start);
    }
}

#[test]
fn every_town_is_always_ruled_by_someone_alive() {
    let world = run(3, 40, Difficulty::Historical, REALM);
    let campaign = world.campaign().unwrap();
    for town in 0..TOWN_COUNT {
        let seat = campaign.seat(town).expect("a seat");
        // The seat is refreshed monthly, so a ruler can have died inside the last month only.
        let died = world
            .people()
            .find(|(id, _)| *id == seat.ruler)
            .unwrap()
            .1
            .died;
        assert!(
            died.is_none_or(|month| world.month() - month <= 1),
            "town {town}: ruler died in month {died:?}, now {}",
            world.month()
        );
        assert!(seat.legitimacy <= 1_000);
    }
}

#[test]
fn famine_deposes_more_rulers_than_plenty_and_each_deposition_names_its_cause() {
    let (mut gentle, mut historical) = (0, 0);
    for seed in [1u32, 2, 3] {
        gentle += run(seed, 30, Difficulty::Gentle, REALM)
            .campaign()
            .unwrap()
            .polity_totals()
            .depositions;
        let world = run(seed, 30, Difficulty::Historical, REALM);
        let campaign = world.campaign().unwrap();
        historical += campaign.polity_totals().depositions;
        let events: Vec<_> = campaign.events().collect();
        for event in events
            .iter()
            .filter(|e| e.kind == EventKind::Politics && e.text.contains("depuesto"))
        {
            let cause = events.iter().find(|e| Some(e.id) == event.cause);
            assert!(cause.is_some_and(|c| c.kind == EventKind::Unrest && c.id < event.id));
        }
    }
    assert!(historical > gentle, "{historical} vs {gentle}");
}

#[test]
fn government_games_replay_exactly_and_earlier_versions_do_not_change() {
    let world = run(5, 10, Difficulty::Historical, REALM);
    assert_eq!(version_of(&world), 16);
    let restored = replay::restore(&replay::encode(&world)).unwrap();
    let (a, b) = (world.campaign().unwrap(), restored.campaign().unwrap());
    assert!(b.polity_enabled());
    assert_eq!(a.polity_totals(), b.polity_totals());
    for town in 0..TOWN_COUNT {
        assert_eq!(a.seat(town), b.seat(town));
    }
    assert_eq!(restored.towns(), world.towns());
    assert!(a.events().eq(b.events()));
    let earlier = run(5, 4, Difficulty::Gentle, REVOLT);
    assert_eq!(version_of(&earlier), 15);
    let campaign = earlier.campaign().unwrap();
    assert!(!campaign.polity_enabled() && campaign.seat(0).is_none());
    assert!(campaign
        .events()
        .all(|event| event.kind != EventKind::Politics));
}

#[test]
fn a_forged_government_header_is_refused() {
    let world = run(5, 1, Difficulty::Gentle, REVOLT);
    let mut data = replay::encode(&world);
    let flags = u32::from_le_bytes(data[16..20].try_into().unwrap()) | 1 << 24;
    data[16..20].copy_from_slice(&flags.to_le_bytes());
    assert!(replay::restore(&data).is_err());
}
