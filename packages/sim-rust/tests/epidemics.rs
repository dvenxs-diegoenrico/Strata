use strata_sim::campaign::{CampaignOptions, Difficulty, EventKind};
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
const EPIDEMICS: CampaignOptions = CampaignOptions {
    epidemics: true,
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
    ..BASE
};

fn run(seed: u32, years: u32, options: CampaignOptions, quarantine: bool) -> World {
    let mut world = World::new_campaign_with_options(seed, 1_100, Difficulty::Historical, options);
    for _ in 0..years * DAYS {
        world.advance_day();
        if quarantine {
            for town in 0..5 {
                if world.can_quarantine(town).is_ok() {
                    world.quarantine(town).unwrap();
                }
            }
        }
    }
    world
}

fn version_of(world: &World) -> u32 {
    u32::from_le_bytes(replay::encode(world)[8..12].try_into().unwrap())
}

#[test]
fn epidemics_and_quarantines_never_mint_or_burn_money() {
    let start = run(2, 0, EPIDEMICS, false)
        .campaign()
        .unwrap()
        .total_coins();
    let world = run(2, 20, EPIDEMICS, true);
    let campaign = world.campaign().unwrap();
    assert!(campaign.epidemic_totals().quarantines > 0);
    assert_eq!(campaign.total_coins(), start);
}

#[test]
fn sir_counts_are_consistent_and_a_warning_is_only_a_possibility() {
    let world = run(2, 30, EPIDEMICS, false);
    let campaign = world.campaign().unwrap();
    let t = campaign.epidemic_totals();
    assert!(t.outbreaks > 0 && t.averted > 0 && t.dead > 0);
    // Nobody is infected twice: every case ended in death, recovery or is still sick.
    assert!(t.infected >= t.recovered + t.dead);
    assert_eq!(campaign.immune_count() as u32, t.recovered);
    let events: Vec<_> = campaign.events().collect();
    for outbreak in events.iter().filter(|e| e.text.starts_with("Brote en")) {
        let warning = events
            .iter()
            .find(|e| Some(e.id) == outbreak.cause)
            .unwrap();
        assert!(warning.kind == EventKind::Epidemic && warning.id < outbreak.id);
    }
}

#[test]
fn quarantine_reduces_the_spread() {
    let (mut free, mut shut) = (0, 0);
    for seed in 1..=4 {
        free += run(seed, 12, EPIDEMICS, false)
            .campaign()
            .unwrap()
            .epidemic_totals()
            .infected;
        shut += run(seed, 12, EPIDEMICS, true)
            .campaign()
            .unwrap()
            .epidemic_totals()
            .infected;
    }
    assert!(shut < free, "{shut} vs {free}");
}

#[test]
fn quarantine_needs_a_started_outbreak() {
    let mut world = run(2, 0, EPIDEMICS, false);
    assert!(world.quarantine(0).is_err());
    let off = run(2, 1, BASE, false);
    assert!(off.can_quarantine(0).is_err());
}

#[test]
fn epidemic_games_replay_exactly_with_orders_and_earlier_versions_do_not_change() {
    let world = run(5, 12, EPIDEMICS, true);
    assert_eq!(version_of(&world), 24);
    let restored = replay::restore(&replay::encode(&world)).unwrap();
    let (a, b) = (world.campaign().unwrap(), restored.campaign().unwrap());
    assert!(b.epidemics_enabled());
    assert_eq!(a.epidemic_totals(), b.epidemic_totals());
    assert_eq!(restored.towns(), world.towns());
    assert!(a.events().eq(b.events()));
    assert_eq!(version_of(&run(5, 3, BASE, false)), 23);
}

#[test]
fn a_forged_epidemic_header_is_refused() {
    let world = run(
        5,
        1,
        CampaignOptions {
            spoilage: false,
            floods: false,
            ..BASE
        },
        false,
    );
    let mut data = replay::encode(&world);
    let flags = u32::from_le_bytes(data[16..20].try_into().unwrap()) | 1 << 16;
    data[16..20].copy_from_slice(&flags.to_le_bytes());
    assert!(replay::restore(&data).is_err());
}
