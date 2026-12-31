//! Government orders: the player opens a pósito, strikes coin and grants a charter.
use strata_sim::campaign::{CampaignOptions, Difficulty, EventKind};
use strata_sim::demo_world::{World, TOWN_COUNT};
use strata_sim::replay;

const DAYS: u32 = 336;

fn game(seed: u32, years: u32, options: CampaignOptions) -> World {
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
    for _ in 0..years * DAYS {
        world.advance_day();
    }
    world
}

fn replays(world: &World) {
    let bytes = replay::encode(world);
    let (restored, fidelity) = replay::restore_checked(&bytes).unwrap();
    assert_eq!(fidelity, replay::Fidelity::Verified);
    assert_eq!(restored.towns(), world.towns());
    assert!(world
        .campaign()
        .unwrap()
        .events()
        .eq(restored.campaign().unwrap().events()));
}

#[test]
fn the_player_opens_a_posito_once_a_year_and_it_feeds_the_penniless() {
    let mut world = game(42, 30, CampaignOptions::GAME);
    let town = (0..TOWN_COUNT)
        .find(|&town| world.can_open_posito(town).is_ok())
        .expect("some town has grain in its pósito after thirty years");
    let coins = world.campaign().unwrap().total_coins();
    let before = world.campaign().unwrap().posito_reserve(town);
    world.open_posito(town).unwrap();
    assert_eq!(
        world.can_open_posito(town),
        Err("El pósito ya está abierto.")
    );
    let event = world.campaign().unwrap().events().last().unwrap().clone();
    assert_eq!((event.kind, event.town), (EventKind::Granary, Some(town)));
    for _ in 0..2 * 28 {
        world.advance_day();
    }
    assert_eq!(
        world.can_open_posito(town),
        Err("El pósito se abrió por orden hace menos de un año.")
    );
    assert_eq!(world.campaign().unwrap().total_coins(), coins);
    // The order is free in coin; what it spends is the reserve, if anyone was penniless.
    assert!(world.campaign().unwrap().posito_reserve(town) <= before + before / 2);
    for _ in 0..DAYS {
        world.advance_day();
    }
    replays(&world);
}

#[test]
fn the_player_orders_a_mint_only_where_the_game_mints() {
    let without = CampaignOptions {
        mint: false,
        ..CampaignOptions::GAME
    };
    let plain = game(42, 5, without);
    assert_eq!(
        plain.can_order_mint(0),
        Err("Esta partida no acuña moneda.")
    );

    let options = CampaignOptions {
        mint: true,
        ..CampaignOptions::GAME
    };
    let mut world = game(42, 5, options);
    let town = (0..TOWN_COUNT)
        .find(|&town| world.can_order_mint(town).is_ok())
        .expect("a town with a ruler and a rested mint");
    let (total, vault, treasury, legitimacy) = {
        let c = world.campaign().unwrap();
        (
            c.total_coins(),
            c.mint_vault(),
            c.treasury(town),
            c.seat(town).unwrap().legitimacy,
        )
    };
    world.order_mint(town).unwrap();
    let c = world.campaign().unwrap();
    let struck = vault - c.mint_vault();
    assert!(struck > 0);
    assert_eq!(c.treasury(town), treasury + struck);
    assert_eq!(
        c.total_coins(),
        total,
        "coin moved from the vault, none made"
    );
    // An order costs the ruler twice what a mint in need does (20 in the data).
    assert_eq!(
        c.seat(town).unwrap().legitimacy,
        legitimacy.saturating_sub(40)
    );
    let event = c.events().last().unwrap();
    assert_eq!(event.kind, EventKind::Mint);
    assert!(event.text.contains("por orden"));
    assert_eq!(world.can_order_mint(town), Err("La ceca acuñó hace poco."));
    for _ in 0..DAYS {
        world.advance_day();
    }
    replays(&world);
}

#[test]
fn the_player_grants_a_charter_before_the_town_would_ask() {
    let without = CampaignOptions {
        charters: false,
        ..CampaignOptions::GAME
    };
    let plain = game(42, 5, without);
    assert_eq!(
        plain.can_grant_charter(0),
        Err("Esta partida no da cartas de pueblo.")
    );

    let options = CampaignOptions {
        charters: true,
        ..CampaignOptions::GAME
    };
    let mut world = World::new_seeded_campaign(42, 1_100, Difficulty::Gentle, options);
    let mut town = None;
    while town.is_none() {
        assert!(!world.finished() && world.town_count() == TOWN_COUNT);
        world.advance_day();
        town = (0..TOWN_COUNT).find(|&town| world.can_grant_charter(town).is_ok());
    }
    let town = town.unwrap();
    let (coins, people) = (world.campaign().unwrap().total_coins(), world.population());
    world.grant_charter(town).unwrap();
    assert_eq!(world.town_count(), TOWN_COUNT + 1);
    let c = world.campaign().unwrap();
    assert_eq!(c.parent_town(TOWN_COUNT), Some(town));
    assert_eq!(c.total_coins(), coins);
    assert_eq!(world.population(), people);
    assert!(world.towns()[TOWN_COUNT].population > 0);
    assert!(c.events().any(|e| e.kind == EventKind::Charter));
    for _ in 0..2 * DAYS {
        world.advance_day();
    }
    replays(&world);
}
