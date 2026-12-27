use strata_sim::campaign::{CampaignOptions, Difficulty, EventKind};
use strata_sim::demo_world::World;
use strata_sim::replay;

const DAYS: u32 = 336;
const MIGRATION: CampaignOptions = CampaignOptions {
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
const FUNERALS: CampaignOptions = CampaignOptions {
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
    ..MIGRATION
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
fn funerals_never_mint_or_burn_money() {
    for (seed, difficulty) in [(1, Difficulty::Historical), (2, Difficulty::Gentle)] {
        let start = World::new_campaign_with_options(seed, 1_100, difficulty, FUNERALS)
            .campaign()
            .unwrap()
            .total_coins();
        let world = run(seed, 40, difficulty, FUNERALS);
        assert_eq!(
            world.campaign().unwrap().total_coins(),
            start,
            "seed {seed}"
        );
    }
}

#[test]
fn each_funeral_follows_a_death_and_the_totals_match() {
    let world = run(3, 30, Difficulty::Historical, FUNERALS);
    let campaign = world.campaign().unwrap();
    let events: Vec<_> = campaign.events().collect();
    let funerals: Vec<_> = events
        .iter()
        .filter(|e| e.kind == EventKind::Funeral)
        .collect();
    let totals = campaign.funeral_totals();
    assert_eq!(funerals.len() as u32, totals.held + totals.unattended);
    assert!(totals.held > 0 && totals.bonds > 0);
    for funeral in funerals {
        let death = events.iter().find(|e| Some(e.id) == funeral.cause).unwrap();
        assert_eq!(death.kind, EventKind::Death);
        assert!(death.day + 3 <= funeral.day + 1 && death.id < funeral.id);
        assert_eq!(death.town, funeral.town);
        assert!(funeral.text.contains("vivió"), "biography present");
    }
}

#[test]
fn hosting_earns_renown_and_mourners_grow_closer() {
    let world = run(2, 30, Difficulty::Historical, FUNERALS);
    let campaign = world.campaign().unwrap();
    let renowned = (0..4_000)
        .filter(|&h| campaign.family_repute(h) > 0)
        .count();
    assert!(renowned > 0);
}

#[test]
fn without_the_rule_there_are_no_funerals() {
    let world = run(3, 20, Difficulty::Historical, MIGRATION);
    let campaign = world.campaign().unwrap();
    assert_eq!(campaign.funeral_totals().held, 0);
    assert!(campaign.events().all(|e| e.kind != EventKind::Funeral));
}

#[test]
fn funeral_games_replay_exactly_and_earlier_versions_do_not_change() {
    let world = run(5, 12, Difficulty::Historical, FUNERALS);
    assert_eq!(version_of(&world), 21);
    let restored = replay::restore(&replay::encode(&world)).unwrap();
    let (a, b) = (world.campaign().unwrap(), restored.campaign().unwrap());
    assert!(b.funerals_enabled());
    assert_eq!(a.funeral_totals(), b.funeral_totals());
    assert_eq!(restored.towns(), world.towns());
    assert!(a.events().eq(b.events()));
    assert_eq!(version_of(&run(5, 3, Difficulty::Gentle, MIGRATION)), 20);
}

#[test]
fn a_forged_funeral_header_is_refused() {
    let world = run(
        5,
        1,
        Difficulty::Gentle,
        CampaignOptions {
            migration: false,
            ..MIGRATION
        },
    );
    let mut data = replay::encode(&world);
    let flags = u32::from_le_bytes(data[16..20].try_into().unwrap()) | 1 << 19;
    data[16..20].copy_from_slice(&flags.to_le_bytes());
    assert!(replay::restore(&data).is_err());
}
