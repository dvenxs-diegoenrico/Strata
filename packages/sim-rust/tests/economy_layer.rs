use strata_sim::campaign::{CampaignOptions, Difficulty, EventKind};
use strata_sim::demo_world::World;
use strata_sim::replay;

const YEARS: u32 = 12 * 336;

fn run(economy: bool) -> World {
    let options = CampaignOptions {
        economy,
        // Goods bring the economy and discoveries with them.
        goods: false,
        hands: false,
        posts: false,
        holdings: false,
        traits: false,
        era_rules: false,
        discoveries: false,
        land: false,
        offices: false,
        codes: false,
        ..CampaignOptions::ALL
    };
    let mut world = World::new_campaign_with_options(7, 1_100, Difficulty::Gentle, options);
    for _ in 0..YEARS {
        world.advance_day();
    }
    world
}

fn version(world: &World) -> u32 {
    u32::from_le_bytes(replay::encode(world)[8..12].try_into().unwrap())
}

#[test]
fn the_layer_is_replay_version_30_and_round_trips() {
    let world = run(true);
    assert_eq!(version(&world), 30);
    let restored = replay::restore(&replay::encode(&world)).unwrap();
    assert!(restored.campaign().unwrap().economy_enabled());
    assert_eq!(restored.tick(), world.tick());
    assert_eq!(
        restored.campaign().unwrap().total_coins(),
        world.campaign().unwrap().total_coins()
    );
}

#[test]
fn without_the_layer_saves_keep_their_older_version() {
    let world = run(false);
    assert!(version(&world) < 30);
    assert!(!replay::restore(&replay::encode(&world))
        .unwrap()
        .campaign()
        .unwrap()
        .economy_enabled());
}

#[test]
fn the_layer_is_deterministic() {
    let (a, b) = (run(true), run(true));
    assert_eq!(replay::encode(&a), replay::encode(&b));
    assert_eq!(
        a.campaign().unwrap().economy_series(),
        b.campaign().unwrap().economy_series()
    );
}

#[test]
fn blights_are_chronicled_only_with_the_layer() {
    let blights = |w: &World| {
        w.campaign()
            .unwrap()
            .events()
            .filter(|e| e.kind == EventKind::Blight)
            .count()
    };
    assert!(blights(&run(true)) > 0, "twelve years without a blight");
    assert_eq!(blights(&run(false)), 0);
}
