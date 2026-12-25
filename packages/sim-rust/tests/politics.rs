//! Politics of the statutes (`data/world/politics.json`): rulers' agendas and merchants who
//! count tariffs.
use strata_sim::campaign::{CampaignOptions, Difficulty, EventKind};
use strata_sim::demo_world::World;
use strata_sim::replay;

const DAYS: u32 = 336;
const WITHOUT: CampaignOptions = CampaignOptions {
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
    ..CampaignOptions::ALL
};

fn run(seed: u32, years: u32, options: CampaignOptions) -> World {
    let mut world = World::new_campaign_with_options(seed, 1_100, Difficulty::Gentle, options);
    for _ in 0..years * DAYS {
        world.advance_day();
    }
    world
}

fn agendas(world: &World) -> Vec<String> {
    world
        .campaign()
        .unwrap()
        .events()
        .filter(|e| e.kind == EventKind::Law && e.text.contains("quien gobierna mira por"))
        .map(|e| e.text.clone())
        .collect()
}

/// Rulers bring their group's agenda, only for the tariff (the levy and works answer the town's
/// problems, the watch costs every household).
#[test]
fn rulers_bring_their_agenda_for_the_tariff_only() {
    const { assert!(CampaignOptions::GAME.politics && CampaignOptions::ALL.politics) };
    let world = run(2, 60, CampaignOptions::ALL);
    let found = agendas(&world);
    assert!(
        !found.is_empty(),
        "some ruler pushes an agenda in sixty years"
    );
    assert!(found.iter().all(|t| t.contains("arancel")), "{found:?}");
    assert!(agendas(&run(2, 40, WITHOUT)).is_empty());
}

#[test]
fn politics_never_mint_or_burn_money() {
    let start =
        World::new_campaign_with_options(3, 1_100, Difficulty::Gentle, CampaignOptions::ALL)
            .campaign()
            .unwrap()
            .total_coins();
    let world = run(3, 40, CampaignOptions::ALL);
    assert_eq!(world.campaign().unwrap().total_coins(), start);
}

/// The rules ride in save layout 2 (extra flag bit 8) and replay to the same laws.
#[test]
fn politics_survive_a_save() {
    for options in [CampaignOptions::ALL, WITHOUT] {
        let world = run(4, 25, options);
        let bytes = replay::encode(&world);
        let extra = u32::from_le_bytes(bytes[28..32].try_into().unwrap());
        assert_eq!(extra >> 8 & 1 == 1, options.politics);
        let restored = replay::restore(&bytes).unwrap();
        let (a, b) = (world.campaign().unwrap(), restored.campaign().unwrap());
        assert_eq!(b.politics_enabled(), options.politics);
        assert!(a.events().eq(b.events()));
        assert_eq!(replay::encode(&restored), bytes);
    }
}
