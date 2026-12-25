//! The letters ladder (`data/world/letters.json`): tallies to paper, who reads, and what reading
//! changes in the island.
use strata_sim::campaign::{technique_ids, CampaignOptions, Difficulty, EventKind};
use strata_sim::demo_world::{World, TOWN_COUNT};
use strata_sim::replay;

const DAYS: u32 = 336;
const WITHOUT: CampaignOptions = CampaignOptions {
    letters: false,
    politics: false,
    learned_health: false,
    treasury: false,
    posito: false,
    hamlets: false,
    building: false,
    husbandry: false,
    wounds: false,
    price_signal: false,
    arable: false,
    ..CampaignOptions::GAME
};

fn run(seed: u32, years: u32, options: CampaignOptions) -> World {
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
    for _ in 0..years * DAYS {
        world.advance_day();
    }
    world
}

fn letters_held(world: &World) -> usize {
    let c = world.campaign().unwrap();
    (0..TOWN_COUNT)
        .flat_map(|town| c.techniques(town))
        .filter(|id| ["letters.tally", "letters.seals", "letters.alphabet"].contains(id))
        .count()
}

#[test]
fn the_ladder_is_in_the_game_and_its_techniques_are_known() {
    const { assert!(CampaignOptions::GAME.letters && CampaignOptions::ALL.letters) };
    let ids = technique_ids();
    for id in [
        "letters.tally",
        "letters.archive",
        "letters.paper",
        "letters.gazette",
    ] {
        assert!(ids.contains(&id), "{id}");
    }
}

/// Without the ladder (every save made before it), nobody reads and the old letters rules stand.
#[test]
fn without_the_ladder_nobody_reads() {
    let world = run(3, 40, WITHOUT);
    let c = world.campaign().unwrap();
    assert!(!c.letters_enabled());
    assert_eq!(c.literacy_permille(&world, 0), None);
    assert!(world.people().all(|(id, _)| !c.reads(id)));
    assert_eq!(letters_held(&world), 0);
    assert!(!c.events().any(|e| e.text.contains("sabe leer")));
}

/// Children learn at twelve, adults only by studying: no reader is younger than twelve. Readers
/// climb the ladder, and each milestone names the technique behind it.
#[test]
fn children_learn_to_read_and_the_ladder_climbs() {
    let world = run(3, 70, CampaignOptions::GAME);
    let c = world.campaign().unwrap();
    assert!(c.letters_enabled());
    assert!(
        letters_held(&world) > 0,
        "tallies, seals or an alphabet somewhere"
    );
    let readers: Vec<usize> = world
        .people()
        .filter(|(id, p)| p.died.is_none() && c.reads(*id))
        .map(|(id, _)| id)
        .collect();
    assert!(!readers.is_empty(), "someone reads after seventy years");
    assert!(readers
        .iter()
        .all(|&id| world.person(id).age(world.month()) >= 12));
    let island = c.island_literacy_permille(&world).unwrap();
    assert!(island > 0 && island < 1_000);
    let milestones: Vec<_> = c
        .events()
        .filter(|e| e.text.contains("ya sabe leer"))
        .collect();
    assert!(!milestones.is_empty());
    assert!(milestones
        .iter()
        .all(|e| e.kind == EventKind::Discovery && e.cause.is_some()));
}

/// Fire that reaches a town keeping records burns part of what it knew; "Why?" walks to the fire.
/// Whether a given seed loses its archive depends on its whole history, so the test looks for the
/// first seed that does.
#[test]
fn records_burn_with_the_town() {
    let burned = (1..=8).find_map(|seed| {
        let world = run(seed, 100, CampaignOptions::GAME);
        let c = world.campaign().unwrap();
        let burn = c
            .events()
            .find(|e| e.text.starts_with("Arden los libros"))?;
        let fire = c.event(burn.cause.expect("a cause")).unwrap().clone();
        Some((burn.clone(), fire))
    });
    let (burn, fire) = burned.expect("some island loses an archive to fire within a century");
    assert_eq!(fire.kind, EventKind::Fire);
    assert_eq!(fire.town, burn.town);
}

/// Readers check false tales against the gazette.
#[test]
fn gazettes_stop_false_tales_among_readers() {
    let world = run(2, 100, CampaignOptions::GAME);
    let c = world.campaign().unwrap();
    assert!(c.rumor_totals().checked > 0);
    assert_eq!(
        run(2, 30, WITHOUT)
            .campaign()
            .unwrap()
            .rumor_totals()
            .checked,
        0
    );
}

#[test]
fn reading_never_mints_or_burns_money() {
    let start = World::new_seeded_campaign(7, 1_100, Difficulty::Gentle, CampaignOptions::GAME)
        .campaign()
        .unwrap()
        .total_coins();
    let world = run(7, 50, CampaignOptions::GAME);
    assert_eq!(world.campaign().unwrap().total_coins(), start);
}

/// The ladder rides in save layout 2 (extra flag bit 7) and replays to the same readers.
#[test]
fn the_ladder_survives_a_save() {
    for options in [CampaignOptions::GAME, WITHOUT] {
        let world = run(5, 25, options);
        let bytes = replay::encode(&world);
        let extra = u32::from_le_bytes(bytes[28..32].try_into().unwrap());
        assert_eq!(extra >> 7 & 1 == 1, options.letters);
        let restored = replay::restore(&bytes).unwrap();
        let (a, b) = (world.campaign().unwrap(), restored.campaign().unwrap());
        assert_eq!(b.letters_enabled(), options.letters);
        assert!(world.people().all(|(id, _)| a.reads(id) == b.reads(id)));
        assert!(a.events().eq(b.events()));
        assert_eq!(replay::encode(&restored), bytes);
    }
}

/// With the learned-health rules readers add to the island's medical knowledge (books of
/// physic), so islands that read reach the higher medicine tiers. Summed over seeds, so one
/// history's luck does not decide it.
#[test]
fn readers_raise_medical_knowledge_with_learned_health() {
    const { assert!(CampaignOptions::GAME.learned_health && CampaignOptions::ALL.learned_health) };
    let without = CampaignOptions {
        learned_health: false,
        treasury: false,
        posito: false,
        hamlets: false,
        building: false,
        husbandry: false,
        wounds: false,
        price_signal: false,
        arable: false,
        ..CampaignOptions::GAME
    };
    let knowledge = |options: CampaignOptions| -> u32 {
        (1..=4)
            .map(|seed| run(seed, 80, options).campaign().unwrap().knowledge())
            .sum()
    };
    let (on, off) = (knowledge(CampaignOptions::GAME), knowledge(without));
    assert!(on > off * 11 / 10, "with readers {on}, without {off}");
}

/// The learned-health rules ride in save layout 2 (extra flag bit 9).
#[test]
fn learned_health_survives_a_save() {
    for options in [
        CampaignOptions::GAME,
        CampaignOptions {
            learned_health: false,
            treasury: false,
            posito: false,
            hamlets: false,
            building: false,
            husbandry: false,
            wounds: false,
            price_signal: false,
            arable: false,
            ..CampaignOptions::GAME
        },
    ] {
        let world = run(6, 20, options);
        let bytes = replay::encode(&world);
        let extra = u32::from_le_bytes(bytes[28..32].try_into().unwrap());
        assert_eq!(extra >> 9 & 1 == 1, options.learned_health);
        let restored = replay::restore(&bytes).unwrap();
        assert_eq!(
            restored.campaign().unwrap().learned_health_enabled(),
            options.learned_health
        );
        assert_eq!(replay::encode(&restored), bytes);
    }
}
