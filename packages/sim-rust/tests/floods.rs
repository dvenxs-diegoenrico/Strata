use strata_sim::campaign::{CampaignOptions, Difficulty, EventKind};
use strata_sim::demo_world::World;
use strata_sim::replay;

const DAYS: u32 = 336;
const FUNERALS: CampaignOptions = CampaignOptions {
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
const FLOODS: CampaignOptions = CampaignOptions {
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
    ..FUNERALS
};

fn new(seed: u32) -> World {
    World::new_campaign_with_options(seed, 1_100, Difficulty::Historical, FLOODS)
}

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

/// Advance until the first flood that hits, optionally ordering dikes when it is announced.
/// Returns the grain lost.
fn first_loss(seed: u32, dikes: bool) -> (u32, u32) {
    let mut world = new(seed);
    for _ in 0..8 * DAYS {
        world.advance_day();
        if dikes {
            for town in 0..5 {
                if world.can_build_dikes(town).is_ok() {
                    world.build_dikes(town).unwrap();
                }
            }
        }
        let campaign = world.campaign().unwrap();
        if let Some(event) = campaign
            .events()
            .find(|e| e.kind == EventKind::Flood && e.text.contains("golpea"))
        {
            let percent = event
                .text
                .split("pierden ")
                .nth(1)
                .and_then(|rest| rest.split(' ').next())
                .and_then(|n| n.parse().ok())
                .unwrap();
            return (percent, event.day);
        }
    }
    panic!("no flood in 8 years");
}

#[test]
fn floods_and_dikes_never_mint_or_burn_money() {
    let start = new(2).campaign().unwrap().total_coins();
    let mut world = new(2);
    for _ in 0..30 * DAYS {
        world.advance_day();
        for town in 0..5 {
            if world.can_build_dikes(town).is_ok() {
                world.build_dikes(town).unwrap();
            }
        }
    }
    let campaign = world.campaign().unwrap();
    assert!(campaign.flood_totals().dikes_built > 0);
    assert_eq!(campaign.total_coins(), start);
}

#[test]
fn a_forecast_is_not_an_urgency_and_urgency_means_the_flood_comes() {
    let world = run(2, 40, FLOODS);
    let campaign = world.campaign().unwrap();
    let totals = campaign.flood_totals();
    assert!(totals.false_alarms > 0 && totals.floods > 0);
    let events: Vec<_> = campaign.events().collect();
    for urgent in events.iter().filter(|e| e.text.starts_with("URGENTE")) {
        let forecast = events.iter().find(|e| Some(e.id) == urgent.cause).unwrap();
        assert!(forecast.text.starts_with("Pronóstico") && forecast.id < urgent.id);
        let strike = events.iter().any(|e| {
            e.kind == EventKind::Flood && e.text.contains("golpea") && e.cause == Some(urgent.id)
        });
        assert!(
            strike || urgent.day + 3 > campaign.day(),
            "urgent {urgent:?}"
        );
    }
    let forecasts = events
        .iter()
        .filter(|e| e.text.starts_with("Pronóstico"))
        .count() as u32;
    assert_eq!(forecasts, totals.forecasts);
}

#[test]
fn dikes_cut_the_damage_of_the_same_flood() {
    let (open, day_open) = first_loss(2, false);
    let (walled, day_walled) = first_loss(2, true);
    assert_eq!(day_open, day_walled);
    assert!(walled * 100 <= open * 40, "{walled} vs {open}");
    assert!(walled < open);
}

#[test]
fn dikes_need_an_announced_flood() {
    let mut world = new(2);
    assert!(world.build_dikes(0).is_err());
    let off = run(2, 1, FUNERALS);
    assert!(off.can_build_dikes(0).is_err());
}

#[test]
fn flood_games_replay_exactly_with_orders_and_earlier_versions_do_not_change() {
    let mut world = new(5);
    for _ in 0..15 * DAYS {
        world.advance_day();
        for town in 0..5 {
            if world.can_build_dikes(town).is_ok() {
                world.build_dikes(town).unwrap();
            }
        }
    }
    assert_eq!(version_of(&world), 22);
    let restored = replay::restore(&replay::encode(&world)).unwrap();
    let (a, b) = (world.campaign().unwrap(), restored.campaign().unwrap());
    assert!(b.floods_enabled());
    assert_eq!(a.flood_totals(), b.flood_totals());
    assert_eq!(restored.towns(), world.towns());
    assert!(a.events().eq(b.events()));
    assert_eq!(version_of(&run(5, 3, FUNERALS)), 21);
}

#[test]
fn a_forged_flood_header_is_refused() {
    let world = run(
        5,
        1,
        CampaignOptions {
            funerals: false,
            ..FUNERALS
        },
    );
    let mut data = replay::encode(&world);
    let flags = u32::from_le_bytes(data[16..20].try_into().unwrap()) | 1 << 18;
    data[16..20].copy_from_slice(&flags.to_le_bytes());
    assert!(replay::restore(&data).is_err());
}
