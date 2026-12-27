use strata_sim::campaign::{CampaignOptions, DeathCause, Difficulty, EventKind};
use strata_sim::demo_world::World;
use strata_sim::replay;

const DAYS: u32 = 336;
const WAR: CampaignOptions = CampaignOptions {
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
const REPUBLIC: CampaignOptions = CampaignOptions {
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
    ..WAR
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
fn civil_war_never_mints_or_burns_money() {
    for (seed, difficulty) in [
        (1, Difficulty::Historical),
        (3, Difficulty::Historical),
        (2, Difficulty::Gentle),
    ] {
        let start = World::new_campaign_with_options(seed, 1_100, difficulty, WAR)
            .campaign()
            .unwrap()
            .total_coins();
        let world = run(seed, 50, difficulty, WAR);
        assert_eq!(
            world.campaign().unwrap().total_coins(),
            start,
            "seed {seed}"
        );
    }
}

#[test]
fn wars_have_causes_campaigns_and_endings() {
    let mut risings = 0;
    for seed in [1u32, 2, 3, 4] {
        let world = run(seed, 50, Difficulty::Historical, WAR);
        let campaign = world.campaign().unwrap();
        let totals = campaign.rebellion_totals();
        risings += totals.risings;
        let events: Vec<_> = campaign.events().collect();
        for war in events.iter().filter(|e| e.kind == EventKind::War) {
            if let Some(cause) = war.cause {
                let before = events.iter().find(|e| e.id == cause).unwrap();
                assert!(before.id < war.id && before.town == war.town);
                assert!(matches!(before.kind, EventKind::War | EventKind::Unrest));
            }
        }
        // Every rising ends in exactly one outcome, except one still under way in a town.
        let ended = totals.rebel_wins + totals.government_wins + totals.stalemates;
        let open = (0..5).filter(|&t| campaign.rebellion(t).is_some()).count() as u32;
        assert_eq!(totals.risings, ended + open, "seed {seed} {totals:?}");
    }
    assert!(risings > 0);
}

#[test]
fn the_dead_of_the_war_are_in_the_life_tables() {
    let world = run(4, 50, Difficulty::Historical, WAR);
    let campaign = world.campaign().unwrap();
    let totals = campaign.rebellion_totals();
    let killed = world
        .people()
        .filter(|(id, p)| {
            p.died.is_some()
                && campaign
                    .life(*id)
                    .is_some_and(|l| l.death == Some(DeathCause::War))
        })
        .count() as u32;
    // Fighting deaths plus each defeated organizer, who is executed.
    assert_eq!(killed, totals.dead + totals.government_wins);
}

#[test]
fn rebellion_games_replay_exactly_and_earlier_versions_do_not_change() {
    let world = run(5, 12, Difficulty::Historical, WAR);
    assert_eq!(version_of(&world), 18);
    let restored = replay::restore(&replay::encode(&world)).unwrap();
    let (a, b) = (world.campaign().unwrap(), restored.campaign().unwrap());
    assert!(b.rebellion_enabled());
    assert_eq!(a.rebellion_totals(), b.rebellion_totals());
    assert_eq!(restored.towns(), world.towns());
    assert!(a.events().eq(b.events()));
    let earlier = run(5, 4, Difficulty::Gentle, REPUBLIC);
    assert_eq!(version_of(&earlier), 17);
    assert!(earlier
        .campaign()
        .unwrap()
        .events()
        .all(|e| e.kind != EventKind::War));
}

#[test]
fn a_forged_rebellion_header_is_refused() {
    let world = run(5, 1, Difficulty::Gentle, REPUBLIC);
    let mut data = replay::encode(&world);
    let flags = u32::from_le_bytes(data[16..20].try_into().unwrap()) | 1 << 22;
    data[16..20].copy_from_slice(&flags.to_le_bytes());
    assert!(replay::restore(&data).is_err());
}

#[test]
fn the_demography_report_counts_war_among_the_causes_of_death() {
    // Regression: the report indexed a six-slot table and panicked on the seventh cause.
    let world = run(4, 50, Difficulty::Historical, WAR);
    let totals = world.campaign().unwrap().rebellion_totals();
    assert!(totals.dead > 0);
    let report = strata_sim::reports::demography(&world);
    let war = strata_sim::reports::CAUSES
        .iter()
        .position(|&cause| cause == DeathCause::War)
        .unwrap();
    assert_eq!(
        report.deaths_by_cause[war],
        totals.dead + totals.government_wins
    );
}
