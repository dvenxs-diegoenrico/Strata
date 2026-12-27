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
const VOLCANO: CampaignOptions = CampaignOptions {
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

fn run(seed: u32, years: u32, options: CampaignOptions, evacuate: bool) -> World {
    let mut world = World::new_campaign_with_options(seed, 1_100, Difficulty::Historical, options);
    for _ in 0..years * DAYS {
        world.advance_day();
        if evacuate {
            for town in 0..5 {
                if world.can_evacuate(town).is_ok() {
                    world.evacuate(town).unwrap();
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
fn eruptions_and_evacuations_never_mint_or_burn_money() {
    let start = run(2, 0, VOLCANO, false).campaign().unwrap().total_coins();
    let world = run(2, 60, VOLCANO, true);
    let campaign = world.campaign().unwrap();
    assert!(campaign.volcano_totals().evacuations > 0);
    assert_eq!(campaign.total_coins(), start);
}

#[test]
fn signs_are_a_possibility_and_urgency_means_the_eruption_comes() {
    let world = run(2, 150, VOLCANO, false);
    let campaign = world.campaign().unwrap();
    let t = campaign.volcano_totals();
    assert!(t.false_alarms > 0 && t.eruptions > 0);
    let events: Vec<_> = campaign.events().collect();
    for urgent in events
        .iter()
        .filter(|e| e.text.starts_with("URGENTE: el volcán"))
    {
        let signs = events.iter().find(|e| Some(e.id) == urgent.cause).unwrap();
        assert!(signs.kind == EventKind::Volcano && signs.id < urgent.id);
        let erupted = events
            .iter()
            .any(|e| e.text.contains("entra en erupción") && e.cause == Some(urgent.id));
        assert!(
            erupted || urgent.day + 3 > campaign.day(),
            "urgent {urgent:?}"
        );
    }
    assert_eq!(
        events
            .iter()
            .filter(|e| e.text.starts_with("Temblores"))
            .count() as u32,
        t.signs
    );
}

#[test]
fn ash_hurts_the_yield_then_fertile_soil_helps() {
    let mut world = World::new_campaign_with_options(2, 1_100, Difficulty::Historical, VOLCANO);
    let (mut lowest, mut highest) = (0, 0);
    for _ in 0..200 * DAYS {
        world.advance_day();
        for town in 0..5 {
            let soil = world.campaign().unwrap().soil(town);
            lowest = lowest.min(soil);
            highest = highest.max(soil);
        }
    }
    assert!(lowest <= -40 + 10, "ash {lowest}");
    assert!(highest > 0, "fertile {highest}");
}

#[test]
fn evacuation_saves_lives_in_the_same_eruption() {
    let (mut open, mut walled) = (0, 0);
    for seed in 1..=4 {
        open += run(seed, 100, VOLCANO, false)
            .campaign()
            .unwrap()
            .volcano_totals()
            .dead;
        walled += run(seed, 100, VOLCANO, true)
            .campaign()
            .unwrap()
            .volcano_totals()
            .dead;
    }
    assert!(open > 0 && walled < open, "{walled} vs {open}");
}

#[test]
fn evacuation_needs_signs_of_the_volcano() {
    let mut world = run(2, 0, VOLCANO, false);
    assert!(world.evacuate(0).is_err());
    assert!(run(2, 1, BASE, false).can_evacuate(0).is_err());
}

#[test]
fn volcano_games_replay_exactly_and_earlier_versions_do_not_change() {
    let world = run(5, 100, VOLCANO, true);
    assert_eq!(version_of(&world), 25);
    let restored = replay::restore(&replay::encode(&world)).unwrap();
    let (a, b) = (world.campaign().unwrap(), restored.campaign().unwrap());
    assert!(b.volcano_enabled());
    assert_eq!(a.volcano_totals(), b.volcano_totals());
    assert_eq!(restored.towns(), world.towns());
    assert!(a.events().eq(b.events()));
    assert_eq!(version_of(&run(5, 3, BASE, false)), 24);
}

#[test]
fn a_forged_volcano_header_is_refused() {
    let world = run(
        5,
        1,
        CampaignOptions {
            epidemics: false,
            spoilage: false,
            floods: false,
            ..BASE
        },
        false,
    );
    let mut data = replay::encode(&world);
    let flags = u32::from_le_bytes(data[16..20].try_into().unwrap()) | 1 << 15;
    data[16..20].copy_from_slice(&flags.to_le_bytes());
    assert!(replay::restore(&data).is_err());
}
