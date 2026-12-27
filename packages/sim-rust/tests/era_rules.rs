use strata_sim::campaign::{self, CampaignOptions, Difficulty, EventKind};
use strata_sim::demo_world::World;
use strata_sim::hash::Hasher;
use strata_sim::{lab, replay};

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
    economy: true,
    traits: false,
    codes: false,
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
};
const ERA: CampaignOptions = CampaignOptions {
    era_rules: true,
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
    mint: false,
    price_signal: false,
    ..BASE
};
const BUNDLE: &str = include_str!("../../../data/era_rules/origins-frontier.json");

fn world(seed: u32, options: CampaignOptions) -> World {
    World::new_campaign_with_options(seed, 1_100, Difficulty::Historical, options)
}

fn run(mut world: World, years: u32) -> World {
    for _ in 0..years * DAYS {
        world.advance_day();
    }
    world
}

fn version_word(world: &World) -> u32 {
    u32::from_le_bytes(replay::encode_legacy(world)[8..12].try_into().unwrap())
}

#[test]
fn era_rules_never_mint_or_burn_money() {
    let start = world(4, ERA).campaign().unwrap().total_coins();
    let world = run(world(4, ERA), 40);
    let campaign = world.campaign().unwrap();
    let totals = campaign.era_totals().unwrap();
    assert!(
        totals.laws_enacted > 0 && totals.events_fired > 0,
        "{totals:?}"
    );
    assert!(
        totals.coins_from_treasury + totals.coins_to_treasury > 0,
        "{totals:?}"
    );
    assert_eq!(campaign.total_coins(), start);
}

#[test]
fn era_games_are_deterministic_and_replay_exactly() {
    let a = run(world(6, ERA), 25);
    let b = run(world(6, ERA), 25);
    assert_eq!(replay::encode_legacy(&a), replay::encode_legacy(&b));
    let restored = replay::restore(&replay::encode_legacy(&a)).unwrap();
    let (x, y) = (a.campaign().unwrap(), restored.campaign().unwrap());
    assert!(y.era_rules_enabled());
    assert_eq!(x.era_totals(), y.era_totals());
    assert_eq!(restored.towns(), a.towns());
    assert!(x.events().eq(y.events()));
}

#[test]
fn the_header_records_the_flag_and_the_bundle_fingerprint() {
    let on = version_word(&run(world(6, ERA), 1));
    let off = version_word(&run(world(6, BASE), 1));
    assert_eq!(off >> 18, 0, "no era bits without the layer");
    assert_eq!(
        on & 0xFFFF,
        off & 0xFFFF,
        "the layer does not change the version"
    );
    // Bit 17 is the codes layer (main); era rules moved to bit 18 and the fingerprint to 20..=29.
    assert_eq!(on >> 18 & 1, 1);
    assert_eq!(
        on >> 20 & ((1 << campaign::ERA_FINGERPRINT_BITS) - 1),
        campaign::era_fingerprint()
    );
}

/// The save with another version word, sealed again so only the header check can refuse it.
fn with_word(bytes: &[u8], word: u32) -> Vec<u8> {
    let mut data = bytes[..bytes.len() - 8].to_vec();
    data[8..12].copy_from_slice(&word.to_le_bytes());
    for part in Hasher::default().bytes(&data).digest_parts() {
        data.extend_from_slice(&part.to_le_bytes());
    }
    data
}

#[test]
fn a_save_from_other_era_rules_is_refused() {
    let world = run(world(6, ERA), 1);
    let bytes = replay::encode_legacy(&world);
    let word = version_word(&world);
    assert!(replay::restore(&with_word(&bytes, word)).is_ok());
    let other = word ^ 1 << 20;
    assert_eq!(
        replay::restore(&with_word(&bytes, other)).err(),
        Some("La partida usa otras reglas de era.")
    );
    // Fingerprint bits without the flag are a forged header.
    assert!(replay::restore(&with_word(&bytes, word & !(1 << 18))).is_err());
}

#[test]
fn a_game_on_a_candidate_bundle_cannot_pass_as_the_embedded_one() {
    let mut candidate = world(6, ERA);
    candidate
        .use_era_bundle(&BUNDLE.replace("Tierra virgen", "Tierra nueva"))
        .unwrap();
    let candidate = run(candidate, 1);
    assert_ne!(
        candidate.campaign().unwrap().era_bundle().unwrap().1,
        campaign::era_fingerprint()
    );
    assert!(replay::restore(&replay::encode_legacy(&candidate)).is_err());
}

#[test]
fn a_broken_bundle_is_refused_and_late_swaps_too() {
    let mut fresh = world(6, ERA);
    assert!(fresh.use_era_bundle("{}").is_err());
    assert!(fresh
        .use_era_bundle(&BUNDLE.replace("\"delta\": -20", "\"delta\": -90"))
        .is_err());
    let mut started = run(world(6, ERA), 1);
    assert!(started.use_era_bundle(BUNDLE).is_err());
    assert!(world(6, BASE).use_era_bundle(BUNDLE).is_err());
}

#[test]
fn exclusive_laws_never_stand_together() {
    for seed in 1..=4 {
        let world = run(world(seed, ERA), 40);
        let campaign = world.campaign().unwrap();
        for town in 0..5 {
            let laws = campaign.era_laws(town);
            assert!(
                !(laws.contains(&"Granero común") && laws.contains(&"Almacenes privados")),
                "seed {seed} town {town}: {laws:?}"
            );
        }
    }
}

#[test]
fn every_vote_and_era_event_is_in_the_chronicle() {
    let world = run(world(4, ERA), 40);
    let campaign = world.campaign().unwrap();
    let totals = campaign.era_totals().unwrap();
    let votes = campaign
        .events()
        .filter(|e| e.kind == EventKind::Law && e.text.contains("la ley «"))
        .count() as u32;
    assert_eq!(
        votes,
        totals.laws_enacted + totals.laws_rejected + totals.laws_repealed + totals.repeals_rejected
    );
    let era = campaign
        .events()
        .filter(|e| e.kind == EventKind::EraRule)
        .count() as u32;
    assert!(era >= totals.events_fired, "{era} vs {totals:?}");
}

#[test]
fn a_bundle_that_never_fires_leaves_history_untouched() {
    let quiet = r#"{"era_id":"origins-frontier","version":1,"laws":[{"id":"law_never","name":"Nunca","summary":"x",
        "enact_conditions":[{"kind":"metric","metric":"town.unrest","op":"gt","value":1500}],
        "effects":[{"kind":"metric","target":"town.unrest","delta":-10},{"kind":"metric","target":"town.harvest_permille","delta":-10}],
        "faction_stance":{"owners":1,"people":1,"faithful":1},"mutually_exclusive_with":[]}],
        "faction_events":[],"world_modifiers":[]}"#;
    let mut candidate = world(9, ERA);
    candidate.use_era_bundle(quiet).unwrap();
    let candidate = run(candidate, 30);
    let plain = run(world(9, BASE), 30);
    assert_eq!(candidate.towns(), plain.towns());
    assert_eq!(
        candidate.campaign().unwrap().unrest_totals(),
        plain.campaign().unwrap().unrest_totals()
    );
}

#[test]
fn the_lab_pulls_in_the_council_and_keeps_era_rules_out_of_all() {
    let options = lab::parse_rules("era_rules").unwrap();
    assert!(options.era_rules && options.council && options.polity && options.state);
    let all = CampaignOptions::ALL;
    assert!(!all.era_rules);
    let code = lab::share_code(7, &options);
    assert_eq!(lab::parse_share_code(&code).unwrap(), (7, options));
    assert!(!lab::parse_rules("era_rules,-council").unwrap().era_rules);
}

/// The second era's bundle (`agrarian-civic.json`) acts only once the island has reached that
/// era through the discovery layer, and never without it.
#[test]
fn the_rules_of_an_era_wait_for_the_era() {
    const LATER: [&str; 6] = [
        "Tierras comunales",
        "Cercamientos",
        "Escuela del concejo",
        "Mercado semanal",
        "Piden un fuero",
        "¿De quién es el arado?",
    ];
    let mentions = |text: &str| LATER.iter().any(|name| text.contains(name));
    let game = CampaignOptions {
        era_rules: true,
        ..CampaignOptions::GAME
    };
    let mut world = World::new_seeded_campaign(42, 1_100, Difficulty::Gentle, game);
    for _ in 0..40 * DAYS {
        world.advance_day();
    }
    let c = world.campaign().unwrap();
    let era_day = c
        .events()
        .find(|e| e.kind == EventKind::Era)
        .map(|e| e.day)
        .expect("seed 42 reaches the second era within 40 years");
    let later: Vec<_> = c.events().filter(|e| mentions(&e.text)).collect();
    assert!(
        !later.is_empty(),
        "the second era's laws come up for a vote"
    );
    assert!(
        later.iter().all(|e| e.day >= era_day),
        "nothing before the era"
    );
    let without = CampaignOptions {
        discoveries: false,
        ..game
    };
    let mut world = World::new_seeded_campaign(42, 1_100, Difficulty::Gentle, without);
    for _ in 0..40 * DAYS {
        world.advance_day();
    }
    let c = world.campaign().unwrap();
    assert!(
        !c.events().any(|e| mentions(&e.text)),
        "no discoveries, no second era"
    );
}

/// The third era's bundle (mercantile-industrial) waits for the island's second change of era.
#[test]
fn the_third_era_brings_its_own_laws() {
    const THIRD: [&str; 7] = [
        "Aduana del puerto",
        "Puerto franco",
        "Fuentes públicas",
        "Molino del concejo",
        "Maquila del molino",
        "Se pierde una nao",
        "Pleito por escrito",
    ];
    let mentions = |text: &str| THIRD.iter().any(|name| text.contains(name));
    let game = CampaignOptions {
        era_rules: true,
        ..CampaignOptions::GAME
    };
    let mut world = World::new_seeded_campaign(1, 1_100, Difficulty::Gentle, game);
    for _ in 0..100 * DAYS {
        world.advance_day();
    }
    let c = world.campaign().unwrap();
    let third_day = c
        .events()
        .filter(|e| e.kind == EventKind::Era)
        .nth(1)
        .map(|e| e.day)
        .expect("seed 1 reaches the third era within a century");
    let third: Vec<_> = c.events().filter(|e| mentions(&e.text)).collect();
    assert!(!third.is_empty(), "the third era's rules act");
    assert!(
        third.iter().all(|e| e.day >= third_day),
        "nothing before the third era"
    );
}

/// Councils that turn against a law repeal it, so towns do not all end with the same laws.
#[test]
fn councils_repeal_laws_and_towns_keep_different_laws() {
    let game = CampaignOptions {
        era_rules: true,
        ..CampaignOptions::GAME
    };
    let mut repealed = 0;
    for seed in [1, 2, 3] {
        let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, game);
        for _ in 0..100 * DAYS {
            world.advance_day();
        }
        let c = world.campaign().unwrap();
        let totals = c.era_totals().unwrap();
        repealed += totals.laws_repealed;
        let mut sets: Vec<Vec<&str>> = (0..strata_sim::demo_world::TOWN_COUNT)
            .filter(|&t| world.towns()[t].population > 0)
            .map(|t| c.era_law_ids(t))
            .collect();
        sets.sort();
        sets.dedup();
        assert!(sets.len() >= 2, "seed {seed}: every town has {:?}", sets[0]);
    }
    assert!(repealed > 0, "no law was ever repealed in three centuries");
}
