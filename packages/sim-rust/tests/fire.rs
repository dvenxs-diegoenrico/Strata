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
    epidemics: true,
    volcano: true,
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
const FIRE: CampaignOptions = CampaignOptions { fire: true, ..BASE };

fn run(seed: u32, years: u32, options: CampaignOptions, firebreaks: bool) -> World {
    let mut world = World::new_campaign_with_options(seed, 1_100, Difficulty::Historical, options);
    for _ in 0..years * DAYS {
        world.advance_day();
        if firebreaks {
            for town in 0..5 {
                if world.can_cut_firebreak(town).is_ok() {
                    world.cut_firebreak(town).unwrap();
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
fn fires_and_firebreaks_never_mint_or_burn_money() {
    let start = run(2, 0, FIRE, false).campaign().unwrap().total_coins();
    let world = run(2, 30, FIRE, true);
    let campaign = world.campaign().unwrap();
    assert!(campaign.fire_totals().firebreaks > 0);
    assert_eq!(campaign.total_coins(), start);
}

#[test]
fn a_warning_is_a_possibility_and_urgency_means_the_fire_comes() {
    let world = run(2, 40, FIRE, false);
    let campaign = world.campaign().unwrap();
    let t = campaign.fire_totals();
    assert!(t.false_alarms > 0 && t.fires > 0);
    let events: Vec<_> = campaign.events().collect();
    for urgent in events
        .iter()
        .filter(|e| e.text.starts_with("URGENTE: el fuego"))
    {
        let warning = events.iter().find(|e| Some(e.id) == urgent.cause).unwrap();
        assert!(warning.kind == EventKind::Fire && warning.id < urgent.id);
        let burnt = events
            .iter()
            .any(|e| e.text.contains("incendio golpea") && e.cause == Some(urgent.id));
        assert!(
            burnt || urgent.day + 2 > campaign.day(),
            "urgent {urgent:?}"
        );
    }
}

#[test]
fn a_burnt_town_is_safe_for_the_fuel_years() {
    let world = run(3, 60, FIRE, false);
    let campaign = world.campaign().unwrap();
    let mut last: [Option<u32>; 5] = [None; 5];
    for e in campaign
        .events()
        .filter(|e| e.text.contains("incendio golpea"))
    {
        let town = e.town.unwrap();
        if let Some(prev) = last[town] {
            assert!(
                e.day >= prev + 5 * DAYS,
                "fire at {town} after {} days",
                e.day - prev
            );
        }
        last[town] = Some(e.day);
    }
}

#[test]
fn firebreaks_save_grain_and_lives_with_the_same_seed() {
    let (mut open, mut cut, mut open_dead, mut cut_dead) = (0, 0, 0, 0);
    for seed in 1..=4 {
        let a = run(seed, 40, FIRE, false).campaign().unwrap().fire_totals();
        let b = run(seed, 40, FIRE, true).campaign().unwrap().fire_totals();
        open += a.grain_lost;
        cut += b.grain_lost;
        open_dead += a.dead;
        cut_dead += b.dead;
        assert!(b.grain_saved > 0);
    }
    assert!(
        cut < open && cut_dead < open_dead,
        "{cut}/{open} {cut_dead}/{open_dead}"
    );
}

#[test]
fn firebreaks_need_an_announced_fire() {
    let mut world = run(2, 0, FIRE, false);
    assert!(world.cut_firebreak(0).is_err());
    assert!(run(2, 1, BASE, false).can_cut_firebreak(0).is_err());
}

#[test]
fn fire_games_replay_exactly_and_earlier_versions_do_not_change() {
    let world = run(5, 40, FIRE, true);
    assert_eq!(version_of(&world), 26);
    let restored = replay::restore(&replay::encode(&world)).unwrap();
    let (a, b) = (world.campaign().unwrap(), restored.campaign().unwrap());
    assert!(b.fire_enabled());
    assert_eq!(a.fire_totals(), b.fire_totals());
    assert_eq!(restored.towns(), world.towns());
    assert!(a.events().eq(b.events()));
    assert_eq!(version_of(&run(5, 3, BASE, false)), 25);
}

#[test]
fn a_forged_fire_header_is_refused() {
    let world = run(
        5,
        1,
        CampaignOptions {
            volcano: false,
            epidemics: false,
            spoilage: false,
            floods: false,
            ..BASE
        },
        false,
    );
    let mut data = replay::encode(&world);
    let flags = u32::from_le_bytes(data[16..20].try_into().unwrap()) | 1 << 14;
    data[16..20].copy_from_slice(&flags.to_le_bytes());
    assert!(replay::restore(&data).is_err());
}
