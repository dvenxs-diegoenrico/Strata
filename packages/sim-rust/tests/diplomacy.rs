use strata_sim::campaign::{CampaignOptions, DeathCause, Difficulty, EventKind};
use strata_sim::demo_world::World;
use strata_sim::replay;

const DAYS: u32 = 336;
const REBELLION: CampaignOptions = CampaignOptions {
    careers: true,
    trade: true,
    state: true,
    justice: true,
    rumors: true,
    unrest: true,
    polity: true,
    council: true,
    rebellion: true,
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
const DIPLOMACY: CampaignOptions = CampaignOptions {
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
    ..REBELLION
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
fn diplomacy_never_mints_or_burns_money() {
    for (seed, difficulty) in [
        (1, Difficulty::Historical),
        (3, Difficulty::Historical),
        (2, Difficulty::Gentle),
    ] {
        let start = World::new_campaign_with_options(seed, 1_100, difficulty, DIPLOMACY)
            .campaign()
            .unwrap()
            .total_coins();
        let world = run(seed, 50, difficulty, DIPLOMACY);
        assert_eq!(
            world.campaign().unwrap().total_coins(),
            start,
            "seed {seed}"
        );
    }
}

#[test]
fn wars_are_declared_for_a_reason_and_each_ends_once() {
    let (mut wars, mut pacts) = (0, 0);
    for seed in [1u32, 2, 3, 4] {
        let world = run(seed, 50, Difficulty::Historical, DIPLOMACY);
        let campaign = world.campaign().unwrap();
        let totals = campaign.diplomacy_totals();
        wars += totals.wars;
        pacts += totals.pacts_signed;
        let events: Vec<_> = campaign.events().collect();
        for event in events.iter().filter(|e| e.kind == EventKind::Diplomacy) {
            if let Some(cause) = event.cause {
                let before = events.iter().find(|e| e.id == cause).unwrap();
                assert!(before.id < event.id);
            }
        }
        let ended = totals.attacker_wins + totals.defender_wins + totals.white_peaces;
        assert_eq!(
            totals.wars,
            ended + campaign.wars().len() as u32,
            "seed {seed} {totals:?}"
        );
        for war in campaign.wars() {
            assert_ne!(war.attacker, war.defender);
            assert!(campaign.at_war(war.attacker, war.defender));
        }
    }
    assert!(wars > 0 && pacts > 0, "wars {wars} pacts {pacts}");
}

#[test]
fn nobody_trades_a_pact_with_an_enemy() {
    for seed in [1u32, 2, 3] {
        let world = run(seed, 40, Difficulty::Historical, DIPLOMACY);
        let campaign = world.campaign().unwrap();
        for a in 0..5 {
            for b in 0..5 {
                assert_eq!(campaign.has_pact(a, b), campaign.has_pact(b, a));
                assert!(!(campaign.has_pact(a, b) && campaign.at_war(a, b)));
                assert!((-1_000..=1_000).contains(&campaign.relation(a, b)));
            }
        }
    }
}

#[test]
fn the_dead_of_foreign_wars_are_in_the_life_tables() {
    let world = run(3, 50, Difficulty::Historical, DIPLOMACY);
    let campaign = world.campaign().unwrap();
    let (foreign, civil) = (campaign.diplomacy_totals(), campaign.rebellion_totals());
    assert!(foreign.dead > 0);
    let killed = world
        .people()
        .filter(|(id, p)| {
            p.died.is_some()
                && campaign
                    .life(*id)
                    .is_some_and(|l| l.death == Some(DeathCause::War))
        })
        .count() as u32;
    assert_eq!(killed, foreign.dead + civil.dead + civil.government_wins);
}

#[test]
fn diplomacy_games_replay_exactly_and_earlier_versions_do_not_change() {
    let world = run(5, 12, Difficulty::Historical, DIPLOMACY);
    assert_eq!(version_of(&world), 19);
    let restored = replay::restore(&replay::encode(&world)).unwrap();
    let (a, b) = (world.campaign().unwrap(), restored.campaign().unwrap());
    assert!(b.diplomacy_enabled());
    assert_eq!(a.diplomacy_totals(), b.diplomacy_totals());
    assert_eq!(a.wars(), b.wars());
    assert_eq!(restored.towns(), world.towns());
    assert!(a.events().eq(b.events()));
    let earlier = run(5, 4, Difficulty::Gentle, REBELLION);
    assert_eq!(version_of(&earlier), 18);
    assert!(earlier
        .campaign()
        .unwrap()
        .events()
        .all(|e| e.kind != EventKind::Diplomacy));
}

#[test]
fn a_forged_diplomacy_header_is_refused() {
    let world = run(5, 1, Difficulty::Gentle, REBELLION);
    let mut data = replay::encode(&world);
    let flags = u32::from_le_bytes(data[16..20].try_into().unwrap()) | 1 << 21;
    data[16..20].copy_from_slice(&flags.to_le_bytes());
    assert!(replay::restore(&data).is_err());
}
