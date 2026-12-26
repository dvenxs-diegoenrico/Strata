//! Accession largesse (`data/world/largesse.json`): a ruler seated by inheritance or appointment
//! opens the pósito, remits the street's levy for a season and gains legitimacy.
use strata_sim::campaign::{CampaignOptions, Difficulty, EventKind};
use strata_sim::demo_world::World;
use strata_sim::replay;

const DAYS: u32 = 336;
const WITHOUT: CampaignOptions = CampaignOptions {
    largesse: false,
    charters: false,
    mint: false,
    ..CampaignOptions::GAME
};

fn run(seed: u32, years: u32, options: CampaignOptions) -> World {
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
    for _ in 0..years * DAYS {
        world.advance_day();
    }
    world
}

fn largesse(world: &World) -> Vec<(usize, Option<usize>)> {
    world
        .campaign()
        .unwrap()
        .events()
        .filter(|e| e.text.contains("perdona el gravamen de la calle"))
        .map(|e| (e.id, e.cause))
        .collect()
}

/// Successions bring largesse, and "Why?" walks from it to the accession.
#[test]
fn new_rulers_give_largesse_at_accession() {
    const { assert!(CampaignOptions::GAME.largesse && CampaignOptions::ALL.largesse) };
    let world = run(2, 60, CampaignOptions::GAME);
    let c = world.campaign().unwrap();
    let given = largesse(&world);
    assert!(
        !given.is_empty(),
        "some ruler inherits or is appointed in sixty years"
    );
    for (_, cause) in given {
        let accession = c.event(cause.expect("a cause")).unwrap();
        assert_eq!(accession.kind, EventKind::Politics);
        assert!(accession.text.contains("gobierna"));
    }
    assert!(largesse(&run(2, 40, WITHOUT)).is_empty());
}

#[test]
fn largesse_never_mints_or_burns_money() {
    let start = World::new_seeded_campaign(3, 1_100, Difficulty::Gentle, CampaignOptions::GAME)
        .campaign()
        .unwrap()
        .total_coins();
    let world = run(3, 40, CampaignOptions::GAME);
    assert_eq!(world.campaign().unwrap().total_coins(), start);
}

/// The rules ride in save layout 2 (extra flag bit 16).
#[test]
fn largesse_survives_a_save() {
    for options in [CampaignOptions::GAME, WITHOUT] {
        let world = run(5, 25, options);
        let bytes = replay::encode(&world);
        let extra = u32::from_le_bytes(bytes[28..32].try_into().unwrap());
        assert_eq!(extra >> 16 & 1 == 1, options.largesse);
        let restored = replay::restore(&bytes).unwrap();
        assert_eq!(
            restored.campaign().unwrap().largesse_enabled(),
            options.largesse
        );
        assert_eq!(replay::encode(&restored), bytes);
    }
}
