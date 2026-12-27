use strata_sim::campaign::{CampaignOptions, Difficulty, EventKind};
use strata_sim::demo_world::{World, TOWN_COUNT};
use strata_sim::replay;

const DAYS: u32 = 336;
const REPUBLIC: CampaignOptions = CampaignOptions {
    careers: true,
    trade: true,
    state: true,
    justice: true,
    rumors: true,
    unrest: true,
    polity: true,
    council: true,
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
const REALM: CampaignOptions = CampaignOptions {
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
    ..REPUBLIC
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
fn laws_never_mint_or_burn_money_even_in_famine() {
    // Regression: riots once took coins from the rich and, with nobody poor, never gave them back.
    for (seed, difficulty) in [
        (1, Difficulty::Historical),
        (2, Difficulty::Historical),
        (3, Difficulty::Historical),
        (5, Difficulty::Gentle),
    ] {
        let start = World::new_campaign_with_options(seed, 1_100, difficulty, REPUBLIC)
            .campaign()
            .unwrap()
            .total_coins();
        let world = run(seed, 50, difficulty, REPUBLIC);
        assert_eq!(
            world.campaign().unwrap().total_coins(),
            start,
            "seed {seed}"
        );
    }
}

#[test]
fn rulers_propose_and_every_verdict_answers_its_proposal() {
    let world = run(3, 40, Difficulty::Historical, REPUBLIC);
    let campaign = world.campaign().unwrap();
    let totals = campaign.council_totals();
    assert!(
        totals.decrees + totals.votes_passed + totals.votes_failed > 5,
        "{totals:?}"
    );
    let events: Vec<_> = campaign.events().collect();
    let verdicts: Vec<_> = events
        .iter()
        .filter(|e| e.kind == EventKind::Law && e.text.starts_with("La propuesta"))
        .collect();
    assert!(!verdicts.is_empty());
    for verdict in verdicts {
        let proposal = events.iter().find(|e| Some(e.id) == verdict.cause).unwrap();
        assert_eq!(proposal.kind, EventKind::Law);
        assert!(proposal.text.contains("propone") && proposal.id < verdict.id);
        assert_eq!(proposal.town, verdict.town);
    }
}

#[test]
fn passed_laws_show_up_in_the_seat_and_in_what_the_state_collects() {
    let with = run(2, 30, Difficulty::Gentle, REPUBLIC);
    let without = run(2, 30, Difficulty::Gentle, REALM);
    let seats: Vec<_> = (0..TOWN_COUNT)
        .map(|town| with.campaign().unwrap().seat(town).unwrap().laws)
        .collect();
    assert!(seats.iter().any(|laws| laws != &[1, 1, 1, 1]), "{seats:?}");
    assert_ne!(
        with.campaign().unwrap().state_totals(),
        without.campaign().unwrap().state_totals()
    );
}

#[test]
fn council_games_replay_exactly_and_earlier_versions_do_not_change() {
    let world = run(5, 10, Difficulty::Historical, REPUBLIC);
    assert_eq!(version_of(&world), 17);
    let restored = replay::restore(&replay::encode(&world)).unwrap();
    let (a, b) = (world.campaign().unwrap(), restored.campaign().unwrap());
    assert!(b.council_enabled());
    assert_eq!(a.council_totals(), b.council_totals());
    for town in 0..TOWN_COUNT {
        assert_eq!(a.seat(town), b.seat(town));
        assert_eq!(a.clout(town), b.clout(town));
    }
    assert!(a.events().eq(b.events()));
    let earlier = run(5, 4, Difficulty::Gentle, REALM);
    assert_eq!(version_of(&earlier), 16);
    assert!(earlier
        .campaign()
        .unwrap()
        .events()
        .all(|e| e.kind != EventKind::Law));
}

#[test]
fn a_forged_council_header_is_refused() {
    let world = run(5, 1, Difficulty::Gentle, REALM);
    let mut data = replay::encode(&world);
    let flags = u32::from_le_bytes(data[16..20].try_into().unwrap()) | 1 << 23;
    data[16..20].copy_from_slice(&flags.to_le_bytes());
    assert!(replay::restore(&data).is_err());
}
