//! Price signal: the grain quote follows the days of grain left in store, not the calendar.
use std::sync::OnceLock;
use strata_sim::campaign::{CampaignOptions, Difficulty, PriceResponse};
use strata_sim::demo_world::{World, TOWN_COUNT};
use strata_sim::hash::Hasher;
use strata_sim::market::{step_to_cover, PriceRules};
use strata_sim::replay;

const DAYS: u32 = 336;
/// The signal alone: with indexation the whole price band also moves with the coin per resident,
/// so a full granary's bread gets dearer when people die. The four centuries are those these
/// tests were written on, before necessity, drive and ties joined the game: with necessity one island has a month that
/// averages 204 days of grain with a week under the quote's 180, which the 200-day margin of
/// `a_well_stocked_town_never_sees_its_price_rise` does not cover (PROGRESS.md, 2026-12-27);
/// with drive another has a fire that burns over a hundred days of a full granary's grain in mid-month, the
/// price goes up a little as it should, and its neighbours refill it before the month is averaged;
/// with the decisions (2026-12-29) another has a flood that takes sixty days of grain on the last day of
/// a month: the quote goes up by one coin the next morning, after the neighbours' relief;
/// with ties a flood that takes sixty days of it does the same (seed 1, month 93). How old rent debts end
/// (`landlords`) came later too, and moves who has grain after a drought.
/// So did fending and shelter (`survival`, `refuge`): who finds food in the wild buys less of it.
/// The workshops of families (`bosses`) came last: with them exactly half of these islands' 128 dry years see
/// the price go up, and more than half is asked. Daily bread (`daily_bread`) came after them: who has no coin
/// for bread works for it, and 59 of 158 dry years see the price go up.
const ON: CampaignOptions = CampaignOptions {
    price_signal: true,
    indexation: false,
    necessity: false,
    drive: false,
    choices: false,
    surprises: false,
    promotions: false,
    childhood: false,
    childhood_surprises: false,
    ties: false,
    landlords: false,
    survival: false,
    refuge: false,
    bosses: false,
    daily_bread: false,
    // Tables laid every year move who has grain as well: 75 rises in 151 drought years, not over half.
    customs: false,
    // So does fish that is bought and not shared: 72 rises in 161 drought years.
    fish_trade: false,
    // The island as it was before 2026-12-30, when towns began to charter others, rulers to strike
    // coin and eras to bring their own laws.
    charters: false,
    districts: false,
    mint: false,
    era_rules: false,
    // So does the inner life, which has people save and help more: 71 rises in 153 drought years.
    psyche: false,
    ..CampaignOptions::GAME
};
const SEEDS: [u32; 4] = [1, 2, 3, 4];

fn game(seed: u32, years: u32, options: CampaignOptions) -> World {
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
    for _ in 0..years * DAYS {
        world.advance_day();
    }
    world
}

/// Four centuries with the layer and the coins each began with.
fn centuries() -> &'static [(World, u64)] {
    static RUNS: OnceLock<Vec<(World, u64)>> = OnceLock::new();
    RUNS.get_or_init(|| {
        std::thread::scope(|scope| {
            let jobs: Vec<_> = SEEDS
                .iter()
                .map(|&seed| {
                    scope.spawn(move || {
                        let coins = game(seed, 0, ON).campaign().unwrap().total_coins();
                        (game(seed, 100, ON), coins)
                    })
                })
                .collect();
            jobs.into_iter().map(|job| job.join().unwrap()).collect()
        })
    })
}

fn dearest(world: &World) -> u32 {
    let series = world.campaign().unwrap().economy_series();
    series.iter().flat_map(|row| row.price).max().unwrap()
}

#[test]
fn the_dearest_grain_differs_between_histories() {
    let mut tops: Vec<u32> = centuries().iter().map(|(w, _)| dearest(w)).collect();
    tops.sort_unstable();
    tops.dedup();
    assert!(tops.len() >= 3, "dearest prices {tops:?}");
}

#[test]
fn grain_is_dear_when_scarce_and_after_droughts_and_cheap_after_plenty() {
    let all: Vec<PriceResponse> = centuries()
        .iter()
        .map(|(w, _)| w.campaign().unwrap().price_response())
        .collect();
    let sum = |f: fn(&PriceResponse) -> u64| all.iter().map(f).sum::<u64>();
    let (droughts, rises) = (
        sum(|r| r.drought_years.into()),
        sum(|r| r.drought_rises.into()),
    );
    let (good, falls) = (sum(|r| r.good_years.into()), sum(|r| r.good_falls.into()));
    assert!(droughts >= 20 && good >= 20, "{droughts} {good}");
    assert!(
        rises * 2 > droughts,
        "{rises} rises in {droughts} drought years"
    );
    assert!(falls * 2 > good, "{falls} falls in {good} good years");
    let scarce = sum(|r| r.scarce_price) / sum(|r| r.scarce_months.into()).max(1);
    let plenty = sum(|r| r.plenty_price) / sum(|r| r.plenty_months.into()).max(1);
    assert!(
        scarce >= plenty * 2,
        "scarce months at {scarce}, plentiful ones at {plenty}"
    );
}

/// The old quote raised the price every autumn, even with the granary at its cap.
/// Towns under `PEOPLE` are left out: with two or three residents one day's fish or a newcomer
/// changes the days of cover, which the monthly series averages (the exact rule is tested below).
#[test]
fn a_well_stocked_town_never_sees_its_price_rise() {
    const PEOPLE: u64 = 20;
    let mut checked = 0;
    for (world, _) in centuries() {
        let series = world.campaign().unwrap().economy_series();
        for pair in series.windows(2) {
            for town in 0..TOWN_COUNT {
                let peopled = pair.iter().all(|r| r.demand[town] >= PEOPLE * 8 * 28);
                if peopled && pair[0].reserve_days(town).min(pair[1].reserve_days(town)) >= 200 {
                    checked += 1;
                    assert!(
                        pair[1].price[town] <= pair[0].price[town],
                        "month {} town {town}: {} -> {}",
                        pair[1].month,
                        pair[0].price[town],
                        pair[1].price[town]
                    );
                }
            }
        }
    }
    assert!(checked > 1_000, "only {checked} well-stocked months");
}

#[test]
fn the_weekly_step_follows_the_days_left_and_nothing_else() {
    let rules = PriceRules {
        min: 20,
        max: 400,
        step_percent: 8,
        low_stock_days: 0,
        high_stock_days: 0,
    };
    let settle = |from: u32, days: u64| {
        (0..200).fold(from, |price, _| {
            step_to_cover(price, days * 1_000, 1_000, 180, rules)
        })
    };
    // Where it settles depends on the store, not on where the price came from.
    for (days, price) in [
        (400, 20),
        (180, 20),
        (90, 40),
        (45, 80),
        (18, 200),
        (1, 400),
    ] {
        assert_eq!(settle(20, days), price, "{days} days, from the floor");
        assert_eq!(settle(400, days), price, "{days} days, from the ceiling");
    }
    // One week moves it by 8 % at most, both ways, and an empty store does not divide by zero.
    assert_eq!(step_to_cover(100, 0, 1_000, 180, rules), 108);
    assert_eq!(step_to_cover(100, 400_000, 1_000, 180, rules), 92);
    assert_eq!(step_to_cover(100, 0, 0, 180, rules), 100);
    let big = step_to_cover(400_000, u64::MAX, u32::MAX, 180, rules);
    assert!(big < 400_000);
}

#[test]
fn money_is_conserved_and_the_layer_replays_exactly() {
    for (world, coins) in centuries() {
        assert_eq!(world.campaign().unwrap().total_coins(), *coins);
    }
    let (world, _) = &centuries()[0];
    let bytes = replay::encode(world);
    let extra = u32::from_le_bytes(bytes[28..32].try_into().unwrap());
    assert_eq!(extra >> 18 & 1, 1);
    let (restored, fidelity) = replay::restore_checked(&bytes).unwrap();
    assert_eq!(fidelity, replay::Fidelity::Verified);
    let (a, b) = (world.campaign().unwrap(), restored.campaign().unwrap());
    assert!(b.price_signal_enabled());
    assert_eq!(a.economy_series(), b.economy_series());
    assert!(a.events().eq(b.events()));
}

#[test]
fn games_and_all_leave_it_off_and_it_needs_the_economy_layer() {
    let sets = [CampaignOptions::GAME, CampaignOptions::ALL];
    assert!(sets.iter().all(|options| !options.price_signal));
    let alone = CampaignOptions {
        price_signal: true,
        ..CampaignOptions::NONE
    };
    assert!(!game(1, 0, alone).campaign().unwrap().price_signal_enabled());

    // A save that claims the layer without the economy is refused.
    let bytes = replay::encode(&game(1, 0, CampaignOptions::NONE));
    let mut forged = bytes[..bytes.len() - 8].to_vec();
    forged[28..32].copy_from_slice(&(1u32 << 18).to_le_bytes());
    for part in Hasher::default().bytes(&forged).digest_parts() {
        forged.extend_from_slice(&part.to_le_bytes());
    }
    assert!(replay::restore(&forged).is_err());
}
