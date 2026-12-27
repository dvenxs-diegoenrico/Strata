use strata_sim::campaign::{CampaignOptions, Difficulty, EventKind};
use strata_sim::demo_world::World;
use strata_sim::replay;

const DAYS: u32 = 336;
const LAW: CampaignOptions = CampaignOptions {
    careers: true,
    trade: true,
    state: true,
    justice: true,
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
const STATE: CampaignOptions = CampaignOptions {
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
    ..LAW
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
fn law_never_mints_or_burns_money() {
    for difficulty in [Difficulty::Gentle, Difficulty::Historical] {
        let start = World::new_campaign_with_options(5, 1_100, difficulty, LAW)
            .campaign()
            .unwrap()
            .total_coins();
        let world = run(5, 25, difficulty, LAW);
        let campaign = world.campaign().unwrap();
        let totals = campaign.justice_totals();
        assert!(totals.thefts > 0 && totals.evasions > 0, "{totals:?}");
        assert_eq!(campaign.total_coins(), start, "{difficulty:?} {totals:?}");
    }
}

#[test]
fn every_sentence_answers_a_crime() {
    let world = run(5, 15, Difficulty::Gentle, LAW);
    let campaign = world.campaign().unwrap();
    let events: Vec<_> = campaign.events().collect();
    let sentences: Vec<_> = events
        .iter()
        .filter(|event| event.kind == EventKind::Justice)
        .collect();
    assert!(!sentences.is_empty());
    for sentence in &sentences {
        let cause = sentence.cause.expect("a sentence has a cause");
        let crime = events.iter().find(|event| event.id == cause).unwrap();
        assert_eq!(crime.kind, EventKind::Crime);
        assert_eq!(crime.actors, sentence.actors);
        assert!(crime.id < sentence.id && crime.day <= sentence.day);
    }
    assert_eq!(
        sentences.len() as u32,
        campaign.justice_totals().thieves_caught
    );
}

#[test]
fn law_games_replay_exactly_and_earlier_versions_do_not_change() {
    let world = run(5, 8, Difficulty::Gentle, LAW);
    assert_eq!(version_of(&world), 13);
    let restored = replay::restore(&replay::encode(&world)).unwrap();
    let (a, b) = (world.campaign().unwrap(), restored.campaign().unwrap());
    assert!(b.justice_enabled() && b.state_enabled());
    assert_eq!(a.justice_totals(), b.justice_totals());
    assert_eq!(restored.towns(), world.towns());
    assert!(a.events().eq(b.events()));
    // The same options without law keep version 12 and never record a crime.
    let state = run(5, 4, Difficulty::Gentle, STATE);
    assert_eq!(version_of(&state), 12);
    let campaign = state.campaign().unwrap();
    assert!(!campaign.justice_enabled());
    assert_eq!(campaign.justice_totals().thefts, 0);
    assert!(campaign
        .events()
        .all(|event| !matches!(event.kind, EventKind::Crime | EventKind::Justice)));
}

#[test]
fn a_forged_law_header_is_refused() {
    let state = run(5, 1, Difficulty::Gentle, STATE);
    let mut data = replay::encode(&state);
    // Claim the law flag on a version-12 save: the checksum is recomputed by the caller, so a
    // bad header must fail on its own merits or on the checksum, never load as a law game.
    let flags = u32::from_le_bytes(data[16..20].try_into().unwrap()) | 1 << 27;
    data[16..20].copy_from_slice(&flags.to_le_bytes());
    assert!(replay::restore(&data).is_err());
}

#[test]
fn a_funded_watch_catches_more_than_the_base_one() {
    let (mut caught, mut thefts) = (0u32, 0u32);
    for seed in [1u32, 2, 3, 4] {
        let world = run(seed, 20, Difficulty::Gentle, LAW);
        let totals = world.campaign().unwrap().justice_totals();
        caught += totals.thieves_caught;
        thefts += totals.thefts;
        assert!(totals.watch_paid > 0, "seed {seed} never paid its watch");
    }
    // The base chance is 4 %: a treasury that pays the watch must beat it clearly.
    assert!(caught * 100 > thefts * 6, "{caught} of {thefts} caught");
}
