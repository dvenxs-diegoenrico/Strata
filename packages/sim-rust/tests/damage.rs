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
const DAMAGE: CampaignOptions = CampaignOptions {
    damage: true,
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
const FIRE_ONLY: CampaignOptions = CampaignOptions {
    careers: false,
    trade: false,
    justice: false,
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
    damage: true,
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
const EPIDEMIC_ONLY: CampaignOptions = CampaignOptions {
    fire: false,
    epidemics: true,
    ..FIRE_ONLY
};

fn run(seed: u32, years: u32, options: CampaignOptions, defend: bool) -> World {
    let mut world = World::new_campaign_with_options(seed, 1_100, Difficulty::Historical, options);
    for _ in 0..years * DAYS {
        world.advance_day();
        if defend {
            for town in 0..5 {
                if world.can_build_dikes(town).is_ok() {
                    world.build_dikes(town).unwrap();
                }
                if world.can_cut_firebreak(town).is_ok() {
                    world.cut_firebreak(town).unwrap();
                }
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
fn damage_and_rebuilding_never_mint_or_burn_money() {
    let start = run(2, 0, DAMAGE, false).campaign().unwrap().total_coins();
    let world = run(2, 40, DAMAGE, true);
    let t = world.campaign().unwrap().damage_totals();
    assert!(t.homes_destroyed > 0 && t.homes_rebuilt > 0 && t.rebuild_coins > 0);
    assert_eq!(world.campaign().unwrap().total_coins(), start);
}

#[test]
fn a_fire_destroys_housing_that_the_town_then_rebuilds() {
    let mut world = World::new_campaign_with_options(3, 1_100, Difficulty::Historical, FIRE_ONLY);
    let mut seen_missing = false;
    for _ in 0..60 * DAYS {
        world.advance_day();
        let campaign = world.campaign().unwrap();
        for t in 0..5 {
            let missing = campaign.town_damage(t).homes_missing;
            seen_missing |= missing > 0;
        }
    }
    let campaign = world.campaign().unwrap();
    assert!(seen_missing);
    let totals = campaign.damage_totals();
    assert!(totals.homes_destroyed >= totals.homes_rebuilt);
    assert!(totals.fields_hit > 0 && totals.harvest_lost > 0);
}

#[test]
fn a_firebreak_protects_houses_and_fields_too() {
    let (mut open, mut cut) = (0, 0);
    for seed in 1..=4 {
        open += run(seed, 40, FIRE_ONLY, false)
            .campaign()
            .unwrap()
            .damage_totals()
            .homes_destroyed;
        cut += run(seed, 40, FIRE_ONLY, true)
            .campaign()
            .unwrap()
            .damage_totals()
            .homes_destroyed;
    }
    assert!(open > 0 && cut < open, "{cut} vs {open}");
}

#[test]
fn sick_workers_and_quarantine_cost_harvest_but_no_houses() {
    let free = run(2, 30, EPIDEMIC_ONLY, false);
    let shut = run(2, 30, EPIDEMIC_ONLY, true);
    let (a, b) = (
        free.campaign().unwrap().damage_totals(),
        shut.campaign().unwrap().damage_totals(),
    );
    assert!(a.harvest_lost > 0 && a.homes_destroyed == 0 && a.fields_hit == 0);
    assert!(b.harvest_lost > 0 && b.homes_destroyed == 0);
}

#[test]
fn the_world_without_the_layer_is_unhurt() {
    let world = run(2, 30, BASE, false);
    let t = world.campaign().unwrap().damage_totals();
    assert_eq!((t.fields_hit, t.homes_destroyed, t.harvest_lost), (0, 0, 0));
}

#[test]
fn damage_makes_a_poorer_world_with_the_same_seeds() {
    let (mut with, mut without) = (0, 0);
    for seed in 1..=4 {
        with += run(seed, 40, DAMAGE, false).population();
        without += run(seed, 40, BASE, false).population();
    }
    assert!(with < without, "{with} vs {without}");
}

#[test]
fn damage_games_replay_exactly_and_earlier_versions_do_not_change() {
    let world = run(5, 30, DAMAGE, true);
    assert_eq!(version_of(&world), 27);
    let restored = replay::restore(&replay::encode(&world)).unwrap();
    let (a, b) = (world.campaign().unwrap(), restored.campaign().unwrap());
    assert!(b.damage_enabled());
    assert_eq!(a.damage_totals(), b.damage_totals());
    assert_eq!(restored.towns(), world.towns());
    assert!(a.events().eq(b.events()));
    assert_eq!(version_of(&run(5, 3, BASE, false)), 26);
}

#[test]
fn a_forged_damage_header_is_refused() {
    let world = run(
        5,
        1,
        CampaignOptions {
            fire: false,
            volcano: false,
            epidemics: false,
            spoilage: false,
            floods: false,
            ..BASE
        },
        false,
    );
    let mut data = replay::encode(&world);
    let flags = u32::from_le_bytes(data[16..20].try_into().unwrap()) | 1 << 13;
    data[16..20].copy_from_slice(&flags.to_le_bytes());
    assert!(replay::restore(&data).is_err());
}
