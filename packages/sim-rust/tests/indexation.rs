//! Indexation: amounts written in founders' coins follow the coin per living resident.
use strata_sim::campaign::{CampaignOptions, Difficulty, EconomyMonth};
use strata_sim::demo_world::{World, TOWN_COUNT};
use strata_sim::replay;

const DAYS: u32 = 336;
const ON: CampaignOptions = CampaignOptions {
    // Nothing is struck here: the coin is that of the founders (`mint.rs`).
    mint: false,
    ..CampaignOptions::GAME
};
const OFF: CampaignOptions = CampaignOptions {
    indexation: false,
    ..ON
};

fn game(seed: u32, years: u32, options: CampaignOptions) -> World {
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
    for _ in 0..years * DAYS {
        world.advance_day();
    }
    world
}

fn cheapest(rows: &[EconomyMonth]) -> u32 {
    rows.iter()
        .flat_map(|row| row.price.into_iter().take(TOWN_COUNT))
        .min()
        .unwrap()
}

/// On in new games and in the Lab's `all`; without it amounts stay in founders' coins.
#[test]
fn indexation_is_in_the_game_and_does_nothing_when_off() {
    const { assert!(CampaignOptions::GAME.indexation && CampaignOptions::ALL.indexation) };
    let world = game(42, 30, OFF);
    assert_eq!(world.campaign().unwrap().coin_index(), 1_000);
}

#[test]
fn the_index_is_the_coin_per_resident_against_the_founders() {
    let world = game(42, 100, ON);
    let campaign = world.campaign().unwrap();
    let people = world.population() as u64;
    assert!(people > 1_100, "seed 42 grows");
    // Coins are conserved and nothing is minted, so the index is the founders over the living,
    // as of the last month's end.
    let index = campaign.coin_index();
    assert!(index < 1_000, "more people share the same coin: {index}");
    let today = 1_100 * 1_000 / people;
    assert!(index.abs_diff(today) <= 30, "index {index}, today {today}");
    assert_eq!(campaign.circulating_coins(), campaign.total_coins());
}

#[test]
fn bread_gets_cheaper_as_the_coin_per_head_falls() {
    let world = game(42, 100, ON);
    let series = world.campaign().unwrap().economy_series();
    let (early, late) = (
        cheapest(&series[..120]),
        cheapest(&series[series.len() - 120..]),
    );
    assert!(
        late < early,
        "cheapest bread {early} at first, {late} at the end"
    );
    assert!(late >= 4, "never under the data's floor");
    // Without the layer bread cannot sell under 20 however little coin each household holds.
    let plain = game(42, 100, OFF);
    let series = plain.campaign().unwrap().economy_series();
    assert_eq!(cheapest(&series[series.len() - 120..]), 20);
}

#[test]
fn coins_are_conserved_and_the_game_replays_with_extra_flag_25() {
    let start = game(5, 0, ON).campaign().unwrap().total_coins();
    let world = game(5, 60, ON);
    assert_eq!(world.campaign().unwrap().total_coins(), start);
    let bytes = replay::encode(&world);
    let extra = u32::from_le_bytes(bytes[28..32].try_into().unwrap());
    assert_eq!(extra >> 25 & 1, 1);
    let (restored, fidelity) = replay::restore_checked(&bytes).unwrap();
    assert_eq!(fidelity, replay::Fidelity::Verified);
    assert_eq!(restored.towns(), world.towns());
    assert_eq!(
        restored.campaign().unwrap().coin_index(),
        world.campaign().unwrap().coin_index()
    );
    assert!(world
        .campaign()
        .unwrap()
        .events()
        .eq(restored.campaign().unwrap().events()));
    let off = replay::encode(&game(5, 3, OFF));
    assert_eq!(
        u32::from_le_bytes(off[28..32].try_into().unwrap()) >> 25 & 1,
        0
    );
}

/// What the layer is for: towns chartered late in the century are born when each household
/// holds a fraction of the founders' coin, and rose up for it.
#[test]
fn chartered_towns_rise_up_less_when_amounts_follow_the_coin() {
    let chartered = CampaignOptions {
        charters: true,
        districts: true,
        ..OFF
    };
    let indexed = CampaignOptions {
        indexation: true,
        ..chartered
    };
    let risings = |options| -> u32 {
        // Twelve islands (four until 2026-12-30): over 24 islands the layer nearly halves the
        // risings, but any four of them say the opposite about one time in twelve.
        let island = |seed| {
            let world = game(seed, 100, options);
            world.campaign().unwrap().rebellion_totals().risings
        };
        std::thread::scope(|scope| {
            let lived: [_; 12] = std::array::from_fn(|i| scope.spawn(move || island(i as u32 + 1)));
            lived
                .into_iter()
                .map(|risings| risings.join().unwrap())
                .sum()
        })
    };
    let (before, after) = (risings(chartered), risings(indexed));
    assert!(
        after < before,
        "{before} risings without the layer, {after} with it"
    );
}

/// With bread down to a third of its founding price, a just price fixed at 26 would never be
/// under the market's and the pósito would never sell. Indexed, it still does late in the game.
#[test]
fn the_posito_still_sells_at_the_just_price_when_bread_is_cheap() {
    let mut world = World::new_seeded_campaign(42, 1_100, Difficulty::Gentle, ON);
    for _ in 0..70 * DAYS {
        world.advance_day();
    }
    let before = world.campaign().unwrap().posito_totals().rations;
    assert!(world.campaign().unwrap().coin_index() < 700);
    for _ in 0..30 * DAYS {
        world.advance_day();
    }
    let after = world.campaign().unwrap().posito_totals().rations;
    assert!(
        after > before,
        "no ration sold from the reserve in the last thirty years"
    );
}
