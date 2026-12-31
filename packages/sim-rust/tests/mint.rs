//! Minting and inflation, and the towns' balance of trade.
use strata_sim::campaign::{CampaignOptions, Difficulty, EventKind};
use strata_sim::demo_world::{World, TOWN_COUNT};
use strata_sim::replay;

const DAYS: u32 = 336;
const ON: CampaignOptions = CampaignOptions {
    mint: true,
    ..CampaignOptions::GAME
};

fn game(seed: u32, years: u32, options: CampaignOptions) -> World {
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
    for _ in 0..years * DAYS {
        world.advance_day();
    }
    world
}

#[test]
fn new_games_mint_and_without_the_rule_there_is_no_vault() {
    // On since 2026-12-30, by the user's decision (PROGRESS).
    const { assert!(CampaignOptions::GAME.mint && CampaignOptions::ALL.mint) };
    let without = CampaignOptions {
        mint: false,
        ..CampaignOptions::GAME
    };
    let world = game(42, 30, without);
    let campaign = world.campaign().unwrap();
    assert_eq!(campaign.mint_vault(), 0);
    assert_eq!(
        campaign.money_index(),
        1_000,
        "coin in circulation never changes without it"
    );
    assert_eq!(campaign.circulating_coins(), campaign.total_coins());
}

#[test]
fn coin_moves_from_the_vault_to_the_treasuries_and_none_is_made() {
    let start = game(42, 0, ON);
    let (total, vault) = {
        let campaign = start.campaign().unwrap();
        (campaign.total_coins(), campaign.mint_vault())
    };
    assert_eq!(vault, 1_100 * 1_500);
    let world = game(42, 100, ON);
    let campaign = world.campaign().unwrap();
    assert_eq!(
        campaign.total_coins(),
        total,
        "the vault is part of the island's coin"
    );
    let totals = campaign.mint_totals();
    assert!(totals.issues > 0);
    // The vault also lends where there is credit, and what is repaid returns to it.
    let credit = campaign.credit_totals();
    assert_eq!(
        campaign.mint_vault(),
        vault - totals.coins - credit.from_vault + credit.retired
    );
    assert_eq!(
        (0..world.town_count())
            .map(|town| campaign.minted(town))
            .sum::<u64>(),
        totals.coins
    );
    assert_eq!(campaign.circulating_coins(), total - campaign.mint_vault());
}

#[test]
fn more_coin_means_dearer_bread() {
    // Minting alone: indexation pulls the other way as people multiply.
    let alone = CampaignOptions {
        indexation: false,
        ..ON
    };
    let world = game(42, 100, alone);
    let campaign = world.campaign().unwrap();
    assert!(
        campaign.money_index() > 1_200,
        "index {}",
        campaign.money_index()
    );
    let series = campaign.economy_series();
    let floor = |rows: &[strata_sim::campaign::EconomyMonth]| {
        rows.iter()
            .flat_map(|row| row.price.into_iter().take(TOWN_COUNT))
            .min()
            .unwrap()
    };
    let (early, late) = (floor(&series[..120]), floor(&series[series.len() - 120..]));
    assert!(
        late > early,
        "cheapest bread {early} in the first decade, {late} in the last"
    );
    // Without minting the cheapest bread costs the same at both ends.
    let plain = game(
        42,
        100,
        CampaignOptions {
            mint: false,
            ..alone
        },
    );
    let series = plain.campaign().unwrap().economy_series();
    assert_eq!(floor(&series[..120]), floor(&series[series.len() - 120..]));
}

#[test]
fn a_ruler_mints_only_when_broke_and_troubled_and_the_chronicle_says_so() {
    let world = game(7, 60, ON);
    let campaign = world.campaign().unwrap();
    let mut by_town = vec![Vec::new(); world.town_count()];
    for event in campaign.events().filter(|e| e.kind == EventKind::Mint) {
        let town = event.town.expect("a mint is in a town");
        assert_eq!(event.actors.len(), 1, "the ruler who struck the coin");
        assert!(event.text.contains("acuñó"));
        by_town[town].push(event.day);
    }
    let issues: usize = by_town.iter().map(Vec::len).sum();
    assert_eq!(issues as u32, campaign.mint_totals().issues);
    assert!(issues > 0);
    // At most once a year in each town.
    for days in &by_town {
        assert!(days.windows(2).all(|pair| pair[1] - pair[0] >= 12 * 28));
    }
}

#[test]
fn a_game_with_minting_replays_exactly_and_uses_extra_flag_21() {
    let world = game(5, 50, ON);
    let bytes = replay::encode(&world);
    let extra = u32::from_le_bytes(bytes[28..32].try_into().unwrap());
    assert_eq!(extra >> 21 & 1, 1);
    let (restored, fidelity) = replay::restore_checked(&bytes).unwrap();
    assert_eq!(fidelity, replay::Fidelity::Verified);
    let (a, b) = (world.campaign().unwrap(), restored.campaign().unwrap());
    assert_eq!(a.mint_totals(), b.mint_totals());
    assert_eq!(a.mint_vault(), b.mint_vault());
    assert_eq!(restored.towns(), world.towns());
    assert!(a.events().eq(b.events()));
    let off = CampaignOptions {
        mint: false,
        ..CampaignOptions::GAME
    };
    let off = replay::encode(&game(5, 3, off));
    assert_eq!(
        u32::from_le_bytes(off[28..32].try_into().unwrap()) >> 21 & 1,
        0
    );
}

/// The balance of trade is a reading, not a rule: what every town paid out to merchants from
/// elsewhere is what merchants brought home, less the tariffs kept on the way.
#[test]
fn the_balance_of_trade_adds_up_across_the_island() {
    let world = game(42, 60, CampaignOptions::GAME);
    let campaign = world.campaign().unwrap();
    let (mut out, mut home) = (0u64, 0u64);
    let mut deficit = 0;
    for town in 0..world.town_count() {
        let flow = campaign.trade_flow(town);
        out += flow.paid_out;
        home += flow.brought_in;
        deficit += u32::from(flow.paid_out > flow.brought_in);
    }
    assert!(out > 0, "merchants traded in sixty years");
    assert!(home <= out, "tariffs can only take from what was paid");
    assert!(
        out - home <= out / 4,
        "tariffs are a small part: {out} paid, {home} home"
    );
    assert!(
        (1..world.town_count() as u32).contains(&deficit),
        "some towns import, some export"
    );
}
